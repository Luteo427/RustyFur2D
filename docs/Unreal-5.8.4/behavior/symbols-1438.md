# Записи 1437001–1438000

[По модулям](README.md) · [Предыдущий том](symbols-1437.md) · [Следующий том](symbols-1439.md)

<a id="sym-1437001"></a>

## UE::Geometry::TTriangleMeshAdapterEdgeConnectivity::TTriangleMeshAdapterEdgeConnectivity

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 274 · function

```
UE::Geometry::TTriangleMeshAdapterEdgeConnectivity::TTriangleMeshAdapterEdgeConnectivity(const TriangleMeshType * InMesh)
```

AST · строки 274–278

```
274 Инициализирует — : SourceMesh(InMesh)
276 Вызывает check(SourceMesh)
277 Вызывает BuildEdgeConnectivity(*SourceMesh)
```

<a id="sym-1437002"></a>

## UE::Geometry::TTriangleMeshAdapterEdgeConnectivity::EnumerateVertexTriangles

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 280 · function

```
void UE::Geometry::TTriangleMeshAdapterEdgeConnectivity::EnumerateVertexTriangles(int32 VertexID,TFunctionRef<void (int32)> TriangleFunc) const
```

Передаёт управление FTriangleMeshAdapterEdgeConnectivity::EnumerateVertexTriangles с аргументами VertexID, TriangleFunc, *SourceMesh. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает FTriangleMeshAdapterEdgeConnectivity::EnumerateVertexTriangles(VertexID, TriangleFunc, *SourceMesh)
```

<a id="sym-1437003"></a>

## UE::Geometry::GetArrayMesh

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 293 · function

```
FTriangleMeshAdapterd UE::Geometry::GetArrayMesh(TArray<FVector> & Vertices,TArray<FIntVector> & Triangles)
```

AST · строки 293–305

```
295 Возвращает { [&](int) { return true; }, [&](int) { return true; }, [&]() { return Triangles.Num(); }, [&]() { return Vertices.Num(); }, [&]() { return Triangles.Num(); }, [&]() { return Vertices.Num(); }, [&]() { return 0; }, [&](int Idx) { return FIndex3i(Triangles[Idx]); }, [&](int Idx) { return FVector3d(Vertices[Idx]); }}
```

<a id="sym-1437004"></a>

## UE::Geometry::GetArrayMesh::__anonb2d7cc6e0302

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 296 · function

```
UE::Geometry::GetArrayMesh::__anonb2d7cc6e0302()
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — [&]
296 Возвращает true
```

<a id="sym-1437005"></a>

## UE::Geometry::GetArrayMesh::__anonb2d7cc6e0402

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 297 · function

```
UE::Geometry::GetArrayMesh::__anonb2d7cc6e0402()
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — [&]
297 Возвращает true
```

<a id="sym-1437006"></a>

## UE::Geometry::GetArrayMesh::__anonb2d7cc6e0502

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 298 · function

```
UE::Geometry::GetArrayMesh::__anonb2d7cc6e0502()
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [&]
298 Возвращает Triangles.Num()
```

<a id="sym-1437007"></a>

## UE::Geometry::GetArrayMesh::__anonb2d7cc6e0602

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 299 · function

```
UE::Geometry::GetArrayMesh::__anonb2d7cc6e0602()
```

Лямбда AST · строки 299–299

```
299 Захват лямбды — [&]
299 Возвращает Vertices.Num()
```

<a id="sym-1437008"></a>

## UE::Geometry::GetArrayMesh::__anonb2d7cc6e0702

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 300 · function

```
UE::Geometry::GetArrayMesh::__anonb2d7cc6e0702()
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [&]
300 Возвращает Triangles.Num()
```

<a id="sym-1437009"></a>

## UE::Geometry::GetArrayMesh::__anonb2d7cc6e0802

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 301 · function

```
UE::Geometry::GetArrayMesh::__anonb2d7cc6e0802()
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [&]
301 Возвращает Vertices.Num()
```

<a id="sym-1437010"></a>

## UE::Geometry::GetArrayMesh::__anonb2d7cc6e0902

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 302 · function

```
UE::Geometry::GetArrayMesh::__anonb2d7cc6e0902()
```

Лямбда AST · строки 302–302

```
302 Захват лямбды — [&]
302 Возвращает 0
```

<a id="sym-1437011"></a>

## UE::Geometry::GetArrayMesh::__anonb2d7cc6e0a02

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 303 · function

```
UE::Geometry::GetArrayMesh::__anonb2d7cc6e0a02()
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [&]
303 Возвращает FIndex3i(Triangles[Idx])
```

<a id="sym-1437012"></a>

## UE::Geometry::GetArrayMesh::__anonb2d7cc6e0b02

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 304 · function

```
UE::Geometry::GetArrayMesh::__anonb2d7cc6e0b02()
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [&]
304 Возвращает FVector3d(Vertices[Idx])
```

<a id="sym-1437013"></a>

## UE::Geometry::TIndexMeshArrayAdapter::SetSources

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 317 · function

```
void UE::Geometry::TIndexMeshArrayAdapter::SetSources(const TArray<InVectorType> * SourceVerticesIn,const TArray<IndexType> * SourceTrianglesIn)
```

AST · строки 317–321

```
319 Записывает в SourceVertices значение SourceVerticesIn
320 Записывает в SourceTriangles значение SourceTrianglesIn
```

<a id="sym-1437014"></a>

## UE::Geometry::TIndexMeshArrayAdapter::TIndexMeshArrayAdapter

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 323 · function

```
UE::Geometry::TIndexMeshArrayAdapter::TIndexMeshArrayAdapter()
```

AST · строки 323–325

```
323 Инициализирует — : SourceVertices(nullptr), SourceTriangles(nullptr)
324 Пустое тело функции.
```

<a id="sym-1437015"></a>

## UE::Geometry::TIndexMeshArrayAdapter::TIndexMeshArrayAdapter

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 327 · function

```
UE::Geometry::TIndexMeshArrayAdapter::TIndexMeshArrayAdapter(const TArray<InVectorType> * SourceVerticesIn,const TArray<IndexType> * SourceTrianglesIn)
```

AST · строки 327–329

```
327 Инициализирует — : SourceVertices(SourceVerticesIn), SourceTriangles(SourceTrianglesIn)
328 Пустое тело функции.
```

<a id="sym-1437016"></a>

## UE::Geometry::TIndexMeshArrayAdapter::IsTriangle

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 331 · function

```
bool UE::Geometry::TIndexMeshArrayAdapter::IsTriangle(int32 Index) const
```

Возвращает результат SourceTriangles->IsValidIndex с аргументами Index * 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает SourceTriangles->IsValidIndex(Index * 3)
```

<a id="sym-1437017"></a>

## UE::Geometry::TIndexMeshArrayAdapter::IsVertex

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 336 · function

```
bool UE::Geometry::TIndexMeshArrayAdapter::IsVertex(int32 Index) const
```

Возвращает результат SourceVertices->IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает SourceVertices->IsValidIndex(Index)
```

<a id="sym-1437018"></a>

## UE::Geometry::TIndexMeshArrayAdapter::MaxTriangleID

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 341 · function

```
int32 UE::Geometry::TIndexMeshArrayAdapter::MaxTriangleID() const
```

AST · строки 341–344

```
343 Возвращает SourceTriangles->Num() / 3
```

<a id="sym-1437019"></a>

## UE::Geometry::TIndexMeshArrayAdapter::MaxVertexID

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 346 · function

```
int32 UE::Geometry::TIndexMeshArrayAdapter::MaxVertexID() const
```

Возвращает результат SourceVertices->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает SourceVertices->Num()
```

<a id="sym-1437020"></a>

## UE::Geometry::TIndexMeshArrayAdapter::TriangleCount

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 352 · function

```
int32 UE::Geometry::TIndexMeshArrayAdapter::TriangleCount() const
```

AST · строки 352–355

```
354 Возвращает SourceTriangles->Num() / 3
```

<a id="sym-1437021"></a>

## UE::Geometry::TIndexMeshArrayAdapter::VertexCount

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 357 · function

```
int32 UE::Geometry::TIndexMeshArrayAdapter::VertexCount() const
```

Возвращает результат SourceVertices->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает SourceVertices->Num()
```

<a id="sym-1437022"></a>

## UE::Geometry::TIndexMeshArrayAdapter::GetChangeStamp

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 362 · function

```
uint64 UE::Geometry::TIndexMeshArrayAdapter::GetChangeStamp() const
```

AST · строки 362–365

```
364 Возвращает 1
```

<a id="sym-1437023"></a>

## UE::Geometry::TIndexMeshArrayAdapter::GetTriangle

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 367 · function

```
FIndex3i UE::Geometry::TIndexMeshArrayAdapter::GetTriangle(int32 Index) const
```

AST · строки 367–371

```
369 Объявляет — int32 Start = Index * 3;
370 Возвращает FIndex3i((int)(*SourceTriangles)[Start], (int)(*SourceTriangles)[Start+1], (int)(*SourceTriangles)[Start+2])
```

<a id="sym-1437024"></a>

## UE::Geometry::TIndexMeshArrayAdapter::GetVertex

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 373 · function

```
TVector<OutRealType> UE::Geometry::TIndexMeshArrayAdapter::GetVertex(int32 Index) const
```

AST · строки 373–376

```
375 Возвращает TVector<OutRealType>((*SourceVertices)[Index])
```

<a id="sym-1437025"></a>

## UE::Geometry::TIndexMeshArrayAdapter::GetTriVertices

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 378 · function

```
void UE::Geometry::TIndexMeshArrayAdapter::GetTriVertices(int32 TriIndex,UE::Math::TVector<OutRealType> & V0,UE::Math::TVector<OutRealType> & V1,UE::Math::TVector<OutRealType> & V2) const
```

AST · строки 378–384

```
380 Объявляет — int32 Start = TriIndex * 3;
381 Записывает в V0 значение TVector<OutRealType>((*SourceVertices)[(*SourceTriangles)[Start]])
382 Записывает в V1 значение TVector<OutRealType>((*SourceVertices)[(*SourceTriangles)[Start+1]])
383 Записывает в V2 значение TVector<OutRealType>((*SourceVertices)[(*SourceTriangles)[Start+2]])
```

<a id="sym-1437026"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::SetSources

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 399 · function

```
void UE::Geometry::TIndexVectorMeshArrayAdapter::SetSources(const TArray<InVectorType> * SourceVerticesIn,const TArray<IndexVectorType> * SourceTrianglesIn)
```

AST · строки 399–403

```
401 Записывает в SourceVertices значение SourceVerticesIn
402 Записывает в SourceTriangles значение SourceTrianglesIn
```

<a id="sym-1437027"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::TIndexVectorMeshArrayAdapter

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 405 · function

```
UE::Geometry::TIndexVectorMeshArrayAdapter::TIndexVectorMeshArrayAdapter()
```

AST · строки 405–407

```
405 Инициализирует — : SourceVertices(nullptr), SourceTriangles(nullptr)
406 Пустое тело функции.
```

<a id="sym-1437028"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::TIndexVectorMeshArrayAdapter

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 409 · function

```
UE::Geometry::TIndexVectorMeshArrayAdapter::TIndexVectorMeshArrayAdapter(const TArray<InVectorType> * SourceVerticesIn,const TArray<IndexVectorType> * SourceTrianglesIn)
```

AST · строки 409–411

```
409 Инициализирует — : SourceVertices(SourceVerticesIn), SourceTriangles(SourceTrianglesIn)
410 Пустое тело функции.
```

<a id="sym-1437029"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::IsTriangle

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 413 · function

```
bool UE::Geometry::TIndexVectorMeshArrayAdapter::IsTriangle(int32 Index) const
```

Возвращает результат SourceTriangles->IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает SourceTriangles->IsValidIndex(Index)
```

<a id="sym-1437030"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::IsVertex

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 418 · function

```
bool UE::Geometry::TIndexVectorMeshArrayAdapter::IsVertex(int32 Index) const
```

Возвращает результат SourceVertices->IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает SourceVertices->IsValidIndex(Index)
```

<a id="sym-1437031"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::MaxTriangleID

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 423 · function

```
int32 UE::Geometry::TIndexVectorMeshArrayAdapter::MaxTriangleID() const
```

Возвращает результат SourceTriangles->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает SourceTriangles->Num()
```

<a id="sym-1437032"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::MaxVertexID

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 428 · function

```
int32 UE::Geometry::TIndexVectorMeshArrayAdapter::MaxVertexID() const
```

Возвращает результат SourceVertices->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает SourceVertices->Num()
```

<a id="sym-1437033"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::TriangleCount

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 434 · function

```
int32 UE::Geometry::TIndexVectorMeshArrayAdapter::TriangleCount() const
```

Возвращает результат SourceTriangles->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает SourceTriangles->Num()
```

<a id="sym-1437034"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::VertexCount

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 439 · function

```
int32 UE::Geometry::TIndexVectorMeshArrayAdapter::VertexCount() const
```

Возвращает результат SourceVertices->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает SourceVertices->Num()
```

<a id="sym-1437035"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::GetChangeStamp

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 444 · function

```
uint64 UE::Geometry::TIndexVectorMeshArrayAdapter::GetChangeStamp() const
```

AST · строки 444–447

```
446 Возвращает 1
```

<a id="sym-1437036"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::GetTriangle

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 449 · function

```
FIndex3i UE::Geometry::TIndexVectorMeshArrayAdapter::GetTriangle(int32 Index) const
```

AST · строки 449–453

```
451 Объявляет — const IndexVectorType& Tri = (*SourceTriangles)[Index];
452 Возвращает FIndex3i((int)Tri[0], (int)Tri[1], (int)Tri[2])
```

<a id="sym-1437037"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::GetVertex

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 455 · function

```
TVector<OutRealType> UE::Geometry::TIndexVectorMeshArrayAdapter::GetVertex(int32 Index) const
```

AST · строки 455–458

```
457 Возвращает TVector<OutRealType>((*SourceVertices)[Index])
```

<a id="sym-1437038"></a>

## UE::Geometry::TIndexVectorMeshArrayAdapter::GetTriVertices

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 460 · function

```
void UE::Geometry::TIndexVectorMeshArrayAdapter::GetTriVertices(int32 TriIndex,UE::Math::TVector<OutRealType> & V0,UE::Math::TVector<OutRealType> & V1,UE::Math::TVector<OutRealType> & V2) const
```

AST · строки 460–466

```
462 Объявляет — const IndexVectorType& Tri = (*SourceTriangles)[TriIndex];
463 Записывает в V0 значение TVector<OutRealType>((*SourceVertices)[Tri[0]])
464 Записывает в V1 значение TVector<OutRealType>((*SourceVertices)[Tri[1]])
465 Записывает в V2 значение TVector<OutRealType>((*SourceVertices)[Tri[2]])
```

<a id="sym-1437039"></a>

## UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 484 · function

```
UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd(WrappedMeshType * WrappedAdapterIn)
```

AST · строки 484–495

```
484 Инициализирует — : WrappedAdapter(WrappedAdapterIn)
486 Записывает в IsTriangle значение [this](int index) { return WrappedAdapter->IsTriangle(index); }
487 Записывает в IsVertex значение [this](int index) { return WrappedAdapter->IsVertex(index); }
488 Записывает в MaxTriangleID значение [this]() { return WrappedAdapter->MaxTriangleID(); }
489 Записывает в MaxVertexID значение [this]() { return WrappedAdapter->MaxVertexID(); }
490 Записывает в TriangleCount значение [this]() { return WrappedAdapter->TriangleCount(); }
491 Записывает в VertexCount значение [this]() { return WrappedAdapter->VertexCount(); }
492 Записывает в GetChangeStamp значение [this]() { return WrappedAdapter->GetChangeStamp(); }
493 Записывает в GetTriangle значение [this](int32 TriangleID) { return WrappedAdapter->GetTriangle(TriangleID); }
494 Записывает в GetVertex значение [this](int32 VertexID) { return WrappedAdapter->GetVertex(VertexID); }
```

<a id="sym-1437040"></a>

## UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e0c02

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 486 · function

```
UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e0c02(int index)
```

Лямбда AST · строки 486–486

```
486 Захват лямбды — [this]
486 Возвращает WrappedAdapter->IsTriangle(index)
```

<a id="sym-1437041"></a>

## UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e0d02

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 487 · function

```
UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e0d02(int index)
```

Лямбда AST · строки 487–487

```
487 Захват лямбды — [this]
487 Возвращает WrappedAdapter->IsVertex(index)
```

<a id="sym-1437042"></a>

## UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e0e02

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 488 · function

```
UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e0e02()
```

Лямбда AST · строки 488–488

```
488 Захват лямбды — [this]
488 Возвращает WrappedAdapter->MaxTriangleID()
```

<a id="sym-1437043"></a>

## UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e0f02

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 489 · function

```
UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e0f02()
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — [this]
489 Возвращает WrappedAdapter->MaxVertexID()
```

<a id="sym-1437044"></a>

## UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e1002

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 490 · function

```
UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e1002()
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — [this]
490 Возвращает WrappedAdapter->TriangleCount()
```

<a id="sym-1437045"></a>

## UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e1102

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 491 · function

```
UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e1102()
```

Лямбда AST · строки 491–491

```
491 Захват лямбды — [this]
491 Возвращает WrappedAdapter->VertexCount()
```

<a id="sym-1437046"></a>

## UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e1202

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 492 · function

```
UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e1202()
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — [this]
492 Возвращает WrappedAdapter->GetChangeStamp()
```

<a id="sym-1437047"></a>

## UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e1302

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 493 · function

```
UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e1302(int32 TriangleID)
```

Лямбда AST · строки 493–493

```
493 Захват лямбды — [this]
493 Возвращает WrappedAdapter->GetTriangle(TriangleID)
```

<a id="sym-1437048"></a>

## UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e1402

Source/Runtime/GeometryCore/Public/MeshAdapter.h, строка 494 · function

```
UE::Geometry::TMeshWrapperAdapterd::TMeshWrapperAdapterd::__anonb2d7cc6e1402(int32 VertexID)
```

Лямбда AST · строки 494–494

```
494 Захват лямбды — [this]
494 Возвращает WrappedAdapter->GetVertex(VertexID)
```

<a id="sym-1437049"></a>

## UE::Geometry::MeshBoundaries::__anon4a36b2f60102

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshBoundaries.h, строка 25 · function

```
UE::Geometry::MeshBoundaries::__anon4a36b2f60102(int32)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Возвращает true
```

<a id="sym-1437050"></a>

## UE::Geometry::MeshBoundaries::ComputeVertexWeldMapping

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshBoundaries.h, строка 25 · function

```
TArray<int32> UE::Geometry::MeshBoundaries::ComputeVertexWeldMapping(const MeshType & Mesh,double WeldThreshold,TFunctionRef<bool (int32)> VertexIDFilter=[](int32){})
```

AST · строки 25–33

```
27 Объявляет — FVertexConnectedComponents WeldVerts(Mesh.MaxVertexID());
28 Вызывает WeldVerts.ConnectCloseFilteredVertices(Mesh, WeldThreshold, VertexIDFilter)
29 Объявляет — TArray<int32> WeldIdx;
30 Вызывает WeldIdx.SetNumUninitialized(Mesh.MaxVertexID())
31 Вызывает ParallelFor(Mesh.MaxVertexID(), [&WeldIdx, &WeldVerts](int32 VID) { WeldIdx[VID] = WeldVerts.GetComponentThreadsafe(VID); })
32 Возвращает WeldIdx
```

<a id="sym-1437051"></a>

## UE::Geometry::MeshBoundaries::ComputeVertexWeldMapping::__anon4a36b2f60202

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshBoundaries.h, строка 31 · function

```
UE::Geometry::MeshBoundaries::ComputeVertexWeldMapping::__anon4a36b2f60202(int32 VID)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [&WeldIdx, &WeldVerts]
31 Записывает в WeldIdx[VID] значение WeldVerts.GetComponentThreadsafe(VID)
```

<a id="sym-1437052"></a>

## UE::Geometry::MeshBoundaries::__anon4a36b2f60302

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshBoundaries.h, строка 55 · function

```
UE::Geometry::MeshBoundaries::__anon4a36b2f60302(int32 VID)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает VID
```

<a id="sym-1437053"></a>

## UE::Geometry::MeshBoundaries::ComputeBoundaryLoops

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshBoundaries.h, строка 54 · function

```
int32 UE::Geometry::MeshBoundaries::ComputeBoundaryLoops(const MeshType & Mesh,TArray<int32> & OutPackedBoundaryVertLoops,TArray<int32> * OptionalOutPackedBoundaryTriLoops,TFunctionRef<int32 (int32)> VertexWeldFn=[](int32 VID){},FBoundaryFilterOptions FilterOptions=FBoundaryFilterOptions ())
```

AST · строки 54–200

```
57 Вызывает OutPackedBoundaryVertLoops.Reset()
58 Если (OptionalOutPackedBoundaryTriLoops)
60   Вызывает OptionalOutPackedBoundaryTriLoops->Reset()
65 Объявляет — TMultiMap<int32, FIndex2i> OpenEdges;
67 Объявляет — auto RemoveEdge = [&OpenEdges](int32 A, int32 B) { int32 NumRemovedPairs = 0; for (TMultiMap<int32, FIndex2i>::TKeyIterator It = OpenEdges.CreateKeyIterator(A); It; ++It) { if (It.Value().A == B) { It.RemoveCurrent(); return true; } } return false; };
80 Объявляет — auto AddEdge = [&OpenEdges, &VertexWeldFn, &RemoveEdge](int32 A, int32 B, int32 TID) { A = VertexWeldFn(A); B = VertexWeldFn(B); if (A == B) // weld collapsed edge, skip it { return; } if (!RemoveEdge(B, A)) { OpenEdges.Add(A, FIndex2i(B, TID)); } };
96 Цикл — for (int32 TID = 0; TID < Mesh.MaxTriangleID(); ++TID)
98   Если (!Mesh.IsTriangle(TID))
100     Переходит к следующей итерации — continue;
102   Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
103   Цикл — for (int32 SubIdx = 0, Prev = 2; SubIdx < 3; Prev = SubIdx++)
105     Вызывает AddEdge(Tri[Prev], Tri[SubIdx], TID)
111 Объявляет — const int32 MinEdgesPerLoop = FMath::Max(3, FilterOptions.MinEdges);
112 Объявляет — int32 NumHoles = 0;
113 Цикл с условием — while (true)
115   Объявляет — const auto& EdgeItr = OpenEdges.CreateConstIterator();
116   Если (!EdgeItr)
118     Выходит из ближайшего цикла или switch — break;
122   Объявляет — int32 BdryStartIdx = OutPackedBoundaryVertLoops.Add(INDEX_NONE);
124   Объявляет — auto ClearLoop = [BdryStartIdx, &OutPackedBoundaryVertLoops, &OptionalOutPackedBoundaryTriLoops]() { OutPackedBoundaryVertLoops.SetNum(BdryStartIdx); if (OptionalOutPackedBoundaryTriLoops) { OptionalOutPackedBoundaryTriLoops->SetNum(BdryStartIdx); } };
133   Объявляет — int32 Start = EdgeItr.Key();
134   Объявляет — FIndex2i WalkPair = EdgeItr.Value();
135   Объявляет — int32 Walk = WalkPair.A;
137   Вызывает OutPackedBoundaryVertLoops.Add(Start)
138   Если (OptionalOutPackedBoundaryTriLoops)
140     Вызывает OptionalOutPackedBoundaryTriLoops->Add(INDEX_NONE)
141     Вызывает OptionalOutPackedBoundaryTriLoops->Add(WalkPair.B)
142     Вызывает checkSlow(OptionalOutPackedBoundaryTriLoops->Num() == OutPackedBoundaryVertLoops.Num())
144   Вызывает RemoveEdge(Start, Walk)
145   Цикл с условием — while (Walk != Start) // this will either loop back to start or dead end (note every non-dead-end iter removes an edge from OpenEdges)
147     Вызывает OutPackedBoundaryVertLoops.Add(Walk)
148     Объявляет — FIndex2i* Next = OpenEdges.Find(Walk);
149     Если (!Next)
152       Вызывает ClearLoop()
153       Выходит из ближайшего цикла или switch — break;
155     Объявляет — int32 NextVal = Next->A;
156     Если (OptionalOutPackedBoundaryTriLoops)
158       Вызывает OptionalOutPackedBoundaryTriLoops->Add(Next->B)
161     Вызывает RemoveEdge(Walk, NextVal)
162     Записывает в Walk значение NextVal
164   Объявляет — int32 Count = OutPackedBoundaryVertLoops.Num() - BdryStartIdx - 1;
165   Если (Count < MinEdgesPerLoop)
167     Вызывает ClearLoop()
168     Переходит к следующей итерации — continue;
170   Если (FilterOptions.MinPerimeter > 0)
172     Объявляет — double Perim = 0;
173     Объявляет — FVector3d PrevPos = Mesh.GetVertex(OutPackedBoundaryVertLoops.Last());
174     Цикл — for (int32 Idx = BdryStartIdx + 1; Perim < FilterOptions.MinPerimeter && Idx < OutPackedBoundaryVertLoops.Num(); ++Idx)
176       Объявляет — FVector3d CurPos = Mesh.GetVertex(OutPackedBoundaryVertLoops[Idx]);
177       Обновляет Perim операцией += с FVector3d::Dist(PrevPos, CurPos)
178       Записывает в PrevPos значение CurPos
180     Если (Perim < FilterOptions.MinPerimeter)
182       Вызывает ClearLoop()
183       Переходит к следующей итерации — continue;
187   Записывает в OutPackedBoundaryVertLoops[BdryStartIdx] значение Count
188   Если (OptionalOutPackedBoundaryTriLoops)
190     Записывает в (*OptionalOutPackedBoundaryTriLoops)[BdryStartIdx] значение Count
192   Операция — NumHoles++
194 Если (OptionalOutPackedBoundaryTriLoops)
196   Вызывает check(OutPackedBoundaryVertLoops.Num() == OptionalOutPackedBoundaryTriLoops->Num())
199 Возвращает NumHoles
```

<a id="sym-1437054"></a>

## UE::Geometry::MeshBoundaries::ComputeBoundaryLoops::__anon4a36b2f60402

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshBoundaries.h, строка 68 · function

```
UE::Geometry::MeshBoundaries::ComputeBoundaryLoops::__anon4a36b2f60402(int32 A, int32 B)
```

Лямбда AST · строки 68–79

```
67 Захват лямбды — [&OpenEdges]
69 Объявляет — int32 NumRemovedPairs = 0;
70 Цикл — for (TMultiMap<int32, FIndex2i>::TKeyIterator It = OpenEdges.CreateKeyIterator(A); It; ++It)
72   Если (It.Value().A == B)
74     Вызывает It.RemoveCurrent()
75     Возвращает true
78 Возвращает false
```

<a id="sym-1437055"></a>

## UE::Geometry::MeshBoundaries::ComputeBoundaryLoops::__anon4a36b2f60502

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshBoundaries.h, строка 81 · function

```
UE::Geometry::MeshBoundaries::ComputeBoundaryLoops::__anon4a36b2f60502(int32 A, int32 B, int32 TID)
```

Лямбда AST · строки 81–92

```
80 Захват лямбды — [&OpenEdges, &VertexWeldFn, &RemoveEdge]
82 Записывает в A значение VertexWeldFn(A)
83 Записывает в B значение VertexWeldFn(B)
84 Если (A == B)
86   Завершает вызов без значения
88 Если (!RemoveEdge(B, A))
90   Вызывает OpenEdges.Add(A, FIndex2i(B, TID))
```

<a id="sym-1437056"></a>

## UE::Geometry::MeshBoundaries::ComputeBoundaryLoops::__anon4a36b2f60602

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshBoundaries.h, строка 125 · function

```
UE::Geometry::MeshBoundaries::ComputeBoundaryLoops::__anon4a36b2f60602()
```

Лямбда AST · строки 125–131

```
124 Захват лямбды — [BdryStartIdx, &OutPackedBoundaryVertLoops, &OptionalOutPackedBoundaryTriLoops]
126 Вызывает OutPackedBoundaryVertLoops.SetNum(BdryStartIdx)
127 Если (OptionalOutPackedBoundaryTriLoops)
129   Вызывает OptionalOutPackedBoundaryTriLoops->SetNum(BdryStartIdx)
```

<a id="sym-1437057"></a>

## UE::Geometry::MeshBoundaries::ExtrudeBoundaryLoopEdges

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshBoundaries.h, строка 237 · function

```
void UE::Geometry::MeshBoundaries::ExtrudeBoundaryLoopEdges(MeshType & Mesh,TConstArrayView<int32> PackedBoundaryVertLoops,TConstArrayView<int32> PackedBoundaryTriLoops,TFunctionRef<FBoundaryOffsetVert (const FBoundaryVertexContext &)> GetOrCreateOffsetVertFn,TFunctionRef<void (const FIndex3i & Tri,int32 SourceTID)> AddTriFn)
```

AST · строки 237–277

```
241 Если (!ensure(PackedBoundaryVertLoops.Num() == PackedBoundaryTriLoops.Num()))
243   Завершает вызов без значения
245 Цикл — for (int32 LoopCountIdx = 0; LoopCountIdx < PackedBoundaryVertLoops.Num(); LoopCountIdx += PackedBoundaryVertLoops[LoopCountIdx] + 1)
247   Объявляет — const int32 LoopCount = PackedBoundaryVertLoops[LoopCountIdx];
248   Если (!ensure(PackedBoundaryTriLoops[LoopCountIdx] == LoopCount))
250     Завершает вызов без значения
252   Объявляет — const int32 LoopStartIdx = LoopCountIdx + 1;
253   Объявляет — const int32 LoopLastIdx = LoopCountIdx + LoopCount;
257   Цикл — for (int32 CurIdx = LoopStartIdx; CurIdx <= LoopLastIdx; ++CurIdx)
259     Объявляет — const int32 PrevIdx = (CurIdx == LoopStartIdx) ? LoopLastIdx : (CurIdx - 1);
260     Объявляет — const int32 PrevPrevIdx = (PrevIdx == LoopStartIdx) ? LoopLastIdx : (PrevIdx - 1);
261     Объявляет — const int32 NextIdx = (CurIdx == LoopLastIdx) ? LoopStartIdx : (CurIdx + 1);
263     Объявляет — const int32 WeldedCur = PackedBoundaryVertLoops[CurIdx];
264     Объявляет — const int32 WeldedPrev = PackedBoundaryVertLoops[PrevIdx];
265     Объявляет — const int32 WeldedPrevPrev = PackedBoundaryVertLoops[PrevPrevIdx];
266     Объявляет — const int32 WeldedNext = PackedBoundaryVertLoops[NextIdx];
268     Объявляет — const int32 EdgeTID = PackedBoundaryTriLoops[PrevIdx];
270     Объявляет — const FBoundaryOffsetVert CurOff = GetOrCreateOffsetVertFn({ WeldedCur, WeldedPrev, WeldedNext, EdgeTID });
271     Объявляет — const FBoundaryOffsetVert PrevOff = GetOrCreateOffsetVertFn({ WeldedPrev, WeldedPrevPrev, WeldedCur, EdgeTID });
273     Вызывает AddTriFn(FIndex3i(CurOff.BaseVID, PrevOff.BaseVID, CurOff.SkirtVID), EdgeTID)
274     Вызывает AddTriFn(FIndex3i(CurOff.SkirtVID, PrevOff.BaseVID, PrevOff.SkirtVID), EdgeTID)
```

<a id="sym-1437058"></a>

## UE::Geometry::MeshNormals::ParallelHelpers::AtomicFloatFetchAdd

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 32 · function

```
void UE::Geometry::MeshNormals::ParallelHelpers::AtomicFloatFetchAdd(AtomicFloatType & Value,float ToAdd)
```

AST · строки 32–48

```
34 Объявляет — constexpr bool bHasAtomicFloatFetchAdd = requires(AtomicFloatType & AtomicFloat, float Param) { AtomicFloat.fetch_add(Param, std::memory_order_relaxed); };
38 Если (bHasAtomicFloatFetchAdd)
40   Вызывает Value.fetch_add(ToAdd, std::memory_order_relaxed)
42 Иначе
45   Объявляет — float Old = Value.load();
46   Цикл с условием — while (!Value.compare_exchange_weak(Old, Old + ToAdd, std::memory_order_relaxed))
```

<a id="sym-1437059"></a>

## UE::Geometry::MeshNormals::ParallelHelpers::AtomicIncrement

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 55 · function

```
void UE::Geometry::MeshNormals::ParallelHelpers::AtomicIncrement(IntType & Value,std::memory_order MemoryOrder)
```

AST · строки 55–62

```
57 Ветка препроцессора — #if defined(__cpp_lib_atomic_ref)
58   Вызывает std::atomic_ref<IntType>(Value).fetch_add(1, MemoryOrder)
59   Ветка препроцессора — #else
60     Вызывает FPlatformAtomics::InterlockedIncrement(&Value)
```

<a id="sym-1437060"></a>

## UE::Geometry::MeshNormals::ParallelHelpers::AtomicDecrement

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 69 · function

```
void UE::Geometry::MeshNormals::ParallelHelpers::AtomicDecrement(IntType & Value,std::memory_order MemoryOrder)
```

AST · строки 69–76

```
71 Ветка препроцессора — #if defined(__cpp_lib_atomic_ref)
72   Вызывает std::atomic_ref<IntType>(Value).fetch_sub(1, MemoryOrder)
73   Ветка препроцессора — #else
74     Вызывает FPlatformAtomics::InterlockedDecrement(&Value)
```

<a id="sym-1437061"></a>

## UE::Geometry::MeshNormals::ParallelHelpers::FVertexNormalLinearAllocator::Malloc

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 87 · function

```
void * UE::Geometry::MeshNormals::ParallelHelpers::FVertexNormalLinearAllocator::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 87–90

```
89 Возвращает TConcurrentLinearAllocator<FVertexNormalDeviceBlockAllocationTag>::Malloc(Size, Alignment)
```

<a id="sym-1437062"></a>

## UE::Geometry::MeshNormals::ParallelHelpers::FVertexNormalLinearAllocator::Free

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 92 · function

```
void UE::Geometry::MeshNormals::ParallelHelpers::FVertexNormalLinearAllocator::Free(void * Pointer)
```

AST · строки 92–95

```
94 Вызывает TConcurrentLinearAllocator<FVertexNormalDeviceBlockAllocationTag>::Free(Pointer)
```

<a id="sym-1437063"></a>

## UE::Geometry::MeshNormals::ComputeVertexNormals

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 107 · function

```
void UE::Geometry::MeshNormals::ComputeVertexNormals(const MeshType & Mesh,NormalsArrayType & OutNormals,bool bRequireDeterministicNormals=true)
```

AST · строки 107–224

```
109 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GeometryCore::MeshNormals::RecomputeNormals)
110 Вызывает check(Mesh.MaxVertexID() == OutNormals.Num())
112 Если (bRequireDeterministicNormals)
114   Объявляет — TArray<UE::TConsumeAllMpmcQueue<TPair<int, FVector3f>, ParallelHelpers::FVertexNormalLinearAllocator>> VertexNormalsToSum;
115   Вызывает VertexNormalsToSum.SetNum(Mesh.MaxVertexID())
118   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GeometryCore::MeshNormals::Tri_Normal_Parallel)
119   Вызывает ParallelFor(Mesh.MaxTriangleID(), [&](int TriangleID) { if (!Mesh.IsTriangle(TriangleID)) { return; } const FIndex3i Triangle = Mesh.GetTriangle(TriangleID); FVector3d A, B, C; Mesh.GetTriVertices(TriangleID, A, B, C); double TriArea; const FVector3f TriNormal = FVector3f(VectorUtil::NormalArea(A, B, C, TriArea)); FVector3f TriWeights = FVector3f(VectorUtil::TriangleInternalAngles(A, B, C) * TriArea); for (int VertIndex = 0; VertIndex < 3; ++VertIndex) { const int VertexID = Triangle[VertIndex]; const int ElementID = 3 * VertexID; const float VertexWeight = TriWeights[VertIndex]; const FVector3f Normal = TriNormal * VertexWeight; VertexNormalsToSum[VertexID].ProduceItem(TPair<int, FVector3f>(TriangleID, Normal)); } })
146   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GeometryCore::MeshNormals::Average)
147   Вызывает ParallelFor(Mesh.MaxVertexID(), [&](int VertexID) { if (!Mesh.IsVertex(VertexID)) { return; } TArray<TPair<int, FVector3f>, TInlineAllocator<8>> VertexNormals; VertexNormalsToSum[VertexID].ConsumeAllLifo([&](TPair<int, FVector3f>&& Item) { VertexNormals.Add(Item); }); VertexNormals.Sort([](const TPair<int, FVector3f>& A, const TPair<int, FVector3f>& B) { return A.Key < B.Key; }); const FVector3f Normal = Algo::Accumulate(VertexNormals, FVector3f::ZeroVector, [](FVector3f Result, const TPair<int, FVector3f>& Normal) -> FVector3f { return Result + Normal.Value; } ); OutNormals[VertexID] = FVector3f(Normalized(Normal)); })
172 Иначе
174   Объявляет — TArray<std::atomic<float>> VertexNormals;
175   Вызывает VertexNormals.SetNumZeroed(Mesh.MaxVertexID() * 3)
178   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GeometryCore::MeshNormals::Tri_Normal_Parallel)
179   Вызывает ParallelFor(Mesh.MaxTriangleID(), [&](int TriangleID) { if (!Mesh.IsTriangle(TriangleID)) { return; } const FIndex3i Triangle = Mesh.GetTriangle(TriangleID); FVector3d A, B, C; Mesh.GetTriVertices(TriangleID, A, B, C); double TriArea; const FVector3f TriNormal = FVector3f(VectorUtil::NormalArea(A, B, C, TriArea)); FVector3f TriWeights = FVector3f(VectorUtil::TriangleInternalAngles(A, B, C) * TriArea); for (int VertIndex = 0; VertIndex < 3; ++VertIndex) { const int VertexID = Triangle[VertIndex]; const int ElementID = 3 * VertexID; const float VertexWeight = TriWeights[VertIndex]; const FVector3f Normal = TriNormal * VertexWeight; for (int FloatIndex = 0; FloatIndex < 3; ++FloatIndex) { ParallelHelpers::AtomicFloatFetchAdd(VertexNormals[ElementID + FloatIndex], Normal[FloatIndex]); } } })
210   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GeometryCore::MeshNormals::Average)
211   Вызывает ParallelFor(Mesh.MaxVertexID(), [&](int VertexID) { if (!Mesh.IsVertex(VertexID)) { return; } const FVector3f Normal(VertexNormals[VertexID * 3], VertexNormals[VertexID * 3 + 1], VertexNormals[VertexID * 3 + 2]); OutNormals[VertexID] = Normalized(Normal); })
```

<a id="sym-1437064"></a>

## UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40102

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 120 · function

```
UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40102(int TriangleID)
```

Лямбда AST · строки 120–143

```
119 Захват лямбды — [&]
121 Если (!Mesh.IsTriangle(TriangleID))
123   Завершает вызов без значения
126 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriangleID);
127 Объявляет — FVector3d A, B, C;
128 Вызывает Mesh.GetTriVertices(TriangleID, A, B, C)
129 Объявляет — double TriArea;
130 Объявляет — const FVector3f TriNormal = FVector3f(VectorUtil::NormalArea(A, B, C, TriArea));
131 Объявляет — FVector3f TriWeights = FVector3f(VectorUtil::TriangleInternalAngles(A, B, C) * TriArea);
133 Цикл — for (int VertIndex = 0; VertIndex < 3; ++VertIndex)
135   Объявляет — const int VertexID = Triangle[VertIndex];
136   Объявляет — const int ElementID = 3 * VertexID;
138   Объявляет — const float VertexWeight = TriWeights[VertIndex];
139   Объявляет — const FVector3f Normal = TriNormal * VertexWeight;
141   Вызывает VertexNormalsToSum[VertexID].ProduceItem(TPair<int, FVector3f>(TriangleID, Normal))
```

<a id="sym-1437065"></a>

## UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40202

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 148 · function

```
UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40202(int VertexID)
```

Лямбда AST · строки 148–169

```
147 Захват лямбды — [&]
149 Если (!Mesh.IsVertex(VertexID))
151   Завершает вызов без значения
154 Объявляет — TArray<TPair<int, FVector3f>, TInlineAllocator<8>> VertexNormals;
155 Вызывает VertexNormalsToSum[VertexID].ConsumeAllLifo([&](TPair<int, FVector3f>&& Item) { VertexNormals.Add(Item); })
156 Вызывает VertexNormals.Sort([](const TPair<int, FVector3f>& A, const TPair<int, FVector3f>& B) { return A.Key < B.Key; })
161 Объявляет — const FVector3f Normal = Algo::Accumulate(VertexNormals, FVector3f::ZeroVector, [](FVector3f Result, const TPair<int, FVector3f>& Normal) -> FVector3f { return Result + Normal.Value; } );
168 Записывает в OutNormals[VertexID] значение FVector3f(Normalized(Normal))
```

<a id="sym-1437066"></a>

## UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40202::__anon99f1bae40302

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 155 · function

```
UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40202::__anon99f1bae40302(TPair<int, FVector3f>&& Item)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [&]
155 Вызывает VertexNormals.Add(Item)
```

<a id="sym-1437067"></a>

## UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40202::__anon99f1bae40402

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 157 · function

```
UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40202::__anon99f1bae40402(const TPair<int, FVector3f>& A, const TPair<int, FVector3f>& B)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — []
158 Возвращает A.Key < B.Key
```

<a id="sym-1437068"></a>

## UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40202::__anon99f1bae40502

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 163 · function

```
FVector3f UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40202::__anon99f1bae40502(FVector3f Result, const TPair<int, FVector3f>& Normal)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — []
164 Возвращает Result + Normal.Value
```

<a id="sym-1437069"></a>

## UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40602

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 180 · function

```
UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40602(int TriangleID)
```

Лямбда AST · строки 180–207

```
179 Захват лямбды — [&]
181 Если (!Mesh.IsTriangle(TriangleID))
183   Завершает вызов без значения
186 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriangleID);
187 Объявляет — FVector3d A, B, C;
188 Вызывает Mesh.GetTriVertices(TriangleID, A, B, C)
189 Объявляет — double TriArea;
190 Объявляет — const FVector3f TriNormal = FVector3f(VectorUtil::NormalArea(A, B, C, TriArea));
192 Объявляет — FVector3f TriWeights = FVector3f(VectorUtil::TriangleInternalAngles(A, B, C) * TriArea);
194 Цикл — for (int VertIndex = 0; VertIndex < 3; ++VertIndex)
196   Объявляет — const int VertexID = Triangle[VertIndex];
197   Объявляет — const int ElementID = 3 * VertexID;
199   Объявляет — const float VertexWeight = TriWeights[VertIndex];
200   Объявляет — const FVector3f Normal = TriNormal * VertexWeight;
202   Цикл — for (int FloatIndex = 0; FloatIndex < 3; ++FloatIndex)
204     Вызывает ParallelHelpers::AtomicFloatFetchAdd(VertexNormals[ElementID + FloatIndex], Normal[FloatIndex])
```

<a id="sym-1437070"></a>

## UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40702

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 212 · function

```
UE::Geometry::MeshNormals::ComputeVertexNormals::__anon99f1bae40702(int VertexID)
```

Лямбда AST · строки 212–221

```
211 Захват лямбды — [&]
213 Если (!Mesh.IsVertex(VertexID))
215   Завершает вызов без значения
218 Объявляет — const FVector3f Normal(VertexNormals[VertexID * 3], VertexNormals[VertexID * 3 + 1], VertexNormals[VertexID * 3 + 2]);
220 Записывает в OutNormals[VertexID] значение Normalized(Normal)
```

<a id="sym-1437071"></a>

## UE::Geometry::MeshNormals::ComputeWeldedVertexNormals

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 234 · function

```
void UE::Geometry::MeshNormals::ComputeWeldedVertexNormals(const MeshType & Mesh,TFunctionRef<int32 (int32)> VertexIDWeldMap,NormalsArrayType & OutNormals,bool bRequireDeterministicNormals=true)
```

AST · строки 234–284

```
237 Операция — struct FWeldMesh { FWeldMesh(const MeshType& InMesh, const TFunctionRef<int32(int32)>& InVertexIDWeldMap) : Mesh(&InMesh), VertexIDWeldMap(&InVertexIDWeldMap){} int32 MaxVertexID() const { return Mesh->MaxVertexID(); } int32 MaxTriangleID() const { return Mesh->MaxTriangleID(); } bool IsTriangle(int32 TID) const { return Mesh->IsTriangle(TID); } bool IsVertex(int32 VID) const { return Mesh->IsVertex(VID); } void GetTriVertices(int32 TID, FVector3d& A, FVector3d& B, FVector3d& C) const { return Mesh->GetTriVertices(TID, A, B, C); } FIndex3i GetTriangle(int32 TID) const { FIndex3i Tri = Mesh->GetTriangle(TID); Tri.A = (*VertexIDWeldMap)(Tri.A); Tri.B = (*VertexIDWeldMap)(Tri.B); Tri.C = (*VertexIDWeldMap)(Tri.C); return Tri; } private: const MeshType* Mesh; const TFunctionRef<int32(int32)>* VertexIDWeldMap; }
273 Объявляет — FWeldMesh WeldMesh(Mesh, VertexIDWeldMap);
274 Вызывает ComputeVertexNormals(WeldMesh, OutNormals, bRequireDeterministicNormals)
276 Вызывает ParallelFor(Mesh.MaxVertexID(), [&OutNormals, &VertexIDWeldMap](int32 Idx) { int32 WeldIdx = VertexIDWeldMap(Idx); if (WeldIdx > INDEX_NONE && WeldIdx != Idx) { OutNormals[Idx] = OutNormals[WeldIdx]; } })
```

<a id="sym-1437072"></a>

## UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::FWeldMesh

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 239 · function

```
UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::FWeldMesh(const MeshType & InMesh,const TFunctionRef<int32 (int32)> & InVertexIDWeldMap)
```

AST · строки 239–239

```
239 Инициализирует — : Mesh(&InMesh), VertexIDWeldMap(&InVertexIDWeldMap)
239 Пустое тело функции.
```

<a id="sym-1437073"></a>

## UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::MaxVertexID

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 241 · function

```
int32 UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::MaxVertexID() const
```

Возвращает результат Mesh->MaxVertexID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает Mesh->MaxVertexID()
```

<a id="sym-1437074"></a>

## UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::MaxTriangleID

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 245 · function

```
int32 UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::MaxTriangleID() const
```

Возвращает результат Mesh->MaxTriangleID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает Mesh->MaxTriangleID()
```

<a id="sym-1437075"></a>

## UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::IsTriangle

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 249 · function

```
bool UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::IsTriangle(int32 TID) const
```

Возвращает результат Mesh->IsTriangle с аргументами TID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает Mesh->IsTriangle(TID)
```

<a id="sym-1437076"></a>

## UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::IsVertex

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 253 · function

```
bool UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::IsVertex(int32 VID) const
```

Возвращает результат Mesh->IsVertex с аргументами VID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает Mesh->IsVertex(VID)
```

<a id="sym-1437077"></a>

## UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::GetTriVertices

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 257 · function

```
void UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::GetTriVertices(int32 TID,FVector3d & A,FVector3d & B,FVector3d & C) const
```

Возвращает результат Mesh->GetTriVertices с аргументами TID, A, B, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает Mesh->GetTriVertices(TID, A, B, C)
```

<a id="sym-1437078"></a>

## UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::GetTriangle

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 261 · function

```
FIndex3i UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::FWeldMesh::GetTriangle(int32 TID) const
```

AST · строки 261–268

```
263 Объявляет — FIndex3i Tri = Mesh->GetTriangle(TID);
264 Записывает в Tri.A значение (*VertexIDWeldMap)(Tri.A)
265 Записывает в Tri.B значение (*VertexIDWeldMap)(Tri.B)
266 Записывает в Tri.C значение (*VertexIDWeldMap)(Tri.C)
267 Возвращает Tri
```

<a id="sym-1437079"></a>

## UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::__anon99f1bae40802

Source/Runtime/GeometryCore/Public/MeshAdapter/MeshVertexNormals.h, строка 277 · function

```
UE::Geometry::MeshNormals::ComputeWeldedVertexNormals::__anon99f1bae40802(int32 Idx)
```

Лямбда AST · строки 277–283

```
276 Захват лямбды — [&OutNormals, &VertexIDWeldMap]
278 Объявляет — int32 WeldIdx = VertexIDWeldMap(Idx);
279 Если (WeldIdx > INDEX_NONE && WeldIdx != Idx)
281   Записывает в OutNormals[Idx] значение OutNormals[WeldIdx]
```

<a id="sym-1437080"></a>

## MeshAdapterTransforms::Translate

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 31 · function

```
void MeshAdapterTransforms::Translate(TriangleMeshType & Mesh,const FVector3d & Translation)
```

AST · строки 31–41

```
33 Объявляет — int NumVertices = Mesh.MaxVertexID();
34 Вызывает ParallelFor(NumVertices, [&](int vid) { if (Mesh.IsVertex(vid)) { Mesh.SetVertex(vid, Mesh.GetVertex(vid) + Translation); } })
```

<a id="sym-1437081"></a>

## MeshAdapterTransforms::Translate::__anon81953cdd0102

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 35 · function

```
MeshAdapterTransforms::Translate::__anon81953cdd0102(int vid)
```

Лямбда AST · строки 35–40

```
34 Захват лямбды — [&]
36 Если (Mesh.IsVertex(vid))
38   Вызывает Mesh.SetVertex(vid, Mesh.GetVertex(vid) + Translation)
```

<a id="sym-1437082"></a>

## MeshAdapterTransforms::WorldToFrameCoords

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 47 · function

```
void MeshAdapterTransforms::WorldToFrameCoords(TriangleMeshType & Mesh,const FFrame3d & Frame)
```

AST · строки 47–71

```
49 Объявляет — int NumVertices = Mesh.MaxVertexID();
50 Вызывает ParallelFor(NumVertices, [&](int vid) { if (Mesh.IsVertex(vid)) { FVector3d Position = Mesh.GetVertex(vid); Mesh.SetVertex(vid, Frame.ToFramePoint(Position)); } })
59 Если (Mesh.HasNormals())
61   Объявляет — int NumNormals = Mesh.MaxNormalID();
62   Вызывает ParallelFor(NumNormals, [&](int elemid) { if (Mesh.IsNormal(elemid)) { FVector3f Normal = Mesh.GetNormal(elemid); Mesh.SetNormal(elemid, (FVector3f)Frame.ToFrameVector((FVector3d)Normal)); } })
```

<a id="sym-1437083"></a>

## MeshAdapterTransforms::WorldToFrameCoords::__anon81953cdd0202

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 51 · function

```
MeshAdapterTransforms::WorldToFrameCoords::__anon81953cdd0202(int vid)
```

Лямбда AST · строки 51–57

```
50 Захват лямбды — [&]
52 Если (Mesh.IsVertex(vid))
54   Объявляет — FVector3d Position = Mesh.GetVertex(vid);
55   Вызывает Mesh.SetVertex(vid, Frame.ToFramePoint(Position))
```

<a id="sym-1437084"></a>

## MeshAdapterTransforms::WorldToFrameCoords::__anon81953cdd0302

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 63 · function

```
MeshAdapterTransforms::WorldToFrameCoords::__anon81953cdd0302(int elemid)
```

Лямбда AST · строки 63–69

```
62 Захват лямбды — [&]
64 Если (Mesh.IsNormal(elemid))
66   Объявляет — FVector3f Normal = Mesh.GetNormal(elemid);
67   Вызывает Mesh.SetNormal(elemid, (FVector3f)Frame.ToFrameVector((FVector3d)Normal))
```

<a id="sym-1437085"></a>

## MeshAdapterTransforms::FrameCoordsToWorld

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 77 · function

```
void MeshAdapterTransforms::FrameCoordsToWorld(TriangleMeshType & Mesh,const FFrame3d & Frame)
```

AST · строки 77–101

```
79 Объявляет — int NumVertices = Mesh.MaxVertexID();
80 Вызывает ParallelFor(NumVertices, [&](int vid) { if (Mesh.IsVertex(vid)) { FVector3d Position = Mesh.GetVertex(vid); Mesh.SetVertex(vid, Frame.FromFramePoint(Position)); } })
89 Если (Mesh.HasNormals())
91   Объявляет — int NumNormals = Mesh.MaxNormalID();
92   Вызывает ParallelFor(NumNormals, [&](int elemid) { if (Mesh.IsNormal(elemid)) { FVector3f Normal = Mesh.GetNormal(elemid); Mesh.SetNormal(elemid, (FVector3f)Frame.FromFrameVector((FVector3d)Normal)); } })
```

<a id="sym-1437086"></a>

## MeshAdapterTransforms::FrameCoordsToWorld::__anon81953cdd0402

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 81 · function

```
MeshAdapterTransforms::FrameCoordsToWorld::__anon81953cdd0402(int vid)
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — [&]
82 Если (Mesh.IsVertex(vid))
84   Объявляет — FVector3d Position = Mesh.GetVertex(vid);
85   Вызывает Mesh.SetVertex(vid, Frame.FromFramePoint(Position))
```

<a id="sym-1437087"></a>

## MeshAdapterTransforms::FrameCoordsToWorld::__anon81953cdd0502

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 93 · function

```
MeshAdapterTransforms::FrameCoordsToWorld::__anon81953cdd0502(int elemid)
```

Лямбда AST · строки 93–99

```
92 Захват лямбды — [&]
94 Если (Mesh.IsNormal(elemid))
96   Объявляет — FVector3f Normal = Mesh.GetNormal(elemid);
97   Вызывает Mesh.SetNormal(elemid, (FVector3f)Frame.FromFrameVector((FVector3d)Normal))
```

<a id="sym-1437088"></a>

## MeshAdapterTransforms::ApplyTransform

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 109 · function

```
void MeshAdapterTransforms::ApplyTransform(TriangleMeshType & Mesh,const FTransformSRT3d & Transform)
```

AST · строки 109–134

```
111 Объявляет — int NumVertices = Mesh.MaxVertexID();
112 Вызывает ParallelFor(NumVertices, [&](int vid) { if (Mesh.IsVertex(vid)) { FVector3d Position = Mesh.GetVertex(vid); Position = Transform.TransformPosition(Position); Mesh.SetVertex(vid, Position); } })
122 Если (Mesh.HasNormals())
124   Объявляет — int NumNormals = Mesh.MaxNormalID();
125   Вызывает ParallelFor(NumNormals, [&](int elemid) { if (Mesh.IsNormal(elemid)) { FVector3f Normal = Mesh.GetNormal(elemid); Mesh.SetNormal(elemid, (FVector3f)Transform.TransformNormal((FVector3d)Normal)); } })
```

<a id="sym-1437089"></a>

## MeshAdapterTransforms::ApplyTransform::__anon81953cdd0602

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 113 · function

```
MeshAdapterTransforms::ApplyTransform::__anon81953cdd0602(int vid)
```

Лямбда AST · строки 113–120

```
112 Захват лямбды — [&]
114 Если (Mesh.IsVertex(vid))
116   Объявляет — FVector3d Position = Mesh.GetVertex(vid);
117   Записывает в Position значение Transform.TransformPosition(Position)
118   Вызывает Mesh.SetVertex(vid, Position)
```

<a id="sym-1437090"></a>

## MeshAdapterTransforms::ApplyTransform::__anon81953cdd0702

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 126 · function

```
MeshAdapterTransforms::ApplyTransform::__anon81953cdd0702(int elemid)
```

Лямбда AST · строки 126–132

```
125 Захват лямбды — [&]
127 Если (Mesh.IsNormal(elemid))
129   Объявляет — FVector3f Normal = Mesh.GetNormal(elemid);
130   Вызывает Mesh.SetNormal(elemid, (FVector3f)Transform.TransformNormal((FVector3d)Normal))
```

<a id="sym-1437091"></a>

## MeshAdapterTransforms::ApplyTransformInverse

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 142 · function

```
void MeshAdapterTransforms::ApplyTransformInverse(TriangleMeshType & Mesh,const FTransformSRT3d & Transform)
```

AST · строки 142–167

```
144 Объявляет — int NumVertices = Mesh.MaxVertexID();
145 Вызывает ParallelFor(NumVertices, [&](int vid) { if (Mesh.IsVertex(vid)) { FVector3d Position = Mesh.GetVertex(vid); Position = Transform.InverseTransformPosition(Position); Mesh.SetVertex(vid, Position); } })
155 Если (Mesh.HasNormals())
157   Объявляет — int NumNormals = Mesh.MaxNormalID();
158   Вызывает ParallelFor(NumNormals, [&](int elemid) { if (Mesh.IsNormal(elemid)) { FVector3f Normal = Mesh.GetNormal(elemid); Mesh.SetNormal(elemid, (FVector3f)Transform.InverseTransformNormal((FVector3d)Normal)); } })
```

<a id="sym-1437092"></a>

## MeshAdapterTransforms::ApplyTransformInverse::__anon81953cdd0802

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 146 · function

```
MeshAdapterTransforms::ApplyTransformInverse::__anon81953cdd0802(int vid)
```

Лямбда AST · строки 146–153

```
145 Захват лямбды — [&]
147 Если (Mesh.IsVertex(vid))
149   Объявляет — FVector3d Position = Mesh.GetVertex(vid);
150   Записывает в Position значение Transform.InverseTransformPosition(Position)
151   Вызывает Mesh.SetVertex(vid, Position)
```

<a id="sym-1437093"></a>

## MeshAdapterTransforms::ApplyTransformInverse::__anon81953cdd0902

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 159 · function

```
MeshAdapterTransforms::ApplyTransformInverse::__anon81953cdd0902(int elemid)
```

Лямбда AST · строки 159–165

```
158 Захват лямбды — [&]
160 Если (Mesh.IsNormal(elemid))
162   Объявляет — FVector3f Normal = Mesh.GetNormal(elemid);
163   Вызывает Mesh.SetNormal(elemid, (FVector3f)Transform.InverseTransformNormal((FVector3d)Normal))
```

<a id="sym-1437094"></a>

## MeshAdapterTransforms::ApplyTransform

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 175 · function

```
void MeshAdapterTransforms::ApplyTransform(TriangleMeshType & Mesh,TFunctionRef<FVector3d (const FVector3d &)> PositionTransform,TFunctionRef<FVector3f (const FVector3f &)> NormalTransform)
```

AST · строки 175–203

```
179 Объявляет — int NumVertices = Mesh.MaxVertexID();
180 Вызывает ParallelFor(NumVertices, [&](int vid) { if (Mesh.IsVertex(vid)) { FVector3d Position = Mesh.GetVertex(vid); Position = PositionTransform(Position); Mesh.SetVertex(vid, Position); } })
190 Если (Mesh.HasNormals())
192   Объявляет — int NumNormals = Mesh.MaxNormalID();
193   Вызывает ParallelFor(NumNormals, [&](int elemid) { if (Mesh.IsNormal(elemid)) { FVector3f Normal = Mesh.GetNormal(elemid); Normal = NormalTransform(Normal); Mesh.SetNormal(elemid, UE::Geometry::Normalized(Normal)); } })
```

<a id="sym-1437095"></a>

## MeshAdapterTransforms::ApplyTransform::__anon81953cdd0a02

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 181 · function

```
MeshAdapterTransforms::ApplyTransform::__anon81953cdd0a02(int vid)
```

Лямбда AST · строки 181–188

```
180 Захват лямбды — [&]
182 Если (Mesh.IsVertex(vid))
184   Объявляет — FVector3d Position = Mesh.GetVertex(vid);
185   Записывает в Position значение PositionTransform(Position)
186   Вызывает Mesh.SetVertex(vid, Position)
```

<a id="sym-1437096"></a>

## MeshAdapterTransforms::ApplyTransform::__anon81953cdd0b02

Source/Runtime/GeometryCore/Public/MeshAdapterTransforms.h, строка 194 · function

```
MeshAdapterTransforms::ApplyTransform::__anon81953cdd0b02(int elemid)
```

Лямбда AST · строки 194–201

```
193 Захват лямбды — [&]
195 Если (Mesh.IsNormal(elemid))
197   Объявляет — FVector3f Normal = Mesh.GetNormal(elemid);
198   Записывает в Normal значение NormalTransform(Normal)
199   Вызывает Mesh.SetNormal(elemid, UE::Geometry::Normalized(Normal))
```

<a id="sym-1437097"></a>

## UE::Geometry::FMeshBoundaryLoops::FMeshBoundaryLoops

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 63 · function

```
UE::Geometry::FMeshBoundaryLoops::FMeshBoundaryLoops()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1437098"></a>

## UE::Geometry::FMeshBoundaryLoops::FMeshBoundaryLoops

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 65 · function

```
UE::Geometry::FMeshBoundaryLoops::FMeshBoundaryLoops(const FDynamicMesh3 * MeshIn,bool bAutoCompute=true)
```

AST · строки 65–72

```
67 Записывает в Mesh значение MeshIn
68 Если (bAutoCompute)
70   Вызывает Compute()
```

<a id="sym-1437099"></a>

## UE::Geometry::FMeshBoundaryLoops::SetMesh

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 74 · function

```
void UE::Geometry::FMeshBoundaryLoops::SetMesh(const FDynamicMesh3 * MeshIn)
```

Выполняет присваивание Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в Mesh значение MeshIn
```

<a id="sym-1437100"></a>

## UE::Geometry::FMeshBoundaryLoops::Compute

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 81 · prototype

```
bool UE::Geometry::FMeshBoundaryLoops::Compute()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433616)

Комментарий исходника

```
Find the set of boundary EdgeLoops and EdgeSpans.
.SpanBehavior and .FailureBehavior control what happens if we run into problem cases
@return false if errors occurred, in this case output set is incomplete
```

<a id="sym-1437101"></a>

## UE::Geometry::FMeshBoundaryLoops::GetLoopCount

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 86 · function

```
int UE::Geometry::FMeshBoundaryLoops::GetLoopCount() const
```

Возвращает результат Loops.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Loops.Num()
```

<a id="sym-1437102"></a>

## UE::Geometry::FMeshBoundaryLoops::GetSpanCount

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 92 · function

```
int UE::Geometry::FMeshBoundaryLoops::GetSpanCount() const
```

Возвращает результат Spans.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Spans.Num()
```

<a id="sym-1437103"></a>

## UE::Geometry::FMeshBoundaryLoops::operator []

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 98 · function

```
const FEdgeLoop & UE::Geometry::FMeshBoundaryLoops::operator [](int Index) const
```

Возвращает результат индексирования Loops значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Loops.

Границы Ctags · строки 98–101

```
100 Возвращает Loops[Index]
```

<a id="sym-1437104"></a>

## UE::Geometry::FMeshBoundaryLoops::GetMaxVerticesLoopIndex

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 105 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::GetMaxVerticesLoopIndex() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433611)

Комментарий исходника

```
@return index of loop with maximum number of vertices
```

<a id="sym-1437105"></a>

## UE::Geometry::FMeshBoundaryLoops::GetLongestLoopIndex

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 108 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::GetLongestLoopIndex() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433612)

Комментарий исходника

```
@return index of loop with longest arc length, or -1 if no loops
```

<a id="sym-1437106"></a>

## UE::Geometry::FMeshBoundaryLoops::FindVertexInLoop

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 113 · prototype

```
FIndex2i UE::Geometry::FMeshBoundaryLoops::FindVertexInLoop(int VertexID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433613)

Комментарий исходника

```
@return pair (LoopIndex,VertexIndexInLoop) of VertexID in EdgeLoops, or FIndex2i::Invalid if not found
```

<a id="sym-1437107"></a>

## UE::Geometry::FMeshBoundaryLoops::FindLoopContainingVertex

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 118 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::FindLoopContainingVertex(int VertexID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433614)

Комментарий исходника

```
@return index of loop that contains vertex, or -1 if not found
```

<a id="sym-1437108"></a>

## UE::Geometry::FMeshBoundaryLoops::FindLoopContainingEdge

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 123 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::FindLoopContainingEdge(int EdgeID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433615)

Комментарий исходника

```
@return index of loop that contains edge, or -1 if not found
```

<a id="sym-1437109"></a>

## UE::Geometry::FMeshBoundaryLoops::FindLoopTrianglesHint

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 128 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::FindLoopTrianglesHint(const TArray<int> & BorderHintTris) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433626)

Комментарий исходника

```
@return index of loop that best matches input triangles, or -1 if not found
```

<a id="sym-1437110"></a>

## UE::Geometry::FMeshBoundaryLoops::FindLoopEdgesHint

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 133 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::FindLoopEdgesHint(const TSet<int> & BorderHintEdges) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433627)

Комментарий исходника

```
@return index of loop that best matches input edges, or -1 if not found
```

<a id="sym-1437111"></a>

## UE::Geometry::FMeshBoundaryLoops::FindSpanContainingEdge

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 138 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::FindSpanContainingEdge(int EdgeID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433628)

Комментарий исходника

```
@return index of span that contains edge, or -1 if not found
```

<a id="sym-1437112"></a>

## UE::Geometry::FMeshBoundaryLoops::GetVertexNormal

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 147 · prototype

```
FVector3d UE::Geometry::FMeshBoundaryLoops::GetVertexNormal(int vid)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433617)

Комментарий исходника

```
[TODO] cache this : a dictionary? we will not need very many, but we will
need each multiple times!
```

<a id="sym-1437113"></a>

## UE::Geometry::FMeshBoundaryLoops::FindLeftTurnEdge

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 152 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::FindLeftTurnEdge(int incoming_e,int bowtie_v,TArray<int> & bdry_edges,int bdry_edges_count,TArray<bool> & used_edges)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433618)

Комментарий исходника

```
ok, bdry_edges[0...bdry_edges_count] contains the boundary edges coming out of bowtie_v.
We want to pick the best one to continue the loop that came in to bowtie_v on incoming_e.
If the loops are all sane, then we will get the smallest loops by "turning left" at bowtie_v.
```

<a id="sym-1437114"></a>

## UE::Geometry::FMeshBoundaryLoops::ExtractSubloops

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 164 · prototype

```
bool UE::Geometry::FMeshBoundaryLoops::ExtractSubloops(TArray<int> & loopV,TArray<int> & loopE,TArray<int> & bowties,Subloops & SubloopsOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433619)

Комментарий исходника

```
This is called when loopV contains one or more "bowtie" vertices.
These vertices *might* be duplicated in loopV (but not necessarily)
If they are, we have to break loopV into subloops that don't contain duplicates.
```

<a id="sym-1437115"></a>

## UE::Geometry::FMeshBoundaryLoops::IsSimpleBowtieLoop

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 181 · prototype

```
bool UE::Geometry::FMeshBoundaryLoops::IsSimpleBowtieLoop(const TArray<int> & LoopVerts,const TArray<int> & BowtieVerts,int BowtieVertex,int & start_i,int & end_i)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433620)

Комментарий исходника

```
Check if the loop from bowtieV to bowtieV inside loopV contains any other bowtie verts.
Also returns start and end indices in loopV of "clean" loop
Note that start may be < end, if the "clean" loop wraps around the end
```

<a id="sym-1437116"></a>

## UE::Geometry::FMeshBoundaryLoops::IsSimplePath

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 184 · prototype

```
bool UE::Geometry::FMeshBoundaryLoops::IsSimplePath(const TArray<int> & LoopVerts,const TArray<int> & BowtieVerts,int BowtieVertex,int i1,int i2)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433621)

Комментарий исходника

```
check if forward path from loopV[i1] to loopV[i2] contains any bowtie verts other than bowtieV
```

<a id="sym-1437117"></a>

## UE::Geometry::FMeshBoundaryLoops::ExtractSpan

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 189 · prototype

```
void UE::Geometry::FMeshBoundaryLoops::ExtractSpan(TArray<int> & Loop,int i0,int i1,bool bMarkInvalid,TArray<int> & OutSpan)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433622)

Комментарий исходника

```
Read out the span from loop[i0] to loop [i1-1] into an array.
If bMarkInvalid, then these values are set to -1 in loop
```

<a id="sym-1437118"></a>

## UE::Geometry::FMeshBoundaryLoops::CountSpan

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 192 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::CountSpan(const TArray<int> & Loop,int i0,int i1)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433623)

Комментарий исходника

```
count number of valid vertices in l between loop[i0] and loop[i1-1]
```

<a id="sym-1437119"></a>

## UE::Geometry::FMeshBoundaryLoops::FindIndex

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 195 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::FindIndex(const TArray<int> & Loop,int Start,int Item)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433624)

Комментарий исходника

```
find the index of item in loop, starting at start index
```

<a id="sym-1437120"></a>

## UE::Geometry::FMeshBoundaryLoops::CountInList

Source/Runtime/GeometryCore/Public/MeshBoundaryLoops.h, строка 198 · prototype

```
int UE::Geometry::FMeshBoundaryLoops::CountInList(const TArray<int> & Loop,int Item)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433625)

Комментарий исходника

```
count number of times item appears in loop
```

<a id="sym-1437121"></a>

## UE::Geometry::TMeshQueries::TMeshQueries

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 23 · prototype

```
UE::Geometry::TMeshQueries::TMeshQueries()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1437122"></a>

## UE::Geometry::TMeshQueries::TriangleDistance

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 28 · function

```
FDistPoint3Triangle3d UE::Geometry::TMeshQueries::TriangleDistance(const TriangleMeshType & Mesh,int TriIdx,FVector3d Point)
```

AST · строки 28–36

```
30 Вызывает check(Mesh.IsTriangle(TriIdx))
31 Объявляет — FTriangle3d tri;
32 Вызывает Mesh.GetTriVertices(TriIdx, tri.V[0], tri.V[1], tri.V[2])
33 Объявляет — FDistPoint3Triangle3d q(Point, tri);
34 Вызывает q.GetSquared()
35 Возвращает q
```

<a id="sym-1437123"></a>

## UE::Geometry::TMeshQueries::TriangleIntersection

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 41 · function

```
FIntrRay3Triangle3d UE::Geometry::TMeshQueries::TriangleIntersection(const TriangleMeshType & Mesh,int TriIdx,const FRay3d & Ray)
```

AST · строки 41–49

```
43 Вызывает check(Mesh.IsTriangle(TriIdx))
44 Объявляет — FTriangle3d tri;
45 Вызывает Mesh.GetTriVertices(TriIdx, tri.V[0], tri.V[1], tri.V[2])
46 Объявляет — FIntrRay3Triangle3d q(Ray, tri);
47 Вызывает q.Find()
48 Возвращает q
```

<a id="sym-1437124"></a>

## UE::Geometry::TMeshQueries::GetTriCentroid

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 57 · function

```
FVector3d UE::Geometry::TMeshQueries::GetTriCentroid(const TriangleMeshType & Mesh,int TriIdx)
```

AST · строки 57–62

```
59 Объявляет — FTriangle3d Triangle;
60 Вызывает Mesh.GetTriVertices(TriIdx, Triangle.V[0], Triangle.V[1], Triangle.V[2])
61 Возвращает Triangle.Centroid()
```

<a id="sym-1437125"></a>

## UE::Geometry::TMeshQueries::GetTriNormalAreaCentroid

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 72 · function

```
void UE::Geometry::TMeshQueries::GetTriNormalAreaCentroid(const TriangleMeshType & Mesh,int TriIdx,FVector3d & Normal,double & Area,FVector3d & Centroid)
```

AST · строки 72–78

```
74 Объявляет — FTriangle3d Triangle;
75 Вызывает Mesh.GetTriVertices(TriIdx, Triangle.V[0], Triangle.V[1], Triangle.V[2])
76 Записывает в Centroid значение Triangle.Centroid()
77 Записывает в Normal значение VectorUtil::NormalArea(Triangle.V[0], Triangle.V[1], Triangle.V[2], Area)
```

<a id="sym-1437126"></a>

## UE::Geometry::TMeshQueries::GetMeshVerticesCentroid

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 83 · function

```
FVector3d UE::Geometry::TMeshQueries::GetMeshVerticesCentroid(const TriangleMeshType & Mesh)
```

AST · строки 83–99

```
85 Объявляет — FVector3d Centroid(0, 0, 0);
86 Цикл — for (int VertIdx = 0; VertIdx < Mesh.MaxVertexID(); VertIdx++)
88   Если (Mesh.IsVertex(VertIdx))
90     Обновляет Centroid операцией += с Mesh.GetVertex(VertIdx)
93 Объявляет — int NumVertices = Mesh.VertexCount();
94 Если (NumVertices > 0)
96   Обновляет Centroid операцией /= с (double)NumVertices
98 Возвращает Centroid
```

<a id="sym-1437127"></a>

## UE::Geometry::TMeshQueries::GetVolumeNonWatertight

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 107 · function

```
double UE::Geometry::TMeshQueries::GetVolumeNonWatertight(const TriangleMeshType & Mesh,double DimScaleFactor=1)
```

AST · строки 107–131

```
109 Объявляет — double Volume = 0.0;
111 Объявляет — FVector3d RefPt = GetMeshVerticesCentroid(Mesh);
112 Цикл — for (int TriIdx = 0; TriIdx < Mesh.MaxTriangleID(); TriIdx++)
114   Если (!Mesh.IsTriangle(TriIdx))
116     Переходит к следующей итерации — continue;
119   Объявляет — FVector3d V0, V1, V2;
120   Вызывает Mesh.GetTriVertices(TriIdx, V0, V1, V2)
123   Объявляет — FVector3d V1mRef = (V1 - RefPt) * DimScaleFactor;
124   Объявляет — FVector3d V2mRef = (V2 - RefPt) * DimScaleFactor;
125   Объявляет — FVector3d N = V2mRef.Cross(V1mRef);
127   Обновляет Volume операцией += с ((V0-RefPt) * DimScaleFactor).Dot(N)
130 Возвращает Volume * (1.0 / 6.0)
```

<a id="sym-1437128"></a>

## UE::Geometry::TMeshQueries::GetVolumeArea

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 134 · function

```
FVector2d UE::Geometry::TMeshQueries::GetVolumeArea(const TriangleMeshType & Mesh)
```

AST · строки 134–161

```
136 Объявляет — double Volume = 0.0;
137 Объявляет — double Area = 0;
138 Цикл — for (int TriIdx = 0; TriIdx < Mesh.MaxTriangleID(); TriIdx++)
140   Если (!Mesh.IsTriangle(TriIdx))
142     Переходит к следующей итерации — continue;
145   Объявляет — FVector3d V0, V1, V2;
146   Вызывает Mesh.GetTriVertices(TriIdx, V0, V1, V2)
149   Объявляет — FVector3d V1mV0 = V1 - V0;
150   Объявляет — FVector3d V2mV0 = V2 - V0;
151   Объявляет — FVector3d N = V2mV0.Cross(V1mV0);
153   Обновляет Area операцией += с N.Length()
155   Объявляет — double tmp0 = V0.X + V1.X;
156   Объявляет — double f1x = tmp0 + V2.X;
157   Обновляет Volume операцией += с N.X * f1x
160 Возвращает FVector2d(Volume * (1.0/6.0), Area * .5f)
```

<a id="sym-1437129"></a>

## UE::Geometry::TMeshQueries::GetVolumeAreaCenter

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 163 · function

```
FVector2d UE::Geometry::TMeshQueries::GetVolumeAreaCenter(const TriangleMeshType & Mesh,FVector3d & OutCenterOfMass)
```

AST · строки 163–217

```
165 Объявляет — double Volume = 0.0;
166 Объявляет — double Area = 0;
167 Записывает в OutCenterOfMass значение FVector3d::ZeroVector
170 Объявляет — FVector3d RefVert = FVector3d::ZeroVector;
171 Цикл — for (int VertIdx = 0; VertIdx < Mesh.MaxVertexID(); ++VertIdx)
173   Если (Mesh.IsVertex(VertIdx))
175     Записывает в RefVert значение Mesh.GetVertex(VertIdx)
176     Выходит из ближайшего цикла или switch — break;
179 Цикл — for (int TriIdx = 0; TriIdx < Mesh.MaxTriangleID(); TriIdx++)
181   Если (!Mesh.IsTriangle(TriIdx))
183     Переходит к следующей итерации — continue;
186   Объявляет — FVector3d V0, V1, V2;
187   Вызывает Mesh.GetTriVertices(TriIdx, V0, V1, V2)
189   Обновляет V0 операцией -= с RefVert
190   Обновляет V1 операцией -= с RefVert
191   Обновляет V2 операцией -= с RefVert
194   Объявляет — FVector3d V1mV0 = V1 - V0;
195   Объявляет — FVector3d V2mV0 = V2 - V0;
196   Объявляет — FVector3d N = V2mV0.Cross(V1mV0);
197   Обновляет Area операцией += с N.Length()
199   Объявляет — FVector3d F1 = V0 + V1 + V2;
200   Объявляет — FVector3d F2( V0.X * V0.X + V1.X * (V0.X + V1.X) + V2.X * F1.X, V0.Y * V0.Y + V1.Y * (V0.Y + V1.Y) + V2.Y * F1.Y, V0.Z * V0.Z + V1.Z * (V0.Z + V1.Z) + V2.Z * F1.Z);
205   Обновляет Volume операцией += с N.X * F1.X
206   Обновляет OutCenterOfMass операцией += с N * F2
209 Если (Volume != 0.0)
211   Обновляет OutCenterOfMass операцией /= с (Volume * 4.0)
214 Обновляет OutCenterOfMass операцией += с RefVert
216 Возвращает FVector2d(Volume * (1.0 / 6.0), Area * .5)
```

<a id="sym-1437130"></a>

## UE::Geometry::TMeshQueries::GetVolumeArea

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 220 · function

```
FVector2d UE::Geometry::TMeshQueries::GetVolumeArea(const TriangleMeshType & Mesh,const TArray<int> & TriIndices)
```

AST · строки 220–247

```
222 Объявляет — double Volume = 0.0;
223 Объявляет — double Area = 0;
224 Перебор — for (int TriIdx : TriIndices)
226   Если (!Mesh.IsTriangle(TriIdx))
228     Переходит к следующей итерации — continue;
231   Объявляет — FVector3d V0, V1, V2;
232   Вызывает Mesh.GetTriVertices(TriIdx, V0, V1, V2)
235   Объявляет — FVector3d V1mV0 = V1 - V0;
236   Объявляет — FVector3d V2mV0 = V2 - V0;
237   Объявляет — FVector3d N = V2mV0.Cross(V1mV0);
239   Обновляет Area операцией += с N.Length()
241   Объявляет — double tmp0 = V0.X + V1.X;
242   Объявляет — double f1x = tmp0 + V2.X;
243   Обновляет Volume операцией += с N.X * f1x
246 Возвращает FVector2d(Volume * (1.0 / 6.0), Area * .5f)
```

<a id="sym-1437131"></a>

## UE::Geometry::TMeshQueries::GetTriBounds

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 249 · function

```
FAxisAlignedBox3d UE::Geometry::TMeshQueries::GetTriBounds(const TriangleMeshType & Mesh,int TID)
```

AST · строки 249–265

```
251 Объявляет — FIndex3i TriInds = Mesh.GetTriangle(TID);
252 Объявляет — FVector3d MinV, MaxV, V = (FVector3d)Mesh.GetVertex(TriInds.A);
253 Записывает в MinV значение MaxV = V
254 Цикл — for (int i = 1; i < 3; ++i)
256   Записывает в V значение (FVector3d)Mesh.GetVertex(TriInds[i])
257   Если (V.X < MinV.X)
257     Записывает в MinV.X значение V.X
258   Иначе
258     Если (V.X > MaxV.X)
258       Записывает в MaxV.X значение V.X
259   Если (V.Y < MinV.Y)
259     Записывает в MinV.Y значение V.Y
260   Иначе
260     Если (V.Y > MaxV.Y)
260       Записывает в MaxV.Y значение V.Y
261   Если (V.Z < MinV.Z)
261     Записывает в MinV.Z значение V.Z
262   Иначе
262     Если (V.Z > MaxV.Z)
262       Записывает в MaxV.Z значение V.Z
264 Возвращает FAxisAlignedBox3d(MinV, MaxV)
```

<a id="sym-1437132"></a>

## UE::Geometry::TMeshQueries::GetBounds

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 267 · function

```
FAxisAlignedBox3d UE::Geometry::TMeshQueries::GetBounds(const TriangleMeshType & Mesh)
```

AST · строки 267–278

```
269 Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
270 Цикл — for (int i = 0; i < Mesh.MaxVertexID(); ++i)
272   Если (Mesh.IsVertex(i))
274     Вызывает Bounds.Contain(Mesh.GetVertex(i))
277 Возвращает Bounds
```

<a id="sym-1437133"></a>

## UE::Geometry::TMeshQueries::GetTrianglesBounds

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 282 · function

```
FAxisAlignedBox3d UE::Geometry::TMeshQueries::GetTrianglesBounds(const TriangleMeshType & Mesh,const EnumerableTriListType & Triangles,const FTransform & Transform=FTransform::Identity)
```

AST · строки 282–300

```
287 Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
288 Перебор — for (int32 tid : Triangles)
290   Если (Mesh.IsTriangle(tid))
292     Объявляет — FVector3d A,B,C;
293     Вызывает Mesh.GetTriVertices(tid, A,B,C)
294     Вызывает Bounds.Contain(Transform.TransformPosition(A))
295     Вызывает Bounds.Contain(Transform.TransformPosition(B))
296     Вызывает Bounds.Contain(Transform.TransformPosition(C))
299 Возвращает Bounds
```

<a id="sym-1437134"></a>

## UE::Geometry::TMeshQueries::GetVerticesBounds

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 304 · function

```
FAxisAlignedBox3d UE::Geometry::TMeshQueries::GetVerticesBounds(const TriangleMeshType & Mesh,const EnumerableTriListType & Vertices,const FTransform & Transform=FTransform::Identity)
```

AST · строки 304–318

```
309 Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
310 Перебор — for (int32 vid : Vertices)
312   Если (Mesh.IsVertex(vid))
314     Вызывает Bounds.Contain( Transform.TransformPosition(Mesh.GetVertex(vid)) )
317 Возвращает Bounds
```

<a id="sym-1437135"></a>

## UE::Geometry::TMeshQueries::FindNearestTriangle_LinearSearch

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 321 · function

```
int UE::Geometry::TMeshQueries::FindNearestTriangle_LinearSearch(const TriangleMeshType & Mesh,const FVector3d & P)
```

AST · строки 321–335

```
323 Объявляет — int tNearest = IndexConstants::InvalidID;
324 Объявляет — double fNearestSqr = TNumericLimits<double>::Max();
325 Перебор — for (int TriIdx : Mesh.TriangleIndicesItr())
327   Объявляет — double distSqr = TriDistanceSqr(Mesh, TriIdx, P);
328   Если (distSqr < fNearestSqr)
330     Записывает в fNearestSqr значение distSqr
331     Записывает в tNearest значение TriIdx
334 Возвращает tNearest
```

<a id="sym-1437136"></a>

## UE::Geometry::TMeshQueries::FindNearestPoint_LinearSearch

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 340 · function

```
FVector3d UE::Geometry::TMeshQueries::FindNearestPoint_LinearSearch(const TriangleMeshType & Mesh,const FVector3d & P)
```

AST · строки 340–354

```
342 Объявляет — FVector3d NearestPoint = P;
343 Объявляет — double NearestSqr = TNumericLimits<double>::Max();
344 Перебор — for (int TriIdx : Mesh.TriangleIndicesItr())
346   Объявляет — FDistPoint3Triangle3d Query = TriangleDistance(Mesh, TriIdx, P);
347   Если (Query.GetSquared() < NearestSqr)
349     Записывает в NearestSqr значение Query.GetSquared()
350     Записывает в NearestPoint значение Query.ClosestTrianglePoint
353 Возвращает NearestPoint
```

<a id="sym-1437137"></a>

## UE::Geometry::TMeshQueries::TriDistanceSqr

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 361 · function

```
double UE::Geometry::TMeshQueries::TriDistanceSqr(const TriangleMeshType & Mesh,int TriIdx,const FVector3d & Point)
```

AST · строки 361–368

```
363 Объявляет — FTriangle3d Triangle;
364 Вызывает Mesh.GetTriVertices(TriIdx, Triangle.V[0], Triangle.V[1], Triangle.V[2])
366 Объявляет — FDistPoint3Triangle3d Distance(Point, Triangle);
367 Возвращает Distance.GetSquared()
```

<a id="sym-1437138"></a>

## UE::Geometry::TMeshQueries::FindHitTriangle_LinearSearch

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 371 · function

```
int UE::Geometry::TMeshQueries::FindHitTriangle_LinearSearch(const TriangleMeshType & Mesh,const FRay3d & Ray)
```

AST · строки 371–396

```
373 Объявляет — int tNearestID = IndexConstants::InvalidID;
374 Объявляет — double fNearestT = TNumericLimits<double>::Max();
375 Объявляет — FTriangle3d Triangle;
377 Цикл — for (int TriIdx = 0; TriIdx < Mesh.MaxTriangleID(); TriIdx++)
379   Если (!Mesh.IsTriangle(TriIdx))
381     Переходит к следующей итерации — continue;
383   Вызывает Mesh.GetTriVertices(TriIdx, Triangle.V[0], Triangle.V[1], Triangle.V[2])
384   Объявляет — FIntrRay3Triangle3d Query(Ray, Triangle);
385   Если (Query.Find())
387     Если (Query.RayParameter < fNearestT)
389       Записывает в fNearestT значение Query.RayParameter
390       Записывает в tNearestID значение TriIdx
395 Возвращает tNearestID
```

<a id="sym-1437139"></a>

## UE::Geometry::TMeshQueries::FindHitTriangles_LinearSearch

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 399 · function

```
void UE::Geometry::TMeshQueries::FindHitTriangles_LinearSearch(const TriangleMeshType & Mesh,const FRay3d & Ray,TArray<TPair<float,int>> & SortedHitTriangles)
```

AST · строки 399–418

```
401 Объявляет — FTriangle3d Triangle;
402 Вызывает SortedHitTriangles.Empty()
404 Перебор — for (int TriIdx : Mesh.TriangleIndicesItr())
406   Вызывает Mesh.GetTriVertices(TriIdx, Triangle.V[0], Triangle.V[1], Triangle.V[2])
407   Объявляет — FIntrRay3Triangle3d Query(Ray, Triangle);
408   Если (Query.Find())
410     Вызывает SortedHitTriangles.Emplace(Query.RayParameter, TriIdx)
414 Вызывает SortedHitTriangles.Sort([](const TPair<float, int>& A, const TPair<float, int>& B) { return A.Key < B.Key; })
```

<a id="sym-1437140"></a>

## UE::Geometry::TMeshQueries::FindHitTriangles_LinearSearch::__anone2ca3a6b0102

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 415 · function

```
UE::Geometry::TMeshQueries::FindHitTriangles_LinearSearch::__anone2ca3a6b0102(const TPair<float, int>& A, const TPair<float, int>& B)
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — []
416 Возвращает A.Key < B.Key
```

<a id="sym-1437141"></a>

## UE::Geometry::TMeshQueries::FindIntersectingTriangles_LinearSearch

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 424 · function

```
FIndex2i UE::Geometry::TMeshQueries::FindIntersectingTriangles_LinearSearch(const TriangleMeshType & Mesh1,const TriangleMeshType & Mesh2)
```

AST · строки 424–449

```
426 Цикл — for (int TI = 0; TI < Mesh1.MaxTriangleID(); TI++)
428   Если (!Mesh1.IsTriangle(TI))
430     Переходит к следующей итерации — continue;
432   Объявляет — FTriangle3d Tri1;
433   Вызывает Mesh1.GetTriVertices(TI, Tri1.V[0], Tri1.V[1], Tri1.V[2])
434   Цикл — for (int TJ = 0; TJ < Mesh2.MaxTriangleID(); TJ++)
436     Если (!Mesh2.IsTriangle(TJ))
438       Переходит к следующей итерации — continue;
440     Объявляет — FTriangle3d Tri2;
441     Вызывает Mesh2.GetTriVertices(TJ, Tri2.V[0], Tri2.V[1], Tri2.V[2])
442     Если (FIntrTriangle3Triangle3d::Intersects(Tri1, Tri2))
444       Возвращает FIndex2i(TI, TJ)
448 Возвращает FIndex2i::Invalid()
```

<a id="sym-1437142"></a>

## UE::Geometry::TMeshQueries::RayTriangleIntersection

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 455 · function

```
FIntrRay3Triangle3d UE::Geometry::TMeshQueries::RayTriangleIntersection(const TriangleMeshType & Mesh,int TriIdx,const RayType & Ray)
```

AST · строки 455–463

```
457 Объявляет — FTriangle3d Triangle;
458 Вызывает Mesh.GetTriVertices(TriIdx, Triangle.V[0], Triangle.V[1], Triangle.V[2])
460 Объявляет — TIntrRay3Triangle3<double, RayType> Query(Ray, Triangle);
461 Вызывает Query.Find()
462 Возвращает Query
```

<a id="sym-1437143"></a>

## UE::Geometry::TMeshQueries::GetAllEdgeLengths

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 469 · function

```
void UE::Geometry::TMeshQueries::GetAllEdgeLengths(const TriangleMeshType & Mesh,TArray<double> & Lengths,double & TotalLength)
```

AST · строки 469–480

```
471 Вызывает Lengths.Init(-1.0, Mesh.MaxEdgeID())
472 Записывает в TotalLength значение 0.0
473 Перебор — for (const int32 EdgeID : Mesh.EdgeIndicesItr())
475   Объявляет — FVector3d vA, vB;
476   Вызывает Mesh.GetEdgeV(EdgeID, vA, vB)
477   Записывает в Lengths[EdgeID] значение (vA - vB).Length()
478   Обновляет TotalLength операцией += с Lengths[EdgeID]
```

<a id="sym-1437144"></a>

## UE::Geometry::TMeshQueries::AverageEdgeLength

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 483 · function

```
double UE::Geometry::TMeshQueries::AverageEdgeLength(const TriangleMeshType & Mesh)
```

AST · строки 483–498

```
485 Если (Mesh.EdgeCount() == 0)
487   Возвращает 0.0
490 Объявляет — double SumLengths = Algo::TransformAccumulate(Mesh.EdgeIndicesItr(), [&Mesh](int EdgeIndex) -> double { FVector3d vA, vB; Mesh.GetEdgeV(EdgeIndex, vA, vB); return (vA - vB).Length(); }, 0.0);
497 Возвращает SumLengths / Mesh.EdgeCount()
```

<a id="sym-1437145"></a>

## UE::Geometry::TMeshQueries::AverageEdgeLength::__anone2ca3a6b0202

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 491 · function

```
double UE::Geometry::TMeshQueries::AverageEdgeLength::__anone2ca3a6b0202(int EdgeIndex)
```

Лямбда AST · строки 491–495

```
490 Захват лямбды — [&Mesh]
492 Объявляет — FVector3d vA, vB;
493 Вызывает Mesh.GetEdgeV(EdgeIndex, vA, vB)
494 Возвращает (vA - vB).Length()
```

<a id="sym-1437146"></a>

## UE::Geometry::TMeshQueries::MaxEdgeLength

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 501 · function

```
double UE::Geometry::TMeshQueries::MaxEdgeLength(const TriangleMeshType & Mesh)
```

AST · строки 501–512

```
503 Объявляет — double MaxLength = 0.0;
504 Перебор — for (auto EdgeID : Mesh.EdgeIndicesItr())
506   Объявляет — FVector3d vA, vB;
507   Вызывает Mesh.GetEdgeV(EdgeID, vA, vB)
508   Записывает в MaxLength значение FMath::Max(MaxLength, (vA - vB).Length())
511 Возвращает MaxLength
```

<a id="sym-1437147"></a>

## UE::Geometry::TMeshQueries::MinEdgeLength

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 515 · function

```
double UE::Geometry::TMeshQueries::MinEdgeLength(const TriangleMeshType & Mesh)
```

AST · строки 515–531

```
517 Если (Mesh.EdgeCount() == 0)
519   Возвращает 0.0
522 Объявляет — double MinLength = FMathd::MaxReal;
523 Перебор — for (auto EdgeID : Mesh.EdgeIndicesItr())
525   Объявляет — FVector3d vA, vB;
526   Вызывает Mesh.GetEdgeV(EdgeID, vA, vB)
527   Записывает в MinLength значение FMath::Min(MinLength, (vA - vB).Length())
530 Возвращает MinLength
```

<a id="sym-1437148"></a>

## UE::Geometry::TMeshQueries::TotalEdgeLength

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 534 · function

```
double UE::Geometry::TMeshQueries::TotalEdgeLength(const TriangleMeshType & Mesh,const TArray<int> & Edges)
```

AST · строки 534–547

```
536 Объявляет — double AccumulatedLength = 0;
537 Перебор — for (int EdgeID : Edges)
539   Если (Mesh.IsEdge(EdgeID))
541     Объявляет — FVector3d A, B;
542     Вызывает Mesh.GetEdgeV(EdgeID, A, B)
543     Обновляет AccumulatedLength операцией += с Distance(A, B)
546 Возвращает AccumulatedLength
```

<a id="sym-1437149"></a>

## UE::Geometry::TMeshQueries::EdgeLengthStatsFromEdges

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 551 · function

```
void UE::Geometry::TMeshQueries::EdgeLengthStatsFromEdges(const TriangleMeshType & Mesh,const TArray<int> & Edges,double & MinEdgeLength,double & MaxEdgeLength,double & AverageEdgeLength)
```

AST · строки 551–582

```
554 Если (Mesh.EdgeCount() == 0)
556   Записывает в MinEdgeLength значение 0.0
557   Записывает в MaxEdgeLength значение 0.0
558   Записывает в AverageEdgeLength значение 0.0
559   Завершает вызов без значения
562 Записывает в MinEdgeLength значение BIG_NUMBER
563 Записывает в MaxEdgeLength значение -BIG_NUMBER
564 Записывает в AverageEdgeLength значение 0
565 Объявляет — int EdgeCount = 0;
567 Перебор — for (int EdgeID : Edges)
569   Если (Mesh.IsEdge(EdgeID))
571     Объявляет — FVector3d A, B;
572     Вызывает Mesh.GetEdgeV(EdgeID, A, B)
573     Объявляет — double Length = Distance(A, B);
574     Если (Length < MinEdgeLength)
574       Записывает в MinEdgeLength значение Length
575     Если (Length > MaxEdgeLength)
575       Записывает в MaxEdgeLength значение Length
576     Обновляет AverageEdgeLength операцией += с Length
577     Операция — ++EdgeCount
581 Обновляет AverageEdgeLength операцией /= с (double)EdgeCount
```

<a id="sym-1437150"></a>

## UE::Geometry::TMeshQueries::EdgeLengthStats

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 586 · function

```
void UE::Geometry::TMeshQueries::EdgeLengthStats(const TriangleMeshType & Mesh,double & MinEdgeLength,double & MaxEdgeLength,double & AverageEdgeLength,int NumSamples=0)
```

AST · строки 586–624

```
589 Если (Mesh.EdgeCount() == 0)
591   Записывает в MinEdgeLength значение 0.0
592   Записывает в MaxEdgeLength значение 0.0
593   Записывает в AverageEdgeLength значение 0.0
594   Завершает вызов без значения
597 Записывает в MinEdgeLength значение BIG_NUMBER
598 Записывает в MaxEdgeLength значение -BIG_NUMBER
599 Записывает в AverageEdgeLength значение 0
600 Объявляет — int MaxID = Mesh.MaxEdgeID();
603 Объявляет — int PrimeNumber = (NumSamples == 0) ? 1 : 31337;
604 Объявляет — int MaxCount = (NumSamples == 0) ? MaxID : NumSamples;
606 Объявляет — FVector3d A, B;
607 Объявляет — int EdgeID = 0;
608 Объявляет — int EdgeCount = 0;
609 Тело цикла — do
611   Если (Mesh.IsEdge(EdgeID))
613     Вызывает Mesh.GetEdgeV(EdgeID, A, B)
614     Объявляет — double Length = Distance(A, B);
615     Если (Length < MinEdgeLength)
615       Записывает в MinEdgeLength значение Length
616     Если (Length > MaxEdgeLength)
616       Записывает в MaxEdgeLength значение Length
617     Обновляет AverageEdgeLength операцией += с Length
618     Операция — ++EdgeCount
620   Записывает в EdgeID значение (EdgeID + PrimeNumber) % MaxID
609 Условие продолжения — (EdgeID != 0 && EdgeCount < MaxCount)
623 Обновляет AverageEdgeLength операцией /= с (double)EdgeCount
```

<a id="sym-1437151"></a>

## UE::Geometry::TMeshQueries::VertexToSurfaceDistances

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 631 · function

```
void UE::Geometry::TMeshQueries::VertexToSurfaceDistances(const TriangleMeshType & MeshA,const MeshSpatialType & SpatialB,TArray<double> & Distances)
```

AST · строки 631–645

```
633 Вызывает check(SpatialB.SupportsNearestTriangle())
634 Вызывает Distances.SetNumZeroed(MeshA.MaxVertexID())
636 Вызывает ParallelFor(MeshA.MaxVertexID(), [&MeshA, &SpatialB, &Distances](int VertexID) { if (!MeshA.IsVertex(VertexID)) { return; } FVector3d VertexPosition = MeshA.GetVertex(VertexID); double DistSqr; SpatialB.FindNearestTriangle(VertexPosition, DistSqr); Distances[VertexID] = sqrt(DistSqr); })
```

<a id="sym-1437152"></a>

## UE::Geometry::TMeshQueries::VertexToSurfaceDistances::__anone2ca3a6b0302

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 637 · function

```
UE::Geometry::TMeshQueries::VertexToSurfaceDistances::__anone2ca3a6b0302(int VertexID)
```

Лямбда AST · строки 637–644

```
636 Захват лямбды — [&MeshA, &SpatialB, &Distances]
638 Если (!MeshA.IsVertex(VertexID))
638   Завершает вызов без значения
640 Объявляет — FVector3d VertexPosition = MeshA.GetVertex(VertexID);
641 Объявляет — double DistSqr;
642 Вызывает SpatialB.FindNearestTriangle(VertexPosition, DistSqr)
643 Записывает в Distances[VertexID] значение sqrt(DistSqr)
```

<a id="sym-1437153"></a>

## UE::Geometry::TMeshQueries::HausdorffDistance

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 653 · function

```
double UE::Geometry::TMeshQueries::HausdorffDistance(const TriangleMeshType & MeshA,const MeshSpatialType & SpatialB)
```

AST · строки 653–665

```
655 Объявляет — TArray<double> Distances;
656 Вызывает VertexToSurfaceDistances(MeshA, SpatialB, Distances)
658 Объявляет — double MaxDist = -BIG_NUMBER;
659 Перебор — for (auto& Dist : Distances)
661   Записывает в MaxDist значение FMath::Max(Dist, MaxDist)
664 Возвращает MaxDist
```

<a id="sym-1437154"></a>

## UE::Geometry::TMeshQueries::TwoSidedHausdorffDistance

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 669 · function

```
double UE::Geometry::TMeshQueries::TwoSidedHausdorffDistance(const TriangleMeshType & MeshA,const MeshSpatialType & SpatialA,const TriangleMeshType & MeshB,const MeshSpatialType & SpatialB)
```

AST · строки 669–673

```
672 Возвращает FMath::Max(HausdorffDistance(MeshA, SpatialB), HausdorffDistance(MeshB, SpatialA))
```

<a id="sym-1437155"></a>

## UE::Geometry::TMeshQueries::ApproximateContactArea

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 683 · function

```
double UE::Geometry::TMeshQueries::ApproximateContactArea(const TriangleMeshType & MeshA,const TTransform<MeshRealType> & TransformA,const MeshSpatialType & SpatialB,const TTransform<MeshRealType> & TransformB,double ThresholdDistance,double SamplesPerArea,int32 MaxSamplesPerTri=-1)
```

AST · строки 683–729

```
686 Объявляет — TArray<float> ContactAreas;
687 Вызывает ContactAreas.SetNumZeroed(MeshA.MaxTriangleID())
689 Вызывает ParallelFor(MeshA.MaxTriangleID(), [&MeshA, &TransformA, &SpatialB, &TransformB, &ContactAreas, ThresholdDistanceSq = ThresholdDistance*ThresholdDistance, SamplesPerArea, MaxSamplesPerTri](int TriangleID) { if (!MeshA.IsTriangle(TriangleID)) { return; } TVector<MeshRealType> A, B, C; MeshA.GetTriVertices(TriangleID, A, B, C); A = TransformA.TransformPosition(A); B = TransformA.TransformPosition(B); C = TransformA.TransformPosition(C); float TriangleArea = (float)VectorUtil::Area(A, B, C); if (TriangleArea <= 0) // no contact area from degenerate triangles { return; } FRandomStream RandStream(TriangleID); int32 NumSamples = FMath::Max(1, FMath::CeilToInt32(SamplesPerArea * TriangleArea)); if (MaxSamplesPerTri > 0 && NumSamples > MaxSamplesPerTri) { NumSamples = MaxSamplesPerTri; } int32 ContactSamples = 0; for (int32 SampleIdx = 0; SampleIdx < NumSamples; ++SampleIdx) { TVector<MeshRealType> P = VectorUtil::UniformSampleTrianglePoint<MeshRealType>((MeshRealType)RandStream.GetFraction(), (MeshRealType)RandStream.GetFraction(), A, B, C); int32 TriB_Unused; ContactSamples += (int32)SpatialB.IsWithinDistanceSquared((FVector3d)TransformB.InverseTransformPosition(P), ThresholdDistanceSq, TriB_Unused); } ContactAreas[TriangleID] = TriangleArea * ((float)ContactSamples / (float)NumSamples); })
723 Объявляет — double TotalArea = 0;
724 Перебор — for (float Area : ContactAreas)
726   Обновляет TotalArea операцией += с (double)Area
728 Возвращает TotalArea
```

<a id="sym-1437156"></a>

## UE::Geometry::TMeshQueries::ApproximateContactArea::__anone2ca3a6b0402

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 691 · function

```
UE::Geometry::TMeshQueries::ApproximateContactArea::__anone2ca3a6b0402(int TriangleID)
```

Лямбда AST · строки 691–721

```
690 Захват лямбды — [&MeshA, &TransformA, &SpatialB, &TransformB, &ContactAreas, ThresholdDistanceSq = ThresholdDistance*ThresholdDistance, SamplesPerArea, MaxSamplesPerTri]
692 Если (!MeshA.IsTriangle(TriangleID))
694   Завершает вызов без значения
697 Объявляет — TVector<MeshRealType> A, B, C;
698 Вызывает MeshA.GetTriVertices(TriangleID, A, B, C)
699 Записывает в A значение TransformA.TransformPosition(A)
700 Записывает в B значение TransformA.TransformPosition(B)
701 Записывает в C значение TransformA.TransformPosition(C)
702 Объявляет — float TriangleArea = (float)VectorUtil::Area(A, B, C);
703 Если (TriangleArea <= 0)
705   Завершает вызов без значения
707 Объявляет — FRandomStream RandStream(TriangleID);
708 Объявляет — int32 NumSamples = FMath::Max(1, FMath::CeilToInt32(SamplesPerArea * TriangleArea));
709 Если (MaxSamplesPerTri > 0 && NumSamples > MaxSamplesPerTri)
711   Записывает в NumSamples значение MaxSamplesPerTri
713 Объявляет — int32 ContactSamples = 0;
714 Цикл — for (int32 SampleIdx = 0; SampleIdx < NumSamples; ++SampleIdx)
716   Объявляет — TVector<MeshRealType> P = VectorUtil::UniformSampleTrianglePoint<MeshRealType>((MeshRealType)RandStream.GetFraction(), (MeshRealType)RandStream.GetFraction(), A, B, C);
717   Объявляет — int32 TriB_Unused;
718   Обновляет ContactSamples операцией += с (int32)SpatialB.IsWithinDistanceSquared((FVector3d)TransformB.InverseTransformPosition(P), ThresholdDistanceSq, TriB_Unused)
720 Записывает в ContactAreas[TriangleID] значение TriangleArea * ((float)ContactSamples / (float)NumSamples)
```

<a id="sym-1437157"></a>

## UE::Geometry::TMeshQueries::ApproximateContactArea

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 733 · function

```
double UE::Geometry::TMeshQueries::ApproximateContactArea(const TriangleMeshType & MeshA,const MeshSpatialType & SpatialB,double ThresholdDistance,double SamplesPerArea)
```

Возвращает результат ApproximateContactArea с аргументами MeshA, FTransform3d::Identity, SpatialB, FTransform3d::Identity, ThresholdDistance, SamplesPerArea. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает ApproximateContactArea(MeshA, FTransform3d::Identity, SpatialB, FTransform3d::Identity, ThresholdDistance, SamplesPerArea)
```

<a id="sym-1437158"></a>

## UE::Geometry::TMeshQueries::VertexToSurfaceDistancesSerial

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 741 · function

```
void UE::Geometry::TMeshQueries::VertexToSurfaceDistancesSerial(const TriangleMeshType & MeshA,const MeshSpatialType & SpatialB,TArray<double> & Distances)
```

AST · строки 741–755

```
743 Вызывает check(SpatialB.SupportsNearestTriangle())
744 Вызывает Distances.SetNumZeroed(MeshA.MaxVertexID())
746 Цикл — for (int VertexID = 0; VertexID < MeshA.MaxVertexID(); ++VertexID)
748   Если (!MeshA.IsVertex(VertexID))
748     Переходит к следующей итерации — continue;
750   Объявляет — FVector3d VertexPosition = MeshA.GetVertex(VertexID);
751   Объявляет — double DistSqr;
752   Вызывает SpatialB.FindNearestTriangle(VertexPosition, DistSqr)
753   Записывает в Distances[VertexID] значение sqrt(DistSqr)
```

<a id="sym-1437159"></a>

## UE::Geometry::TMeshQueries::HausdorffDistanceSerial

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 760 · function

```
double UE::Geometry::TMeshQueries::HausdorffDistanceSerial(const TriangleMeshType & MeshA,const MeshSpatialType & SpatialB)
```

AST · строки 760–772

```
762 Объявляет — TArray<double> Distances;
763 Вызывает VertexToSurfaceDistancesSerial(MeshA, SpatialB, Distances)
765 Объявляет — double MaxDist = -BIG_NUMBER;
766 Перебор — for (auto& Dist : Distances)
768   Записывает в MaxDist значение FMath::Max(Dist, MaxDist)
771 Возвращает MaxDist
```

<a id="sym-1437160"></a>

## UE::Geometry::TMeshQueries::TwoSidedHausdorffDistanceSerial

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 775 · function

```
double UE::Geometry::TMeshQueries::TwoSidedHausdorffDistanceSerial(const TriangleMeshType & MeshA,const MeshSpatialType & SpatialA,const TriangleMeshType & MeshB,const MeshSpatialType & SpatialB)
```

AST · строки 775–779

```
778 Возвращает FMath::Max(HausdorffDistanceSerial(MeshA, SpatialB), HausdorffDistanceSerial(MeshB, SpatialA))
```

<a id="sym-1437161"></a>

## UE::Geometry::TMeshQueries::MeshDistanceStatistics

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 785 · function

```
void UE::Geometry::TMeshQueries::MeshDistanceStatistics(const TriangleMeshType & MeshA,const MeshSpatialType & SpatialB,const TriangleMeshType * MeshB,const MeshSpatialType * SpatialA,bool bSymmetric,double & MaxDistance,double & MinDistance,double & AverageDistance,double & RootMeanSqrDeviation)
```

AST · строки 785–820

```
797 Объявляет — TArray<double> Distances;
798 Вызывает VertexToSurfaceDistances(MeshA, SpatialB, Distances)
800 Если (bSymmetric && MeshB != nullptr && SpatialA != nullptr)
802   Объявляет — TArray<double> Distances2;
803   Вызывает VertexToSurfaceDistances(*MeshB, *SpatialA, Distances2)
804   Вызывает Distances.Append(Distances2)
807 Объявляет — double NumDistances = (double)Distances.Num();
809 Записывает в MaxDistance значение -BIG_NUMBER
810 Записывает в MinDistance значение BIG_NUMBER
811 Записывает в AverageDistance значение 0
812 Перебор — for (double& Dist : Distances)
814   Записывает в MaxDistance значение FMath::Max(Dist, MaxDistance)
815   Записывает в MinDistance значение FMath::Min(Dist, MinDistance)
816   Обновляет AverageDistance операцией += с Dist / NumDistances
817   Обновляет RootMeanSqrDeviation операцией += с (Dist * Dist)
819 Записывает в RootMeanSqrDeviation значение FMathd::Sqrt(RootMeanSqrDeviation / NumDistances)
```

<a id="sym-1437162"></a>

## UE::Geometry::TMeshQueries::GetVertexWeightsOnTriangle

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 831 · function

```
FVector3d UE::Geometry::TMeshQueries::GetVertexWeightsOnTriangle(const TriangleMeshType & Mesh,int TriID,double TriArea,bool bWeightByArea,bool bWeightByAngle)
```

AST · строки 831–843

```
833 Объявляет — FVector3d TriNormalWeights = FVector3d::One();
834 Если (bWeightByAngle)
836   Записывает в TriNormalWeights значение Mesh.GetTriInternalAnglesR(TriID)
838 Если (bWeightByArea)
840   Обновляет TriNormalWeights операцией *= с TriArea
842 Возвращает TriNormalWeights
```

<a id="sym-1437163"></a>

## UE::Geometry::TMeshQueries::GetVertexSelectedTriangles

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 851 · function

```
TArray<int32> UE::Geometry::TMeshQueries::GetVertexSelectedTriangles(const TriangleMeshType & Mesh,const TArray<int32> & Vertices)
```

AST · строки 851–864

```
853 Объявляет — TSet<int32> TriangleSet;
854 Вызывает TriangleSet.Reserve(Vertices.Num())
855 Перебор — for (const int32 VID : Vertices)
857   Перебор — for (const int32 TID : Mesh.VtxTrianglesItr(VID))
859     Вызывает TriangleSet.Add(TID)
863 Возвращает TriangleSet.Array()
```

<a id="sym-1437164"></a>

## UE::Geometry::TMeshQueries::ExpandVertexSelectionToNeighbors

Source/Runtime/GeometryCore/Public/MeshQueries.h, строка 873 · function

```
void UE::Geometry::TMeshQueries::ExpandVertexSelectionToNeighbors(const TriangleMeshType & Mesh,const TArray<int32> & Selection,TArray<int32> & ExpandedSelection,TMap<int32,int32> & VIDToExpandedSelectionIdx)
```

AST · строки 873–899

```
878 Вызывает VIDToExpandedSelectionIdx.Reserve(Selection.Num())
879 Вызывает ExpandedSelection.Reserve(Selection.Num())
881 Объявляет — int32 Idx = 0;
882 Перебор — for (const int32 SelectedVID : Selection)
884   Если (!VIDToExpandedSelectionIdx.Contains(SelectedVID))
886     Вызывает VIDToExpandedSelectionIdx.Add(SelectedVID, Idx++)
887     Вызывает ExpandedSelection.Add(SelectedVID)
890   Перебор — for (const int32 NeighborVID : Mesh.VtxVerticesItr(SelectedVID))
892     Если (!VIDToExpandedSelectionIdx.Contains(NeighborVID))
894       Вызывает VIDToExpandedSelectionIdx.Add(NeighborVID, Idx++)
895       Вызывает ExpandedSelection.Add(NeighborVID)
```

<a id="sym-1437165"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::FMeshRegionBoundaryLoops

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 38 · function

```
UE::Geometry::FMeshRegionBoundaryLoops::FMeshRegionBoundaryLoops()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1437166"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::FMeshRegionBoundaryLoops

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 40 · prototype

```
UE::Geometry::FMeshRegionBoundaryLoops::FMeshRegionBoundaryLoops(const FDynamicMesh3 * MeshIn,const TArray<int> & RegionTris,bool bAutoCompute=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433629)

<a id="sym-1437167"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::SetMesh

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 42 · prototype

```
void UE::Geometry::FMeshRegionBoundaryLoops::SetMesh(const FDynamicMesh3 * MeshIn,const TArray<int> & RegionTris)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433630)

<a id="sym-1437168"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::Compute

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 48 · prototype

```
bool UE::Geometry::FMeshRegionBoundaryLoops::Compute()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433632)

Комментарий исходника

```
Find set of FEdgeLoops on the border of the input triangle set
@return false if errors occurred, in this case output set is incomplete
```

<a id="sym-1437169"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::GetLoopCount

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 52 · function

```
int32 UE::Geometry::FMeshRegionBoundaryLoops::GetLoopCount() const
```

Возвращает результат Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Num()
```

<a id="sym-1437170"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::Num

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 58 · function

```
int32 UE::Geometry::FMeshRegionBoundaryLoops::Num() const
```

Возвращает результат Loops.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Loops.Num()
```

<a id="sym-1437171"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::operator []

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 64 · function

```
const FEdgeLoop & UE::Geometry::FMeshRegionBoundaryLoops::operator [](int Index) const
```

Возвращает результат индексирования Loops значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Loops.

Границы Ctags · строки 64–67

```
66 Возвращает Loops[Index]
```

<a id="sym-1437172"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::GetLoops

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 69 · function

```
const TArray<FEdgeLoop> & UE::Geometry::FMeshRegionBoundaryLoops::GetLoops() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Loops
```

<a id="sym-1437173"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::GetMaxVerticesLoopIndex

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 75 · prototype

```
int UE::Geometry::FMeshRegionBoundaryLoops::GetMaxVerticesLoopIndex() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433631)

Комментарий исходника

```
@return index of loop with maximum number of vertices
```

<a id="sym-1437174"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::GetLoopOverlayMap

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 94 · prototype

```
bool UE::Geometry::FMeshRegionBoundaryLoops::GetLoopOverlayMap(const FEdgeLoop & LoopIn,const TDynamicMeshOverlay<StorageType,ElementSize> & Overlay,VidOverlayMap<ElementType> & LoopVidsToOverlayElementsOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433640)

Комментарий исходника

```
Generates a map from vertex ID's of the loop vertices to corresponding overlay element ID's 
and values. The elements chosen are those associated with the internal triangle whose
edge goes out of that vertex in the loop direction.
The function is useful in cases where the triangles inside the loop will be deleted and replaced,
and we want to keep the same UV's on the border vertices.
Does not clear LoopVidsToOverlayElementsOut before use (simply adds to it), so could 
be used for multiple loops.

@returns false if there is an error (if the overlay does not have an element for one of the vids)
```

<a id="sym-1437175"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::UpdateLoopOverlayMapValidity

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 105 · prototype

```
void UE::Geometry::FMeshRegionBoundaryLoops::UpdateLoopOverlayMapValidity(VidOverlayMap<ElementType> & LoopVidsToOverlayElements,const TDynamicMeshOverlay<StorageType,ElementSize> & Overlay)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433641)

Комментарий исходника

```
Given a map generated by GetLoopOverlayMap(), checks that the overlay elements pointed to by the 
map still exist in the overlay, and sets the ID to be invalid if not.
This can be called after deleting the triangles inside a loop to update the generated map
and remove any UV elements that no longer exist (because the vertex was on a UV seam).
```

<a id="sym-1437176"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::GetTriangleSetBoundaryLoop

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 116 · prototype

```
bool UE::Geometry::FMeshRegionBoundaryLoops::GetTriangleSetBoundaryLoop(const FDynamicMesh3 & Mesh,const TArray<int32> & Tris,FEdgeLoop & Loop)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433646)

Комментарий исходника

```
Find the edge loop border around a set of triangles of a Mesh.
This is computed via local walk and so does not create any full-mesh data structures.
However current implementation may not be efficient for large triangle sets.
Algorithm terminates if a non-manifold boundary is detected, and returns false if some triangles are unused.
@param Loop output loop will be stored here. This value is garbage if false is returned.
@return true if a single well-formed loop was found, false if non-manifold or failure case encountered
```

<a id="sym-1437177"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::IsEdgeOnBoundary

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 125 · function

```
bool UE::Geometry::FMeshRegionBoundaryLoops::IsEdgeOnBoundary(int eid) const
```

Возвращает результат Edges.Contains с аргументами eid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает Edges.Contains(eid)
```

<a id="sym-1437178"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::IsEdgeOnBoundary

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 129 · prototype

```
bool UE::Geometry::FMeshRegionBoundaryLoops::IsEdgeOnBoundary(int eid,int & tid_in,int & tid_out) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433633)

Комментарий исходника

```
returns true for both internal and mesh boundary edges
tid_in and tid_out are triangles 'in' and 'out' of set, respectively
```

<a id="sym-1437179"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::GetOrientedEdgeVerts

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 132 · prototype

```
FIndex2i UE::Geometry::FMeshRegionBoundaryLoops::GetOrientedEdgeVerts(int eID,int tid_in)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433634)

Комментарий исходника

```
return same indices as GetEdgeV, but oriented based on attached triangle
```

<a id="sym-1437180"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::GetVertexBoundaryEdges

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 135 · prototype

```
int UE::Geometry::FMeshRegionBoundaryLoops::GetVertexBoundaryEdges(int vID,int & e0,int & e1)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433635)

Комментарий исходника

```
returns first two boundary edges, and count of total boundary edges
```

<a id="sym-1437181"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::GetAllVertexBoundaryEdges

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 139 · prototype

```
int UE::Geometry::FMeshRegionBoundaryLoops::GetAllVertexBoundaryEdges(int vID,TArray<int> & e)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433636)

Комментарий исходника

```
e needs to be large enough (ie call GetVtxBoundaryEdges, or as large as max one-ring)
returns count, ie number of elements of e that were filled
```

<a id="sym-1437182"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::GetVertexNormal

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 144 · prototype

```
FVector3d UE::Geometry::FMeshRegionBoundaryLoops::GetVertexNormal(int vid)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433637)

Комментарий исходника

```
[TODO] cache this : a dictionary? we will not need very many, but we will
need each multiple times!
```

<a id="sym-1437183"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::FindLeftTurnEdge

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 149 · prototype

```
int UE::Geometry::FMeshRegionBoundaryLoops::FindLeftTurnEdge(int incoming_e,int bowtie_v,TArray<int> & bdry_edges,int bdry_edges_count,const FIndexFlagSet & used_edges)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433638)

Комментарий исходника

```
ok, bdry_edges[0...bdry_edges_count] contains the boundary edges coming out of bowtie_v.
We want to pick the best one to continue the loop that came : to bowtie_v on incoming_e.
If the loops are all sane, then we will get the smallest loops by "turning left" at bowtie_v.
```

<a id="sym-1437184"></a>

## UE::Geometry::FMeshRegionBoundaryLoops::TryExtractSubloops

Source/Runtime/GeometryCore/Public/MeshRegionBoundaryLoops.h, строка 155 · prototype

```
bool UE::Geometry::FMeshRegionBoundaryLoops::TryExtractSubloops(TArray<int> & loopV,const TArray<int> & loopE,const TArray<int> & bowties,TArray<FEdgeLoop> & SubLoopsOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433639)

Комментарий исходника

```
This is called when loopV contains one or more "bowtie" vertices.
These vertices *might* be duplicated : loopV (but not necessarily)
If they are, we have to break loopV into subloops that don't contain duplicates.
```

<a id="sym-1437185"></a>

## UE::Geometry::FMeshSurfacePoint::FMeshSurfacePoint

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 39 · function

```
UE::Geometry::FMeshSurfacePoint::FMeshSurfacePoint()
```

AST · строки 39–41

```
39 Инициализирует — : ElementID(-1)
40 Пустое тело функции.
```

<a id="sym-1437186"></a>

## UE::Geometry::FMeshSurfacePoint::FMeshSurfacePoint

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 42 · function

```
UE::Geometry::FMeshSurfacePoint::FMeshSurfacePoint(int TriangleID,const FVector3d & BaryCoord)
```

AST · строки 42–44

```
42 Инициализирует — : ElementID(TriangleID), BaryCoord(BaryCoord), PointType(ESurfacePointType::Triangle)
43 Пустое тело функции.
```

<a id="sym-1437187"></a>

## UE::Geometry::FMeshSurfacePoint::FMeshSurfacePoint

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 46 · function

```
UE::Geometry::FMeshSurfacePoint::FMeshSurfacePoint(int EdgeID,double FirstCoordWt)
```

AST · строки 46–48

```
46 Инициализирует — : ElementID(EdgeID), BaryCoord(FirstCoordWt, 1-FirstCoordWt, 0), PointType(ESurfacePointType::Edge)
47 Пустое тело функции.
```

<a id="sym-1437188"></a>

## UE::Geometry::FMeshSurfacePoint::FMeshSurfacePoint

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 49 · function

```
UE::Geometry::FMeshSurfacePoint::FMeshSurfacePoint(int VertexID)
```

AST · строки 49–51

```
49 Инициализирует — : ElementID(VertexID), BaryCoord(1,0,0), PointType(ESurfacePointType::Vertex)
50 Пустое тело функции.
```

<a id="sym-1437189"></a>

## UE::Geometry::FMeshSurfacePoint::FMeshSurfacePoint

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 52 · function

```
UE::Geometry::FMeshSurfacePoint::FMeshSurfacePoint(int InElementID,FVector3d InBaryCoord,ESurfacePointType InPointType)
```

AST · строки 52–54

```
52 Инициализирует — : ElementID(InElementID), BaryCoord(InBaryCoord), PointType(InPointType)
53 Пустое тело функции.
```

<a id="sym-1437190"></a>

## UE::Geometry::FMeshSurfacePoint::MakeEdgePoint

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 56 · function

```
FMeshSurfacePoint UE::Geometry::FMeshSurfacePoint::MakeEdgePoint(int32 EdgeID,double LerpParam)
```

AST · строки 56–59

```
58 Возвращает FMeshSurfacePoint(EdgeID, FVector3d(1 - LerpParam, LerpParam, 0.), ESurfacePointType::Edge)
```

<a id="sym-1437191"></a>

## UE::Geometry::FMeshSurfacePoint::GetEdgeSplitParam

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 62 · function

```
double UE::Geometry::FMeshSurfacePoint::GetEdgeSplitParam() const
```

AST · строки 62–66

```
64 Вызывает checkSlow(PointType == ESurfacePointType::Edge)
65 Возвращает BaryCoord[1]
```

<a id="sym-1437192"></a>

## UE::Geometry::FMeshSurfacePoint::Pos

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 68 · prototype

```
FVector3d UE::Geometry::FMeshSurfacePoint::Pos(const FDynamicMesh3 * Mesh) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433647)

<a id="sym-1437193"></a>

## UE::Geometry::FMeshSurfacePath::FMeshSurfacePath

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 95 · function

```
UE::Geometry::FMeshSurfacePath::FMeshSurfacePath(FDynamicMesh3 * Mesh)
```

AST · строки 95–97

```
95 Инициализирует — : Mesh(Mesh), bIsClosed(false)
96 Пустое тело функции.
```

<a id="sym-1437194"></a>

## UE::Geometry::FMeshSurfacePath::~FMeshSurfacePath

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 98 · prototype

```
UE::Geometry::FMeshSurfacePath::~FMeshSurfacePath()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1437195"></a>

## UE::Geometry::FMeshSurfacePath::IsConnected

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 106 · prototype

```
bool UE::Geometry::FMeshSurfacePath::IsConnected() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433657)

Комментарий исходника

```
@return True if the Path exactly sticks to the mesh surface, and never jumps to disconnected elements
```

<a id="sym-1437196"></a>

## UE::Geometry::FMeshSurfacePath::IsClosed

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 108 · function

```
bool UE::Geometry::FMeshSurfacePath::IsClosed() const
```

AST · строки 108–111

```
110 Возвращает bIsClosed
```

<a id="sym-1437197"></a>

## UE::Geometry::FMeshSurfacePath::Reset

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 113 · function

```
void UE::Geometry::FMeshSurfacePath::Reset()
```

AST · строки 113–117

```
115 Вызывает Path.Reset()
116 Записывает в bIsClosed значение false
```

<a id="sym-1437198"></a>

## UE::Geometry::FMeshSurfacePath::AddViaPlanarWalk

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 119 · prototype

```
bool UE::Geometry::FMeshSurfacePath::AddViaPlanarWalk(int StartTri,int StartVID,FVector3d StartPt,int EndTri,int EndVertID,FVector3d EndPt,FVector3d WalkPlaneNormal,TFunction<FVector3d (const FDynamicMesh3 *,int)> VertexToPosnFn=nullptr,bool bAllowBackwardsSearch=true,double AcceptEndPtOutsideDist=FMathd::ZeroTolerance,double PtOnPlaneThresholdSq=FMathf::ZeroTolerance * 100,double BackwardsTolerance=FMathd::ZeroTolerance * 10)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433658)

<a id="sym-1437199"></a>

## UE::Geometry::FMeshSurfacePath::ClosePath

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 130 · prototype

```
bool UE::Geometry::FMeshSurfacePath::ClosePath()
```

Комментарий исходника

```
Make the embedded path into a closed loop.  Only succeeds if path start and end already share a triangle!

@return true if succeeded
```

<a id="sym-1437200"></a>

## UE::Geometry::FMeshSurfacePath::Validate

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 135 · function

```
EOperationValidationResult UE::Geometry::FMeshSurfacePath::Validate()
```

AST · строки 135–143

```
137 Если (!IsConnected())
139   Возвращает EOperationValidationResult::Failed_UnknownReason
142 Возвращает EOperationValidationResult::Ok
```

<a id="sym-1437201"></a>

## UE::Geometry::FMeshSurfacePath::FEmbedSimplePathSettings::FEmbedSimplePathSettings

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 173 · function

```
UE::Geometry::FMeshSurfacePath::FEmbedSimplePathSettings::FEmbedSimplePathSettings()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1437202"></a>

## UE::Geometry::FMeshSurfacePath::FEmbedSimplePathSettings::WithSimplification

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 176 · function

```
FEmbedSimplePathSettings UE::Geometry::FMeshSurfacePath::FEmbedSimplePathSettings::WithSimplification()
```

AST · строки 176–183

```
178 Объявляет — FEmbedSimplePathSettings Settings;
179 Записывает в Settings.bSimplifyPathBySnapping значение true
180 Записывает в Settings.bRemovePathLoops значение true
181 Записывает в Settings.bAllowEdgeFlipToCollapseTinyEdges значение true
182 Возвращает Settings
```

<a id="sym-1437203"></a>

## UE::Geometry::FMeshSurfacePath::EmbedSimplePath

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 196 · prototype

```
bool UE::Geometry::FMeshSurfacePath::EmbedSimplePath(bool bUpdatePath,TArray<int> & PathVertices,bool bDoNotDuplicateFirstVertexID=true,double SnapElementThresholdSq=FMathf::ZeroTolerance * 100,const FEmbedSimplePathSettings & Settings=FEmbedSimplePathSettings ())
```

[Разбор связанной реализации](symbols-1434.md#sym-1433660)

Комментарий исходника

```
Embed a surface path in mesh provided that the path only crosses vertices and edges except at the start and end, so we can add the path easily with local edge splits and possibly two triangle pokes (rather than needing general remeshing machinery)

@param bUpdatePath Updating the Path array with the new vertices (if false, the path will no longer be valid after running this function)
@param PathVertices Indices of the vertices on the path after embedding succeeds; NOTE these will not be 1:1 with the input Path
@param bDoNotDuplicateFirstVertexID Useful if repeatedly calling EmbedSimplePath to extend a path. If true, will not add the first path vertex if it matches the last vertex of the initial, passed-in PathVertices.
@param SnapElementThresholdSq Squared distance threshold below which path vertices can be snapped to existing elements
@param Settings Additional options controlling how the path is embedded (e.g. to enable more aggressive snapping)
@return true if embedding succeeded.
```

<a id="sym-1437204"></a>

## UE::Geometry::EmbedProjectedPath

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 205 · prototype

```
bool UE::Geometry::EmbedProjectedPath(FDynamicMesh3 * Mesh,int StartTriID,FFrame3d Frame,const TArray<FVector2d> & Path2D,TArray<int> & OutPathVertices,TArray<int> & OutVertexCorrespondence,bool bClosePath,FMeshFaceSelection * EnclosedFaces=nullptr,double PtSnapVertexOrEdgeThresholdSq=FMathf::ZeroTolerance * 100)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433666)

Комментарий исходника

```
Embed a 2D path into a mesh by projection, starting the walk from a given triangle.  Optionally select the triangles inside the path.
```

<a id="sym-1437205"></a>

## UE::Geometry::EmbedProjectedPaths

Source/Runtime/GeometryCore/Public/Operations/EmbedSurfacePath.h, строка 210 · prototype

```
bool UE::Geometry::EmbedProjectedPaths(FDynamicMesh3 * Mesh,const TArrayView<const int> StartTriIDs,FFrame3d Frame,const TArrayView<const TArray<FVector2d>> AllPaths,TArray<TArray<int>> & OutAllPathVertices,TArray<TArray<int>> & OutAllVertexCorrespondence,bool bClosePaths,FMeshFaceSelection * EnclosedFaces,double PtSnapVertexOrEdgeThresholdSq=FMathf::ZeroTolerance * 100)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433663)

Комментарий исходника

```
Embed multiple 2D paths into a mesh by projection, starting the walks from the given triangles.  Optionally select the triangles inside the paths.
```

<a id="sym-1437206"></a>

## UE::Geometry::FLocalPlanarSimplify::SimplifyAlongEdges

Source/Runtime/GeometryCore/Public/Operations/LocalPlanarSimplify.h, строка 58 · prototype

```
void UE::Geometry::FLocalPlanarSimplify::SimplifyAlongEdges(FDynamicMesh3 & Mesh,TSet<int32> & InOutEdges,TUniqueFunction<void (const DynamicMeshInfo::FEdgeCollapseInfo &)> ProcessCollapse=nullptr) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433677)

Комментарий исходника

```
Simplify Mesh along the given edges, and update the edge set accordingly
@param Mesh				Mesh to simplify
@param InOutEdges		Edges to simplify along -- will be updated to remove any edges that have been collapsed by simplification
@param ProcessCollapse	Optional function to be called whenever the simplification collapses an edge
```

<a id="sym-1437207"></a>

## UE::Geometry::FLocalPlanarSimplify::CollapseDegenerateEdges

Source/Runtime/GeometryCore/Public/Operations/LocalPlanarSimplify.h, строка 67 · prototype

```
void UE::Geometry::FLocalPlanarSimplify::CollapseDegenerateEdges(FDynamicMesh3 & Mesh,TSet<int32> & InOutEdges,bool bRemoveAllDegenerateFromInputSet=false,double DegenerateEdgeLenTol=UE_DOUBLE_SMALL_NUMBER,TSet<int> * TriangleSelection=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433678)

Комментарий исходника

```
Collapse degenerate edges. Note that SimplifyAlongEdges currently assumes that this (or a similar pass) is run beforehand
@param Mesh Mesh to repair
@param InOutEdges Set of edges to consider for collapse; optionally updated by removing edges at they are collapsed
@param bRemoveAllDegenerateFromInputSet Whether we should also check whether the neighbor edges removed by collapse were also in the set. Note: Often not needed, and has additional processing cost.
@param DegenerateEdgeLenTol Tolerance length at which we collapse edges
@param TriangleSelection	Optional set tracking an active selection. Any triangles removed by collapse will also be removed from the set.
```

<a id="sym-1437208"></a>

## UE::Geometry::FLocalPlanarSimplify::IsFlat

Source/Runtime/GeometryCore/Public/Operations/LocalPlanarSimplify.h, строка 83 · prototype

```
bool UE::Geometry::FLocalPlanarSimplify::IsFlat(const FDynamicMesh3 & Mesh,int VID,double DotTolerance,FVector3d & OutFirstNormal)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433667)

Комментарий исходника

```
Test if the triangles connected to a vertex are all coplanar
@param Mesh The mesh to query
@param VID The vertex to query
@param DotTolerance If the dot product of two normals are >= this tolerance, the normals are considered equivalent
@param The normal of the first triangle attached to the vertex.
@return Whether all the triangles were coplanar
```

<a id="sym-1437209"></a>

## UE::Geometry::FLocalPlanarSimplify::IsDevelopableAlongEdge

Source/Runtime/GeometryCore/Public/Operations/LocalPlanarSimplify.h, строка 94 · prototype

```
bool UE::Geometry::FLocalPlanarSimplify::IsDevelopableAlongEdge(const FDynamicMesh3 & Mesh,int EID,int VID,double DotTolerance,FVector3d & NormalA,bool & bIsFlat)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433669)

Комментарий исходника

```
Test if the triangles connected to a vertex could be flattened by folding along the given edge
@param Mesh The mesh to query
@param EID The edge around which the triangles are allowed to fold
@param VID The vertex to query
@param DotTolerance If the dot product of two normals are >= this tolerance, the normals are considered equivalent
@param The normal of the first triangle attached to the vertex.
@return Whether all the triangles were coplanar
```

<a id="sym-1437210"></a>

## UE::Geometry::FLocalPlanarSimplify::CollapseWouldHurtTriangleQuality

Source/Runtime/GeometryCore/Public/Operations/LocalPlanarSimplify.h, строка 108 · prototype

```
bool UE::Geometry::FLocalPlanarSimplify::CollapseWouldHurtTriangleQuality(const FDynamicMesh3 & Mesh,const FVector3d & RemoveVNormal,int32 RemoveV,const FVector3d & RemoveVPos,int32 KeepV,const FVector3d & KeepVPos,double TryToImproveTriQualityThreshold,bool bHasMultipleNormals=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433671)

Комментарий исходника

```
Test if a given edge collapse would cause a triangle flip or other unacceptable decrease in mesh quality
Specialized for collapsing at flat triangles
@param Mesh The mesh to query
@param RemoveVNormal Only used if bHasMultipleNormals==false, i.e. if the surface is locally flat, to avoid recomputing the normal. The normal for all triangles surrounding RemoveV.
@param RemoveV The vertex to consider removing by an edge collapse
@param RemoveVPos The position of the vertex RemoveV
@param KeepV The vertex that is not being removed in the edge collapse
@param KeepVPos The position of vertex KeepV
@param TryToImproveTriQualityThreshold Threshold for triangle quality (see comment for class member, above)
@param bHasMultipleNormals If false, assume the triangulation is locally flat, so we can use ExpectNormal instead of recomputing the expected normal
```

<a id="sym-1437211"></a>

## UE::Geometry::FLocalPlanarSimplify::CollapseWouldChangeShapeOrUVs

Source/Runtime/GeometryCore/Public/Operations/LocalPlanarSimplify.h, строка 117 · prototype

```
bool UE::Geometry::FLocalPlanarSimplify::CollapseWouldChangeShapeOrUVs(const FDynamicMesh3 & Mesh,const TSet<int> & PathEdgeSet,double DotTolerance,int SourceEID,int32 RemoveV,const FVector3d & RemoveVPos,int32 KeepV,const FVector3d & KeepVPos,const FVector3d & EdgeDir,bool bPreserveTriangleGroups,bool bPreserveUVsForMesh,bool bPreserveVertexUVs,bool bPreserveOverlayUVs,float UVToleranceSq,bool bPreserveVertexNormals,float NormalEqualCosThreshold)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433674)

Комментарий исходника

```
Test if a given edge collapse would change the mesh shape, mesh triangle group shape, or UVs unacceptably
```

<a id="sym-1437212"></a>

## UE::Geometry::FMeshBoolean::FMeshBoolean

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 158 · function

```
UE::Geometry::FMeshBoolean::FMeshBoolean(const FDynamicMesh3 * MeshA,const FTransformSRT3d & TransformA,const FDynamicMesh3 * MeshB,const FTransformSRT3d & TransformB,FDynamicMesh3 * OutputMesh,EBooleanOp Operation)
```

AST · строки 158–163

```
160 Инициализирует — : Meshes{ MeshA, MeshB }, Transforms{ TransformA, TransformB }, Operation(Operation), Result(OutputMesh)
162 Вызывает check(MeshA != nullptr && MeshB != nullptr && OutputMesh != nullptr)
```

<a id="sym-1437213"></a>

## UE::Geometry::FMeshBoolean::FMeshBoolean

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 165 · function

```
UE::Geometry::FMeshBoolean::FMeshBoolean(const FDynamicMesh3 * MeshA,const FDynamicMesh3 * MeshB,FDynamicMesh3 * OutputMesh,EBooleanOp Operation)
```

AST · строки 165–169

```
166 Инициализирует — : Meshes{ MeshA, MeshB }, Transforms{ FTransformSRT3d::Identity(), FTransformSRT3d::Identity() }, Operation(Operation), Result(OutputMesh)
168 Вызывает check(MeshA != nullptr && MeshB != nullptr && OutputMesh != nullptr)
```

<a id="sym-1437214"></a>

## UE::Geometry::FMeshBoolean::~FMeshBoolean

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 171 · prototype

```
UE::Geometry::FMeshBoolean::~FMeshBoolean()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1437215"></a>

## UE::Geometry::FMeshBoolean::Validate

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 176 · function

```
EOperationValidationResult UE::Geometry::FMeshBoolean::Validate()
```

AST · строки 176–180

```
179 Возвращает EOperationValidationResult::Ok
```

<a id="sym-1437216"></a>

## UE::Geometry::FMeshBoolean::Compute

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 186 · prototype

```
bool UE::Geometry::FMeshBoolean::Compute()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433679)

Комментарий исходника

```
Compute the Boolean operation, using winding number for inside/outside tests
@return true if operation succeeds
```

<a id="sym-1437217"></a>

## UE::Geometry::FMeshBoolean::OperatesOnSingleMesh

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 190 · function

```
bool UE::Geometry::FMeshBoolean::OperatesOnSingleMesh(EBooleanOp Operation)
```

AST · строки 190–193

```
192 Возвращает Operation == EBooleanOp::TrimInside || Operation == EBooleanOp::TrimOutside || Operation == EBooleanOp::NewGroupInside || Operation == EBooleanOp::NewGroupOutside
```

<a id="sym-1437218"></a>

## UE::Geometry::FMeshBoolean::FCustomInsideMeshTest::FCustomInsideMeshTest

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 219 · function

```
UE::Geometry::FMeshBoolean::FCustomInsideMeshTest::FCustomInsideMeshTest(TestInsideFunctionType IsPointInsideFn,bool bRequiresWinding=true)
```

AST · строки 219–221

```
220 Инициализирует — : IsPointInsideFn(IsPointInsideFn), bRequiresWinding(bRequiresWinding)
221 Пустое тело функции.
```

<a id="sym-1437219"></a>

## UE::Geometry::FMeshBoolean::ComputeWithCustomInside

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 227 · prototype

```
bool UE::Geometry::FMeshBoolean::ComputeWithCustomInside(FCustomInsideMeshTest TestMeshA,FCustomInsideMeshTest TestMeshB)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433681)

Комментарий исходника

```
Compute the Boolean operation with a custom function determining if points are inside the given mesh
```

<a id="sym-1437220"></a>

## UE::Geometry::FMeshBoolean::Cancelled

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 231 · function

```
bool UE::Geometry::FMeshBoolean::Cancelled()
```

AST · строки 231–234

```
233 Возвращает (Progress == nullptr) ? false : Progress->Cancelled()
```

<a id="sym-1437221"></a>

## UE::Geometry::FMeshBoolean::FindNearestEdge

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 238 · prototype

```
int UE::Geometry::FMeshBoolean::FindNearestEdge(const FDynamicMesh3 & OnMesh,const TArray<int> & EIDs,FVector3d Pos)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433695)

<a id="sym-1437222"></a>

## UE::Geometry::FMeshBoolean::MergeEdges

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 240 · prototype

```
bool UE::Geometry::FMeshBoolean::MergeEdges(const FMeshIndexMappings & IndexMaps,FDynamicMesh3 * CutMesh[2],const TArray<int> CutBoundaryEdges[2],const TMap<int,int> & AllVIDMatches)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433693)

<a id="sym-1437223"></a>

## UE::Geometry::FMeshBoolean::SimplifyAlongNewEdges

Source/Runtime/GeometryCore/Public/Operations/MeshBoolean.h, строка 242 · prototype

```
void UE::Geometry::FMeshBoolean::SimplifyAlongNewEdges(int NumMeshesToProcess,FDynamicMesh3 * CutMesh[2],TArray<int> CutBoundaryEdges[2],TMap<int,int> & AllVIDMatches)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433689)

<a id="sym-1437224"></a>

## UE::Geometry::FMeshSelfCut::FMeshSelfCut

Source/Runtime/GeometryCore/Public/Operations/MeshMeshCut.h, строка 54 · function

```
UE::Geometry::FMeshSelfCut::FMeshSelfCut(FDynamicMesh3 * Mesh)
```

AST · строки 54–56

```
54 Инициализирует — : Mesh(Mesh)
55 Пустое тело функции.
```

<a id="sym-1437225"></a>

## UE::Geometry::FMeshSelfCut::Validate

Source/Runtime/GeometryCore/Public/Operations/MeshMeshCut.h, строка 61 · function

```
EOperationValidationResult UE::Geometry::FMeshSelfCut::Validate()
```

AST · строки 61–65

```
64 Возвращает EOperationValidationResult::Ok
```

<a id="sym-1437226"></a>

## UE::Geometry::FMeshSelfCut::Cut

Source/Runtime/GeometryCore/Public/Operations/MeshMeshCut.h, строка 71 · prototype

```
bool UE::Geometry::FMeshSelfCut::Cut(const MeshIntersection::FIntersectionsQueryResult & Intersections)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433711)

Комментарий исходника

```
Split mesh along the provided intersections
@param Intersections A set of mesh intersections, for example as returned by TMeshAABBTree3::FindAllSelfIntersections
```

<a id="sym-1437227"></a>

## UE::Geometry::FMeshSelfCut::ResetOutputs

Source/Runtime/GeometryCore/Public/Operations/MeshMeshCut.h, строка 73 · function

```
void UE::Geometry::FMeshSelfCut::ResetOutputs()
```

Передаёт управление VertexChains.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает VertexChains.Reset()
```

<a id="sym-1437228"></a>

## UE::Geometry::FMeshMeshCut::FMeshMeshCut

Source/Runtime/GeometryCore/Public/Operations/MeshMeshCut.h, строка 130 · function

```
UE::Geometry::FMeshMeshCut::FMeshMeshCut(FDynamicMesh3 * MeshA,FDynamicMesh3 * MeshB)
```

AST · строки 130–132

```
130 Инициализирует — : Mesh{ MeshA, MeshB }
131 Пустое тело функции.
```

<a id="sym-1437229"></a>

## UE::Geometry::FMeshMeshCut::Validate

Source/Runtime/GeometryCore/Public/Operations/MeshMeshCut.h, строка 137 · function

```
EOperationValidationResult UE::Geometry::FMeshMeshCut::Validate()
```

AST · строки 137–141

```
140 Возвращает EOperationValidationResult::Ok
```

<a id="sym-1437230"></a>

## UE::Geometry::FMeshMeshCut::Cut

Source/Runtime/GeometryCore/Public/Operations/MeshMeshCut.h, строка 147 · prototype

```
bool UE::Geometry::FMeshMeshCut::Cut(const MeshIntersection::FIntersectionsQueryResult & Intersections)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433712)

Комментарий исходника

```
Split mesh(es) along the provided intersections
@param Intersections A set of mesh-mesh intersections, for example as returned by TMeshAABBTree3::FindAllIntersections
```

<a id="sym-1437231"></a>

## UE::Geometry::FMeshMeshCut::ResetOutputs

Source/Runtime/GeometryCore/Public/Operations/MeshMeshCut.h, строка 150 · function

```
void UE::Geometry::FMeshMeshCut::ResetOutputs()
```

AST · строки 150–157

```
152 Цикл — for (int MeshIdx = 0; MeshIdx < 2; MeshIdx++) // reset both regardless of how many will be processed next
154   Вызывает VertexChains[MeshIdx].Reset()
155   Вызывает SegmentToChain[MeshIdx].Reset()
```

<a id="sym-1437232"></a>

## UE::Geometry::FMeshSelfUnion::FMeshSelfUnion

Source/Runtime/GeometryCore/Public/Operations/MeshSelfUnion.h, строка 108 · function

```
UE::Geometry::FMeshSelfUnion::FMeshSelfUnion(FDynamicMesh3 * MeshIn)
```

AST · строки 108–112

```
109 Инициализирует — : Mesh(MeshIn)
111 Вызывает check(MeshIn != nullptr)
```

<a id="sym-1437233"></a>

## UE::Geometry::FMeshSelfUnion::~FMeshSelfUnion

Source/Runtime/GeometryCore/Public/Operations/MeshSelfUnion.h, строка 114 · prototype

```
UE::Geometry::FMeshSelfUnion::~FMeshSelfUnion()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1437234"></a>

## UE::Geometry::FMeshSelfUnion::Validate

Source/Runtime/GeometryCore/Public/Operations/MeshSelfUnion.h, строка 119 · function

```
EOperationValidationResult UE::Geometry::FMeshSelfUnion::Validate()
```

AST · строки 119–123

```
122 Возвращает EOperationValidationResult::Ok
```

<a id="sym-1437235"></a>

## UE::Geometry::FMeshSelfUnion::Compute

Source/Runtime/GeometryCore/Public/Operations/MeshSelfUnion.h, строка 130 · prototype

```
bool UE::Geometry::FMeshSelfUnion::Compute()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433713)

Комментарий исходника

```
Compute the plane cut by splitting mesh edges that cross the cut plane, and then deleting any triangles
on the positive side of the cutting plane.
@return true if operation succeeds
```

<a id="sym-1437236"></a>

## UE::Geometry::FMeshSelfUnion::Cancelled

Source/Runtime/GeometryCore/Public/Operations/MeshSelfUnion.h, строка 134 · function

```
bool UE::Geometry::FMeshSelfUnion::Cancelled()
```

AST · строки 134–137

```
136 Возвращает (Progress == nullptr) ? false : Progress->Cancelled()
```

<a id="sym-1437237"></a>

## UE::Geometry::FMeshSelfUnion::FindNearestEdge

Source/Runtime/GeometryCore/Public/Operations/MeshSelfUnion.h, строка 141 · prototype

```
int UE::Geometry::FMeshSelfUnion::FindNearestEdge(const TArray<int> & EIDs,const TArray<int> & BoundaryNbrEdges,FVector3d Pos)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433727)

<a id="sym-1437238"></a>

## UE::Geometry::FMeshSelfUnion::MergeEdges

Source/Runtime/GeometryCore/Public/Operations/MeshSelfUnion.h, строка 143 · prototype

```
bool UE::Geometry::FMeshSelfUnion::MergeEdges(const TArray<int> & CutBoundaryEdges,const TMap<int,int> & AllVIDMatches)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433723)

<a id="sym-1437239"></a>

## UE::Geometry::FMeshSelfUnion::SimplifyAlongNewEdges

Source/Runtime/GeometryCore/Public/Operations/MeshSelfUnion.h, строка 145 · prototype

```
void UE::Geometry::FMeshSelfUnion::SimplifyAlongNewEdges(TArray<int> & CutBoundaryEdges,TMap<int,int> & FoundMatches)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433722)

<a id="sym-1437240"></a>

## UE::Geometry::TOrientedBox3::TOrientedBox3

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 34 · function

```
UE::Geometry::TOrientedBox3::TOrientedBox3()
```

AST · строки 34–34

```
34 Инициализирует — : Extents(1,1,1)
34 Пустое тело функции.
```

<a id="sym-1437241"></a>

## UE::Geometry::TOrientedBox3::TOrientedBox3

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 39 · function

```
UE::Geometry::TOrientedBox3::TOrientedBox3(const TVector<RealType> & Origin,const TVector<RealType> & ExtentsIn)
```

AST · строки 39–42

```
40 Инициализирует — : Frame(Origin), Extents(ExtentsIn)
41 Пустое тело функции.
```

<a id="sym-1437242"></a>

## UE::Geometry::TOrientedBox3::TOrientedBox3

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 47 · function

```
UE::Geometry::TOrientedBox3::TOrientedBox3(const TFrame3<RealType> & FrameIn,const TVector<RealType> & ExtentsIn)
```

AST · строки 47–50

```
48 Инициализирует — : Frame(FrameIn), Extents(ExtentsIn)
49 Пустое тело функции.
```

<a id="sym-1437243"></a>

## UE::Geometry::TOrientedBox3::TOrientedBox3

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 55 · function

```
UE::Geometry::TOrientedBox3::TOrientedBox3(const TAxisAlignedBox3<RealType> & AxisBox)
```

AST · строки 55–58

```
56 Инициализирует — : Frame(AxisBox.Center()), Extents((RealType)0.5 * AxisBox.Diagonal())
57 Пустое тело функции.
```

<a id="sym-1437244"></a>

## UE::Geometry::TOrientedBox3::operator FOrientedBox

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 61 · function

```
UE::Geometry::TOrientedBox3::operator FOrientedBox() const
```

Границы Ctags · строки 61–72

```
63 Объявляет — FOrientedBox ToRet;
64 Записывает в ToRet.Center значение (FVector)Frame.Origin
65 Записывает в ToRet.AxisX значение (FVector)Frame.X()
66 Записывает в ToRet.AxisY значение (FVector)Frame.Y()
67 Записывает в ToRet.AxisZ значение (FVector)Frame.Z()
68 Записывает в ToRet.ExtentX значение (double)Extents.X
69 Записывает в ToRet.ExtentY значение (double)Extents.Y
70 Записывает в ToRet.ExtentZ значение (double)Extents.Z
71 Возвращает ToRet
```

<a id="sym-1437245"></a>

## UE::Geometry::TOrientedBox3::operator TBox<RealType>

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 74 · function

```
UE::Geometry::TOrientedBox3::operator TBox<RealType>() const
```

Границы Ctags · строки 74–79

```
76 Объявляет — TBox<RealType> ToRet;
77 Вызывает EnumerateCorners([&](const TVector<RealType>& Corner) { ToRet += Corner; })
78 Возвращает ToRet
```

<a id="sym-1437246"></a>

## UE::Geometry::TOrientedBox3::operator TBox<RealType>::__anona8793bb80102

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 77 · function

```
UE::Geometry::TOrientedBox3::operator TBox<RealType>::__anona8793bb80102(const TVector<RealType>& Corner)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [&]
77 Обновляет ToRet операцией += с Corner
```

<a id="sym-1437247"></a>

## UE::Geometry::TOrientedBox3::TOrientedBox3

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 82 · function

```
UE::Geometry::TOrientedBox3::TOrientedBox3(const FOrientedBox & Box)
```

AST · строки 82–89

```
82 Инициализирует — : Frame(TVector<RealType>(Box.Center), TVector<RealType>(Box.AxisX), TVector<RealType>(Box.AxisY), TVector<RealType>(Box.AxisZ)), Extents((RealType)Box.ExtentX, (RealType)Box.ExtentY, (RealType)Box.ExtentZ)
88 Пустое тело функции.
```

<a id="sym-1437248"></a>

## UE::Geometry::TOrientedBox3::UnitZeroCentered

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 92 · function

```
TOrientedBox3<RealType> UE::Geometry::TOrientedBox3::UnitZeroCentered()
```

AST · строки 92–92

```
92 Возвращает TOrientedBox3<RealType>(TVector<RealType>::Zero(), (RealType)0.5*TVector<RealType>::One())
```

<a id="sym-1437249"></a>

## UE::Geometry::TOrientedBox3::UnitPositive

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 95 · function

```
TOrientedBox3<RealType> UE::Geometry::TOrientedBox3::UnitPositive()
```

AST · строки 95–95

```
95 Возвращает TOrientedBox3<RealType>((RealType)0.5*TVector<RealType>::One(), (RealType)0.5*TVector<RealType>::One())
```

<a id="sym-1437250"></a>

## UE::Geometry::TOrientedBox3::Center

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 99 · function

```
TVector<RealType> UE::Geometry::TOrientedBox3::Center() const
```

AST · строки 99–99

```
99 Возвращает Frame.Origin
```

<a id="sym-1437251"></a>

## UE::Geometry::TOrientedBox3::AxisX

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 102 · function

```
TVector<RealType> UE::Geometry::TOrientedBox3::AxisX() const
```

Возвращает результат Frame.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Frame.X()
```

<a id="sym-1437252"></a>

## UE::Geometry::TOrientedBox3::AxisY

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 105 · function

```
TVector<RealType> UE::Geometry::TOrientedBox3::AxisY() const
```

Возвращает результат Frame.Y без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает Frame.Y()
```

<a id="sym-1437253"></a>

## UE::Geometry::TOrientedBox3::AxisZ

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 108 · function

```
TVector<RealType> UE::Geometry::TOrientedBox3::AxisZ() const
```

Возвращает результат Frame.Z без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает Frame.Z()
```

<a id="sym-1437254"></a>

## UE::Geometry::TOrientedBox3::GetAxis

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 111 · function

```
TVector<RealType> UE::Geometry::TOrientedBox3::GetAxis(int AxisIndex) const
```

Возвращает результат Frame.GetAxis с аргументами AxisIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает Frame.GetAxis(AxisIndex)
```

<a id="sym-1437255"></a>

## UE::Geometry::TOrientedBox3::Diagonal

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 114 · function

```
TVector<RealType> UE::Geometry::TOrientedBox3::Diagonal() const
```

AST · строки 114–117

```
116 Возвращает Frame.PointAt(Extents.X, Extents.Y, Extents.Z) - Frame.PointAt(-Extents.X, -Extents.Y, -Extents.Z)
```

<a id="sym-1437256"></a>

## UE::Geometry::TOrientedBox3::Volume

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 120 · function

```
RealType UE::Geometry::TOrientedBox3::Volume() const
```

AST · строки 120–123

```
122 Возвращает (RealType)8 * FMath::Max(0, Extents.X) * FMath::Max(0, Extents.Y) * FMath::Max(0, Extents.Z)
```

<a id="sym-1437257"></a>

## UE::Geometry::TOrientedBox3::SurfaceArea

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 126 · function

```
RealType UE::Geometry::TOrientedBox3::SurfaceArea() const
```

AST · строки 126–130

```
128 Объявляет — TVector<RealType> ClampExtents(FMath::Max(0, Extents.X), FMath::Max(0, Extents.Y), FMath::Max(0, Extents.Z));
129 Возвращает (RealType)8 * (ClampExtents.X * ClampExtents.Y + ClampExtents.X * ClampExtents.Z + ClampExtents.Y * ClampExtents.Z)
```

<a id="sym-1437258"></a>

## UE::Geometry::TOrientedBox3::Contains

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 133 · function

```
bool UE::Geometry::TOrientedBox3::Contains(const TVector<RealType> & Point) const
```

AST · строки 133–139

```
135 Объявляет — TVector<RealType> InFramePoint = Frame.ToFramePoint(Point);
136 Возвращает (TMathUtil<RealType>::Abs(InFramePoint.X) <= Extents.X) && (TMathUtil<RealType>::Abs(InFramePoint.Y) <= Extents.Y) && (TMathUtil<RealType>::Abs(InFramePoint.Z) <= Extents.Z)
```

<a id="sym-1437259"></a>

## UE::Geometry::TOrientedBox3::IsValid

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 142 · function

```
bool UE::Geometry::TOrientedBox3::IsValid() const
```

AST · строки 142–145

```
144 Возвращает Extents.X >= 0 && Extents.Y >= 0 && Extents.Z >= 0
```

<a id="sym-1437260"></a>

## UE::Geometry::TOrientedBox3::GetCorner

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 163 · function

```
TVector<RealType> UE::Geometry::TOrientedBox3::GetCorner(int Index) const
```

AST · строки 163–170

```
165 Вызывает check(Index >= 0 && Index <= 7)
166 Объявляет — RealType dx = (((Index & 1) != 0) ^ ((Index & 2) != 0)) ? (Extents.X) : (-Extents.X);
167 Объявляет — RealType dy = ((Index / 2) % 2 == 0) ? (-Extents.Y) : (Extents.Y);
168 Объявляет — RealType dz = (Index < 4) ? (-Extents.Z) : (Extents.Z);
169 Возвращает Frame.PointAt(dx, dy, dz)
```

<a id="sym-1437261"></a>

## UE::Geometry::TOrientedBox3::EnumerateCorners

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 177 · function

```
void UE::Geometry::TOrientedBox3::EnumerateCorners(PointFuncType CornerPointFunc) const
```

AST · строки 177–189

```
179 Объявляет — TMatrix3<RealType> RotMatrix = Frame.Rotation.ToRotationMatrix();
180 Объявляет — RealType X = Extents.X, Y = Extents.Y, Z = Extents.Z;
181 Вызывает CornerPointFunc( RotMatrix*TVector<RealType>(-X,-Y,-Z) + Frame.Origin )
182 Вызывает CornerPointFunc( RotMatrix*TVector<RealType>( X,-Y,-Z) + Frame.Origin )
183 Вызывает CornerPointFunc( RotMatrix*TVector<RealType>( X, Y,-Z) + Frame.Origin )
184 Вызывает CornerPointFunc( RotMatrix*TVector<RealType>(-X, Y,-Z) + Frame.Origin )
185 Вызывает CornerPointFunc( RotMatrix*TVector<RealType>(-X,-Y, Z) + Frame.Origin )
186 Вызывает CornerPointFunc( RotMatrix*TVector<RealType>( X,-Y, Z) + Frame.Origin )
187 Вызывает CornerPointFunc( RotMatrix*TVector<RealType>( X, Y, Z) + Frame.Origin )
188 Вызывает CornerPointFunc( RotMatrix*TVector<RealType>(-X, Y, Z) + Frame.Origin )
```

<a id="sym-1437262"></a>

## UE::Geometry::TOrientedBox3::TestCorners

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 197 · function

```
bool UE::Geometry::TOrientedBox3::TestCorners(PointPredicateType CornerPointPredicate) const
```

AST · строки 197–209

```
199 Объявляет — TMatrix3<RealType> RotMatrix = Frame.Rotation.ToRotationMatrix();
200 Объявляет — RealType X = Extents.X, Y = Extents.Y, Z = Extents.Z;
201 Возвращает CornerPointPredicate(RotMatrix * TVector<RealType>(-X, -Y, -Z) + Frame.Origin) && CornerPointPredicate(RotMatrix * TVector<RealType>(X, -Y, -Z) + Frame.Origin) && CornerPointPredicate(RotMatrix * TVector<RealType>(X, Y, -Z) + Frame.Origin) && CornerPointPredicate(RotMatrix * TVector<RealType>(-X, Y, -Z) + Frame.Origin) && CornerPointPredicate(RotMatrix * TVector<RealType>(-X, -Y, Z) + Frame.Origin) && CornerPointPredicate(RotMatrix * TVector<RealType>(X, -Y, Z) + Frame.Origin) && CornerPointPredicate(RotMatrix * TVector<RealType>(X, Y, Z) + Frame.Origin) && CornerPointPredicate(RotMatrix * TVector<RealType>(-X, Y, Z) + Frame.Origin)
```

<a id="sym-1437263"></a>

## UE::Geometry::TOrientedBox3::GetCornerSide

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 218 · function

```
FIndex3i UE::Geometry::TOrientedBox3::GetCornerSide(int Index)
```

AST · строки 218–226

```
220 Вызывает check(Index >= 0 && Index <= 7)
221 Возвращает FIndex3i( (((Index & 1) != 0) ^ ((Index & 2) != 0)) ? 1 : 0, ((Index / 2) % 2 == 0) ? 0 : 1, (Index < 4) ? 0 : 1 )
```

<a id="sym-1437264"></a>

## UE::Geometry::TOrientedBox3::DistanceSquared

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 235 · function

```
RealType UE::Geometry::TOrientedBox3::DistanceSquared(TVector<RealType> Point) const
```

AST · строки 235–244

```
237 Объявляет — TVector<RealType> Local = Frame.ToFramePoint(Point);
238 Объявляет — TVector<RealType> BeyondExtents = Local.GetAbs() - Extents;
239 Объявляет — TVector<RealType> ClampedBeyond( // clamp negative (inside) to zero FMath::Max((RealType)0, BeyondExtents.X), FMath::Max((RealType)0, BeyondExtents.Y), FMath::Max((RealType)0, BeyondExtents.Z));
243 Возвращает ClampedBeyond.SquaredLength()
```

<a id="sym-1437265"></a>

## UE::Geometry::TOrientedBox3::SignedDistance

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 251 · function

```
RealType UE::Geometry::TOrientedBox3::SignedDistance(TVector<RealType> Point) const
```

AST · строки 251–271

```
253 Объявляет — TVector<RealType> Local = Frame.ToFramePoint(Point);
254 Объявляет — TVector<RealType> VsExtents = Local.GetAbs() - Extents;
255 Объявляет — RealType MaxComponent = VsExtents.GetMax();
256 Если (MaxComponent < 0)
259   Возвращает MaxComponent
261 Иначе
264   Объявляет — TVector<RealType> ClampedBeyond( FMath::Max((RealType)0, VsExtents.X), FMath::Max((RealType)0, VsExtents.Y), FMath::Max((RealType)0, VsExtents.Z) );
269   Возвращает ClampedBeyond.Length()
```

<a id="sym-1437266"></a>

## UE::Geometry::TOrientedBox3::ClosestPoint

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 278 · function

```
TVector<RealType> UE::Geometry::TOrientedBox3::ClosestPoint(const TVector<RealType> & Point) const
```

AST · строки 278–290

```
280 Объявляет — TMatrix3<RealType> RotMatrix = Frame.Rotation.ToRotationMatrix();
281 Объявляет — TVector<RealType> FromOrigin = Point - Frame.Origin;
283 Объявляет — TVector<RealType> Local(RotMatrix.TransformByTranspose(FromOrigin));
285 Записывает в Local.X значение FMath::Clamp(Local.X, -Extents.X, Extents.X)
286 Записывает в Local.Y значение FMath::Clamp(Local.Y, -Extents.Y, Extents.Y)
287 Записывает в Local.Z значение FMath::Clamp(Local.Z, -Extents.Z, Extents.Z)
289 Возвращает Frame.Origin + RotMatrix * Local
```

<a id="sym-1437267"></a>

## UE::Geometry::TOrientedBox3::Merge

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 297 · prototype

```
TOrientedBox3<RealType> UE::Geometry::TOrientedBox3::Merge(const TOrientedBox3<RealType> & Other,bool bOnlyConsiderExistingAxes=false) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433731)

Комментарий исходника

```
Create a merged TOrientedBox, encompassing this box and one other.
Uses heuristics to test a few possible orientations and pick the smallest-volume result. Not an optimal fit.
@param Other						The box to merge with
@param bOnlyConsiderExistingAxes	If true, the merged box will always use the Rotation of one of the input boxes
```

<a id="sym-1437268"></a>

## UE::Geometry::TOrientedBox3::ReparameterizedCloserToWorldFrame

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 303 · prototype

```
TOrientedBox3<RealType> UE::Geometry::TOrientedBox3::ReparameterizedCloserToWorldFrame() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433732)

Комментарий исходника

```
Transform the frame of the oriented box so its local axes are closer to the corresponding world axes
(Does not change the shape of the box, just re-orders the axes if needed)
```

<a id="sym-1437269"></a>

## UE::Geometry::TOrientedBox3::Intersects

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 310 · prototype

```
bool UE::Geometry::TOrientedBox3::Intersects(const TOrientedBox3 & OtherBox,RealType ParallelAxesTolerance=TMathUtil<RealType>::ZeroTolerance) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433729)

Комментарий исходника

```
@param OtherBox An oriented box to test for intersection against this box
@param ParallelAxesTolerance Tolerance for handling the special case where the box axes are nearly parallel
@return Whether the boxes overlap
```

<a id="sym-1437270"></a>

## UE::Geometry::TOrientedBox3::Intersects

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 317 · prototype

```
bool UE::Geometry::TOrientedBox3::Intersects(const TAxisAlignedBox3<RealType> & OtherBox,RealType ParallelAxesTolerance=TMathUtil<RealType>::ZeroTolerance) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433730)

Комментарий исходника

```
@param OtherBox An axis-aligned box to test for intersection against this box
@param ParallelAxesTolerance Tolerance for handling the special case where the box axes are nearly parallel
@return Whether the boxes overlap
```

<a id="sym-1437271"></a>

## UE::Geometry::TOrientedBox2::TOrientedBox2

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 330 · function

```
UE::Geometry::TOrientedBox2::TOrientedBox2()
```

AST · строки 330–330

```
330 Инициализирует — : Origin(0, 0), UnitAxisX(1, 0), Extents(1, 1)
330 Пустое тело функции.
```

<a id="sym-1437272"></a>

## UE::Geometry::TOrientedBox2::TOrientedBox2

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 335 · function

```
UE::Geometry::TOrientedBox2::TOrientedBox2(const TVector2<RealType> & OriginIn,const TVector2<RealType> & ExtentsIn)
```

AST · строки 335–338

```
336 Инициализирует — : Origin(OriginIn), UnitAxisX(1, 0), Extents(ExtentsIn)
337 Пустое тело функции.
```

<a id="sym-1437273"></a>

## UE::Geometry::TOrientedBox2::TOrientedBox2

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 343 · function

```
UE::Geometry::TOrientedBox2::TOrientedBox2(const TVector2<RealType> & OriginIn,const TVector2<RealType> & XAxisIn,const TVector2<RealType> & ExtentsIn)
```

AST · строки 343–350

```
344 Инициализирует — : Origin(OriginIn), UnitAxisX(XAxisIn), Extents(ExtentsIn)
346 Если (!UnitAxisX.Normalize())
348   Записывает в UnitAxisX значение TVector2<RealType>(1, 0)
```

<a id="sym-1437274"></a>

## UE::Geometry::TOrientedBox2::TOrientedBox2

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 355 · function

```
UE::Geometry::TOrientedBox2::TOrientedBox2(const TVector2<RealType> & OriginIn,RealType AngleRad,const TVector2<RealType> & ExtentsIn)
```

AST · строки 355–358

```
356 Инициализирует — : Origin(OriginIn), UnitAxisX(FMath::Cos(AngleRad), FMath::Sin(AngleRad)), Extents(ExtentsIn)
357 Пустое тело функции.
```

<a id="sym-1437275"></a>

## UE::Geometry::TOrientedBox2::TOrientedBox2

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 363 · function

```
UE::Geometry::TOrientedBox2::TOrientedBox2(const TAxisAlignedBox2<RealType> & AxisBox)
```

AST · строки 363–366

```
364 Инициализирует — : Origin(AxisBox.Center()), UnitAxisX(1,0), Extents(AxisBox.Extents())
365 Пустое тело функции.
```

<a id="sym-1437276"></a>

## UE::Geometry::TOrientedBox2::SetAngleRadians

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 368 · function

```
void UE::Geometry::TOrientedBox2::SetAngleRadians(RealType AngleRad)
```

AST · строки 368–371

```
370 Записывает в UnitAxisX значение TVector2<RealType>(FMath::Cos(AngleRad), FMath::Sin(AngleRad))
```

<a id="sym-1437277"></a>

## UE::Geometry::TOrientedBox2::UnitZeroCentered

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 374 · function

```
TOrientedBox2<RealType> UE::Geometry::TOrientedBox2::UnitZeroCentered()
```

AST · строки 374–374

```
374 Возвращает TOrientedBox2<RealType>(TVector2<RealType>::Zero(), (RealType)0.5 * TVector2<RealType>::One())
```

<a id="sym-1437278"></a>

## UE::Geometry::TOrientedBox2::UnitPositive

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 377 · function

```
TOrientedBox2<RealType> UE::Geometry::TOrientedBox2::UnitPositive()
```

AST · строки 377–377

```
377 Возвращает TOrientedBox2<RealType>((RealType)0.5 * TVector2<RealType>::One(), (RealType)0.5 * TVector2<RealType>::One())
```

<a id="sym-1437279"></a>

## UE::Geometry::TOrientedBox2::Center

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 381 · function

```
TVector2<RealType> UE::Geometry::TOrientedBox2::Center() const
```

AST · строки 381–381

```
381 Возвращает Origin
```

<a id="sym-1437280"></a>

## UE::Geometry::TOrientedBox2::AxisX

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 384 · function

```
TVector2<RealType> UE::Geometry::TOrientedBox2::AxisX() const
```

AST · строки 384–384

```
384 Возвращает UnitAxisX
```

<a id="sym-1437281"></a>

## UE::Geometry::TOrientedBox2::AxisY

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 387 · function

```
TVector2<RealType> UE::Geometry::TOrientedBox2::AxisY() const
```

AST · строки 387–387

```
387 Возвращает TVector2<RealType>(-UnitAxisX.Y, UnitAxisX.X)
```

<a id="sym-1437282"></a>

## UE::Geometry::TOrientedBox2::GetAxis

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 390 · function

```
TVector2<RealType> UE::Geometry::TOrientedBox2::GetAxis(int AxisIndex) const
```

AST · строки 390–390

```
390 Возвращает AxisIndex == 0 ? AxisX() : AxisY()
```

<a id="sym-1437283"></a>

## UE::Geometry::TOrientedBox2::Diagonal

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 393 · function

```
TVector2<RealType> UE::Geometry::TOrientedBox2::Diagonal() const
```

AST · строки 393–396

```
395 Возвращает (AxisX() * Extents.X + AxisY() * Extents.Y) * (RealType)2
```

<a id="sym-1437284"></a>

## UE::Geometry::TOrientedBox2::Area

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 399 · function

```
RealType UE::Geometry::TOrientedBox2::Area() const
```

AST · строки 399–402

```
401 Возвращает (RealType)4 * FMath::Max(0, Extents.X) * FMath::Max(0, Extents.Y)
```

<a id="sym-1437285"></a>

## UE::Geometry::TOrientedBox2::Perimeter

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 405 · function

```
RealType UE::Geometry::TOrientedBox2::Perimeter() const
```

AST · строки 405–408

```
407 Возвращает (RealType)4 * (FMath::Max(0, Extents.X) + FMath::Max(0, Extents.Y))
```

<a id="sym-1437286"></a>

## UE::Geometry::TOrientedBox2::ToLocalSpace

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 411 · function

```
TVector2<RealType> UE::Geometry::TOrientedBox2::ToLocalSpace(const TVector2<RealType> & Point) const
```

AST · строки 411–415

```
413 Объявляет — TVector2<RealType> FromOrigin = Point - Origin;
414 Возвращает TVector2<RealType>(UnitAxisX.Dot(FromOrigin), AxisY().Dot(FromOrigin))
```

<a id="sym-1437287"></a>

## UE::Geometry::TOrientedBox2::FromLocalSpace

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 418 · function

```
TVector2<RealType> UE::Geometry::TOrientedBox2::FromLocalSpace(const TVector2<RealType> & Point) const
```

AST · строки 418–421

```
420 Возвращает Origin + Point.X * UnitAxisX + Point.Y * AxisY()
```

<a id="sym-1437288"></a>

## UE::Geometry::TOrientedBox2::Contains

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 424 · function

```
bool UE::Geometry::TOrientedBox2::Contains(const TVector2<RealType> & Point) const
```

AST · строки 424–429

```
426 Объявляет — TVector2<RealType> LocalPoint = ToLocalSpace(Point);
427 Возвращает (TMathUtil<RealType>::Abs(LocalPoint.X) <= Extents.X) && (TMathUtil<RealType>::Abs(LocalPoint.Y) <= Extents.Y)
```

<a id="sym-1437289"></a>

## UE::Geometry::TOrientedBox2::GetCorner

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 439 · function

```
TVector2<RealType> UE::Geometry::TOrientedBox2::GetCorner(int Index) const
```

AST · строки 439–445

```
441 Вызывает check(Index >= 0 && Index <= 3)
442 Объявляет — RealType DX = RealType(int((Index == 1) | (Index == 2)) * 2 - 1) * Extents.X;
443 Объявляет — RealType DY = RealType((Index & 2) - 1) * Extents.Y;
444 Возвращает Origin + DX * UnitAxisX + DY * AxisY()
```

<a id="sym-1437290"></a>

## UE::Geometry::TOrientedBox2::EnumerateCorners

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 451 · function

```
void UE::Geometry::TOrientedBox2::EnumerateCorners(PointFuncType CornerPointFunc) const
```

AST · строки 451–459

```
453 Объявляет — TVector2<RealType> X = AxisX() * Extents.X, Y = AxisY() * Extents.Y;
455 Вызывает CornerPointFunc(Origin - X - Y)
456 Вызывает CornerPointFunc(Origin + X - Y)
457 Вызывает CornerPointFunc(Origin + X + Y)
458 Вызывает CornerPointFunc(Origin - X + Y)
```

<a id="sym-1437291"></a>

## UE::Geometry::TOrientedBox2::TestCorners

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 466 · function

```
bool UE::Geometry::TOrientedBox2::TestCorners(PointPredicateType CornerPointPredicate) const
```

AST · строки 466–475

```
468 Объявляет — TVector2<RealType> X = AxisX() * Extents.X, Y = AxisY() * Extents.Y;
470 Возвращает CornerPointFunc(Origin - X - Y) && CornerPointFunc(Origin + X - Y) && CornerPointFunc(Origin + X + Y) && CornerPointFunc(Origin - X + Y)
```

<a id="sym-1437292"></a>

## UE::Geometry::TOrientedBox2::GetCornerSide

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 482 · function

```
FIndex2i UE::Geometry::TOrientedBox2::GetCornerSide(int Index)
```

AST · строки 482–489

```
484 Вызывает check(Index >= 0 && Index <= 3)
485 Возвращает FIndex2i( int((Index == 1) | (Index == 2)), (Index & 2) >> 1 )
```

<a id="sym-1437293"></a>

## UE::Geometry::TOrientedBox2::DistanceSquared

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 498 · function

```
RealType UE::Geometry::TOrientedBox2::DistanceSquared(const TVector2<RealType> & Point) const
```

AST · строки 498–505

```
500 Объявляет — TVector2<RealType> BeyondExtents = ToLocalSpace(Point).GetAbs() - Extents;
501 Объявляет — TVector2<RealType> ClampedBeyond( // clamp negative (inside) to zero FMath::Max((RealType)0, BeyondExtents.X), FMath::Max((RealType)0, BeyondExtents.Y));
504 Возвращает ClampedBeyond.SquaredLength()
```

<a id="sym-1437294"></a>

## UE::Geometry::TOrientedBox2::ClosestPoint

Source/Runtime/GeometryCore/Public/OrientedBoxTypes.h, строка 512 · function

```
TVector2<RealType> UE::Geometry::TOrientedBox2::ClosestPoint(const TVector2<RealType> & Point) const
```

AST · строки 512–518

```
514 Объявляет — TVector2<RealType> Local = ToLocalSpace(Point);
515 Записывает в Local.X значение FMath::Clamp(Local.X, -Extents.X, Extents.X)
516 Записывает в Local.Y значение FMath::Clamp(Local.Y, -Extents.Y, Extents.Y)
517 Возвращает FromLocalSpace(Local)
```

<a id="sym-1437295"></a>

## UE::Geometry::TIncrementalMeshDijkstra::TIncrementalMeshDijkstra

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 41 · function

```
UE::Geometry::TIncrementalMeshDijkstra::TIncrementalMeshDijkstra(const PointSetType * PointSetIn)
```

AST · строки 41–51

```
43 Записывает в PointSet значение PointSetIn
45 Объявляет — int32 MaxID = PointSet->MaxVertexID();
46 Вызывает Queue.Initialize(MaxID)
48 Записывает в GetPositionFunc значение [this](int32 PointID) { return PointSet->GetVertex(PointID); }
50 Вызывает ForceInitializeAllNodes()
```

<a id="sym-1437296"></a>

## UE::Geometry::TIncrementalMeshDijkstra::TIncrementalMeshDijkstra::__anon36e5e8690102

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 48 · function

```
UE::Geometry::TIncrementalMeshDijkstra::TIncrementalMeshDijkstra::__anon36e5e8690102(int32 PointID)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [this]
48 Возвращает PointSet->GetVertex(PointID)
```

<a id="sym-1437297"></a>

## UE::Geometry::TIncrementalMeshDijkstra::InvalidDistance

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 53 · function

```
double UE::Geometry::TIncrementalMeshDijkstra::InvalidDistance()
```

AST · строки 53–53

```
53 Возвращает TNumericLimits<double>::Max()
```

<a id="sym-1437298"></a>

## UE::Geometry::TIncrementalMeshDijkstra::AddSeedPoints

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 74 · function

```
void UE::Geometry::TIncrementalMeshDijkstra::AddSeedPoints(const TArray<FSeedPoint> & SeedPointsIn)
```

AST · строки 74–106

```
76 Операция — ++CurrentSeedTimestamp
78 Перебор — for (const FSeedPoint& SeedPoint : SeedPointsIn)
80   Вызывает check(SeedPointExternalIDMap.Contains(SeedPoint.ExternalID) == false)
81   Объявляет — int32 NewIndex = SeedPoints.Num();
82   Вызывает SeedPointExternalIDMap.Add(SeedPoint.ExternalID, NewIndex)
83   Вызывает SeedPoints.Add(SeedPoint)
85   Объявляет — int32 PointID = SeedPoint.PointID;
86   Если (ensure(Queue.Contains(PointID) == false))
88     Объявляет — FGraphNode* Node = GetNodeForPointSetID(PointID);
89     Записывает в Node->GraphDistance значение SeedPoint.StartDistance
90     Записывает в Node->FrozenTimestamp значение CurrentSeedTimestamp
91     Записывает в Node->SeedID значение NewIndex
92     Вызывает Queue.Insert(PointID, float(Node->GraphDistance))
97 Цикл с условием — while (Queue.GetCount() > 0)
99   Объявляет — int32 NextID = Queue.Dequeue();
100   Объявляет — FGraphNode* Node = GetNodeForPointSetID(NextID);
101   Вызывает check(Node != nullptr)
103   Записывает в Node->FrozenTimestamp значение CurrentSeedTimestamp
104   Вызывает UpdateNeighboursSparse(Node)
```

<a id="sym-1437299"></a>

## UE::Geometry::TIncrementalMeshDijkstra::GetSeedExternalIDForPointSetID

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 111 · function

```
int32 UE::Geometry::TIncrementalMeshDijkstra::GetSeedExternalIDForPointSetID(int32 PointID)
```

AST · строки 111–120

```
113 Объявляет — const FGraphNode* Node = GetNodeForPointSetID(PointID);
114 Если (Node == nullptr || Node->FrozenTimestamp == InvalidFrozenTimestamp)
116   Возвращает -1
118 Объявляет — int32 SeedIndex = Node->SeedID;
119 Возвращает SeedPoints[SeedIndex].ExternalID
```

<a id="sym-1437300"></a>

## UE::Geometry::TIncrementalMeshDijkstra::FindMaxGraphDistancePointID

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 126 · function

```
int32 UE::Geometry::TIncrementalMeshDijkstra::FindMaxGraphDistancePointID() const
```

AST · строки 126–144

```
128 Объявляет — int32 MaxID = PointSet->MaxVertexID();
129 Объявляет — double MaxDistance = 0;
130 Объявляет — int32 MaxDistancePointID = -1;
131 Цикл — for (int32 PointID = 0; PointID < MaxID; PointID++)
133   Если (PointSet->IsVertex(PointID))
135     Объявляет — double Distance = GetDistance(PointID);
136     Если (Distance != InvalidDistance() && Distance > MaxDistance)
138       Записывает в MaxDistance значение Distance
139       Записывает в MaxDistancePointID значение PointID
143 Возвращает MaxDistancePointID
```

<a id="sym-1437301"></a>

## UE::Geometry::TIncrementalMeshDijkstra::HasDistance

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 150 · function

```
bool UE::Geometry::TIncrementalMeshDijkstra::HasDistance(int32 PointID) const
```

AST · строки 150–154

```
152 Объявляет — const FGraphNode* Node = GetNodeForPointSetID(PointID);
153 Возвращает (Node != nullptr && Node->FrozenTimestamp != InvalidFrozenTimestamp)
```

<a id="sym-1437302"></a>

## UE::Geometry::TIncrementalMeshDijkstra::GetDistance

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 160 · function

```
double UE::Geometry::TIncrementalMeshDijkstra::GetDistance(int32 PointID) const
```

AST · строки 160–164

```
162 Объявляет — const FGraphNode* Node = GetNodeForPointSetID(PointID);
163 Возвращает (Node != nullptr && Node->FrozenTimestamp != InvalidFrozenTimestamp) ? Node->GraphDistance : InvalidDistance()
```

<a id="sym-1437303"></a>

## UE::Geometry::TIncrementalMeshDijkstra::FindPathToNearestSeed

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 173 · function

```
bool UE::Geometry::TIncrementalMeshDijkstra::FindPathToNearestSeed(int32 PointID,TArray<int32> & PathToSeedOut,int32 MaxLength=100000)
```

AST · строки 173–202

```
175 Объявляет — const FGraphNode* CurNode = GetNodeForPointSetID(PointID);
176 Если (CurNode == nullptr || CurNode->FrozenTimestamp == InvalidFrozenTimestamp)
178   Возвращает false
181 Вызывает PathToSeedOut.Reset()
182 Вызывает PathToSeedOut.Add(PointID)
184 Объявляет — int32 IterCount = 0;
185 Цикл с условием — while (IterCount++ < MaxLength)
187   Если (CurNode->ParentPointID == -1)
189     Возвращает true
192   Вызывает PathToSeedOut.Add(CurNode->ParentPointID)
194   Записывает в CurNode значение GetNodeForPointSetID(CurNode->ParentPointID)
195   Если (CurNode == nullptr || CurNode->FrozenTimestamp == InvalidFrozenTimestamp)
197     Вызывает PathToSeedOut.Reset()
198     Возвращает false
201 Возвращает true
```

<a id="sym-1437304"></a>

## UE::Geometry::TIncrementalMeshDijkstra::ForceInitializeAllNodes

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 229 · function

```
void UE::Geometry::TIncrementalMeshDijkstra::ForceInitializeAllNodes()
```

AST · строки 229–238

```
231 Объявляет — int32 MaxID = PointSet->MaxVertexID();
232 Вызывает AllocatedNodes.SetNum(MaxID)
233 Цикл — for (int32 k = 0; k < MaxID; ++k)
235   Объявляет — FGraphNode NewNode{ k, -1, -1, InvalidDistance(), InvalidFrozenTimestamp };
236   Записывает в AllocatedNodes[k] значение NewNode
```

<a id="sym-1437305"></a>

## UE::Geometry::TIncrementalMeshDijkstra::GetNodeForPointSetID

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 241 · function

```
FGraphNode * UE::Geometry::TIncrementalMeshDijkstra::GetNodeForPointSetID(int32 PointSetID)
```

AST · строки 241–244

```
243 Возвращает &AllocatedNodes[PointSetID]
```

<a id="sym-1437306"></a>

## UE::Geometry::TIncrementalMeshDijkstra::GetNodeForPointSetID

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 246 · function

```
const FGraphNode * UE::Geometry::TIncrementalMeshDijkstra::GetNodeForPointSetID(int32 PointSetID) const
```

AST · строки 246–249

```
248 Возвращает &AllocatedNodes[PointSetID]
```

<a id="sym-1437307"></a>

## UE::Geometry::TIncrementalMeshDijkstra::UpdateNeighboursSparse

Source/Runtime/GeometryCore/Public/Parameterization/IncrementalMeshDijkstra.h, строка 255 · function

```
void UE::Geometry::TIncrementalMeshDijkstra::UpdateNeighboursSparse(FGraphNode * Parent)
```

AST · строки 255–290

```
257 Объявляет — FVector3d ParentPos(GetPositionFunc(Parent->PointID));
258 Объявляет — double ParentDist = Parent->GraphDistance;
260 Перебор — for (int32 NbrPointID : PointSet->VtxVerticesItr(Parent->PointID))
262   Объявляет — FGraphNode* NbrNode = GetNodeForPointSetID(NbrPointID);
263   Если (NbrNode->FrozenTimestamp == CurrentSeedTimestamp)
265     Переходит к следующей итерации — continue;
268   Объявляет — double NbrDist = ParentDist + Distance(ParentPos, GetPositionFunc(NbrPointID));
269   Если (Queue.Contains(NbrPointID))
271     Если (NbrDist < NbrNode->GraphDistance)
273       Записывает в NbrNode->ParentPointID значение Parent->PointID
274       Записывает в NbrNode->SeedID значение Parent->SeedID
275       Записывает в NbrNode->GraphDistance значение NbrDist
276       Вызывает Queue.Update(NbrPointID, float(NbrNode->GraphDistance))
279   Иначе
281     Если (NbrDist < NbrNode->GraphDistance)
283       Записывает в NbrNode->ParentPointID значение Parent->PointID
284       Записывает в NbrNode->SeedID значение Parent->SeedID
285       Записывает в NbrNode->GraphDistance значение NbrDist
286       Вызывает Queue.Insert(NbrPointID, float(NbrNode->GraphDistance))
```

<a id="sym-1437308"></a>

## UE::Geometry::TMeshDijkstra::TMeshDijkstra

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 55 · function

```
UE::Geometry::TMeshDijkstra::TMeshDijkstra(const PointSetType * PointSetIn)
```

AST · строки 55–68

```
57 Записывает в PointSet значение PointSetIn
59 Объявляет — int32 MaxID = PointSet->MaxVertexID();
60 Вызывает Queue.Initialize(MaxID)
62 Записывает в MaxGraphDistance значение 0.0
63 Записывает в MaxGraphDistancePointID значение -1
65 Записывает в GetPositionFunc значение [this](int32 PointID) { return PointSet->GetVertex(PointID); }
66 Записывает в bEnableDistanceWeighting значение false
67 Записывает в GetWeightedDistanceFunc значение [](int32, int32, int32, double Distance) { return Distance; }
```

<a id="sym-1437309"></a>

## UE::Geometry::TMeshDijkstra::TMeshDijkstra::__anon9c9964f70102

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 65 · function

```
UE::Geometry::TMeshDijkstra::TMeshDijkstra::__anon9c9964f70102(int32 PointID)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Возвращает PointSet->GetVertex(PointID)
```

<a id="sym-1437310"></a>

## UE::Geometry::TMeshDijkstra::TMeshDijkstra::__anon9c9964f70202

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 67 · function

```
UE::Geometry::TMeshDijkstra::TMeshDijkstra::__anon9c9964f70202(int32, int32, int32, double Distance)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает Distance
```

<a id="sym-1437311"></a>

## UE::Geometry::TMeshDijkstra::InvalidDistance

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 71 · function

```
double UE::Geometry::TMeshDijkstra::InvalidDistance()
```

AST · строки 71–71

```
71 Возвращает TNumericLimits<double>::Max()
```

<a id="sym-1437312"></a>

## UE::Geometry::TMeshDijkstra::Reset

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 76 · function

```
void UE::Geometry::TMeshDijkstra::Reset()
```

AST · строки 76–83

```
78 Вызывает IDToNodeIndexMap.Reset()
79 Вызывает AllocatedNodes.Clear()
80 Вызывает Queue.Clear(false)
81 Записывает в MaxGraphDistance значение 0.0
82 Записывает в MaxGraphDistancePointID значение -1
```

<a id="sym-1437313"></a>

## UE::Geometry::TMeshDijkstra::ComputeToMaxDistance

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 105 · function

```
void UE::Geometry::TMeshDijkstra::ComputeToMaxDistance(const TArray<FSeedPoint> & SeedPointsIn,double ComputeToMaxDistanceIn)
```

AST · строки 105–143

```
107 Записывает в MaxGraphDistance значение 0.0f
108 Записывает в MaxGraphDistancePointID значение -1
110 Вызывает SeedPoints.Reset()
111 Перебор — for (const FSeedPoint& SeedPoint : SeedPointsIn)
113   Объявляет — int32 NewIndex = SeedPoints.Num();
114   Вызывает SeedPoints.Add(SeedPoint)
116   Объявляет — int32 PointID = SeedPoint.PointID;
117   Если (ensure(Queue.Contains(PointID) == false))
119     Объявляет — FGraphNode* Node = GetNodeForPointSetID(PointID, true);
120     Записывает в Node->GraphDistance значение SeedPoint.StartDistance
121     Записывает в Node->bFrozen значение true
122     Записывает в Node->SeedPointID значение NewIndex
123     Вызывает Queue.Insert(PointID, float(Node->GraphDistance))
127 Цикл с условием — while (Queue.GetCount() > 0)
129   Объявляет — int32 NextID = Queue.Dequeue();
130   Объявляет — FGraphNode* Node = GetNodeForPointSetID(NextID, false);
131   Вызывает check(Node != nullptr)
133   Записывает в MaxGraphDistance значение TMathUtil<double>::Max(Node->GraphDistance, MaxGraphDistance)
134   Если (MaxGraphDistance > ComputeToMaxDistanceIn)
136     Завершает вызов без значения
139   Записывает в Node->bFrozen значение true
140   Записывает в MaxGraphDistancePointID значение Node->PointID
141   Вызывает UpdateNeighboursSparse(Node)
```

<a id="sym-1437314"></a>

## UE::Geometry::TMeshDijkstra::ComputeToMaxDistance

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 152 · function

```
void UE::Geometry::TMeshDijkstra::ComputeToMaxDistance(const TArray<FVector2d> & SeedPointsIn,double ComputeToMaxDistanceIn)
```

AST · строки 152–162

```
154 Объявляет — TArray<FSeedPoint> ConvertedSeedPoints;
155 Объявляет — int32 N = SeedPointsIn.Num();
156 Вызывает ConvertedSeedPoints.SetNum(SeedPointsIn.Num())
157 Цикл — for (int32 k = 0; k < N; ++k)
159   Записывает в ConvertedSeedPoints[k] значение FSeedPoint{ -1, (int)SeedPointsIn[k].X, SeedPointsIn[k].Y }
161 Вызывает ComputeToMaxDistance(ConvertedSeedPoints, ComputeToMaxDistanceIn)
```

<a id="sym-1437315"></a>

## UE::Geometry::TMeshDijkstra::ComputeToTargetPoint

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 173 · function

```
bool UE::Geometry::TMeshDijkstra::ComputeToTargetPoint(const TArray<FSeedPoint> & SeedPointsIn,int32 TargetPointID,double ComputeToMaxDistanceIn=TNumericLimits<double>::Max ())
```

AST · строки 173–219

```
175 Записывает в MaxGraphDistance значение 0.0f
176 Записывает в MaxGraphDistancePointID значение -1
178 Вызывает SeedPoints.Reset()
179 Перебор — for (const FSeedPoint& SeedPoint : SeedPointsIn)
181   Объявляет — int32 NewIndex = SeedPoints.Num();
182   Вызывает SeedPoints.Add(SeedPoint)
184   Объявляет — int32 PointID = SeedPoint.PointID;
185   Если (ensure(Queue.Contains(PointID) == false))
187     Объявляет — FGraphNode* Node = GetNodeForPointSetID(PointID, true);
188     Записывает в Node->GraphDistance значение SeedPoint.StartDistance
189     Записывает в Node->bFrozen значение true
190     Записывает в Node->SeedPointID значение NewIndex
191     Вызывает Queue.Insert(PointID, (float)Node->GraphDistance)
195 Цикл с условием — while (Queue.GetCount() > 0)
197   Объявляет — int32 NextID = Queue.Dequeue();
198   Объявляет — FGraphNode* Node = GetNodeForPointSetID(NextID, false);
199   Вызывает check(Node != nullptr)
201   Записывает в MaxGraphDistance значение TMathUtil<double>::Max(Node->GraphDistance, MaxGraphDistance)
202   Если (MaxGraphDistance > ComputeToMaxDistanceIn)
204     Возвращает false
207   Записывает в Node->bFrozen значение true
208   Записывает в MaxGraphDistancePointID значение Node->PointID
210   Если (Node->PointID == TargetPointID)
212     Возвращает true
215   Вызывает UpdateNeighboursSparse(Node)
218 Возвращает false
```

<a id="sym-1437316"></a>

## UE::Geometry::TMeshDijkstra::GetMaxGraphDistance

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 227 · function

```
double UE::Geometry::TMeshDijkstra::GetMaxGraphDistance() const
```

AST · строки 227–230

```
229 Возвращает MaxGraphDistance
```

<a id="sym-1437317"></a>

## UE::Geometry::TMeshDijkstra::GetMaxGraphDistancePointID

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 236 · function

```
int32 UE::Geometry::TMeshDijkstra::GetMaxGraphDistancePointID() const
```

AST · строки 236–239

```
238 Возвращает MaxGraphDistancePointID
```

<a id="sym-1437318"></a>

## UE::Geometry::TMeshDijkstra::GetSeedExternalIDForPointSetID

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 245 · function

```
int32 UE::Geometry::TMeshDijkstra::GetSeedExternalIDForPointSetID(int32 PointID)
```

AST · строки 245–254

```
247 Объявляет — const FGraphNode* Node = GetNodeForPointSetID(PointID);
248 Если (Node == nullptr || Node->bFrozen == false)
250   Возвращает -1
252 Объявляет — int32 SeedIndex = Node->SeedPointID;
253 Возвращает SeedPoints[SeedIndex].ExternalID
```

<a id="sym-1437319"></a>

## UE::Geometry::TMeshDijkstra::HasDistance

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 260 · function

```
bool UE::Geometry::TMeshDijkstra::HasDistance(int32 PointID) const
```

AST · строки 260–264

```
262 Объявляет — const FGraphNode* Node = GetNodeForPointSetID(PointID);
263 Возвращает (Node != nullptr && Node->bFrozen)
```

<a id="sym-1437320"></a>

## UE::Geometry::TMeshDijkstra::GetDistance

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 270 · function

```
double UE::Geometry::TMeshDijkstra::GetDistance(int32 PointID) const
```

AST · строки 270–274

```
272 Объявляет — const FGraphNode* Node = GetNodeForPointSetID(PointID);
273 Возвращает (Node != nullptr && Node->bFrozen) ? Node->GraphDistance : InvalidDistance()
```

<a id="sym-1437321"></a>

## UE::Geometry::TMeshDijkstra::FindPathToNearestSeed

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 283 · function

```
bool UE::Geometry::TMeshDijkstra::FindPathToNearestSeed(int32 PointID,TArray<int32> & PathToSeedOut,int32 MaxLength=100000)
```

AST · строки 283–312

```
285 Объявляет — const FGraphNode* CurNode = GetNodeForPointSetID(PointID);
286 Если (CurNode == nullptr || CurNode->bFrozen == false)
288   Возвращает false
291 Вызывает PathToSeedOut.Reset()
292 Вызывает PathToSeedOut.Add(PointID)
294 Объявляет — int32 IterCount = 0;
295 Цикл с условием — while (IterCount++ < MaxLength)
297   Если (CurNode->ParentPointID == -1)
299     Возвращает true
302   Вызывает PathToSeedOut.Add(CurNode->ParentPointID)
304   Записывает в CurNode значение GetNodeForPointSetID(CurNode->ParentPointID)
305   Если (CurNode == nullptr || CurNode->bFrozen == false)
307     Вызывает PathToSeedOut.Reset()
308     Возвращает false
311 Возвращает true
```

<a id="sym-1437322"></a>

## UE::Geometry::TMeshDijkstra::EnumerateComputedPoint

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 323 · function

```
void UE::Geometry::TMeshDijkstra::EnumerateComputedPoint(TFunction<void (FComputedPoint)> InFunction)
```

AST · строки 323–338

```
325 Перебор — for (const FGraphNode& Node : AllocatedNodes)
327   Если (Node.bFrozen)
329     Объявляет — FComputedPoint PointInfo;
330     Записывает в PointInfo.PointID значение Node.PointID
331     Записывает в PointInfo.SeedIndex значение Node.SeedPointID
332     Записывает в PointInfo.GraphDistance значение Node.GraphDistance
333     Записывает в PointInfo.bSeedPoint значение Node.ParentPointID == INDEX_NONE
335     Вызывает InFunction(MoveTemp(PointInfo))
```

<a id="sym-1437323"></a>

## UE::Geometry::TMeshDijkstra::GetNodeForPointSetID

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 367 · function

```
FGraphNode * UE::Geometry::TMeshDijkstra::GetNodeForPointSetID(int32 PointSetID,bool bCreateIfMissing)
```

AST · строки 367–389

```
369 Объявляет — const int32* AllocatedIndex = IDToNodeIndexMap.Find(PointSetID);
370 Если (AllocatedIndex == nullptr)
372   Если (bCreateIfMissing)
374     Объявляет — FGraphNode NewNode{ PointSetID, -1, 0, false };
375     Объявляет — int32 NewIndex = AllocatedNodes.Num();
376     Вызывает AllocatedNodes.Add(NewNode)
377     Вызывает IDToNodeIndexMap.Add(PointSetID, NewIndex)
378     Возвращает &AllocatedNodes[NewIndex]
380   Иначе
382     Возвращает nullptr
385 Иначе
387   Возвращает &AllocatedNodes[*AllocatedIndex]
```

<a id="sym-1437324"></a>

## UE::Geometry::TMeshDijkstra::GetNodeForPointSetID

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 392 · function

```
const FGraphNode * UE::Geometry::TMeshDijkstra::GetNodeForPointSetID(int32 PointSetID) const
```

AST · строки 392–396

```
394 Объявляет — const int32* AllocatedIndex = IDToNodeIndexMap.Find(PointSetID);
395 Возвращает (AllocatedIndex != nullptr) ? &AllocatedNodes[*AllocatedIndex] : nullptr
```

<a id="sym-1437325"></a>

## UE::Geometry::TMeshDijkstra::UpdateNeighboursSparse

Source/Runtime/GeometryCore/Public/Parameterization/MeshDijkstra.h, строка 402 · function

```
void UE::Geometry::TMeshDijkstra::UpdateNeighboursSparse(FGraphNode * Parent)
```

AST · строки 402–441

```
404 Объявляет — FVector3d ParentPos(GetPositionFunc(Parent->PointID));
405 Объявляет — double ParentDist = Parent->GraphDistance;
407 Перебор — for (int32 NbrPointID : PointSet->VtxVerticesItr(Parent->PointID))
409   Объявляет — FGraphNode* NbrNode = GetNodeForPointSetID(NbrPointID, true);
410   Если (NbrNode->bFrozen)
412     Переходит к следующей итерации — continue;
415   Объявляет — double LocalDist = Distance(ParentPos, GetPositionFunc(NbrPointID));
416   Если (bEnableDistanceWeighting)
418     Объявляет — int SeedPointID = SeedPoints[Parent->SeedPointID].PointID;
419     Записывает в LocalDist значение GetWeightedDistanceFunc(Parent->PointID, NbrPointID, SeedPointID, LocalDist)
421   Объявляет — double NbrDist = ParentDist + LocalDist;
423   Если (Queue.Contains(NbrPointID))
425     Если (NbrDist < NbrNode->GraphDistance)
427       Записывает в NbrNode->ParentPointID значение Parent->PointID
428       Записывает в NbrNode->GraphDistance значение NbrDist
429       Записывает в NbrNode->SeedPointID значение Parent->SeedPointID
430       Вызывает Queue.Update(NbrPointID, float(NbrNode->GraphDistance))
433   Иначе
435     Записывает в NbrNode->ParentPointID значение Parent->PointID
436     Записывает в NbrNode->GraphDistance значение NbrDist
437     Записывает в NbrNode->SeedPointID значение Parent->SeedPointID
438     Вызывает Queue.Insert(NbrPointID, float(NbrNode->GraphDistance))
```

<a id="sym-1437326"></a>

## UE::Geometry::TMeshLocalParam::TMeshLocalParam

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 61 · function

```
UE::Geometry::TMeshLocalParam::TMeshLocalParam(const PointSetType * PointSetIn)
```

AST · строки 61–70

```
63 Записывает в PointSet значение PointSetIn
65 Объявляет — int32 MaxID = PointSet->MaxVertexID();
66 Вызывает Queue.Initialize(MaxID)
68 Записывает в MaxGraphDistance значение 0.0
69 Записывает в MaxUVDistance значение 0.0
```

<a id="sym-1437327"></a>

## UE::Geometry::TMeshLocalParam::Reset

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 75 · function

```
void UE::Geometry::TMeshLocalParam::Reset()
```

AST · строки 75–82

```
77 Вызывает IDToNodeIndexMap.Reset()
78 Вызывает AllocatedNodes.Clear()
79 Вызывает Queue.Clear(false)
80 Записывает в MaxGraphDistance значение 0.0
81 Записывает в MaxUVDistance значение 0.0
```

<a id="sym-1437328"></a>

## UE::Geometry::TMeshLocalParam::ComputeToMaxDistance

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 92 · function

```
void UE::Geometry::TMeshLocalParam::ComputeToMaxDistance(const FFrame3d & SeedFrameIn,const FIndex3i & SeedNbrs,double ComputeToMaxDistanceIn)
```

AST · строки 92–110

```
94 Записывает в SeedFrame значение SeedFrameIn
95 Записывает в MaxGraphDistance значение 0.0f
96 Записывает в MaxUVDistance значение 0.0f
98 Цикл — for (int32 j = 0; j < 3; ++j)
100   Объявляет — int32 NbrPointID = SeedNbrs[j];
101   Объявляет — FGraphNode* Node = GetNodeForPointSetID(NbrPointID, true);
102   Записывает в Node->UV значение ComputeLocalUV(SeedFrame, GetPosition(NbrPointID))
103   Записывает в Node->GraphDistance значение Node->UV.Length()
104   Записывает в Node->bFrozen значение true
105   Вызывает check(Queue.Contains(NbrPointID) == false)
106   Вызывает Queue.Insert(NbrPointID, float(Node->GraphDistance))
109 Вызывает ProcessQueueUntilTermination(ComputeToMaxDistanceIn)
```

<a id="sym-1437329"></a>

## UE::Geometry::TMeshLocalParam::ComputeToMaxDistance

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 119 · function

```
void UE::Geometry::TMeshLocalParam::ComputeToMaxDistance(int32 CenterPointVtxID,const FFrame3d & CenterPointFrame,double ComputeToMaxDistanceIn)
```

AST · строки 119–134

```
121 Записывает в SeedFrame значение CenterPointFrame
122 Записывает в MaxGraphDistance значение 0.0f
123 Записывает в MaxUVDistance значение 0.0f
126 Объявляет — FGraphNode* CenterNode = GetNodeForPointSetID(CenterPointVtxID, true);
127 Записывает в CenterNode->UV значение FVector2d::Zero()
128 Записывает в CenterNode->GraphDistance значение 0
129 Записывает в CenterNode->bFrozen значение true
131 Вызывает Queue.Insert(CenterPointVtxID, 0)
133 Вызывает ProcessQueueUntilTermination(ComputeToMaxDistanceIn)
```

<a id="sym-1437330"></a>

## UE::Geometry::TMeshLocalParam::TransformUV

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 141 · function

```
void UE::Geometry::TMeshLocalParam::TransformUV(double Scale,FVector2d Translate)
```

AST · строки 141–150

```
143 Перебор — for (FGraphNode& Node : AllocatedNodes)
145   Если (Node.bFrozen)
147     Записывает в Node.UV значение (Node.UV * Scale) + Translate
```

<a id="sym-1437331"></a>

## UE::Geometry::TMeshLocalParam::GetMaxGraphDistance

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 157 · function

```
double UE::Geometry::TMeshLocalParam::GetMaxGraphDistance() const
```

AST · строки 157–160

```
159 Возвращает MaxGraphDistance
```

<a id="sym-1437332"></a>

## UE::Geometry::TMeshLocalParam::GetMaxUVDistance

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 165 · function

```
double UE::Geometry::TMeshLocalParam::GetMaxUVDistance() const
```

AST · строки 165–168

```
167 Возвращает MaxUVDistance
```

<a id="sym-1437333"></a>

## UE::Geometry::TMeshLocalParam::HasUV

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 173 · function

```
bool UE::Geometry::TMeshLocalParam::HasUV(int32 PointID) const
```

AST · строки 173–177

```
175 Объявляет — const FGraphNode* Node = GetNodeForPointSetID(PointID);
176 Возвращает (Node != nullptr && Node->bFrozen)
```

<a id="sym-1437334"></a>

## UE::Geometry::TMeshLocalParam::GetPointsWithUV

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 182 · function

```
void UE::Geometry::TMeshLocalParam::GetPointsWithUV(TArray<int32> & Points) const
```

AST · строки 182–192

```
184 Вызывает Points.Empty(AllocatedNodes.Num())
185 Перебор — for (const FGraphNode& Node : AllocatedNodes)
187   Если (Node.bFrozen)
189     Вызывает Points.Add(Node.PointID)
```

<a id="sym-1437335"></a>

## UE::Geometry::TMeshLocalParam::GetUV

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 197 · function

```
FVector2d UE::Geometry::TMeshLocalParam::GetUV(int32 PointID) const
```

AST · строки 197–201

```
199 Объявляет — const FGraphNode* Node = GetNodeForPointSetID(PointID);
200 Возвращает (Node != nullptr && Node->bFrozen) ? Node->UV : InvalidUV()
```

<a id="sym-1437336"></a>

## UE::Geometry::TMeshLocalParam::GetAllComputedUVs

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 210 · function

```
void UE::Geometry::TMeshLocalParam::GetAllComputedUVs(TArray<int32> & PointIDsOut,TArray<FVector2d> & PointUVsOut,double MaxUVMagnitude=TNumericLimits<float>::Max (),double MaxGraphDist=TNumericLimits<float>::Max ()) const
```

AST · строки 210–225

```
216 Объявляет — double MaxUVMagSqr = MaxUVMagnitude * MaxUVMagnitude;
217 Перебор — for (const FGraphNode& Node : AllocatedNodes)
219   Если (Node.bFrozen && Node.GraphDistance < MaxGraphDist && Node.UV.SquaredLength() < MaxUVMagSqr)
221     Вызывает PointIDsOut.Add(Node.PointID)
222     Вызывает PointUVsOut.Add(Node.UV)
```

<a id="sym-1437337"></a>

## UE::Geometry::TMeshLocalParam::ApplyUVs

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 232 · function

```
void UE::Geometry::TMeshLocalParam::ApplyUVs(TFunctionRef<void (int32 PointID,const FVector2d & UV)> ApplyFunc) const
```

AST · строки 232–241

```
234 Перебор — for ( const FGraphNode& Node : AllocatedNodes )
236   Если (Node.bFrozen)
238     Вызывает ApplyFunc(Node.PointID, Node.UV)
```

<a id="sym-1437338"></a>

## UE::Geometry::TMeshLocalParam::GetUVBounds

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 247 · function

```
FAxisAlignedBox2d UE::Geometry::TMeshLocalParam::GetUVBounds() const
```

AST · строки 247–258

```
249 Объявляет — FAxisAlignedBox2d Bounds = FAxisAlignedBox2d::Empty();
250 Перебор — for (const FGraphNode& Node : AllocatedNodes)
252   Если (Node.bFrozen)
254     Вызывает Bounds.Contain(Node.UV)
257 Возвращает Bounds
```

<a id="sym-1437339"></a>

## UE::Geometry::TMeshLocalParam::GetPosition

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 265 · function

```
FVector3d UE::Geometry::TMeshLocalParam::GetPosition(const int32 PointID) const
```

Возвращает результат PointSet->GetVertex с аргументами PointID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает PointSet->GetVertex(PointID)
```

<a id="sym-1437340"></a>

## UE::Geometry::TMeshLocalParam::GetNormal

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 270 · function

```
FVector3d UE::Geometry::TMeshLocalParam::GetNormal(const int32 PointID) const
```

AST · строки 270–286

```
272 Если (PointSet->HasVertexNormals())
274   Возвращает FVector3d(PointSet->GetVertexNormal(PointID))
277 Иначе
277   Если (std::is_same_v<PointSetType, FDynamicMesh3>)
279     Возвращает FMeshNormals::ComputeVertexNormal(*PointSet, PointID)
281   Иначе
283     Вызывает ensureMsgf(false, TEXT("Local parameterization requires vertex normals!"))
284     Возвращает FVector3d::UnitY()
```

<a id="sym-1437341"></a>

## UE::Geometry::TMeshLocalParam::GetFrame

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 303 · function

```
FFrame3d UE::Geometry::TMeshLocalParam::GetFrame(const FGraphNode & Node) const
```

AST · строки 303–306

```
305 Возвращает FFrame3d(GetPosition(Node.PointID), Node.CachedNormal)
```

<a id="sym-1437342"></a>

## UE::Geometry::TMeshLocalParam::InvalidUV

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 317 · function

```
FVector2d UE::Geometry::TMeshLocalParam::InvalidUV()
```

AST · строки 317–317

```
317 Возвращает FVector2d(TNumericLimits<double>::Max(), TNumericLimits<double>::Max())
```

<a id="sym-1437343"></a>

## UE::Geometry::TMeshLocalParam::ProcessQueueUntilTermination

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 327 · function

```
void UE::Geometry::TMeshLocalParam::ProcessQueueUntilTermination(double MaxDistance)
```

AST · строки 327–368

```
329 Цикл с условием — while (Queue.GetCount() > 0)
331   Объявляет — int32 NextID = Queue.Dequeue();
332   Объявляет — FGraphNode* Node = GetNodeForPointSetID(NextID, false);
333   Вызывает check(Node != nullptr)
335   Записывает в MaxGraphDistance значение TMathUtil<double>::Max(Node->GraphDistance, MaxGraphDistance)
336   Если (MaxGraphDistance > MaxDistance)
338     Завершает вызов без значения
341   Если (Node->ParentPointID >= 0)
343     Выбор ветви — switch (ParamMode)
345       Ветка ELocalParamTypes::ExponentialMap
346         Вызывает UpdateUVExpmap(*Node)
347         Выходит из ближайшего цикла или switch — break;
348       Ветка ELocalParamTypes::ExponentialMapUpwindAvg
349         Вызывает UpdateUVExpmapUpwind(*Node)
350         Выходит из ближайшего цикла или switch — break;
351       Ветка ELocalParamTypes::PlanarProjection
352         Вызывает UpdateUVPlanar(*Node)
353         Выходит из ближайшего цикла или switch — break;
357   Объявляет — double UVDistSqr = Node->UV.SquaredLength();
358   Если (UVDistSqr > MaxUVDistance)
360     Записывает в MaxUVDistance значение UVDistSqr
363   Записывает в Node->bFrozen значение true
364   Вызывает UpdateNeighboursSparse(Node)
367 Записывает в MaxUVDistance значение TMathUtil<double>::Sqrt(MaxUVDistance)
```

<a id="sym-1437344"></a>

## UE::Geometry::TMeshLocalParam::ComputeLocalUV

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 372 · function

```
FVector2d UE::Geometry::TMeshLocalParam::ComputeLocalUV(const FFrame3d & Frame,FVector3d Position) const
```

AST · строки 372–377

```
374 Обновляет Position операцией -= с Frame.Origin
375 Объявляет — FVector2d UV(Position.Dot(Frame.X()), Position.Dot(Frame.Y()));
376 Возвращает UV
```

<a id="sym-1437345"></a>

## UE::Geometry::TMeshLocalParam::PropagateUV

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 380 · function

```
FVector2d UE::Geometry::TMeshLocalParam::PropagateUV(const FVector3d & Position,const FVector2d & NbrUV,const FFrame3d & NbrFrame,const FFrame3d & SeedFrameIn) const
```

AST · строки 380–407

```
383 Объявляет — FVector2d LocalUV = ComputeLocalUV(NbrFrame, Position);
385 Объявляет — FFrame3d SeedToLocal(SeedFrameIn);
386 Вызывает SeedToLocal.AlignAxis(2, NbrFrame.Z())
388 Объявляет — FVector3d vAlignedSeedX = SeedToLocal.X();
389 Объявляет — FVector3d vLocalX = NbrFrame.X();
391 Объявляет — double CosTheta = vLocalX.Dot(vAlignedSeedX);
394 Объявляет — double Temp = 1.0 - CosTheta * CosTheta;
395 Если (Temp < 0)
397   Записывает в Temp значение 0
399 Объявляет — double SinTheta = (double)TMathUtil<double>::Sqrt(Temp);
400 Объявляет — FVector3d vCross = vLocalX.Cross(vAlignedSeedX);
401 Если ( vCross.Dot(NbrFrame.Z()) < 0)
403   Записывает в SinTheta значение -SinTheta
405 Объявляет — FMatrix2d FrameRotateMat(CosTheta, SinTheta, -SinTheta, CosTheta);
406 Возвращает NbrUV + FrameRotateMat * LocalUV
```

<a id="sym-1437346"></a>

## UE::Geometry::TMeshLocalParam::UpdateUVExpmap

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 410 · function

```
void UE::Geometry::TMeshLocalParam::UpdateUVExpmap(FGraphNode & Node)
```

AST · строки 410–418

```
412 Объявляет — FGraphNode* ParentNode = GetNodeForPointSetID(Node.ParentPointID, false);
413 Вызывает check(ParentNode != nullptr)
415 Объявляет — FFrame3d ParentFrame = GetFrame(*ParentNode);
417 Записывает в Node.UV значение PropagateUV(GetPosition(Node.PointID), ParentNode->UV, ParentFrame, SeedFrame)
```

<a id="sym-1437347"></a>

## UE::Geometry::TMeshLocalParam::UpdateUVExpmapUpwind

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 422 · function

```
void UE::Geometry::TMeshLocalParam::UpdateUVExpmapUpwind(FGraphNode & Node)
```

AST · строки 422–448

```
424 Объявляет — FGraphNode* ParentNode = GetNodeForPointSetID(Node.ParentPointID, false);
425 Вызывает check(ParentNode != nullptr)
427 Объявляет — FVector3d NodePos = GetPosition(Node.PointID);
429 Объявляет — FVector2d AverageUV = FVector2d::Zero();
430 Объявляет — double WeightSum = 0;
431 Объявляет — int32 NbrCount = 0;
432 Перебор — for (int32 NbrPointID : PointSet->VtxVerticesItr(Node.PointID))
434   Объявляет — FGraphNode* NbrNode = GetNodeForPointSetID(NbrPointID, false);
435   Если (NbrNode != nullptr && NbrNode->bFrozen)
437     Объявляет — FFrame3d NbrFrame(GetFrame(*NbrNode));
438     Объявляет — FVector2d NbrUV = PropagateUV(NodePos, NbrNode->UV, NbrFrame, SeedFrame);
439     Объявляет — double Weight = 1.0 / (DistanceSquared(NodePos,NbrFrame.Origin) + TMathUtil<double>::ZeroTolerance);
440     Обновляет AverageUV операцией += с Weight * NbrUV
441     Обновляет WeightSum операцией += с Weight
442     Операция — NbrCount++
445 Вызывает check(NbrCount > 0)
447 Записывает в Node.UV значение AverageUV / WeightSum
```

<a id="sym-1437348"></a>

## UE::Geometry::TMeshLocalParam::UpdateUVPlanar

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 452 · function

```
void UE::Geometry::TMeshLocalParam::UpdateUVPlanar(FGraphNode & Node)
```

AST · строки 452–455

```
454 Записывает в Node.UV значение ComputeLocalUV(SeedFrame, GetPosition(Node.PointID))
```

<a id="sym-1437349"></a>

## UE::Geometry::TMeshLocalParam::GetNodeForPointSetID

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 460 · function

```
FGraphNode * UE::Geometry::TMeshLocalParam::GetNodeForPointSetID(int32 PointSetID,bool bCreateIfMissing)
```

AST · строки 460–492

```
462 Объявляет — const int32* AllocatedIndex = IDToNodeIndexMap.Find(PointSetID);
463 Если (AllocatedIndex == nullptr)
465   Если (bCreateIfMissing)
467     Объявляет — FGraphNode NewNode{ PointSetID, -1, 0, FVector2d::Zero(), false, FVector3d::UnitZ() };
469     Если (bEnableExternalNormals)
471       Записывает в NewNode.CachedNormal значение ExternalNormalFunc(PointSetID)
473     Иначе
475       Записывает в NewNode.CachedNormal значение GetNormal(PointSetID)
478     Объявляет — int32 NewIndex = AllocatedNodes.Num();
479     Вызывает AllocatedNodes.Add(NewNode)
480     Вызывает IDToNodeIndexMap.Add(PointSetID, NewIndex)
481     Возвращает &AllocatedNodes[NewIndex]
483   Иначе
485     Возвращает nullptr
488 Иначе
490   Возвращает &AllocatedNodes[*AllocatedIndex]
```

<a id="sym-1437350"></a>

## UE::Geometry::TMeshLocalParam::GetNodeForPointSetID

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 495 · function

```
const FGraphNode * UE::Geometry::TMeshLocalParam::GetNodeForPointSetID(int32 PointSetID) const
```

AST · строки 495–499

```
497 Объявляет — const int32* AllocatedIndex = IDToNodeIndexMap.Find(PointSetID);
498 Возвращает (AllocatedIndex != nullptr) ? &AllocatedNodes[*AllocatedIndex] : nullptr
```

<a id="sym-1437351"></a>

## UE::Geometry::TMeshLocalParam::UpdateNeighboursSparse

Source/Runtime/GeometryCore/Public/Parameterization/MeshLocalParam.h, строка 505 · function

```
void UE::Geometry::TMeshLocalParam::UpdateNeighboursSparse(FGraphNode * Parent)
```

AST · строки 505–535

```
507 Объявляет — FVector3d ParentPos(GetPosition(Parent->PointID));
508 Объявляет — double ParentDist = Parent->GraphDistance;
510 Перебор — for (int32 NbrPointID : PointSet->VtxVerticesItr(Parent->PointID))
512   Объявляет — FGraphNode* NbrNode = GetNodeForPointSetID(NbrPointID, true);
513   Если (NbrNode->bFrozen)
515     Переходит к следующей итерации — continue;
518   Объявляет — double NbrDist = ParentDist + Distance(ParentPos, GetPosition(NbrPointID));
519   Если (Queue.Contains(NbrPointID))
521     Если (NbrDist < NbrNode->GraphDistance)
523       Записывает в NbrNode->ParentPointID значение Parent->PointID
524       Записывает в NbrNode->GraphDistance значение NbrDist
525       Вызывает Queue.Update(NbrPointID, float(NbrNode->GraphDistance))
528   Иначе
530     Записывает в NbrNode->ParentPointID значение Parent->PointID
531     Записывает в NbrNode->GraphDistance значение NbrDist
532     Вызывает Queue.Insert(NbrPointID, float(NbrNode->GraphDistance))
```

<a id="sym-1437352"></a>

## UE::Geometry::FUVPacker::IUVMeshView::~IUVMeshView

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 31 · prototype

```
UE::Geometry::FUVPacker::IUVMeshView::~IUVMeshView()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1437353"></a>

## UE::Geometry::FUVPacker::IUVMeshView::GetTriangle

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 32 · prototype

```
FIndex3i UE::Geometry::FUVPacker::IUVMeshView::GetTriangle(int32 TID) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1437354"></a>

## UE::Geometry::FUVPacker::IUVMeshView::GetUVTriangle

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 33 · prototype

```
FIndex3i UE::Geometry::FUVPacker::IUVMeshView::GetUVTriangle(int32 TID) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1437355"></a>

## UE::Geometry::FUVPacker::IUVMeshView::GetVertex

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 34 · prototype

```
FVector3d UE::Geometry::FUVPacker::IUVMeshView::GetVertex(int32 VID) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1437356"></a>

## UE::Geometry::FUVPacker::IUVMeshView::GetUV

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 35 · prototype

```
FVector2f UE::Geometry::FUVPacker::IUVMeshView::GetUV(int32 EID) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1437357"></a>

## UE::Geometry::FUVPacker::IUVMeshView::SetUV

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 36 · prototype

```
void UE::Geometry::FUVPacker::IUVMeshView::SetUV(int32 EID,FVector2f UV)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1437358"></a>

## UE::Geometry::FUVPacker::StandardPack

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 63 · prototype

```
bool UE::Geometry::FUVPacker::StandardPack(IUVMeshView * Mesh,int NumIslands,TFunctionRef<void (int,TArray<int32> &)> CopyIsland)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433750)

Комментарий исходника

```
Standard UE UV layout, similar to that used for Lightmap UVs. 
All UV islands are packed into standard positive-unit-square.
Only supports single-pixel border size.
```

<a id="sym-1437359"></a>

## UE::Geometry::FUVPacker::StandardPack

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 66 · function

```
bool UE::Geometry::FUVPacker::StandardPack(IUVMeshView * Mesh,const TArray<TArray<int>> & UVIslands)
```

AST · строки 66–72

```
68 Возвращает StandardPack(Mesh, UVIslands.Num(), [&UVIslands](int Idx, TArray<int32>& IslandOut) { IslandOut = UVIslands[Idx]; })
```

<a id="sym-1437360"></a>

## UE::Geometry::FUVPacker::StandardPack::__anon163ce2f60102

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 69 · function

```
UE::Geometry::FUVPacker::StandardPack::__anon163ce2f60102(int Idx, TArray<int32>& IslandOut)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [&UVIslands]
70 Записывает в IslandOut значение UVIslands[Idx]
```

<a id="sym-1437361"></a>

## UE::Geometry::FUVPacker::StackPack

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 79 · prototype

```
bool UE::Geometry::FUVPacker::StackPack(IUVMeshView * Mesh,int NumIslands,TFunctionRef<void (int,TArray<int32> &)> CopyIsland)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433753)

Комментарий исходника

```
Uniformly scale all UV islands so that the largest fits in positive-unit-square,
and translate each islands separately so that it's bbox-min is at the origin.
So the islands are "stacked" and all fit in the unit box.
```

<a id="sym-1437362"></a>

## UE::Geometry::FUVPacker::StackPack

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 82 · function

```
bool UE::Geometry::FUVPacker::StackPack(IUVMeshView * Mesh,const TArray<TArray<int>> & UVIslands)
```

AST · строки 82–88

```
84 Возвращает StackPack(Mesh, UVIslands.Num(), [&UVIslands](int Idx, TArray<int32>& IslandOut) { IslandOut = UVIslands[Idx]; })
```

<a id="sym-1437363"></a>

## UE::Geometry::FUVPacker::StackPack::__anon163ce2f60202

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 85 · function

```
UE::Geometry::FUVPacker::StackPack::__anon163ce2f60202(int Idx, TArray<int32>& IslandOut)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [&UVIslands]
86 Записывает в IslandOut значение UVIslands[Idx]
```

<a id="sym-1437364"></a>

## UE::Geometry::FUVPacker::GetIslandStats

Source/Runtime/GeometryCore/Public/Parameterization/UVPacking.h, строка 95 · prototype

```
void UE::Geometry::FUVPacker::GetIslandStats(IUVMeshView * Mesh,const TArray<int32> & Island,FAxisAlignedBox2d & IslandBoundsOut,double & IslandScaleFactorOut,double & UVAreaOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433754)

Комментарий исходника

```
Compute common stats used by the packing algorithms to transform UV islands
```

<a id="sym-1437365"></a>

## UE::Geometry::TPlane3::TPlane3

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 25 · function

```
UE::Geometry::TPlane3::TPlane3()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1437366"></a>

## UE::Geometry::TPlane3::TPlane3

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 27 · function

```
UE::Geometry::TPlane3::TPlane3(const UE::Math::TVector<RealType> & Normal,double Constant)
```

AST · строки 27–29

```
27 Инициализирует — : Normal(Normal), Constant(Constant)
28 Пустое тело функции.
```

<a id="sym-1437367"></a>

## UE::Geometry::TPlane3::TPlane3

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 34 · function

```
UE::Geometry::TPlane3::TPlane3(const UE::Math::TVector<RealType> & Normal,const UE::Math::TVector<RealType> & Point)
```

AST · строки 34–36

```
34 Инициализирует — : Normal(Normal), Constant(Normal.Dot(Point))
35 Пустое тело функции.
```

<a id="sym-1437368"></a>

## UE::Geometry::TPlane3::TPlane3

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 42 · function

```
UE::Geometry::TPlane3::TPlane3(const UE::Math::TVector<RealType> & P0,const UE::Math::TVector<RealType> & P1,const UE::Math::TVector<RealType> & P2)
```

AST · строки 42–46

```
44 Записывает в Normal значение VectorUtil::Normal(P0, P1, P2)
45 Записывает в Constant значение Normal.Dot(P0)
```

<a id="sym-1437369"></a>

## UE::Geometry::TPlane3::TPlane3

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 48 · function

```
UE::Geometry::TPlane3::TPlane3(const FPlane & Plane)
```

AST · строки 48–50

```
48 Инициализирует — : TPlane3(Plane.GetNormal(), Plane.W)
49 Пустое тело функции.
```

<a id="sym-1437370"></a>

## UE::Geometry::TPlane3::operator FPlane

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 52 · function

```
UE::Geometry::TPlane3::operator FPlane() const
```

Возвращает результат FPlane с аргументами Normal.X, Normal.Y, Normal.Z, Constant. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–55

```
54 Возвращает FPlane(Normal.X, Normal.Y, Normal.Z, Constant)
```

<a id="sym-1437371"></a>

## UE::Geometry::TPlane3::Transform

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 60 · function

```
void UE::Geometry::TPlane3::Transform(const TTransform<RealType> & Tr)
```

AST · строки 60–67

```
62 Объявляет — TVector<RealType> TransformedOrigin = Tr.TransformPosition(Normal * Constant);
64 Записывает в Normal значение VectorUtil::TransformNormal(Tr, Normal)
66 Записывает в Constant значение Normal.Dot(TransformedOrigin)
```

<a id="sym-1437372"></a>

## UE::Geometry::TPlane3::InverseTransform

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 72 · function

```
void UE::Geometry::TPlane3::InverseTransform(const TTransform<RealType> & Tr)
```

AST · строки 72–79

```
74 Объявляет — TVector<RealType> TransformedOrigin = Tr.InverseTransformPosition(Normal * Constant);
76 Записывает в Normal значение VectorUtil::InverseTransformNormal(Tr, Normal)
78 Записывает в Constant значение Normal.Dot(TransformedOrigin)
```

<a id="sym-1437373"></a>

## UE::Geometry::TPlane3::DistanceTo

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 88 · function

```
double UE::Geometry::TPlane3::DistanceTo(const UE::Math::TVector<RealType> & P) const
```

AST · строки 88–91

```
90 Возвращает Normal.Dot(P) - Constant
```

<a id="sym-1437374"></a>

## UE::Geometry::TPlane3::WhichSide

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 99 · function

```
int UE::Geometry::TPlane3::WhichSide(const UE::Math::TVector<RealType> & P) const
```

AST · строки 99–114

```
101 Объявляет — double Distance = DistanceTo(P);
102 Если (Distance < 0)
104   Возвращает -1
106 Иначе
106   Если (Distance > 0)
108     Возвращает +1
110   Иначе
112     Возвращает 0
```

<a id="sym-1437375"></a>

## UE::Geometry::TPlane3::FindLineIntersection

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 126 · function

```
bool UE::Geometry::TPlane3::FindLineIntersection(const UE::Math::TVector<RealType> & LineOrigin,const UE::Math::TVector<RealType> & LineDirection,UE::Math::TVector<RealType> & IntersectionPointOut) const
```

AST · строки 126–140

```
131 Объявляет — RealType NormalDot = LineDirection.Dot(Normal);
132 Если ( TMathUtil<RealType>::Abs(NormalDot) < TMathUtil<RealType>::ZeroTolerance )
134   Записывает в IntersectionPointOut значение TVector<RealType>(TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max())
135   Возвращает false
137 Объявляет — RealType t = -(LineOrigin.Dot(Normal) - Constant) / NormalDot;
138 Записывает в IntersectionPointOut значение LineOrigin + t * LineDirection
139 Возвращает true
```

<a id="sym-1437376"></a>

## UE::Geometry::TPlane3::ClipSegment

Source/Runtime/GeometryCore/Public/PlaneTypes.h, строка 161 · function

```
EClipSegmentType UE::Geometry::TPlane3::ClipSegment(UE::Math::TVector<RealType> & Point0,UE::Math::TVector<RealType> & Point1) const
```

AST · строки 161–200

```
163 Объявляет — RealType Dist0 = DistanceTo(Point0);
164 Объявляет — RealType Dist1 = DistanceTo(Point1);
165 Если (Dist0 <= 0 && Dist1 <= 0)
167   Возвращает EClipSegmentType::FullyClipped
169 Иначе
169   Если (Dist0 * Dist1 > 0)
171     Возвращает EClipSegmentType::NotClipped
174 Объявляет — TVector<RealType> DirectionVec = Point1 - Point0;
175 Объявляет — TVector<RealType> Direction = Normalized(DirectionVec);
176 Объявляет — RealType Length = DirectionVec.Dot(Direction);
179 Объявляет — RealType NormalDot = Direction.Dot(Normal);
180 Если ( TMathUtil<RealType>::Abs(NormalDot) < TMathUtil<RealType>::ZeroTolerance )
182   Возвращает EClipSegmentType::NotClipped
185 Объявляет — RealType LineT = -Dist0 / NormalDot;
186 Если (LineT > 0 && LineT < Length)
188   Если (NormalDot < 0)
190     Записывает в Point1 значение Point0 + LineT * Direction
191     Возвращает EClipSegmentType::SecondClipped
193   Иначе
195     Обновляет Point0 операцией += с LineT * Direction
196     Возвращает EClipSegmentType::FirstClipped
199 Возвращает EClipSegmentType::NotClipped
```

<a id="sym-1437377"></a>

## UE::Geometry::TPolygon2::TPolygon2

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 38 · function

```
UE::Geometry::TPolygon2::TPolygon2()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1437378"></a>

## UE::Geometry::TPolygon2::TPolygon2

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 45 · function

```
UE::Geometry::TPolygon2::TPolygon2(TArray<TVector2<T>> VertexList)
```

AST · строки 45–47

```
45 Инициализирует — : Vertices(MoveTemp(VertexList))
46 Пустое тело функции.
```

<a id="sym-1437379"></a>

## UE::Geometry::TPolygon2::TPolygon2

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 50 · function

```
UE::Geometry::TPolygon2::TPolygon2(const TArray<OtherVertexType> & VertexList)
```

AST · строки 50–57

```
52 Вызывает Vertices.Reserve(VertexList.Num())
53 Перебор — for (const OtherVertexType& OtherVtx : VertexList)
55   Вызывает Vertices.Add( TVector2<T>(OtherVtx.X, OtherVtx.Y) )
```

<a id="sym-1437380"></a>

## UE::Geometry::TPolygon2::TPolygon2

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 63 · function

```
UE::Geometry::TPolygon2::TPolygon2(TArrayView<const TVector2<T>> VertexArray,TArrayView<const int32> VertexIndices)
```

AST · строки 63–70

```
65 Вызывает Vertices.SetNum(VertexIndices.Num())
66 Цикл — for (int32 Idx = 0; Idx < VertexIndices.Num(); Idx++)
68   Записывает в Vertices[Idx] значение VertexArray[VertexIndices[Idx]]
```

<a id="sym-1437381"></a>

## UE::Geometry::TPolygon2::operator []

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 75 · function

```
const TVector2<T> & UE::Geometry::TPolygon2::operator [](int Index) const
```

Возвращает результат индексирования Vertices значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 75–78

```
77 Возвращает Vertices[Index]
```

<a id="sym-1437382"></a>

## UE::Geometry::TPolygon2::operator []

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 83 · function

```
TVector2<T> & UE::Geometry::TPolygon2::operator [](int Index)
```

Возвращает результат индексирования Vertices значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 83–86

```
85 Возвращает Vertices[Index]
```

<a id="sym-1437383"></a>

## UE::Geometry::TPolygon2::Start

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 92 · function

```
const TVector2<T> & UE::Geometry::TPolygon2::Start() const
```

Возвращает результат индексирования Vertices значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 92–95

```
94 Возвращает Vertices[0]
```

<a id="sym-1437384"></a>

## UE::Geometry::TPolygon2::GetVertices

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 100 · function

```
const TArray<TVector2<T>> & UE::Geometry::TPolygon2::GetVertices() const
```

Границы Ctags · строки 100–103

```
102 Возвращает Vertices
```

<a id="sym-1437385"></a>

## UE::Geometry::TPolygon2::VertexCount

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 108 · function

```
int UE::Geometry::TPolygon2::VertexCount() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Vertices.Num()
```

<a id="sym-1437386"></a>

## UE::Geometry::TPolygon2::AppendVertex

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 116 · function

```
void UE::Geometry::TPolygon2::AppendVertex(const TVector2<T> & Position)
```

Передаёт управление Vertices.Add с аргументами Position. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает Vertices.Add(Position)
```

<a id="sym-1437387"></a>

## UE::Geometry::TPolygon2::AppendVertices

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 124 · function

```
void UE::Geometry::TPolygon2::AppendVertices(const TArray<TVector2<T>> & NewVertices)
```

Передаёт управление Vertices.Append с аргументами NewVertices. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает Vertices.Append(NewVertices)
```

<a id="sym-1437388"></a>

## UE::Geometry::TPolygon2::Set

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 132 · function

```
void UE::Geometry::TPolygon2::Set(int VertexIndex,const TVector2<T> & Position)
```

AST · строки 132–135

```
134 Записывает в Vertices[VertexIndex] значение Position
```

<a id="sym-1437389"></a>

## UE::Geometry::TPolygon2::RemoveVertex

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 140 · function

```
void UE::Geometry::TPolygon2::RemoveVertex(int VertexIndex)
```

Передаёт управление Vertices.RemoveAt с аргументами VertexIndex. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает Vertices.RemoveAt(VertexIndex)
```

<a id="sym-1437390"></a>

## UE::Geometry::TPolygon2::SetVertices

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 148 · function

```
void UE::Geometry::TPolygon2::SetVertices(const TArray<TVector2<T>> & NewVertices)
```

Выполняет присваивание Vertices из NewVertices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в Vertices значение NewVertices
```

<a id="sym-1437391"></a>

## UE::Geometry::TPolygon2::Reverse

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 157 · function

```
void UE::Geometry::TPolygon2::Reverse()
```

Передаёт управление Algo::Reverse с аргументами Vertices. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает Algo::Reverse(Vertices)
```

<a id="sym-1437392"></a>

## UE::Geometry::TPolygon2::GetTangent

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 167 · function

```
TVector2<T> UE::Geometry::TPolygon2::GetTangent(int VertexIndex) const
```

AST · строки 167–170

```
169 Возвращает CurveUtil::Tangent<T, TVector2<T>, true>(Vertices, VertexIndex)
```

<a id="sym-1437393"></a>

## UE::Geometry::TPolygon2::GetNormal

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 177 · function

```
TVector2<T> UE::Geometry::TPolygon2::GetNormal(int VertexIndex) const
```

AST · строки 177–180

```
179 Возвращает PerpCW(GetTangent(VertexIndex))
```

<a id="sym-1437394"></a>

## UE::Geometry::TPolygon2::GetNormal_FaceAvg

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 188 · function

```
TVector2<T> UE::Geometry::TPolygon2::GetNormal_FaceAvg(int VertexIndex) const
```

AST · строки 188–191

```
190 Возвращает CurveUtil::GetNormal_FaceAvg2<T, TVector2<T>, true>(Vertices, VertexIndex)
```

<a id="sym-1437395"></a>

## UE::Geometry::TPolygon2::Bounds

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 197 · function

```
TAxisAlignedBox2<T> UE::Geometry::TPolygon2::Bounds() const
```

AST · строки 197–200

```
199 Возвращает TAxisAlignedBox2<T>(Vertices)
```

<a id="sym-1437396"></a>

## UE::Geometry::TPolygon2::SegmentIterator::operator !

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 209 · function

```
bool UE::Geometry::TPolygon2::SegmentIterator::operator !()
```

AST · строки 209–212

```
211 Возвращает i < polygon->VertexCount()
```

<a id="sym-1437397"></a>

## UE::Geometry::TPolygon2::SegmentIterator::operator *

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 213 · function

```
TSegment2<T> UE::Geometry::TPolygon2::SegmentIterator::operator *() const
```

AST · строки 213–217

```
215 Вызывает check(polygon != nullptr && i < polygon->VertexCount())
216 Возвращает TSegment2<T>(polygon->Vertices[i], polygon->Vertices[(i+1) % polygon->VertexCount()])
```

<a id="sym-1437398"></a>

## UE::Geometry::TPolygon2::SegmentIterator::operator ++

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 219 · function

```
SegmentIterator & UE::Geometry::TPolygon2::SegmentIterator::operator ++()
```

Границы Ctags · строки 219–223

```
221 Операция — i++
222 Возвращает *this
```

<a id="sym-1437399"></a>

## UE::Geometry::TPolygon2::SegmentIterator::operator ++

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 224 · function

```
SegmentIterator UE::Geometry::TPolygon2::SegmentIterator::operator ++(int)
```

AST · строки 224–229

```
226 Объявляет — SegmentIterator copy(*this);
227 Операция — i++
228 Возвращает copy
```

<a id="sym-1437400"></a>

## UE::Geometry::TPolygon2::SegmentIterator::operator ==

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 230 · function

```
bool UE::Geometry::TPolygon2::SegmentIterator::operator ==(const SegmentIterator & i2) const
```

AST · строки 230–230

```
230 Возвращает i2.polygon == polygon && i2.i == i
```

<a id="sym-1437401"></a>

## UE::Geometry::TPolygon2::SegmentIterator::operator !=

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 231 · function

```
bool UE::Geometry::TPolygon2::SegmentIterator::operator !=(const SegmentIterator & i2) const
```

AST · строки 231–231

```
231 Возвращает i2.polygon != polygon || i2.i != i
```

<a id="sym-1437402"></a>

## UE::Geometry::TPolygon2::SegmentIterator::SegmentIterator

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 235 · function

```
UE::Geometry::TPolygon2::SegmentIterator::SegmentIterator(const TPolygon2 * p,int iCur)
```

AST · строки 235–235

```
235 Инициализирует — : polygon(p), i(iCur)
235 Пустое тело функции.
```

<a id="sym-1437403"></a>

## UE::Geometry::TPolygon2::SegmentItr

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 240 · function

```
SegmentIterator UE::Geometry::TPolygon2::SegmentItr() const
```

Возвращает результат SegmentIterator с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает SegmentIterator(this, 0)
```

<a id="sym-1437404"></a>

## UE::Geometry::TPolygon2::SegmentEnumerable::SegmentEnumerable

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 252 · function

```
UE::Geometry::TPolygon2::SegmentEnumerable::SegmentEnumerable()
```

AST · строки 252–252

```
252 Инициализирует — : polygon(nullptr)
252 Пустое тело функции.
```

<a id="sym-1437405"></a>

## UE::Geometry::TPolygon2::SegmentEnumerable::SegmentEnumerable

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 253 · function

```
UE::Geometry::TPolygon2::SegmentEnumerable::SegmentEnumerable(const TPolygon2<T> * p)
```

AST · строки 253–253

```
253 Инициализирует — : polygon(p)
253 Пустое тело функции.
```

<a id="sym-1437406"></a>

## UE::Geometry::TPolygon2::SegmentEnumerable::begin

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 254 · function

```
SegmentIterator UE::Geometry::TPolygon2::SegmentEnumerable::begin()
```

Возвращает результат polygon->SegmentItr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает polygon->SegmentItr()
```

<a id="sym-1437407"></a>

## UE::Geometry::TPolygon2::SegmentEnumerable::end

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 255 · function

```
SegmentIterator UE::Geometry::TPolygon2::SegmentEnumerable::end()
```

AST · строки 255–255

```
255 Возвращает SegmentIterator(polygon, polygon->VertexCount())
```

<a id="sym-1437408"></a>

## UE::Geometry::TPolygon2::Segments

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 261 · function

```
SegmentEnumerable UE::Geometry::TPolygon2::Segments() const
```

Возвращает результат SegmentEnumerable с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает SegmentEnumerable(this)
```

<a id="sym-1437409"></a>

## UE::Geometry::TPolygon2::IsClockwise

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 270 · function

```
bool UE::Geometry::TPolygon2::IsClockwise() const
```

AST · строки 270–273

```
272 Возвращает SignedArea() < 0
```

<a id="sym-1437410"></a>

## UE::Geometry::TPolygon2::SignedArea

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 278 · function

```
T UE::Geometry::TPolygon2::SignedArea() const
```

AST · строки 278–281

```
280 Возвращает CurveUtil::SignedArea2<T, TVector2<T>>(Vertices)
```

<a id="sym-1437411"></a>

## UE::Geometry::TPolygon2::Area

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 286 · function

```
T UE::Geometry::TPolygon2::Area() const
```

AST · строки 286–289

```
288 Возвращает TMathUtil<T>::Abs(SignedArea())
```

<a id="sym-1437412"></a>

## UE::Geometry::TPolygon2::Perimeter

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 294 · function

```
T UE::Geometry::TPolygon2::Perimeter() const
```

AST · строки 294–297

```
296 Возвращает CurveUtil::ArcLength<T, TVector2<T>>(Vertices, true)
```

<a id="sym-1437413"></a>

## UE::Geometry::TPolygon2::NeighbourPoints

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 303 · function

```
void UE::Geometry::TPolygon2::NeighbourPoints(int VertexIdx,TVector2<T> & OutPrevNbr,TVector2<T> & OutNextNbr) const
```

AST · строки 303–306

```
305 Вызывает CurveUtil::GetPrevNext<T, TVector2<T>, true>(Vertices, VertexIdx, OutPrevNbr, OutNextNbr)
```

<a id="sym-1437414"></a>

## UE::Geometry::TPolygon2::NeighbourVectors

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 312 · function

```
void UE::Geometry::TPolygon2::NeighbourVectors(int VertexIdx,TVector2<T> & OutToPrev,TVector2<T> & OutToNext,bool bNormalize=false) const
```

AST · строки 312–315

```
314 Вызывает CurveUtil::GetVectorsToPrevNext<T, TVector2<T>, true>(Vertices, VertexIdx, OutToPrev, OutToNext, bNormalize)
```

<a id="sym-1437415"></a>

## UE::Geometry::TPolygon2::OpeningAngleDeg

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 321 · function

```
T UE::Geometry::TPolygon2::OpeningAngleDeg(int iVertex) const
```

AST · строки 321–326

```
323 Объявляет — TVector2<T> e0, e1;
324 Вызывает NeighbourVectors(iVertex, e0, e1, true)
325 Возвращает AngleD(e0, e1)
```

<a id="sym-1437416"></a>

## UE::Geometry::TPolygon2::WindingIntegral

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 332 · function

```
T UE::Geometry::TPolygon2::WindingIntegral(const TVector2<T> & QueryPoint) const
```

AST · строки 332–335

```
334 Возвращает CurveUtil::WindingIntegral2<T, TVector2<T>>(Vertices, QueryPoint)
```

<a id="sym-1437417"></a>

## UE::Geometry::TPolygon2::IsConvex

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 342 · function

```
bool UE::Geometry::TPolygon2::IsConvex(T RadiansTolerance=TMathUtil<T>::ZeroTolerance,bool bDegenerateIsConvex=true) const
```

AST · строки 342–345

```
344 Возвращает CurveUtil::IsConvex2<T, TVector2<T>>(Vertices, RadiansTolerance, bDegenerateIsConvex)
```

<a id="sym-1437418"></a>

## UE::Geometry::TPolygon2::Contains

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 351 · function

```
bool UE::Geometry::TPolygon2::Contains(const TVector2<T> & QueryPoint) const
```

AST · строки 351–354

```
353 Возвращает CurveUtil::Contains2<T, TVector2<T>>(Vertices, QueryPoint)
```

<a id="sym-1437419"></a>

## UE::Geometry::TPolygon2::Overlaps

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 361 · function

```
bool UE::Geometry::TPolygon2::Overlaps(const TPolygon2<T> & OtherPoly) const
```

AST · строки 361–395

```
363 Если (!Bounds().Intersects(OtherPoly.Bounds()))
365   Возвращает false
368 Цикл — for (int i = 0, N = OtherPoly.VertexCount(); i < N; ++i)
370   Если (Contains(OtherPoly[i]))
372     Возвращает true
376 Цикл — for (int i = 0, N = VertexCount(); i < N; ++i)
378   Если (OtherPoly.Contains(Vertices[i]))
380     Возвращает true
384 Перебор — for (TSegment2<T> seg : Segments())
386   Перебор — for (TSegment2<T> oseg : OtherPoly.Segments())
388     Если (seg.Intersects(oseg))
390       Возвращает true
394 Возвращает false
```

<a id="sym-1437420"></a>

## UE::Geometry::TPolygon2::Contains

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 400 · function

```
bool UE::Geometry::TPolygon2::Contains(const TPolygon2<T> & OtherPoly) const
```

AST · строки 400–419

```
404 Объявляет — int N = OtherPoly.VertexCount();
405 Цикл — for (int i = 0; i < N; ++i)
407   Если (Contains(OtherPoly[i]) == false)
409     Возвращает false
413 Если (Intersects(OtherPoly))
415   Возвращает false
418 Возвращает true
```

<a id="sym-1437421"></a>

## UE::Geometry::TPolygon2::Contains

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 425 · function

```
bool UE::Geometry::TPolygon2::Contains(const TSegment2<T> & Segment) const
```

AST · строки 425–441

```
428 Если (Contains(Segment.StartPoint()) == false || Contains(Segment.EndPoint()) == false)
430   Возвращает false
433 Перебор — for (TSegment2<T> seg : Segments())
435   Если (seg.Intersects(Segment))
437     Возвращает false
440 Возвращает true
```

<a id="sym-1437422"></a>

## UE::Geometry::TPolygon2::ClipConvex

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 446 · function

```
void UE::Geometry::TPolygon2::ClipConvex(const TAxisAlignedBox2<T> & Bounds)
```

AST · строки 446–449

```
448 Вызывает CurveUtil::ClipConvexToBounds<T, TVector2<T>, true, 2>(Vertices, Bounds.Min, Bounds.Max)
```

<a id="sym-1437423"></a>

## UE::Geometry::TPolygon2::Intersects

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 455 · function

```
bool UE::Geometry::TPolygon2::Intersects(const TPolygon2<T> & OtherPoly) const
```

AST · строки 455–473

```
457 Если (!Bounds().Intersects(OtherPoly.Bounds()))
459   Возвращает false
462 Перебор — for (TSegment2<T> seg : Segments())
464   Перебор — for (TSegment2<T> oseg : OtherPoly.Segments())
466     Если (seg.Intersects(oseg))
468       Возвращает true
472 Возвращает false
```

<a id="sym-1437424"></a>

## UE::Geometry::TPolygon2::Intersects

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 479 · function

```
bool UE::Geometry::TPolygon2::Intersects(const TSegment2<T> & Segment) const
```

AST · строки 479–496

```
482 Если (Contains(Segment.StartPoint()) == true || Contains(Segment.EndPoint()) == true)
484   Возвращает true
488 Перебор — for (TSegment2<T> seg : Segments())
490   Если (seg.Intersects(Segment))
492     Возвращает true
495 Возвращает false
```

<a id="sym-1437425"></a>

## UE::Geometry::TPolygon2::FindIntersections

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 505 · function

```
bool UE::Geometry::TPolygon2::FindIntersections(const TPolygon2<T> & OtherPoly,TArray<TVector2<T>> & OutArray) const
```

AST · строки 505–537

```
507 Если (!Bounds().Intersects(OtherPoly.Bounds()))
509   Возвращает false
512 Объявляет — bool bFoundIntersections = false;
513 Перебор — for (TSegment2<T> seg : Segments())
515   Перебор — for (TSegment2<T> oseg : OtherPoly.Segments())
519     Если (seg.Intersects(oseg))
522       Объявляет — TIntrSegment2Segment2<T> intr(seg, oseg);
523       Если (intr.Find())
525         Записывает в bFoundIntersections значение true
526         Вызывает OutArray.Add(intr.Point0)
527         Если (intr.Quantity == 2)
529           Вызывает OutArray.Add(intr.Point1)
536 Возвращает bFoundIntersections
```

<a id="sym-1437426"></a>

## UE::Geometry::TPolygon2::Segment

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 543 · function

```
TSegment2<T> UE::Geometry::TPolygon2::Segment(int SegmentIndex) const
```

AST · строки 543–546

```
545 Возвращает TSegment2<T>(Vertices[SegmentIndex], Vertices[(SegmentIndex + 1) % Vertices.Num()])
```

<a id="sym-1437427"></a>

## UE::Geometry::TPolygon2::GetSegmentPoint

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 553 · function

```
TVector2<T> UE::Geometry::TPolygon2::GetSegmentPoint(int SegmentIndex,T SegmentParam) const
```

AST · строки 553–557

```
555 Объявляет — TSegment2<T> seg(Vertices[SegmentIndex], Vertices[(SegmentIndex + 1) % Vertices.Num()]);
556 Возвращает seg.PointAt(SegmentParam)
```

<a id="sym-1437428"></a>

## UE::Geometry::TPolygon2::GetSegmentPointUnitParam

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 564 · function

```
TVector2<T> UE::Geometry::TPolygon2::GetSegmentPointUnitParam(int SegmentIndex,T SegmentParam) const
```

AST · строки 564–568

```
566 Объявляет — TSegment2<T> seg(Vertices[SegmentIndex], Vertices[(SegmentIndex + 1) % Vertices.Num()]);
567 Возвращает seg.PointBetween(SegmentParam)
```

<a id="sym-1437429"></a>

## UE::Geometry::TPolygon2::GetNormal

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 576 · function

```
TVector2<T> UE::Geometry::TPolygon2::GetNormal(int iSeg,T SegmentParam) const
```

AST · строки 576–584

```
578 Объявляет — TSegment2<T> seg(Vertices[iSeg], Vertices[(iSeg + 1) % Vertices.Num()]);
579 Объявляет — T t = ((SegmentParam / seg.Extent) + 1.0) / 2.0;
581 Объявляет — TVector2<T> n0 = GetNormal(iSeg);
582 Объявляет — TVector2<T> n1 = GetNormal((iSeg + 1) % Vertices.Num());
583 Возвращает Normalized((T(1) - t) * n0 + t * n1)
```

<a id="sym-1437430"></a>

## UE::Geometry::TPolygon2::DistanceSquared

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 595 · function

```
T UE::Geometry::TPolygon2::DistanceSquared(const TVector2<T> & QueryPoint,int & NearestSegIndexOut,T & NearestSegParamOut) const
```

AST · строки 595–601

```
597 Объявляет — TVector2<T> NearestPoint_Unused;
598 Объявляет — T DistSq, UnitParam_Unused;
599 Вызывает CurveUtil::ProjectToCurve<T, TVector2<T>>(Vertices, true, QueryPoint, DistSq, NearestSegIndexOut, NearestPoint_Unused, UnitParam_Unused, &NearestSegParamOut)
600 Возвращает DistSq
```

<a id="sym-1437431"></a>

## UE::Geometry::TPolygon2::DistanceSquared

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 609 · function

```
T UE::Geometry::TPolygon2::DistanceSquared(const TVector2<T> & QueryPoint) const
```

AST · строки 609–616

```
611 Объявляет — int Seg_Unused;
612 Объявляет — TVector2<T> NearestPoint_Unused;
613 Объявляет — T DistSq, UnitParam_Unused;
614 Вызывает CurveUtil::ProjectToCurve<T, TVector2<T>>(Vertices, true, QueryPoint, DistSq, Seg_Unused, NearestPoint_Unused, UnitParam_Unused, nullptr)
615 Возвращает DistSq
```

<a id="sym-1437432"></a>

## UE::Geometry::TPolygon2::AverageEdgeLength

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 622 · function

```
T UE::Geometry::TPolygon2::AverageEdgeLength() const
```

AST · строки 622–630

```
624 Объявляет — T avg = 0;
624 Объявляет — int N = Vertices.Num();
625 Цикл — for (int i = 1; i < N; ++i)
626   Обновляет avg операцией += с Distance(Vertices[i], Vertices[i - 1])
628 Обновляет avg операцией += с Distance(Vertices[N - 1], Vertices[0])
629 Возвращает avg / N
```

<a id="sym-1437433"></a>

## UE::Geometry::TPolygon2::Translate

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 637 · function

```
TPolygon2<T> & UE::Geometry::TPolygon2::Translate(const TVector2<T> & Translate)
```

Границы Ctags · строки 637–645

```
639 Объявляет — int N = Vertices.Num();
640 Цикл — for (int i = 0; i < N; ++i)
642   Обновляет Vertices[i] операцией += с Translate
644 Возвращает *this
```

<a id="sym-1437434"></a>

## UE::Geometry::TPolygon2::Scale

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 651 · function

```
TPolygon2<T> & UE::Geometry::TPolygon2::Scale(const TVector2<T> & Scale,const TVector2<T> & Origin)
```

Границы Ctags · строки 651–659

```
653 Объявляет — int N = Vertices.Num();
654 Цикл — for (int i = 0; i < N; ++i)
656   Записывает в Vertices[i] значение Scale * (Vertices[i] - Origin) + Origin
658 Возвращает *this
```

<a id="sym-1437435"></a>

## UE::Geometry::TPolygon2::Transform

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 666 · function

```
TPolygon2<T> & UE::Geometry::TPolygon2::Transform(const TFunction<TVector2<T> (const TVector2<T> &)> & TransformFunc)
```

Границы Ctags · строки 666–674

```
668 Объявляет — int N = Vertices.Num();
669 Цикл — for (int i = 0; i < N; ++i)
671   Записывает в Vertices[i] значение TransformFunc(Vertices[i])
673 Возвращает *this
```

<a id="sym-1437436"></a>

## UE::Geometry::TPolygon2::VtxNormalOffset

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 684 · function

```
void UE::Geometry::TPolygon2::VtxNormalOffset(T OffsetDistance,bool bUseFaceAvg=false)
```

AST · строки 684–706

```
686 Объявляет — TArray<TVector2<T>> NewVertices;
687 Вызывает NewVertices.SetNumUninitialized(Vertices.Num())
688 Если (bUseFaceAvg)
690   Цикл — for (int k = 0; k < Vertices.Num(); ++k)
692     Записывает в NewVertices[k] значение Vertices[k] + OffsetDistance * GetNormal_FaceAvg(k)
695 Иначе
697   Цикл — for (int k = 0; k < Vertices.Num(); ++k)
699     Записывает в NewVertices[k] значение Vertices[k] + OffsetDistance * GetNormal(k)
702 Цикл — for (int k = 0; k < Vertices.Num(); ++k)
704   Записывает в Vertices[k] значение NewVertices[k]
```

<a id="sym-1437437"></a>

## UE::Geometry::TPolygon2::PolyOffset

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 713 · function

```
void UE::Geometry::TPolygon2::PolyOffset(T OffsetDistance)
```

AST · строки 713–739

```
717 Объявляет — TArray<TVector2<T>> NewVertices;
718 Вызывает NewVertices.SetNumUninitialized(Vertices.Num())
719 Цикл — for (int k = 0; k < Vertices.Num(); ++k)
721   Объявляет — TVector2<T> v = Vertices[k];
722   Объявляет — TVector2<T> next = Vertices[(k + 1) % Vertices.Num()];
723   Объявляет — TVector2<T> prev = Vertices[k == 0 ? Vertices.Num() - 1 : k - 1];
724   Объявляет — TVector2<T> dn = Normalized(next - v);
725   Объявляет — TVector2<T> dp = Normalized(prev - v);
726   Объявляет — TLine2<T> ln(v + OffsetDistance * PerpCW(dn), dn);
727   Объявляет — TLine2<T> lp(v - OffsetDistance * PerpCW(dp), dp);
729   Объявляет — bool bIntersectsAtPoint = ln.IntersectionPoint(lp, NewVertices[k]);
730   Если (!bIntersectsAtPoint)
732     Записывает в NewVertices[k] значение Vertices[k] + OffsetDistance * GetNormal_FaceAvg(k)
735 Цикл — for (int k = 0; k < Vertices.Num(); ++k)
737   Записывает в Vertices[k] значение NewVertices[k]
```

<a id="sym-1437438"></a>

## UE::Geometry::TPolygon2::SimplifyDouglasPeucker

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 753 · function

```
void UE::Geometry::TPolygon2::SimplifyDouglasPeucker(T Tolerance,const TArray<TVector2<T>> & Vertices,int j,int k,TArray<bool> & Marked)
```

AST · строки 753–786

```
755 Вызывает Marked.SetNum(Vertices.Num())
756 Если (k <= j + 1)
757   Завершает вызов без значения
760 Объявляет — int maxi = j;
761 Объявляет — T maxd2 = 0;
762 Объявляет — T tol2 = Tolerance * Tolerance;
763 Объявляет — TSegment2<T> S = TSegment2<T>(Vertices[j], Vertices[k]);
767 Цикл — for (int i = j + 1; i < k; i++)
769   Объявляет — T dv2 = S.DistanceSquared(Vertices[i]);
770   Если (dv2 <= maxd2)
771     Переходит к следующей итерации — continue;
773   Записывает в maxi значение i
774   Записывает в maxd2 значение dv2
776 Если (maxd2 > tol2)
779   Записывает в Marked[maxi] значение true
781   Вызывает SimplifyDouglasPeucker(Tolerance, Vertices, j, maxi, Marked)
782   Вызывает SimplifyDouglasPeucker(Tolerance, Vertices, maxi, k, Marked)
785 Завершает вызов без значения
```

<a id="sym-1437439"></a>

## UE::Geometry::TPolygon2::Simplify

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 796 · function

```
void UE::Geometry::TPolygon2::Simplify(T ClusterTolerance=0.0001,T LineDeviationTolerance=0.01)
```

AST · строки 796–908

```
798 Объявляет — int n = Vertices.Num();
799 Если (n < 3)
801   Завершает вызов без значения
804 Объявляет — int i, k, pv;
805 Объявляет — TArray<TVector2<T>> NewVertices;
806 Вызывает NewVertices.SetNumUninitialized(n + 1)
807 Объявляет — TArray<bool> Marked;
808 Вызывает Marked.SetNumUninitialized(n + 1)
809 Цикл — for (i = 0; i < n + 1; ++i) // marker buffer
811   Записывает в Marked[i] значение false
815 Объявляет — T clusterTol2 = ClusterTolerance * ClusterTolerance;
816 Записывает в NewVertices[0] значение Vertices[0]
817 Цикл — for (i = 1, k = 1, pv = 0; i < n; i++)
819   Если ( UE::Geometry::DistanceSquared(Vertices[i], Vertices[pv]) < clusterTol2)
821     Переходит к следующей итерации — continue;
823   Записывает в NewVertices[k++] значение Vertices[i]
824   Записывает в pv значение i
826 Объявляет — bool skip_dp = false;
827 Если (k == 1)
829   Записывает в NewVertices[k++] значение Vertices[1]
830   Записывает в NewVertices[k++] значение Vertices[2]
831   Записывает в skip_dp значение true
833 Иначе
833   Если (k == 2)
835     Если (pv + 1 < n)
837       Записывает в NewVertices[2] значение Vertices[pv + 1]
839     Иначе
841       Записывает в NewVertices[1] значение Vertices[pv - 1]
842       Записывает в NewVertices[2] значение Vertices[pv]
844     Записывает в k значение 3
845     Записывает в skip_dp значение true
849 Записывает в NewVertices[k++] значение Vertices[0]
852 Объявляет — int nv = 0;
853 Если (skip_dp == false && LineDeviationTolerance > 0)
855   Записывает в Marked[0] значение Marked[k - 1] = true
856   Вызывает SimplifyDouglasPeucker(LineDeviationTolerance, NewVertices, 0, k - 1, Marked)
857   Цикл — for (i = 0; i < k - 1; ++i)
859     Если (Marked[i])
861       Операция — nv++
865 Иначе
867   Цикл — for (i = 0; i < k; ++i)
869     Записывает в Marked[i] значение true
871   Записывает в nv значение k - 1
875 Если (nv == 2)
877   Цикл — for (i = 1; i < k - 1; ++i)
879     Если (Marked[1] == false)
881       Записывает в Marked[1] значение true
883     Иначе
883       Если (Marked[k - 2] == false)
885         Записывает в Marked[k - 2] значение true
888   Операция — nv++
890 Иначе
890   Если (nv == 1)
892     Записывает в Marked[1] значение true
893     Записывает в Marked[2] значение true
894     Обновляет nv операцией += с 2
898 Вызывает Vertices.Reset()
899 Цикл — for (i = 0; i < k - 1; ++i) // last vtx is copy of first, and definitely marked
901   Если (Marked[i])
903     Вызывает Vertices.Add(NewVertices[i])
907 Завершает вызов без значения
```

<a id="sym-1437440"></a>

## UE::Geometry::TPolygon2::Chamfer

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 916 · function

```
void UE::Geometry::TPolygon2::Chamfer(T ChamferDist,T MinConvexAngleDeg=30,T MinConcaveAngleDeg=30)
```

AST · строки 916–971

```
918 Вызывает check(IsClockwise())
920 Объявляет — TArray<TVector2<T>> OldV = Vertices;
921 Объявляет — int N = OldV.Num();
922 Вызывает Vertices.Reset()
924 Объявляет — int iCur = 0;
925 Тело цикла — do
926   Объявляет — TVector2<T> center = OldV[iCur];
928   Объявляет — int iPrev = (iCur == 0) ? N - 1 : iCur - 1;
929   Объявляет — TVector2<T> prev = OldV[iPrev];
930   Объявляет — int iNext = (iCur + 1) % N;
931   Объявляет — TVector2<T> next = OldV[iNext];
933   Объявляет — TVector2<T> cp = prev - center;
934   Объявляет — T cpdist = Normalize(cp);
935   Объявляет — TVector2<T> cn = next - center;
936   Объявляет — T cndist = Normalize(cn);
939   Если (cpdist < TMathUtil<T>::ZeroTolerance || cndist < TMathUtil<T>::ZeroTolerance)
941     Записывает в iCur значение iNext
942     Переходит к следующей итерации — continue;
945   Объявляет — T angle = AngleD(cp, cn);
948   Объявляет — T sign = DotPerp(cn, cp);
949   Объявляет — bool bConcave = (sign > 0);
951   Объявляет — T thresh = (bConcave) ? MinConcaveAngleDeg : MinConvexAngleDeg;
954   Если (angle > thresh)
956     Вызывает Vertices.Add(center)
957     Записывает в iCur значение iNext
958     Переходит к следующей итерации — continue;
962   Объявляет — T prev_cut_dist = TMathUtil<T>::Min(ChamferDist, cpdist*0.5);
963   Объявляет — TVector2<T> prev_cut = center + cp * prev_cut_dist;
964   Объявляет — T next_cut_dist = TMathUtil<T>::Min(ChamferDist, cndist * 0.5);
965   Объявляет — TVector2<T> next_cut = center + cn * next_cut_dist;
967   Вызывает Vertices.Add(prev_cut)
968   Вызывает Vertices.Add(next_cut)
969   Записывает в iCur значение iNext
925 Условие продолжения — (iCur != 0)
```

<a id="sym-1437441"></a>

## UE::Geometry::TPolygon2::MakeRectangle

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 979 · function

```
TPolygon2<T> UE::Geometry::TPolygon2::MakeRectangle(const TVector2<T> & Center,T Width,T Height)
```

AST · строки 979–988

```
981 Объявляет — TPolygon2<T> Rectangle;
982 Вызывает Rectangle.Vertices.SetNumUninitialized(4)
983 Вызывает Rectangle.Set(0, TVector2<T>(Center.X - Width / 2, Center.Y - Height / 2))
984 Вызывает Rectangle.Set(1, TVector2<T>(Center.X + Width / 2, Center.Y - Height / 2))
985 Вызывает Rectangle.Set(2, TVector2<T>(Center.X + Width / 2, Center.Y + Height / 2))
986 Вызывает Rectangle.Set(3, TVector2<T>(Center.X - Width / 2, Center.Y + Height / 2))
987 Возвращает Rectangle
```

<a id="sym-1437442"></a>

## UE::Geometry::TPolygon2::MakeRoundedRectangle

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 993 · function

```
TPolygon2<T> UE::Geometry::TPolygon2::MakeRoundedRectangle(const TVector2<T> & Center,T Width,T Height,T Corner,int CornerSteps)
```

AST · строки 993–1020

```
995 Объявляет — TPolygon2<T> RRectangle;
996 Записывает в CornerSteps значение FMath::Max(2, CornerSteps)
997 Вызывает RRectangle.Vertices.SetNumUninitialized(CornerSteps * 4)
999 Объявляет — TVector2<T> InnerExtents(Width*.5 - Corner, Height*.5 - Corner);
1000 Объявляет — TVector2<T> InnerCorners[4] { Center - InnerExtents, TVector2<T>(Center.X + InnerExtents.X, Center.Y - InnerExtents.Y), Center + InnerExtents, TVector2<T>(Center.X - InnerExtents.X, Center.Y + InnerExtents.Y), };
1008 Объявляет — T IdxToAng = TMathUtil<T>::HalfPi / T(CornerSteps - 1);
1009 Цикл — for (int StepIdx = 0; StepIdx < CornerSteps; StepIdx++)
1011   Объявляет — T Angle = StepIdx * IdxToAng;
1012   Объявляет — T OffC = TMathUtil<T>::Cos(Angle) * Corner;
1013   Объявляет — T OffS = TMathUtil<T>::Sin(Angle) * Corner;
1014   Вызывает RRectangle.Set(StepIdx + CornerSteps * 0, InnerCorners[0] + TVector2<T>(-OffC, -OffS))
1015   Вызывает RRectangle.Set(StepIdx + CornerSteps * 1, InnerCorners[1] + TVector2<T>(OffS, -OffC))
1016   Вызывает RRectangle.Set(StepIdx + CornerSteps * 2, InnerCorners[2] + TVector2<T>(OffC, OffS))
1017   Вызывает RRectangle.Set(StepIdx + CornerSteps * 3, InnerCorners[3] + TVector2<T>(-OffS, OffC))
1019 Возвращает RRectangle
```

<a id="sym-1437443"></a>

## UE::Geometry::TPolygon2::MakeCircle

Source/Runtime/GeometryCore/Public/Polygon2.h, строка 1026 · function

```
TPolygon2<T> UE::Geometry::TPolygon2::MakeCircle(T Radius,int Steps,T AngleShiftRadians=0)
```

AST · строки 1026–1039

```
1028 Объявляет — TPolygon2<T> Circle;
1029 Вызывает Circle.Vertices.SetNumUninitialized(Steps)
1031 Цикл — for (int i = 0; i < Steps; ++i)
1033   Объявляет — T t = (T)i / (T)Steps;
1034   Объявляет — T a = TMathUtil<T>::TwoPi * t + AngleShiftRadians;
1035   Вызывает Circle.Set(i, TVector2<T>(Radius * TMathUtil<T>::Cos(a), Radius * TMathUtil<T>::Sin(a)))
1038 Возвращает Circle
```

<a id="sym-1437444"></a>

## UE::Geometry::TPolyline::TPolyline

Source/Runtime/GeometryCore/Public/Polyline.h, строка 62 · function

```
UE::Geometry::TPolyline::TPolyline()
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1437445"></a>

## UE::Geometry::TPolyline::TPolyline

Source/Runtime/GeometryCore/Public/Polyline.h, строка 69 · function

```
UE::Geometry::TPolyline::TPolyline(const TArray<VectorType> & VertexList)
```

AST · строки 69–71

```
69 Инициализирует — : Vertices(VertexList)
70 Пустое тело функции.
```

<a id="sym-1437446"></a>

## UE::Geometry::TPolyline::TPolyline

Source/Runtime/GeometryCore/Public/Polyline.h, строка 76 · function

```
UE::Geometry::TPolyline::TPolyline(const VectorType & Point0,const VectorType & Point1)
```

AST · строки 76–80

```
78 Вызывает Vertices.Add(Point0)
79 Вызывает Vertices.Add(Point1)
```

<a id="sym-1437447"></a>

## UE::Geometry::TPolyline::operator []

Source/Runtime/GeometryCore/Public/Polyline.h, строка 85 · function

```
const VectorType & UE::Geometry::TPolyline::operator [](int Index) const
```

Возвращает результат индексирования Vertices значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 85–88

```
87 Возвращает Vertices[Index]
```

<a id="sym-1437448"></a>

## UE::Geometry::TPolyline::operator []

Source/Runtime/GeometryCore/Public/Polyline.h, строка 93 · function

```
VectorType & UE::Geometry::TPolyline::operator [](int Index)
```

Возвращает результат индексирования Vertices значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 93–96

```
95 Возвращает Vertices[Index]
```

<a id="sym-1437449"></a>

## UE::Geometry::TPolyline::Start

Source/Runtime/GeometryCore/Public/Polyline.h, строка 102 · function

```
const VectorType & UE::Geometry::TPolyline::Start() const
```

Возвращает результат индексирования Vertices значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

Границы Ctags · строки 102–105

```
104 Возвращает Vertices[0]
```

<a id="sym-1437450"></a>

## UE::Geometry::TPolyline::End

Source/Runtime/GeometryCore/Public/Polyline.h, строка 110 · function

```
const VectorType & UE::Geometry::TPolyline::End() const
```

Границы Ctags · строки 110–113

```
112 Возвращает Vertices[Vertices.Num()-1]
```

<a id="sym-1437451"></a>

## UE::Geometry::TPolyline::GetVertices

Source/Runtime/GeometryCore/Public/Polyline.h, строка 119 · function

```
const TArray<VectorType> & UE::Geometry::TPolyline::GetVertices() const
```

Границы Ctags · строки 119–122

```
121 Возвращает Vertices
```

<a id="sym-1437452"></a>

## UE::Geometry::TPolyline::VertexCount

Source/Runtime/GeometryCore/Public/Polyline.h, строка 127 · function

```
int UE::Geometry::TPolyline::VertexCount() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает Vertices.Num()
```

<a id="sym-1437453"></a>

## UE::Geometry::TPolyline::SegmentCount

Source/Runtime/GeometryCore/Public/Polyline.h, строка 135 · function

```
int UE::Geometry::TPolyline::SegmentCount() const
```

AST · строки 135–138

```
137 Возвращает Vertices.Num()-1
```

<a id="sym-1437454"></a>

## UE::Geometry::TPolyline::Clear

Source/Runtime/GeometryCore/Public/Polyline.h, строка 146 · function

```
void UE::Geometry::TPolyline::Clear(int32 NewSize=0)
```

Передаёт управление Vertices.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает Vertices.Reset(NewSize)
```

<a id="sym-1437455"></a>

## UE::Geometry::TPolyline::Reserve

Source/Runtime/GeometryCore/Public/Polyline.h, строка 156 · function

```
void UE::Geometry::TPolyline::Reserve(int32 NewSize)
```

Передаёт управление Vertices.Reserve с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает Vertices.Reserve(NewSize)
```

<a id="sym-1437456"></a>

## UE::Geometry::TPolyline::AppendVertex

Source/Runtime/GeometryCore/Public/Polyline.h, строка 164 · function

```
void UE::Geometry::TPolyline::AppendVertex(const VectorType & Position)
```

Передаёт управление Vertices.Add с аргументами Position. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает Vertices.Add(Position)
```

<a id="sym-1437457"></a>

## UE::Geometry::TPolyline::AppendVertices

Source/Runtime/GeometryCore/Public/Polyline.h, строка 172 · function

```
void UE::Geometry::TPolyline::AppendVertices(const TArray<VectorType> & NewVertices)
```

Передаёт управление Vertices.Append с аргументами NewVertices. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает Vertices.Append(NewVertices)
```

<a id="sym-1437458"></a>

## UE::Geometry::TPolyline::AppendVertices

Source/Runtime/GeometryCore/Public/Polyline.h, строка 180 · function

```
void UE::Geometry::TPolyline::AppendVertices(const VectorType * VerticesPtr,int Count)
```

Передаёт управление Vertices.Append с аргументами VerticesPtr, Count. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Vertices.Append(VerticesPtr, Count)
```

<a id="sym-1437459"></a>

## UE::Geometry::TPolyline::AppendVertices

Source/Runtime/GeometryCore/Public/Polyline.h, строка 189 · function

```
void UE::Geometry::TPolyline::AppendVertices(const TArray<OtherVectorType> & NewVertices)
```

AST · строки 189–197

```
191 Объявляет — int32 NumV = NewVertices.Num();
192 Вызывает Vertices.Reserve(Vertices.Num() + NumV)
193 Цикл — for (int32 k = 0; k < NumV; ++k)
195   Вызывает Vertices.Append( (VectorType)NewVertices[k] )
```

<a id="sym-1437460"></a>

## UE::Geometry::TPolyline::Set

Source/Runtime/GeometryCore/Public/Polyline.h, строка 202 · function

```
void UE::Geometry::TPolyline::Set(int VertexIndex,const VectorType & Position)
```

AST · строки 202–205

```
204 Записывает в Vertices[VertexIndex] значение Position
```

<a id="sym-1437461"></a>

## UE::Geometry::TPolyline::RemoveVertex

Source/Runtime/GeometryCore/Public/Polyline.h, строка 210 · function

```
void UE::Geometry::TPolyline::RemoveVertex(int VertexIndex)
```

Передаёт управление Vertices.RemoveAt с аргументами VertexIndex. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает Vertices.RemoveAt(VertexIndex)
```

<a id="sym-1437462"></a>

## UE::Geometry::TPolyline::RemoveVertices

Source/Runtime/GeometryCore/Public/Polyline.h, строка 218 · function

```
void UE::Geometry::TPolyline::RemoveVertices(int VertexIndex,int Count)
```

Передаёт управление Vertices.RemoveAt с аргументами VertexIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает Vertices.RemoveAt(VertexIndex, Count)
```

<a id="sym-1437463"></a>

## UE::Geometry::TPolyline::SetVertices

Source/Runtime/GeometryCore/Public/Polyline.h, строка 226 · function

```
void UE::Geometry::TPolyline::SetVertices(const TArray<VectorType> & NewVertices)
```

AST · строки 226–234

```
228 Объявляет — int NumVerts = NewVertices.Num();
229 Вызывает Vertices.SetNum(NumVerts, EAllowShrinking::No)
230 Цикл — for (int k = 0; k < NumVerts; ++k)
232   Записывает в Vertices[k] значение NewVertices[k]
```

<a id="sym-1437464"></a>

## UE::Geometry::TPolyline::Reverse

Source/Runtime/GeometryCore/Public/Polyline.h, строка 240 · function

```
void UE::Geometry::TPolyline::Reverse()
```

AST · строки 240–247

```
242 Объявляет — int32 j = Vertices.Num() - 1;
243 Цикл — for (int32 VertexIndex = 0; VertexIndex < j; VertexIndex++, j--)
245   Вызывает Swap(Vertices[VertexIndex], Vertices[j])
```

<a id="sym-1437465"></a>

## UE::Geometry::TPolyline::GetTangent

Source/Runtime/GeometryCore/Public/Polyline.h, строка 254 · function

```
VectorType UE::Geometry::TPolyline::GetTangent(int VertexIndex) const
```

AST · строки 254–266

```
256 Если (VertexIndex == 0)
258   Возвращает (Vertices[1] - Vertices[0]).Normalized()
260 Объявляет — int NumVerts = Vertices.Num();
261 Если (VertexIndex == NumVerts - 1)
263   Возвращает (Vertices[NumVerts-1] - Vertices[NumVerts-2]).Normalized()
265 Возвращает (Vertices[VertexIndex+1] - Vertices[VertexIndex-1]).Normalized()
```

<a id="sym-1437466"></a>

## UE::Geometry::TPolyline::GetSegment

Source/Runtime/GeometryCore/Public/Polyline.h, строка 273 · function

```
SegmentType UE::Geometry::TPolyline::GetSegment(int SegmentIndex) const
```

Возвращает результат SegmentType с аргументами Vertices[SegmentIndex], Vertices[SegmentIndex+1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает SegmentType(Vertices[SegmentIndex], Vertices[SegmentIndex+1])
```

<a id="sym-1437467"></a>

## UE::Geometry::TPolyline::GetSegmentPoint

Source/Runtime/GeometryCore/Public/Polyline.h, строка 284 · function

```
VectorType UE::Geometry::TPolyline::GetSegmentPoint(int SegmentIndex,T SegmentParam) const
```

AST · строки 284–288

```
286 Объявляет — SegmentType seg(Vertices[SegmentIndex], Vertices[SegmentIndex + 1]);
287 Возвращает seg.PointAt(SegmentParam)
```

<a id="sym-1437468"></a>

## UE::Geometry::TPolyline::GetSegmentPointUnitParam

Source/Runtime/GeometryCore/Public/Polyline.h, строка 296 · function

```
VectorType UE::Geometry::TPolyline::GetSegmentPointUnitParam(int SegmentIndex,T SegmentParam) const
```

AST · строки 296–300

```
298 Объявляет — SegmentType seg(Vertices[SegmentIndex], Vertices[SegmentIndex + 1]);
299 Возвращает seg.PointBetween(SegmentParam)
```

<a id="sym-1437469"></a>

## UE::Geometry::TPolyline::GetBounds

Source/Runtime/GeometryCore/Public/Polyline.h, строка 307 · function

```
BoxType UE::Geometry::TPolyline::GetBounds() const
```

AST · строки 307–316

```
309 Объявляет — BoxType box = BoxType::Empty();
310 Объявляет — int NumVertices = Vertices.Num();
311 Цикл — for (int k = 0; k < NumVertices; ++k)
313   Вызывает box.Contain(Vertices[k])
315 Возвращает box
```

<a id="sym-1437470"></a>

## UE::Geometry::TPolyline::Length

Source/Runtime/GeometryCore/Public/Polyline.h, строка 323 · function

```
T UE::Geometry::TPolyline::Length() const
```

AST · строки 323–332

```
325 Объявляет — T length = 0;
326 Объявляет — int N = SegmentCount();
327 Цикл — for (int i = 0; i < N; ++i)
329   Обновляет length операцией += с Distance(Vertices[i], Vertices[i+1])
331 Возвращает length
```

<a id="sym-1437471"></a>

## UE::Geometry::TPolyline::SegmentIterator::operator !

Source/Runtime/GeometryCore/Public/Polyline.h, строка 342 · function

```
bool UE::Geometry::TPolyline::SegmentIterator::operator !()
```

AST · строки 342–345

```
344 Возвращает i < Polyline->SegmentCount()
```

<a id="sym-1437472"></a>

## UE::Geometry::TPolyline::SegmentIterator::operator *

Source/Runtime/GeometryCore/Public/Polyline.h, строка 346 · function

```
SegmentType UE::Geometry::TPolyline::SegmentIterator::operator *() const
```

AST · строки 346–350

```
348 Вызывает check(Polyline != nullptr && i < Polyline->SegmentCount())
349 Возвращает SegmentType(Polyline->Vertices[i], Polyline->Vertices[i+1])
```

<a id="sym-1437473"></a>

## UE::Geometry::TPolyline::SegmentIterator::operator ++

Source/Runtime/GeometryCore/Public/Polyline.h, строка 351 · function

```
SegmentIterator & UE::Geometry::TPolyline::SegmentIterator::operator ++()
```

Границы Ctags · строки 351–355

```
353 Операция — i++
354 Возвращает *this
```

<a id="sym-1437474"></a>

## UE::Geometry::TPolyline::SegmentIterator::operator ++

Source/Runtime/GeometryCore/Public/Polyline.h, строка 356 · function

```
SegmentIterator UE::Geometry::TPolyline::SegmentIterator::operator ++(int)
```

AST · строки 356–361

```
358 Объявляет — SegmentIterator copy(*this);
359 Операция — i++
360 Возвращает copy
```

<a id="sym-1437475"></a>

## UE::Geometry::TPolyline::SegmentIterator::operator ==

Source/Runtime/GeometryCore/Public/Polyline.h, строка 362 · function

```
bool UE::Geometry::TPolyline::SegmentIterator::operator ==(const SegmentIterator & i3)
```

AST · строки 362–362

```
362 Возвращает i3.Polyline == Polyline && i3.i == i
```

<a id="sym-1437476"></a>

## UE::Geometry::TPolyline::SegmentIterator::operator !=

Source/Runtime/GeometryCore/Public/Polyline.h, строка 363 · function

```
bool UE::Geometry::TPolyline::SegmentIterator::operator !=(const SegmentIterator & i3)
```

AST · строки 363–363

```
363 Возвращает i3.Polyline != Polyline || i3.i != i
```

<a id="sym-1437477"></a>

## UE::Geometry::TPolyline::SegmentIterator::SegmentIterator

Source/Runtime/GeometryCore/Public/Polyline.h, строка 367 · function

```
UE::Geometry::TPolyline::SegmentIterator::SegmentIterator(const TPolyline<T,D> * p,int iCur)
```

AST · строки 367–367

```
367 Инициализирует — : Polyline(p), i(iCur)
367 Пустое тело функции.
```

<a id="sym-1437478"></a>

## UE::Geometry::TPolyline::SegmentItr

Source/Runtime/GeometryCore/Public/Polyline.h, строка 372 · function

```
SegmentIterator UE::Geometry::TPolyline::SegmentItr() const
```

Возвращает результат SegmentIterator с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает SegmentIterator(this, 0)
```

<a id="sym-1437479"></a>

## UE::Geometry::TPolyline::SegmentEnumerable::SegmentEnumerable

Source/Runtime/GeometryCore/Public/Polyline.h, строка 384 · function

```
UE::Geometry::TPolyline::SegmentEnumerable::SegmentEnumerable()
```

AST · строки 384–384

```
384 Инициализирует — : Polyline(nullptr)
384 Пустое тело функции.
```

<a id="sym-1437480"></a>

## UE::Geometry::TPolyline::SegmentEnumerable::SegmentEnumerable

Source/Runtime/GeometryCore/Public/Polyline.h, строка 385 · function

```
UE::Geometry::TPolyline::SegmentEnumerable::SegmentEnumerable(const TPolyline<T,D> * p)
```

AST · строки 385–385

```
385 Инициализирует — : Polyline(p)
385 Пустое тело функции.
```

<a id="sym-1437481"></a>

## UE::Geometry::TPolyline::SegmentEnumerable::begin

Source/Runtime/GeometryCore/Public/Polyline.h, строка 386 · function

```
SegmentIterator UE::Geometry::TPolyline::SegmentEnumerable::begin()
```

Возвращает результат Polyline->SegmentItr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает Polyline->SegmentItr()
```

<a id="sym-1437482"></a>

## UE::Geometry::TPolyline::SegmentEnumerable::end

Source/Runtime/GeometryCore/Public/Polyline.h, строка 387 · function

```
SegmentIterator UE::Geometry::TPolyline::SegmentEnumerable::end()
```

AST · строки 387–387

```
387 Возвращает SegmentIterator(Polyline, Polyline->SegmentCount())
```

<a id="sym-1437483"></a>

## UE::Geometry::TPolyline::Segments

Source/Runtime/GeometryCore/Public/Polyline.h, строка 393 · function

```
SegmentEnumerable UE::Geometry::TPolyline::Segments() const
```

Возвращает результат SegmentEnumerable с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает SegmentEnumerable(this)
```

<a id="sym-1437484"></a>

## UE::Geometry::TPolyline::DistanceSquared

Source/Runtime/GeometryCore/Public/Polyline.h, строка 410 · function

```
T UE::Geometry::TPolyline::DistanceSquared(const VectorType & QueryPoint,int & NearestSegIndexOut,T & NearestSegParamOut) const
```

AST · строки 410–416

```
412 Объявляет — VectorType NearestPoint_Unused;
413 Объявляет — T DistSq, UnitParam_Unused;
414 Вызывает CurveUtil::ProjectToCurve<T, VectorType>(Vertices, false, QueryPoint, DistSq, NearestSegIndexOut, NearestPoint_Unused, UnitParam_Unused, &NearestSegParamOut)
415 Возвращает DistSq
```

<a id="sym-1437485"></a>

## UE::Geometry::TPolyline::DistanceSquared

Source/Runtime/GeometryCore/Public/Polyline.h, строка 425 · function

```
T UE::Geometry::TPolyline::DistanceSquared(const VectorType & QueryPoint) const
```

AST · строки 425–432

```
427 Объявляет — int NearestSegIndex_Unused;
428 Объявляет — VectorType NearestPoint_Unused;
429 Объявляет — T DistSq, UnitParam_Unused;
430 Вызывает CurveUtil::ProjectToCurve<T, VectorType>(Vertices, false, QueryPoint, DistSq, NearestSegIndex_Unused, NearestPoint_Unused, UnitParam_Unused, nullptr)
431 Возвращает DistSq
```

<a id="sym-1437486"></a>

## UE::Geometry::TPolyline::AverageEdgeLength

Source/Runtime/GeometryCore/Public/Polyline.h, строка 440 · function

```
T UE::Geometry::TPolyline::AverageEdgeLength() const
```

AST · строки 440–447

```
442 Объявляет — T avg = 0;
442 Объявляет — int N = Vertices.Num();
443 Цикл — for (int i = 1; i < N; ++i)
444   Обновляет avg операцией += с Distance(Vertices[i], Vertices[i - 1])
446 Возвращает avg / (T)(N-1)
```

<a id="sym-1437487"></a>

## UE::Geometry::TPolyline::GetPointFromFirstVertex

Source/Runtime/GeometryCore/Public/Polyline.h, строка 452 · function

```
VectorType UE::Geometry::TPolyline::GetPointFromFirstVertex(const T InDistance) const
```

AST · строки 452–472

```
454 Если (InDistance <= 0)
456   Возвращает Vertices[0]
459 Объявляет — T RemainingDistance = InDistance;
460 Объявляет — const int N = Vertices.Num();
461 Цикл — for (int i = 1; i < N; ++i)
463   Объявляет — const T SegmentLength = Distance(Vertices[i], Vertices[i - 1]);
464   Если (SegmentLength > 0 && SegmentLength > RemainingDistance)
466     Возвращает Lerp(Vertices[i - 1], Vertices[i], RemainingDistance / SegmentLength)
468   Обновляет RemainingDistance операцией -= с SegmentLength
471 Возвращает Vertices.Last()
```

<a id="sym-1437488"></a>

## UE::Geometry::TPolyline::GetPointFromLastVertex

Source/Runtime/GeometryCore/Public/Polyline.h, строка 477 · function

```
VectorType UE::Geometry::TPolyline::GetPointFromLastVertex(const T InDistance) const
```

AST · строки 477–497

```
479 Если (InDistance <= 0)
481   Возвращает Vertices.Last()
484 Объявляет — T RemainingDistance = InDistance;
485 Объявляет — const int N = Vertices.Num();
486 Цикл — for (int i = N-1; i > 0; --i)
488   Объявляет — const T SegmentLength = Distance(Vertices[i], Vertices[i - 1]);
489   Если (SegmentLength > 0 && SegmentLength > RemainingDistance)
491     Возвращает Lerp(Vertices[i], Vertices[i-1], RemainingDistance / SegmentLength)
493   Обновляет RemainingDistance операцией -= с SegmentLength
496 Возвращает Vertices[0]
```

<a id="sym-1437489"></a>

## UE::Geometry::TPolyline::SmoothSubdivide

Source/Runtime/GeometryCore/Public/Polyline.h, строка 502 · function

```
void UE::Geometry::TPolyline::SmoothSubdivide(TPolyline<T,D> & NewPolyline) const
```

AST · строки 502–520

```
504 Объявляет — const T Alpha = (T)1 / (T)3;
505 Объявляет — const T OneMinusAlpha = (T)2 / (T)3;
507 Объявляет — int N = Vertices.Num() - 1;
508 Вызывает NewPolyline.Vertices.SetNum(2*N)
509 Записывает в NewPolyline.Vertices[0] значение Vertices[0]
510 Объявляет — int k = 1;
511 Цикл — for (int i = 1; i < N; ++i)
513   Объявляет — const VectorType& Prev = Vertices[i-1];
514   Объявляет — const VectorType& Cur = Vertices[i];
515   Объявляет — const VectorType& Next = Vertices[i+1];
516   Записывает в NewPolyline.Vertices[k++] значение Alpha * Prev + OneMinusAlpha * Cur
517   Записывает в NewPolyline.Vertices[k++] значение OneMinusAlpha * Cur + Alpha * Next
519 Записывает в NewPolyline.Vertices[k] значение Vertices[N]
```

<a id="sym-1437490"></a>

## UE::Geometry::TPolyline::Simplify

Source/Runtime/GeometryCore/Public/Polyline.h, строка 527 · function

```
void UE::Geometry::TPolyline::Simplify(T ClusterTolerance,T LineDeviationTolerance)
```

AST · строки 527–531

```
529 Объявляет — TArray<int32> NewVertexIndices;
530 Вызывает Simplify(ClusterTolerance, LineDeviationTolerance, NewVertexIndices)
```

<a id="sym-1437491"></a>

## UE::Geometry::TPolyline::Simplify

Source/Runtime/GeometryCore/Public/Polyline.h, строка 540 · function

```
void UE::Geometry::TPolyline::Simplify(T ClusterTolerance,T LineDeviationTolerance,TArray<int32> & OutNewVertexIndices)
```

AST · строки 540–618

```
542 Объявляет — const int32 VertexCount = Vertices.Num();
543 Если (VertexCount < 3)
545   Вызывает OutNewVertexIndices.SetNumUninitialized(VertexCount)
546   Цикл — for (int32 i = 0; i < VertexCount; ++i)
548     Записывает в OutNewVertexIndices[i] значение i
551   Завершает вызов без значения
554 Вызывает OutNewVertexIndices.Reset(VertexCount)
557 Если (ClusterTolerance > 0)
559   Объявляет — T ClusterToleranceSquared = ClusterTolerance * ClusterTolerance;
560   Вызывает OutNewVertexIndices.Add(0)
561   Цикл — for (int32 Index = 1; Index < VertexCount-1; Index++)
563     Если (Geometry::DistanceSquared(Vertices[Index], Vertices[OutNewVertexIndices.Last()]) < ClusterToleranceSquared)
565       Переходит к следующей итерации — continue;
567     Вызывает OutNewVertexIndices.Add(Index)
569   Вызывает OutNewVertexIndices.Add(VertexCount - 1)
571 Иначе
573   Вызывает OutNewVertexIndices.SetNumUninitialized(VertexCount)
574   Цикл — for (int32 i = 0; i < VertexCount; ++i)
576     Записывает в OutNewVertexIndices[i] значение i
581 Объявляет — TArray<bool> Marked;
582 Если (LineDeviationTolerance > 0 && OutNewVertexIndices.Num() >= 3)
584   Вызывает Marked.SetNumZeroed(OutNewVertexIndices.Num())
587   Записывает в Marked[0] значение true
588   Записывает в Marked.Last() значение true
589   Вызывает SimplifyDouglasPeucker(LineDeviationTolerance, Vertices, OutNewVertexIndices, 0, OutNewVertexIndices.Num()-1, Marked)
593 Если (!Marked.IsEmpty())
596   Объявляет — int32 OutNumNewVertexIndices = 0;
597   Объявляет — const int32 MarkedCount = Marked.Num();
598   Цикл — for (int32 Index = 0; Index < MarkedCount; ++Index)
600     Если (Marked[Index])
602       Записывает в OutNewVertexIndices[OutNumNewVertexIndices++] значение OutNewVertexIndices[Index]
605   Вызывает OutNewVertexIndices.SetNum(OutNumNewVertexIndices)
608 Если (OutNewVertexIndices.Num() != Vertices.Num())
610   Вызывает check(OutNewVertexIndices.Num() < Vertices.Num())
611   Цикл — for (int32 i = 0; i < OutNewVertexIndices.Num(); ++i)
613     Записывает в Vertices[i] значение Vertices[OutNewVertexIndices[i]]
616   Вызывает Vertices.SetNum(OutNewVertexIndices.Num())
```

<a id="sym-1437492"></a>

## UE::Geometry::TPolyline::SimplifyDouglasPeucker

Source/Runtime/GeometryCore/Public/Polyline.h, строка 631 · function

```
void UE::Geometry::TPolyline::SimplifyDouglasPeucker(T Tolerance,const TArray<VectorType> & Vertices,const TArray<int32> & VertexIndices,int32 j,int32 k,TArray<bool> & Marked)
```

AST · строки 631–664

```
633 Вызывает check(Marked.Num() == VertexIndices.Num())
634 Если (k <= j + 1)
635   Завершает вызов без значения
638 Объявляет — int maxi = j;
639 Объявляет — T maxd2 = 0;
640 Объявляет — T tol2 = Tolerance * Tolerance;
641 Объявляет — SegmentType S = SegmentType(Vertices[VertexIndices[j]], Vertices[VertexIndices[k]]);
645 Цикл — for (int i = j + 1; i < k; i++)
647   Объявляет — T dv2 = S.DistanceSquared(Vertices[VertexIndices[i]]);
648   Если (dv2 <= maxd2)
649     Переходит к следующей итерации — continue;
651   Записывает в maxi значение i
652   Записывает в maxd2 значение dv2
654 Если (maxd2 > tol2)
657   Записывает в Marked[maxi] значение true
659   Вызывает SimplifyDouglasPeucker(Tolerance, Vertices, VertexIndices, j, maxi, Marked)
660   Вызывает SimplifyDouglasPeucker(Tolerance, Vertices, VertexIndices, maxi, k, Marked)
663 Завершает вызов без значения
```

<a id="sym-1437493"></a>

## UE::Geometry::FractalBrownianMotionNoise

Source/Runtime/GeometryCore/Public/ProceduralNoise.h, строка 32 · function

```
T UE::Geometry::FractalBrownianMotionNoise(const EFBMMode FBMMode,const uint32 OctaveCount,const Math::TVector2<T> Coords,const T Lacunarity,const T Gain,const T Smoothness,const T Gamma)
```

AST · строки 32–74

```
41 Объявляет — T Amplitude{ 1. };
43 Вызывает checkSlow(Smoothness >= T(0.))
44 Вызывает checkSlow(Gain > T(0.))
45 Вызывает checkSlow(Lacunarity > T(0.))
46 Вызывает checkSlow(Gamma > T(0.))
48 Объявляет — const T SmoothEps = Smoothness * T(0.01);
49 Объявляет — FVector2d ST(Coords.X, Coords.Y);
51 Объявляет — T TotalOffset{ 0. };
53 Цикл — for (uint32 Octave = 0; Octave < OctaveCount; ++Octave)
55   Объявляет — T Offset = FMath::PerlinNoise2D(ST);
56   Выбор ветви — switch (FBMMode)
57     Ветка EFBMMode::Standard
59       Выходит из ближайшего цикла или switch — break;
60     Ветка EFBMMode::Turbulent
61       Записывает в Offset значение FMath::Pow(2. * FMath::Sqrt(Offset * Offset + SmoothEps), Gamma)
62       Выходит из ближайшего цикла или switch — break;
63     Ветка EFBMMode::Ridge
64       Записывает в Offset значение FMath::Pow(1. - FMath::Sqrt(Offset * Offset + SmoothEps), Gamma)
65       Выходит из ближайшего цикла или switch — break;
66   Операция — ;
68   Обновляет TotalOffset операцией += с Amplitude * Offset
69   Обновляет ST операцией *= с Lacunarity
70   Обновляет Amplitude операцией *= с Gain
73 Возвращает TotalOffset
```

<a id="sym-1437494"></a>

## UE::Geometry::TQuadricError::Zero

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 31 · function

```
TQuadricError UE::Geometry::TQuadricError::Zero()
```

Возвращает результат TQuadricError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TQuadricError()
```

<a id="sym-1437495"></a>

## UE::Geometry::TQuadricError::TQuadricError

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 33 · function

```
UE::Geometry::TQuadricError::TQuadricError()
```

AST · строки 33–36

```
35 Записывает в Axx значение Axy = Axz = Ayy = Ayz = Azz = bx = by = bz = c = 0
```

<a id="sym-1437496"></a>

## UE::Geometry::TQuadricError::TQuadricError

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 41 · function

```
UE::Geometry::TQuadricError::TQuadricError(const TVector<RealType> & Normal,const TVector<RealType> & Point)
```

AST · строки 41–53

```
43 Записывает в Axx значение Normal.X * Normal.X
44 Записывает в Axy значение Normal.X * Normal.Y
45 Записывает в Axz значение Normal.X * Normal.Z
46 Записывает в Ayy значение Normal.Y * Normal.Y
47 Записывает в Ayz значение Normal.Y * Normal.Z
48 Записывает в Azz значение Normal.Z * Normal.Z
49 Записывает в bx значение by = bz = c = 0
50 Объявляет — TVector<RealType> v = MultiplyA(Point);
51 Записывает в bx значение -v.X
51 Записывает в by значение -v.Y
51 Записывает в bz значение -v.Z
52 Записывает в c значение Point.Dot(v)
```

<a id="sym-1437497"></a>

## UE::Geometry::TQuadricError::TQuadricError

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 58 · function

```
UE::Geometry::TQuadricError::TQuadricError(const TQuadricError & a,const TQuadricError & b)
```

AST · строки 58–70

```
60 Записывает в Axx значение a.Axx + b.Axx
61 Записывает в Axy значение a.Axy + b.Axy
62 Записывает в Axz значение a.Axz + b.Axz
63 Записывает в Ayy значение a.Ayy + b.Ayy
64 Записывает в Ayz значение a.Ayz + b.Ayz
65 Записывает в Azz значение a.Azz + b.Azz
66 Записывает в bx значение a.bx + b.bx
67 Записывает в by значение a.by + b.by
68 Записывает в bz значение a.bz + b.bz
69 Записывает в c значение a.c + b.c
```

<a id="sym-1437498"></a>

## UE::Geometry::TQuadricError::Add

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 76 · function

```
void UE::Geometry::TQuadricError::Add(RealType Weight,const TQuadricError & b)
```

AST · строки 76–88

```
78 Обновляет Axx операцией += с Weight * b.Axx
79 Обновляет Axy операцией += с Weight * b.Axy
80 Обновляет Axz операцией += с Weight * b.Axz
81 Обновляет Ayy операцией += с Weight * b.Ayy
82 Обновляет Ayz операцией += с Weight * b.Ayz
83 Обновляет Azz операцией += с Weight * b.Azz
84 Обновляет bx операцией += с Weight * b.bx
85 Обновляет by операцией += с Weight * b.by
86 Обновляет bz операцией += с Weight * b.bz
87 Обновляет c операцией += с Weight * b.c
```

<a id="sym-1437499"></a>

## UE::Geometry::TQuadricError::RemoveFaceQuadric

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 90 · function

```
void UE::Geometry::TQuadricError::RemoveFaceQuadric(const int CornerIdx,RealType TriArea,RealType RemoveScale,const TQuadricError & b)
```

Передаёт управление Add с аргументами -TriArea * RemoveScale, b. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Add(-TriArea * RemoveScale, b)
```

<a id="sym-1437500"></a>

## UE::Geometry::TQuadricError::AccumulateFaceQuadric

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 95 · function

```
void UE::Geometry::TQuadricError::AccumulateFaceQuadric(const int CornerIdx,RealType TriArea,RealType Weight,const TQuadricError & b)
```

Передаёт управление Add с аргументами TriArea * Weight, b. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Add(TriArea * Weight, b)
```

<a id="sym-1437501"></a>

## UE::Geometry::TQuadricError::Add

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 100 · function

```
void UE::Geometry::TQuadricError::Add(const TQuadricError & b)
```

AST · строки 100–112

```
102 Обновляет Axx операцией += с b.Axx
103 Обновляет Axy операцией += с b.Axy
104 Обновляет Axz операцией += с b.Axz
105 Обновляет Ayy операцией += с b.Ayy
106 Обновляет Ayz операцией += с b.Ayz
107 Обновляет Azz операцией += с b.Azz
108 Обновляет bx операцией += с b.bx
109 Обновляет by операцией += с b.by
110 Обновляет bz операцией += с b.bz
111 Обновляет c операцией += с b.c
```

<a id="sym-1437502"></a>

## UE::Geometry::TQuadricError::Subtract

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 114 · function

```
void UE::Geometry::TQuadricError::Subtract(const TQuadricError & b)
```

AST · строки 114–126

```
116 Обновляет Axx операцией -= с b.Axx
117 Обновляет Axy операцией -= с b.Axy
118 Обновляет Axz операцией -= с b.Axz
119 Обновляет Ayy операцией -= с b.Ayy
120 Обновляет Ayz операцией -= с b.Ayz
121 Обновляет Azz операцией -= с b.Azz
122 Обновляет bx операцией -= с b.bx
123 Обновляет by операцией -= с b.by
124 Обновляет bz операцией -= с b.bz
125 Обновляет c операцией -= с b.c
```

<a id="sym-1437503"></a>

## UE::Geometry::TQuadricError::AddSeamQuadric

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 128 · function

```
void UE::Geometry::TQuadricError::AddSeamQuadric(const TQuadricError & b)
```

Передаёт управление Add с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает Add(b)
```

<a id="sym-1437504"></a>

## UE::Geometry::TQuadricError::SubtractSeamQuadric

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 133 · function

```
void UE::Geometry::TQuadricError::SubtractSeamQuadric(const TQuadricError & b)
```

Передаёт управление Subtract с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Subtract(b)
```

<a id="sym-1437505"></a>

## UE::Geometry::TQuadricError::Scale

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 141 · function

```
void UE::Geometry::TQuadricError::Scale(RealType w)
```

AST · строки 141–153

```
143 Обновляет Axx операцией *= с w
144 Обновляет Axy операцией *= с w
145 Обновляет Axz операцией *= с w
146 Обновляет Ayy операцией *= с w
147 Обновляет Ayz операцией *= с w
148 Обновляет Azz операцией *= с w
149 Обновляет bx операцией *= с w
150 Обновляет by операцией *= с w
151 Обновляет bz операцией *= с w
152 Обновляет c операцией *= с w
```

<a id="sym-1437506"></a>

## UE::Geometry::TQuadricError::Evaluate

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 159 · function

```
RealType UE::Geometry::TQuadricError::Evaluate(const UE::Math::TVector<RealType> & pt) const
```

AST · строки 159–166

```
161 Объявляет — RealType x = Axx * pt.X + Axy * pt.Y + Axz * pt.Z;
162 Объявляет — RealType y = Axy * pt.X + Ayy * pt.Y + Ayz * pt.Z;
163 Объявляет — RealType z = Axz * pt.X + Ayz * pt.Y + Azz * pt.Z;
164 Возвращает (pt.X * x + pt.Y * y + pt.Z * z) + 2.0 * (pt.X * bx + pt.Y * by + pt.Z * bz) + c
```

<a id="sym-1437507"></a>

## UE::Geometry::TQuadricError::MultiplyA

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 171 · function

```
TVector<RealType> UE::Geometry::TQuadricError::MultiplyA(const UE::Math::TVector<RealType> & pt) const
```

AST · строки 171–177

```
173 Объявляет — RealType x = Axx * pt.X + Axy * pt.Y + Axz * pt.Z;
174 Объявляет — RealType y = Axy * pt.X + Ayy * pt.Y + Ayz * pt.Z;
175 Объявляет — RealType z = Axz * pt.X + Ayz * pt.Y + Azz * pt.Z;
176 Возвращает TVector<RealType>(x, y, z)
```

<a id="sym-1437508"></a>

## UE::Geometry::TQuadricError::SolveAxEqualsb

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 180 · function

```
bool UE::Geometry::TQuadricError::SolveAxEqualsb(UE::Math::TVector<RealType> & OutResult,const RealType bvecx,const RealType bvecy,const RealType bvecz,const RealType minThresh=1000.0* TMathUtil<RealType>::Epsilon) const
```

AST · строки 180–207

```
182 Объявляет — RealType a11 = Azz * Ayy - Ayz * Ayz;
183 Объявляет — RealType a12 = Axz * Ayz - Azz * Axy;
184 Объявляет — RealType a13 = Axy * Ayz - Axz * Ayy;
185 Объявляет — RealType a22 = Azz * Axx - Axz * Axz;
186 Объявляет — RealType a23 = Axy * Axz - Axx * Ayz;
187 Объявляет — RealType a33 = Axx * Ayy - Axy * Axy;
188 Объявляет — RealType det = (Axx * a11) + (Axy * a12) + (Axz * a13);
192 Если (FMath::Abs(det) > minThresh)
194   Записывает в det значение 1.0 / det
195   Обновляет a11 операцией *= с det
195   Обновляет a12 операцией *= с det
195   Обновляет a13 операцией *= с det
196   Обновляет a22 операцией *= с det
196   Обновляет a23 операцией *= с det
196   Обновляет a33 операцией *= с det
197   Объявляет — RealType x = a11 * bvecx + a12 * bvecy + a13 * bvecz;
198   Объявляет — RealType y = a12 * bvecx + a22 * bvecy + a23 * bvecz;
199   Объявляет — RealType z = a13 * bvecx + a23 * bvecy + a33 * bvecz;
200   Записывает в OutResult значение TVector<RealType>(x, y, z)
201   Возвращает true
203 Иначе
205   Возвращает false
```

<a id="sym-1437509"></a>

## UE::Geometry::TQuadricError::InvertSymmetricMatrix

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 209 · function

```
bool UE::Geometry::TQuadricError::InvertSymmetricMatrix(const RealType SM[6],RealType InvSM[6],RealType minThresh=1000.0* TMathUtil<RealType>::Epsilon)
```

AST · строки 209–232

```
211 Объявляет — bool Result = false;
216 Записывает в InvSM[0] значение SM[5] * SM[3] - SM[4] * SM[4]
217 Записывает в InvSM[1] значение SM[2] * SM[4] - SM[5] * SM[1]
218 Записывает в InvSM[2] значение SM[1] * SM[4] - SM[2] * SM[3]
219 Записывает в InvSM[3] значение SM[5] * SM[0] - SM[2] * SM[2]
220 Записывает в InvSM[4] значение SM[1] * SM[2] - SM[0] * SM[4]
221 Записывает в InvSM[5] значение SM[0] * SM[3] - SM[1] * SM[1]
222 Объявляет — RealType Det = (SM[0] * InvSM[0]) + (SM[1] * InvSM[1]) + (SM[2] * InvSM[2]);
223 Если (FMath::Abs(Det) > minThresh)
225   Объявляет — RealType InvDet = RealType(1) / Det;
226   Обновляет InvSM[0] операцией *= с InvDet
226   Обновляет InvSM[1] операцией *= с InvDet
226   Обновляет InvSM[2] операцией *= с InvDet
227   Обновляет InvSM[3] операцией *= с InvDet
227   Обновляет InvSM[4] операцией *= с InvDet
228   Обновляет InvSM[5] операцией *= с InvDet
229   Записывает в Result значение true
231 Возвращает Result
```

<a id="sym-1437510"></a>

## UE::Geometry::TQuadricError::MultiplySymmetricMatrix

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 234 · function

```
TVector<RealType> UE::Geometry::TQuadricError::MultiplySymmetricMatrix(const RealType SM[6],const RealType vec[3])
```

AST · строки 234–242

```
237 Объявляет — RealType a = SM[0] * vec[0] + SM[1] * vec[1] + SM[2] * vec[2];
238 Объявляет — RealType b = SM[1] * vec[0] + SM[3] * vec[1] + SM[4] * vec[2];
239 Объявляет — RealType c = SM[2] * vec[0] + SM[4] * vec[1] + SM[5] * vec[2];
241 Возвращает TVector<RealType>(a, b, c)
```

<a id="sym-1437511"></a>

## UE::Geometry::TQuadricError::MultiplySymmetricMatrix

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 243 · function

```
TVector<RealType> UE::Geometry::TQuadricError::MultiplySymmetricMatrix(const RealType SM[6],const UE::Math::TVector<RealType> & vec)
```

AST · строки 243–247

```
245 Объявляет — RealType vectmp[3] = { vec.X, vec.Y, vec.Z };
246 Возвращает MultiplySymmetricMatrix(SM, vectmp)
```

<a id="sym-1437512"></a>

## UE::Geometry::TQuadricError::OptimalPoint

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 250 · function

```
bool UE::Geometry::TQuadricError::OptimalPoint(UE::Math::TVector<RealType> & OutResult,RealType minThresh=1000.0* TMathUtil<RealType>::Epsilon) const
```

Возвращает результат SolveAxEqualsb с аргументами OutResult, -bx, -by, -bz, minThresh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает SolveAxEqualsb(OutResult, -bx, -by, -bz, minThresh)
```

<a id="sym-1437513"></a>

## UE::Geometry::TQuadricError::AddPositionRegularizer

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 256 · function

```
void UE::Geometry::TQuadricError::AddPositionRegularizer(const TVector<RealType> & Pos,RealType Weight)
```

AST · строки 256–265

```
258 Обновляет Axx операцией += с Weight
259 Обновляет Ayy операцией += с Weight
260 Обновляет Azz операцией += с Weight
261 Обновляет bx операцией -= с Pos.X * Weight
262 Обновляет by операцией -= с Pos.Y * Weight
263 Обновляет bz операцией -= с Pos.Z * Weight
264 Обновляет c операцией += с Pos.Dot(Pos) * Weight
```

<a id="sym-1437514"></a>

## UE::Geometry::TQuadricError::AddLineRegularizer

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 268 · function

```
void UE::Geometry::TQuadricError::AddLineRegularizer(const TVector<RealType> & Pos,const TVector<RealType> & LineDir,RealType Weight)
```

AST · строки 268–281

```
270 Объявляет — TVector<RealType> NormalizedLineDir = LineDir;
271 Если (!NormalizedLineDir.Normalize())
274   Вызывает AddPositionRegularizer(Pos, Weight)
275   Завершает вызов без значения
277 Объявляет — TVector<RealType> N1, N2;
278 Вызывает VectorUtil::MakePerpVectors(NormalizedLineDir, N1, N2)
279 Вызывает Add(Weight * RealType(0.5), TQuadricError<RealType>(N1, Pos))
280 Вызывает Add(Weight * RealType(0.5), TQuadricError<RealType>(N2, Pos))
```

<a id="sym-1437515"></a>

## UE::Geometry::TQuadricError::GetArea

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 284 · function

```
RealType UE::Geometry::TQuadricError::GetArea() const
```

AST · строки 284–287

```
286 Возвращает -1.f
```

<a id="sym-1437516"></a>

## UE::Geometry::TQuadricError::CanCollapse

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 289 · function

```
bool UE::Geometry::TQuadricError::CanCollapse() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 289–289

```
289 Возвращает true
```

<a id="sym-1437517"></a>

## UE::Geometry::TVolPresQuadricError::FPlaneData::FPlaneData

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 312 · function

```
UE::Geometry::TVolPresQuadricError::FPlaneData::FPlaneData(const TVector<RealType> & Normal,const TVector<RealType> & Point)
```

AST · строки 312–316

```
314 Записывает в N значение Normal
315 Записывает в Dist значение -Normal.Dot(Point)
```

<a id="sym-1437518"></a>

## UE::Geometry::TVolPresQuadricError::FPlaneData::FPlaneData

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 318 · function

```
UE::Geometry::TVolPresQuadricError::FPlaneData::FPlaneData(RealType w,const FPlaneData & other)
```

AST · строки 318–322

```
320 Записывает в N значение w * other.N
321 Записывает в Dist значение w * other.Dist
```

<a id="sym-1437519"></a>

## UE::Geometry::TVolPresQuadricError::FPlaneData::FPlaneData

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 324 · function

```
UE::Geometry::TVolPresQuadricError::FPlaneData::FPlaneData(const FPlaneData & other)
```

AST · строки 324–328

```
326 Записывает в N значение other.N
327 Записывает в Dist значение other.Dist
```

<a id="sym-1437520"></a>

## UE::Geometry::TVolPresQuadricError::FPlaneData::FPlaneData

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 330 · function

```
UE::Geometry::TVolPresQuadricError::FPlaneData::FPlaneData()
```

AST · строки 330–334

```
332 Записывает в N значение TVector<RealType>::Zero()
333 Записывает в Dist значение RealType(0)
```

<a id="sym-1437521"></a>

## UE::Geometry::TVolPresQuadricError::FPlaneData::Add

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 336 · function

```
void UE::Geometry::TVolPresQuadricError::FPlaneData::Add(const FPlaneData & other)
```

AST · строки 336–340

```
338 Обновляет N операцией += с other.N
339 Обновляет Dist операцией += с other.Dist
```

<a id="sym-1437522"></a>

## UE::Geometry::TVolPresQuadricError::FPlaneData::Add

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 345 · function

```
void UE::Geometry::TVolPresQuadricError::FPlaneData::Add(RealType w,const FPlaneData & other)
```

AST · строки 345–349

```
347 Обновляет N операцией += с w * other.N
348 Обновляет Dist операцией += с w * other.Dist
```

<a id="sym-1437523"></a>

## UE::Geometry::TVolPresQuadricError::FPlaneData::operator =

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 351 · function

```
FPlaneData & UE::Geometry::TVolPresQuadricError::FPlaneData::operator =(const FPlaneData & other)
```

Границы Ctags · строки 351–357

```
353 Записывает в N значение other.N
354 Записывает в Dist значение other.Dist
356 Возвращает *this
```

<a id="sym-1437524"></a>

## UE::Geometry::TVolPresQuadricError::Zero

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 367 · function

```
TVolPresQuadricError UE::Geometry::TVolPresQuadricError::Zero()
```

Возвращает результат TVolPresQuadricError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает TVolPresQuadricError()
```

<a id="sym-1437525"></a>

## UE::Geometry::TVolPresQuadricError::TVolPresQuadricError

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 369 · function

```
UE::Geometry::TVolPresQuadricError::TVolPresQuadricError()
```

AST · строки 369–371

```
369 Инициализирует — : BaseStruct()
370 Пустое тело функции.
```

<a id="sym-1437526"></a>

## UE::Geometry::TVolPresQuadricError::TVolPresQuadricError

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 373 · function

```
UE::Geometry::TVolPresQuadricError::TVolPresQuadricError(const TVector<RealType> & Normal,const TVector<RealType> & Point)
```

AST · строки 373–376

```
374 Инициализирует — : BaseStruct(Normal, Point) , PlaneData(Normal, Point)
376 Пустое тело функции.
```

<a id="sym-1437527"></a>

## UE::Geometry::TVolPresQuadricError::TVolPresQuadricError

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 379 · function

```
UE::Geometry::TVolPresQuadricError::TVolPresQuadricError(const TVolPresQuadricError & a,const TVolPresQuadricError & b)
```

AST · строки 379–384

```
380 Инициализирует — : BaseStruct(a, b) , PlaneData(a.PlaneData)
383 Вызывает PlaneData.Add(b.PlaneData)
```

<a id="sym-1437528"></a>

## UE::Geometry::TVolPresQuadricError::TVolPresQuadricError

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 386 · function

```
UE::Geometry::TVolPresQuadricError::TVolPresQuadricError(const TVolPresQuadricError & a,const TVolPresQuadricError & b,const FPlaneData & DuplicatePlaneData)
```

AST · строки 386–394

```
387 Инициализирует — : BaseStruct(a, b) , PlaneData(a.PlaneData)
390 Вызывает PlaneData.Add(b.PlaneData)
393 Вызывает PlaneData.Add(-1., DuplicatePlaneData)
```

<a id="sym-1437529"></a>

## UE::Geometry::TVolPresQuadricError::Add

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 399 · function

```
void UE::Geometry::TVolPresQuadricError::Add(RealType Weight,const TVolPresQuadricError & b)
```

AST · строки 399–405

```
401 Вызывает BaseStruct::Add(Weight, b)
404 Вызывает PlaneData.Add(Weight, b.PlaneData)
```

<a id="sym-1437530"></a>

## UE::Geometry::TVolPresQuadricError::RemoveFaceQuadric

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 407 · function

```
void UE::Geometry::TVolPresQuadricError::RemoveFaceQuadric(const int CornerIdx,RealType TriArea,RealType RemoveScale,const TVolPresQuadricError & b)
```

Передаёт управление Add с аргументами -TriArea * RemoveScale, b. Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает Add(-TriArea * RemoveScale, b)
```

<a id="sym-1437531"></a>

## UE::Geometry::TVolPresQuadricError::AccumulateFaceQuadric

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 412 · function

```
void UE::Geometry::TVolPresQuadricError::AccumulateFaceQuadric(const int CornerIdx,RealType TriArea,RealType Weight,const TVolPresQuadricError & b)
```

Передаёт управление Add с аргументами TriArea * Weight, b. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает Add(TriArea * Weight, b)
```

<a id="sym-1437532"></a>

## UE::Geometry::TVolPresQuadricError::Scale

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 417 · function

```
void UE::Geometry::TVolPresQuadricError::Scale(RealType Wt)
```

AST · строки 417–422

```
419 Вызывает BaseStruct::Scale(Wt)
420 Обновляет PlaneData.N операцией *= с Wt
421 Обновляет PlaneData.Dist операцией *= с Wt
```

<a id="sym-1437533"></a>

## UE::Geometry::TVolPresQuadricError::OptimalPoint

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 427 · function

```
bool UE::Geometry::TVolPresQuadricError::OptimalPoint(UE::Math::TVector<RealType> & OutResult,RealType minThresh=1000.0* TMathUtil<RealType>::Epsilon) const
```

AST · строки 427–468

```
430 Объявляет — bool bValid = BaseStruct::OptimalPoint(OutResult, minThresh);
433 Если (!bValid)
435   Возвращает bValid
441 Объявляет — FPlaneData gvol(1. / 3., PlaneData);
444 Объявляет — RealType Tol = minThresh;
447 Объявляет — TVector<RealType> Ainv_g;
448 Если (BaseStruct::SolveAxEqualsb(Ainv_g, gvol.N.X, gvol.N.Y, gvol.N.Z, Tol))
451   Объявляет — RealType gt_Ainv_g = gvol.N.Dot(Ainv_g);
454   Объявляет — RealType gt_unopt = gvol.N.Dot(OutResult);
455   Объявляет — RealType lambda = (gvol.Dist + gt_unopt) / gt_Ainv_g;
459   Если (FMath::Abs(lambda) > 1.e5)
461     Возвращает bValid
464   Обновляет OutResult операцией -= с lambda * Ainv_g
467 Возвращает bValid
```

<a id="sym-1437534"></a>

## UE::Geometry::TVolPresQuadricError::AddPositionRegularizer

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 471 · function

```
void UE::Geometry::TVolPresQuadricError::AddPositionRegularizer(const UE::Math::TVector<RealType> & Pos,RealType Weight)
```

Передаёт управление BaseStruct::AddPositionRegularizer с аргументами Pos, Weight. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает BaseStruct::AddPositionRegularizer(Pos, Weight)
```

<a id="sym-1437535"></a>

## UE::Geometry::TVolPresQuadricError::AddLineRegularizer

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 477 · function

```
void UE::Geometry::TVolPresQuadricError::AddLineRegularizer(const UE::Math::TVector<RealType> & Pos,const UE::Math::TVector<RealType> & LineDir,RealType Weight)
```

Передаёт управление BaseStruct::AddLineRegularizer с аргументами Pos, LineDir, Weight. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает BaseStruct::AddLineRegularizer(Pos, LineDir, Weight)
```

<a id="sym-1437536"></a>

## UE::Geometry::TAttrBasedQuadricError::TAttrBasedQuadricError

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 501 · function

```
UE::Geometry::TAttrBasedQuadricError::TAttrBasedQuadricError(const TVector<RealType> & P0,const TVector<RealType> & P1,const TVector<RealType> & P2,const TVector<RealType> & N0,const TVector<RealType> & N1,const TVector<RealType> & N2,const TVector<RealType> & NFace,const TVector<RealType> & CenterPoint,RealType AttrWeight)
```

AST · строки 501–582

```
504 Инициализирует — : BaseClass(NFace, CenterPoint), a(0), attrweight(AttrWeight)
539 Объявляет — const TMatrix3<RealType> BasisMatrix(P2-P0, P1-P0, NFace, true);
541 Объявляет — const RealType det = BasisMatrix.Determinant();
542 Если (FMath::Abs(det) > 1.e-8)
545   Объявляет — const TMatrix3<RealType> CoBasisMatrix = BasisMatrix.Inverse();
548   Цикл — for (int i = 0; i < 3; ++i)
550     Объявляет — const FVector3d ScaledAttr = AttrWeight * FVector3d(N0[i], N1[i], N2[i]);
551     Объявляет — const FVector3d DataVec(ScaledAttr[2] - ScaledAttr[0], ScaledAttr[1] - ScaledAttr[0], 0.);
554     Записывает в grad[i] значение CoBasisMatrix * DataVec
555     Записывает в d[i] значение ScaledAttr[0] - P0.Dot(grad[i])
558     Обновляет BaseStruct::Axx операцией += с grad[i].X * grad[i].X
560     Обновляет BaseStruct::Axy операцией += с grad[i].X * grad[i].Y
561     Обновляет BaseStruct::Axz операцией += с grad[i].X * grad[i].Z
563     Обновляет BaseStruct::Ayy операцией += с grad[i].Y * grad[i].Y
564     Обновляет BaseStruct::Ayz операцией += с grad[i].Y * grad[i].Z
565     Обновляет BaseStruct::Azz операцией += с grad[i].Z * grad[i].Z
567     Обновляет BaseStruct::bx операцией += с d[i] * grad[i].X
568     Обновляет BaseStruct::by операцией += с d[i] * grad[i].Y
569     Обновляет BaseStruct::bz операцией += с d[i] * grad[i].Z
571     Обновляет BaseStruct::c операцией += с d[i] * d[i]
574 Иначе
576   Цикл — for (int i = 0; i < 3; ++i)
578     Записывает в grad[i] значение TVector<RealType>::Zero()
579     Записывает в d[i] значение AttrWeight * (N0[i] + N1[i] + N2[i]) / 3.
```

<a id="sym-1437537"></a>

## UE::Geometry::TAttrBasedQuadricError::TAttrBasedQuadricError

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 584 · function

```
UE::Geometry::TAttrBasedQuadricError::TAttrBasedQuadricError()
```

AST · строки 584–596

```
585 Инициализирует — :BaseClass(), a(0.), attrweight(1.)
589 Записывает в grad[0] значение TVector<RealType>::Zero()
590 Записывает в grad[1] значение TVector<RealType>::Zero()
591 Записывает в grad[2] значение TVector<RealType>::Zero()
593 Записывает в d[0] значение RealType(0)
594 Записывает в d[1] значение RealType(0)
595 Записывает в d[2] значение RealType(0)
```

<a id="sym-1437538"></a>

## UE::Geometry::TAttrBasedQuadricError::TAttrBasedQuadricError

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 598 · function

```
UE::Geometry::TAttrBasedQuadricError::TAttrBasedQuadricError(const TAttrBasedQuadricError & Aother,const TAttrBasedQuadricError & Bother)
```

AST · строки 598–611

```
599 Инициализирует — :BaseClass(Aother, Bother)
601 Записывает в a значение Aother.a + Bother.a
602 Записывает в attrweight значение 0.5 * (Aother.attrweight + Bother.attrweight)
604 Записывает в grad[0] значение Aother.grad[0] + Bother.grad[0]
605 Записывает в grad[1] значение Aother.grad[1] + Bother.grad[1]
606 Записывает в grad[2] значение Aother.grad[2] + Bother.grad[2]
608 Записывает в d[0] значение Aother.d[0] + Bother.d[0]
609 Записывает в d[1] значение Aother.d[1] + Bother.d[1]
610 Записывает в d[2] значение Aother.d[2] + Bother.d[2]
```

<a id="sym-1437539"></a>

## UE::Geometry::TAttrBasedQuadricError::Zero

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 613 · function

```
TAttrBasedQuadricError UE::Geometry::TAttrBasedQuadricError::Zero()
```

Возвращает результат TAttrBasedQuadricError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–613

```
613 Возвращает TAttrBasedQuadricError()
```

<a id="sym-1437540"></a>

## UE::Geometry::TAttrBasedQuadricError::Add

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 618 · function

```
void UE::Geometry::TAttrBasedQuadricError::Add(RealType Weight,const TAttrBasedQuadricError & other)
```

AST · строки 618–632

```
620 Вызывает BaseClass::Add(Weight, other)
622 Обновляет a операцией += с Weight
623 Записывает в attrweight значение other.attrweight
625 Обновляет grad[0] операцией += с Weight * other.grad[0]
626 Обновляет grad[1] операцией += с Weight * other.grad[1]
627 Обновляет grad[2] операцией += с Weight * other.grad[2]
629 Обновляет d[0] операцией += с Weight * other.d[0]
630 Обновляет d[1] операцией += с Weight * other.d[1]
631 Обновляет d[2] операцией += с Weight * other.d[2]
```

<a id="sym-1437541"></a>

## UE::Geometry::TAttrBasedQuadricError::RemoveFaceQuadric

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 634 · function

```
void UE::Geometry::TAttrBasedQuadricError::RemoveFaceQuadric(const int CornerIdx,RealType TriArea,RealType RemoveScale,const TAttrBasedQuadricError & b)
```

Передаёт управление Add с аргументами -TriArea * RemoveScale, b. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает Add(-TriArea * RemoveScale, b)
```

<a id="sym-1437542"></a>

## UE::Geometry::TAttrBasedQuadricError::AccumulateFaceQuadric

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 639 · function

```
void UE::Geometry::TAttrBasedQuadricError::AccumulateFaceQuadric(const int CornerIdx,RealType TriArea,RealType Weight,const TAttrBasedQuadricError & b)
```

Передаёт управление Add с аргументами TriArea * Weight, b. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает Add(TriArea * Weight, b)
```

<a id="sym-1437543"></a>

## UE::Geometry::TAttrBasedQuadricError::Scale

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 644 · function

```
void UE::Geometry::TAttrBasedQuadricError::Scale(RealType Wt)
```

AST · строки 644–655

```
646 Вызывает BaseClass::Scale(Wt)
647 Обновляет a операцией *= с Wt
648 Обновляет grad[0] операцией *= с Wt
649 Обновляет grad[1] операцией *= с Wt
650 Обновляет grad[2] операцией *= с Wt
651 Обновляет d[0] операцией *= с Wt
652 Обновляет d[1] операцией *= с Wt
653 Обновляет d[2] операцией *= с Wt
```

<a id="sym-1437544"></a>

## UE::Geometry::TAttrBasedQuadricError::OptimalPoint

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 660 · function

```
bool UE::Geometry::TAttrBasedQuadricError::OptimalPoint(UE::Math::TVector<RealType> & OptPoint,RealType minThresh=1000.0* TMathUtil<RealType>::Epsilon) const
```

AST · строки 660–726

```
663 Объявляет — RealType SM[6] = { 0., 0., 0., 0., 0., 0. };
666 Цикл — for (int i = 0; i < 3; ++i)
668   Обновляет SM[0] операцией -= с grad[i].X * grad[i].X
668   Обновляет SM[1] операцией -= с grad[i].X * grad[i].Y
668   Обновляет SM[2] операцией -= с grad[i].X * grad[i].Z
669   Обновляет SM[3] операцией -= с grad[i].Y * grad[i].Y
669   Обновляет SM[4] операцией -= с grad[i].Y * grad[i].Z
670   Обновляет SM[5] операцией -= с grad[i].Z * grad[i].Z
673 Объявляет — RealType InvA = (FMath::Abs(a) > 1.e-7) ? RealType(1) / a : 0.;
675 Обновляет SM[0] операцией *= с InvA
675 Обновляет SM[1] операцией *= с InvA
675 Обновляет SM[2] операцией *= с InvA
676 Обновляет SM[3] операцией *= с InvA
676 Обновляет SM[4] операцией *= с InvA
677 Обновляет SM[5] операцией *= с InvA
681 Обновляет SM[0] операцией += с BaseStruct::Axx
681 Обновляет SM[1] операцией += с BaseStruct::Axy
681 Обновляет SM[2] операцией += с BaseStruct::Axz
682 Обновляет SM[3] операцией += с BaseStruct::Ayy
682 Обновляет SM[4] операцией += с BaseStruct::Ayz
683 Обновляет SM[5] операцией += с BaseStruct::Azz
687 Объявляет — RealType InvSM[6];
688 Объявляет — bool bValid = BaseStruct::InvertSymmetricMatrix(SM, InvSM, minThresh);
690 Объявляет — RealType b[3] = { -BaseStruct::bx, -BaseStruct::by, -BaseStruct::bz };
691 Обновляет b[0] операцией += с InvA * (grad[0].X * d[0] + grad[1].X * d[1] + grad[2].X * d[2])
692 Обновляет b[1] операцией += с InvA * (grad[0].Y * d[0] + grad[1].Y * d[1] + grad[2].Y * d[2])
693 Обновляет b[2] операцией += с InvA * (grad[0].Z * d[0] + grad[1].Z * d[1] + grad[2].Z * d[2])
696 Объявляет — typename BaseClass::FPlaneData gvol(1. / 3., BaseClass::PlaneData);
698 Если (bValid)
702   Записывает в OptPoint значение BaseStruct::MultiplySymmetricMatrix(InvSM, b)
705   Объявляет — TVector<RealType> InvSMgvol = BaseStruct::MultiplySymmetricMatrix(InvSM, gvol.N);
708   Объявляет — RealType gvolDotInvSMgvol = gvol.N.Dot(InvSMgvol);
711   Объявляет — RealType gvolDotuncopt = gvol.N.Dot(OptPoint);
712   Объявляет — RealType lambda = (gvol.Dist + gvolDotuncopt) / gvolDotInvSMgvol;
716   Если (FMath::Abs(lambda) > 1.e5)
718     Возвращает bValid
721   Обновляет OptPoint операцией -= с lambda * InvSMgvol
724 Возвращает bValid
```

<a id="sym-1437545"></a>

## UE::Geometry::TAttrBasedQuadricError::Evaluate

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 728 · function

```
RealType UE::Geometry::TAttrBasedQuadricError::Evaluate(const TVector<RealType> & point,const TVector<RealType> & InAttr) const
```

AST · строки 728–762

```
741 Объявляет — const TVector<RealType> attr = attrweight * InAttr;
743 Объявляет — RealType ptAp = point.Dot(BaseStruct::MultiplyA(point));
744 Объявляет — RealType attrDotattr = attr.Dot(attr);
745 Объявляет — TVector<RealType> Gradattr(grad[0].X * attr[0] + grad[1].X * attr[1] + grad[2].X * attr[2], grad[0].Y * attr[0] + grad[1].Y * attr[1] + grad[2].Y * attr[2], grad[0].Z * attr[0] + grad[1].Z * attr[1] + grad[2].Z * attr[2]);
748 Объявляет — RealType ptGradattr = point.Dot(Gradattr);
750 Объявляет — RealType vtSv = ptAp + a * attrDotattr - RealType(2) * ptGradattr;
756 Объявляет — RealType vtb = point.X * BaseStruct::bx + point.Y * BaseStruct::by + point.Z * BaseStruct::bz - (d[0] * attr[0] + d[1] * attr[1] + d[2] * attr[2]);
759 Объявляет — RealType QuadricError = vtSv + RealType(2) * vtb + BaseStruct::c;
761 Возвращает QuadricError
```

<a id="sym-1437546"></a>

## UE::Geometry::TAttrBasedQuadricError::ComputeAttributes

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 764 · function

```
void UE::Geometry::TAttrBasedQuadricError::ComputeAttributes(const TVector<RealType> & point,TVector<RealType> & attr) const
```

AST · строки 764–785

```
766 Если (FMath::Abs(a) > 1.e-5)
768   Объявляет — RealType aInv = RealType(1) / a;
770   Записывает в attr.X значение grad[0].Dot(point) + d[0]
771   Записывает в attr.Y значение grad[1].Dot(point) + d[1]
772   Записывает в attr.Z значение grad[2].Dot(point) + d[2]
774   Обновляет attr операцией *= с aInv
776 Иначе
778   Записывает в attr.X значение RealType(0)
779   Записывает в attr.Y значение RealType(0)
780   Записывает в attr.Z значение RealType(0)
784 Обновляет attr операцией *= с 1. / attrweight
```

<a id="sym-1437547"></a>

## UE::Geometry::TAttrBasedQuadricError::Evaluate

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 787 · function

```
RealType UE::Geometry::TAttrBasedQuadricError::Evaluate(const TVector<RealType> & point) const
```

AST · строки 787–793

```
789 Объявляет — TVector<RealType> attr;
790 Вызывает ComputeAttributes(point, attr)
792 Возвращает Evaluate(point, attr)
```

<a id="sym-1437548"></a>

## UE::Geometry::TAttrBasedQuadricError::AddPositionRegularizer

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 796 · function

```
void UE::Geometry::TAttrBasedQuadricError::AddPositionRegularizer(const UE::Math::TVector<RealType> & Pos,RealType Weight)
```

Передаёт управление BaseStruct::AddPositionRegularizer с аргументами Pos, Weight. Сам вызов записан как отдельная инструкция.

AST · строки 796–799

```
798 Вызывает BaseStruct::AddPositionRegularizer(Pos, Weight)
```

<a id="sym-1437549"></a>

## UE::Geometry::TAttrBasedQuadricError::AddLineRegularizer

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 802 · function

```
void UE::Geometry::TAttrBasedQuadricError::AddLineRegularizer(const UE::Math::TVector<RealType> & Pos,const UE::Math::TVector<RealType> & LineDir,RealType Weight)
```

Передаёт управление BaseStruct::AddLineRegularizer с аргументами Pos, LineDir, Weight. Сам вызов записан как отдельная инструкция.

AST · строки 802–805

```
804 Вызывает BaseStruct::AddLineRegularizer(Pos, LineDir, Weight)
```

<a id="sym-1437550"></a>

## UE::Geometry::CreateSeamQuadric

Source/Runtime/GeometryCore/Public/QuadricError.h, строка 831 · function

```
TQuadricError<RealType> UE::Geometry::CreateSeamQuadric(const TVector<RealType> & p0,const TVector<RealType> & p1,const TVector<RealType> & AdjFaceNormal)
```

AST · строки 831–871

```
834 Объявляет — RealType LenghtSqrd = AdjFaceNormal.SquaredLength();
835 Объявляет — RealType error = 100000.0 * TMathUtil<RealType>::Epsilon;
836 Если (!FMath::IsNearlyEqual(LenghtSqrd, (RealType)1., error) )
839   Возвращает TQuadricError<RealType>::Zero()
843 Объявляет — TVector<RealType> Edge = p1 - p0;
847 Объявляет — const RealType EdgeLengthSqrd = Edge.SquaredLength();
848 Если (FMath::IsNearlyZero(EdgeLengthSqrd, (RealType)1000.0 * TMathUtil<RealType>::Epsilon))
851   Возвращает TQuadricError<RealType>::Zero()
854 Объявляет — const RealType EdgeLength = FMath::Sqrt(EdgeLengthSqrd);
856 Обновляет Edge операцией *= с 1. / EdgeLength
859 Объявляет — const RealType Weight = EdgeLength;
863 Объявляет — TVector<RealType> ConstraintNormal = Edge.Cross(AdjFaceNormal);
866 Объявляет — TQuadricError<RealType> SeamQuadric(ConstraintNormal, p0);
868 Вызывает SeamQuadric.Scale(EdgeLength)
870 Возвращает SeamQuadric
```

<a id="sym-1437551"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 38 · prototype

```
UE::Geometry::TQuaternion::TQuaternion()
```

[Разбор связанной реализации](symbols-1438.md#sym-1437592)

<a id="sym-1437552"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 39 · prototype

```
UE::Geometry::TQuaternion::TQuaternion(RealType X,RealType Y,RealType Z,RealType W)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437593)

<a id="sym-1437553"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 40 · prototype

```
UE::Geometry::TQuaternion::TQuaternion(const RealType * Values)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437594)

<a id="sym-1437554"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 42 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Geometry::TQuaternion::TQuaternion(const TQuaternion & Copy)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1437555"></a>

## UE::Geometry::TQuaternion::operator =

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 43 · prototype

```
TQuaternion & UE::Geometry::TQuaternion::operator =(const TQuaternion & Copy)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1437556"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 46 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE::Geometry::TQuaternion::TQuaternion(const TQuaternion<RealType2> & Copy)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437595)

<a id="sym-1437557"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 47 · prototype

```
UE::Geometry::TQuaternion::TQuaternion(const TVector<RealType> & Axis,RealType Angle,bool bAngleIsDegrees)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437596)

<a id="sym-1437558"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 48 · prototype

```
UE::Geometry::TQuaternion::TQuaternion(const TVector<RealType> & From,const TVector<RealType> & To)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437597)

<a id="sym-1437559"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 49 · prototype

```
UE::Geometry::TQuaternion::TQuaternion(const TQuaternion<RealType> & From,const TQuaternion<RealType> & To,RealType InterpT)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437598)

<a id="sym-1437560"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 50 · prototype

```
UE::Geometry::TQuaternion::TQuaternion(const TMatrix3<RealType> & RotationMatrix)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437599)

<a id="sym-1437561"></a>

## UE::Geometry::TQuaternion::SetAxisAngleD

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 52 · prototype

```
void UE::Geometry::TQuaternion::SetAxisAngleD(const TVector<RealType> & Axis,RealType AngleDeg)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437615)

<a id="sym-1437562"></a>

## UE::Geometry::TQuaternion::SetAxisAngleR

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 53 · prototype

```
void UE::Geometry::TQuaternion::SetAxisAngleR(const TVector<RealType> & Axis,RealType AngleRad)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437616)

<a id="sym-1437563"></a>

## UE::Geometry::TQuaternion::SetFromTo

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 54 · prototype

```
void UE::Geometry::TQuaternion::SetFromTo(const TVector<RealType> & From,const TVector<RealType> & To)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437617)

<a id="sym-1437564"></a>

## UE::Geometry::TQuaternion::SetToSlerp

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 55 · prototype

```
void UE::Geometry::TQuaternion::SetToSlerp(TQuaternion<RealType> From,TQuaternion<RealType> To,RealType InterpT)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437618)

<a id="sym-1437565"></a>

## UE::Geometry::TQuaternion::SetFromRotationMatrix

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 56 · prototype

```
void UE::Geometry::TQuaternion::SetFromRotationMatrix(const TMatrix3<RealType> & RotationMatrix)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437619)

<a id="sym-1437566"></a>

## UE::Geometry::TQuaternion::Zero

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 58 · function

```
TQuaternion<RealType> UE::Geometry::TQuaternion::Zero()
```

AST · строки 58–58

```
58 Возвращает TQuaternion<RealType>((RealType)0, (RealType)0, (RealType)0, (RealType)0)
```

<a id="sym-1437567"></a>

## UE::Geometry::TQuaternion::Identity

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 59 · function

```
TQuaternion<RealType> UE::Geometry::TQuaternion::Identity()
```

AST · строки 59–59

```
59 Возвращает TQuaternion<RealType>((RealType)0, (RealType)0, (RealType)0, (RealType)1)
```

<a id="sym-1437568"></a>

## UE::Geometry::TQuaternion::operator []

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 61 · function

```
RealType & UE::Geometry::TQuaternion::operator [](int i)
```

Границы Ctags с фрагментами · строки 61–66

```
63 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZW[i];
65 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1437569"></a>

## UE::Geometry::TQuaternion::operator []

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 67 · function

```
const RealType & UE::Geometry::TQuaternion::operator [](int i) const
```

Границы Ctags с фрагментами · строки 67–72

```
69 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZW[i];
71 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1437570"></a>

## UE::Geometry::TQuaternion::EpsilonEqual

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 75 · prototype

```
bool UE::Geometry::TQuaternion::EpsilonEqual(const TQuaternion<RealType> & Other,RealType Tolerance=TMathUtil<RealType>::ZeroTolerance) const
```

[Разбор связанной реализации](symbols-1438.md#sym-1437621)

Комментарий исходника

```
Test whether quaternions represent the same rotation w/in a tolerance. (Note: Considers the negative representation of the same rotation as equal.)
```

<a id="sym-1437571"></a>

## UE::Geometry::TQuaternion::IsIdentity

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 77 · function

```
bool UE::Geometry::TQuaternion::IsIdentity(RealType Tolerance=TMathUtil<RealType>::ZeroTolerance) const
```

AST · строки 77–80

```
79 Возвращает EpsilonEqual(Identity(), Tolerance)
```

<a id="sym-1437572"></a>

## UE::Geometry::TQuaternion::Length

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 82 · function

```
RealType UE::Geometry::TQuaternion::Length() const
```

AST · строки 82–82

```
82 Возвращает (RealType)sqrt(X*X + Y*Y + Z*Z + W*W)
```

<a id="sym-1437573"></a>

## UE::Geometry::TQuaternion::SquaredLength

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 83 · function

```
RealType UE::Geometry::TQuaternion::SquaredLength() const
```

AST · строки 83–83

```
83 Возвращает X*X + Y*Y + Z*Z + W*W
```

<a id="sym-1437574"></a>

## UE::Geometry::TQuaternion::AxisX

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 85 · prototype

```
TVector<RealType> UE::Geometry::TQuaternion::AxisX() const
```

[Разбор связанной реализации](symbols-1438.md#sym-1437610)

<a id="sym-1437575"></a>

## UE::Geometry::TQuaternion::AxisY

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 86 · prototype

```
TVector<RealType> UE::Geometry::TQuaternion::AxisY() const
```

[Разбор связанной реализации](symbols-1438.md#sym-1437611)

<a id="sym-1437576"></a>

## UE::Geometry::TQuaternion::AxisZ

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 87 · prototype

```
TVector<RealType> UE::Geometry::TQuaternion::AxisZ() const
```

[Разбор связанной реализации](symbols-1438.md#sym-1437612)

<a id="sym-1437577"></a>

## UE::Geometry::TQuaternion::GetAxes

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 88 · prototype

```
void UE::Geometry::TQuaternion::GetAxes(TVector<RealType> & X,TVector<RealType> & Y,TVector<RealType> & Z) const
```

[Разбор связанной реализации](symbols-1438.md#sym-1437613)

<a id="sym-1437578"></a>

## UE::Geometry::TQuaternion::Normalize

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 90 · prototype

```
RealType UE::Geometry::TQuaternion::Normalize(const RealType epsilon=0)
```

[Разбор связанной реализации](symbols-1438.md#sym-1437600)

<a id="sym-1437579"></a>

## UE::Geometry::TQuaternion::Normalized

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 91 · prototype

```
TQuaternion<RealType> UE::Geometry::TQuaternion::Normalized(const RealType epsilon=0) const
```

[Разбор связанной реализации](symbols-1438.md#sym-1437601)

<a id="sym-1437580"></a>

## UE::Geometry::TQuaternion::Dot

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 93 · prototype

```
RealType UE::Geometry::TQuaternion::Dot(const TQuaternion<RealType> & Other) const
```

[Разбор связанной реализации](symbols-1438.md#sym-1437602)

<a id="sym-1437581"></a>

## UE::Geometry::TQuaternion::Inverse

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 95 · prototype

```
TQuaternion<RealType> UE::Geometry::TQuaternion::Inverse() const
```

[Разбор связанной реализации](symbols-1438.md#sym-1437614)

<a id="sym-1437582"></a>

## UE::Geometry::TQuaternion::InverseMultiply

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 96 · prototype

```
TVector<RealType> UE::Geometry::TQuaternion::InverseMultiply(const TVector<RealType> & Other) const
```

[Разбор связанной реализации](symbols-1438.md#sym-1437609)

<a id="sym-1437583"></a>

## UE::Geometry::TQuaternion::ToRotationMatrix

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 98 · prototype

```
TMatrix3<RealType> UE::Geometry::TQuaternion::ToRotationMatrix() const
```

[Разбор связанной реализации](symbols-1438.md#sym-1437620)

<a id="sym-1437584"></a>

## UE::Geometry::TQuaternion::operator -

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 100 · function

```
TQuaternion<RealType> UE::Geometry::TQuaternion::operator -() const
```

AST · строки 100–103

```
102 Возвращает TQuaternion<RealType>(-X, -Y, -Z, -W)
```

<a id="sym-1437585"></a>

## UE::Geometry::TQuaternion::operator FQuat4f

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 110 · function

```
UE::Geometry::TQuaternion::operator FQuat4f() const
```

Границы Ctags · строки 110–118

```
112 Объявляет — FQuat4f Quat;
113 Записывает в Quat.X значение (float)X
114 Записывает в Quat.Y значение (float)Y
115 Записывает в Quat.Z значение (float)Z
116 Записывает в Quat.W значение (float)W
117 Возвращает Quat
```

<a id="sym-1437586"></a>

## UE::Geometry::TQuaternion::operator FQuat4d

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 119 · function

```
UE::Geometry::TQuaternion::operator FQuat4d() const
```

Границы Ctags · строки 119–127

```
121 Объявляет — FQuat4d Quat;
122 Записывает в Quat.X значение (double)X
123 Записывает в Quat.Y значение (double)Y
124 Записывает в Quat.Z значение (double)Z
125 Записывает в Quat.W значение (double)W
126 Возвращает Quat
```

<a id="sym-1437587"></a>

## UE::Geometry::TQuaternion::operator FRotator

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 128 · function

```
UE::Geometry::TQuaternion::operator FRotator() const
```

Границы Ctags · строки 128–131

```
130 Возвращает ((FQuat)*this).Rotator()
```

<a id="sym-1437588"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 132 · function

```
UE::Geometry::TQuaternion::TQuaternion(const FQuat4f & Quat)
```

AST · строки 132–138

```
134 Записывает в X значение (RealType)Quat.X
135 Записывает в Y значение (RealType)Quat.Y
136 Записывает в Z значение (RealType)Quat.Z
137 Записывает в W значение (RealType)Quat.W
```

<a id="sym-1437589"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 139 · function

```
UE::Geometry::TQuaternion::TQuaternion(const FQuat4d & Quat)
```

AST · строки 139–145

```
141 Записывает в X значение (RealType)Quat.X
142 Записывает в Y значение (RealType)Quat.Y
143 Записывает в Z значение (RealType)Quat.Z
144 Записывает в W значение (RealType)Quat.W
```

<a id="sym-1437590"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 146 · function

```
UE::Geometry::TQuaternion::TQuaternion(const FRotator & Rotator)
```

AST · строки 146–153

```
148 Объявляет — FQuat4d Quat(Rotator);
149 Записывает в X значение (RealType)Quat.X
150 Записывает в Y значение (RealType)Quat.Y
151 Записывает в Z значение (RealType)Quat.Z
152 Записывает в W значение (RealType)Quat.W
```

<a id="sym-1437591"></a>

## UE::Geometry::TQuaternion::operator UE::Math::TVector4<RealType>

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 154 · function

```
UE::Geometry::TQuaternion::operator UE::Math::TVector4<RealType>() const
```

Границы Ctags · строки 154–157

```
156 Возвращает UE::Math::TVector4<RealType>(X,Y,Z,W)
```

<a id="sym-1437592"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 169 · function

```
UE::Geometry::TQuaternion::TQuaternion()
```

AST · строки 169–172

```
171 Записывает в X значение Y = Z = 0
171 Записывает в W значение 1
```

<a id="sym-1437593"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 175 · function

```
UE::Geometry::TQuaternion::TQuaternion(RealType x,RealType y,RealType z,RealType w)
```

AST · строки 175–181

```
177 Записывает в X значение x
178 Записывает в Y значение y
179 Записывает в Z значение z
180 Записывает в W значение w
```

<a id="sym-1437594"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 184 · function

```
UE::Geometry::TQuaternion::TQuaternion(const RealType * Values)
```

AST · строки 184–190

```
186 Записывает в X значение Values[0]
187 Записывает в Y значение Values[1]
188 Записывает в Z значение Values[2]
189 Записывает в W значение Values[3]
```

<a id="sym-1437595"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 194 · function

```
UE::Geometry::TQuaternion::TQuaternion(const TQuaternion<RealType2> & Copy)
```

AST · строки 194–200

```
196 Записывает в X значение (RealType)Copy.X
197 Записывает в Y значение (RealType)Copy.Y
198 Записывает в Z значение (RealType)Copy.Z
199 Записывает в W значение (RealType)Copy.W
```

<a id="sym-1437596"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 203 · function

```
UE::Geometry::TQuaternion::TQuaternion(const TVector<RealType> & Axis,RealType Angle,bool bAngleIsDegrees)
```

AST · строки 203–207

```
205 Записывает в X значение Y = Z = 0
205 Записывает в W значение 1
206 Вызывает SetAxisAngleR(Axis, Angle * (bAngleIsDegrees ? TMathUtil<RealType>::DegToRad : (RealType)1))
```

<a id="sym-1437597"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 210 · function

```
UE::Geometry::TQuaternion::TQuaternion(const TVector<RealType> & From,const TVector<RealType> & To)
```

AST · строки 210–214

```
212 Записывает в X значение Y = Z = 0
212 Записывает в W значение 1
213 Вызывает SetFromTo(From, To)
```

<a id="sym-1437598"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 217 · function

```
UE::Geometry::TQuaternion::TQuaternion(const TQuaternion<RealType> & From,const TQuaternion<RealType> & To,RealType InterpT)
```

AST · строки 217–221

```
219 Записывает в X значение Y = Z = 0
219 Записывает в W значение 1
220 Вызывает SetToSlerp(From, To, InterpT)
```

<a id="sym-1437599"></a>

## UE::Geometry::TQuaternion::TQuaternion

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 224 · function

```
UE::Geometry::TQuaternion::TQuaternion(const TMatrix3<RealType> & RotationMatrix)
```

AST · строки 224–228

```
226 Записывает в X значение Y = Z = 0
226 Записывает в W значение 1
227 Вызывает SetFromRotationMatrix(RotationMatrix)
```

<a id="sym-1437600"></a>

## UE::Geometry::TQuaternion::Normalize

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 235 · function

```
RealType UE::Geometry::TQuaternion::Normalize(const RealType Epsilon)
```

AST · строки 235–249

```
237 Объявляет — RealType length = Length();
238 Если (length > Epsilon)
240   Объявляет — RealType invLength = ((RealType)1) / length;
241   Обновляет X операцией *= с invLength
242   Обновляет Y операцией *= с invLength
243   Обновляет Z операцией *= с invLength
244   Обновляет W операцией *= с invLength
245   Возвращает invLength
247 Записывает в X значение Y = Z = W = (RealType)0
248 Возвращает 0
```

<a id="sym-1437601"></a>

## UE::Geometry::TQuaternion::Normalized

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 252 · function

```
TQuaternion<RealType> UE::Geometry::TQuaternion::Normalized(const RealType Epsilon) const
```

AST · строки 252–261

```
254 Объявляет — RealType length = Length();
255 Если (length > Epsilon)
257   Объявляет — RealType invLength = ((RealType)1) / length;
258   Возвращает TQuaternion<RealType>(X*invLength, Y*invLength, Z*invLength, W*invLength)
260 Возвращает Zero()
```

<a id="sym-1437602"></a>

## UE::Geometry::TQuaternion::Dot

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 264 · function

```
RealType UE::Geometry::TQuaternion::Dot(const TQuaternion<RealType> & Other) const
```

AST · строки 264–267

```
266 Возвращает X * Other.X + Y * Other.Y + Z * Other.Z + W * Other.W
```

<a id="sym-1437603"></a>

## UE::Geometry::operator *

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 271 · function

```
TQuaternion<RealType> UE::Geometry::operator *(const TQuaternion<RealType> & A,const TQuaternion<RealType> & B)
```

AST · строки 271–278

```
273 Объявляет — RealType W = A.W * B.W - A.X * B.X - A.Y * B.Y - A.Z * B.Z;
274 Объявляет — RealType X = A.W * B.X + A.X * B.W + A.Y * B.Z - A.Z * B.Y;
275 Объявляет — RealType Y = A.W * B.Y + A.Y * B.W + A.Z * B.X - A.X * B.Z;
276 Объявляет — RealType Z = A.W * B.Z + A.Z * B.W + A.X * B.Y - A.Y * B.X;
277 Возвращает TQuaternion<RealType>(X, Y, Z, W)
```

<a id="sym-1437604"></a>

## UE::Geometry::operator *

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 282 · function

```
TQuaternion<RealType> UE::Geometry::operator *(RealType Scalar,const TQuaternion<RealType> & Q)
```

AST · строки 282–285

```
284 Возвращает TQuaternion<RealType>(Scalar * Q.X, Scalar * Q.Y, Scalar * Q.Z, Scalar * Q.W)
```

<a id="sym-1437605"></a>

## UE::Geometry::operator *

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 288 · function

```
TQuaternion<RealType> UE::Geometry::operator *(const TQuaternion<RealType> & Q,RealType Scalar)
```

AST · строки 288–291

```
290 Возвращает TQuaternion<RealType>(Scalar * Q.X, Scalar * Q.Y, Scalar * Q.Z, Scalar * Q.W)
```

<a id="sym-1437606"></a>

## UE::Geometry::operator +

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 295 · function

```
TQuaternion<RealType> UE::Geometry::operator +(const TQuaternion<RealType> & A,const TQuaternion<RealType> & B)
```

AST · строки 295–298

```
297 Возвращает TQuaternion<RealType>(A.X + B.X, A.Y + B.Y, A.Z + B.Z, A.W + B.W)
```

<a id="sym-1437607"></a>

## UE::Geometry::operator -

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 302 · function

```
TQuaternion<RealType> UE::Geometry::operator -(const TQuaternion<RealType> & A,const TQuaternion<RealType> & B)
```

AST · строки 302–305

```
304 Возвращает TQuaternion<RealType>(A.X - B.X, A.Y - B.Y, A.Z - B.Z, A.W - B.W)
```

<a id="sym-1437608"></a>

## UE::Geometry::operator *

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 308 · function

```
TVector<RealType> UE::Geometry::operator *(const TQuaternion<RealType> & Q,const UE::Math::TVector<RealType> & V)
```

AST · строки 308–320

```
312 Объявляет — RealType twoX = (RealType)2*Q.X;
312 Объявляет — RealType twoY = (RealType)2*Q.Y;
312 Объявляет — RealType twoZ = (RealType)2*Q.Z;
313 Объявляет — RealType twoWX = twoX * Q.W;
313 Объявляет — RealType twoWY = twoY * Q.W;
313 Объявляет — RealType twoWZ = twoZ * Q.W;
314 Объявляет — RealType twoXX = twoX * Q.X;
314 Объявляет — RealType twoXY = twoY * Q.X;
314 Объявляет — RealType twoXZ = twoZ * Q.X;
315 Объявляет — RealType twoYY = twoY * Q.Y;
315 Объявляет — RealType twoYZ = twoZ * Q.Y;
315 Объявляет — RealType twoZZ = twoZ * Q.Z;
316 Возвращает TVector<RealType>( V.X * ((RealType)1 - (twoYY + twoZZ)) + V.Y * (twoXY - twoWZ) + V.Z * (twoXZ + twoWY), V.X * (twoXY + twoWZ) + V.Y * ((RealType)1 - (twoXX + twoZZ)) + V.Z * (twoYZ - twoWX), V.X * (twoXZ - twoWY) + V.Y * (twoYZ + twoWX) + V.Z * ((RealType)1 - (twoXX + twoYY)))
319 Операция — ;
```

<a id="sym-1437609"></a>

## UE::Geometry::TQuaternion::InverseMultiply

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 324 · function

```
TVector<RealType> UE::Geometry::TQuaternion::InverseMultiply(const TVector<RealType> & V) const
```

AST · строки 324–341

```
326 Объявляет — RealType norm = SquaredLength();
327 Если (norm > 0)
329   Объявляет — RealType invNorm = (RealType)1 / norm;
330   Объявляет — RealType qX = -X * invNorm, qY = -Y * invNorm, qZ = -Z * invNorm, qW = W * invNorm;
331   Объявляет — RealType twoX = (RealType)2 * qX;
331   Объявляет — RealType twoY = (RealType)2 * qY;
331   Объявляет — RealType twoZ = (RealType)2 * qZ;
332   Объявляет — RealType twoWX = twoX * qW;
332   Объявляет — RealType twoWY = twoY * qW;
332   Объявляет — RealType twoWZ = twoZ * qW;
333   Объявляет — RealType twoXX = twoX * qX;
333   Объявляет — RealType twoXY = twoY * qX;
333   Объявляет — RealType twoXZ = twoZ * qX;
334   Объявляет — RealType twoYY = twoY * qY;
334   Объявляет — RealType twoYZ = twoZ * qY;
334   Объявляет — RealType twoZZ = twoZ * qZ;
335   Возвращает TVector<RealType>( V.X * ((RealType)1 - (twoYY + twoZZ)) + V.Y * (twoXY - twoWZ) + V.Z * (twoXZ + twoWY), V.X * (twoXY + twoWZ) + V.Y * ((RealType)1 - (twoXX + twoZZ)) + V.Z * (twoYZ - twoWX), V.X * (twoXZ - twoWY) + V.Y * (twoYZ + twoWX) + V.Z * ((RealType)1 - (twoXX + twoYY)))
340 Возвращает TVector<RealType>::Zero()
```

<a id="sym-1437610"></a>

## UE::Geometry::TQuaternion::AxisX

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 345 · function

```
TVector<RealType> UE::Geometry::TQuaternion::AxisX() const
```

AST · строки 345–352

```
347 Объявляет — RealType twoY = (RealType)2 * Y;
347 Объявляет — RealType twoZ = (RealType)2 * Z;
348 Объявляет — RealType twoWY = twoY * W;
348 Объявляет — RealType twoWZ = twoZ * W;
349 Объявляет — RealType twoXY = twoY * X;
349 Объявляет — RealType twoXZ = twoZ * X;
350 Объявляет — RealType twoYY = twoY * Y;
350 Объявляет — RealType twoZZ = twoZ * Z;
351 Возвращает TVector<RealType>((RealType)1 - (twoYY + twoZZ), twoXY + twoWZ, twoXZ - twoWY)
```

<a id="sym-1437611"></a>

## UE::Geometry::TQuaternion::AxisY

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 355 · function

```
TVector<RealType> UE::Geometry::TQuaternion::AxisY() const
```

AST · строки 355–361

```
357 Объявляет — RealType twoX = (RealType)2 * X;
357 Объявляет — RealType twoY = (RealType)2 * Y;
357 Объявляет — RealType twoZ = (RealType)2 * Z;
358 Объявляет — RealType twoWX = twoX * W;
358 Объявляет — RealType twoWZ = twoZ * W;
358 Объявляет — RealType twoXX = twoX * X;
359 Объявляет — RealType twoXY = twoY * X;
359 Объявляет — RealType twoYZ = twoZ * Y;
359 Объявляет — RealType twoZZ = twoZ * Z;
360 Возвращает TVector<RealType>(twoXY - twoWZ, (RealType)1 - (twoXX + twoZZ), twoYZ + twoWX)
```

<a id="sym-1437612"></a>

## UE::Geometry::TQuaternion::AxisZ

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 364 · function

```
TVector<RealType> UE::Geometry::TQuaternion::AxisZ() const
```

AST · строки 364–370

```
366 Объявляет — RealType twoX = (RealType)2 * X;
366 Объявляет — RealType twoY = (RealType)2 * Y;
366 Объявляет — RealType twoZ = (RealType)2 * Z;
367 Объявляет — RealType twoWX = twoX * W;
367 Объявляет — RealType twoWY = twoY * W;
367 Объявляет — RealType twoXX = twoX * X;
368 Объявляет — RealType twoXZ = twoZ * X;
368 Объявляет — RealType twoYY = twoY * Y;
368 Объявляет — RealType twoYZ = twoZ * Y;
369 Возвращает TVector<RealType>(twoXZ + twoWY, twoYZ - twoWX, (RealType)1 - (twoXX + twoYY))
```

<a id="sym-1437613"></a>

## UE::Geometry::TQuaternion::GetAxes

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 373 · function

```
void UE::Geometry::TQuaternion::GetAxes(TVector<RealType> & XOut,TVector<RealType> & YOut,TVector<RealType> & ZOut) const
```

AST · строки 373–382

```
375 Объявляет — RealType twoX = (RealType)2 * X;
375 Объявляет — RealType twoY = (RealType)2 * Y;
375 Объявляет — RealType twoZ = (RealType)2 * Z;
376 Объявляет — RealType twoWX = twoX * W;
376 Объявляет — RealType twoWY = twoY * W;
376 Объявляет — RealType twoWZ = twoZ * W;
377 Объявляет — RealType twoXX = twoX * X;
377 Объявляет — RealType twoXY = twoY * X;
377 Объявляет — RealType twoXZ = twoZ * X;
378 Объявляет — RealType twoYY = twoY * Y;
378 Объявляет — RealType twoYZ = twoZ * Y;
378 Объявляет — RealType twoZZ = twoZ * Z;
379 Записывает в XOut значение TVector<RealType>((RealType)1 - (twoYY + twoZZ), twoXY + twoWZ, twoXZ - twoWY)
380 Записывает в YOut значение TVector<RealType>(twoXY - twoWZ, (RealType)1 - (twoXX + twoZZ), twoYZ + twoWX)
381 Записывает в ZOut значение TVector<RealType>(twoXZ + twoWY, twoYZ - twoWX, (RealType)1 - (twoXX + twoYY))
```

<a id="sym-1437614"></a>

## UE::Geometry::TQuaternion::Inverse

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 386 · function

```
TQuaternion<RealType> UE::Geometry::TQuaternion::Inverse() const
```

AST · строки 386–396

```
388 Объявляет — RealType norm = SquaredLength();
389 Если (norm > (RealType)0)
391   Объявляет — RealType invNorm = (RealType)1 / norm;
392   Возвращает TQuaternion<RealType>( -X * invNorm, -Y * invNorm, -Z * invNorm, W * invNorm)
395 Возвращает TQuaternion<RealType>::Zero()
```

<a id="sym-1437615"></a>

## UE::Geometry::TQuaternion::SetAxisAngleD

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 400 · function

```
void UE::Geometry::TQuaternion::SetAxisAngleD(const TVector<RealType> & Axis,RealType AngleDeg)
```

Передаёт управление SetAxisAngleR с аргументами Axis, TMathUtil<RealType>::DegToRad * AngleDeg. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает SetAxisAngleR(Axis, TMathUtil<RealType>::DegToRad * AngleDeg)
```

<a id="sym-1437616"></a>

## UE::Geometry::TQuaternion::SetAxisAngleR

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 406 · function

```
void UE::Geometry::TQuaternion::SetAxisAngleR(const TVector<RealType> & Axis,RealType AngleRad)
```

AST · строки 406–414

```
408 Объявляет — RealType halfAngle = (RealType)0.5 * AngleRad;
409 Объявляет — RealType sn = (RealType)sin(halfAngle);
410 Записывает в W значение (RealType)cos(halfAngle)
411 Записывает в X значение (sn * Axis.X)
412 Записывает в Y значение (sn * Axis.Y)
413 Записывает в Z значение (sn * Axis.Z)
```

<a id="sym-1437617"></a>

## UE::Geometry::TQuaternion::SetFromTo

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 420 · function

```
void UE::Geometry::TQuaternion::SetFromTo(const TVector<RealType> & From,const TVector<RealType> & To)
```

AST · строки 420–459

```
428 Объявляет — TVector<RealType> from = UE::Geometry::Normalized(From), to = UE::Geometry::Normalized(To);
429 Объявляет — TVector<RealType> bisector = UE::Geometry::Normalized(from + to, TMathUtil<RealType>::ZeroTolerance);
430 Записывает в W значение from.Dot(bisector)
431 Если (W != 0)
433   Объявляет — TVector<RealType> cross = from.Cross(bisector);
434   Записывает в X значение cross.X
435   Записывает в Y значение cross.Y
436   Записывает в Z значение cross.Z
438 Иначе
440   Объявляет — RealType invLength;
441   Если ( (RealType)fabs(from.X) >= (RealType)fabs(from.Y))
444     Записывает в invLength значение ((RealType)1 / (RealType)sqrt(from.X * from.X + from.Z * from.Z))
445     Записывает в X значение -from.Z * invLength
446     Записывает в Y значение 0
447     Записывает в Z значение +from.X * invLength
449   Иначе
452     Записывает в invLength значение ((RealType)1 / (RealType)sqrt(from.Y * from.Y + from.Z * from.Z))
453     Записывает в X значение 0
454     Записывает в Y значение +from.Z * invLength
455     Записывает в Z значение -from.Y * invLength
458 Вызывает Normalize()
```

<a id="sym-1437618"></a>

## UE::Geometry::TQuaternion::SetToSlerp

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 464 · function

```
void UE::Geometry::TQuaternion::SetToSlerp(TQuaternion<RealType> From,TQuaternion<RealType> To,RealType InterpT)
```

AST · строки 464–500

```
466 Вызывает From.Normalize()
467 Вызывает To.Normalize()
468 Объявляет — RealType cs = From.Dot(To);
473 Если (cs < (RealType)-0.99)
475   Записывает в From значение -From
478 Объявляет — RealType angle = TMathUtil<RealType>::ACos(cs);
479 Если (TMathUtil<RealType>::Abs(angle) >= TMathUtil<RealType>::ZeroTolerance)
481   Объявляет — RealType sn = TMathUtil<RealType>::Sin(angle);
482   Объявляет — RealType invSn = (RealType)1 / sn;
483   Объявляет — RealType tAngle = InterpT * angle;
484   Объявляет — RealType coeff0 = TMathUtil<RealType>::Sin(angle - tAngle) * invSn;
485   Объявляет — RealType coeff1 = TMathUtil<RealType>::Sin(tAngle) * invSn;
486   Записывает в X значение coeff0 * From.X + coeff1 * To.X
487   Записывает в Y значение coeff0 * From.Y + coeff1 * To.Y
488   Записывает в Z значение coeff0 * From.Z + coeff1 * To.Z
489   Записывает в W значение coeff0 * From.W + coeff1 * To.W
491 Иначе
493   Записывает в X значение From.X
494   Записывает в Y значение From.Y
495   Записывает в Z значение From.Z
496   Записывает в W значение From.W
499 Вызывает Normalize()
```

<a id="sym-1437619"></a>

## UE::Geometry::TQuaternion::SetFromRotationMatrix

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 505 · function

```
void UE::Geometry::TQuaternion::SetFromRotationMatrix(const TMatrix3<RealType> & RotationMatrix)
```

AST · строки 505–551

```
509 Объявляет — FIndex3i next(1, 2, 0);
511 Объявляет — RealType trace = RotationMatrix(0,0) + RotationMatrix(1,1) + RotationMatrix(2, 2);
512 Объявляет — RealType root;
514 Если (trace > 0)
517   Записывает в root значение (RealType)sqrt(trace + (RealType)1)
518   Записывает в W значение ((RealType)0.5) * root
519   Записывает в root значение ((RealType)0.5) / root
520   Записывает в X значение (RotationMatrix(2, 1) - RotationMatrix(1, 2)) * root
521   Записывает в Y значение (RotationMatrix(0, 2) - RotationMatrix(2, 0)) * root
522   Записывает в Z значение (RotationMatrix(1, 0) - RotationMatrix(0, 1)) * root
524 Иначе
527   Объявляет — int i = 0;
528   Если (RotationMatrix(1, 1) > RotationMatrix(0, 0))
530     Записывает в i значение 1
532   Если (RotationMatrix(2, 2) > RotationMatrix(i, i))
534     Записывает в i значение 2
536   Объявляет — int j = next[i];
537   Объявляет — int k = next[j];
539   Записывает в root значение (RealType)sqrt(RotationMatrix(i, i) - RotationMatrix(j, j) - RotationMatrix(k, k) + (RealType)1)
541   Объявляет — TVector<RealType> quat(X, Y, Z);
542   Записывает в quat[i] значение ((RealType)0.5) * root
543   Записывает в root значение ((RealType)0.5) / root
544   Записывает в W значение (RotationMatrix(k, j) - RotationMatrix(j, k)) * root
545   Записывает в quat[j] значение (RotationMatrix(j, i) + RotationMatrix(i, j)) * root
546   Записывает в quat[k] значение (RotationMatrix(k, i) + RotationMatrix(i, k)) * root
547   Записывает в X значение quat.X
547   Записывает в Y значение quat.Y
547   Записывает в Z значение quat.Z
550 Вызывает Normalize()
```

<a id="sym-1437620"></a>

## UE::Geometry::TQuaternion::ToRotationMatrix

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 557 · function

```
TMatrix3<RealType> UE::Geometry::TQuaternion::ToRotationMatrix() const
```

AST · строки 557–568

```
559 Объявляет — RealType twoX = 2 * X;
559 Объявляет — RealType twoY = 2 * Y;
559 Объявляет — RealType twoZ = 2 * Z;
560 Объявляет — RealType twoWX = twoX * W;
560 Объявляет — RealType twoWY = twoY * W;
560 Объявляет — RealType twoWZ = twoZ * W;
561 Объявляет — RealType twoXX = twoX * X;
561 Объявляет — RealType twoXY = twoY * X;
561 Объявляет — RealType twoXZ = twoZ * X;
562 Объявляет — RealType twoYY = twoY * Y;
562 Объявляет — RealType twoYZ = twoZ * Y;
562 Объявляет — RealType twoZZ = twoZ * Z;
563 Объявляет — TMatrix3<RealType> m = TMatrix3<RealType>::Zero();
564 Записывает в m.Row0 значение TVector<RealType>(1 - (twoYY + twoZZ), twoXY - twoWZ, twoXZ + twoWY)
565 Записывает в m.Row1 значение TVector<RealType>(twoXY + twoWZ, 1 - (twoXX + twoZZ), twoYZ - twoWX)
566 Записывает в m.Row2 значение TVector<RealType>(twoXZ - twoWY, twoYZ + twoWX, 1 - (twoXX + twoYY))
567 Возвращает m
```

<a id="sym-1437621"></a>

## UE::Geometry::TQuaternion::EpsilonEqual

Source/Runtime/GeometryCore/Public/Quaternion.h, строка 573 · function

```
bool UE::Geometry::TQuaternion::EpsilonEqual(const TQuaternion<RealType> & Other,RealType Tolerance) const
```

AST · строки 573–585

```
575 Возвращает ((RealType)fabs(X - Other.X) <= Tolerance && (RealType)fabs(Y - Other.Y) <= Tolerance && (RealType)fabs(Z - Other.Z) <= Tolerance && (RealType)fabs(W - Other.W) <= Tolerance) || ((RealType)fabs(X + Other.X) <= Tolerance && (RealType)fabs(Y + Other.Y) <= Tolerance && (RealType)fabs(Z + Other.Z) <= Tolerance && (RealType)fabs(W + Other.W) <= Tolerance)
```

<a id="sym-1437622"></a>

## UE::Geometry::TGaussian1::TGaussian1

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 25 · function

```
UE::Geometry::TGaussian1::TGaussian1(RealType SigmaIn=1.0)
```

AST · строки 25–25

```
25 Инициализирует — : Sigma(SigmaIn)
25 Пустое тело функции.
```

<a id="sym-1437623"></a>

## UE::Geometry::TGaussian1::Evaluate

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 27 · function

```
RealType UE::Geometry::TGaussian1::Evaluate(RealType X) const
```

AST · строки 27–31

```
29 Объявляет — RealType InvTwoSigmaSqr = 1.0 / (2.0 * Sigma * Sigma);
30 Возвращает TMathUtil<RealType>::InvPi * InvTwoSigmaSqr * TMathUtil<RealType>::Exp( -(X*X) * InvTwoSigmaSqr )
```

<a id="sym-1437624"></a>

## UE::Geometry::TGaussian1::EvaluateSqr

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 33 · function

```
RealType UE::Geometry::TGaussian1::EvaluateSqr(RealType XSquared) const
```

AST · строки 33–37

```
35 Объявляет — RealType InvTwoSigmaSqr = 1.0 / (2.0 * Sigma * Sigma);
36 Возвращает TMathUtil<RealType>::InvPi * InvTwoSigmaSqr * TMathUtil<RealType>::Exp(-XSquared * InvTwoSigmaSqr)
```

<a id="sym-1437625"></a>

## UE::Geometry::TGaussian1::EvaluateUnscaled

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 39 · function

```
RealType UE::Geometry::TGaussian1::EvaluateUnscaled(RealType X) const
```

AST · строки 39–43

```
41 Объявляет — RealType InvTwoSigmaSqr = 1.0 / (2.0 * Sigma * Sigma);
42 Возвращает TMathUtil<RealType>::Exp( -(X*X) * InvTwoSigmaSqr)
```

<a id="sym-1437626"></a>

## UE::Geometry::TGaussian1::EvaluateSqrUnscaled

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 45 · function

```
RealType UE::Geometry::TGaussian1::EvaluateSqrUnscaled(RealType XSquared) const
```

AST · строки 45–49

```
47 Объявляет — RealType InvTwoSigmaSqr = 1.0 / (2.0 * Sigma * Sigma);
48 Возвращает TMathUtil<RealType>::Exp(-XSquared * InvTwoSigmaSqr)
```

<a id="sym-1437627"></a>

## UE::Geometry::TDiscreteKernel2::EvaluateFromOffset

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 67 · function

```
RealType UE::Geometry::TDiscreteKernel2::EvaluateFromOffset(const FVector2i & Offset) const
```

AST · строки 67–72

```
69 Объявляет — int32 X = Offset.X + IntRadius;
70 Объявляет — int32 Y = Offset.Y + IntRadius;
71 Возвращает Kernel[Y * (2*IntRadius+1) + X]
```

<a id="sym-1437628"></a>

## UE::Geometry::TGaussian2::TGaussian2

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 90 · function

```
UE::Geometry::TGaussian2::TGaussian2(RealType SigmaIn=1.0)
```

AST · строки 90–90

```
90 Инициализирует — : Sigma(SigmaIn)
90 Пустое тело функции.
```

<a id="sym-1437629"></a>

## UE::Geometry::TGaussian2::Evaluate

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 92 · function

```
RealType UE::Geometry::TGaussian2::Evaluate(const UE::Math::TVector2<RealType> & XY) const
```

AST · строки 92–96

```
94 Объявляет — RealType InvTwoSigmaSqr = 1.0 / (2.0 * Sigma * Sigma);
95 Возвращает TMathUtil<RealType>::InvPi * InvTwoSigmaSqr * TMathUtil<RealType>::Exp( -XY.SquaredLength() * InvTwoSigmaSqr )
```

<a id="sym-1437630"></a>

## UE::Geometry::TGaussian2::EvaluateSqrUnscaled

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 98 · function

```
RealType UE::Geometry::TGaussian2::EvaluateSqrUnscaled(const UE::Math::TVector2<RealType> & XY) const
```

AST · строки 98–102

```
100 Объявляет — RealType InvTwoSigmaSqr = 1.0 / (2.0 * Sigma * Sigma);
101 Возвращает TMathUtil<RealType>::Exp(-XY.SquaredLength() * InvTwoSigmaSqr)
```

<a id="sym-1437631"></a>

## UE::Geometry::TGaussian2::MakeKernelFromWidth

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 105 · function

```
void UE::Geometry::TGaussian2::MakeKernelFromWidth(int32 IntRadius,RealType Sigma,TArray<RealType> & KernelOut,bool bNormalized=true)
```

AST · строки 105–135

```
107 Объявляет — TGaussian2<RealType> Gaussian(Sigma);
109 Объявляет — int32 KernelSize = (2 * IntRadius) + 1;
110 Объявляет — int32 N = KernelSize * KernelSize;
111 Вызывает KernelOut.SetNum(N)
113 Объявляет — RealType InvTwoSigmaSqr = (RealType)1 / ((RealType)2 * Sigma * Sigma);
114 Объявляет — RealType NormalizeFactor = (bNormalized) ? (RealType)1 : (TMathUtil<RealType>::InvPi * InvTwoSigmaSqr);
116 Объявляет — FVector2i CenterIdx(IntRadius, IntRadius);
117 Объявляет — RealType KernelSum = 0;
118 Цикл — for (int32 Y = 0; Y < KernelSize; ++Y)
120   Цикл — for (int32 X = 0; X < KernelSize; ++X)
122     Объявляет — FVector2i RelPos = FVector2i(X,Y) - CenterIdx;
123     Объявляет — RealType DistSqr = (RealType)RelPos.SquaredLength();
124     Записывает в KernelOut[Y*KernelSize + X] значение NormalizeFactor * TMathUtil<RealType>::Exp(-DistSqr * InvTwoSigmaSqr)
125     Обновляет KernelSum операцией += с KernelOut[Y*KernelSize + X]
128 Если (bNormalized)
130   Цикл — for (int32 k = 0; k < N; ++k)
132     Обновляет KernelOut[k] операцией /= с KernelSum
```

<a id="sym-1437632"></a>

## UE::Geometry::TGaussian2::MakeKernelFromRadius

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 138 · function

```
void UE::Geometry::TGaussian2::MakeKernelFromRadius(RealType Radius,TArray<RealType> & KernelOut,int32 & IntRadiusOut,bool bNormalized=true)
```

AST · строки 138–143

```
140 Записывает в IntRadiusOut значение (int32)TMathUtil<RealType>::Ceil(Radius)
141 Объявляет — RealType Sigma = Radius / (RealType)2;
142 Вызывает MakeKernelFromWidth(IntRadiusOut, Sigma, KernelOut, bNormalized)
```

<a id="sym-1437633"></a>

## UE::Geometry::TGaussian2::MakeKernelFromRadius

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 146 · function

```
void UE::Geometry::TGaussian2::MakeKernelFromRadius(RealType Radius,TDiscreteKernel2<RealType> & KernelOut,bool bNormalized=true)
```

AST · строки 146–151

```
148 Записывает в KernelOut.IntRadius значение (int32)TMathUtil<RealType>::Ceil(Radius)
149 Объявляет — RealType Sigma = Radius / (RealType)2;
150 Вызывает MakeKernelFromWidth(KernelOut.IntRadius, Sigma, KernelOut.Kernel, bNormalized)
```

<a id="sym-1437634"></a>

## UE::Geometry::TGaussian3::TGaussian3

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 171 · function

```
UE::Geometry::TGaussian3::TGaussian3(RealType SigmaIn=1.0)
```

AST · строки 171–171

```
171 Инициализирует — : Sigma(SigmaIn)
171 Пустое тело функции.
```

<a id="sym-1437635"></a>

## UE::Geometry::TGaussian3::Evaluate

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 173 · function

```
RealType UE::Geometry::TGaussian3::Evaluate(const TVector<RealType> & XYZ) const
```

AST · строки 173–177

```
175 Объявляет — RealType InvTwoSigmaSqr = 1.0 / (2.0 * Sigma * Sigma);
176 Возвращает TMathUtil<RealType>::InvPi * InvTwoSigmaSqr * TMathUtil<RealType>::Exp( -XYZ.SquaredLength() * InvTwoSigmaSqr )
```

<a id="sym-1437636"></a>

## UE::Geometry::TGaussian3::EvaluateSqrUnscaled

Source/Runtime/GeometryCore/Public/Sampling/Gaussians.h, строка 179 · function

```
RealType UE::Geometry::TGaussian3::EvaluateSqrUnscaled(const TVector<RealType> & XYZ) const
```

AST · строки 179–183

```
181 Объявляет — RealType InvTwoSigmaSqr = 1.0 / (2.0 * Sigma * Sigma);
182 Возвращает TMathUtil<RealType>::Exp(-XYZ.SquaredLength() * InvTwoSigmaSqr)
```

<a id="sym-1437637"></a>

## UE::Geometry::TGridSampler::TGridSampler

Source/Runtime/GeometryCore/Public/Sampling/GridSampler.h, строка 25 · function

```
UE::Geometry::TGridSampler::TGridSampler(int32 SizeIn)
```

AST · строки 25–29

```
26 Инициализирует — : Size(SizeIn)
28 Вызывает checkSlow(Size >= 1)
```

<a id="sym-1437638"></a>

## UE::Geometry::TGridSampler::Num

Source/Runtime/GeometryCore/Public/Sampling/GridSampler.h, строка 32 · function

```
int32 UE::Geometry::TGridSampler::Num() const
```

AST · строки 32–35

```
34 Возвращает Size * Size
```

<a id="sym-1437639"></a>

## UE::Geometry::TGridSampler::Sample

Source/Runtime/GeometryCore/Public/Sampling/GridSampler.h, строка 41 · function

```
UE::Math::TVector2<RealType> UE::Geometry::TGridSampler::Sample(int32 Index) const
```

AST · строки 41–47

```
43 Вызывает checkSlow(Index >= 0 && Index < Num())
44 Объявляет — RealType X = (static_cast<RealType>(Index % Size) + RealType{ 1 } / RealType{ 2 }) / static_cast<RealType>(Size);
45 Объявляет — RealType Y = (static_cast<RealType>(Index / Size) + RealType{ 1 } / RealType{ 2 }) / static_cast<RealType>(Size);
46 Возвращает UE::Math::TVector2<RealType>(X, Y)
```

<a id="sym-1437640"></a>

## UE::Geometry::TWeightedSamplingAliasTable::Init

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 34 · prototype

```
bool UE::Geometry::TWeightedSamplingAliasTable::Init(TConstArrayView<RealType> Weights,RealType SumOfValidWeights,bool bAllowInvalidWeights)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433837)

Комментарий исходника

```
Initialize sampling table

@param Weights The relative frequency that the element should be sampled -- e.g., for uniform mesh sampling, these may be triangle areas.
@param SumOfValidWeights Sum of all valid weights. Must not include negative (invalid) weights.
@param bAllowInvalidWeights If true, then negative weights can be used to indicate invalid IDs, which must never be sampled. Otherwise, all weights should be non-negative.
@return true if successfully created a valid sampling table, false otherwise (e.g., if there were no valid weights)
```

<a id="sym-1437641"></a>

## UE::Geometry::TWeightedSamplingAliasTable::TWeightedSamplingAliasTable

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 36 · prototype

```
UE::Geometry::TWeightedSamplingAliasTable::TWeightedSamplingAliasTable()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1437642"></a>

## UE::Geometry::TWeightedSamplingAliasTable::TWeightedSamplingAliasTable

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 37 · function

```
UE::Geometry::TWeightedSamplingAliasTable::TWeightedSamplingAliasTable(TConstArrayView<RealType> Weights,RealType SumOfValidWeights,bool bAllowInvalidWeights)
```

Передаёт управление Init с аргументами Weights, SumOfValidWeights, bAllowInvalidWeights. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Init(Weights, SumOfValidWeights, bAllowInvalidWeights)
```

<a id="sym-1437643"></a>

## UE::Geometry::TWeightedSamplingAliasTable::TWeightedSamplingAliasTable

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 41 · function

```
UE::Geometry::TWeightedSamplingAliasTable::TWeightedSamplingAliasTable(TConstArrayView<RealType> Weights)
```

AST · строки 41–55

```
43 Объявляет — bool bHasInvalidWeight = false;
44 Объявляет — RealType WtSum = (RealType)0;
45 Перебор — for (RealType Wt : Weights)
47   Если (Wt < 0)
49     Записывает в bHasInvalidWeight значение true
50     Переходит к следующей итерации — continue;
52   Обновляет WtSum операцией += с Wt
54 Вызывает Init(Weights, WtSum, bHasInvalidWeight)
```

<a id="sym-1437644"></a>

## UE::Geometry::TWeightedSamplingAliasTable::Num

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 57 · function

```
int32 UE::Geometry::TWeightedSamplingAliasTable::Num() const
```

Возвращает результат Probability.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Probability.Num()
```

<a id="sym-1437645"></a>

## UE::Geometry::TWeightedSamplingAliasTable::IsValid

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 62 · function

```
bool UE::Geometry::TWeightedSamplingAliasTable::IsValid() const
```

AST · строки 62–65

```
64 Возвращает !Probability.IsEmpty()
```

<a id="sym-1437646"></a>

## UE::Geometry::TWeightedSamplingAliasTable::Sample

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 68 · function

```
int32 UE::Geometry::TWeightedSamplingAliasTable::Sample(RealType UniformRandom1,RealType UniformRandom2) const
```

AST · строки 68–73

```
70 Вызывает checkSlow(IsValid() && UniformRandom1 < (RealType)1)
71 Объявляет — int32 Idx = FMath::TruncToInt32(UniformRandom1 * (RealType)Probability.Num());
72 Возвращает UniformRandom2 < Probability[Idx] ? Idx : Alias[Idx]
```

<a id="sym-1437647"></a>

## UE::Geometry::TMeshUniformSurfaceSampling::TMeshUniformSurfaceSampling

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 89 · prototype

```
UE::Geometry::TMeshUniformSurfaceSampling::TMeshUniformSurfaceSampling()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1437648"></a>

## UE::Geometry::TMeshUniformSurfaceSampling::TMeshUniformSurfaceSampling

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 90 · function

```
UE::Geometry::TMeshUniformSurfaceSampling::TMeshUniformSurfaceSampling(const TMeshType & Mesh)
```

Передаёт управление Init с аргументами Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Init(Mesh)
```

<a id="sym-1437649"></a>

## UE::Geometry::TMeshUniformSurfaceSampling::Init

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 96 · function

```
bool UE::Geometry::TMeshUniformSurfaceSampling::Init(const TMeshType & Mesh)
```

AST · строки 96–119

```
98 Объявляет — const int32 MaxTID = Mesh.MaxTriangleID();
99 Объявляет — TArray<RealType> Wts;
100 Объявляет — RealType WtSum = (RealType)0;
101 Объявляет — bool bHasInvalidWeights = false;
102 Цикл — for (int32 TID = 0; TID < MaxTID; ++TID)
104   Если (Mesh.IsTriangle(TID))
106     Объявляет — TVector<RealType> A, B, C;
107     Вызывает Mesh.GetTriVertices(TID, A, B, C)
108     Объявляет — RealType Area = (RealType)VectorUtil::Area(A, B, C);
109     Обновляет WtSum операцией += с Area
110     Вызывает Wts.Add(Area)
112   Иначе
114     Записывает в bHasInvalidWeights значение true
115     Вызывает Wts.Add(-1)
118 Возвращает AliasTable.Init(Wts, WtSum, bHasInvalidWeights)
```

<a id="sym-1437650"></a>

## UE::Geometry::TMeshUniformSurfaceSampling::IsValid

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 122 · function

```
bool UE::Geometry::TMeshUniformSurfaceSampling::IsValid() const
```

Возвращает результат AliasTable.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает AliasTable.IsValid()
```

<a id="sym-1437651"></a>

## UE::Geometry::TMeshUniformSurfaceSampling::DrawTriangleIDSample

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 134 · function

```
int32 UE::Geometry::TMeshUniformSurfaceSampling::DrawTriangleIDSample(RealType UniformRandom1,RealType UniformRandom2) const
```

Возвращает результат AliasTable.Sample с аргументами UniformRandom1, UniformRandom2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает AliasTable.Sample(UniformRandom1, UniformRandom2)
```

<a id="sym-1437652"></a>

## UE::Geometry::FMeshSurfacePointSampling::ComputePoissonSampling

Source/Runtime/GeometryCore/Public/Sampling/MeshSurfacePointSampling.h, строка 283 · prototype

```
void UE::Geometry::FMeshSurfacePointSampling::ComputePoissonSampling(const FDynamicMesh3 & Mesh,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433834)

Комментарий исходника

```
Compute an approximate Poisson sampling of the mesh, either uniform or non-uniform depending on the settings above.
The sampling will attempt to fully cover the mesh unless .MaxSamples is provided, in which case exactly
that many samples will be generated and they will be randomly distributed (so not at all Poisson...!)

By default the sampling will be uniform - all points will be spaced at least .SampleRadius*2, ie no "collisions"
between their bounding spheres.

If .MaxSampleRadius is larger than .SampleRadius, the sampling will be non-uniform, ie samples will be emitted
with radii within this range. By default a random uniform distribution of radii will be attempted, .SizeDistribution 
and related parameters can be used to make this distribution non-uniform. 
The spacing between points will always be greater than the sum of their two sample radii, so again no collisions. 
However the "density" of the sampling will vary depending on how well the algorithm can find gaps to fill.

If .bUseVertexWeights is defined and valid VertexWeights are provided, they will be used to modulate the sampling radii.
The .InterpretWeightMode setting controls how the weights are used to influence the sample radii.

The strategy used is to compute a much higher density sampling than needed (based on .SubSampleDensity),
then iteratively select from that point set and decimate it within the radius of selected samples. The implementation
also introduces various biases to increase performance. Generally increasing SubSampleDensity will result in 
more tightly-packed results, but at increasingly expensive computation time.
```

<a id="sym-1437653"></a>

## UE::Geometry::TNormalHistogram::TNormalHistogram

Source/Runtime/GeometryCore/Public/Sampling/NormalHistogram.h, строка 34 · function

```
UE::Geometry::TNormalHistogram::TNormalHistogram(int32 NumBins)
```

AST · строки 34–39

```
36 Записывает в Bins значение NumBins
37 Записывает в BinPoints значение TSphericalFibonacci<RealType>(NumBins)
38 Вызывает WeightedCounts.Init(0, BinPoints.Num())
```

<a id="sym-1437654"></a>

## UE::Geometry::TNormalHistogram::Count

Source/Runtime/GeometryCore/Public/Sampling/NormalHistogram.h, строка 45 · function

```
void UE::Geometry::TNormalHistogram::Count(const TVector<RealType> & Normal,RealType Weight=1)
```

AST · строки 45–49

```
47 Объявляет — int32 BinIndex = BinPoints.FindIndex(Normal);
48 Обновляет WeightedCounts[BinIndex] операцией += с Weight
```

<a id="sym-1437655"></a>

## UE::Geometry::TNormalHistogram::FindMaxNormal

Source/Runtime/GeometryCore/Public/Sampling/NormalHistogram.h, строка 54 · function

```
TVector<RealType> UE::Geometry::TNormalHistogram::FindMaxNormal() const
```

AST · строки 54–65

```
56 Объявляет — int MaxIndex = 0;
57 Цикл — for (int k = 1; k < Bins; ++k)
59   Если (WeightedCounts[k] > WeightedCounts[MaxIndex])
61     Записывает в MaxIndex значение k
64 Возвращает BinPoints[MaxIndex]
```

<a id="sym-1437656"></a>

## UE::Geometry::TNormalHistogram::WeightedSpreadMetric

Source/Runtime/GeometryCore/Public/Sampling/NormalHistogram.h, строка 71 · function

```
RealType UE::Geometry::TNormalHistogram::WeightedSpreadMetric() const
```

AST · строки 71–96

```
73 Объявляет — int32 NumOccupiedBins = 0;
74 Объявляет — RealType TotalWeightedCount = 0;
75 Цикл — for (int k = 0; k < Bins; ++k)
77   Если (WeightedCounts[k] > 0)
79     Обновляет TotalWeightedCount операцией += с WeightedCounts[k]
80     Операция — NumOccupiedBins++
84 Объявляет — RealType Metric = 0;
85 Цикл — for (int32 k = 0; k < Bins; ++k)
87   Если (WeightedCounts[k] > 0)
89     Объявляет — RealType MassFraction = WeightedCounts[k] / TotalWeightedCount;
90     Обновляет MassFraction операцией /= с (RealType)NumOccupiedBins
91     Обновляет Metric операцией += с MassFraction
95 Возвращает 1.0 / Metric
```

<a id="sym-1437657"></a>

## UE::Geometry::TSampleSetStatistics::Begin_FixedCount

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 53 · function

```
FFixedCountData UE::Geometry::TSampleSetStatistics::Begin_FixedCount(int64 CountIn)
```

AST · строки 53–64

```
55 Записывает в Count значение CountIn
56 Записывает в Range значение TInterval1<RealType>::Empty()
57 Записывает в Mean значение 0
58 Записывает в StandardDeviation значение 0
60 Объявляет — FFixedCountData Data;
61 Записывает в Data.CountDivide значение 1.0 / (RealType)Count
62 Записывает в Data.PassNum значение 0
63 Возвращает Data
```

<a id="sym-1437658"></a>

## UE::Geometry::TSampleSetStatistics::StartSecondPass_FixedCount

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 66 · function

```
void UE::Geometry::TSampleSetStatistics::StartSecondPass_FixedCount(FFixedCountData & DataInOut)
```

AST · строки 66–71

```
68 Записывает в StandardDeviation значение 0
69 Записывает в DataInOut.CountDivide значение 1.0 / (RealType)(Count - 1)
70 Записывает в DataInOut.PassNum значение 1
```

<a id="sym-1437659"></a>

## UE::Geometry::TSampleSetStatistics::CompleteSecondPass_FixedCount

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 73 · function

```
void UE::Geometry::TSampleSetStatistics::CompleteSecondPass_FixedCount(FFixedCountData & DataInOut)
```

AST · строки 73–76

```
75 Записывает в StandardDeviation значение TMathUtil<RealType>::Sqrt(StandardDeviation)
```

<a id="sym-1437660"></a>

## UE::Geometry::TSampleSetStatistics::AccumulateValue_FixedCount

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 78 · function

```
void UE::Geometry::TSampleSetStatistics::AccumulateValue_FixedCount(const RealType Value,FFixedCountData & DataInOut)
```

AST · строки 78–89

```
80 Если (DataInOut.PassNum == 0)
82   Вызывает Range.Contain(Value)
83   Обновляет Mean операцией += с Value * DataInOut.CountDivide
85 Иначе
87   Обновляет StandardDeviation операцией += с (Value - Mean) * (Value - Mean) * DataInOut.CountDivide
```

<a id="sym-1437661"></a>

## UE::Geometry::TSampleSetStatisticBuilder::TSampleSetStatisticBuilder

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 109 · function

```
UE::Geometry::TSampleSetStatisticBuilder::TSampleSetStatisticBuilder(int32 NumStatisticsIn=1)
```

AST · строки 109–114

```
111 Записывает в NumStatistics значение NumStatisticsIn
112 Вызывает Statistics.Init(TSampleSetStatistics<RealType>(), NumStatistics)
113 Вызывает FixedCountBuildData.SetNum(NumStatistics)
```

<a id="sym-1437662"></a>

## UE::Geometry::TSampleSetStatisticBuilder::operator []

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 116 · function

```
const TSampleSetStatistics<RealType> & UE::Geometry::TSampleSetStatisticBuilder::operator [](int32 Index) const
```

Возвращает результат индексирования Statistics значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Statistics.

Границы Ctags · строки 116–116

```
116 Возвращает Statistics[Index]
```

<a id="sym-1437663"></a>

## UE::Geometry::TSampleSetStatisticBuilder::Begin_FixedCount

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 118 · function

```
void UE::Geometry::TSampleSetStatisticBuilder::Begin_FixedCount(int64 Count)
```

AST · строки 118–124

```
120 Цикл — for (int32 j = 0; j < NumStatistics; ++j)
122   Записывает в FixedCountBuildData[j] значение Statistics[j].Begin_FixedCount(Count)
```

<a id="sym-1437664"></a>

## UE::Geometry::TSampleSetStatisticBuilder::StartSecondPass_FixedCount

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 126 · function

```
void UE::Geometry::TSampleSetStatisticBuilder::StartSecondPass_FixedCount()
```

AST · строки 126–132

```
128 Цикл — for (int32 j = 0; j < NumStatistics; ++j)
130   Вызывает Statistics[j].StartSecondPass_FixedCount(FixedCountBuildData[j])
```

<a id="sym-1437665"></a>

## UE::Geometry::TSampleSetStatisticBuilder::CompleteSecondPass_FixedCount

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 134 · function

```
void UE::Geometry::TSampleSetStatisticBuilder::CompleteSecondPass_FixedCount()
```

AST · строки 134–140

```
136 Цикл — for (int32 j = 0; j < NumStatistics; ++j)
138   Вызывает Statistics[j].CompleteSecondPass_FixedCount(FixedCountBuildData[j])
```

<a id="sym-1437666"></a>

## UE::Geometry::TSampleSetStatisticBuilder::AccumulateValue_FixedCount

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 142 · function

```
void UE::Geometry::TSampleSetStatisticBuilder::AccumulateValue_FixedCount(int32 StatisticIndex,const RealType Value)
```

AST · строки 142–145

```
144 Вызывает Statistics[StatisticIndex].AccumulateValue_FixedCount(Value, FixedCountBuildData[StatisticIndex])
```

<a id="sym-1437667"></a>

## UE::Geometry::TSampleSetStatisticBuilder::ComputeMultiPass

Source/Runtime/GeometryCore/Public/Sampling/SampleSetStatistics.h, строка 149 · function

```
void UE::Geometry::TSampleSetStatisticBuilder::ComputeMultiPass(int64 Count,const EnumerableType & MultiEnumerableType)
```

AST · строки 149–163

```
151 Вызывает check(NumStatistics == 1)
152 Вызывает Begin_FixedCount(Count)
153 Перебор — for (RealType Value : MultiEnumerableType)
155   Вызывает Statistics[0].AccumulateValue_FixedCount(Value, FixedCountBuildData[0])
157 Вызывает StartSecondPass_FixedCount()
158 Перебор — for (RealType Value : MultiEnumerableType)
160   Вызывает Statistics[0].AccumulateValue_FixedCount(Value, FixedCountBuildData[0])
162 Вызывает CompleteSecondPass_FixedCount()
```

<a id="sym-1437668"></a>

## UE::Geometry::TSphericalFibonacci::TSphericalFibonacci

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 31 · function

```
UE::Geometry::TSphericalFibonacci::TSphericalFibonacci(int32 NumPoints=64)
```

AST · строки 31–34

```
32 Инициализирует — : N(NumPoints)
33 Пустое тело функции.
```

<a id="sym-1437669"></a>

## UE::Geometry::TSphericalFibonacci::Num

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 36 · function

```
int32 UE::Geometry::TSphericalFibonacci::Num() const
```

AST · строки 36–39

```
38 Возвращает N
```

<a id="sym-1437670"></a>

## UE::Geometry::TSphericalFibonacci::Point

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 45 · function

```
TVector<RealType> UE::Geometry::TSphericalFibonacci::Point(int32 Index) const
```

AST · строки 45–59

```
47 Объявляет — constexpr RealType PHI = static_cast<RealType>(UE_DOUBLE_GOLDEN_RATIO);
49 Вызывает checkSlow(Index >= 0 && Index < N)
50 Объявляет — RealType div = (RealType)Index / PHI;
51 Объявляет — RealType phi = TMathUtil<RealType>::TwoPi * (div - TMathUtil<RealType>::Floor(div));
52 Объявляет — RealType cos_phi = TMathUtil<RealType>::Cos(phi), sin_phi = TMathUtil<RealType>::Sin(phi);
54 Объявляет — RealType z = 1.0 - (2.0 * (RealType)Index + 1.0) / (RealType)N;
55 Объявляет — RealType theta = TMathUtil<RealType>::ACos(z);
56 Объявляет — RealType sin_theta = TMathUtil<RealType>::Sin(theta);
58 Возвращает TVector<RealType>(cos_phi * sin_theta, sin_phi * sin_theta, z)
```

<a id="sym-1437671"></a>

## UE::Geometry::TSphericalFibonacci::operator []

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 66 · function

```
TVector<RealType> UE::Geometry::TSphericalFibonacci::operator [](int32 Index) const
```

Возвращает результат Point с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает Point(Index)
```

<a id="sym-1437672"></a>

## UE::Geometry::TSphericalFibonacci::FindIndex

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 75 · function

```
int32 UE::Geometry::TSphericalFibonacci::FindIndex(const TVector<RealType> & P)
```

AST · строки 75–122

```
77 Объявляет — constexpr RealType PHI = static_cast<RealType>(UE_DOUBLE_GOLDEN_RATIO);
79 Объявляет — RealType phi = TMathUtil<RealType>::Min(TMathUtil<RealType>::Atan2(P.Y, P.X), TMathUtil<RealType>::Pi);
80 Объявляет — RealType cosTheta = P.Z;
81 Объявляет — RealType k = TMathUtil<RealType>::Max(2.0, TMathUtil<RealType>::Floor( TMathUtil<RealType>::Log(N * TMathUtil<RealType>::Pi * TMathUtil<RealType>::Sqrt(5.0) * (1.0 - cosTheta * cosTheta)) / TMathUtil<RealType>::Log(PHI * PHI)));
83 Объявляет — RealType Fk = TMathUtil<RealType>::Pow(PHI, k) / TMathUtil<RealType>::Sqrt(5.0);
85 Объявляет — RealType F0 = TMathUtil<RealType>::Round(Fk);
86 Объявляет — RealType F1 = TMathUtil<RealType>::Round(Fk * PHI);
88 Объявляет — TMatrix2<RealType> B( 2.0 * TMathUtil<RealType>::Pi * MultiplyAddFrac(F0 + 1.0, PHI - 1.0) - 2.0 * TMathUtil<RealType>::Pi * (PHI - 1), 2.0 * TMathUtil<RealType>::Pi * MultiplyAddFrac(F1 + 1.0, PHI - 1.0) - 2.0 * TMathUtil<RealType>::Pi * (PHI - 1), -2.0 * F0 / N, -2.0 * F1 / N);
92 Объявляет — TMatrix2<RealType> invB = B.Inverse();
95 Объявляет — TVector2<RealType> c(phi, cosTheta - (1.0 - 1.0/N));
96 Записывает в c значение invB * c
97 Записывает в c.X значение TMathUtil<RealType>::Floor(c.X)
97 Записывает в c.Y значение TMathUtil<RealType>::Floor(c.Y)
99 Объявляет — RealType d = TMathUtil<RealType>::MaxReal, j = 0;
100 Цикл — for (int32 s = 0; s < 4; ++s)
102   Объявляет — TVector2<RealType> cosTheta_second((RealType)(s % 2) + c.X, (RealType)(s / 2) + c.Y);
103   Записывает в cosTheta значение B.Row1.Dot(cosTheta_second) + (1.0 - 1.0 / N)
104   Записывает в cosTheta значение TMathUtil<RealType>::Clamp(cosTheta, -1.0, +1.0) * 2.0 - cosTheta
105   Объявляет — RealType i = TMathUtil<RealType>::Floor(N * 0.5 - cosTheta * N * 0.5);
106   Записывает в phi значение 2.0 * TMathUtil<RealType>::Pi * MultiplyAddFrac(i, PHI - 1)
107   Записывает в cosTheta значение 1.0 - (2.0 * i + 1.0) * (1.0 / N)
108   Объявляет — RealType sinTheta = TMathUtil<RealType>::Sqrt(1.0 - cosTheta * cosTheta);
109   Объявляет — TVector<RealType> q( TMathUtil<RealType>::Cos(phi) * sinTheta, TMathUtil<RealType>::Sin(phi) * sinTheta, cosTheta );
113   Объявляет — RealType SquaredDistance = DistanceSquared(q, P);
114   Если (SquaredDistance < d)
116     Записывает в d значение SquaredDistance
117     Записывает в j значение i
121 Возвращает (int32)j
```

<a id="sym-1437673"></a>

## UE::Geometry::TSphericalFibonacci::MultiplyAddFrac

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 130 · function

```
RealType UE::Geometry::TSphericalFibonacci::MultiplyAddFrac(RealType a,RealType b)
```

AST · строки 130–133

```
132 Возвращает a * b + -TMathUtil<RealType>::Floor(a * b)
```

<a id="sym-1437674"></a>

## UE::Geometry::TFibonacciLattice::TFibonacciLattice

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 159 · function

```
UE::Geometry::TFibonacciLattice::TFibonacciLattice(int32 NumPoints=64,EType InType=EType::Square)
```

AST · строки 159–162

```
160 Инициализирует — : N(NumPoints), Type(InType)
161 Пустое тело функции.
```

<a id="sym-1437675"></a>

## UE::Geometry::TFibonacciLattice::Num

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 164 · function

```
int32 UE::Geometry::TFibonacciLattice::Num() const
```

AST · строки 164–167

```
166 Возвращает N
```

<a id="sym-1437676"></a>

## UE::Geometry::TFibonacciLattice::Point

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 173 · function

```
TVector2<RealType> UE::Geometry::TFibonacciLattice::Point(int32 Index) const
```

AST · строки 173–200

```
175 Объявляет — constexpr RealType PHI = static_cast<RealType>(UE_DOUBLE_GOLDEN_RATIO);
176 Вызывает checkSlow(Index >= 0 && Index < N)
180 Объявляет — const int32 Idx = Index + 1;
181 Объявляет — const int32 NumPts = N + 1;
185 Объявляет — RealType Div = (RealType)Idx / PHI;
186 Объявляет — RealType X = (Div - TMathUtil<RealType>::Floor(Div));
187 Объявляет — RealType Y = (RealType)Idx / (RealType)NumPts;
189 Если (Type == EType::Disc)
194   Объявляет — RealType Theta = TMathUtil<RealType>::TwoPi * X;
195   Объявляет — RealType R = TMathUtil<RealType>::Sqrt(Y);
196   Записывает в X значение R * TMathUtil<RealType>::Cos(Theta)
197   Записывает в Y значение R * TMathUtil<RealType>::Sin(Theta)
199 Возвращает TVector2<RealType>(X,Y)
```

<a id="sym-1437677"></a>

## UE::Geometry::TFibonacciLattice::operator []

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 206 · function

```
TVector2<RealType> UE::Geometry::TFibonacciLattice::operator [](int32 Index) const
```

Возвращает результат Point с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает Point(Index)
```

<a id="sym-1437678"></a>

## UE::Geometry::THemisphericalFibonacci::THemisphericalFibonacci

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 233 · function

```
UE::Geometry::THemisphericalFibonacci::THemisphericalFibonacci(int32 NumPoints=64,EDistribution Dist=EDistribution::Uniform)
```

AST · строки 233–236

```
234 Инициализирует — : N(NumPoints), Distribution(Dist)
235 Пустое тело функции.
```

<a id="sym-1437679"></a>

## UE::Geometry::THemisphericalFibonacci::Num

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 238 · function

```
int32 UE::Geometry::THemisphericalFibonacci::Num() const
```

AST · строки 238–241

```
240 Возвращает N
```

<a id="sym-1437680"></a>

## UE::Geometry::THemisphericalFibonacci::Point

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 247 · function

```
TVector<RealType> UE::Geometry::THemisphericalFibonacci::Point(int32 Index) const
```

AST · строки 247–279

```
249 Вызывает checkSlow(Index >= 0 && Index < N)
251 Объявляет — TVector<RealType> Point = {};
252 Выбор ветви — switch (Distribution)
254   Ветка EDistribution::Uniform
256     Объявляет — TSphericalFibonacci<RealType> Points(2 * N);
257     Записывает в Point значение Points[Index]
258     Выходит из ближайшего цикла или switch — break;
260   Ветка EDistribution::Cosine
262     Объявляет — TFibonacciLattice<RealType> Points(N, TFibonacciLattice<RealType>::EType::Disc);
263     Объявляет — const TVector2<RealType> Pt = Points[Index];
273     Объявляет — RealType Z = TMathUtil<RealType>::Sqrt(TMathUtil<RealType>::Max(0.0, 1.0 - Pt.X * Pt.X - Pt.Y * Pt.Y));
274     Записывает в Point значение TVector<RealType>(Pt.X, Pt.Y, Z)
275     Выходит из ближайшего цикла или switch — break;
278 Возвращает Point
```

<a id="sym-1437681"></a>

## UE::Geometry::THemisphericalFibonacci::operator []

Source/Runtime/GeometryCore/Public/Sampling/SphericalFibonacci.h, строка 285 · function

```
TVector<RealType> UE::Geometry::THemisphericalFibonacci::operator [](int32 Index) const
```

Возвращает результат Point с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает Point(Index)
```

<a id="sym-1437682"></a>

## UE::Geometry::TVectorSetAnalysis3::Initialize

Source/Runtime/GeometryCore/Public/Sampling/VectorSetAnalysis.h, строка 46 · function

```
void UE::Geometry::TVectorSetAnalysis3::Initialize(EnumerableIDType EnumerableIDs,TFunctionRef<TVector<RealType> (int32)> GetVectorFunc,int32 NumVectorsHint=0,bool bIsNormalizedHint=false)
```

AST · строки 46–57

```
48 Вызывает Vectors.Reserve(NumVectorsHint)
49 Вызывает VectorIDs.Reserve(NumVectorsHint)
50 Перебор — for (int32 ID : EnumerableIDs)
52   Вызывает VectorIDs.Add(ID)
53   Вызывает Vectors.Add(GetVectorFunc(ID))
56 Записывает в bNormalized значение bIsNormalizedHint
```

<a id="sym-1437683"></a>

## UE::Geometry::TVectorSetAnalysis3::NumVectors

Source/Runtime/GeometryCore/Public/Sampling/VectorSetAnalysis.h, строка 60 · function

```
int32 UE::Geometry::TVectorSetAnalysis3::NumVectors() const
```

Возвращает результат Vectors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает Vectors.Num()
```

<a id="sym-1437684"></a>

## UE::Geometry::TVectorSetAnalysis3::NumClusters

Source/Runtime/GeometryCore/Public/Sampling/VectorSetAnalysis.h, строка 63 · function

```
int32 UE::Geometry::TVectorSetAnalysis3::NumClusters() const
```

Возвращает результат ClusterVectors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает ClusterVectors.Num()
```

<a id="sym-1437685"></a>

## UE::Geometry::TVectorSetAnalysis3::GreedyClusterVectors

Source/Runtime/GeometryCore/Public/Sampling/VectorSetAnalysis.h, строка 71 · function

```
void UE::Geometry::TVectorSetAnalysis3::GreedyClusterVectors(RealType AngleToleranceDeg)
```

AST · строки 71–103

```
73 Вызывает check(bNormalized)
75 Объявляет — RealType DotTolerance = TMathUtil<RealType>::Cos(AngleToleranceDeg * TMathUtil<RealType>::DegToRad);
77 Объявляет — int32 N = NumVectors(), M = 0;
78 Вызывает VectorToClusterMap.SetNum(N)
79 Цикл — for (int32 k = 0; k < N; ++k)
81   Объявляет — bool bFound = false;
82   Если (M > 0)
85     Цикл — for (int32 j = 0; j < M && !bFound; ++j)
87       Если (Vectors[k].Dot(ClusterVectors[j]) > DotTolerance)
89         Записывает в VectorToClusterMap[k] значение j
90         Записывает в bFound значение true
96   Если (!bFound)
98     Вызывает ClusterVectors.Add(Vectors[k])
99     Записывает в VectorToClusterMap[k] значение k
100     Операция — M++
```

<a id="sym-1437686"></a>

## UE::Geometry::TSegment2::TSegment2

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 32 · prototype

```
UE::Geometry::TSegment2::TSegment2()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1437687"></a>

## UE::Geometry::TSegment2::TSegment2

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 37 · function

```
UE::Geometry::TSegment2::TSegment2(const TVector2<T> & Point0,const TVector2<T> & Point1)
```

AST · строки 37–43

```
40 Записывает в Center значение T(.5) * (Point0 + Point1)
41 Записывает в Direction значение Point1 - Point0
42 Записывает в Extent значение T(.5) * Normalize(Direction)
```

<a id="sym-1437688"></a>

## UE::Geometry::TSegment2::TSegment2

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 48 · function

```
UE::Geometry::TSegment2::TSegment2(const TVector2<T> & CenterIn,const TVector2<T> & DirectionIn,T ExtentIn)
```

AST · строки 48–53

```
50 Записывает в Center значение CenterIn
51 Записывает в Direction значение DirectionIn
52 Записывает в Extent значение ExtentIn
```

<a id="sym-1437689"></a>

## UE::Geometry::TSegment2::SetStartPoint

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 58 · function

```
void UE::Geometry::TSegment2::SetStartPoint(const TVector2<T> & Point)
```

AST · строки 58–61

```
60 Вызывает update_from_endpoints(Point, EndPoint())
```

<a id="sym-1437690"></a>

## UE::Geometry::TSegment2::SetEndPoint

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 64 · function

```
void UE::Geometry::TSegment2::SetEndPoint(const TVector2<T> & Point)
```

AST · строки 64–67

```
66 Вызывает update_from_endpoints(StartPoint(), Point)
```

<a id="sym-1437691"></a>

## UE::Geometry::TSegment2::Reverse

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 70 · function

```
void UE::Geometry::TSegment2::Reverse()
```

AST · строки 70–73

```
72 Вызывает update_from_endpoints(EndPoint(), StartPoint())
```

<a id="sym-1437692"></a>

## UE::Geometry::TSegment2::StartPoint

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 79 · function

```
TVector2<T> UE::Geometry::TSegment2::StartPoint() const
```

AST · строки 79–82

```
81 Возвращает Center - Extent * Direction
```

<a id="sym-1437693"></a>

## UE::Geometry::TSegment2::EndPoint

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 85 · function

```
TVector2<T> UE::Geometry::TSegment2::EndPoint() const
```

AST · строки 85–88

```
87 Возвращает Center + Extent * Direction
```

<a id="sym-1437694"></a>

## UE::Geometry::TSegment2::Length

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 92 · function

```
T UE::Geometry::TSegment2::Length() const
```

AST · строки 92–95

```
94 Возвращает (T)2 * Extent
```

<a id="sym-1437695"></a>

## UE::Geometry::TSegment2::GetPointFromIndex

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 98 · function

```
TVector2<T> UE::Geometry::TSegment2::GetPointFromIndex(int i) const
```

AST · строки 98–101

```
100 Возвращает (i == 0) ? (Center - Extent * Direction) : (Center + Extent * Direction)
```

<a id="sym-1437696"></a>

## UE::Geometry::TSegment2::PointAt

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 106 · function

```
TVector2<T> UE::Geometry::TSegment2::PointAt(T DistanceParameter) const
```

AST · строки 106–109

```
108 Возвращает Center + DistanceParameter * Direction
```

<a id="sym-1437697"></a>

## UE::Geometry::TSegment2::PointBetween

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 115 · function

```
TVector2<T> UE::Geometry::TSegment2::PointBetween(T UnitParameter) const
```

AST · строки 115–118

```
117 Возвращает Center + ((T)2 * UnitParameter - (T)1) * Extent * Direction
```

<a id="sym-1437698"></a>

## UE::Geometry::TSegment2::ConvertToUnitRange

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 124 · function

```
T UE::Geometry::TSegment2::ConvertToUnitRange(T DistanceParameter) const
```

AST · строки 124–127

```
126 Возвращает T(0.5) * (T(1) + DistanceParameter / Extent)
```

<a id="sym-1437699"></a>

## UE::Geometry::TSegment2::DistanceSquared

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 132 · function

```
T UE::Geometry::TSegment2::DistanceSquared(const TVector2<T> & Point) const
```

AST · строки 132–136

```
134 Объявляет — T DistParameter;
135 Возвращает DistanceSquared(Point, DistParameter)
```

<a id="sym-1437700"></a>

## UE::Geometry::TSegment2::DistanceSquared

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 145 · function

```
T UE::Geometry::TSegment2::DistanceSquared(const TVector2<T> & Point,T & DistParameterOut) const
```

AST · строки 145–160

```
147 Записывает в DistParameterOut значение (Point - Center).Dot(Direction)
148 Если (DistParameterOut >= Extent)
150   Записывает в DistParameterOut значение Extent
151   Возвращает UE::Geometry::DistanceSquared(Point, EndPoint())
153 Иначе
153   Если (DistParameterOut <= -Extent)
155     Записывает в DistParameterOut значение -Extent
156     Возвращает UE::Geometry::DistanceSquared(Point, StartPoint())
158 Объявляет — TVector2<T> ProjectedPt = Center + DistParameterOut * Direction;
159 Возвращает UE::Geometry::DistanceSquared(ProjectedPt, Point)
```

<a id="sym-1437701"></a>

## UE::Geometry::TSegment2::NearestPoint

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 166 · function

```
TVector2<T> UE::Geometry::TSegment2::NearestPoint(const TVector2<T> & QueryPoint) const
```

AST · строки 166–178

```
168 Объявляет — T t = (QueryPoint - Center).Dot(Direction);
169 Если (t >= Extent)
171   Возвращает EndPoint()
173 Если (t <= -Extent)
175   Возвращает StartPoint()
177 Возвращает Center + t * Direction
```

<a id="sym-1437702"></a>

## UE::Geometry::TSegment2::Project

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 184 · function

```
T UE::Geometry::TSegment2::Project(const TVector2<T> & QueryPoint) const
```

AST · строки 184–187

```
186 Возвращает (QueryPoint - Center).Dot(Direction)
```

<a id="sym-1437703"></a>

## UE::Geometry::TSegment2::ProjectUnitRange

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 193 · function

```
T UE::Geometry::TSegment2::ProjectUnitRange(const TVector2<T> & QueryPoint) const
```

AST · строки 193–198

```
195 Объявляет — T ProjT = (QueryPoint - Center).Dot(Direction);
196 Объявляет — T Alpha = ((ProjT / Extent) + (T)1) * (T)0.5;
197 Возвращает TMathUtil<T>::Clamp(Alpha, (T)0, (T)1)
```

<a id="sym-1437704"></a>

## UE::Geometry::TSegment2::GetSide

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 206 · function

```
int UE::Geometry::TSegment2::GetSide(const TVector2<T> & QueryPoint,T Tolerance=0)
```

AST · строки 206–214

```
208 Объявляет — TVector2<T> StartPt = Center - Extent * Direction;
209 Объявляет — TVector2<T> AQ = QueryPoint - StartPt;
212 Объявляет — double Dist = DotPerp(AQ, Direction);
213 Возвращает (Dist > Tolerance ? -1 : (Dist < -Tolerance ? 1 : 0))
```

<a id="sym-1437705"></a>

## UE::Geometry::TSegment2::WhichSide

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 224 · function

```
int UE::Geometry::TSegment2::WhichSide(const TVector2<T> & QueryPoint,T Tolerance=0)
```

AST · строки 224–231

```
227 Объявляет — TVector2<T> EndPt = Center + Extent * Direction;
228 Объявляет — TVector2<T> StartPt = Center - Extent * Direction;
229 Объявляет — T det = -Orient(EndPt, StartPt, QueryPoint);
230 Возвращает (det > Tolerance ? +1 : (det < -Tolerance ? -1 : 0))
```

<a id="sym-1437706"></a>

## UE::Geometry::TSegment2::Intersects

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 241 · function

```
bool UE::Geometry::TSegment2::Intersects(const TSegment2<T> & OtherSegment,T DotThresh=TMathUtil<T>::Epsilon,T IntervalThresh=0) const
```

AST · строки 241–302

```
246 Объявляет — bool bIsPoint = Extent == 0;
247 Объявляет — bool bIsPointOther = OtherSegment.Extent == 0;
248 Объявляет — int IsPointCount = (int)bIsPoint + (int)bIsPointOther;
249 Если (IsPointCount == 2)
251   Возвращает UE::Geometry::DistanceSquared(Center, OtherSegment.Center) <= IntervalThresh * IntervalThresh
253 Иначе
253   Если (IsPointCount == 1)
255     Объявляет — T DistSq;
256     Если (bIsPoint)
258       Записывает в DistSq значение OtherSegment.DistanceSquared(Center)
260     Иначе
262       Записывает в DistSq значение DistanceSquared(OtherSegment.Center)
264     Возвращает DistSq <= IntervalThresh * IntervalThresh
267 Объявляет — TVector2<T> diff = OtherSegment.Center - Center;
268 Объявляет — T D0DotPerpD1 = DotPerp(Direction, OtherSegment.Direction);
269 Если (TMathUtil<T>::Abs(D0DotPerpD1) > DotThresh)
271   Объявляет — T invD0DotPerpD1 = ((T)1) / D0DotPerpD1;
272   Объявляет — T diffDotPerpD0 = DotPerp(diff, Direction);
273   Объявляет — T diffDotPerpD1 = DotPerp(diff, OtherSegment.Direction);
274   Объявляет — T s = diffDotPerpD1 * invD0DotPerpD1;
275   Объявляет — T s2 = diffDotPerpD0 * invD0DotPerpD1;
276   Возвращает TMathUtil<T>::Abs(s) <= (Extent + IntervalThresh) && TMathUtil<T>::Abs(s2) <= (OtherSegment.Extent + IntervalThresh)
281 Вызывает Normalize(diff)
282 Объявляет — T diffNDotPerpD1 = DotPerp(diff, OtherSegment.Direction);
283 Если (TMathUtil<T>::Abs(diffNDotPerpD1) <= DotThresh)
286   Записывает в diff значение OtherSegment.Center - Center
287   Объявляет — T t1 = Direction.Dot(diff);
290   Объявляет — T tmin = t1 - OtherSegment.Extent;
291   Объявляет — T tmax = t1 + OtherSegment.Extent;
292   Объявляет — TInterval1<T> extents(-Extent, Extent);
293   Если (extents.Overlaps(TInterval1<T>(tmin, tmax)))
295     Возвращает true
297   Возвращает false
301 Возвращает false
```

<a id="sym-1437707"></a>

## UE::Geometry::TSegment2::FastDistanceSquared

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 314 · function

```
T UE::Geometry::TSegment2::FastDistanceSquared(const TVector2<T> & StartPt,const TVector2<T> & EndPt,const TVector2<T> & QueryPt,T Tolerance=TMathUtil<T>::Epsilon)
```

AST · строки 314–338

```
316 Объявляет — T vx = EndPt.X - StartPt.X, vy = EndPt.Y - StartPt.Y;
317 Объявляет — T len2 = vx * vx + vy * vy;
318 Объявляет — T dx = QueryPt.X - StartPt.X, dy = QueryPt.Y - StartPt.Y;
320 Если (len2 < Tolerance)
322   Возвращает dx * dx + dy * dy
324 Объявляет — T t = (dx*vx + dy * vy);
325 Если (t <= 0)
327   Возвращает dx * dx + dy * dy
329 Иначе
329   Если (t >= len2)
331     Записывает в dx значение QueryPt.X - EndPt.X
332     Записывает в dy значение QueryPt.Y - EndPt.Y
333     Возвращает dx * dx + dy * dy
335 Записывает в dx значение QueryPt.X - (StartPt.X + ((t * vx) / len2))
336 Записывает в dy значение QueryPt.Y - (StartPt.Y + ((t * vy) / len2))
337 Возвращает dx * dx + dy * dy
```

<a id="sym-1437708"></a>

## UE::Geometry::TSegment2::GetSide

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 349 · function

```
int UE::Geometry::TSegment2::GetSide(const TVector2<T> & StartPt,const TVector2<T> & EndPt,const TVector2<T> & QueryPt,T Tolerance=(T)0)
```

AST · строки 349–373

```
351 Объявляет — TVector2<T> AB = EndPt - StartPt;
352 Объявляет — T DotPerpResult = DotPerp(QueryPt - StartPt, AB);
353 Если (Tolerance == 0)
355   Возвращает (DotPerpResult > 0 ? -1 : (DotPerpResult < 0 ? 1 : 0))
360 Объявляет — T LengthSquared = AB.SizeSquared();
361 Если (LengthSquared == 0)
368   Возвращает 0
370 Объявляет — T ToleranceToUse = Tolerance * FMath::Sqrt(LengthSquared);
372 Возвращает (DotPerpResult > ToleranceToUse ? -1 : (DotPerpResult < -ToleranceToUse ? 1 : 0))
```

<a id="sym-1437709"></a>

## UE::Geometry::TSegment2::WhichSide

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 385 · function

```
int UE::Geometry::TSegment2::WhichSide(const TVector2<T> & StartPt,const TVector2<T> & EndPt,const TVector2<T> & QueryPt,T Tolerance=(T)0)
```

AST · строки 385–389

```
387 Объявляет — T det = -Orient(StartPt, EndPt, QueryPt);
388 Возвращает (det > Tolerance ? +1 : (det < -Tolerance ? -1 : 0))
```

<a id="sym-1437710"></a>

## UE::Geometry::TSegment2::IsOnSegment

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 394 · function

```
bool UE::Geometry::TSegment2::IsOnSegment(const TVector2<T> & A,const TVector2<T> & B,const TVector2<T> & QueryPt,T Tolerance=(T)0)
```

AST · строки 394–419

```
396 Объявляет — const TVector2<T> AB = B - A;
398 Объявляет — T SquaredLength = AB.SquaredLength();
399 Если (SquaredLength == 0)
405   Возвращает TVector2<T>::DistSquared(A, QueryPt) <= Tolerance * Tolerance
409 Объявляет — T DotTolerance = FMath::Sqrt(SquaredLength) * Tolerance;
410 Объявляет — const TVector2<T> AQ = QueryPt - A;
411 Если (FMath::Abs(DotPerp(AB, AQ)) > DotTolerance)
414   Возвращает false
418 Возвращает (AB.Dot(AQ) >= -DotTolerance && AB.Dot(QueryPt - B) <= DotTolerance)
```

<a id="sym-1437711"></a>

## UE::Geometry::TSegment2::update_from_endpoints

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 424 · function

```
void UE::Geometry::TSegment2::update_from_endpoints(const TVector2<T> & p0,const TVector2<T> & p1)
```

AST · строки 424–429

```
426 Записывает в Center значение 0.5 * (p0 + p1)
427 Записывает в Direction значение p1 - p0
428 Записывает в Extent значение 0.5 * Normalize(Direction)
```

<a id="sym-1437712"></a>

## UE::Geometry::TSegment3::TSegment3

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 456 · prototype

```
UE::Geometry::TSegment3::TSegment3()
```

Явное объявление · строки 456–456

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1437713"></a>

## UE::Geometry::TSegment3::TSegment3

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 461 · function

```
UE::Geometry::TSegment3::TSegment3(const TVector<T> & Point0,const TVector<T> & Point1)
```

AST · строки 461–467

```
464 Записывает в Center значение T(.5) * (Point0 + Point1)
465 Записывает в Direction значение Point1 - Point0
466 Записывает в Extent значение T(.5) * Normalize(Direction)
```

<a id="sym-1437714"></a>

## UE::Geometry::TSegment3::TSegment3

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 472 · function

```
UE::Geometry::TSegment3::TSegment3(const TVector<T> & CenterIn,const TVector<T> & DirectionIn,T ExtentIn)
```

AST · строки 472–477

```
474 Записывает в Center значение CenterIn
475 Записывает в Direction значение DirectionIn
476 Записывает в Extent значение ExtentIn
```

<a id="sym-1437715"></a>

## UE::Geometry::TSegment3::SetStartPoint

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 482 · function

```
void UE::Geometry::TSegment3::SetStartPoint(const TVector<T> & Point)
```

AST · строки 482–485

```
484 Вызывает update_from_endpoints(Point, EndPoint())
```

<a id="sym-1437716"></a>

## UE::Geometry::TSegment3::SetEndPoint

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 488 · function

```
void UE::Geometry::TSegment3::SetEndPoint(const TVector<T> & Point)
```

AST · строки 488–491

```
490 Вызывает update_from_endpoints(StartPoint(), Point)
```

<a id="sym-1437717"></a>

## UE::Geometry::TSegment3::Reverse

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 494 · function

```
void UE::Geometry::TSegment3::Reverse()
```

AST · строки 494–497

```
496 Вызывает update_from_endpoints(EndPoint(), StartPoint())
```

<a id="sym-1437718"></a>

## UE::Geometry::TSegment3::StartPoint

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 503 · function

```
TVector<T> UE::Geometry::TSegment3::StartPoint() const
```

AST · строки 503–506

```
505 Возвращает Center - Extent * Direction
```

<a id="sym-1437719"></a>

## UE::Geometry::TSegment3::EndPoint

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 509 · function

```
TVector<T> UE::Geometry::TSegment3::EndPoint() const
```

AST · строки 509–512

```
511 Возвращает Center + Extent * Direction
```

<a id="sym-1437720"></a>

## UE::Geometry::TSegment3::Length

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 516 · function

```
T UE::Geometry::TSegment3::Length() const
```

AST · строки 516–519

```
518 Возвращает (T)2 * Extent
```

<a id="sym-1437721"></a>

## UE::Geometry::TSegment3::GetPointFromIndex

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 522 · function

```
TVector<T> UE::Geometry::TSegment3::GetPointFromIndex(int i) const
```

AST · строки 522–525

```
524 Возвращает (i == 0) ? (Center - Extent * Direction) : (Center + Extent * Direction)
```

<a id="sym-1437722"></a>

## UE::Geometry::TSegment3::PointAt

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 530 · function

```
TVector<T> UE::Geometry::TSegment3::PointAt(T DistanceParameter) const
```

AST · строки 530–533

```
532 Возвращает Center + DistanceParameter * Direction
```

<a id="sym-1437723"></a>

## UE::Geometry::TSegment3::PointBetween

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 539 · function

```
TVector<T> UE::Geometry::TSegment3::PointBetween(T UnitParameter) const
```

AST · строки 539–542

```
541 Возвращает Center + ((T)2 * UnitParameter - (T)1) * Extent * Direction
```

<a id="sym-1437724"></a>

## UE::Geometry::TSegment3::ConvertToUnitRange

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 548 · function

```
T UE::Geometry::TSegment3::ConvertToUnitRange(T DistanceParameter) const
```

AST · строки 548–551

```
550 Возвращает T(0.5) * (T(1) + DistanceParameter / Extent)
```

<a id="sym-1437725"></a>

## UE::Geometry::TSegment3::DistanceSquared

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 556 · function

```
T UE::Geometry::TSegment3::DistanceSquared(const TVector<T> & Point) const
```

AST · строки 556–560

```
558 Объявляет — T DistParameter;
559 Возвращает DistanceSquared(Point, DistParameter)
```

<a id="sym-1437726"></a>

## UE::Geometry::TSegment3::DistanceSquared

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 569 · function

```
T UE::Geometry::TSegment3::DistanceSquared(const TVector<T> & Point,T & DistParameterOut) const
```

AST · строки 569–584

```
571 Записывает в DistParameterOut значение (Point - Center).Dot(Direction)
572 Если (DistParameterOut >= Extent)
574   Записывает в DistParameterOut значение Extent
575   Возвращает UE::Geometry::DistanceSquared(Point, EndPoint())
577 Иначе
577   Если (DistParameterOut <= -Extent)
579     Записывает в DistParameterOut значение -Extent
580     Возвращает UE::Geometry::DistanceSquared(Point, StartPoint())
582 Объявляет — TVector<T> ProjectedPt = Center + DistParameterOut * Direction;
583 Возвращает UE::Geometry::DistanceSquared(ProjectedPt, Point)
```

<a id="sym-1437727"></a>

## UE::Geometry::TSegment3::NearestPoint

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 590 · function

```
TVector<T> UE::Geometry::TSegment3::NearestPoint(const TVector<T> & QueryPoint) const
```

AST · строки 590–602

```
592 Объявляет — T t = (QueryPoint - Center).Dot(Direction);
593 Если (t >= Extent)
595   Возвращает EndPoint()
597 Если (t <= -Extent)
599   Возвращает StartPoint()
601 Возвращает Center + t * Direction
```

<a id="sym-1437728"></a>

## UE::Geometry::TSegment3::Project

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 608 · function

```
T UE::Geometry::TSegment3::Project(const TVector<T> & QueryPoint) const
```

AST · строки 608–611

```
610 Возвращает (QueryPoint - Center).Dot(Direction)
```

<a id="sym-1437729"></a>

## UE::Geometry::TSegment3::ProjectUnitRange

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 617 · function

```
T UE::Geometry::TSegment3::ProjectUnitRange(const TVector<T> & QueryPoint) const
```

AST · строки 617–622

```
619 Объявляет — T ProjT = (QueryPoint - Center).Dot(Direction);
620 Объявляет — T Alpha = ((ProjT / Extent) + (T)1) * (T)0.5;
621 Возвращает TMathUtil<T>::Clamp(Alpha, (T)0, (T)1)
```

<a id="sym-1437730"></a>

## UE::Geometry::TSegment3::GetBounds

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 627 · function

```
TAxisAlignedBox3<T> UE::Geometry::TSegment3::GetBounds() const
```

AST · строки 627–639

```
629 Объявляет — TAxisAlignedBox3<T> Result;
631 Цикл — for (int32 j = 0; j < 3; ++j)
633   Объявляет — T LowValue = Center[j] - Extent * Direction[j];
634   Объявляет — T HighValue = Center[j] + Extent * Direction[j];
635   Записывает в Result.Min[j] значение TMathUtil<T>::Min(LowValue, HighValue)
636   Записывает в Result.Max[j] значение TMathUtil<T>::Max(LowValue, HighValue)
638 Возвращает Result
```

<a id="sym-1437731"></a>

## UE::Geometry::TSegment3::GetBounds

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 644 · function

```
TAxisAlignedBox3<T> UE::Geometry::TSegment3::GetBounds(T SegmentRadius) const
```

AST · строки 644–649

```
646 Объявляет — TAxisAlignedBox3<T> Result = GetBounds();
647 Вызывает Result.Expand(SegmentRadius)
648 Возвращает Result
```

<a id="sym-1437732"></a>

## UE::Geometry::TSegment3::update_from_endpoints

Source/Runtime/GeometryCore/Public/SegmentTypes.h, строка 654 · function

```
void UE::Geometry::TSegment3::update_from_endpoints(const TVector<T> & p0,const TVector<T> & p1)
```

AST · строки 654–659

```
656 Записывает в Center значение 0.5 * (p0 + p1)
657 Записывает в Direction значение p1 - p0
658 Записывает в Extent значение 0.5 * Normalize(Direction)
```

<a id="sym-1437733"></a>

## UE::Geometry::FMeshConnectedComponents::FMeshConnectedComponents

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 43 · function

```
UE::Geometry::FMeshConnectedComponents::FMeshConnectedComponents(const FDynamicMesh3 * MeshIn)
```

AST · строки 43–46

```
44 Инициализирует — : Mesh(MeshIn)
45 Пустое тело функции.
```

<a id="sym-1437734"></a>

## UE::Geometry::FMeshConnectedComponents::FindConnectedTriangles

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 57 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindConnectedTriangles(TFunction<bool (int32,int32)> TrisConnectedPredicate=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433838)

Комментарий исходника

```
Find all connected triangle components of the Mesh and store in Components array.
Triangle connectivity is based on edge connectivity, ie bowtie-vertices are not connections between triangles.
@param TrisConnectedPredicate optional function that specifies whether two edge-connected triangles should be considered connected by the search
```

<a id="sym-1437735"></a>

## UE::Geometry::FMeshConnectedComponents::FindConnectedTriangles

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 65 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindConnectedTriangles(const TArray<int> & TriangleROI,TFunction<bool (int32,int32)> TrisConnectedPredicate=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433840)

Комментарий исходника

```
Find all connected triangle components of a subset of triangles of the Mesh and store in Components array.
Triangle connectivity is based on edge connectivity, ie bowtie-vertices are not connections between triangles.
@param TriangleROI list of triangles to search across
@param TrisConnectedPredicate optional function that specifies whether two edge-connected triangles should be considered connected by the search
```

<a id="sym-1437736"></a>

## UE::Geometry::FMeshConnectedComponents::FindConnectedTriangles

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 73 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindConnectedTriangles(TFunctionRef<bool (int)> IndexFilterFunc,TFunction<bool (int32,int32)> TrisConnectedPredicate=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433839)

Комментарий исходника

```
Find all connected triangle components of a subset of triangles of the Mesh and store in Components array.
Triangle connectivity is based on edge connectivity, ie bowtie-vertices are not connections between triangles.
@param IndexFilterFunc defines set of triangles to search across, return true for triangle IDs that are to be considered
@param TrisConnectedPredicate optional function that specifies whether two edge-connected triangles should be considered connected by the search
```

<a id="sym-1437737"></a>

## UE::Geometry::FMeshConnectedComponents::FindTrianglesConnectedToSeeds

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 82 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindTrianglesConnectedToSeeds(const TArray<int> & SeedTriangles,TFunction<bool (int32,int32)> TrisConnectedPredicate=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433841)

Комментарий исходника

```
Find all connected triangle components that contain one or more Seed Triangles and store in Components array.
Search only starts from Seed Triangles.
Triangle connectivity is based on edge connectivity, ie bowtie-vertices are not connections between triangles.
@param SeedTriangles list of start triangles, each component contains at least one of these triangles
@param TrisConnectedPredicate optional function that specifies whether two edge-connected triangles should be considered connected by the search
```

<a id="sym-1437738"></a>

## UE::Geometry::FMeshConnectedComponents::InitializeFromTriangleComponents

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 89 · prototype

```
bool UE::Geometry::FMeshConnectedComponents::InitializeFromTriangleComponents(const TArray<TArray<int32>> & ComponentLists,bool bValidateIDs)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433861)

Комментарий исходника

```
Initialize the internal FComponent list from the input ComponentLists, skipping any empty input lists
@param bValidateIDs if true, test that each value corresponds to a valid triangle ID on the Mesh
@return true if all IDs are valid, or if check was skipped
```

<a id="sym-1437739"></a>

## UE::Geometry::FMeshConnectedComponents::InitializeFromTriangleComponents

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 97 · prototype

```
bool UE::Geometry::FMeshConnectedComponents::InitializeFromTriangleComponents(TArray<TArray<int32>> & ComponentLists,bool bMoveSubLists,bool bValidateIDs)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433862)

Комментарий исходника

```
Initialize the internal FComponent list from the input ComponentLists, skipping any empty input lists
@param bMoveSubLists if true, steal the arrays inside the ComponentLists (via MoveTemp), to avoid memory copies
@param bValidateIDs if true, test that each value corresponds to a valid triangle ID on the Mesh
@return true if all IDs are valid, or if check was skipped
```

<a id="sym-1437740"></a>

## UE::Geometry::FMeshConnectedComponents::FindConnectedVertices

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 103 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindConnectedVertices(TFunction<bool (int32,int32)> VertsConnectedPredicate=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433842)

Комментарий исходника

```
Find all connected vertex components of the Mesh and store in Components array.
@param VertsConnectedPredicate optional function that specifies whether two edge-connected vertices should be considered connected by the search
```

<a id="sym-1437741"></a>

## UE::Geometry::FMeshConnectedComponents::FindConnectedVertices

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 110 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindConnectedVertices(const TArray<int> & VertexROI,TFunction<bool (int32,int32)> VertsConnectedPredicate=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433844)

Комментарий исходника

```
Find all connected vertex components of a subset of vertices of the Mesh and store in Components array.
@param VertexROI list of vertices to search across
@param VertsConnectedPredicate optional function that specifies whether two edge-connected vertices should be considered connected by the search
```

<a id="sym-1437742"></a>

## UE::Geometry::FMeshConnectedComponents::FindConnectedVertices

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 117 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindConnectedVertices(TFunctionRef<bool (int)> IndexFilterFunc,TFunction<bool (int32,int32)> VertsConnectedPredicate=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433843)

Комментарий исходника

```
Find all connected vertex components of a subset of vertices of the Mesh and store in Components array.
@param IndexFilterFunc defines set of vertices to search across, return true for vertex IDs that are to be considered
@param VertsConnectedPredicate optional function that specifies whether two edge-connected vertices should be considered connected by the search
```

<a id="sym-1437743"></a>

## UE::Geometry::FMeshConnectedComponents::FindVerticesConnectedToSeeds

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 125 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindVerticesConnectedToSeeds(const TArray<int> & SeedVertices,TFunction<bool (int32,int32)> VertsConnectedPredicate=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433845)

Комментарий исходника

```
Find all connected vertex components that contain one or more Seed Vertices and store in Components array.
Search only starts from Seed Vertices.
@param SeedVertices list of start vertices, each component contains at least one of these vertices
@param VertsConnectedPredicate optional function that specifies whether two edge-connected vertices should be considered connected by the search
```

<a id="sym-1437744"></a>

## UE::Geometry::FMeshConnectedComponents::InitializeFromVertexComponents

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 132 · prototype

```
bool UE::Geometry::FMeshConnectedComponents::InitializeFromVertexComponents(const TArray<TArray<int32>> & ComponentLists,bool bValidateIDs)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433863)

Комментарий исходника

```
Initialize the internal FComponent list from the input ComponentLists, skipping any empty input lists
@param bValidateIDs if true, test that each value corresponds to a valid vertex ID on the Mesh
@return true if all IDs are valid, or if check was skipped
```

<a id="sym-1437745"></a>

## UE::Geometry::FMeshConnectedComponents::InitializeFromVertexComponents

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 140 · prototype

```
bool UE::Geometry::FMeshConnectedComponents::InitializeFromVertexComponents(TArray<TArray<int32>> & ComponentLists,bool bMoveSubLists,bool bValidateIDs)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433864)

Комментарий исходника

```
Initialize the internal FComponent list from the input ComponentLists, skipping any empty input lists
@param bMoveSubLists if true, steal the arrays inside the ComponentLists (via MoveTemp), to avoid memory copies
@param bValidateIDs if true, test that each value corresponds to a valid vertex ID on the Mesh
@return true if all IDs are valid, or if check was skipped
```

<a id="sym-1437746"></a>

## UE::Geometry::FMeshConnectedComponents::Num

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 147 · function

```
int32 UE::Geometry::FMeshConnectedComponents::Num() const
```

Возвращает результат Components.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает Components.Num()
```

<a id="sym-1437747"></a>

## UE::Geometry::FMeshConnectedComponents::GetComponent

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 153 · function

```
const FComponent & UE::Geometry::FMeshConnectedComponents::GetComponent(int32 Index) const
```

Возвращает результат индексирования Components значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Components.

Границы Ctags · строки 153–153

```
153 Возвращает Components[Index]
```

<a id="sym-1437748"></a>

## UE::Geometry::FMeshConnectedComponents::GetComponent

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 156 · function

```
FComponent & UE::Geometry::FMeshConnectedComponents::GetComponent(int32 Index)
```

Возвращает результат индексирования Components значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Components.

Границы Ctags · строки 156–156

```
156 Возвращает Components[Index]
```

<a id="sym-1437749"></a>

## UE::Geometry::FMeshConnectedComponents::operator []

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 159 · function

```
const FComponent & UE::Geometry::FMeshConnectedComponents::operator [](int32 Index) const
```

Возвращает результат индексирования Components значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Components.

Границы Ctags · строки 159–159

```
159 Возвращает Components[Index]
```

<a id="sym-1437750"></a>

## UE::Geometry::FMeshConnectedComponents::operator []

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 162 · function

```
FComponent & UE::Geometry::FMeshConnectedComponents::operator [](int32 Index)
```

Возвращает результат индексирования Components значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Components.

Границы Ctags · строки 162–162

```
162 Возвращает Components[Index]
```

<a id="sym-1437751"></a>

## UE::Geometry::FMeshConnectedComponents::GetLargestIndexByCount

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 167 · prototype

```
int32 UE::Geometry::FMeshConnectedComponents::GetLargestIndexByCount() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433857)

Комментарий исходника

```
@return index of largest component by element count
```

<a id="sym-1437752"></a>

## UE::Geometry::FMeshConnectedComponents::SortByCount

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 173 · prototype

```
void UE::Geometry::FMeshConnectedComponents::SortByCount(bool bLargestFirst=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433858)

Комментарий исходника

```
Sort the Components array by component element count
@param bLargestFirst if true, sort by decreasing count, otherwise by increasing count
```

<a id="sym-1437753"></a>

## UE::Geometry::FMeshConnectedComponents::begin

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 182 · function

```
auto UE::Geometry::FMeshConnectedComponents::begin()
```

Возвращает результат Components.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает Components.begin()
```

<a id="sym-1437754"></a>

## UE::Geometry::FMeshConnectedComponents::begin

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 183 · function

```
auto UE::Geometry::FMeshConnectedComponents::begin() const
```

Возвращает результат Components.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает Components.begin()
```

<a id="sym-1437755"></a>

## UE::Geometry::FMeshConnectedComponents::end

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 184 · function

```
auto UE::Geometry::FMeshConnectedComponents::end()
```

Возвращает результат Components.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает Components.end()
```

<a id="sym-1437756"></a>

## UE::Geometry::FMeshConnectedComponents::end

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 185 · function

```
auto UE::Geometry::FMeshConnectedComponents::end() const
```

Возвращает результат Components.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает Components.end()
```

<a id="sym-1437757"></a>

## UE::Geometry::FMeshConnectedComponents::FindTriComponents

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 193 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindTriComponents(FInterval1i ActiveRange,TArray<uint8> & ActiveSet,TFunction<bool (int32,int32)> TriConnectedPredicate)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433846)

Комментарий исходника

```

Internal functions to calculate ROI
```

<a id="sym-1437758"></a>

## UE::Geometry::FMeshConnectedComponents::FindTriComponents

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 194 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindTriComponents(const TArray<int32> & SeedList,TArray<uint8> & ActiveSet,TFunction<bool (int32,int32)> TriConnectedPredicate)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433847)

<a id="sym-1437759"></a>

## UE::Geometry::FMeshConnectedComponents::FindTriComponent

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 195 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindTriComponent(FComponent * Component,TArray<int32> & ComponentQueue,TArray<uint8> & ActiveSet)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433848)

<a id="sym-1437760"></a>

## UE::Geometry::FMeshConnectedComponents::FindTriComponent

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 196 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindTriComponent(FComponent * Component,TArray<int32> & ComponentQueue,TArray<uint8> & ActiveSet,TFunctionRef<bool (int32,int32)> TriConnectedPredicate)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433849)

<a id="sym-1437761"></a>

## UE::Geometry::FMeshConnectedComponents::RemoveFromActiveSet

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 197 · prototype

```
void UE::Geometry::FMeshConnectedComponents::RemoveFromActiveSet(const FComponent * Component,TArray<uint8> & ActiveSet)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433850)

<a id="sym-1437762"></a>

## UE::Geometry::FMeshConnectedComponents::FindVertComponents

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 199 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindVertComponents(FInterval1i ActiveRange,TArray<uint8> & ActiveSet,TFunction<bool (int32,int32)> VertsConnectedPredicate)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433851)

<a id="sym-1437763"></a>

## UE::Geometry::FMeshConnectedComponents::FindVertComponents

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 200 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindVertComponents(const TArray<int32> & SeedList,TArray<uint8> & ActiveSet,TFunction<bool (int32,int32)> VertsConnectedPredicate)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433852)

<a id="sym-1437764"></a>

## UE::Geometry::FMeshConnectedComponents::FindVertComponent

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 201 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindVertComponent(FComponent * Component,TArray<int32> & ComponentQueue,TArray<uint8> & ActiveSet)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433853)

<a id="sym-1437765"></a>

## UE::Geometry::FMeshConnectedComponents::FindVertComponent

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 202 · prototype

```
void UE::Geometry::FMeshConnectedComponents::FindVertComponent(FComponent * Component,TArray<int32> & ComponentQueue,TArray<uint8> & ActiveSet,TFunctionRef<bool (int32,int32)> VertsConnectedPredicate)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433855)

<a id="sym-1437766"></a>

## UE::Geometry::FMeshConnectedComponents::__anon4a51506e0102

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 220 · function

```
UE::Geometry::FMeshConnectedComponents::__anon4a51506e0102(int32, int32)
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — []
220 Возвращает true
```

<a id="sym-1437767"></a>

## UE::Geometry::FMeshConnectedComponents::GrowToConnectedTriangles

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 215 · prototype

```
void UE::Geometry::FMeshConnectedComponents::GrowToConnectedTriangles(const FDynamicMesh3 * Mesh,const TArray<int> & InputROI,TArray<int> & ResultROI,TArray<int32> * QueueBuffer=nullptr,TSet<int32> * DoneBuffer=nullptr,TFunctionRef<bool (int32,int32)> CanGrowPredicate=[](int32,int32){})
```

[Разбор связанной реализации](symbols-1434.md#sym-1433865)

Комментарий исходника

```
Utility function to expand a triangle selection to all triangles considered "connected".
More efficient than using full FMeshConnectedComponents instance if ROI is small relative to Mesh size (or if temp buffers can be re-used)
@param Mesh Mesh to calculate on
@param InputROI input set of triangles
@param ResultROI output set of triangles connected to InputROI
@param QueueBuffer optional buffer used as internal Queue. If passed as nullptr, a TArray will be locally allocated
@param DoneBuffer optional set used to track which triangles have already been processed. If passed as nullptr, an TSet will be locally allocated
@param CanGrowPredicate determines whether two connected mesh triangles should be considered connected while growing
```

<a id="sym-1437768"></a>

## UE::Geometry::FMeshConnectedComponents::__anon4a51506e0202

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 238 · function

```
UE::Geometry::FMeshConnectedComponents::__anon4a51506e0202(int32, int32)
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — []
238 Возвращает true
```

<a id="sym-1437769"></a>

## UE::Geometry::FMeshConnectedComponents::GrowToConnectedTriangles

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 234 · prototype

```
void UE::Geometry::FMeshConnectedComponents::GrowToConnectedTriangles(const FDynamicMesh3 * Mesh,const TArray<int> & InputROI,TSet<int> & ResultROI,TArray<int32> * QueueBuffer=nullptr,TFunctionRef<bool (int32,int32)> CanGrowPredicate=[](int32,int32){})
```

[Разбор связанной реализации](symbols-1434.md#sym-1433866)

Комментарий исходника

```
Utility function to expand a triangle selection to all triangles considered "connected".
More efficient than using full FMeshConnectedComponents instance if ROI is small relative to Mesh size (or if temp buffers can be re-used)
This version computes an output TSet instead of output TArray, which is preferable in some cases.
@param Mesh Mesh to calculate on
@param InputROI input set of triangles
@param ResultROI output set of triangles connected to InputROI
@param QueueBuffer optional buffer used as internal Queue. If passed as nullptr, a TArray will be locally allocated
@param CanGrowPredicate determines whether two connected mesh triangles should be considered connected while growing
```

<a id="sym-1437770"></a>

## UE::Geometry::FMeshConnectedComponents::__anon4a51506e0302

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 255 · function

```
UE::Geometry::FMeshConnectedComponents::__anon4a51506e0302(int32, int32)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — []
255 Возвращает true
```

<a id="sym-1437771"></a>

## UE::Geometry::FMeshConnectedComponents::GrowToConnectedVertices

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 250 · prototype

```
void UE::Geometry::FMeshConnectedComponents::GrowToConnectedVertices(const FDynamicMesh3 & Mesh,const TArray<int> & InputROI,TSet<int> & ResultROI,TArray<int32> * QueueBuffer=nullptr,TFunctionRef<bool (int32,int32)> CanGrowPredicate=[](int32,int32){})
```

[Разбор связанной реализации](symbols-1434.md#sym-1433867)

Комментарий исходника

```
Utility function to expand a vertex selection to all vertices considered "connected".
@param Mesh Mesh to calculate on
@param InputROI input set of vertices
@param ResultROI output set of vertices connected to InputROI
@param QueueBuffer optional buffer used as internal Queue. If passed as nullptr, a TArray will be locally allocated
@param CanGrowPredicate determines whether two connected mesh vertices should be considered connected while growing
```

<a id="sym-1437772"></a>

## UE::Geometry::FMeshConnectedComponents::__anon4a51506e0402

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 272 · function

```
UE::Geometry::FMeshConnectedComponents::__anon4a51506e0402(int32, int32)
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — []
272 Возвращает true
```

<a id="sym-1437773"></a>

## UE::Geometry::FMeshConnectedComponents::GrowToConnectedEdges

Source/Runtime/GeometryCore/Public/Selections/MeshConnectedComponents.h, строка 267 · prototype

```
void UE::Geometry::FMeshConnectedComponents::GrowToConnectedEdges(const FDynamicMesh3 & Mesh,const TArray<int> & InputROI,TSet<int> & ResultROI,TArray<int32> * QueueBuffer=nullptr,TFunctionRef<bool (int32,int32)> CanGrowPredicate=[](int32,int32){})
```

[Разбор связанной реализации](symbols-1434.md#sym-1433869)

Комментарий исходника

```
Utility function to expand an edge selection to all edges considered "connected".
@param Mesh Mesh to calculate on
@param InputROI input set of edges
@param ResultROI output set of edges connected to InputROI
@param QueueBuffer optional buffer used as internal Queue. If passed as nullptr, a TArray will be locally allocated
@param CanGrowPredicate determines whether two connected mesh edges should be considered connected while growing
```

<a id="sym-1437774"></a>

## UE::Geometry::FMeshEdgeSelection::FMeshEdgeSelection

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 30 · function

```
UE::Geometry::FMeshEdgeSelection::FMeshEdgeSelection(const FDynamicMesh3 * mesh)
```

Выполняет присваивание Mesh из mesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в Mesh значение mesh
```

<a id="sym-1437775"></a>

## UE::Geometry::FMeshEdgeSelection::FMeshEdgeSelection

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 37 · prototype

```
UE::Geometry::FMeshEdgeSelection::FMeshEdgeSelection(const FDynamicMesh3 * mesh,const FMeshVertexSelection & convertV,int minCount=2)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433871)

Комментарий исходника

```
convert vertex selection to edge selection. Require at least minCount verts of edge to be selected
```

<a id="sym-1437776"></a>

## UE::Geometry::FMeshEdgeSelection::FMeshEdgeSelection

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 40 · prototype

```
UE::Geometry::FMeshEdgeSelection::FMeshEdgeSelection(const FDynamicMesh3 * mesh,const FMeshFaceSelection & convertT,int minCount=1)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433872)

Комментарий исходника

```
convert face selection to edge selection. Require at least minCount tris of edge to be selected
```

<a id="sym-1437777"></a>

## UE::Geometry::FMeshEdgeSelection::AsSet

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 44 · function

```
TSet<int> UE::Geometry::FMeshEdgeSelection::AsSet() const
```

AST · строки 44–47

```
46 Возвращает Selected
```

<a id="sym-1437778"></a>

## UE::Geometry::FMeshEdgeSelection::AsArray

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 48 · function

```
TArray<int> UE::Geometry::FMeshEdgeSelection::AsArray() const
```

Возвращает результат Selected.Array без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает Selected.Array()
```

<a id="sym-1437779"></a>

## UE::Geometry::FMeshEdgeSelection::AsBitArray

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 52 · function

```
TBitArray<FDefaultBitArrayAllocator> UE::Geometry::FMeshEdgeSelection::AsBitArray() const
```

AST · строки 52–60

```
54 Объявляет — TBitArray<FDefaultBitArrayAllocator> Bitmap(false, Mesh->MaxEdgeID());
55 Перебор — for (int tid : Selected)
57   Записывает в Bitmap[tid] значение true
59 Возвращает Bitmap
```

<a id="sym-1437780"></a>

## UE::Geometry::FMeshEdgeSelection::begin

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 67 · function

```
TSet<int>::TRangedForIterator UE::Geometry::FMeshEdgeSelection::begin()
```

Возвращает результат Selected.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает Selected.begin()
```

<a id="sym-1437781"></a>

## UE::Geometry::FMeshEdgeSelection::begin

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 68 · function

```
TSet<int>::TRangedForConstIterator UE::Geometry::FMeshEdgeSelection::begin() const
```

Возвращает результат Selected.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает Selected.begin()
```

<a id="sym-1437782"></a>

## UE::Geometry::FMeshEdgeSelection::end

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 69 · function

```
TSet<int>::TRangedForIterator UE::Geometry::FMeshEdgeSelection::end()
```

Возвращает результат Selected.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает Selected.end()
```

<a id="sym-1437783"></a>

## UE::Geometry::FMeshEdgeSelection::end

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 70 · function

```
TSet<int>::TRangedForConstIterator UE::Geometry::FMeshEdgeSelection::end() const
```

Возвращает результат Selected.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Selected.end()
```

<a id="sym-1437784"></a>

## UE::Geometry::FMeshEdgeSelection::add

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 73 · function

```
void UE::Geometry::FMeshEdgeSelection::add(int eid)
```

Передаёт управление Selected.Add с аргументами eid. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Selected.Add(eid)
```

<a id="sym-1437785"></a>

## UE::Geometry::FMeshEdgeSelection::remove

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 77 · function

```
void UE::Geometry::FMeshEdgeSelection::remove(int eid)
```

Передаёт управление Selected.Remove с аргументами eid. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Selected.Remove(eid)
```

<a id="sym-1437786"></a>

## UE::Geometry::FMeshEdgeSelection::Num

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 84 · function

```
int UE::Geometry::FMeshEdgeSelection::Num()
```

Возвращает результат Selected.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Selected.Num()
```

<a id="sym-1437787"></a>

## UE::Geometry::FMeshEdgeSelection::IsSelected

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 91 · function

```
bool UE::Geometry::FMeshEdgeSelection::IsSelected(int eid)
```

Возвращает результат Selected.Contains с аргументами eid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает Selected.Contains(eid)
```

<a id="sym-1437788"></a>

## UE::Geometry::FMeshEdgeSelection::Select

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 97 · function

```
void UE::Geometry::FMeshEdgeSelection::Select(int eid)
```

AST · строки 97–104

```
99 Вызывает ensure(Mesh->IsEdge(eid))
100 Если (Mesh->IsEdge(eid))
102   Вызывает add(eid)
```

<a id="sym-1437789"></a>

## UE::Geometry::FMeshEdgeSelection::Select

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 106 · function

```
void UE::Geometry::FMeshEdgeSelection::Select(const TArray<int> & edges)
```

AST · строки 106–115

```
108 Перебор — for (int eid : edges)
110   Если (Mesh->IsEdge(eid))
112     Вызывает add(eid)
```

<a id="sym-1437790"></a>

## UE::Geometry::FMeshEdgeSelection::Select

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 116 · function

```
void UE::Geometry::FMeshEdgeSelection::Select(TArrayView<const int> edges)
```

AST · строки 116–125

```
118 Перебор — for (int eid : edges)
120   Если (Mesh->IsEdge(eid))
122     Вызывает add(eid)
```

<a id="sym-1437791"></a>

## UE::Geometry::FMeshEdgeSelection::Select

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 126 · function

```
void UE::Geometry::FMeshEdgeSelection::Select(TFunctionRef<bool (int)> SelectF)
```

AST · строки 126–136

```
128 Объявляет — int NT = Mesh->MaxEdgeID();
129 Цикл — for (int eid = 0; eid < NT; ++eid)
131   Если (Mesh->IsEdge(eid) && SelectF(eid))
133     Вызывает add(eid)
```

<a id="sym-1437792"></a>

## UE::Geometry::FMeshEdgeSelection::SelectVertexEdges

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 138 · function

```
void UE::Geometry::FMeshEdgeSelection::SelectVertexEdges(TArrayView<const int> vertices)
```

AST · строки 138–146

```
140 Перебор — for (int vid : vertices)
141   Перебор — for (int eid : Mesh->VtxEdgesItr(vid))
143     Вызывает add(eid)
```

<a id="sym-1437793"></a>

## UE::Geometry::FMeshEdgeSelection::SelectTriangleEdges

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 148 · function

```
void UE::Geometry::FMeshEdgeSelection::SelectTriangleEdges(TArrayView<const int> Triangles)
```

AST · строки 148–155

```
150 Перебор — for (int tid : Triangles)
152   Объявляет — FIndex3i et = Mesh->GetTriEdges(tid);
153   Вызывает add(et.A)
153   Вызывает add(et.B)
153   Вызывает add(et.C)
```

<a id="sym-1437794"></a>

## UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors_FindNeighborsHelper

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 159 · function

```
void UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors_FindNeighborsHelper(const ExpandContainerType & ToExpand,TArray<int32> & ToAdd,TFunctionRef<bool (int)> FilterF)
```

AST · строки 159–182

```
161 Перебор — for (int EID : ToExpand)
163   Объявляет — FIndex2i EdgeV = Mesh->GetEdgeV(EID);
164   Цикл — for (int32 SubIdx = 0; SubIdx < 2; ++SubIdx)
166     Перебор — for (int32 NbrEID : Mesh->VtxEdgesItr(EdgeV[SubIdx]))
168       Если (bHasFilter)
170         Если (!FilterF(NbrEID))
172           Переходит к следующей итерации — continue;
175       Если (!IsSelected(NbrEID))
177         Вызывает ToAdd.Add(NbrEID)
```

<a id="sym-1437795"></a>

## UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors_Helper

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 185 · function

```
void UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors_Helper(int32 NumRings,TFunctionRef<bool (int)> FilterF)
```

AST · строки 185–232

```
187 Если (NumRings <= 0)
189   Завершает вызов без значения
194 Объявляет — auto AddToSelectionAndRemoveRedundant = [this](TArray<int32>& ToAdd) { for (int32 Idx = 0; Idx < ToAdd.Num(); ++Idx) { bool bAlreadyInSet; Selected.Add(ToAdd[Idx], &bAlreadyInSet); if (bAlreadyInSet) { ToAdd.RemoveAtSwap(Idx, EAllowShrinking::No); --Idx; } } };
208 Объявляет — TArray<int32> ToAdd;
209 Вызывает ExpandToOneRingNeighbors_FindNeighborsHelper<bHasFilter>(Selected, ToAdd, FilterF)
210 Если (NumRings == 1)
214   Перебор — for (int32 ID : ToAdd)
216     Вызывает add(ID)
218   Завершает вызов без значения
220 Иначе
222   Вызывает AddToSelectionAndRemoveRedundant(ToAdd)
223   Объявляет — TArray<int32> ToExpand;
224   Цикл — for (int32 Iter = 1; Iter < NumRings; ++Iter)
226     Вызывает Swap(ToAdd, ToExpand)
227     Вызывает ToAdd.Reset()
228     Вызывает ExpandToOneRingNeighbors_FindNeighborsHelper<bHasFilter>(ToExpand, ToAdd, FilterF)
229     Вызывает AddToSelectionAndRemoveRedundant(ToAdd)
```

<a id="sym-1437796"></a>

## UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors_Helper::__anon5befc0b00102

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 195 · function

```
UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors_Helper::__anon5befc0b00102(TArray<int32>& ToAdd)
```

Лямбда AST · строки 195–206

```
194 Захват лямбды — [this]
196 Цикл — for (int32 Idx = 0; Idx < ToAdd.Num(); ++Idx)
198   Объявляет — bool bAlreadyInSet;
199   Вызывает Selected.Add(ToAdd[Idx], &bAlreadyInSet)
200   Если (bAlreadyInSet)
202     Вызывает ToAdd.RemoveAtSwap(Idx, EAllowShrinking::No)
203     Операция — --Idx
```

<a id="sym-1437797"></a>

## UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 243 · function

```
void UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors(TFunctionRef<bool (int32)> FilterF)
```

AST · строки 243–246

```
245 Вызывает ExpandToOneRingNeighbors_Helper<true>(1, FilterF)
```

<a id="sym-1437798"></a>

## UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 248 · function

```
void UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors()
```

AST · строки 248–251

```
250 Вызывает ExpandToOneRingNeighbors_Helper<false>(1, [](int32) {return true;})
```

<a id="sym-1437799"></a>

## UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors::__anon5befc0b00202

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 250 · function

```
UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors::__anon5befc0b00202(int32)
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — []
250 Возвращает true
```

<a id="sym-1437800"></a>

## UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 253 · function

```
void UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors(int NumRings,TFunctionRef<bool (int32)> FilterF)
```

AST · строки 253–256

```
255 Вызывает ExpandToOneRingNeighbors_Helper<true>(NumRings, FilterF)
```

<a id="sym-1437801"></a>

## UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 258 · function

```
void UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors(int NumRings)
```

AST · строки 258–261

```
260 Вызывает ExpandToOneRingNeighbors_Helper<false>(NumRings, [](int32) {return true;})
```

<a id="sym-1437802"></a>

## UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors::__anon5befc0b00302

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 260 · function

```
UE::Geometry::FMeshEdgeSelection::ExpandToOneRingNeighbors::__anon5befc0b00302(int32)
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — []
260 Возвращает true
```

<a id="sym-1437803"></a>

## UE::Geometry::FMeshEdgeSelection::ContractByBorderEdges

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 268 · function

```
void UE::Geometry::FMeshEdgeSelection::ContractByBorderEdges(int32 nRings=1)
```

AST · строки 268–303

```
271 Объявляет — TArray<int> BorderEdges;
272 Цикл — for (int32 k = 0; k < nRings; ++k)
274   Вызывает BorderEdges.Reset()
276   Перебор — for (int EID : Selected)
278     Объявляет — FIndex2i EdgeV = Mesh->GetEdgeV(EID);
279     Объявляет — bool bEitherSideBoundary = false;
280     Цикл — for (int32 SubIdx = 0; SubIdx < 2; ++SubIdx)
282       Объявляет — bool bIsBoundary = false;
283       Перебор — for (int32 NbrEID : Mesh->VtxEdgesItr(EdgeV[SubIdx]))
285         Если (NbrEID != EID && !IsSelected(NbrEID))
287           Записывает в bIsBoundary значение true
290       Если (bIsBoundary)
292         Записывает в bEitherSideBoundary значение true
293         Выходит из ближайшего цикла или switch — break;
296     Если (bEitherSideBoundary)
298       Вызывает BorderEdges.Add(EID)
301   Вызывает Deselect(BorderEdges)
```

<a id="sym-1437804"></a>

## UE::Geometry::FMeshEdgeSelection::SelectBoundaryTriEdges

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 306 · prototype

```
void UE::Geometry::FMeshEdgeSelection::SelectBoundaryTriEdges(const FMeshFaceSelection & Triangles)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433873)

<a id="sym-1437805"></a>

## UE::Geometry::FMeshEdgeSelection::Deselect

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 308 · function

```
void UE::Geometry::FMeshEdgeSelection::Deselect(int tid)
```

Передаёт управление remove с аргументами tid. Сам вызов записан как отдельная инструкция.

AST · строки 308–310

```
309 Вызывает remove(tid)
```

<a id="sym-1437806"></a>

## UE::Geometry::FMeshEdgeSelection::Deselect

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 311 · function

```
void UE::Geometry::FMeshEdgeSelection::Deselect(TArrayView<const int> edges)
```

AST · строки 311–316

```
312 Перебор — for (int tid : edges)
314   Вызывает remove(tid)
```

<a id="sym-1437807"></a>

## UE::Geometry::FMeshEdgeSelection::DeselectAll

Source/Runtime/GeometryCore/Public/Selections/MeshEdgeSelection.h, строка 317 · function

```
void UE::Geometry::FMeshEdgeSelection::DeselectAll()
```

Передаёт управление Selected.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает Selected.Empty()
```

<a id="sym-1437808"></a>

## UE::Geometry::FMeshFaceSelection::FMeshFaceSelection

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 29 · function

```
UE::Geometry::FMeshFaceSelection::FMeshFaceSelection(const FDynamicMesh3 * mesh)
```

Выполняет присваивание Mesh из mesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в Mesh значение mesh
```

<a id="sym-1437809"></a>

## UE::Geometry::FMeshFaceSelection::FMeshFaceSelection

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 36 · prototype

```
UE::Geometry::FMeshFaceSelection::FMeshFaceSelection(const FDynamicMesh3 * mesh,const FMeshVertexSelection & convertV,int minCount=3)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433874)

Комментарий исходника

```
convert vertex selection to face selection. Require at least minCount verts of
tri to be selected (valid values are 1,2,3)
```

<a id="sym-1437810"></a>

## UE::Geometry::FMeshFaceSelection::FMeshFaceSelection

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 39 · function

```
UE::Geometry::FMeshFaceSelection::FMeshFaceSelection(const FDynamicMesh3 * mesh,int group_id)
```

AST · строки 39–42

```
39 Инициализирует — : Mesh(mesh)
41 Вызывает SelectGroup(group_id)
```

<a id="sym-1437811"></a>

## UE::Geometry::FMeshFaceSelection::begin

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 48 · function

```
TSet<int>::TRangedForIterator UE::Geometry::FMeshFaceSelection::begin()
```

Возвращает результат Selected.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает Selected.begin()
```

<a id="sym-1437812"></a>

## UE::Geometry::FMeshFaceSelection::begin

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 49 · function

```
TSet<int>::TRangedForConstIterator UE::Geometry::FMeshFaceSelection::begin() const
```

Возвращает результат Selected.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Selected.begin()
```

<a id="sym-1437813"></a>

## UE::Geometry::FMeshFaceSelection::end

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 50 · function

```
TSet<int>::TRangedForIterator UE::Geometry::FMeshFaceSelection::end()
```

Возвращает результат Selected.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает Selected.end()
```

<a id="sym-1437814"></a>

## UE::Geometry::FMeshFaceSelection::end

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 51 · function

```
TSet<int>::TRangedForConstIterator UE::Geometry::FMeshFaceSelection::end() const
```

Возвращает результат Selected.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает Selected.end()
```

<a id="sym-1437815"></a>

## UE::Geometry::FMeshFaceSelection::add

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 56 · function

```
void UE::Geometry::FMeshFaceSelection::add(int tid)
```

Передаёт управление Selected.Add с аргументами tid. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Selected.Add(tid)
```

<a id="sym-1437816"></a>

## UE::Geometry::FMeshFaceSelection::remove

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 60 · function

```
void UE::Geometry::FMeshFaceSelection::remove(int tid)
```

Передаёт управление Selected.Remove с аргументами tid. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Selected.Remove(tid)
```

<a id="sym-1437817"></a>

## UE::Geometry::FMeshFaceSelection::Num

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 68 · function

```
int UE::Geometry::FMeshFaceSelection::Num() const
```

Возвращает результат Selected.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Selected.Num()
```

<a id="sym-1437818"></a>

## UE::Geometry::FMeshFaceSelection::IsSelected

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 75 · function

```
bool UE::Geometry::FMeshFaceSelection::IsSelected(int tid) const
```

Возвращает результат Selected.Contains с аргументами tid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Selected.Contains(tid)
```

<a id="sym-1437819"></a>

## UE::Geometry::FMeshFaceSelection::Contains

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 80 · function

```
bool UE::Geometry::FMeshFaceSelection::Contains(int tid) const
```

Возвращает результат Selected.Contains с аргументами tid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Selected.Contains(tid)
```

<a id="sym-1437820"></a>

## UE::Geometry::FMeshFaceSelection::Select

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 85 · function

```
void UE::Geometry::FMeshFaceSelection::Select(int tid)
```

AST · строки 85–92

```
87 Вызывает ensure(Mesh->IsTriangle(tid))
88 Если (Mesh->IsTriangle(tid))
90   Вызывает add(tid)
```

<a id="sym-1437821"></a>

## UE::Geometry::FMeshFaceSelection::Select

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 95 · function

```
void UE::Geometry::FMeshFaceSelection::Select(const EnumerableType & Enumerable)
```

AST · строки 95–104

```
97 Перебор — for (int32 tid : Enumerable)
99   Если (Mesh->IsTriangle(tid))
101     Вызывает add(tid)
```

<a id="sym-1437822"></a>

## UE::Geometry::FMeshFaceSelection::Select

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 106 · function

```
void UE::Geometry::FMeshFaceSelection::Select(TFunctionRef<bool (int)> SelectF)
```

AST · строки 106–116

```
108 Объявляет — int NT = Mesh->MaxTriangleID();
109 Цикл — for (int tID = 0; tID < NT; ++tID)
111   Если (Mesh->IsTriangle(tID) && SelectF(tID))
113     Вызывает add(tID)
```

<a id="sym-1437823"></a>

## UE::Geometry::FMeshFaceSelection::SelectVertexOneRing

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 119 · function

```
void UE::Geometry::FMeshFaceSelection::SelectVertexOneRing(int vid)
```

AST · строки 119–125

```
121 Вызывает Mesh->EnumerateVertexTriangles(vid, [&](int tid) { add(tid); })
```

<a id="sym-1437824"></a>

## UE::Geometry::FMeshFaceSelection::SelectVertexOneRing::__anon0ffa5b8a0102

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 122 · function

```
UE::Geometry::FMeshFaceSelection::SelectVertexOneRing::__anon0ffa5b8a0102(int tid)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&]
123 Вызывает add(tid)
```

<a id="sym-1437825"></a>

## UE::Geometry::FMeshFaceSelection::SelectVertexOneRings

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 126 · function

```
void UE::Geometry::FMeshFaceSelection::SelectVertexOneRings(TArrayView<const int> Vertices)
```

AST · строки 126–132

```
128 Перебор — for (int vid : Vertices)
130   Вызывает SelectVertexOneRing(vid)
```

<a id="sym-1437826"></a>

## UE::Geometry::FMeshFaceSelection::SelectEdgeTris

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 134 · function

```
void UE::Geometry::FMeshFaceSelection::SelectEdgeTris(int eid)
```

AST · строки 134–142

```
136 Объявляет — FIndex2i et = Mesh->GetEdgeT(eid);
137 Вызывает add(et.A)
138 Если (et.B != FDynamicMesh3::InvalidID)
140   Вызывает add(et.B)
```

<a id="sym-1437827"></a>

## UE::Geometry::FMeshFaceSelection::Deselect

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 145 · function

```
void UE::Geometry::FMeshFaceSelection::Deselect(int tid)
```

Передаёт управление remove с аргументами tid. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает remove(tid)
```

<a id="sym-1437828"></a>

## UE::Geometry::FMeshFaceSelection::Deselect

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 149 · function

```
void UE::Geometry::FMeshFaceSelection::Deselect(TArrayView<const int> Triangles)
```

AST · строки 149–155

```
151 Перебор — for (int TID : Triangles)
153   Вызывает remove(TID)
```

<a id="sym-1437829"></a>

## UE::Geometry::FMeshFaceSelection::Deselect

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 158 · function

```
void UE::Geometry::FMeshFaceSelection::Deselect(const EnumerableType & Enumerable)
```

AST · строки 158–164

```
160 Перебор — for (int32 tid : Enumerable)
162   Вызывает remove(tid)
```

<a id="sym-1437830"></a>

## UE::Geometry::FMeshFaceSelection::DeselectAll

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 166 · function

```
void UE::Geometry::FMeshFaceSelection::DeselectAll()
```

Передаёт управление Selected.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает Selected.Empty()
```

<a id="sym-1437831"></a>

## UE::Geometry::FMeshFaceSelection::SelectGroup

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 172 · function

```
void UE::Geometry::FMeshFaceSelection::SelectGroup(int gid)
```

AST · строки 172–182

```
174 Объявляет — int NT = Mesh->MaxTriangleID();
175 Цикл — for (int tid = 0; tid < NT; ++tid)
177   Если (Mesh->IsTriangle(tid) && Mesh->GetTriangleGroup(tid) == gid)
179     Вызывает add(tid)
```

<a id="sym-1437832"></a>

## UE::Geometry::FMeshFaceSelection::SelectGroupInverse

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 183 · function

```
void UE::Geometry::FMeshFaceSelection::SelectGroupInverse(int gid)
```

AST · строки 183–193

```
185 Объявляет — int NT = Mesh->MaxTriangleID();
186 Цикл — for (int tid = 0; tid < NT; ++tid)
188   Если (Mesh->IsTriangle(tid) && Mesh->GetTriangleGroup(tid) != gid)
190     Вызывает add(tid)
```

<a id="sym-1437833"></a>

## UE::Geometry::FMeshFaceSelection::DeselectGroup

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 194 · function

```
void UE::Geometry::FMeshFaceSelection::DeselectGroup(int gid)
```

AST · строки 194–205

```
197 Объявляет — int NT = Mesh->MaxTriangleID();
198 Цикл — for (int tid = 0; tid < NT; ++tid)
200   Если (Mesh->IsTriangle(tid) && Mesh->GetTriangleGroup(tid) == gid)
202     Вызывает remove(tid)
```

<a id="sym-1437834"></a>

## UE::Geometry::FMeshFaceSelection::SetDifference

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 211 · function

```
void UE::Geometry::FMeshFaceSelection::SetDifference(const EnumerableType & SubtractSet,StorageType & DifferenceStorage) const
```

AST · строки 211–220

```
213 Перебор — for ( int32 tid : Selected )
215   Если (SubtractSet.Contains(tid) == false)
217     Вызывает DifferenceStorage.Add(tid)
```

<a id="sym-1437835"></a>

## UE::Geometry::FMeshFaceSelection::SetIntersection

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 226 · function

```
void UE::Geometry::FMeshFaceSelection::SetIntersection(const EnumerableType & IntersectSet,StorageType & IntersectionStorage) const
```

AST · строки 226–235

```
228 Перебор — for (int32 tid : Selected)
230   Если (IntersectSet.Contains(tid))
232     Вызывает IntersectionStorage.Add(tid)
```

<a id="sym-1437836"></a>

## UE::Geometry::FMeshFaceSelection::AsSet

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 237 · function

```
const TSet<int> & UE::Geometry::FMeshFaceSelection::AsSet() const
```

Границы Ctags · строки 237–240

```
239 Возвращает Selected
```

<a id="sym-1437837"></a>

## UE::Geometry::FMeshFaceSelection::AsArray

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 241 · function

```
TArray<int> UE::Geometry::FMeshFaceSelection::AsArray() const
```

Возвращает результат Selected.Array без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает Selected.Array()
```

<a id="sym-1437838"></a>

## UE::Geometry::FMeshFaceSelection::AsBitArray

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 245 · function

```
TBitArray<FDefaultBitArrayAllocator> UE::Geometry::FMeshFaceSelection::AsBitArray() const
```

AST · строки 245–253

```
247 Объявляет — TBitArray<FDefaultBitArrayAllocator> Bitmap(false, Mesh->MaxTriangleID());
248 Перебор — for (int tid : Selected)
250   Записывает в Bitmap[tid] значение true
252 Возвращает Bitmap
```

<a id="sym-1437839"></a>

## UE::Geometry::FMeshFaceSelection::IsSelectionBoundaryEdge

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 258 · function

```
TPair<bool,bool> UE::Geometry::FMeshFaceSelection::IsSelectionBoundaryEdge(int32 eid) const
```

AST · строки 258–274

```
260 Если (Mesh->IsEdge(eid))
262   Объявляет — FIndex2i EdgeT = Mesh->GetEdgeT(eid);
263   Объявляет — bool bA = Selected.Contains(EdgeT.A);
264   Если (EdgeT.B == IndexConstants::InvalidID)
266     Возвращает TPair<bool, bool>(true, true)
268   Иначе
268     Если (Selected.Contains(EdgeT.B) != bA)
270       Возвращает TPair<bool, bool>(true, false)
273 Возвращает TPair<bool, bool>(false, false)
```

<a id="sym-1437840"></a>

## UE::Geometry::FMeshFaceSelection::FindNeighbourTris

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 280 · function

```
TArray<int> UE::Geometry::FMeshFaceSelection::FindNeighbourTris() const
```

AST · строки 280–295

```
282 Объявляет — TArray<int> result;
283 Перебор — for (int tid : Selected)
285   Объявляет — FIndex3i nbr_tris = Mesh->GetTriNeighbourTris(tid);
286   Цикл — for (int j = 0; j < 3; ++j)
288     Если (nbr_tris[j] != FDynamicMesh3::InvalidID && IsSelected(nbr_tris[j]) == false)
290       Вызывает result.Add(nbr_tris[j])
294 Возвращает result
```

<a id="sym-1437841"></a>

## UE::Geometry::FMeshFaceSelection::FindBorderTris

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 301 · function

```
TArray<int> UE::Geometry::FMeshFaceSelection::FindBorderTris() const
```

AST · строки 301–313

```
303 Объявляет — TArray<int> result;
304 Перебор — for (int tid : Selected)
306   Объявляет — FIndex3i nbr_tris = Mesh->GetTriNeighbourTris(tid);
307   Если (IsSelected(nbr_tris.A) == false || IsSelected(nbr_tris.B) == false || IsSelected(nbr_tris.C) == false)
309     Вызывает result.Add(tid)
312 Возвращает result
```

<a id="sym-1437842"></a>

## UE::Geometry::FMeshFaceSelection::ExpandToFaceNeighbours

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 316 · function

```
void UE::Geometry::FMeshFaceSelection::ExpandToFaceNeighbours(const TUniqueFunction<bool (int)> & FilterF=nullptr)
```

AST · строки 316–339

```
318 Объявляет — TArray<int> ToAdd;
320 Перебор — for (int tid : Selected)
321   Объявляет — FIndex3i nbr_tris = Mesh->GetTriNeighbourTris(tid);
322   Цикл — for (int j = 0; j < 3; ++j)
324     Если (FilterF && FilterF(nbr_tris[j]) == false)
326       Переходит к следующей итерации — continue;
328     Если (nbr_tris[j] != FDynamicMesh3::InvalidID && !IsSelected(nbr_tris[j]))
330       Вызывает ToAdd.Add(nbr_tris[j])
335 Перебор — for (int ID : ToAdd)
337   Вызывает add(ID)
```

<a id="sym-1437843"></a>

## UE::Geometry::FMeshFaceSelection::ExpandToFaceNeighbours

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 340 · function

```
void UE::Geometry::FMeshFaceSelection::ExpandToFaceNeighbours(int rounds,const TUniqueFunction<bool (int)> & FilterF=nullptr)
```

AST · строки 340–346

```
342 Цикл — for (int k = 0; k < rounds; ++k)
344   Вызывает ExpandToFaceNeighbours(FilterF)
```

<a id="sym-1437844"></a>

## UE::Geometry::FMeshFaceSelection::ExpandToOneRingNeighbours

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 356 · prototype

```
void UE::Geometry::FMeshFaceSelection::ExpandToOneRingNeighbours(const TUniqueFunction<bool (int)> & FilterF=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433875)

Комментарий исходника

```
Add all triangles in vertex one-rings of current selection to set.
 On a large selection this is quite expensive as we don't know the boundary,
 so we have to iterate over all selected triangles.
 
 Return false from FilterF to prevent triangles from being included.
```

<a id="sym-1437845"></a>

## UE::Geometry::FMeshFaceSelection::ExpandToOneRingNeighbours

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 365 · prototype

```
void UE::Geometry::FMeshFaceSelection::ExpandToOneRingNeighbours(int nRings,const TUniqueFunction<bool (int)> & FilterF=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433877)

Комментарий исходника

```
Expand selection by N vertex one-rings. This is *significantly* faster
 than calling ExpandToOnering() multiple times, because we can track
 the growing front and only check the new triangles.
 
 Return false from FilterF to prevent triangles from being included.
```

<a id="sym-1437846"></a>

## UE::Geometry::FMeshFaceSelection::ContractBorderByOneRingNeighbours

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 374 · prototype

```
void UE::Geometry::FMeshFaceSelection::ContractBorderByOneRingNeighbours(int NumRings=1,bool bContractFromMeshBoundary=false,const TUniqueFunction<bool (int)> & FilterF=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433879)

Комментарий исходника

```
remove all triangles in vertex one-rings of current selection to set.
 On a large selection this is quite expensive as we don't know the boundary,
 so we have to iterate over all selected triangles.
 
 Return false from FilterF to prevent triangles from being deselected.
```

<a id="sym-1437847"></a>

## UE::Geometry::FMeshFaceSelection::FloodFill

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 380 · function

```
void UE::Geometry::FMeshFaceSelection::FloodFill(int tSeed,const TUniqueFunction<bool (int)> & TriFilterF=nullptr,const TUniqueFunction<bool (int)> & EdgeFilterF=nullptr)
```

AST · строки 380–384

```
382 Объявляет — TArray<int> Seeds = { tSeed };
383 Вызывает FloodFill(Seeds, TriFilterF, EdgeFilterF)
```

<a id="sym-1437848"></a>

## UE::Geometry::FMeshFaceSelection::FloodFill

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 389 · function

```
void UE::Geometry::FMeshFaceSelection::FloodFill(const TArray<int> & Seeds,const TUniqueFunction<bool (int)> & TriFilterF=nullptr,const TUniqueFunction<bool (int)> & EdgeFilterF=nullptr)
```

AST · строки 389–423

```
391 Объявляет — TDynamicVector<int> stack(Seeds);
392 Перебор — for (int Seed : Seeds)
394   Вызывает add(Seed)
396 Цикл с условием — while (stack.Num() > 0)
398   Объявляет — int TID = stack.Back();
399   Вызывает stack.PopBack()
401   Объявляет — FIndex3i nbrs = Mesh->GetTriNeighbourTris(TID);
402   Цикл — for (int j = 0; j < 3; ++j)
404     Объявляет — int nbr_tid = nbrs[j];
405     Если (nbr_tid == FDynamicMesh3::InvalidID || IsSelected(nbr_tid))
407       Переходит к следующей итерации — continue;
409     Если (TriFilterF && TriFilterF(nbr_tid) == false)
411       Переходит к следующей итерации — continue;
413     Объявляет — int EID = Mesh->GetTriEdge(TID, j);
414     Если (EdgeFilterF && EdgeFilterF(EID) == false)
416       Переходит к следующей итерации — continue;
418     Вызывает add(nbr_tid)
420     Вызывает stack.Add(nbr_tid)
```

<a id="sym-1437849"></a>

## UE::Geometry::FMeshFaceSelection::ClipFins

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 428 · function

```
bool UE::Geometry::FMeshFaceSelection::ClipFins(bool bClipLoners)
```

AST · строки 428–443

```
430 Объявляет — TArray<int> ToRemove;
431 Перебор — for (int tid : Selected)
433   Если (is_fin(tid, bClipLoners))
435     Вызывает ToRemove.Add(tid)
438 Перебор — for (int tid : ToRemove)
440   Вызывает remove(tid)
442 Возвращает ToRemove.Num() > 0
```

<a id="sym-1437850"></a>

## UE::Geometry::FMeshFaceSelection::FillEars

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 447 · function

```
bool UE::Geometry::FMeshFaceSelection::FillEars(bool bFillTinyHoles)
```

AST · строки 447–472

```
450 Объявляет — TArray<int> temp;
451 Перебор — for (int tid : Selected)
453   Объявляет — FIndex3i nbr_tris = Mesh->GetTriNeighbourTris(tid);
454   Цикл — for (int j = 0; j < 3; ++j)
456     Объявляет — int nbr_t = nbr_tris[j];
457     Если (IsSelected(nbr_t))
459       Переходит к следующей итерации — continue;
461     Если (is_ear(nbr_t, bFillTinyHoles))
463       Вызывает temp.Add(nbr_t)
467 Перебор — for (int tid : temp)
469   Вызывает add(tid)
471 Возвращает temp.Num() > 0
```

<a id="sym-1437851"></a>

## UE::Geometry::FMeshFaceSelection::LocalOptimize

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 475 · function

```
bool UE::Geometry::FMeshFaceSelection::LocalOptimize(bool bClipFins,bool bFillEars,bool bFillTinyHoles=true,bool bClipLoners=true,bool bRemoveBowties=false)
```

AST · строки 475–493

```
477 Объявляет — bool bModified = false;
478 Объявляет — bool done = false;
479 Объявляет — int count = 0;
480 Тело цикла — do
482   Объявляет — bool bDidClip = bClipFins && ClipFins(bClipLoners);
483   Объявляет — bool bDidEars = bFillEars && FillEars(bFillTinyHoles);
484   Объявляет — bool bDidBows = bRemoveBowties && remove_bowties();
485   Записывает в done значение !(bDidClip || bDidEars || bDidBows)
486   Записывает в bModified значение bModified || !done
480 Условие продолжения — (!done && count++ < 25)
488 Если (bRemoveBowties)
490   Вызывает remove_bowties()
492 Возвращает bModified
```

<a id="sym-1437852"></a>

## UE::Geometry::FMeshFaceSelection::LocalOptimize

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 495 · function

```
bool UE::Geometry::FMeshFaceSelection::LocalOptimize(bool bRemoveBowties=true)
```

Возвращает результат LocalOptimize с аргументами true, true, true, true, bRemoveBowties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает LocalOptimize(true, true, true, true, bRemoveBowties)
```

<a id="sym-1437853"></a>

## UE::Geometry::FMeshFaceSelection::RemoveBowties

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 508 · function

```
bool UE::Geometry::FMeshFaceSelection::RemoveBowties()
```

Возвращает результат remove_bowties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–510

```
509 Возвращает remove_bowties()
```

<a id="sym-1437854"></a>

## UE::Geometry::FMeshFaceSelection::remove_bowties

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 511 · function

```
bool UE::Geometry::FMeshFaceSelection::remove_bowties()
```

AST · строки 511–544

```
513 Объявляет — TSet<int> tempHash;
514 Объявляет — bool bModified = false;
515 Объявляет — bool done = false;
516 Объявляет — TSet<int> vertices;
517 Цикл с условием — while (!done)
519   Записывает в done значение true
520   Вызывает vertices.Empty()
521   Перебор — for (int tid : Selected)
523     Объявляет — FIndex3i tv = Mesh->GetTriangle(tid);
524     Вызывает vertices.Add(tv.A)
524     Вызывает vertices.Add(tv.B)
524     Вызывает vertices.Add(tv.C)
527   Перебор — for (int vid : vertices)
529     Если (is_bowtie_vtx(vid))
531       Вызывает Mesh->EnumerateVertexTriangles(vid, [&](int TID) { Deselect(TID); })
535       Записывает в done значение false
538   Если (done == false)
540     Записывает в bModified значение true
543 Возвращает bModified
```

<a id="sym-1437855"></a>

## UE::Geometry::FMeshFaceSelection::remove_bowties::__anon0ffa5b8a0202

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 532 · function

```
UE::Geometry::FMeshFaceSelection::remove_bowties::__anon0ffa5b8a0202(int TID)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [&]
533 Вызывает Deselect(TID)
```

<a id="sym-1437856"></a>

## UE::Geometry::FMeshFaceSelection::is_bowtie_vtx

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 547 · function

```
bool UE::Geometry::FMeshFaceSelection::is_bowtie_vtx(int vid) const
```

AST · строки 547–571

```
549 Объявляет — int border_edges = 0;
550 Перебор — for (int eid : Mesh->VtxEdgesItr(vid))
552   Объявляет — FIndex2i et = Mesh->GetEdgeT(eid);
553   Если (et.B != FDynamicMesh3::InvalidID)
555     Объявляет — bool in_a = IsSelected(et.A);
556     Объявляет — bool in_b = IsSelected(et.B);
557     Если (in_a != in_b)
559       Операция — border_edges++
562   Иначе
564     Если (IsSelected(et.A))
566       Операция — border_edges++
570 Возвращает border_edges > 2
```

<a id="sym-1437857"></a>

## UE::Geometry::FMeshFaceSelection::count_nbrs

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 573 · function

```
void UE::Geometry::FMeshFaceSelection::count_nbrs(int tid,int & nbr_in,int & nbr_out,int & bdry_e) const
```

AST · строки 573–593

```
575 Объявляет — FIndex3i nbr_tris = Mesh->GetTriNeighbourTris(tid);
576 Записывает в nbr_in значение 0
576 Записывает в nbr_out значение 0
576 Записывает в bdry_e значение 0
577 Цикл — for ( int j = 0; j < 3; ++j )
579   Объявляет — int nbr_t = nbr_tris[j];
580   Если (nbr_t == FDynamicMesh3::InvalidID)
582     Операция — bdry_e++
584   Иначе
584     Если (IsSelected(nbr_t) == true)
586       Операция — nbr_in++
588     Иначе
590       Операция — nbr_out++
```

<a id="sym-1437858"></a>

## UE::Geometry::FMeshFaceSelection::is_ear

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 594 · function

```
bool UE::Geometry::FMeshFaceSelection::is_ear(int tid,bool include_tiny_holes) const
```

AST · строки 594–618

```
596 Если (IsSelected(tid) == true)
598   Возвращает false
600 Объявляет — int nbr_in, nbr_out, bdry_e;
601 Вызывает count_nbrs(tid, nbr_in, nbr_out, bdry_e)
602 Если (bdry_e == 2 && nbr_in == 1)
604   Возвращает true
606 Иначе
606   Если (nbr_in == 2)
608     Если (bdry_e == 1 || nbr_out == 1)
610       Возвращает true
613   Иначе
613     Если (include_tiny_holes && nbr_in == 3)
615       Возвращает true
617 Возвращает false
```

<a id="sym-1437859"></a>

## UE::Geometry::FMeshFaceSelection::is_fin

Source/Runtime/GeometryCore/Public/Selections/MeshFaceSelection.h, строка 619 · function

```
bool UE::Geometry::FMeshFaceSelection::is_fin(int tid,bool include_loners) const
```

AST · строки 619–629

```
621 Если (IsSelected(tid) == false)
623   Возвращает false
625 Объявляет — int nbr_in, nbr_out, bdry_e;
626 Вызывает count_nbrs(tid, nbr_in, nbr_out, bdry_e)
627 Возвращает (nbr_in == 1 && nbr_out == 2) || (include_loners == true && nbr_in == 0 && nbr_out == 3)
```

<a id="sym-1437860"></a>

## UE::Geometry::FMeshVertexSelection::FMeshVertexSelection

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 26 · function

```
UE::Geometry::FMeshVertexSelection::FMeshVertexSelection(const FDynamicMesh3 * mesh)
```

Выполняет присваивание Mesh из mesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в Mesh значение mesh
```

<a id="sym-1437861"></a>

## UE::Geometry::FMeshVertexSelection::FMeshVertexSelection

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 32 · prototype

```
UE::Geometry::FMeshVertexSelection::FMeshVertexSelection(const FDynamicMesh3 * mesh,const FMeshFaceSelection & convertT)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433881)

Комментарий исходника

```
convert face selection to vertex selection.
```

<a id="sym-1437862"></a>

## UE::Geometry::FMeshVertexSelection::FMeshVertexSelection

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 35 · prototype

```
UE::Geometry::FMeshVertexSelection::FMeshVertexSelection(const FDynamicMesh3 * mesh,const FMeshEdgeSelection & convertE)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433882)

Комментарий исходника

```
convert edge selection to vertex selection.
```

<a id="sym-1437863"></a>

## UE::Geometry::FMeshVertexSelection::AsSet

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 38 · function

```
TSet<int> UE::Geometry::FMeshVertexSelection::AsSet() const
```

AST · строки 38–41

```
40 Возвращает Selected
```

<a id="sym-1437864"></a>

## UE::Geometry::FMeshVertexSelection::AsArray

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 42 · function

```
TArray<int> UE::Geometry::FMeshVertexSelection::AsArray() const
```

Возвращает результат Selected.Array без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Selected.Array()
```

<a id="sym-1437865"></a>

## UE::Geometry::FMeshVertexSelection::AsBitArray

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 46 · function

```
TBitArray<FDefaultBitArrayAllocator> UE::Geometry::FMeshVertexSelection::AsBitArray() const
```

AST · строки 46–54

```
48 Объявляет — TBitArray<FDefaultBitArrayAllocator> Bitmap(false, Mesh->MaxVertexID());
49 Перебор — for (int tid : Selected)
51   Записывает в Bitmap[tid] значение true
53 Возвращает Bitmap
```

<a id="sym-1437866"></a>

## UE::Geometry::FMeshVertexSelection::begin

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 63 · function

```
TSet<int>::TRangedForIterator UE::Geometry::FMeshVertexSelection::begin()
```

Возвращает результат Selected.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает Selected.begin()
```

<a id="sym-1437867"></a>

## UE::Geometry::FMeshVertexSelection::begin

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 64 · function

```
TSet<int>::TRangedForConstIterator UE::Geometry::FMeshVertexSelection::begin() const
```

Возвращает результат Selected.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает Selected.begin()
```

<a id="sym-1437868"></a>

## UE::Geometry::FMeshVertexSelection::end

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 65 · function

```
TSet<int>::TRangedForIterator UE::Geometry::FMeshVertexSelection::end()
```

Возвращает результат Selected.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает Selected.end()
```

<a id="sym-1437869"></a>

## UE::Geometry::FMeshVertexSelection::end

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 66 · function

```
TSet<int>::TRangedForConstIterator UE::Geometry::FMeshVertexSelection::end() const
```

Возвращает результат Selected.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает Selected.end()
```

<a id="sym-1437870"></a>

## UE::Geometry::FMeshVertexSelection::add

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 69 · function

```
void UE::Geometry::FMeshVertexSelection::add(int vID)
```

Передаёт управление Selected.Add с аргументами vID. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Selected.Add(vID)
```

<a id="sym-1437871"></a>

## UE::Geometry::FMeshVertexSelection::remove

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 73 · function

```
void UE::Geometry::FMeshVertexSelection::remove(int vID)
```

Передаёт управление Selected.Remove с аргументами vID. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Selected.Remove(vID)
```

<a id="sym-1437872"></a>

## UE::Geometry::FMeshVertexSelection::Num

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 79 · function

```
int UE::Geometry::FMeshVertexSelection::Num() const
```

Возвращает результат Selected.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Selected.Num()
```

<a id="sym-1437873"></a>

## UE::Geometry::FMeshVertexSelection::IsSelected

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 84 · function

```
bool UE::Geometry::FMeshVertexSelection::IsSelected(int vID) const
```

Возвращает результат Selected.Contains с аргументами vID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Selected.Contains(vID)
```

<a id="sym-1437874"></a>

## UE::Geometry::FMeshVertexSelection::Select

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 89 · function

```
void UE::Geometry::FMeshVertexSelection::Select(int vID)
```

AST · строки 89–96

```
91 Вызывает ensure(Mesh->IsVertex(vID))
92 Если (Mesh->IsVertex(vID))
94   Вызывает add(vID)
```

<a id="sym-1437875"></a>

## UE::Geometry::FMeshVertexSelection::Select

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 97 · function

```
void UE::Geometry::FMeshVertexSelection::Select(TArrayView<const int> Vertices)
```

AST · строки 97–106

```
99 Перебор — for (int VID : Vertices)
101   Если (Mesh->IsVertex(VID))
103     Вызывает add(VID)
```

<a id="sym-1437876"></a>

## UE::Geometry::FMeshVertexSelection::SelectByVertexID

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 112 · function

```
void UE::Geometry::FMeshVertexSelection::SelectByVertexID(PredicateFuncType PredicateFunc,bool bSelectTrue=true)
```

AST · строки 112–122

```
114 Объявляет — int32 NumV = Mesh->MaxVertexID();
115 Цикл — for (int32 vid = 0; vid < NumV; ++vid)
117   Если (Mesh->IsVertex(vid) && PredicateFunc(vid) == bSelectTrue)
119     Вызывает add(vid)
```

<a id="sym-1437877"></a>

## UE::Geometry::FMeshVertexSelection::SelectByPosition

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 128 · function

```
void UE::Geometry::FMeshVertexSelection::SelectByPosition(PredicateFuncType PredicateFunc,bool bSelectTrue=true)
```

AST · строки 128–138

```
130 Объявляет — int32 NumV = Mesh->MaxVertexID();
131 Цикл — for (int32 vid = 0; vid < NumV; ++vid)
133   Если (Mesh->IsVertex(vid) && PredicateFunc(Mesh->GetVertex(vid)) == bSelectTrue)
135     Вызывает add(vid)
```

<a id="sym-1437878"></a>

## UE::Geometry::FMeshVertexSelection::SelectTriangleVertices

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 141 · function

```
void UE::Geometry::FMeshVertexSelection::SelectTriangleVertices(TArrayView<const int> Triangles)
```

AST · строки 141–148

```
143 Перебор — for (int TID : Triangles)
145   Объявляет — FIndex3i tri = Mesh->GetTriangle(TID);
146   Вызывает add(tri.A)
146   Вызывает add(tri.B)
146   Вызывает add(tri.C)
```

<a id="sym-1437879"></a>

## UE::Geometry::FMeshVertexSelection::SelectTriangleVertices

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 149 · prototype

```
void UE::Geometry::FMeshVertexSelection::SelectTriangleVertices(const FMeshFaceSelection & Triangles)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433883)

<a id="sym-1437880"></a>

## UE::Geometry::FMeshVertexSelection::SelectInteriorVertices

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 156 · prototype

```
void UE::Geometry::FMeshVertexSelection::SelectInteriorVertices(const FMeshFaceSelection & triangles)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433884)

Комментарий исходника

```
for each vertex of input triangle set, select vertex if all
 one-ring triangles are contained in triangle set (ie vertex is not on boundary of triangle set).
```

<a id="sym-1437881"></a>

## UE::Geometry::FMeshVertexSelection::SelectConnectedBoundaryV

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 162 · function

```
void UE::Geometry::FMeshVertexSelection::SelectConnectedBoundaryV(int vSeed)
```

AST · строки 162–185

```
164 Если (!ensureMsgf(Mesh->IsBoundaryVertex(vSeed), TEXT("MeshConnectedComponents.FindConnectedBoundaryV: vSeed is not a boundary vertex")))
166   Завершает вызов без значения
169 Объявляет — TSet<int> &found = Selected;
170 Вызывает found.Add(vSeed)
171 Объявляет — TArray<int> queue;
172 Вызывает queue.Add(vSeed)
173 Цикл с условием — while (queue.Num() > 0)
175   Объявляет — int vid = queue.Pop(EAllowShrinking::No);
176   Перебор — for (int nbrid : Mesh->VtxVerticesItr(vid))
178     Если (Mesh->IsBoundaryVertex(nbrid) && found.Contains(nbrid) == false)
180       Вызывает found.Add(nbrid)
181       Вызывает queue.Add(nbrid)
```

<a id="sym-1437882"></a>

## UE::Geometry::FMeshVertexSelection::SelectEdgeVertices

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 188 · function

```
void UE::Geometry::FMeshVertexSelection::SelectEdgeVertices(TArrayView<const int> Edges)
```

AST · строки 188–195

```
190 Перебор — for (int EID : Edges)
192   Объявляет — FIndex2i ev = Mesh->GetEdgeV(EID);
193   Вызывает add(ev.A)
193   Вызывает add(ev.B)
```

<a id="sym-1437883"></a>

## UE::Geometry::FMeshVertexSelection::Deselect

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 198 · function

```
void UE::Geometry::FMeshVertexSelection::Deselect(int vID)
```

Передаёт управление remove с аргументами vID. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает remove(vID)
```

<a id="sym-1437884"></a>

## UE::Geometry::FMeshVertexSelection::Deselect

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 202 · function

```
void UE::Geometry::FMeshVertexSelection::Deselect(TArrayView<const int> Vertices)
```

AST · строки 202–208

```
204 Перебор — for (int VID : Vertices)
206   Вызывает remove(VID)
```

<a id="sym-1437885"></a>

## UE::Geometry::FMeshVertexSelection::DeselectEdge

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 209 · function

```
void UE::Geometry::FMeshVertexSelection::DeselectEdge(int eid)
```

AST · строки 209–213

```
211 Объявляет — FIndex2i ev = Mesh->GetEdgeV(eid);
212 Вызывает remove(ev.A)
212 Вызывает remove(ev.B)
```

<a id="sym-1437886"></a>

## UE::Geometry::FMeshVertexSelection::DeselectEdges

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 215 · function

```
void UE::Geometry::FMeshVertexSelection::DeselectEdges(TArrayView<const int> Edges)
```

AST · строки 215–222

```
217 Перебор — for (int EID : Edges)
219   Объявляет — FIndex2i ev = Mesh->GetEdgeV(EID);
220   Вызывает remove(ev.A)
220   Вызывает remove(ev.B)
```

<a id="sym-1437887"></a>

## UE::Geometry::FMeshVertexSelection::ExpandToOneRingNeighbours

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 232 · function

```
void UE::Geometry::FMeshVertexSelection::ExpandToOneRingNeighbours(const TUniqueFunction<bool (int)> & FilterF=nullptr)
```

AST · строки 232–255

```
234 Объявляет — TArray<int> temp;
236 Перебор — for (int vid : Selected)
238   Перебор — for (int nbr_vid : Mesh->VtxVerticesItr(vid))
240     Если (FilterF && FilterF(nbr_vid) == false)
242       Переходит к следующей итерации — continue;
244     Если (IsSelected(nbr_vid) == false)
246       Вызывает temp.Add(nbr_vid)
251 Перебор — for (int ID : temp)
253   Вызывает add(ID)
```

<a id="sym-1437888"></a>

## UE::Geometry::FMeshVertexSelection::ExpandToOneRingNeighbours

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 259 · function

```
void UE::Geometry::FMeshVertexSelection::ExpandToOneRingNeighbours(int nRings,const TUniqueFunction<bool (int)> & FilterF=nullptr)
```

AST · строки 259–265

```
261 Цикл — for (int k = 0; k < nRings; ++k)
263   Вызывает ExpandToOneRingNeighbours(FilterF)
```

<a id="sym-1437889"></a>

## UE::Geometry::FMeshVertexSelection::ContractByBorderVertices

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 272 · function

```
void UE::Geometry::FMeshVertexSelection::ContractByBorderVertices(int32 nRings=1)
```

AST · строки 272–298

```
275 Объявляет — TArray<int> BorderVertices;
276 Цикл — for (int32 k = 0; k < nRings; ++k)
278   Вызывает BorderVertices.Reset()
280   Перебор — for (int vid : Selected)
282     Объявляет — bool bAnyNeighbourDeselected = false;
283     Перебор — for (int nbr_vid : Mesh->VtxVerticesItr(vid))
285       Если (IsSelected(nbr_vid) == false)
287         Записывает в bAnyNeighbourDeselected значение true
288         Выходит из ближайшего цикла или switch — break;
291     Если (bAnyNeighbourDeselected)
293       Вызывает BorderVertices.Add(vid)
296   Вызывает Deselect(BorderVertices)
```

<a id="sym-1437890"></a>

## UE::Geometry::FMeshVertexSelection::FloodFill

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 305 · function

```
void UE::Geometry::FMeshVertexSelection::FloodFill(int vSeed,const TUniqueFunction<bool (int)> & VertIncludedF=nullptr)
```

AST · строки 305–309

```
307 Объявляет — TArray<int> Seeds = { vSeed };
308 Вызывает FloodFill(Seeds, VertIncludedF)
```

<a id="sym-1437891"></a>

## UE::Geometry::FMeshVertexSelection::FloodFill

Source/Runtime/GeometryCore/Public/Selections/MeshVertexSelection.h, строка 313 · function

```
void UE::Geometry::FMeshVertexSelection::FloodFill(const TArray<int> & Seeds,const TUniqueFunction<bool (int)> & VertIncludedF=nullptr)
```

AST · строки 313–335

```
315 Объявляет — TDynamicVector<int> stack(Seeds);
316 Перебор — for (int Seed : Seeds)
318   Вызывает add(Seed)
320 Цикл с условием — while (stack.Num() > 0)
322   Объявляет — int vID = stack.Back();
323   Вызывает stack.PopBack()
325   Перебор — for (int nbr_vid : Mesh->VtxVerticesItr(vID))
327     Если (IsSelected(nbr_vid) == true || (VertIncludedF && VertIncludedF(nbr_vid) == false))
329       Переходит к следующей итерации — continue;
331     Вызывает add(nbr_vid)
332     Вызывает stack.Add(nbr_vid)
```

<a id="sym-1437892"></a>

## UE::Solvers::TSparseMatrixAssembler::FTupleData::FTupleData

Source/Runtime/GeometryCore/Public/Solvers/MatrixInterfaces.h, строка 31 · function

```
UE::Solvers::TSparseMatrixAssembler::FTupleData::FTupleData(int32 IIn,int32 JIn,RealType ValueIn)
```

AST · строки 31–35

```
32 Инициализирует — : I(IIn) , J(JIn) , Value(ValueIn)
35 Пустое тело функции.
```

<a id="sym-1437893"></a>

## UE::Solvers::TSparseMatrixAssembler::__anon4a52df360102

Source/Runtime/GeometryCore/Public/Solvers/MatrixInterfaces.h, строка 43 · function

```
UE::Solvers::TSparseMatrixAssembler::__anon4a52df360102(const FTupleData* DataStart, int32 Num)
```

Лямбда AST · строки 43–53

```
42 Захват лямбды — [this]
44 Если (!AddEntryFunc)
46   Завершает вызов без значения
48 Цикл — for (int32 i = 0; i < Num; ++i)
50   Объявляет — const FTupleData& Tuple = DataStart[Num];
51   Вызывает AddEntryFunc(Tuple.I, Tuple.J, Tuple.Value)
```

<a id="sym-1437894"></a>

## UE::Geometry::TTridiagonalSolver::TTridiagonalSolver

Source/Runtime/GeometryCore/Public/Solvers/Tridiagonal.h, строка 27 · function

```
UE::Geometry::TTridiagonalSolver::TTridiagonalSolver(const TArray<T> & InA,const TArray<T> & InB,const TArray<T> & InC)
```

AST · строки 27–37

```
28 Инициализирует — : A(InA) , B(InB) , C(InC) , N(A.Num())
33 Вызывает check(B.Num() == N)
34 Вызывает check(C.Num() == N)
35 Вызывает D.SetNum(N-1)
36 Вызывает Prepare()
```

<a id="sym-1437895"></a>

## UE::Geometry::TTridiagonalSolver::Solve

Source/Runtime/GeometryCore/Public/Solvers/Tridiagonal.h, строка 44 · function

```
bool UE::Geometry::TTridiagonalSolver::Solve(TArray<T> & Rhs,TArray<T> & X)
```

AST · строки 44–72

```
46 Если (!bInvertible)
48   Возвращает false
51 Обновляет Rhs[0] операцией /= с B[0]
52 Цикл — for (size_t I=1; I<N; ++I)
54   Объявляет — const T Divisor = B[I] - A[I] * D[I-1];
55   Если (FMath::Abs(Divisor) < T(UE_SMALL_NUMBER))
57     Возвращает false
59   Записывает в Rhs[I] значение (Rhs[I] - A[I] * Rhs[I-1]) / Divisor
62 Записывает в X[N-1] значение Rhs[N-1]
63 Цикл — for (size_t I=N-2; ; --I)
65   Записывает в X[I] значение Rhs[I] - D[I] * X[I+1]
66   Если (I==0)
68     Выходит из ближайшего цикла или switch — break;
71 Возвращает true
```

<a id="sym-1437896"></a>

## UE::Geometry::TTridiagonalSolver::Prepare

Source/Runtime/GeometryCore/Public/Solvers/Tridiagonal.h, строка 76 · function

```
void UE::Geometry::TTridiagonalSolver::Prepare()
```

AST · строки 76–95

```
78 Записывает в bInvertible значение false
79 Если (FMath::Abs(B[0]) < T(UE_SMALL_NUMBER))
81   Завершает вызов без значения
84 Записывает в D[0] значение C[0] / B[0]
85 Цикл — for (size_t I=1; I<N-1; ++I)
87   Объявляет — const T Divisor = B[I] - A[I] * D[I-1];
88   Если (FMath::Abs(Divisor) < T(UE_SMALL_NUMBER))
90     Завершает вызов без значения
92   Записывает в D[I] значение C[I] / Divisor
94 Записывает в bInvertible значение true
```

<a id="sym-1437897"></a>

## UE::Geometry::TBlockData3::TBlockData3

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 30 · function

```
UE::Geometry::TBlockData3::TBlockData3()
```

AST · строки 30–32

```
31 Инициализирует — :Id(-1)
32 Пустое тело функции.
```

<a id="sym-1437898"></a>

## UE::Geometry::TBlockData3::TBlockData3

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 34 · function

```
UE::Geometry::TBlockData3::TBlockData3(const ElemType & Value,const int32 ID)
```

AST · строки 34–38

```
35 Инициализирует — :Id(ID)
37 Вызывает Reset(Value)
```

<a id="sym-1437899"></a>

## UE::Geometry::TBlockData3::Reset

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 41 · function

```
void UE::Geometry::TBlockData3::Reset(const ElemType & Value)
```

AST · строки 41–47

```
43 Цикл — for (int32 k = 0, K = DataLayout::ElemCount; k < K; ++k)
45   Записывает в Data[k] значение Value
```

<a id="sym-1437900"></a>

## UE::Geometry::TBlockData3::At

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 50 · function

```
ElemType & UE::Geometry::TBlockData3::At(const int32 Index)
```

Границы Ctags · строки 50–54

```
52 Вызывает checkSlow(Index < DataLayout::ElemCount)
53 Возвращает Data[Index]
```

<a id="sym-1437901"></a>

## UE::Geometry::TBlockData3::At

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 56 · function

```
ElemType UE::Geometry::TBlockData3::At(const int32 Index) const
```

AST · строки 56–60

```
58 Вызывает checkSlow(Index < DataLayout::ElemCount)
59 Возвращает Data[Index]
```

<a id="sym-1437902"></a>

## UE::Geometry::TBlockData3::ModifyValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 63 · function

```
void UE::Geometry::TBlockData3::ModifyValue(const int32 Index,FuncType Func)
```

AST · строки 63–67

```
65 Объявляет — ElemType& Value = Data[Index];
66 Вызывает Func(Value)
```

<a id="sym-1437903"></a>

## UE::Geometry::TBlockData3::TBlockData3

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 85 · function

```
UE::Geometry::TBlockData3::TBlockData3(const ElemType & Value,const int32 ID)
```

AST · строки 85–89

```
86 Инициализирует — :Id(ID)
88 Вызывает Reset(Value)
```

<a id="sym-1437904"></a>

## UE::Geometry::TBlockData3::Reset

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 91 · function

```
void UE::Geometry::TBlockData3::Reset(const ElemType & Value)
```

Передаёт управление BitArray.Init с аргументами Value, DataLayout::ElemCount. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает BitArray.Init(Value, DataLayout::ElemCount)
```

<a id="sym-1437905"></a>

## UE::Geometry::TBlockData3::At

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 96 · function

```
FBitReference UE::Geometry::TBlockData3::At(int32 LocalIndex)
```

AST · строки 96–100

```
98 Вызывает checkSlow(LocalIndex < DataLayout::ElemCount)
99 Возвращает BitArray[LocalIndex]
```

<a id="sym-1437906"></a>

## UE::Geometry::TBlockData3::At

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 102 · function

```
bool UE::Geometry::TBlockData3::At(int32 LocalIndex) const
```

AST · строки 102–106

```
104 Вызывает checkSlow(LocalIndex < DataLayout::ElemCount)
105 Возвращает BitArray[LocalIndex]
```

<a id="sym-1437907"></a>

## UE::Geometry::TBlockData3::ModifyValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 109 · function

```
void UE::Geometry::TBlockData3::ModifyValue(const int32 Index,FuncType Func)
```

AST · строки 109–114

```
111 Объявляет — bool Value = BitArray[Index];
112 Вызывает Func(Value)
113 Записывает в BitArray[Index] значение Value
```

<a id="sym-1437908"></a>

## UE::Geometry::TBlockData3::TopologyUnion

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 117 · function

```
void UE::Geometry::TBlockData3::TopologyUnion(const TBlockData3<bool,BlockSize_> & OtherBlockData)
```

AST · строки 117–121

```
119 Объявляет — const auto& OtherBitArray = OtherBlockData.BitArray;
120 Вызывает BitArray.CombineWithBitwiseOR(OtherBitArray, EBitwiseOperatorFlags::MaintainSize)
```

<a id="sym-1437909"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::FBlock3::Reset

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 159 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::FBlock3::Reset(const ElemType & DefaultIn=(ElemType)0)
```

AST · строки 159–163

```
161 Вызывает BlockDataPtr.Reset()
162 Записывает в DefaultValue значение DefaultIn
```

<a id="sym-1437910"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::FBlock3::GetValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 166 · function

```
ElemType UE::Geometry::TBasicBlockedDenseGrid3::FBlock3::GetValue(const int32 & LocalIndex) const
```

AST · строки 166–169

```
168 Возвращает (BlockDataPtr.IsValid()) ? BlockDataPtr->At(LocalIndex) : DefaultValue
```

<a id="sym-1437911"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::GetBlock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 187 · function

```
FBlock3 & UE::Geometry::TBasicBlockedDenseGrid3::GetBlock(int32 Index)
```

Возвращает результат индексирования Blocks значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Blocks.

Границы Ctags · строки 187–187

```
187 Возвращает Blocks[Index]
```

<a id="sym-1437912"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::GetBlock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 188 · function

```
const FBlock3 & UE::Geometry::TBasicBlockedDenseGrid3::GetBlock(int32 Index) const
```

Возвращает результат индексирования Blocks значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Blocks.

Границы Ctags · строки 188–188

```
188 Возвращает Blocks[Index]
```

<a id="sym-1437913"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::GetBlock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 191 · function

```
FBlock3 & UE::Geometry::TBasicBlockedDenseGrid3::GetBlock(int32 Index)
```

Границы Ctags · строки 191–191

```
191 Возвращает Blocks.GetData()[Index]
```

<a id="sym-1437914"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::GetBlock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 192 · function

```
const FBlock3 & UE::Geometry::TBasicBlockedDenseGrid3::GetBlock(int32 Index) const
```

Границы Ctags · строки 192–192

```
192 Возвращает Blocks.GetData()[Index]
```

<a id="sym-1437915"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::IsBlockAllocated

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 196 · function

```
bool UE::Geometry::TBasicBlockedDenseGrid3::IsBlockAllocated(const FBlock3 & Block) const
```

Возвращает результат Block.BlockDataPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает Block.BlockDataPtr.IsValid()
```

<a id="sym-1437916"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::IsBlockAllocated

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 201 · function

```
bool UE::Geometry::TBasicBlockedDenseGrid3::IsBlockAllocated(const int32 BlockIndex) const
```

AST · строки 201–205

```
203 Объявляет — const FBlock3& Block = GetBlock(BlockIndex);
204 Возвращает IsBlockAllocated(Block)
```

<a id="sym-1437917"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::TouchBlockData

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 208 · function

```
BlockData3Type & UE::Geometry::TBasicBlockedDenseGrid3::TouchBlockData(const int32 BlockIndex)
```

Границы Ctags · строки 208–217

```
210 Объявляет — FBlock3& Block = GetBlock(BlockIndex);
211 Если (!IsBlockAllocated(Block))
213   Объявляет — const ElemType& Value = Block.DefaultValue;
214   Записывает в Block.BlockDataPtr значение MakeUnique<BlockData3Type>(Value, BlockIndex)
216 Возвращает *Block.BlockDataPtr
```

<a id="sym-1437918"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::WriteValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 221 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::WriteValue(const int32 & BlockIndex,const int32 & LocalIndex,FuncType Func)
```

AST · строки 221–225

```
223 Объявляет — BlockData3Type& BlockData = TouchBlockData(BlockIndex);
224 Вызывает BlockData.ModifyValue(LocalIndex, Func)
```

<a id="sym-1437919"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::WriteValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 228 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::WriteValue(int32 I,int32 J,int32 K,FuncType Func)
```

AST · строки 228–233

```
230 Объявляет — int32 BlockIndex, LocalIndex;
231 Вызывает BlockedGrid3LayoutType::GetBlockAndLocalIndex(I, J, K, BlockIndex, LocalIndex)
232 Вызывает WriteValue(BlockIndex, LocalIndex, Func)
```

<a id="sym-1437920"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::WriteValueWithLock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 236 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::WriteValueWithLock(const int32 & BlockIndex,const int32 & LocalIndex,FuncType Func,FCriticalSection * CriticalSection)
```

AST · строки 236–240

```
238 Объявляет — FScopeLock Lock(CriticalSection);
239 Вызывает WriteValue(BlockIndex, LocalIndex, Func)
```

<a id="sym-1437921"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::ReadValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 244 · function

```
ElemType UE::Geometry::TBasicBlockedDenseGrid3::ReadValue(const int32 & BlockIndex,const int32 & LocalIndex) const
```

AST · строки 244–247

```
246 Возвращает GetBlock(BlockIndex).GetValue(LocalIndex)
```

<a id="sym-1437922"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::ReadValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 249 · function

```
ElemType UE::Geometry::TBasicBlockedDenseGrid3::ReadValue(int32 I,int32 J,int32 K) const
```

AST · строки 249–254

```
251 Объявляет — int32 BlockIndex, LocalIndex;
252 Вызывает BlockedGrid3LayoutType::GetBlockAndLocalIndex(I, J, K, BlockIndex, LocalIndex)
253 Возвращает ReadValue(BlockIndex, LocalIndex)
```

<a id="sym-1437923"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::ReadValueWithLock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 256 · function

```
ElemType UE::Geometry::TBasicBlockedDenseGrid3::ReadValueWithLock(const int32 & BlockIndex,const int32 & LocalIndex,FCriticalSection * CriticalSection)
```

AST · строки 256–260

```
258 Объявляет — FScopeLock Lock(CriticalSection);
259 Возвращает ReadValue(BlockIndex, LocalIndex)
```

<a id="sym-1437924"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::TBasicBlockedDenseGrid3

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 268 · function

```
UE::Geometry::TBasicBlockedDenseGrid3::TBasicBlockedDenseGrid3()
```

AST · строки 268–270

```
268 Инициализирует — : BlockedGrid3LayoutType(0,0,0)
269 Пустое тело функции.
```

<a id="sym-1437925"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::TBasicBlockedDenseGrid3

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 275 · function

```
UE::Geometry::TBasicBlockedDenseGrid3::TBasicBlockedDenseGrid3(int32 DimI,int32 DimJ,int32 DimK,ElemType InitialValue)
```

AST · строки 275–279

```
277 Записывает в DefaultValue значение InitialValue
278 Вызывает Resize(DimI, DimJ, DimK)
```

<a id="sym-1437926"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::Resize

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 285 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::Resize(int32 DimI,int32 DimJ,int32 DimK)
```

AST · строки 285–296

```
287 Вызывает BlockedGrid3LayoutType::Resize(DimI, DimJ, DimK)
288 Объявляет — const int32 NumBlocks = GetNumBlocks();
290 Вызывает Blocks.Reset()
291 Вызывает Blocks.SetNum(NumBlocks)
292 Цикл — for (int32 k = 0; k < NumBlocks; ++k)
294   Вызывает Blocks[k].Reset(DefaultValue)
```

<a id="sym-1437927"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::Reset

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 301 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::Reset()
```

Передаёт управление Reset с аргументами BlockedGrid3LayoutType::Dimensions.X, BlockedGrid3LayoutType::Dimensions.Y, BlockedGrid3LayoutType::Dimensions.Z, DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает Reset(BlockedGrid3LayoutType::Dimensions.X, BlockedGrid3LayoutType::Dimensions.Y, BlockedGrid3LayoutType::Dimensions.Z, DefaultValue)
```

<a id="sym-1437928"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::Reset

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 310 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::Reset(int32 DimI,int32 DimJ,int32 DimK,ElemType InitialValue)
```

AST · строки 310–314

```
312 Записывает в DefaultValue значение InitialValue
313 Вызывает Resize(DimI, DimJ, DimK)
```

<a id="sym-1437929"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::GetValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 319 · function

```
ElemType UE::Geometry::TBasicBlockedDenseGrid3::GetValue(int32 I,int32 J,int32 K) const
```

Возвращает результат ReadValue с аргументами I, J, K. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает ReadValue(I, J, K)
```

<a id="sym-1437930"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::GetValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 327 · function

```
ElemType UE::Geometry::TBasicBlockedDenseGrid3::GetValue(const FVector3i & CellIJK) const
```

Возвращает результат ReadValue с аргументами CellIJK.X, CellIJK.Y, CellIJK.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает ReadValue(CellIJK.X, CellIJK.Y, CellIJK.Z)
```

<a id="sym-1437931"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::SetValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 336 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::SetValue(int32 I,int32 J,int32 K,ElemType NewValue)
```

AST · строки 336–339

```
338 Вызывает WriteValue(I, J, K, [NewValue](ElemType& GridValueInOut) { GridValueInOut = NewValue; })
```

<a id="sym-1437932"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::SetValue::__anon7f11de990102

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 338 · function

```
UE::Geometry::TBasicBlockedDenseGrid3::SetValue::__anon7f11de990102(ElemType& GridValueInOut)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — [NewValue]
338 Записывает в GridValueInOut значение NewValue
```

<a id="sym-1437933"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::SetValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 344 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::SetValue(const FVector3i & CellIJK,ElemType NewValue)
```

AST · строки 344–347

```
346 Вызывает WriteValue(CellIJK.X, CellIJK.Y, CellIJK.Z, [NewValue](ElemType& GridValueInOut) { GridValueInOut = NewValue; })
```

<a id="sym-1437934"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::SetValue::__anon7f11de990202

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 346 · function

```
UE::Geometry::TBasicBlockedDenseGrid3::SetValue::__anon7f11de990202(ElemType& GridValueInOut)
```

Лямбда AST · строки 346–346

```
346 Захват лямбды — [NewValue]
346 Записывает в GridValueInOut значение NewValue
```

<a id="sym-1437935"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::ProcessValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 357 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::ProcessValue(int32 I,int32 J,int32 K,ProcessFunc Func)
```

Передаёт управление WriteValue с аргументами I, J, K, Func. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает WriteValue(I, J, K, Func)
```

<a id="sym-1437936"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::ProcessValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 369 · function

```
void UE::Geometry::TBasicBlockedDenseGrid3::ProcessValue(const FVector3i & CellIJK,ProcessFunc Func)
```

Передаёт управление WriteValue с аргументами CellIJK.X, CellIJK.Y, CellIJK.Z, Func. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает WriteValue(CellIJK.X, CellIJK.Y, CellIJK.Z, Func)
```

<a id="sym-1437937"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::PreAllocateFromSourceGrid

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 383 · function

```
bool UE::Geometry::TBasicBlockedDenseGrid3::PreAllocateFromSourceGrid(const TBasicBlockedDenseGrid3<OtherElemType,BlockSize> & SourceGrid)
```

Возвращает результат AllocateTopologyUnionImpl с аргументами SourceGrid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает AllocateTopologyUnionImpl(SourceGrid)
```

<a id="sym-1437938"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::GetNumBlocks

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 389 · function

```
int32 UE::Geometry::TBasicBlockedDenseGrid3::GetNumBlocks() const
```

AST · строки 389–393

```
391 Объявляет — const FVector3i& BlockDims = BlockedGrid3LayoutType::GetBlockDimensions();
392 Возвращает BlockDims.X * BlockDims.Y * BlockDims.Z
```

<a id="sym-1437939"></a>

## UE::Geometry::TBasicBlockedDenseGrid3::AllocateTopologyUnionImpl

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 397 · function

```
bool UE::Geometry::TBasicBlockedDenseGrid3::AllocateTopologyUnionImpl(const OtherGridType & OtherGrid)
```

AST · строки 397–416

```
401 Если ((BlockedGrid3LayoutType::GetDimensions() != OtherGrid.GetDimensions()) || (BlockedGrid3LayoutType::GetBlockDimensions() != OtherGrid.GetBlockDimensions()))
403   Вызывает check(false)
404   Возвращает false
407 Объявляет — const int32 NumBlocks = GetNumBlocks();
408 Цикл — for (int32 k = 0; k < NumBlocks; ++k)
410   Если (OtherGrid.IsBlockAllocated(k))
412     Вызывает TouchBlockData(k)
415 Возвращает true
```

<a id="sym-1437940"></a>

## UE::Geometry::TBlockedGrid3::WriteBlockDefaultValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 449 · function

```
void UE::Geometry::TBlockedGrid3::WriteBlockDefaultValue(const int32 BlockIndex,FuncType Func,bool bDeallocateBock=true)
```

AST · строки 449–457

```
451 Объявляет — FBlock3& Block = BlockedDenseGridType::GetBlock(BlockIndex);
452 Вызывает Func(Block.DefaultValue)
453 Если (bDeallocateBock)
455   Вызывает Block.BlockDataPtr.Reset()
```

<a id="sym-1437941"></a>

## UE::Geometry::TBlockedGrid3::WriteBlockDefaultValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 460 · function

```
void UE::Geometry::TBlockedGrid3::WriteBlockDefaultValue(const FVector3i & BlockIJK,FuncType Func,bool bDeallocateBock=true)
```

AST · строки 460–464

```
462 Объявляет — const int32 BlockIndex = BlockedGrid3LayoutType::BlockIJKToBlockIndex(BlockIJK);
463 Вызывает WriteBlockDefaultValue(BlockIndex, Func, bDeallocateBock)
```

<a id="sym-1437942"></a>

## UE::Geometry::TBlockedGrid3::WriteBlockDefaultValueWithLock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 467 · function

```
void UE::Geometry::TBlockedGrid3::WriteBlockDefaultValueWithLock(const int32 BlockIndex,FuncType Func,FCriticalSection * CriticalSection,bool bDeallocateBock=true)
```

AST · строки 467–471

```
469 Объявляет — FScopeLock Lock(CriticalSection);
470 Вызывает WriteBlockDefaultValue(BlockIndex, Func, bDeallocateBock)
```

<a id="sym-1437943"></a>

## UE::Geometry::TBlockedGrid3::ReadBlockDefaultValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 476 · function

```
ElemType UE::Geometry::TBlockedGrid3::ReadBlockDefaultValue(const int32 & BlockIndex) const
```

AST · строки 476–479

```
478 Возвращает BlockedDenseGridType::GetBlock(BlockIndex).DefaultValue
```

<a id="sym-1437944"></a>

## UE::Geometry::TBlockedGrid3::ReadBlockDefaultValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 481 · function

```
ElemType UE::Geometry::TBlockedGrid3::ReadBlockDefaultValue(const FVector3i & BlockIJK) const
```

AST · строки 481–485

```
483 Объявляет — const int32 BlockIndex = BlockedGrid3LayoutType::BlockIJKToBlockIndex(BlockIJK);
484 Возвращает ReadBlockDefaultValue(BlockIndex)
```

<a id="sym-1437945"></a>

## UE::Geometry::TBlockedGrid3::TBlockedGrid3

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 491 · function

```
UE::Geometry::TBlockedGrid3::TBlockedGrid3()
```

AST · строки 491–493

```
491 Инициализирует — : BlockedDenseGridType()
492 Пустое тело функции.
```

<a id="sym-1437946"></a>

## UE::Geometry::TBlockedGrid3::TBlockedGrid3

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 498 · function

```
UE::Geometry::TBlockedGrid3::TBlockedGrid3(int32 DimI,int32 DimJ,int32 DimK,ElemType InitialValue)
```

AST · строки 498–501

```
499 Инициализирует — : BlockedDenseGridType(DimI, DimJ, DimK, InitialValue)
500 Пустое тело функции.
```

<a id="sym-1437947"></a>

## UE::Geometry::TBlockedGrid3::SetValueWithLock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 515 · function

```
void UE::Geometry::TBlockedGrid3::SetValueWithLock(int32 I,int32 J,int32 K,ElemType NewValue,CriticalSectionProviderType & CriticalSectionProvider)
```

AST · строки 515–521

```
517 Объявляет — int32 BlockIndex, LocalIndex;
518 Вызывает BlockedGrid3LayoutType::GetBlockAndLocalIndex(I, J, K, BlockIndex, LocalIndex)
519 Объявляет — FCriticalSection& CriticalSection = CriticalSectionProvider(BlockIndex);
520 Вызывает BlockedDenseGridType::WriteValueWithLock(BlockIndex, LocalIndex, [&NewValue](ElemType& Value){Value = NewValue;}, &CriticalSection)
```

<a id="sym-1437948"></a>

## UE::Geometry::TBlockedGrid3::SetValueWithLock::__anon7f11de990302

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 520 · function

```
UE::Geometry::TBlockedGrid3::SetValueWithLock::__anon7f11de990302(ElemType& Value)
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — [&NewValue]
520 Записывает в Value значение NewValue
```

<a id="sym-1437949"></a>

## UE::Geometry::TBlockedGrid3::SetValueWithLock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 532 · function

```
void UE::Geometry::TBlockedGrid3::SetValueWithLock(const FVector3i & CellIJK,ElemType NewValue,CriticalSectionProviderType CriticalSectionProvider)
```

Передаёт управление SetValueWithLock с аргументами CellIJK.X, CellIJK.Y, CellIJK.Z, NewValue, CriticalSectionProvider. Сам вызов записан как отдельная инструкция.

AST · строки 532–535

```
534 Вызывает SetValueWithLock(CellIJK.X, CellIJK.Y, CellIJK.Z, NewValue, CriticalSectionProvider)
```

<a id="sym-1437950"></a>

## UE::Geometry::TBlockedGrid3::ProcessValueWithLock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 544 · function

```
void UE::Geometry::TBlockedGrid3::ProcessValueWithLock(int32 I,int32 J,int32 K,ProcessFunc Func,CriticalSectionProviderType CriticalSectionProvider)
```

AST · строки 544–550

```
546 Объявляет — int32 BlockIndex, LocalIndex;
547 Вызывает BlockedGrid3LayoutType::GetBlockAndLocalIndex(I, J, K, BlockIndex, LocalIndex)
548 Объявляет — FCriticalSection& CriticalSection = CriticalSectionProvider(BlockIndex);
549 Вызывает BlockedDenseGridType::WriteValueWithLock(BlockIndex, LocalIndex, Func, &CriticalSection)
```

<a id="sym-1437951"></a>

## UE::Geometry::TBlockedGrid3::ProcessValueWithLock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 559 · function

```
void UE::Geometry::TBlockedGrid3::ProcessValueWithLock(const FVector3i & CellIJK,ProcessFunc Func,CriticalSectionProviderType CriticalSectionProvider)
```

Передаёт управление ProcessValueWithLock с аргументами CellIJK.X, CellIJK.Y, CellIJK.Z, Func, CriticalSectionProvider. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает ProcessValueWithLock(CellIJK.X, CellIJK.Y, CellIJK.Z, Func, CriticalSectionProvider)
```

<a id="sym-1437952"></a>

## UE::Geometry::TBlockedGrid3::GetNumBlocks

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 567 · function

```
int32 UE::Geometry::TBlockedGrid3::GetNumBlocks() const
```

AST · строки 567–571

```
569 Объявляет — const FVector3i& BlockDims = BlockedGrid3LayoutType::GetBlockDimensions();
570 Возвращает BlockDims.X * BlockDims.Y * BlockDims.Z
```

<a id="sym-1437953"></a>

## UE::Geometry::TBlockedGrid3::GetAllocatedConstBlocks

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 574 · function

```
TArray<const BlockData3Type * > UE::Geometry::TBlockedGrid3::GetAllocatedConstBlocks() const
```

AST · строки 574–586

```
576 Объявляет — TArray<const BlockData3Type*> Result;
577 Объявляет — const int32 NumBlocks = BlockedDenseGridType::GetNumBlocks();
578 Цикл — for (int32 i = 0; i < NumBlocks; ++i)
580   Если (BlockedDenseGridType::IsBlockAllocated(i))
582     Вызывает Result.Add(BlockedDenseGridType::Blocks[i].BlockDataPtr.Get())
585 Возвращает Result
```

<a id="sym-1437954"></a>

## UE::Geometry::TBlockedGrid3::GetAllocatedBlocks

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 589 · function

```
TArray<BlockData3Type * > UE::Geometry::TBlockedGrid3::GetAllocatedBlocks()
```

AST · строки 589–601

```
591 Объявляет — TArray<BlockData3Type*> Result;
592 Объявляет — const int32 NumBlocks = BlockedDenseGridType::GetNumBlocks();
593 Цикл — for (int32 i = 0; i < NumBlocks; ++i)
595   Если (BlockedDenseGridType::IsBlockAllocated(i))
597     Вызывает Result.Add(BlockedDenseGridType::Blocks[i].BlockDataPtr.Get())
600 Возвращает Result
```

<a id="sym-1437955"></a>

## UE::Geometry::TBlockedGrid3::GetAllocatedBlocks

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 604 · function

```
TArray<const BlockData3Type * > UE::Geometry::TBlockedGrid3::GetAllocatedBlocks() const
```

Возвращает результат GetAllocatedConstBlocks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает GetAllocatedConstBlocks()
```

<a id="sym-1437956"></a>

## UE::Geometry::TBlockedGrid3::IsBlockAllocated

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 613 · function

```
bool UE::Geometry::TBlockedGrid3::IsBlockAllocated(const FVector3i & BlockIJK) const
```

AST · строки 613–616

```
615 Возвращает GetBlockData(BlockIJK).IsValid()
```

<a id="sym-1437957"></a>

## UE::Geometry::TBlockedGrid3::TouchBlockData

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 622 · function

```
BlockData3Type & UE::Geometry::TBlockedGrid3::TouchBlockData(const FVector3i & BlockIJK)
```

Границы Ctags · строки 622–626

```
624 Объявляет — const int32 BlockIndex = BlockedGrid3LayoutType::BlockIJKToBlockIndex(BlockIJK);
625 Возвращает BlockedDenseGridType::TouchBlockData(BlockIndex)
```

<a id="sym-1437958"></a>

## UE::Geometry::TBlockedGrid3::GetBlockData

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 632 · function

```
TUniquePtr<BlockData3Type> & UE::Geometry::TBlockedGrid3::GetBlockData(const FVector3i & BlockIJK)
```

Границы Ctags · строки 632–636

```
634 Объявляет — const int32 BlockIndex = BlockedGrid3LayoutType::BlockIJKToBlockIndex(BlockIJK);
635 Возвращает GetBlockData(BlockIndex)
```

<a id="sym-1437959"></a>

## UE::Geometry::TBlockedGrid3::GetBlockData

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 642 · function

```
const TUniquePtr<BlockData3Type> & UE::Geometry::TBlockedGrid3::GetBlockData(const FVector3i & BlockIJK) const
```

Границы Ctags · строки 642–646

```
644 Объявляет — const int32 BlockIndex = BlockedGrid3LayoutType::BlockIJKToBlockIndex(BlockIJK);
645 Возвращает GetBlockData(BlockIndex)
```

<a id="sym-1437960"></a>

## UE::Geometry::TBlockedGrid3::GetBlockData

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 653 · function

```
TUniquePtr<BlockData3Type> & UE::Geometry::TBlockedGrid3::GetBlockData(int32 BlockIndex)
```

Границы Ctags · строки 653–656

```
655 Возвращает BlockedDenseGridType::GetBlock(BlockIndex).BlockDataPtr
```

<a id="sym-1437961"></a>

## UE::Geometry::TBlockedGrid3::GetBlockData

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 663 · function

```
const TUniquePtr<BlockData3Type> & UE::Geometry::TBlockedGrid3::GetBlockData(int32 BlockIndex) const
```

Границы Ctags · строки 663–666

```
665 Возвращает BlockedDenseGridType::GetBlock(BlockIndex).BlockDataPtr
```

<a id="sym-1437962"></a>

## UE::Geometry::TBlockedGrid3::GetBlockDefaultValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 676 · function

```
ElemType UE::Geometry::TBlockedGrid3::GetBlockDefaultValue(const FVector3i & BlockIJK) const
```

Возвращает результат ReadBlockDefaultValue с аргументами BlockIJK. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает ReadBlockDefaultValue(BlockIJK)
```

<a id="sym-1437963"></a>

## UE::Geometry::TBlockedGrid3::SetBlockDefaultValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 690 · function

```
void UE::Geometry::TBlockedGrid3::SetBlockDefaultValue(const FVector3i & BlockIJK,const ElemType & Value,bool bPruneBlock=true)
```

AST · строки 690–693

```
692 Вызывает WriteBlockDefaultValue(BlockIJK, [&Value](ElemType& oldValue){ oldValue = Value;}, bPruneBlock)
```

<a id="sym-1437964"></a>

## UE::Geometry::TBlockedGrid3::SetBlockDefaultValue::__anon7f11de990402

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 692 · function

```
UE::Geometry::TBlockedGrid3::SetBlockDefaultValue::__anon7f11de990402(ElemType& oldValue)
```

Лямбда AST · строки 692–692

```
692 Захват лямбды — [&Value]
692 Записывает в oldValue значение Value
```

<a id="sym-1437965"></a>

## UE::Geometry::TBlockedGrid3::ProcessBlockDefaultValue

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 705 · function

```
void UE::Geometry::TBlockedGrid3::ProcessBlockDefaultValue(const FVector3i & BlockIJK,ProcessFunc Func,bool bPruneBlock=true)
```

Передаёт управление WriteBlockDefaultValue с аргументами BlockIJK, Func, bPruneBlock. Сам вызов записан как отдельная инструкция.

AST · строки 705–708

```
707 Вызывает WriteBlockDefaultValue(BlockIJK, Func, bPruneBlock)
```

<a id="sym-1437966"></a>

## UE::Geometry::TBlockedDenseGrid3::GetBlockLock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 751 · function

```
FCriticalSection * UE::Geometry::TBlockedDenseGrid3::GetBlockLock(int32 Index)
```

AST · строки 751–751

```
751 Возвращает &BlockLocks[Index]
```

<a id="sym-1437967"></a>

## UE::Geometry::TBlockedDenseGrid3::GetBlockLock

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 754 · function

```
FCriticalSection * UE::Geometry::TBlockedDenseGrid3::GetBlockLock(int32 Index)
```

AST · строки 754–754

```
754 Возвращает &BlockLocks.GetData()[Index]
```

<a id="sym-1437968"></a>

## UE::Geometry::TBlockedDenseGrid3::WriteValueThreadSafe

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 758 · function

```
void UE::Geometry::TBlockedDenseGrid3::WriteValueThreadSafe(int32 I,int32 J,int32 K,FuncType Func)
```

AST · строки 758–763

```
760 Объявляет — int32 BlockIndex, LocalIndex;
761 Вызывает BlockedGrid3LayoutType::GetBlockAndLocalIndex(I, J, K, BlockIndex, LocalIndex)
762 Вызывает BlockedDenseGridType::WriteValueWithLock(BlockIndex, LocalIndex, Func, GetBlockLock(BlockIndex))
```

<a id="sym-1437969"></a>

## UE::Geometry::TBlockedDenseGrid3::ReadValueThreadSafe

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 766 · function

```
ElemType UE::Geometry::TBlockedDenseGrid3::ReadValueThreadSafe(int32 I,int32 J,int32 K)
```

AST · строки 766–771

```
768 Объявляет — int32 BlockIndex, LocalIndex;
769 Вызывает BlockedGrid3LayoutType::GetBlockAndLocalIndex(I, J, K, BlockIndex, LocalIndex)
770 Возвращает BlockedDenseGridType::ReadValueWithLock(BlockIndex, LocalIndex, GetBlockLock(BlockIndex))
```

<a id="sym-1437970"></a>

## UE::Geometry::TBlockedDenseGrid3::TBlockedDenseGrid3

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 778 · function

```
UE::Geometry::TBlockedDenseGrid3::TBlockedDenseGrid3()
```

AST · строки 778–780

```
778 Инициализирует — : BlockedDenseGridType()
779 Пустое тело функции.
```

<a id="sym-1437971"></a>

## UE::Geometry::TBlockedDenseGrid3::TBlockedDenseGrid3

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 785 · function

```
UE::Geometry::TBlockedDenseGrid3::TBlockedDenseGrid3(int32 DimI,int32 DimJ,int32 DimK,ElemType InitialValue)
```

AST · строки 785–789

```
787 Записывает в BlockedDenseGridType::DefaultValue значение InitialValue
788 Вызывает Resize(DimI, DimJ, DimK)
```

<a id="sym-1437972"></a>

## UE::Geometry::TBlockedDenseGrid3::Resize

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 795 · function

```
void UE::Geometry::TBlockedDenseGrid3::Resize(int32 DimI,int32 DimJ,int32 DimK)
```

AST · строки 795–802

```
797 Вызывает BlockedDenseGridType::Resize(DimI, DimJ, DimK)
799 Объявляет — const int32 NumBlocks = BlockedDenseGridType::GetNumBlocks();
800 Вызывает BlockLocks.Reset()
801 Вызывает BlockLocks.SetNum(NumBlocks)
```

<a id="sym-1437973"></a>

## UE::Geometry::TBlockedDenseGrid3::Reset

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 807 · function

```
void UE::Geometry::TBlockedDenseGrid3::Reset()
```

Передаёт управление Reset с аргументами BlockedGrid3LayoutType::Dimensions.X, BlockedGrid3LayoutType::Dimensions.Y, BlockedGrid3LayoutType::Dimensions.Z, BlockedDenseGridType::DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 807–810

```
809 Вызывает Reset(BlockedGrid3LayoutType::Dimensions.X, BlockedGrid3LayoutType::Dimensions.Y, BlockedGrid3LayoutType::Dimensions.Z, BlockedDenseGridType::DefaultValue)
```

<a id="sym-1437974"></a>

## UE::Geometry::TBlockedDenseGrid3::Reset

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 816 · function

```
void UE::Geometry::TBlockedDenseGrid3::Reset(int32 DimI,int32 DimJ,int32 DimK,ElemType InitialValue)
```

AST · строки 816–820

```
818 Записывает в BlockedDenseGridType::DefaultValue значение InitialValue
819 Вызывает Resize(DimI, DimJ, DimK)
```

<a id="sym-1437975"></a>

## UE::Geometry::TBlockedDenseGrid3::IsValidIndex

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 825 · function

```
bool UE::Geometry::TBlockedDenseGrid3::IsValidIndex(FVector3i CellIJK) const
```

Возвращает результат BlockedGrid3LayoutType::IsValidIJK с аргументами CellIJK. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–828

```
827 Возвращает BlockedGrid3LayoutType::IsValidIJK(CellIJK)
```

<a id="sym-1437976"></a>

## UE::Geometry::TBlockedDenseGrid3::GetValueThreadSafe

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 832 · function

```
ElemType UE::Geometry::TBlockedDenseGrid3::GetValueThreadSafe(int32 I,int32 J,int32 K)
```

Возвращает результат ReadValueThreadSafe с аргументами I, J, K. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает ReadValueThreadSafe(I, J, K)
```

<a id="sym-1437977"></a>

## UE::Geometry::TBlockedDenseGrid3::GetValueThreadSafe

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 840 · function

```
ElemType UE::Geometry::TBlockedDenseGrid3::GetValueThreadSafe(const FVector3i & CellIJK)
```

Возвращает результат ReadValueThreadSafe с аргументами CellIJK.X, CellIJK.Y, CellIJK.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 840–843

```
842 Возвращает ReadValueThreadSafe(CellIJK.X, CellIJK.Y, CellIJK.Z)
```

<a id="sym-1437978"></a>

## UE::Geometry::TBlockedDenseGrid3::SetValueThreadSafe

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 848 · function

```
void UE::Geometry::TBlockedDenseGrid3::SetValueThreadSafe(int32 I,int32 J,int32 K,ElemType NewValue)
```

AST · строки 848–851

```
850 Вызывает WriteValueThreadSafe(I, J, K, [NewValue](ElemType& GridValueInOut) { GridValueInOut = NewValue; })
```

<a id="sym-1437979"></a>

## UE::Geometry::TBlockedDenseGrid3::SetValueThreadSafe::__anon7f11de990502

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 850 · function

```
UE::Geometry::TBlockedDenseGrid3::SetValueThreadSafe::__anon7f11de990502(ElemType& GridValueInOut)
```

Лямбда AST · строки 850–850

```
850 Захват лямбды — [NewValue]
850 Записывает в GridValueInOut значение NewValue
```

<a id="sym-1437980"></a>

## UE::Geometry::TBlockedDenseGrid3::SetValueThreadSafe

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 856 · function

```
void UE::Geometry::TBlockedDenseGrid3::SetValueThreadSafe(const FVector3i & CellIJK,ElemType NewValue)
```

AST · строки 856–859

```
858 Вызывает WriteValueThreadSafe(CellIJK.X, CellIJK.Y, CellIJK.Z, [NewValue](ElemType& GridValueInOut) { GridValueInOut = NewValue; })
```

<a id="sym-1437981"></a>

## UE::Geometry::TBlockedDenseGrid3::SetValueThreadSafe::__anon7f11de990602

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 858 · function

```
UE::Geometry::TBlockedDenseGrid3::SetValueThreadSafe::__anon7f11de990602(ElemType& GridValueInOut)
```

Лямбда AST · строки 858–858

```
858 Захват лямбды — [NewValue]
858 Записывает в GridValueInOut значение NewValue
```

<a id="sym-1437982"></a>

## UE::Geometry::TBlockedDenseGrid3::ProcessValueThreadSafe

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 869 · function

```
void UE::Geometry::TBlockedDenseGrid3::ProcessValueThreadSafe(int32 I,int32 J,int32 K,ProcessFunc Func)
```

Передаёт управление WriteValueThreadSafe с аргументами I, J, K, Func. Сам вызов записан как отдельная инструкция.

AST · строки 869–872

```
871 Вызывает WriteValueThreadSafe(I, J, K, Func)
```

<a id="sym-1437983"></a>

## UE::Geometry::TBlockedDenseGrid3::ProcessValueThreadSafe

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 879 · function

```
void UE::Geometry::TBlockedDenseGrid3::ProcessValueThreadSafe(const FVector3i & CellIJK,ProcessFunc Func)
```

Передаёт управление WriteValueThreadSafe с аргументами CellIJK.X, CellIJK.Y, CellIJK.Z, Func. Сам вызов записан как отдельная инструкция.

AST · строки 879–882

```
881 Вызывает WriteValueThreadSafe(CellIJK.X, CellIJK.Y, CellIJK.Z, Func)
```

<a id="sym-1437984"></a>

## UE::Geometry::TBlockedDenseGrid3::ToIndex

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 885 · function

```
FVector3i UE::Geometry::TBlockedDenseGrid3::ToIndex(int64 LinearIndex) const
```

AST · строки 885–891

```
887 Объявляет — int32 x = (int32)(LinearIndex % (int64)BlockedGrid3LayoutType::Dimensions.X);
888 Объявляет — int32 y = (int32)((LinearIndex / (int64)BlockedGrid3LayoutType::Dimensions.X) % (int64)BlockedGrid3LayoutType::Dimensions.Y);
889 Объявляет — int32 z = (int32)(LinearIndex / ((int64)BlockedGrid3LayoutType::Dimensions.X * (int64)BlockedGrid3LayoutType::Dimensions.Y));
890 Возвращает FVector3i(x, y, z)
```

<a id="sym-1437985"></a>

## UE::Geometry::TBlockedDenseGrid3::ToLinear

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 893 · function

```
int64 UE::Geometry::TBlockedDenseGrid3::ToLinear(int32 X,int32 Y,int32 Z) const
```

AST · строки 893–896

```
895 Возвращает (int64)X + (int64)BlockedGrid3LayoutType::Dimensions.X * ((int64)Y + (int64)BlockedGrid3LayoutType::Dimensions.Y * (int64)Z)
```

<a id="sym-1437986"></a>

## UE::Geometry::TBlockedDenseGrid3::ToLinear

Source/Runtime/GeometryCore/Public/Spatial/BlockedDenseGrid3.h, строка 898 · function

```
int64 UE::Geometry::TBlockedDenseGrid3::ToLinear(const FVector3i & IJK) const
```

AST · строки 898–901

```
900 Возвращает (int64)IJK.X + (int64)BlockedGrid3LayoutType::Dimensions.X * ((int64)IJK.Y + (int64)BlockedGrid3LayoutType::Dimensions.Y * (int64)IJK.Z)
```

<a id="sym-1437987"></a>

## UE::Geometry::TBlockData3Layout::ToLocalIJK

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 26 · function

```
FVector3i UE::Geometry::TBlockData3Layout::ToLocalIJK(int32 LocalLinear)
```

AST · строки 26–33

```
29 Объявляет — const int32 i = LocalLinear % BlockSize;
30 Объявляет — const int32 j = (LocalLinear / BlockSize) % BlockSize;
31 Объявляет — const int32 k = LocalLinear / (BlockSize * BlockSize);
32 Возвращает FVector3i(i, j, k)
```

<a id="sym-1437988"></a>

## UE::Geometry::TBlockData3Layout::ToLinear

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 38 · function

```
int32 UE::Geometry::TBlockData3Layout::ToLinear(const int32 & LocalI,const int32 & LocalJ,const int32 & LocalK)
```

AST · строки 38–42

```
41 Возвращает LocalI + BlockSize * (LocalJ + BlockSize * LocalK)
```

<a id="sym-1437989"></a>

## UE::Geometry::TBlockedGrid3Layout::TBlockedGrid3Layout

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 57 · function

```
UE::Geometry::TBlockedGrid3Layout::TBlockedGrid3Layout()
```

AST · строки 57–60

```
58 Инициализирует — : BlockDimensions(FVector3i::Zero()) , Dimensions(FVector3i::Zero())
60 Пустое тело функции.
```

<a id="sym-1437990"></a>

## UE::Geometry::TBlockedGrid3Layout::TBlockedGrid3Layout

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 62 · function

```
UE::Geometry::TBlockedGrid3Layout::TBlockedGrid3Layout(int32 DimI,int32 DimJ,int32 DimK)
```

Передаёт управление Resize с аргументами DimI, DimJ, DimK. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Resize(DimI, DimJ, DimK)
```

<a id="sym-1437991"></a>

## UE::Geometry::TBlockedGrid3Layout::TBlockedGrid3Layout

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 67 · function

```
UE::Geometry::TBlockedGrid3Layout::TBlockedGrid3Layout(FVector3i Dims)
```

Передаёт управление Resize с аргументами Dims[0], Dims[1], Dims[2]. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Resize(Dims[0], Dims[1], Dims[2])
```

<a id="sym-1437992"></a>

## UE::Geometry::TBlockedGrid3Layout::Resize

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 75 · function

```
void UE::Geometry::TBlockedGrid3Layout::Resize(int32 DimI,int32 DimJ,int32 DimK)
```

AST · строки 75–84

```
77 Вызывает check((int64)DimI * (int64)DimJ * (int64)DimK < INT_MAX)
78 Объявляет — const int32 BlocksI = (DimI / BlockSize) + ( (DimI % BlockSize != 0) ? 1 : 0 );
79 Объявляет — const int32 BlocksJ = (DimJ / BlockSize) + ( (DimJ % BlockSize != 0) ? 1 : 0 );
80 Объявляет — const int32 BlocksK = (DimK / BlockSize) + ( (DimK % BlockSize != 0) ? 1 : 0 );
82 Записывает в BlockDimensions значение FVector3i(BlocksI, BlocksJ, BlocksK)
83 Записывает в Dimensions значение FVector3i(DimI, DimJ, DimK)
```

<a id="sym-1437993"></a>

## UE::Geometry::TBlockedGrid3Layout::GetDimensions

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 89 · function

```
const FVector3i & UE::Geometry::TBlockedGrid3Layout::GetDimensions() const
```

Границы Ctags · строки 89–92

```
91 Возвращает Dimensions
```

<a id="sym-1437994"></a>

## UE::Geometry::TBlockedGrid3Layout::GetBlockDimensions

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 97 · function

```
const FVector3i & UE::Geometry::TBlockedGrid3Layout::GetBlockDimensions() const
```

Границы Ctags · строки 97–100

```
99 Возвращает BlockDimensions
```

<a id="sym-1437995"></a>

## UE::Geometry::TBlockedGrid3Layout::Bounds

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 105 · function

```
FAxisAlignedBox3i UE::Geometry::TBlockedGrid3Layout::Bounds() const
```

Возвращает результат FAxisAlignedBox3i с аргументами { 0, 0, 0 }, { Dimensions[0], Dimensions[1], Dimensions[2] }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FAxisAlignedBox3i({ 0, 0, 0 }, { Dimensions[0], Dimensions[1], Dimensions[2] })
```

<a id="sym-1437996"></a>

## UE::Geometry::TBlockedGrid3Layout::BoundsInclusive

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 113 · function

```
FAxisAlignedBox3i UE::Geometry::TBlockedGrid3Layout::BoundsInclusive() const
```

Возвращает результат FAxisAlignedBox3i с аргументами { 0, 0, 0 }, { Dimensions[0] - 1, Dimensions[1] - 1, Dimensions[2]- 1 }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает FAxisAlignedBox3i({ 0, 0, 0 }, { Dimensions[0] - 1, Dimensions[1] - 1, Dimensions[2]- 1 })
```

<a id="sym-1437997"></a>

## UE::Geometry::TBlockedGrid3Layout::Size

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 123 · function

```
int64 UE::Geometry::TBlockedGrid3Layout::Size() const
```

AST · строки 123–126

```
125 Возвращает (int64)Dimensions[0] * (int64)Dimensions[1] * (int64)Dimensions[2]
```

<a id="sym-1437998"></a>

## UE::Geometry::TBlockedGrid3Layout::IsValidIJK

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 131 · function

```
bool UE::Geometry::TBlockedGrid3Layout::IsValidIJK(const FVector3i & IJK) const
```

AST · строки 131–135

```
133 Возвращает IJK[0] >= 0 && IJK[1] >= 0 && IJK[2] >= 0 && IJK[0] < Dimensions[0] && IJK[1] < Dimensions[1] && IJK[2] < Dimensions[2]
```

<a id="sym-1437999"></a>

## UE::Geometry::TBlockedGrid3Layout::IsValidBlockIJK

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 140 · function

```
bool UE::Geometry::TBlockedGrid3Layout::IsValidBlockIJK(const FVector3i & BlockIJK)
```

AST · строки 140–144

```
142 Возвращает BlockIJK[0] >= 0 && BlockIJK[1] >= 0 && BlockIJK[2] >= 0 && BlockIJK[0] < BlockDimensions[0] && BlockIJK[1] < BlockDimensions[1] && BlockIJK[2] < BlockDimensions[2]
```

<a id="sym-1438000"></a>

## UE::Geometry::TBlockedGrid3Layout::IJKtoBlockIndex

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 149 · function

```
int32 UE::Geometry::TBlockedGrid3Layout::IJKtoBlockIndex(const FVector3i & IJK) const
```

AST · строки 149–153

```
151 Объявляет — const FVector3i BlockIJK(IJK[0] / BlockSize, IJK[1]/BlockSize, IJK[2]/BlockSize);
152 Возвращает BlockIJKToBlockIndex(BlockIJK)
```

