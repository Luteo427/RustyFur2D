# Записи 638001–639000

[По модулям](README.md) · [Предыдущий том](symbols-0638.md) · [Следующий том](symbols-0640.md)

<a id="sym-638001"></a>

## UE::Geometry::GetSelectionBoundaryVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2400 · function

```
bool UE::Geometry::GetSelectionBoundaryVertices(const FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,const FGeometrySelection & ReferenceSelection,TSet<int32> & BorderVidsOut,TSet<int32> & CurVerticesOut)
```

Границы Ctags · строки 2400–2514

```
2406 Объявляет — using namespace GeometrySelectionUtilLocals;
2408 Вызывает BorderVidsOut.Reset()
2409 Вызывает CurVerticesOut.Reset()
2411 Выбор ветви — switch (ReferenceSelection.ElementType)
2413   Ветка EGeometryElementType::Vertex
2414     Вызывает EnumerateVertexElementSelectionVertices(ReferenceSelection, Mesh, GroupTopology, [&CurVerticesOut](uint32 Vid) { CurVerticesOut.Add(Vid); })
2420     Перебор — for (int32 VertexID : CurVerticesOut)
2423       Объявляет — bool bIsBoundary = Mesh.IsBoundaryVertex(VertexID);
2424       Если (!bIsBoundary)
2426         Вызывает Mesh.EnumerateVertexVertices(VertexID, [&](int32 NbrVertexID) { if (!CurVerticesOut.Contains(NbrVertexID)) { bIsBoundary = true; } })
2435       Если (bIsBoundary)
2437         Вызывает BorderVidsOut.Add(VertexID)
2440     Выходит из ближайшего цикла или switch — break;
2441   Ветка EGeometryElementType::Edge
2445     Объявляет — TSet<int32> EdgeIDsInSelection;
2446     Вызывает EnumerateEdgeElementSelectionEdges(ReferenceSelection, Mesh, GroupTopology, [&EdgeIDsInSelection, &CurVerticesOut, &Mesh](uint32 Eid) { EdgeIDsInSelection.Add(Eid); FIndex2i EdgeV = Mesh.GetEdgeV(Eid); CurVerticesOut.Add(EdgeV.A); CurVerticesOut.Add(EdgeV.B); })
2454     Перебор — for (int32 VertexID : CurVerticesOut)
2456       Объявляет — bool bIsBoundary = Mesh.IsBoundaryVertex(VertexID);
2457       Если (!bIsBoundary)
2459         Вызывает Mesh.EnumerateVertexEdges(VertexID, [&EdgeIDsInSelection, &bIsBoundary](int32 EdgeID) { if (!EdgeIDsInSelection.Contains(EdgeID)) { bIsBoundary = true; } })
2468       Если (bIsBoundary)
2470         Вызывает BorderVidsOut.Add(VertexID)
2474     Выходит из ближайшего цикла или switch — break;
2475   Ветка EGeometryElementType::Face
2478     Объявляет — TSet<int32> TriangleIDsInSelection;
2479     Вызывает EnumerateFaceElementSelectionTriangles(ReferenceSelection, Mesh, GroupTopology, [&TriangleIDsInSelection, &CurVerticesOut, &Mesh](uint32 Tid) { TriangleIDsInSelection.Add(Tid); FIndex3i Triangle = Mesh.GetTriangle(Tid); CurVerticesOut.Add(Triangle.A); CurVerticesOut.Add(Triangle.B); CurVerticesOut.Add(Triangle.C); })
2488     Перебор — for (int32 VertexID : CurVerticesOut)
2490       Объявляет — bool bIsBoundary = Mesh.IsBoundaryVertex(VertexID);
2491       Если (!bIsBoundary)
2493         Вызывает Mesh.EnumerateVertexTriangles(VertexID, [&TriangleIDsInSelection, &bIsBoundary](int32 TriangleID) { if (!TriangleIDsInSelection.Contains(TriangleID)) { bIsBoundary = true; } })
2502       Если (bIsBoundary)
2504         Вызывает BorderVidsOut.Add(VertexID)
2508     Выходит из ближайшего цикла или switch — break;
2509   Ветка default
2510     Возвращает ensure(false)
2513 Возвращает true
```

<a id="sym-638002"></a>

## UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53902

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2415 · function

```
UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53902(uint32 Vid)
```

Лямбда AST · строки 2415–2417

```
2414 Захват лямбды — [&CurVerticesOut]
2416 Вызывает CurVerticesOut.Add(Vid)
```

<a id="sym-638003"></a>

## UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53a02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2427 · function

```
UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53a02(int32 NbrVertexID)
```

Лямбда AST · строки 2427–2432

```
2426 Захват лямбды — [&]
2428 Если (!CurVerticesOut.Contains(NbrVertexID))
2430   Записывает в bIsBoundary значение true
```

<a id="sym-638004"></a>

## UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53b02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2447 · function

```
UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53b02(uint32 Eid)
```

Лямбда AST · строки 2447–2452

```
2446 Захват лямбды — [&EdgeIDsInSelection, &CurVerticesOut, &Mesh]
2448 Вызывает EdgeIDsInSelection.Add(Eid)
2449 Объявляет — FIndex2i EdgeV = Mesh.GetEdgeV(Eid);
2450 Вызывает CurVerticesOut.Add(EdgeV.A)
2451 Вызывает CurVerticesOut.Add(EdgeV.B)
```

<a id="sym-638005"></a>

## UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53c02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2460 · function

```
UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53c02(int32 EdgeID)
```

Лямбда AST · строки 2460–2465

```
2459 Захват лямбды — [&EdgeIDsInSelection, &bIsBoundary]
2461 Если (!EdgeIDsInSelection.Contains(EdgeID))
2463   Записывает в bIsBoundary значение true
```

<a id="sym-638006"></a>

## UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53d02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2480 · function

```
UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53d02(uint32 Tid)
```

Лямбда AST · строки 2480–2486

```
2479 Захват лямбды — [&TriangleIDsInSelection, &CurVerticesOut, &Mesh]
2481 Вызывает TriangleIDsInSelection.Add(Tid)
2482 Объявляет — FIndex3i Triangle = Mesh.GetTriangle(Tid);
2483 Вызывает CurVerticesOut.Add(Triangle.A)
2484 Вызывает CurVerticesOut.Add(Triangle.B)
2485 Вызывает CurVerticesOut.Add(Triangle.C)
```

<a id="sym-638007"></a>

## UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53e02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2494 · function

```
UE::Geometry::GetSelectionBoundaryVertices::__anon90763ff53e02(int32 TriangleID)
```

Лямбда AST · строки 2494–2499

```
2493 Захват лямбды — [&TriangleIDsInSelection, &bIsBoundary]
2495 Если (!TriangleIDsInSelection.Contains(TriangleID))
2497   Записывает в bIsBoundary значение true
```

<a id="sym-638008"></a>

## UE::Geometry::GetSelectionBoundaryCorners

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2518 · function

```
bool UE::Geometry::GetSelectionBoundaryCorners(const FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,const FGeometrySelection & ReferenceSelection,TSet<int32> & BorderCornerIDsOut,TSet<int32> & CurCornerIDsOut)
```

Границы Ctags · строки 2518–2677

```
2524 Вызывает BorderCornerIDsOut.Reset()
2525 Вызывает CurCornerIDsOut.Reset()
2527 Если (!ensure(GroupTopology))
2529   Возвращает false
2532 Если (!ensure(ReferenceSelection.TopologyType == EGeometryTopologyType::Polygroup))
2540   Возвращает false
2543 Объявляет — TArray<int32> NbrArray;
2545 Выбор ветви — switch (ReferenceSelection.ElementType)
2547   Ветка EGeometryElementType::Vertex
2550     Перебор — for (uint64 ID : ReferenceSelection.Selection)
2552       Вызывает CurCornerIDsOut.Add(FGeoSelectionID(ID).TopologyID)
2556     Перебор — for (int32 CornerID : CurCornerIDsOut)
2559       Объявляет — bool bIsBoundary = Mesh.IsBoundaryVertex(GroupTopology->GetCornerVertexID(CornerID));
2560       Если (!bIsBoundary)
2562         Вызывает NbrArray.Reset()
2563         Вызывает GroupTopology->FindCornerNbrCorners(CornerID, NbrArray)
2564         Перебор — for (int32 NbrCornerID : NbrArray)
2566           Если (!CurCornerIDsOut.Contains(NbrCornerID))
2568             Записывает в bIsBoundary значение true
2569             Выходит из ближайшего цикла или switch — break;
2574       Если (bIsBoundary)
2576         Вызывает BorderCornerIDsOut.Add(CornerID)
2580     Выходит из ближайшего цикла или switch — break;
2581   Ветка EGeometryElementType::Edge
2584     Объявляет — TSet<int32> GroupEdgeIDsInSelection;
2585     Перебор — for (uint64 ID : ReferenceSelection.Selection)
2587       Объявляет — int32 GroupEdgeID = FGeoSelectionID(ID).TopologyID;
2588       Вызывает GroupEdgeIDsInSelection.Add(GroupEdgeID)
2590       Объявляет — const FGroupTopology::FGroupEdge& Edge = GroupTopology->Edges[GroupEdgeID];
2591       Если (Edge.EndpointCorners.A != IndexConstants::InvalidID)
2593         Вызывает CurCornerIDsOut.Add(Edge.EndpointCorners.A)
2595       Если (Edge.EndpointCorners.B != IndexConstants::InvalidID)
2597         Вызывает CurCornerIDsOut.Add(Edge.EndpointCorners.B)
2602     Перебор — for (int32 CornerID : CurCornerIDsOut)
2604       Объявляет — bool bIsBoundary = Mesh.IsBoundaryVertex(GroupTopology->GetCornerVertexID(CornerID));
2605       Если (!bIsBoundary)
2607         Вызывает NbrArray.Reset()
2608         Вызывает GroupTopology->FindCornerNbrEdges(CornerID, NbrArray)
2609         Перебор — for (int32 GroupEdgeID : NbrArray)
2611           Если (!GroupEdgeIDsInSelection.Contains(GroupEdgeID))
2613             Записывает в bIsBoundary значение true
2614             Выходит из ближайшего цикла или switch — break;
2619       Если (bIsBoundary)
2621         Вызывает BorderCornerIDsOut.Add(CornerID)
2625     Выходит из ближайшего цикла или switch — break;
2626   Ветка EGeometryElementType::Face
2629     Объявляет — TSet<int32> GroupsInSelection;
2630     Перебор — for (uint64 ID : ReferenceSelection.Selection)
2632       Объявляет — int32 GroupID = FGeoSelectionID(ID).TopologyID;
2633       Вызывает GroupsInSelection.Add(GroupID)
2634       Вызывает GroupTopology->ForGroupEdges(GroupID, [&](const FGroupTopology::FGroupEdge& Edge, int) { if (Edge.EndpointCorners.A != IndexConstants::InvalidID) { CurCornerIDsOut.Add(Edge.EndpointCorners.A); } if (Edge.EndpointCorners.B != IndexConstants::InvalidID) { CurCornerIDsOut.Add(Edge.EndpointCorners.B); } })
2648     Перебор — for (int32 CornerID : CurCornerIDsOut)
2650       Объявляет — bool bIsBoundary = Mesh.IsBoundaryVertex(GroupTopology->GetCornerVertexID(CornerID));
2651       Если (!bIsBoundary)
2653         Вызывает NbrArray.Reset()
2654         Вызывает GroupTopology->FindCornerNbrGroups(CornerID, NbrArray)
2655         Перебор — for (int32 Group : NbrArray)
2657           Если (!GroupsInSelection.Contains(Group))
2659             Записывает в bIsBoundary значение true
2660             Выходит из ближайшего цикла или switch — break;
2665       Если (bIsBoundary)
2667         Вызывает BorderCornerIDsOut.Add(CornerID)
2671     Выходит из ближайшего цикла или switch — break;
2672   Ветка default
2673     Возвращает ensure(false)
2676 Возвращает true
```

<a id="sym-638009"></a>

## UE::Geometry::GetSelectionBoundaryCorners::__anon90763ff53f02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2635 · function

```
UE::Geometry::GetSelectionBoundaryCorners::__anon90763ff53f02(const FGroupTopology::FGroupEdge& Edge, int)
```

Лямбда AST · строки 2635–2644

```
2634 Захват лямбды — [&]
2636 Если (Edge.EndpointCorners.A != IndexConstants::InvalidID)
2638   Вызывает CurCornerIDsOut.Add(Edge.EndpointCorners.A)
2640 Если (Edge.EndpointCorners.B != IndexConstants::InvalidID)
2642   Вызывает CurCornerIDsOut.Add(Edge.EndpointCorners.B)
```

<a id="sym-638010"></a>

## UE::Geometry::MakeBoundaryConnectedSelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2681 · function

```
bool UE::Geometry::MakeBoundaryConnectedSelection(const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,const FGeometrySelection & ReferenceSelection,TFunctionRef<bool (FGeoSelectionID)> SelectionIDPredicate,FGeometrySelection & BoundaryConnectedSelection)
```

Границы Ctags · строки 2681–2864

```
2688 Объявляет — using namespace GeometrySelectionUtilLocals;
2690 Если (BoundaryConnectedSelection.TopologyType == EGeometryTopologyType::Triangle)
2692   Объявляет — TSet<int32> BorderVertices;
2693   Объявляет — TSet<int32> CurVertices;
2694   Если (!GetSelectionBoundaryVertices(Mesh, GroupTopology, ReferenceSelection, BorderVertices, CurVertices))
2696     Возвращает false
2700   Если (BoundaryConnectedSelection.ElementType == EGeometryElementType::Vertex)
2702     Объявляет — TSet<int32> AdjacentVertices = BorderVertices;
2703     Перебор — for (int32 VertexID : BorderVertices)
2705       Вызывает Mesh.EnumerateVertexVertices(VertexID, [&](int32 NbrVertexID) { // filter out interior vertices, maybe should be a parameter if ( CurVertices.Contains(NbrVertexID) == false ) { AdjacentVertices.Add(NbrVertexID); } })
2714     Перебор — for (int32 VertexID : AdjacentVertices)
2716       Если (SelectionIDPredicate(FGeoSelectionID::MeshVertex(VertexID)))
2718         Вызывает BoundaryConnectedSelection.Selection.Add(FGeoSelectionID::MeshVertex(VertexID).Encoded())
2722   Иначе
2722     Если (BoundaryConnectedSelection.ElementType == EGeometryElementType::Edge)
2724       Объявляет — TSet<int32> AdjacentEdges;
2725       Перебор — for (int32 VertexID : BorderVertices)
2727         Перебор — for ( int32 EdgeID : Mesh.VtxEdgesItr(VertexID) )
2729           Вызывает AdjacentEdges.Add(EdgeID)
2732       Перебор — for (int32 EdgeID : AdjacentEdges)
2735         Объявляет — bool bShouldSelect = true;
2736         Вызывает Mesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&SelectionIDPredicate, &bShouldSelect](FMeshTriEdgeID TriEdgeID) { bShouldSelect = bShouldSelect && SelectionIDPredicate(FGeoSelectionID::MeshEdge(TriEdgeID)); })
2740         Если (bShouldSelect)
2743           Вызывает Mesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [&BoundaryConnectedSelection](FMeshTriEdgeID TriEdgeID) { BoundaryConnectedSelection.Selection.Add(FGeoSelectionID::MeshEdge(TriEdgeID).Encoded()); })
2750     Иначе
2750       Если (BoundaryConnectedSelection.ElementType == EGeometryElementType::Face)
2752         Объявляет — TSet<int32> AdjacentTriangles;
2753         Перебор — for (int32 VertexID : BorderVertices)
2755           Вызывает Mesh.EnumerateVertexTriangles(VertexID, [&](int32 NbrTriangleID) { AdjacentTriangles.Add(NbrTriangleID); })
2760         Перебор — for (int32 TriangleID : AdjacentTriangles)
2762           Если (SelectionIDPredicate(FGeoSelectionID::MeshTriangle(TriangleID)))
2764             Вызывает BoundaryConnectedSelection.Selection.Add(FGeoSelectionID::MeshTriangle(TriangleID).Encoded())
2768       Иначе
2770         Возвращает false
2772   Возвращает true
2774 Иначе
2774   Если ( BoundaryConnectedSelection.TopologyType == EGeometryTopologyType::Polygroup )
2776     Если (!ensure(GroupTopology != nullptr))
2778       Возвращает false
2781     Объявляет — TSet<int32> CurCornerIDs;
2782     Объявляет — TSet<int32> BorderCorners;
2784     Если (!GetSelectionBoundaryCorners(Mesh, GroupTopology, ReferenceSelection, BorderCorners, CurCornerIDs))
2786       Возвращает false
2789     Объявляет — TArray<int32> NbrArray;
2792     Если (BoundaryConnectedSelection.ElementType == EGeometryElementType::Vertex)
2794       Объявляет — TSet<int32> AdjacentCorners = BorderCorners;
2795       Перебор — for (int32 CornerID : BorderCorners)
2797         Вызывает NbrArray.Reset()
2798         Вызывает GroupTopology->FindCornerNbrCorners(CornerID, NbrArray)
2799         Перебор — for (int32 NbrCornerID : NbrArray)
2802           Если ( CurCornerIDs.Contains(NbrCornerID) == false )
2804             Вызывает AdjacentCorners.Add(NbrCornerID)
2808       Перебор — for (int32 CornerID : AdjacentCorners)
2810         Объявляет — FGeoSelectionID SelectionID( GroupTopology->GetCornerVertexID(CornerID), CornerID);
2811         Если (SelectionIDPredicate(SelectionID) )
2813           Вызывает BoundaryConnectedSelection.Selection.Add( SelectionID.Encoded() )
2817     Иначе
2817       Если (BoundaryConnectedSelection.ElementType == EGeometryElementType::Edge)
2819         Объявляет — TSet<int32> AdjacentEdges;
2820         Перебор — for (int32 CornerID : BorderCorners)
2822           Вызывает NbrArray.Reset()
2823           Вызывает GroupTopology->FindCornerNbrEdges(CornerID, NbrArray)
2824           Перебор — for (int32 NbrEdgeID : NbrArray)
2826             Вызывает AdjacentEdges.Add(NbrEdgeID)
2829         Перебор — for (int32 EdgeID : AdjacentEdges)
2831           Объявляет — FMeshTriEdgeID MeshEdgeID = Mesh.GetTriEdgeIDFromEdgeID(GroupTopology->GetGroupEdgeEdges(EdgeID)[0]);
2832           Объявляет — FGeoSelectionID SelectionID( MeshEdgeID.Encoded(), EdgeID);
2833           Если (SelectionIDPredicate(SelectionID) )
2835             Вызывает BoundaryConnectedSelection.Selection.Add( SelectionID.Encoded() )
2839       Иначе
2841         Объявляет — TSet<int32> AdjacentGroups;
2842         Перебор — for (int32 CornerID : BorderCorners)
2844           Вызывает NbrArray.Reset()
2845           Вызывает GroupTopology->FindCornerNbrGroups(CornerID, NbrArray)
2846           Перебор — for (int32 NbrGroupID : NbrArray)
2848             Вызывает AdjacentGroups.Add(NbrGroupID)
2851         Перебор — for (int32 GroupID : AdjacentGroups)
2853           Объявляет — FGeoSelectionID SelectionID( GroupTopology->GetGroupTriangles(GroupID)[0], GroupID);
2854           Если (SelectionIDPredicate(SelectionID) )
2856             Вызывает BoundaryConnectedSelection.Selection.Add( SelectionID.Encoded() )
2861     Возвращает true
2863 Возвращает false
```

<a id="sym-638011"></a>

## UE::Geometry::MakeBoundaryConnectedSelection::__anon90763ff54002

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2706 · function

```
UE::Geometry::MakeBoundaryConnectedSelection::__anon90763ff54002(int32 NbrVertexID)
```

Лямбда AST · строки 2706–2712

```
2705 Захват лямбды — [&]
2708 Если ( CurVertices.Contains(NbrVertexID) == false )
2710   Вызывает AdjacentVertices.Add(NbrVertexID)
```

<a id="sym-638012"></a>

## UE::Geometry::MakeBoundaryConnectedSelection::__anon90763ff54102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2737 · function

```
UE::Geometry::MakeBoundaryConnectedSelection::__anon90763ff54102(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 2737–2739

```
2736 Захват лямбды — [&SelectionIDPredicate, &bShouldSelect]
2738 Записывает в bShouldSelect значение bShouldSelect && SelectionIDPredicate(FGeoSelectionID::MeshEdge(TriEdgeID))
```

<a id="sym-638013"></a>

## UE::Geometry::MakeBoundaryConnectedSelection::__anon90763ff54202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2744 · function

```
UE::Geometry::MakeBoundaryConnectedSelection::__anon90763ff54202(FMeshTriEdgeID TriEdgeID)
```

Лямбда AST · строки 2744–2746

```
2743 Захват лямбды — [&BoundaryConnectedSelection]
2745 Вызывает BoundaryConnectedSelection.Selection.Add(FGeoSelectionID::MeshEdge(TriEdgeID).Encoded())
```

<a id="sym-638014"></a>

## UE::Geometry::MakeBoundaryConnectedSelection::__anon90763ff54302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2756 · function

```
UE::Geometry::MakeBoundaryConnectedSelection::__anon90763ff54302(int32 NbrTriangleID)
```

Лямбда AST · строки 2756–2758

```
2755 Захват лямбды — [&]
2757 Вызывает AdjacentTriangles.Add(NbrTriangleID)
```

<a id="sym-638015"></a>

## UE::Geometry::CombineSelectionInPlace

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2870 · function

```
bool UE::Geometry::CombineSelectionInPlace(FGeometrySelection & SelectionA,const FGeometrySelection & SelectionB,EGeometrySelectionCombineModes CombineMode)
```

Границы Ctags · строки 2870–2977

```
2875 Если (SelectionA.IsSameType(SelectionB) == false)
2877   Возвращает false
2880 Если (SelectionA.TopologyType == EGeometryTopologyType::Triangle)
2882   Если (CombineMode == EGeometrySelectionCombineModes::Add)
2884     Перебор — for (uint64 ItemB : SelectionB.Selection)
2886       Вызывает SelectionA.Selection.Add(ItemB)
2889   Иначе
2889     Если (CombineMode == EGeometrySelectionCombineModes::Subtract)
2891       Если (SelectionB.IsEmpty() == false)
2893         Перебор — for (uint64 ItemB : SelectionB.Selection)
2895           Вызывает SelectionA.Selection.Remove(ItemB)
2897         Вызывает SelectionA.Selection.Compact()
2900     Иначе
2900       Если (CombineMode == EGeometrySelectionCombineModes::Intersection)
2902         Объявляет — TArray<uint64, TInlineAllocator<32>> ToRemove;
2903         Перебор — for (uint64 ItemA : SelectionA.Selection)
2905           Если (!SelectionB.Selection.Contains(ItemA))
2907             Вызывает ToRemove.Add(ItemA)
2910         Если (ToRemove.Num() > 0)
2912           Перебор — for (uint64 ItemA : ToRemove)
2914             Вызывает SelectionA.Selection.Remove(ItemA)
2916           Вызывает SelectionA.Selection.Compact()
2920   Возвращает true
2922 Иначе
2922   Если (SelectionA.TopologyType == EGeometryTopologyType::Polygroup)
2926     Если (CombineMode == EGeometrySelectionCombineModes::Add)
2928       Перебор — for (uint64 ItemB : SelectionB.Selection)
2930         Объявляет — uint64 FoundItemA;
2931         Если ( UE::Geometry::FindInSelectionByTopologyID(SelectionA, FGeoSelectionID(ItemB).TopologyID, FoundItemA) == false)
2933           Вызывает SelectionA.Selection.Add(ItemB)
2937     Иначе
2937       Если (CombineMode == EGeometrySelectionCombineModes::Subtract)
2939         Если (SelectionB.IsEmpty() == false)
2941           Перебор — for (uint64 ItemB : SelectionB.Selection)
2943             Объявляет — uint64 FoundItemA;
2944             Если (UE::Geometry::FindInSelectionByTopologyID(SelectionA, FGeoSelectionID(ItemB).TopologyID, FoundItemA))
2946               Вызывает SelectionA.Selection.Remove(FoundItemA)
2949           Вызывает SelectionA.Selection.Compact()
2952       Иначе
2952         Если (CombineMode == EGeometrySelectionCombineModes::Intersection)
2954           Объявляет — TArray<uint64, TInlineAllocator<32>> ToRemove;
2955           Перебор — for (uint64 ItemA : SelectionA.Selection)
2957             Объявляет — uint64 FoundItemB;
2958             Если (UE::Geometry::FindInSelectionByTopologyID(SelectionA, FGeoSelectionID(ItemA).TopologyID, FoundItemB) == false)
2960               Вызывает ToRemove.Add(ItemA)
2963           Если (ToRemove.Num() > 0)
2965             Перебор — for (uint64 ItemA : ToRemove)
2967               Вызывает SelectionA.Selection.Remove(ItemA)
2969             Вызывает SelectionA.Selection.Compact()
2973     Возвращает true
2976 Возвращает false
```

<a id="sym-638016"></a>

## UE::Geometry::GetTriangleSelectionFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 2981 · function

```
bool UE::Geometry::GetTriangleSelectionFrame(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,FFrame3d & SelectionFrameOut)
```

Границы Ctags · строки 2981–3076

```
2986 Если ( ensure( MeshSelection.TopologyType == EGeometryTopologyType::Triangle ) == false )
2988   Возвращает false
2991 Объявляет — FVector3d AccumulatedOrigin = FVector3d::Zero();
2992 Объявляет — FVector3d AccumulatedNormal = FVector3d::Zero();
2993 Объявляет — FVector3d AxisHint = FVector3d::Zero();
2994 Объявляет — double AccumWeight = 0;
2996 Если (MeshSelection.ElementType == EGeometryElementType::Face)
2998   Перебор — for (uint64 EncodedID : MeshSelection.Selection)
3000     Объявляет — int32 TriangleID = (int32)FGeoSelectionID(EncodedID).GeometryID;
3001     Если (Mesh.IsTriangle(TriangleID))
3003       Объявляет — FVector3d Normal, Centroid;
3003       Объявляет — double Area;
3004       Вызывает Mesh.GetTriInfo(TriangleID, Normal, Area, Centroid)
3005       Если (Normal.SquaredLength() > 0.9)
3007         Записывает в Area значение FMath::Max(Area, 0.000001)
3008         Обновляет AccumulatedOrigin операцией += с Area * Centroid
3009         Обновляет AccumulatedNormal операцией += с Area * Normal
3010         Обновляет AccumWeight операцией += с Area
3015 Иначе
3015   Если (MeshSelection.ElementType == EGeometryElementType::Edge)
3017     Перебор — for (uint64 EncodedID : MeshSelection.Selection)
3019       Объявляет — FMeshTriEdgeID TriEdgeID( FGeoSelectionID(EncodedID).GeometryID );
3020       Объявляет — int32 EdgeID = Mesh.IsTriangle(TriEdgeID.TriangleID) ? Mesh.GetTriEdge(TriEdgeID.TriangleID, TriEdgeID.TriEdgeIndex) : IndexConstants::InvalidID;
3021       Если ( Mesh.IsEdge(EdgeID) )
3023         Объявляет — FVector3d A, B;
3024         Вызывает Mesh.GetEdgeV(EdgeID, A, B)
3025         Обновляет AccumulatedOrigin операцией += с (A + B) * 0.5
3026         Обновляет AccumulatedNormal операцией += с Mesh.GetEdgeNormal(EdgeID)
3027         Обновляет AxisHint операцией += с Normalized(B - A)
3028         Обновляет AccumWeight операцией += с 1.0
3032   Иначе
3032     Если (MeshSelection.ElementType == EGeometryElementType::Vertex)
3034       Перебор — for (uint64 EncodedID : MeshSelection.Selection)
3036         Объявляет — int32 VertexID = (int32)FGeoSelectionID(EncodedID).GeometryID;
3037         Если (Mesh.IsVertex(VertexID))
3039           Обновляет AccumulatedOrigin операцией += с Mesh.GetVertex(VertexID)
3040           Обновляет AccumulatedNormal операцией += с FMeshNormals::ComputeVertexNormal(Mesh, VertexID)
3041           Обновляет AccumWeight операцией += с 1.0
3045     Иначе
3047       Возвращает false
3052 Записывает в SelectionFrameOut значение FFrame3d()
3053 Если (AccumWeight > 0)
3055   Обновляет AccumulatedOrigin операцией /= с (double)AccumWeight
3056   Вызывает Normalize(AccumulatedNormal)
3061   Если (1 - AccumulatedNormal.Dot(FVector3d::UnitZ()) < KINDA_SMALL_NUMBER)
3063     Записывает в SelectionFrameOut значение FFrame3d(AccumulatedOrigin, FQuaterniond::Identity())
3065   Иначе
3069     Объявляет — FVector3d FrameY = Normalized(AccumulatedNormal.Cross(FVector3d::UnitZ()));
3070     Объявляет — FVector3d FrameX = FrameY.Cross(AccumulatedNormal);
3071     Записывает в SelectionFrameOut значение FFrame3d(AccumulatedOrigin, FrameX, FrameY, AccumulatedNormal)
3075 Возвращает true
```

<a id="sym-638017"></a>

## UE::Geometry::TaperPerTriangleValues

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/GeometrySelectionUtil.cpp, строка 3078 · function

```
void UE::Geometry::TaperPerTriangleValues(const UE::Geometry::FDynamicMesh3 & Mesh,const TSet<int32> & TriangleROI,TFunction<int32 (int32)> ValueForTriangleFunc,TArray<int> & OutTriangleValues)
```

Границы Ctags · строки 3078–3157

```
3083 Объявляет — using namespace UE::Geometry;
3085 Вызывает OutTriangleValues.SetNum(Mesh.MaxTriangleID())
3086 Перебор — for (const int32 TriangleIndex : Mesh.TriangleIndicesItr())
3088   Если (Mesh.IsTriangle(TriangleIndex))
3090     Записывает в OutTriangleValues[TriangleIndex] значение ValueForTriangleFunc(TriangleIndex)
3095 Цикл — for (int32 TriangleID = 0; TriangleID < Mesh.MaxTriangleID(); ++TriangleID)
3097   Если (Mesh.IsTriangle(TriangleID))
3099     Объявляет — bool bTriangleShouldHaveLevel = true;
3101     Объявляет — const FIndex3i Tri = Mesh.GetTriangle(TriangleID);
3102     Цикл — for (int32 TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
3104       Объявляет — const int32 VertexID = Tri[TriVertIndex];
3105       Если (Mesh.IsBoundaryVertex(VertexID))
3107         Записывает в bTriangleShouldHaveLevel значение false
3108         Выходит из ближайшего цикла или switch — break;
3111       Перебор — for (const int32 IncidentEdgeID : Mesh.VtxEdgesItr(VertexID))
3113         Объявляет — const FIndex2i EdgeTriangles = Mesh.GetEdgeT(IncidentEdgeID);
3114         Если (!TriangleROI.Contains(EdgeTriangles[0]) || !TriangleROI.Contains(EdgeTriangles[1]))
3116           Записывает в bTriangleShouldHaveLevel значение false
3117           Выходит из ближайшего цикла или switch — break;
3122     Если (!bTriangleShouldHaveLevel)
3124       Записывает в OutTriangleValues[TriangleID] значение 0
3130 Объявляет — bool bChanged = true;
3131 Цикл с условием — while (bChanged)
3133   Записывает в bChanged значение false
3135   Перебор — for (int32 TriID : Mesh.TriangleIndicesItr())
3137     Объявляет — int32 LowestNeighborLevel = ValueForTriangleFunc(TriID);
3138     Объявляет — const FIndex3i Tri = Mesh.GetTriangle(TriID);
3139     Цикл — for (int32 TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
3141       Перебор — for (const int32 NeighborTri : Mesh.VtxTrianglesItr(Tri[TriVertIndex]))
3143         Если (Mesh.IsTriangle(NeighborTri) && TriangleROI.Contains(NeighborTri))
3145           Записывает в LowestNeighborLevel значение FMath::Min(LowestNeighborLevel, OutTriangleValues[NeighborTri])
3150     Если (OutTriangleValues[TriID] > LowestNeighborLevel + 1 && LowestNeighborLevel + 1 <= ValueForTriangleFunc(TriID))
3152       Записывает в OutTriangleValues[TriID] значение LowestNeighborLevel + 1
3153       Записывает в bChanged значение true
```

<a id="sym-638018"></a>

## UELocal::FindTriEdgeIndices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 13 · function

```
bool UELocal::FindTriEdgeIndices(const FIndex3i & Triangle,int32 EdgeVert0,int32 EdgeVert1,int32 & EdgeIndex0,int32 & EdgeIndex1,int32 & OtherIndex2)
```

AST · строки 13–35

```
18 Цикл — for (int32 j = 0; j < 3; ++j)
20   Если (Triangle[j] == EdgeVert0)
22     Если (Triangle[(j + 1) % 3] == EdgeVert1)
24       Записывает в EdgeIndex0 значение j
24       Записывает в EdgeIndex1 значение (j + 1) % 3
24       Записывает в OtherIndex2 значение (j + 2) % 3
25       Возвращает true
27     Иначе
27       Если (Triangle[(j + 2) % 3] == EdgeVert1)
29         Записывает в EdgeIndex0 значение j
29         Записывает в EdgeIndex1 значение (j + 2) % 3
29         Записывает в OtherIndex2 значение (j + 1) % 3
30         Возвращает true
34 Возвращает false
```

<a id="sym-638019"></a>

## FQuadGridPatch::InitializeFromQuadStrip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 40 · function

```
void FQuadGridPatch::InitializeFromQuadStrip(const FDynamicMesh3 & Mesh,const TArray<FIndex2i> & SequentialQuadsIn,const TArray<int32> & FirstVertexSpan)
```

AST · строки 40–82

```
42 Объявляет — int32 NumV = FirstVertexSpan.Num();
43 Объявляет — int32 NumQ = SequentialQuadsIn.Num();
44 Вызывает check(NumQ == NumV-1)
46 Записывает в NumVertexColsU значение NumV
47 Записывает в NumVertexRowsV значение 2
49 Вызывает VertexSpans.SetNum(2)
50 Записывает в VertexSpans[0] значение FirstVertexSpan
51 Вызывает VertexSpans[1].Reserve(NumV)
52 Вызывает QuadTriangles.SetNum(1)
53 Записывает в QuadTriangles[0] значение SequentialQuadsIn
55 Цикл — for ( int32 k = 0; k < NumQ; ++k )
57   Объявляет — int Vertex0 = FirstVertexSpan[k];
58   Объявляет — int Vertex1 = FirstVertexSpan[k+1];
60   Объявляет — FIndex2i& QuadTris = QuadTriangles[0][k];
61   Объявляет — FIndex3i TriA = Mesh.GetTriangle(QuadTris.A);
62   Объявляет — FIndex3i TriB = Mesh.GetTriangle(QuadTris.B);
64   Если ( TriB.Contains(Vertex0) && TriB.Contains(Vertex1) )
66     Вызывает Swap(TriA, TriB)
67     Вызывает Swap(QuadTris.A, QuadTris.B)
70   Объявляет — int OtherVertex = IndexUtil::FindTriOtherVtx(Vertex0, Vertex1, TriA);
71   Объявляет — bool bIsCase1 = (TriB.Contains(Vertex0) == false);
72   Объявляет — int Other0 = (bIsCase1) ? OtherVertex : IndexUtil::FindTriOtherVtx(Vertex0, OtherVertex, TriB);
73   Объявляет — int Other1 = (bIsCase1) ? IndexUtil::FindTriOtherVtx(Vertex1, OtherVertex, TriB) : OtherVertex;
75   Если (k == 0)
77     Вызывает VertexSpans[1].Add(Other0)
79   Вызывает checkSlow(VertexSpans[1].Last() == Other0)
80   Вызывает VertexSpans[1].Add(Other1)
```

<a id="sym-638020"></a>

## FQuadGridPatch::InitializeFromQuadPatch

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 86 · function

```
bool FQuadGridPatch::InitializeFromQuadPatch(const FDynamicMesh3 & Mesh,const TArray<TArray<FIndex2i>> & QuadRowsIn,const TArray<TArray<int32>> & VertexSpansIn)
```

AST · строки 86–171

```
88 Объявляет — int32 NumV = VertexSpansIn[0].Num();
89 Объявляет — int32 NumQ = QuadRowsIn[0].Num();
90 Если (NumQ != NumV - 1 || QuadRowsIn.Num() != VertexSpansIn.Num()-1 )
92   Вызывает ensure(false)
93   Возвращает false
96 Записывает в NumVertexColsU значение NumV
97 Записывает в NumVertexRowsV значение VertexSpansIn.Num()
98 Цикл — for (int32 j = 1; j < NumVertexRowsV; ++j)
100   Если (VertexSpansIn[j].Num() != VertexSpansIn[0].Num())
102     Вызывает ensure(false)
103     Возвращает false
106 Объявляет — int32 NumQuadRows = QuadRowsIn.Num();
107 Цикл — for (int32 j = 1; j < NumQuadRows; ++j)
109   Если (QuadRowsIn[j].Num() != QuadRowsIn[0].Num())
111     Вызывает ensure(false)
112     Возвращает false
116 Записывает в VertexSpans значение VertexSpansIn
117 Записывает в QuadTriangles значение QuadRowsIn
119 Объявляет — bool bAllOK = true;
120 Цикл — for (int32 j = 0; j < NumQuadRows && bAllOK; ++j)
122   Цикл — for (int32 k = 0; k < NumQ && bAllOK; ++k)
125     Объявляет — int VertexA = VertexSpans[j][k];
126     Объявляет — int VertexB = VertexSpans[j][k+1];
127     Объявляет — int VertexC = VertexSpans[j+1][k+1];
128     Объявляет — int VertexD = VertexSpans[j+1][k];
131     Объявляет — FIndex2i& QuadTris = QuadTriangles[j][k];
132     Если (Mesh.IsTriangle(QuadTris.A) == false || Mesh.IsTriangle(QuadTris.B) == false)
134       Записывает в bAllOK значение false
135       Выходит из ближайшего цикла или switch — break;
137     Объявляет — FIndex3i TriA = Mesh.GetTriangle(QuadTris.A);
138     Объявляет — FIndex3i TriB = Mesh.GetTriangle(QuadTris.B);
139     Объявляет — TArray<int32, TInlineAllocator<6>> TriVerts({ TriA.A, TriA.B, TriA.C });
140     Вызывает TriVerts.AddUnique(TriB.A)
140     Вызывает TriVerts.AddUnique(TriB.B)
140     Вызывает TriVerts.AddUnique(TriB.C)
141     Если (TriVerts.Num() != 4)
143       Записывает в bAllOK значение false
144       Выходит из ближайшего цикла или switch — break;
146     Если (TriVerts.Contains(VertexA) == false || TriVerts.Contains(VertexB) == false || TriVerts.Contains(VertexC) == false || TriVerts.Contains(VertexD) == false)
148       Записывает в bAllOK значение false
149       Выходит из ближайшего цикла или switch — break;
153     Если (TriB.Contains(VertexA) && TriB.Contains(VertexB))
155       Вызывает Swap(TriA, TriB)
156       Вызывает Swap(QuadTris.A, QuadTris.B)
161 Если (!bAllOK)
163   Вызывает ensure(false)
164   Вызывает VertexSpans.Reset()
165   Вызывает QuadTriangles.Reset()
166   Записывает в NumVertexColsU значение NumVertexRowsV = 0
167   Возвращает false
170 Возвращает true
```

<a id="sym-638021"></a>

## FQuadGridPatch::ReverseRows

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 175 · function

```
void FQuadGridPatch::ReverseRows()
```

AST · строки 175–179

```
177 Вызывает Algo::Reverse(QuadTriangles)
178 Вызывает Algo::Reverse(VertexSpans)
```

<a id="sym-638022"></a>

## FQuadGridPatch::AppendQuadPatchRows

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 183 · function

```
bool FQuadGridPatch::AppendQuadPatchRows(FQuadGridPatch && NextPatch,bool bChecked)
```

AST · строки 183–212

```
185 Если ( NextPatch.NumVertexColsU != NumVertexColsU )
185   Возвращает false
187 Если ( bChecked )
189   Объявляет — const TArray<int32>& LastSpan = VertexSpans.Last();
190   Объявляет — const TArray<int32>& FirstSpan = NextPatch.VertexSpans[0];
191   Цикл — for ( int32 k = 0; k < NumVertexColsU; ++k )
193     Если (LastSpan[k] != FirstSpan[k])
195       Вызывает check(false)
196       Возвращает false
201 Объявляет — int AddedV = NextPatch.NumVertexRowsV-1;
202 Цикл — for ( int32 k = 1; k < NextPatch.NumVertexRowsV; ++k )
204   Вызывает VertexSpans.Add( MoveTemp(NextPatch.VertexSpans[k]) )
206 Цикл — for ( int32 k = 0; k < NextPatch.NumVertexRowsV-1; ++k )
208   Вызывает QuadTriangles.Add( MoveTemp(NextPatch.QuadTriangles[k]) )
210 Записывает в NumVertexRowsV значение VertexSpans.Num()
211 Возвращает true
```

<a id="sym-638023"></a>

## FQuadGridPatch::GetAllTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 215 · function

```
void FQuadGridPatch::GetAllTriangles(TArray<int32> & AllTrianglesOut) const
```

AST · строки 215–226

```
217 Вызывает AllTrianglesOut.Reserve(AllTrianglesOut.Num() + 2*GetNumQuads())
218 Перебор — for ( const TArray<FIndex2i>& QuadStrip : QuadTriangles )
220   Перебор — for (FIndex2i Quad : QuadStrip)
222     Вызывает AllTrianglesOut.Add(Quad.A)
223     Вызывает AllTrianglesOut.Add(Quad.B)
```

<a id="sym-638024"></a>

## FQuadGridPatch::GetQuadTriMappedToSpanIndices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 230 · function

```
FIndex3i FQuadGridPatch::GetQuadTriMappedToSpanIndices(const FDynamicMesh3 & Mesh,int QuadRow,int QuadIndex,int TriIndex) const
```

AST · строки 230–265

```
232 Вызывает check(TriIndex == 0 || TriIndex == 1)
233 Вызывает check(QuadRow >= 0 && QuadRow < (NumVertexRowsV-1) )
234 Вызывает check(QuadIndex >= 0 && QuadIndex < (NumVertexColsU-1) )
235 Объявляет — FIndex3i Tri = Mesh.GetTriangle( QuadTriangles[QuadRow][QuadIndex][TriIndex] );
239 Объявляет — FIndex4i QuadVertices( VertexSpans[QuadRow][QuadIndex], VertexSpans[QuadRow][QuadIndex+1], VertexSpans[QuadRow+1][QuadIndex], VertexSpans[QuadRow+1][QuadIndex+1] );
242 Объявляет — FIndex4i QuadIndices( EncodeRowColumnIndex(QuadRow, QuadIndex), EncodeRowColumnIndex(QuadRow,QuadIndex+1), EncodeRowColumnIndex(QuadRow+1, QuadIndex), EncodeRowColumnIndex(QuadRow+1,QuadIndex+1));
245 Объявляет — FIndex3i TriOrder, EncodedIndexTri = FIndex3i::Invalid();
246 Если ( UELocal::FindTriEdgeIndices(Tri, QuadVertices.A, QuadVertices.D, TriOrder.A, TriOrder.B, TriOrder.C) )
249   Записывает в EncodedIndexTri[TriOrder.A] значение QuadIndices.A
250   Записывает в EncodedIndexTri[TriOrder.B] значение QuadIndices.D
251   Записывает в EncodedIndexTri[TriOrder.C] значение (Tri[TriOrder.C] == QuadVertices.C) ? QuadIndices.C : QuadIndices.B
253 Иначе
253   Если ( UELocal::FindTriEdgeIndices(Tri, QuadVertices.B, QuadVertices.C, TriOrder.A, TriOrder.B, TriOrder.C) )
256     Записывает в EncodedIndexTri[TriOrder.A] значение QuadIndices.B
257     Записывает в EncodedIndexTri[TriOrder.B] значение QuadIndices.C
258     Записывает в EncodedIndexTri[TriOrder.C] значение (Tri[TriOrder.C] == QuadVertices.D) ? QuadIndices.D : QuadIndices.A
260   Иначе
262     Вызывает check(false)
264 Возвращает EncodedIndexTri
```

<a id="sym-638025"></a>

## FQuadGridPatch::GetVertexColumn

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 269 · function

```
bool FQuadGridPatch::GetVertexColumn(int32 ColumnIndex,TArray<int32> & VerticesOut) const
```

AST · строки 269–283

```
271 Если (ColumnIndex < 0 || ColumnIndex >= VertexSpans[0].Num())
273   Вызывает ensure(false)
274   Возвращает false
277 Вызывает VerticesOut.Reset()
278 Цикл — for (int32 k = 0; k < VertexSpans.Num(); ++k)
280   Вызывает VerticesOut.Add(VertexSpans[k][ColumnIndex])
282 Возвращает true
```

<a id="sym-638026"></a>

## FQuadGridPatch::FindColumnIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 285 · function

```
int32 FQuadGridPatch::FindColumnIndex(int32 VertexID) const
```

AST · строки 285–296

```
287 Перебор — for (const TArray<int32>& Span : VertexSpans)
289   Объявляет — int32 Index = Span.IndexOfByKey(VertexID);
290   Если (Index != INDEX_NONE)
292     Возвращает Index
295 Возвращает IndexConstants::InvalidID
```

<a id="sym-638027"></a>

## FQuadGridPatch::GetSubPatchByQuadRange

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 299 · function

```
void FQuadGridPatch::GetSubPatchByQuadRange(int StartRow,int EndRow,int StartCol,int EndCol,FQuadGridPatch & PatchOut) const
```

AST · строки 299–325

```
301 Объявляет — int NumQuadRows = (EndRow-StartRow)+1;
302 Объявляет — int NumQuadCols = (EndCol-StartCol)+1;
304 Записывает в PatchOut.NumVertexRowsV значение NumQuadRows+1
305 Записывает в PatchOut.NumVertexColsU значение NumQuadCols+1
306 Вызывает PatchOut.VertexSpans.SetNum(PatchOut.NumVertexRowsV)
307 Вызывает PatchOut.QuadTriangles.SetNum(PatchOut.NumVertexRowsV-1)
308 Цикл — for ( int32 ri = 0; ri < NumQuadRows; ++ri )
310   Объявляет — int32 row = StartRow + ri;
311   Цикл — for ( int32 ci = 0; ci < NumQuadCols; ++ci )
313     Объявляет — int col = StartCol + ci;
314     Вызывает PatchOut.VertexSpans[ri].Add( VertexSpans[row][col] )
315     Вызывает PatchOut.QuadTriangles[ri].Add( QuadTriangles[row][col] )
317   Вызывает PatchOut.VertexSpans[ri].Add( VertexSpans[row][EndCol+1] )
320 Цикл — for ( int32 ci = 0; ci <= NumQuadCols; ++ci )
322   Объявляет — int col = StartCol + ci;
323   Вызывает PatchOut.VertexSpans[NumQuadRows].Add( VertexSpans[EndRow+1][col] )
```

<a id="sym-638028"></a>

## FQuadGridPatch::SplitColumnsByPredicate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 328 · function

```
void FQuadGridPatch::SplitColumnsByPredicate(TFunctionRef<bool (int32 Column0,int32 Column1)> PredicateFunc,TArray<FQuadGridPatch> & SplitPatchesOut) const
```

AST · строки 328–355

```
332 Объявляет — int32 NumQuadCols = NumVertexColsU-1;
333 Объявляет — int32 CurIndex = 0;
334 Объявляет — int32 SpanStartIndex = 0;
335 Цикл с условием — while ( CurIndex < NumQuadCols-1 )
337   Объявляет — bool bShouldSplit = PredicateFunc(CurIndex, CurIndex+1);
338   Если ( bShouldSplit )
340     Объявляет — FQuadGridPatch SubPatch;
341     Вызывает GetSubPatchByQuadRange(0, NumVertexRowsV-2, SpanStartIndex, CurIndex, SubPatch )
342     Вызывает SplitPatchesOut.Add(MoveTemp(SubPatch))
343     Операция — CurIndex++
344     Записывает в SpanStartIndex значение CurIndex
346   Иначе
348     Операция — CurIndex++
352 Объявляет — FQuadGridPatch SubPatch;
353 Вызывает GetSubPatchByQuadRange(0, NumVertexRowsV-2, SpanStartIndex, CurIndex, SubPatch )
354 Вызывает SplitPatchesOut.Add(MoveTemp(SubPatch))
```

<a id="sym-638029"></a>

## FQuadGridPatch::GetQuadOpeningAngleDeg

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Selections/QuadGridPatch.cpp, строка 359 · function

```
double FQuadGridPatch::GetQuadOpeningAngleDeg(const FDynamicMesh3 & Mesh,int32 Column0,int32 Column1,int32 Row) const
```

AST · строки 359–371

```
361 Вызывает check(Column1 == (Column0+1))
362 Объявляет — int32 Vertex0 = VertexSpans[Row][Column0];
363 Объявляет — int32 Vertex1 = VertexSpans[Row+1][Column0];
364 Объявляет — int32 EdgeID = Mesh.FindEdge(Vertex0, Vertex1);
365 Вызывает check(EdgeID != IndexConstants::InvalidID)
366 Объявляет — FIndex2i EdgeTris = Mesh.GetEdgeT(EdgeID);
367 Вызывает check(EdgeTris.B != IndexConstants::InvalidID)
368 Объявляет — FVector3d Normal0 = Mesh.GetTriNormal(EdgeTris.A);
369 Объявляет — FVector3d Normal1 = Mesh.GetTriNormal(EdgeTris.B);
370 Возвращает AngleD(Normal0, Normal1)
```

<a id="sym-638030"></a>

## FMeshSimpleShapeApproximationLocals::ReparameterizeBoxCloserToWorldFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 29 · function

```
FOrientedBox3d FMeshSimpleShapeApproximationLocals::ReparameterizeBoxCloserToWorldFrame(const FOrientedBox3d & Box)
```

Возвращает результат Box.ReparameterizedCloserToWorldFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Box.ReparameterizedCloserToWorldFrame()
```

<a id="sym-638031"></a>

## FMeshSimpleShapeApproximation::DetectAndCacheSimpleShapeType

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 35 · function

```
void FMeshSimpleShapeApproximation::DetectAndCacheSimpleShapeType(const FDynamicMesh3 * SourceMesh,FSourceMeshCache & CacheOut)
```

AST · строки 35–49

```
37 Если (UE::Geometry::IsBoxMesh(*SourceMesh, CacheOut.DetectedBox))
39   Записывает в CacheOut.DetectedType значение EDetectedSimpleShapeType::Box
41 Иначе
41   Если (UE::Geometry::IsSphereMesh(*SourceMesh, CacheOut.DetectedSphere))
43     Записывает в CacheOut.DetectedType значение EDetectedSimpleShapeType::Sphere
45   Иначе
45     Если (UE::Geometry::IsCapsuleMesh(*SourceMesh, CacheOut.DetectedCapsule))
47       Записывает в CacheOut.DetectedType значение EDetectedSimpleShapeType::Capsule
```

<a id="sym-638032"></a>

## FMeshSimpleShapeApproximation::InitializeSourceMeshes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 54 · function

```
void FMeshSimpleShapeApproximation::InitializeSourceMeshes(const TArray<const FDynamicMesh3 * > & InputMeshSet)
```

AST · строки 54–64

```
56 Записывает в SourceMeshes значение InputMeshSet
57 Вызывает SourceMeshCaches.Reset()
58 Вызывает SourceMeshCaches.SetNum(SourceMeshes.Num())
60 Вызывает ParallelFor(SourceMeshes.Num(), [&](int32 k) { DetectAndCacheSimpleShapeType( SourceMeshes[k], SourceMeshCaches[k]); })
```

<a id="sym-638033"></a>

## FMeshSimpleShapeApproximation::InitializeSourceMeshes::__anon34c0d2fb0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 60 · function

```
FMeshSimpleShapeApproximation::InitializeSourceMeshes::__anon34c0d2fb0102(int32 k)
```

Лямбда AST · строки 60–62

```
60 Захват лямбды — [&]
61 Вызывает DetectAndCacheSimpleShapeType( SourceMeshes[k], SourceMeshCaches[k])
```

<a id="sym-638034"></a>

## FMeshSimpleShapeApproximation::GetDetectedSimpleShape

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 72 · function

```
bool FMeshSimpleShapeApproximation::GetDetectedSimpleShape(const FSourceMeshCache & Cache,FSimpleShapeSet3d & ShapeSetOut,FCriticalSection & ShapeSetLock)
```

AST · строки 72–104

```
77 Объявляет — using namespace FMeshSimpleShapeApproximationLocals;
79 Если (Cache.DetectedType == EDetectedSimpleShapeType::Sphere && bDetectSpheres)
81   Вызывает ShapeSetLock.Lock()
82   Вызывает ShapeSetOut.Spheres.Add(Cache.DetectedSphere)
83   Вызывает ShapeSetLock.Unlock()
84   Возвращает true
86 Иначе
86   Если (Cache.DetectedType == EDetectedSimpleShapeType::Box && bDetectBoxes)
88     Объявляет — FOrientedBox3d BoxToUse = ReparameterizeBoxCloserToWorldFrame(Cache.DetectedBox);
90     Вызывает ShapeSetLock.Lock()
91     Вызывает ShapeSetOut.Boxes.Add(BoxToUse)
92     Вызывает ShapeSetLock.Unlock()
93     Возвращает true
95   Иначе
95     Если (Cache.DetectedType == EDetectedSimpleShapeType::Capsule && bDetectCapsules)
97       Вызывает ShapeSetLock.Lock()
98       Вызывает ShapeSetOut.Capsules.Add(Cache.DetectedCapsule)
99       Вызывает ShapeSetLock.Unlock()
100       Возвращает true
103 Возвращает false
```

<a id="sym-638035"></a>

## UE::Geometry::ComputeSimpleShapeFits

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 128 · function

```
void UE::Geometry::ComputeSimpleShapeFits(const FDynamicMesh3 & Mesh,bool bSphere,bool bBox,bool bCapsule,double MinDimension,bool bUseExactComputationForBox,FSimpleShapeFitsResult & FitResult,FProgressCancel * Progress=nullptr)
```

AST · строки 128–187

```
133 Объявляет — TArray<int32> ToLinear, FromLinear;
134 Если (bSphere || bBox || bCapsule)
136   Вызывает FromLinear.SetNum(Mesh.VertexCount())
137   Объявляет — int32 LinearIndex = 0;
138   Перебор — for (int32 vid : Mesh.VertexIndicesItr())
140     Записывает в FromLinear[LinearIndex++] значение vid
144 Записывает в FitResult.bHaveBox значение false
145 Если (bBox)
147   Объявляет — FMinVolumeBox3d MinBoxCalc;
148   Объявляет — bool bMinBoxOK = MinBoxCalc.Solve(FromLinear.Num(), [&](int32 Index) { return Mesh.GetVertex(FromLinear[Index]); }, bUseExactComputationForBox, Progress);
150   Если (bMinBoxOK && MinBoxCalc.IsSolutionAvailable())
152     Записывает в FitResult.bHaveBox значение true
153     Вызывает MinBoxCalc.GetResult(FitResult.Box)
154     Объявляет — double MinHalfDimension = MinDimension * .5;
155     Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
157       Записывает в FitResult.Box.Extents[SubIdx] значение FMath::Max(MinHalfDimension, FitResult.Box.Extents[SubIdx])
162 Записывает в FitResult.bHaveSphere значение false
163 Если (bSphere)
165   Объявляет — FMinVolumeSphere3d MinSphereCalc;
166   Объявляет — bool bMinSphereOK = MinSphereCalc.Solve(FromLinear.Num(), [&](int32 Index) { return Mesh.GetVertex(FromLinear[Index]); });
168   Если (bMinSphereOK && MinSphereCalc.IsSolutionAvailable())
170     Записывает в FitResult.bHaveSphere значение true
171     Вызывает MinSphereCalc.GetResult(FitResult.Sphere)
172     Записывает в FitResult.Sphere.Radius значение FMath::Max(MinDimension * .5, FitResult.Sphere.Radius)
176 Записывает в FitResult.bHaveCapsule значение false
177 Если (bCapsule)
179   Записывает в FitResult.bHaveCapsule значение TFitCapsule3<double>::Solve(FromLinear.Num(), [&](int32 Index) { return Mesh.GetVertex(FromLinear[Index]); }, FitResult.Capsule)
181   Если (FitResult.bHaveCapsule)
183     Записывает в FitResult.Capsule.Radius значение FMath::Max(MinDimension * .5, FitResult.Capsule.Radius)
```

<a id="sym-638036"></a>

## UE::Geometry::ComputeSimpleShapeFits::__anon34c0d2fb0202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 149 · function

```
UE::Geometry::ComputeSimpleShapeFits::__anon34c0d2fb0202(int32 Index)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [&]
149 Возвращает Mesh.GetVertex(FromLinear[Index])
```

<a id="sym-638037"></a>

## UE::Geometry::ComputeSimpleShapeFits::__anon34c0d2fb0302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 167 · function

```
UE::Geometry::ComputeSimpleShapeFits::__anon34c0d2fb0302(int32 Index)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [&]
167 Возвращает Mesh.GetVertex(FromLinear[Index])
```

<a id="sym-638038"></a>

## UE::Geometry::ComputeSimpleShapeFits::__anon34c0d2fb0402

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 180 · function

```
UE::Geometry::ComputeSimpleShapeFits::__anon34c0d2fb0402(int32 Index)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [&]
180 Возвращает Mesh.GetVertex(FromLinear[Index])
```

<a id="sym-638039"></a>

## FMeshSimpleShapeApproximation::Generate_AlignedBoxes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 196 · function

```
void FMeshSimpleShapeApproximation::Generate_AlignedBoxes(FSimpleShapeSet3d & ShapeSetOut)
```

AST · строки 196–222

```
198 Объявляет — FCriticalSection GeometryLock;
199 Вызывает ParallelFor(SourceMeshes.Num(), [&](int32 idx) { if (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock)) { return; } FAxisAlignedBox3d Bounds = SourceMeshes[idx]->GetBounds(); if (!Bounds.IsEmpty()) { FBoxShape3d NewBox; NewBox.Box = FOrientedBox3d(Bounds); for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx) { NewBox.Box.Extents[SubIdx] = FMath::Max(MinDimension * .5, NewBox.Box.Extents[SubIdx]); } GeometryLock.Lock(); ShapeSetOut.Boxes.Add(NewBox); GeometryLock.Unlock(); } })
```

<a id="sym-638040"></a>

## FMeshSimpleShapeApproximation::Generate_AlignedBoxes::__anon34c0d2fb0502

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 200 · function

```
FMeshSimpleShapeApproximation::Generate_AlignedBoxes::__anon34c0d2fb0502(int32 idx)
```

Лямбда AST · строки 200–221

```
199 Захват лямбды — [&]
201 Если (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock))
203   Завершает вызов без значения
206 Объявляет — FAxisAlignedBox3d Bounds = SourceMeshes[idx]->GetBounds();
208 Если (!Bounds.IsEmpty())
210   Объявляет — FBoxShape3d NewBox;
211   Записывает в NewBox.Box значение FOrientedBox3d(Bounds)
212   Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
214     Записывает в NewBox.Box.Extents[SubIdx] значение FMath::Max(MinDimension * .5, NewBox.Box.Extents[SubIdx])
217   Вызывает GeometryLock.Lock()
218   Вызывает ShapeSetOut.Boxes.Add(NewBox)
219   Вызывает GeometryLock.Unlock()
```

<a id="sym-638041"></a>

## FMeshSimpleShapeApproximation::Generate_OrientedBoxes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 226 · function

```
void FMeshSimpleShapeApproximation::Generate_OrientedBoxes(FSimpleShapeSet3d & ShapeSetOut,FProgressCancel * Progress)
```

AST · строки 226–256

```
228 Объявляет — using namespace FMeshSimpleShapeApproximationLocals;
230 Объявляет — FCriticalSection GeometryLock;
231 Вызывает ParallelFor(SourceMeshes.Num(), [&](int32 idx) { if (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock)) { return; } const FDynamicMesh3& SourceMesh = *SourceMeshes[idx]; FSimpleShapeFitsResult FitResult; ComputeSimpleShapeFits(SourceMesh, false, true, false, MinDimension, bUseExactComputationForBox, FitResult, Progress); if (Progress && Progress->Cancelled()) { return; } if (FitResult.bHaveBox) { FOrientedBox3d BoxToUse = ReparameterizeBoxCloserToWorldFrame(FitResult.Box); GeometryLock.Lock(); ShapeSetOut.Boxes.Add(FBoxShape3d(BoxToUse)); GeometryLock.Unlock(); } })
```

<a id="sym-638042"></a>

## FMeshSimpleShapeApproximation::Generate_OrientedBoxes::__anon34c0d2fb0602

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 232 · function

```
FMeshSimpleShapeApproximation::Generate_OrientedBoxes::__anon34c0d2fb0602(int32 idx)
```

Лямбда AST · строки 232–255

```
231 Захват лямбды — [&]
233 Если (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock))
235   Завершает вызов без значения
238 Объявляет — const FDynamicMesh3& SourceMesh = *SourceMeshes[idx];
239 Объявляет — FSimpleShapeFitsResult FitResult;
240 Вызывает ComputeSimpleShapeFits(SourceMesh, false, true, false, MinDimension, bUseExactComputationForBox, FitResult, Progress)
242 Если (Progress && Progress->Cancelled())
244   Завершает вызов без значения
247 Если (FitResult.bHaveBox)
249   Объявляет — FOrientedBox3d BoxToUse = ReparameterizeBoxCloserToWorldFrame(FitResult.Box);
251   Вызывает GeometryLock.Lock()
252   Вызывает ShapeSetOut.Boxes.Add(FBoxShape3d(BoxToUse))
253   Вызывает GeometryLock.Unlock()
```

<a id="sym-638043"></a>

## FMeshSimpleShapeApproximation::Generate_MinimalSpheres

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 258 · function

```
void FMeshSimpleShapeApproximation::Generate_MinimalSpheres(FSimpleShapeSet3d & ShapeSetOut)
```

AST · строки 258–279

```
260 Объявляет — FCriticalSection GeometryLock;
261 Вызывает ParallelFor(SourceMeshes.Num(), [&](int32 idx) { if (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock)) { return; } const FDynamicMesh3& SourceMesh = *SourceMeshes[idx]; FSimpleShapeFitsResult FitResult; ComputeSimpleShapeFits(SourceMesh, true, false, false, MinDimension, bUseExactComputationForBox, FitResult); if (FitResult.bHaveSphere) { GeometryLock.Lock(); ShapeSetOut.Spheres.Add(FSphereShape3d(FitResult.Sphere)); GeometryLock.Unlock(); } })
```

<a id="sym-638044"></a>

## FMeshSimpleShapeApproximation::Generate_MinimalSpheres::__anon34c0d2fb0702

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 262 · function

```
FMeshSimpleShapeApproximation::Generate_MinimalSpheres::__anon34c0d2fb0702(int32 idx)
```

Лямбда AST · строки 262–278

```
261 Захват лямбды — [&]
263 Если (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock))
265   Завершает вызов без значения
268 Объявляет — const FDynamicMesh3& SourceMesh = *SourceMeshes[idx];
269 Объявляет — FSimpleShapeFitsResult FitResult;
270 Вызывает ComputeSimpleShapeFits(SourceMesh, true, false, false, MinDimension, bUseExactComputationForBox, FitResult)
272 Если (FitResult.bHaveSphere)
274   Вызывает GeometryLock.Lock()
275   Вызывает ShapeSetOut.Spheres.Add(FSphereShape3d(FitResult.Sphere))
276   Вызывает GeometryLock.Unlock()
```

<a id="sym-638045"></a>

## FMeshSimpleShapeApproximation::Generate_Capsules

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 281 · function

```
void FMeshSimpleShapeApproximation::Generate_Capsules(FSimpleShapeSet3d & ShapeSetOut)
```

AST · строки 281–302

```
283 Объявляет — FCriticalSection GeometryLock;
284 Вызывает ParallelFor(SourceMeshes.Num(), [&](int32 idx) { if (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock)) { return; } const FDynamicMesh3& SourceMesh = *SourceMeshes[idx]; FSimpleShapeFitsResult FitResult; ComputeSimpleShapeFits(SourceMesh, false, false, true, MinDimension, bUseExactComputationForBox, FitResult); if (FitResult.bHaveCapsule) { GeometryLock.Lock(); ShapeSetOut.Capsules.Add(UE::Geometry::FCapsuleShape3d(FitResult.Capsule)); GeometryLock.Unlock(); } })
```

<a id="sym-638046"></a>

## FMeshSimpleShapeApproximation::Generate_Capsules::__anon34c0d2fb0802

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 285 · function

```
FMeshSimpleShapeApproximation::Generate_Capsules::__anon34c0d2fb0802(int32 idx)
```

Лямбда AST · строки 285–301

```
284 Захват лямбды — [&]
286 Если (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock))
288   Завершает вызов без значения
291 Объявляет — const FDynamicMesh3& SourceMesh = *SourceMeshes[idx];
292 Объявляет — FSimpleShapeFitsResult FitResult;
293 Вызывает ComputeSimpleShapeFits(SourceMesh, false, false, true, MinDimension, bUseExactComputationForBox, FitResult)
295 Если (FitResult.bHaveCapsule)
297   Вызывает GeometryLock.Lock()
298   Вызывает ShapeSetOut.Capsules.Add(UE::Geometry::FCapsuleShape3d(FitResult.Capsule))
299   Вызывает GeometryLock.Unlock()
```

<a id="sym-638047"></a>

## FMeshSimpleShapeApproximation::Generate_ConvexHulls

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 306 · function

```
void FMeshSimpleShapeApproximation::Generate_ConvexHulls(FSimpleShapeSet3d & ShapeSetOut,FProgressCancel * Progress)
```

AST · строки 306–331

```
308 Объявляет — FCriticalSection GeometryLock;
309 Вызывает ParallelFor(SourceMeshes.Num(), [&](int32 idx) { if (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock)) { return; } const FDynamicMesh3& SourceMesh = *SourceMeshes[idx]; FMeshConvexHull Hull(&SourceMesh); Hull.bPostSimplify = bSimplifyHulls; Hull.SimplifyOptions.MaxTargetFaceCount = HullTargetFaceCount; Hull.SimplifyOptions.GeometricToleranceAfterTarget = HullGeometricToleranceAfterTarget; Hull.MinDimension = MinDimension; if (Hull.Compute(Progress)) { GeometryLock.Lock(); ShapeSetOut.Convexes.Emplace(MoveTemp(Hull.ConvexHull)); GeometryLock.Unlock(); } })
```

<a id="sym-638048"></a>

## FMeshSimpleShapeApproximation::Generate_ConvexHulls::__anon34c0d2fb0902

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 310 · function

```
FMeshSimpleShapeApproximation::Generate_ConvexHulls::__anon34c0d2fb0902(int32 idx)
```

Лямбда AST · строки 310–330

```
309 Захват лямбды — [&]
311 Если (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock))
313   Завершает вызов без значения
316 Объявляет — const FDynamicMesh3& SourceMesh = *SourceMeshes[idx];
317 Объявляет — FMeshConvexHull Hull(&SourceMesh);
319 Записывает в Hull.bPostSimplify значение bSimplifyHulls
320 Записывает в Hull.SimplifyOptions.MaxTargetFaceCount значение HullTargetFaceCount
321 Записывает в Hull.SimplifyOptions.GeometricToleranceAfterTarget значение HullGeometricToleranceAfterTarget
322 Записывает в Hull.MinDimension значение MinDimension
324 Если (Hull.Compute(Progress))
326   Вызывает GeometryLock.Lock()
327   Вызывает ShapeSetOut.Convexes.Emplace(MoveTemp(Hull.ConvexHull))
328   Вызывает GeometryLock.Unlock()
```

<a id="sym-638049"></a>

## FMeshSimpleShapeApproximation::Generate_ConvexHullDecompositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 335 · function

```
void FMeshSimpleShapeApproximation::Generate_ConvexHullDecompositions(FSimpleShapeSet3d & ShapeSetOut,FProgressCancel * Progress)
```

AST · строки 335–462

```
337 Объявляет — FCriticalSection GeometryLock;
338 Вызывает ParallelFor(SourceMeshes.Num(), [&](int32 idx) { if (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock)) { return; } if (Progress && Progress->Cancelled()) { return; } const FDynamicMesh3& SourceMesh = *SourceMeshes[idx]; FConvexDecomposition3::FPreprocessMeshOptions PreprocessOptions; PreprocessOptions.bMergeEdges = true; // Hull thickening allows us to compute decompositions planar inputs PreprocessOptions.ThickenInputAfterHullFailure = ConvexDecompositionMinPartThickness; // If protecting negative space, we also clamp thickening to at most half of the tolerance value so that we keep within the tolerance distance of the input shape if (bConvexDecompositionProtectNegativeSpace) { PreprocessOptions.ThickenInputAfterHullFailure = FMath::Min(PreprocessOptions.ThickenInputAfterHullFailure, NegativeSpaceTolerance * .5); } PreprocessOptions.ThickenInputAfterHullFailure = FMath::Max(PreprocessOptions.ThickenInputAfterHullFailure, FMathd::ZeroTolerance); PreprocessOptions.CustomPreprocess = [this](FDynamicMesh3& ProcessMesh, const FAxisAlignedBox3d& Bounds) -> void { // for solid inputs, flip orientation if the initial volume is negative if (ProcessMesh.IsClosed()) { double InitialVolume = TMeshQueries<FDynamicMesh3>::GetVolumeArea(ProcessMesh).X; if (InitialVolume < 0) { ProcessMesh.ReverseOrientation(); } } if (bDecompositionPreSimplifyWithEdgeLength) { // Run pre-simplification to the target edge length MeshClusterSimplify::FSimplifyOptions SimplifyOptions; SimplifyOptions.TargetEdgeLength = DecompositionPreSimplifyEdgeLength; // Only consider shape for the decomposition -- do not constrain seams, do not transfer attributes/groups SimplifyOptions.bTransferAttributes = false; SimplifyOptions.bTransferGroups = false; SimplifyOptions.PreserveEdges.SetSeamConstraints(MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free); FDynamicMesh3 ResultMesh; MeshClusterSimplify::Simplify(ProcessMesh, ResultMesh, SimplifyOptions); ProcessMesh = ResultMesh; } }; FConvexDecomposition3 Decomposition(SourceMesh, PreprocessOptions); const bool bIsSolid = Decomposition.IsInputSolid(); Decomposition.bTreatAsSolid = bIsSolid; if (bConvexDecompositionProtectNegativeSpace) { // Use settings tuned for navigation-driven decomposition FNegativeSpaceSampleSettings Settings; Settings.MarchingCubesGridScale = 1.0; Settings.MaxVoxelsPerDim = 1024; Settings.MinSpacing = 0.0; Settings.TargetNumSamples = 0; Settings.VoxelExpandBoundsFactor = UE_DOUBLE_KINDA_SMALL_NUMBER; Settings.bOnlyConnectedToHull = bIgnoreInternalNegativeSpace; Settings.MinRadius = NegativeSpaceMinRadius; Settings.ReduceRadiusMargin = NegativeSpaceTolerance; Settings.MinRadius = FMath::Max(1, (NegativeSpaceMinRadius + NegativeSpaceTolerance) * .5); Settings.SampleMethod = FNegativeSpaceSampleSettings::ESampleMethod::NavigableVoxelSearch; Settings.bRequireSearchSampleCoverage = true; Settings.TargetNumSamples = 0; // let the sample coverage determine the number of spheres to place Settings.bAllowSamplesInsideMesh = !bIsSolid; Decomposition.MaxConvexEdgePlanes = 4; Decomposition.bSplitDisconnectedComponents = false; Decomposition.ConvexEdgeAngleMoreSamplesThreshold = 180; Decomposition.ThickenAfterHullFailure = PreprocessOptions.ThickenInputAfterHullFailure; Decomposition.InitializeNegativeSpace(Settings); constexpr int32 MaxAllowedSplits = 1000000; // more parts than any expected / reasonable decomposition int32 TargetNumSplits = bUseConvexDecompositionMaxPieces ? ConvexDecompositionMaxPieces - 1 : MaxAllowedSplits + 1; for (int32 Split = 0; Split < TargetNumSplits; Split++) { int32 NumSplit = Decomposition.SplitWorst(false, -1, true, Settings.ReduceRadiusMargin * .5); if (NumSplit == 0) { break; } if (!ensureMsgf(Split < MaxAllowedSplits, TEXT("Convex decomposition split the input %d times; likely stuck in a loop"), Split)) { break; } } Decomposition.FixHullOverlapsInNegativeSpace(); int32 TargetNumPieces = bUseConvexDecompositionMaxPieces ? ConvexDecompositionMaxPieces : -1; Decomposition.MergeBest(TargetNumPieces, 0, ConvexDecompositionMinPartThickness, true); } else { int32 NumAdditionalSplits = FMath::FloorToInt32(float(ConvexDecompositionMaxPieces) * ConvexDecompositionSearchFactor); Decomposition.Compute(ConvexDecompositionMaxPieces, NumAdditionalSplits, ConvexDecompositionErrorTolerance, ConvexDecompositionMinPartThickness); } for (int32 HullIdx = 0; HullIdx < Decomposition.NumHulls(); HullIdx++) { FDynamicMesh3 HullMesh = Decomposition.GetHullMesh(HullIdx); FMeshConvexHull::FSimplifyOptions SimplifyOptions; SimplifyOptions.MaxTargetFaceCount = HullTargetFaceCount; SimplifyOptions.GeometricToleranceAfterTarget = HullGeometricToleranceAfterTarget; if (bSimplifyHulls && FMeshConvexHull::SimplifyHull(HullMesh, SimplifyOptions, Progress) == false) { return; } GeometryLock.Lock(); ShapeSetOut.Convexes.Emplace(MoveTemp(HullMesh)); GeometryLock.Unlock(); } })
```

<a id="sym-638050"></a>

## FMeshSimpleShapeApproximation::Generate_ConvexHullDecompositions::__anon34c0d2fb0a02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 339 · function

```
FMeshSimpleShapeApproximation::Generate_ConvexHullDecompositions::__anon34c0d2fb0a02(int32 idx)
```

Лямбда AST · строки 339–461

```
338 Захват лямбды — [&]
340 Если (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock))
342   Завершает вызов без значения
345 Если (Progress && Progress->Cancelled())
347   Завершает вызов без значения
350 Объявляет — const FDynamicMesh3& SourceMesh = *SourceMeshes[idx];
351 Объявляет — FConvexDecomposition3::FPreprocessMeshOptions PreprocessOptions;
352 Записывает в PreprocessOptions.bMergeEdges значение true
355 Записывает в PreprocessOptions.ThickenInputAfterHullFailure значение ConvexDecompositionMinPartThickness
357 Если (bConvexDecompositionProtectNegativeSpace)
359   Записывает в PreprocessOptions.ThickenInputAfterHullFailure значение FMath::Min(PreprocessOptions.ThickenInputAfterHullFailure, NegativeSpaceTolerance * .5)
361 Записывает в PreprocessOptions.ThickenInputAfterHullFailure значение FMath::Max(PreprocessOptions.ThickenInputAfterHullFailure, FMathd::ZeroTolerance)
363 Записывает в PreprocessOptions.CustomPreprocess значение [this](FDynamicMesh3& ProcessMesh, const FAxisAlignedBox3d& Bounds) -> void { // for solid inputs, flip orientation if the initial volume is negative if (ProcessMesh.IsClosed()) { double InitialVolume = TMeshQueries<FDynamicMesh3>::GetVolumeArea(ProcessMesh).X; if (InitialVolume < 0) { ProcessMesh.ReverseOrientation(); } } if (bDecompositionPreSimplifyWithEdgeLength) { // Run pre-simplification to the target edge length MeshClusterSimplify::FSimplifyOptions SimplifyOptions; SimplifyOptions.TargetEdgeLength = DecompositionPreSimplifyEdgeLength; // Only consider shape for the decomposition -- do not constrain seams, do not transfer attributes/groups SimplifyOptions.bTransferAttributes = false; SimplifyOptions.bTransferGroups = false; SimplifyOptions.PreserveEdges.SetSeamConstraints(MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free); FDynamicMesh3 ResultMesh; MeshClusterSimplify::Simplify(ProcessMesh, ResultMesh, SimplifyOptions); ProcessMesh = ResultMesh; } }
389 Объявляет — FConvexDecomposition3 Decomposition(SourceMesh, PreprocessOptions);
390 Объявляет — const bool bIsSolid = Decomposition.IsInputSolid();
391 Записывает в Decomposition.bTreatAsSolid значение bIsSolid
393 Если (bConvexDecompositionProtectNegativeSpace)
397   Объявляет — FNegativeSpaceSampleSettings Settings;
398   Записывает в Settings.MarchingCubesGridScale значение 1.0
399   Записывает в Settings.MaxVoxelsPerDim значение 1024
400   Записывает в Settings.MinSpacing значение 0.0
401   Записывает в Settings.TargetNumSamples значение 0
402   Записывает в Settings.VoxelExpandBoundsFactor значение UE_DOUBLE_KINDA_SMALL_NUMBER
403   Записывает в Settings.bOnlyConnectedToHull значение bIgnoreInternalNegativeSpace
404   Записывает в Settings.MinRadius значение NegativeSpaceMinRadius
405   Записывает в Settings.ReduceRadiusMargin значение NegativeSpaceTolerance
406   Записывает в Settings.MinRadius значение FMath::Max(1, (NegativeSpaceMinRadius + NegativeSpaceTolerance) * .5)
407   Записывает в Settings.SampleMethod значение FNegativeSpaceSampleSettings::ESampleMethod::NavigableVoxelSearch
408   Записывает в Settings.bRequireSearchSampleCoverage значение true
409   Записывает в Settings.TargetNumSamples значение 0
410   Записывает в Settings.bAllowSamplesInsideMesh значение !bIsSolid
412   Записывает в Decomposition.MaxConvexEdgePlanes значение 4
413   Записывает в Decomposition.bSplitDisconnectedComponents значение false
414   Записывает в Decomposition.ConvexEdgeAngleMoreSamplesThreshold значение 180
415   Записывает в Decomposition.ThickenAfterHullFailure значение PreprocessOptions.ThickenInputAfterHullFailure
417   Вызывает Decomposition.InitializeNegativeSpace(Settings)
419   Объявляет — constexpr int32 MaxAllowedSplits = 1000000;
420   Объявляет — int32 TargetNumSplits = bUseConvexDecompositionMaxPieces ? ConvexDecompositionMaxPieces - 1 : MaxAllowedSplits + 1;
421   Цикл — for (int32 Split = 0; Split < TargetNumSplits; Split++)
423     Объявляет — int32 NumSplit = Decomposition.SplitWorst(false, -1, true, Settings.ReduceRadiusMargin * .5);
425     Если (NumSplit == 0)
427       Выходит из ближайшего цикла или switch — break;
430     Если (!ensureMsgf(Split < MaxAllowedSplits, TEXT("Convex decomposition split the input %d times; likely stuck in a loop"), Split))
432       Выходит из ближайшего цикла или switch — break;
436   Вызывает Decomposition.FixHullOverlapsInNegativeSpace()
437   Объявляет — int32 TargetNumPieces = bUseConvexDecompositionMaxPieces ? ConvexDecompositionMaxPieces : -1;
438   Вызывает Decomposition.MergeBest(TargetNumPieces, 0, ConvexDecompositionMinPartThickness, true)
440 Иначе
442   Объявляет — int32 NumAdditionalSplits = FMath::FloorToInt32(float(ConvexDecompositionMaxPieces) * ConvexDecompositionSearchFactor);
443   Вызывает Decomposition.Compute(ConvexDecompositionMaxPieces, NumAdditionalSplits, ConvexDecompositionErrorTolerance, ConvexDecompositionMinPartThickness)
446 Цикл — for (int32 HullIdx = 0; HullIdx < Decomposition.NumHulls(); HullIdx++)
448   Объявляет — FDynamicMesh3 HullMesh = Decomposition.GetHullMesh(HullIdx);
449   Объявляет — FMeshConvexHull::FSimplifyOptions SimplifyOptions;
450   Записывает в SimplifyOptions.MaxTargetFaceCount значение HullTargetFaceCount
451   Записывает в SimplifyOptions.GeometricToleranceAfterTarget значение HullGeometricToleranceAfterTarget
452   Если (bSimplifyHulls && FMeshConvexHull::SimplifyHull(HullMesh, SimplifyOptions, Progress) == false)
454     Завершает вызов без значения
457   Вызывает GeometryLock.Lock()
458   Вызывает ShapeSetOut.Convexes.Emplace(MoveTemp(HullMesh))
459   Вызывает GeometryLock.Unlock()
```

<a id="sym-638051"></a>

## FMeshSimpleShapeApproximation::Generate_ConvexHullDecompositions::__anon34c0d2fb0a02::__anon34c0d2fb0b02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 364 · function

```
void FMeshSimpleShapeApproximation::Generate_ConvexHullDecompositions::__anon34c0d2fb0a02::__anon34c0d2fb0b02(FDynamicMesh3& ProcessMesh, const FAxisAlignedBox3d& Bounds)
```

Лямбда AST · строки 364–388

```
363 Захват лямбды — [this]
366 Если (ProcessMesh.IsClosed())
368   Объявляет — double InitialVolume = TMeshQueries<FDynamicMesh3>::GetVolumeArea(ProcessMesh).X;
369   Если (InitialVolume < 0)
371     Вызывает ProcessMesh.ReverseOrientation()
375 Если (bDecompositionPreSimplifyWithEdgeLength)
378   Объявляет — MeshClusterSimplify::FSimplifyOptions SimplifyOptions;
379   Записывает в SimplifyOptions.TargetEdgeLength значение DecompositionPreSimplifyEdgeLength
381   Записывает в SimplifyOptions.bTransferAttributes значение false
382   Записывает в SimplifyOptions.bTransferGroups значение false
383   Вызывает SimplifyOptions.PreserveEdges.SetSeamConstraints(MeshClusterSimplify::FSimplifyOptions::EConstraintLevel::Free)
384   Объявляет — FDynamicMesh3 ResultMesh;
385   Вызывает MeshClusterSimplify::Simplify(ProcessMesh, ResultMesh, SimplifyOptions)
386   Записывает в ProcessMesh значение ResultMesh
```

<a id="sym-638052"></a>

## FMeshSimpleShapeApproximation::Generate_ProjectedHulls

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 469 · function

```
void FMeshSimpleShapeApproximation::Generate_ProjectedHulls(FSimpleShapeSet3d & ShapeSetOut,EProjectedHullAxisMode AxisMode)
```

AST · строки 469–530

```
471 Объявляет — FCriticalSection GeometryLock;
472 Вызывает ParallelFor(SourceMeshes.Num(), [&](int32 idx) { if (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock)) { return; } const FDynamicMesh3& Mesh = *SourceMeshes[idx]; FFrame3d ProjectionPlane(FVector3d::Zero(), FVector3d::UnitY()); if (AxisMode == EProjectedHullAxisMode::SmallestBoxDimension) { FAxisAlignedBox3d Bounds = Mesh.GetBounds(); int32 AxisIndex = MinAbsElementIndex(Bounds.Diagonal()); check(MinAbsElement(Bounds.Diagonal()) == Bounds.Diagonal()[AxisIndex]); ProjectionPlane = FFrame3d(FVector3d::Zero(), MakeUnitVector3<double>(AxisIndex)); } else if (AxisMode == EProjectedHullAxisMode::SmallestVolume) { FMeshProjectionHull HullX(&Mesh); HullX.ProjectionFrame = FFrame3d(FVector3d::Zero(), FVector3d::UnitX()); HullX.MinThickness = FMathd::Max(MinDimension, 0); bool bHaveX = HullX.Compute(); FMeshProjectionHull HullY(&Mesh); HullY.ProjectionFrame = FFrame3d(FVector3d::Zero(), FVector3d::UnitY()); HullY.MinThickness = FMathd::Max(MinDimension, 0); bool bHaveY = HullY.Compute(); FMeshProjectionHull HullZ(&Mesh); HullZ.ProjectionFrame = FFrame3d(FVector3d::Zero(), FVector3d::UnitZ()); HullZ.MinThickness = FMathd::Max(MinDimension, 0); bool bHaveZ = HullZ.Compute(); int32 MinIdx = FMathd::Min3Index( (bHaveX) ? TMeshQueries<FDynamicMesh3>::GetVolumeArea(HullX.ConvexHull3D).X : TNumericLimits<double>::Max(), (bHaveY) ? TMeshQueries<FDynamicMesh3>::GetVolumeArea(HullY.ConvexHull3D).X : TNumericLimits<double>::Max(), (bHaveZ) ? TMeshQueries<FDynamicMesh3>::GetVolumeArea(HullZ.ConvexHull3D).X : TNumericLimits<double>::Max()); ProjectionPlane = (MinIdx == 0) ? HullX.ProjectionFrame : ((MinIdx == 1) ? HullY.ProjectionFrame : HullZ.ProjectionFrame); } else { ProjectionPlane = FFrame3d(FVector3d::Zero(), MakeUnitVector3<double>((int32)AxisMode)); } FMeshProjectionHull Hull(&Mesh); Hull.ProjectionFrame = ProjectionPlane; Hull.MinThickness = FMathd::Max(MinDimension, 0); Hull.bSimplifyPolygon = bSimplifyHulls; Hull.MinEdgeLength = HullSimplifyTolerance; Hull.DeviationTolerance = HullSimplifyTolerance; if (Hull.Compute()) { FConvexShape3d NewConvex; NewConvex.Mesh = MoveTemp(Hull.ConvexHull3D); GeometryLock.Lock(); ShapeSetOut.Convexes.Add(NewConvex); GeometryLock.Unlock(); } })
```

<a id="sym-638053"></a>

## FMeshSimpleShapeApproximation::Generate_ProjectedHulls::__anon34c0d2fb0c02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 473 · function

```
FMeshSimpleShapeApproximation::Generate_ProjectedHulls::__anon34c0d2fb0c02(int32 idx)
```

Лямбда AST · строки 473–529

```
472 Захват лямбды — [&]
474 Если (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock))
476   Завершает вызов без значения
479 Объявляет — const FDynamicMesh3& Mesh = *SourceMeshes[idx];
481 Объявляет — FFrame3d ProjectionPlane(FVector3d::Zero(), FVector3d::UnitY());
482 Если (AxisMode == EProjectedHullAxisMode::SmallestBoxDimension)
484   Объявляет — FAxisAlignedBox3d Bounds = Mesh.GetBounds();
485   Объявляет — int32 AxisIndex = MinAbsElementIndex(Bounds.Diagonal());
486   Вызывает check(MinAbsElement(Bounds.Diagonal()) == Bounds.Diagonal()[AxisIndex])
487   Записывает в ProjectionPlane значение FFrame3d(FVector3d::Zero(), MakeUnitVector3<double>(AxisIndex))
489 Иначе
489   Если (AxisMode == EProjectedHullAxisMode::SmallestVolume)
491     Объявляет — FMeshProjectionHull HullX(&Mesh);
492     Записывает в HullX.ProjectionFrame значение FFrame3d(FVector3d::Zero(), FVector3d::UnitX())
493     Записывает в HullX.MinThickness значение FMathd::Max(MinDimension, 0)
494     Объявляет — bool bHaveX = HullX.Compute();
495     Объявляет — FMeshProjectionHull HullY(&Mesh);
496     Записывает в HullY.ProjectionFrame значение FFrame3d(FVector3d::Zero(), FVector3d::UnitY())
497     Записывает в HullY.MinThickness значение FMathd::Max(MinDimension, 0)
498     Объявляет — bool bHaveY = HullY.Compute();
499     Объявляет — FMeshProjectionHull HullZ(&Mesh);
500     Записывает в HullZ.ProjectionFrame значение FFrame3d(FVector3d::Zero(), FVector3d::UnitZ())
501     Записывает в HullZ.MinThickness значение FMathd::Max(MinDimension, 0)
502     Объявляет — bool bHaveZ = HullZ.Compute();
503     Объявляет — int32 MinIdx = FMathd::Min3Index( (bHaveX) ? TMeshQueries<FDynamicMesh3>::GetVolumeArea(HullX.ConvexHull3D).X : TNumericLimits<double>::Max(), (bHaveY) ? TMeshQueries<FDynamicMesh3>::GetVolumeArea(HullY.ConvexHull3D).X : TNumericLimits<double>::Max(), (bHaveZ) ? TMeshQueries<FDynamicMesh3>::GetVolumeArea(HullZ.ConvexHull3D).X : TNumericLimits<double>::Max());
507     Записывает в ProjectionPlane значение (MinIdx == 0) ? HullX.ProjectionFrame : ((MinIdx == 1) ? HullY.ProjectionFrame : HullZ.ProjectionFrame)
509   Иначе
511     Записывает в ProjectionPlane значение FFrame3d(FVector3d::Zero(), MakeUnitVector3<double>((int32)AxisMode))
514 Объявляет — FMeshProjectionHull Hull(&Mesh);
515 Записывает в Hull.ProjectionFrame значение ProjectionPlane
516 Записывает в Hull.MinThickness значение FMathd::Max(MinDimension, 0)
517 Записывает в Hull.bSimplifyPolygon значение bSimplifyHulls
518 Записывает в Hull.MinEdgeLength значение HullSimplifyTolerance
519 Записывает в Hull.DeviationTolerance значение HullSimplifyTolerance
521 Если (Hull.Compute())
523   Объявляет — FConvexShape3d NewConvex;
524   Записывает в NewConvex.Mesh значение MoveTemp(Hull.ConvexHull3D)
525   Вызывает GeometryLock.Lock()
526   Вызывает ShapeSetOut.Convexes.Add(NewConvex)
527   Вызывает GeometryLock.Unlock()
```

<a id="sym-638054"></a>

## FMeshSimpleShapeApproximation::Generate_LevelSets

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 533 · function

```
void FMeshSimpleShapeApproximation::Generate_LevelSets(FSimpleShapeSet3d & ShapeSetOut,FProgressCancel * Progress)
```

AST · строки 533–575

```
535 Объявляет — FCriticalSection GeometryLock;
536 Вызывает ParallelFor(SourceMeshes.Num(), [&](int32 MeshIndex) { if (GetDetectedSimpleShape(SourceMeshCaches[MeshIndex], ShapeSetOut, GeometryLock)) { return; } const FAxisAlignedBox3d Bounds = SourceMeshes[MeshIndex]->GetBounds(); const double CellSize = Bounds.MaxDim() / LevelSetGridResolution; TMeshAABBTree3<FDynamicMesh3> Spatial(SourceMeshes[MeshIndex]); TSweepingMeshSDF<FDynamicMesh3> SDF; SDF.Mesh = SourceMeshes[MeshIndex]; SDF.Spatial = &Spatial; SDF.ComputeMode = TSweepingMeshSDF<FDynamicMesh3>::EComputeModes::NarrowBand_SpatialFloodFill; SDF.CellSize = (float)CellSize; SDF.NarrowBandMaxDistance = 2.0 * CellSize; SDF.ExactBandWidth = FMath::CeilToInt32(SDF.NarrowBandMaxDistance / CellSize); SDF.ExpandBounds = 2.0 * CellSize * FVector3d::One(); if (SDF.Compute(Bounds)) { FLevelSetShape3d NewLevelSet; NewLevelSet.GridTransform = FTransform((FVector3d)SDF.GridOrigin); NewLevelSet.Grid = MoveTemp(SDF.Grid); NewLevelSet.CellSize = SDF.CellSize; GeometryLock.Lock(); ShapeSetOut.LevelSets.Add(MoveTemp(NewLevelSet)); GeometryLock.Unlock(); } else if (Progress) { GeometryLock.Lock(); Progress->AddWarning(LOCTEXT("Generate_LevelSets_Failed", "Generating a new Level Set failed"), FProgressCancel::EMessageLevel::UserWarning); GeometryLock.Unlock(); } })
```

<a id="sym-638055"></a>

## FMeshSimpleShapeApproximation::Generate_LevelSets::__anon34c0d2fb0d02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 537 · function

```
FMeshSimpleShapeApproximation::Generate_LevelSets::__anon34c0d2fb0d02(int32 MeshIndex)
```

Лямбда AST · строки 537–574

```
536 Захват лямбды — [&]
538 Если (GetDetectedSimpleShape(SourceMeshCaches[MeshIndex], ShapeSetOut, GeometryLock))
540   Завершает вызов без значения
543 Объявляет — const FAxisAlignedBox3d Bounds = SourceMeshes[MeshIndex]->GetBounds();
544 Объявляет — const double CellSize = Bounds.MaxDim() / LevelSetGridResolution;
546 Объявляет — TMeshAABBTree3<FDynamicMesh3> Spatial(SourceMeshes[MeshIndex]);
548 Объявляет — TSweepingMeshSDF<FDynamicMesh3> SDF;
549 Записывает в SDF.Mesh значение SourceMeshes[MeshIndex]
550 Записывает в SDF.Spatial значение &Spatial
551 Записывает в SDF.ComputeMode значение TSweepingMeshSDF<FDynamicMesh3>::EComputeModes::NarrowBand_SpatialFloodFill
552 Записывает в SDF.CellSize значение (float)CellSize
553 Записывает в SDF.NarrowBandMaxDistance значение 2.0 * CellSize
554 Записывает в SDF.ExactBandWidth значение FMath::CeilToInt32(SDF.NarrowBandMaxDistance / CellSize)
555 Записывает в SDF.ExpandBounds значение 2.0 * CellSize * FVector3d::One()
557 Если (SDF.Compute(Bounds))
559   Объявляет — FLevelSetShape3d NewLevelSet;
560   Записывает в NewLevelSet.GridTransform значение FTransform((FVector3d)SDF.GridOrigin)
561   Записывает в NewLevelSet.Grid значение MoveTemp(SDF.Grid)
562   Записывает в NewLevelSet.CellSize значение SDF.CellSize
564   Вызывает GeometryLock.Lock()
565   Вызывает ShapeSetOut.LevelSets.Add(MoveTemp(NewLevelSet))
566   Вызывает GeometryLock.Unlock()
568 Иначе
568   Если (Progress)
570     Вызывает GeometryLock.Lock()
571     Вызывает Progress->AddWarning(LOCTEXT("Generate_LevelSets_Failed", "Generating a new Level Set failed"), FProgressCancel::EMessageLevel::UserWarning)
572     Вызывает GeometryLock.Unlock()
```

<a id="sym-638056"></a>

## FMeshSimpleShapeApproximation::Generate_MinVolume

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 577 · function

```
void FMeshSimpleShapeApproximation::Generate_MinVolume(FSimpleShapeSet3d & ShapeSetOut)
```

AST · строки 577–635

```
579 Объявляет — FCriticalSection GeometryLock;
580 Вызывает ParallelFor(SourceMeshes.Num(), [&](int32 idx) { if (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock)) { return; } const FDynamicMesh3& SourceMesh = *SourceMeshes[idx]; FOrientedBox3d AlignedBox = FOrientedBox3d(SourceMesh.GetBounds()); double MinHalfDimension = MinDimension * .5; for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx) { AlignedBox.Extents[SubIdx] = FMath::Max(MinHalfDimension, AlignedBox.Extents[SubIdx]); } FSimpleShapeFitsResult FitResult; ComputeSimpleShapeFits(SourceMesh, true, true, true, MinDimension, bUseExactComputationForBox, FitResult); double Volumes[4]; Volumes[0] = AlignedBox.Volume(); Volumes[1] = (FitResult.bHaveBox) ? FitResult.Box.Volume() : TNumericLimits<double>::Max(); Volumes[2] = (FitResult.bHaveSphere) ? FitResult.Sphere.Volume() : TNumericLimits<double>::Max(); Volumes[3] = (FitResult.bHaveCapsule) ? FitResult.Capsule.Volume() : TNumericLimits<double>::Max(); int32 MinVolIndex = 0; for (int32 k = 1; k < 4; ++k) { if (Volumes[k] < Volumes[MinVolIndex]) { MinVolIndex = k; } } if (Volumes[MinVolIndex] < TNumericLimits<double>::Max()) { GeometryLock.Lock(); switch (MinVolIndex) { case 0: ShapeSetOut.Boxes.Add(FBoxShape3d(AlignedBox)); break; case 1: ShapeSetOut.Boxes.Add(FBoxShape3d(FitResult.Box)); break; case 2: ShapeSetOut.Spheres.Add(FSphereShape3d(FitResult.Sphere)); break; case 3: ShapeSetOut.Capsules.Add(UE::Geometry::FCapsuleShape3d(FitResult.Capsule)); break; } GeometryLock.Unlock(); } })
```

<a id="sym-638057"></a>

## FMeshSimpleShapeApproximation::Generate_MinVolume::__anon34c0d2fb0e02

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/MeshSimpleShapeApproximation.cpp, строка 581 · function

```
FMeshSimpleShapeApproximation::Generate_MinVolume::__anon34c0d2fb0e02(int32 idx)
```

Лямбда AST · строки 581–634

```
580 Захват лямбды — [&]
582 Если (GetDetectedSimpleShape(SourceMeshCaches[idx], ShapeSetOut, GeometryLock))
584   Завершает вызов без значения
587 Объявляет — const FDynamicMesh3& SourceMesh = *SourceMeshes[idx];
589 Объявляет — FOrientedBox3d AlignedBox = FOrientedBox3d(SourceMesh.GetBounds());
590 Объявляет — double MinHalfDimension = MinDimension * .5;
591 Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
593   Записывает в AlignedBox.Extents[SubIdx] значение FMath::Max(MinHalfDimension, AlignedBox.Extents[SubIdx])
596 Объявляет — FSimpleShapeFitsResult FitResult;
597 Вызывает ComputeSimpleShapeFits(SourceMesh, true, true, true, MinDimension, bUseExactComputationForBox, FitResult)
599 Объявляет — double Volumes[4];
600 Записывает в Volumes[0] значение AlignedBox.Volume()
601 Записывает в Volumes[1] значение (FitResult.bHaveBox) ? FitResult.Box.Volume() : TNumericLimits<double>::Max()
602 Записывает в Volumes[2] значение (FitResult.bHaveSphere) ? FitResult.Sphere.Volume() : TNumericLimits<double>::Max()
603 Записывает в Volumes[3] значение (FitResult.bHaveCapsule) ? FitResult.Capsule.Volume() : TNumericLimits<double>::Max()
605 Объявляет — int32 MinVolIndex = 0;
606 Цикл — for (int32 k = 1; k < 4; ++k)
608   Если (Volumes[k] < Volumes[MinVolIndex])
610     Записывает в MinVolIndex значение k
614 Если (Volumes[MinVolIndex] < TNumericLimits<double>::Max())
616   Вызывает GeometryLock.Lock()
617   Выбор ветви — switch (MinVolIndex)
619     Ветка 0
620       Вызывает ShapeSetOut.Boxes.Add(FBoxShape3d(AlignedBox))
621       Выходит из ближайшего цикла или switch — break;
622     Ветка 1
623       Вызывает ShapeSetOut.Boxes.Add(FBoxShape3d(FitResult.Box))
624       Выходит из ближайшего цикла или switch — break;
625     Ветка 2
626       Вызывает ShapeSetOut.Spheres.Add(FSphereShape3d(FitResult.Sphere))
627       Выходит из ближайшего цикла или switch — break;
628     Ветка 3
629       Вызывает ShapeSetOut.Capsules.Add(UE::Geometry::FCapsuleShape3d(FitResult.Capsule))
630       Выходит из ближайшего цикла или switch — break;
632   Вызывает GeometryLock.Unlock()
```

<a id="sym-638058"></a>

## UE::Geometry::IsSphereMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/ShapeDetection3.cpp, строка 11 · function

```
bool UE::Geometry::IsSphereMesh(const FDynamicMesh3 & Mesh,FSphere3d & SphereOut,double RelativeDeviationTol,double MaxAngleRangeDegrees)
```

Границы Ctags · строки 11–102

```
14 Если (Mesh.VertexCount() < 10)
16   Возвращает false
20 Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
21 Объявляет — FVector3d Centroid = FVector3d::Zero();
22 Перебор — for (FVector3d Position : Mesh.VerticesItr())
24   Обновляет Centroid операцией += с Position
25   Вызывает Bounds.Contain(Position)
27 Обновляет Centroid операцией *= с 1.0 / (double)Mesh.VertexCount()
28 Записывает в SphereOut.Center значение Centroid
34 Объявляет — double MaxBoxSkewRatio = (Mesh.VertexCount() < 50) ? 1.25 : 1.1;
35 Если (Bounds.MinDim() <= 0 || (Bounds.MaxDim() / Bounds.MinDim()) > MaxBoxSkewRatio)
37   Возвращает false
41 Объявляет — double UseFitTolerance = FMathf::ZeroTolerance;
42 Цикл — for (int32 Iteration = 0; Iteration < 5; ++Iteration)
44   Объявляет — FVector3d PrevCenter = SphereOut.Center;
46   Объявляет — double AvgLen = 0;
47   Объявляет — FVector3d AvgLenDeriv = FVector3d::Zero();
48   Перебор — for (FVector3d Position : Mesh.VerticesItr())
50     Объявляет — FVector3d Delta = Position - SphereOut.Center;
51     Объявляет — double DeltaLen = Delta.Length();
52     Если (DeltaLen > 0)
54       Обновляет AvgLen операцией += с DeltaLen
55       Обновляет AvgLenDeriv операцией -= с (1.0 / DeltaLen) * Delta
58   Обновляет AvgLen операцией *= с 1.0 / (double)Mesh.VertexCount()
59   Обновляет AvgLenDeriv операцией *= с 1.0 / (double)Mesh.VertexCount()
61   Записывает в SphereOut.Center значение Centroid + AvgLen * AvgLenDeriv
62   Записывает в SphereOut.Radius значение AvgLen
64   Если (DistanceSquared(SphereOut.Center, PrevCenter) < UseFitTolerance)
66     Выходит из ближайшего цикла или switch — break;
75 Объявляет — double UseRadius = SphereOut.Radius;
76 Объявляет — double DeviationTol = 2.0 * UseRadius * RelativeDeviationTol;
77 Объявляет — double CosAngleTolerance = FMathd::Cos(FMathd::DegToRad * MaxAngleRangeDegrees);
78 Перебор — for (int32 EdgeID : Mesh.EdgeIndicesItr())
80   Объявляет — FVector3d A, B;
81   Вызывает Mesh.GetEdgeV(EdgeID, A, B)
84   Объявляет — FVector3d ToA = (A - SphereOut.Center).GetSafeNormal();
85   Объявляет — FVector3d ToB = (B - SphereOut.Center).GetSafeNormal();
86   Если (ToA.Dot(ToB) <= CosAngleTolerance)
88     Возвращает false
91   Объявляет — double HalfChordLen = Distance(A, B) * 0.5;
92   Объявляет — double MaxChordHeight = UseRadius - FMathd::Sqrt(UseRadius*UseRadius - HalfChordLen*HalfChordLen);
94   Объявляет — double MidpointSignedDist = SphereOut.SignedDistance( (A+B)*0.5 );
95   Если (FMathd::Abs(MidpointSignedDist) > (MaxChordHeight + DeviationTol) )
97     Возвращает false
101 Возвращает true
```

<a id="sym-638059"></a>

## UE::Geometry::IsBoxMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/ShapeDetection3.cpp, строка 106 · function

```
bool UE::Geometry::IsBoxMesh(const FDynamicMesh3 & Mesh,FOrientedBox3d & BoxOut,double AngleToleranceDeg,double PlaneDistanceTolerance)
```

Границы Ctags · строки 106–257

```
109 Если (Mesh.VertexCount() < 6)
111   Возвращает false
114 Объявляет — double PerpDotTolerance = FMathd::Cos((90.0 - AngleToleranceDeg) * FMathd::DegToRad);
115 Объявляет — double ParallelDotTolerance = FMathd::Cos(AngleToleranceDeg * FMathd::DegToRad);
120 Объявляет — int32 NumEdges = Mesh.EdgeCount();
121 Объявляет — int32 Step = FMath::Max(Mesh.EdgeCount() / 10, 2);
122 Цикл — for (int32 k = 0; k < NumEdges; k += Step)
124   Если (Mesh.IsEdge(k))
126     Объявляет — FIndex2i EdgeT = Mesh.GetEdgeT(k);
127     Если (EdgeT.B != FDynamicMesh3::InvalidID)
129       Объявляет — double Dot = Mesh.GetTriNormal(EdgeT.A).Dot(Mesh.GetTriNormal(EdgeT.B));
130       Записывает в Dot значение FMathd::Abs(Dot)
131       Если (Dot > PerpDotTolerance && Dot < ParallelDotTolerance)
133         Возвращает false
140 Объявляет — constexpr int32 ExpectPlanes = 6;
141 Объявляет — FVector3d Normals[ExpectPlanes];
142 Объявляет — double Distances[ExpectPlanes];
143 Объявляет — int32 FoundPlanes = 0;
146 Объявляет — auto NormalMatch = [&Normals, &Distances, &FoundPlanes, ExpectPlanes, ParallelDotTolerance, PlaneDistanceTolerance](FVector3d Pos, FVector3d Normal) -> int32 { int32 Idx = 0; for (; Idx < FoundPlanes; ++Idx) { if (Normals[Idx].Dot(Normal) > ParallelDotTolerance) { double Distance = Pos.Dot(Normal); if (FMath::IsNearlyEqual(Distance, Distances[Idx], PlaneDistanceTolerance)) //-V614 { return Idx; } else { // A box cannot have multiple parallel planes with the same normal // (note opposite faces will be parallel but with opposite normals) return INDEX_NONE; } } } if (FoundPlanes < ExpectPlanes) { Normals[Idx] = Normal; Distances[Idx] = Pos.Dot(Normal); FoundPlanes++; return Idx; } return INDEX_NONE; };
176 Перебор — for (int32 TriID : Mesh.TriangleIndicesItr())
178   Объявляет — FIndex3i Tri = Mesh.GetTriangle(TriID);
179   Объявляет — FVector3d Vert = Mesh.GetVertex(Tri.A);
180   Объявляет — FVector3d Normal = Mesh.GetTriNormal(TriID);
181   Объявляет — int32 PlaneIdx = NormalMatch(Vert, Normal);
182   Если (PlaneIdx == INDEX_NONE)
184     Возвращает false
187 Если (FoundPlanes != ExpectPlanes)
189   Возвращает false
194 Объявляет — FIndex3i UniqueAxes(-1, -1, -1);
195 Объявляет — int32 UniqueCount = 0;
196 Объявляет — bool bDone[6] = { false,false,false,false,false,false };
197 Цикл — for (int32 k = 0; k < 6; ++k)
199   Если (bDone[k])
199     Переходит к следующей итерации — continue;
201   Объявляет — FVector3d Normal0 = Normals[k];
202   Объявляет — int32 ParallelPair = -1;
204   Цикл — for (int32 j = k + 1; j < 6; ++j)
206     Объявляет — double Dot = Normal0.Dot(Normals[j]);
207     Если (FMathd::Abs(Dot) > PerpDotTolerance)
209       Если (Dot > -ParallelDotTolerance)
211         Возвращает false
213       Записывает в ParallelPair значение j
214       Записывает в bDone[j] значение true
215       Выходит из ближайшего цикла или switch — break;
220   Если (UniqueCount < 3)
222     Объявляет — int32 UniqueIdx = (ParallelPair == -1) ? k : FMath::Min(k, ParallelPair);
223     Записывает в UniqueAxes[UniqueCount++] значение UniqueIdx
229 Если (UniqueCount == 3)
232   Объявляет — FVector3d X = Normals[UniqueAxes[0]];
233   Объявляет — FVector3d Y = Normals[UniqueAxes[1]];
234   Объявляет — FVector3d Z = Normals[UniqueAxes[2]];
236   Если ((X.Cross(Y)).Dot(Z) < 0)
238     Записывает в Z значение -Z
241   Объявляет — FQuaterniond Rotation(FMatrix3d(X, Y, Z, false));
242   Объявляет — FMatrix3d UnorientRotation = Rotation.Inverse().ToRotationMatrix();
243   Объявляет — FAxisAlignedBox3d FitBox = FAxisAlignedBox3d::Empty();
244   Перебор — for (FVector3d VtxPos : Mesh.VerticesItr())
246     Записывает в VtxPos значение UnorientRotation * VtxPos
247     Вызывает FitBox.Contain(VtxPos)
250   Объявляет — FVector3d Extents = FitBox.Extents();
251   Объявляет — FVector3d Center = Rotation * FitBox.Center();
252   Записывает в BoxOut значение FOrientedBox3d( FFrame3d(Center, Rotation), Extents)
253   Возвращает true
256 Возвращает false
```

<a id="sym-638060"></a>

## UE::Geometry::IsBoxMesh::__anonb6cb45ab0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/ShapeDetection3.cpp, строка 147 · function

```
int32 UE::Geometry::IsBoxMesh::__anonb6cb45ab0102(FVector3d Pos, FVector3d Normal)
```

Лямбда AST · строки 147–174

```
146 Захват лямбды — [&Normals, &Distances, &FoundPlanes, ExpectPlanes, ParallelDotTolerance, PlaneDistanceTolerance]
148 Объявляет — int32 Idx = 0;
149 Цикл — for (; Idx < FoundPlanes; ++Idx)
151   Если (Normals[Idx].Dot(Normal) > ParallelDotTolerance)
153     Объявляет — double Distance = Pos.Dot(Normal);
154     Если (FMath::IsNearlyEqual(Distance, Distances[Idx], PlaneDistanceTolerance))
156       Возвращает Idx
158     Иначе
162       Возвращает INDEX_NONE
166 Если (FoundPlanes < ExpectPlanes)
168   Записывает в Normals[Idx] значение Normal
169   Записывает в Distances[Idx] значение Pos.Dot(Normal)
170   Операция — FoundPlanes++
171   Возвращает Idx
173 Возвращает INDEX_NONE
```

<a id="sym-638061"></a>

## UE::Geometry::IsCapsuleMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/ShapeDetection3.cpp, строка 261 · function

```
bool UE::Geometry::IsCapsuleMesh(const FDynamicMesh3 & Mesh,FCapsule3d & CapsuleOut,double RelativeDeviationTol,double MaxAngleRangeDegrees)
```

Границы Ctags · строки 261–361

```
264 Если (Mesh.VertexCount() < 10)
266   Возвращает false
271 Объявляет — bool bFitCapsule = false;
272 Если (Mesh.IsCompactV())
274   Записывает в bFitCapsule значение TFitCapsule3<double>::Solve(Mesh.VertexCount(), [&](int32 Index) { return Mesh.GetVertex(Index); }, CapsuleOut)
277 Иначе
279   Объявляет — TArray<FVector3d> LinearVertices;
280   Вызывает LinearVertices.Reserve(Mesh.VertexCount())
281   Перебор — for (FVector3d Position : Mesh.VerticesItr())
283     Вызывает LinearVertices.Add(Position)
285   Записывает в bFitCapsule значение TFitCapsule3<double>::Solve(LinearVertices.Num(), [&](int32 Index) { return LinearVertices[Index]; }, CapsuleOut)
288 Если (!bFitCapsule)
290   Возвращает false
296 Объявляет — double UseRadius = CapsuleOut.Radius;
297 Объявляет — double DeviationTol = 2.0 * UseRadius * RelativeDeviationTol;
298 Объявляет — double CosAngleTolerance = FMathd::Cos(FMathd::DegToRad * MaxAngleRangeDegrees);
300 Перебор — for (int32 EdgeID : Mesh.EdgeIndicesItr())
302   Объявляет — FVector3d A, B;
303   Вызывает Mesh.GetEdgeV(EdgeID, A, B)
305   Объявляет — FVector3d MidPoint = (A + B) * .5;
306   Объявляет — double ProjParam = CapsuleOut.Segment.Project(MidPoint);
309   Объявляет — FVector3d RefSegmentPt;
310   Если (ProjParam + UE_DOUBLE_KINDA_SMALL_NUMBER >= CapsuleOut.Segment.Extent)
312     Записывает в RefSegmentPt значение CapsuleOut.Segment.EndPoint()
314   Иначе
314     Если (ProjParam - UE_DOUBLE_KINDA_SMALL_NUMBER <= -CapsuleOut.Segment.Extent)
316       Записывает в RefSegmentPt значение CapsuleOut.Segment.StartPoint()
318     Иначе
321       Записывает в A значение A - (A - CapsuleOut.Segment.Center).Dot(CapsuleOut.Segment.Direction) * CapsuleOut.Segment.Direction
322       Записывает в B значение B - (B - CapsuleOut.Segment.Center).Dot(CapsuleOut.Segment.Direction) * CapsuleOut.Segment.Direction
323       Записывает в MidPoint значение (A + B) * .5
324       Записывает в RefSegmentPt значение CapsuleOut.Segment.Center
328   Объявляет — FVector3d ToA = (A - RefSegmentPt).GetSafeNormal();
329   Объявляет — FVector3d ToB = (B - RefSegmentPt).GetSafeNormal();
330   Если (ToA.Dot(ToB) <= CosAngleTolerance)
332     Возвращает false
335   Объявляет — double HalfChordLen = Distance(A, B) * 0.5;
336   Объявляет — double MaxChordHeight = UseRadius - FMathd::Sqrt(UseRadius * UseRadius - HalfChordLen * HalfChordLen);
338   Объявляет — double MidpointSignedDist = FVector3d::Distance(MidPoint, RefSegmentPt) - UseRadius;
339   Если (FMathd::Abs(MidpointSignedDist) > (MaxChordHeight + DeviationTol))
341     Возвращает false
346 Объявляет — FInterval1d ProjRange;
347 Перебор — for (int32 VertID : Mesh.VertexIndicesItr())
349   Объявляет — FVector3d Vertex = Mesh.GetVertex(VertID);
350   Объявляет — double ProjParam = CapsuleOut.Segment.Project(Vertex);
351   Вызывает ProjRange.Contain(ProjParam)
355 Если (ProjRange.Max < CapsuleOut.Segment.Extent + CapsuleOut.Radius - DeviationTol || ProjRange.Min > -CapsuleOut.Segment.Extent - CapsuleOut.Radius + DeviationTol)
357   Возвращает false
360 Возвращает true
```

<a id="sym-638062"></a>

## UE::Geometry::IsCapsuleMesh::__anonb6cb45ab0202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/ShapeDetection3.cpp, строка 275 · function

```
UE::Geometry::IsCapsuleMesh::__anonb6cb45ab0202(int32 Index)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [&]
275 Возвращает Mesh.GetVertex(Index)
```

<a id="sym-638063"></a>

## UE::Geometry::IsCapsuleMesh::__anonb6cb45ab0302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/ShapeDetection3.cpp, строка 286 · function

```
UE::Geometry::IsCapsuleMesh::__anonb6cb45ab0302(int32 Index)
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [&]
286 Возвращает LinearVertices[Index]
```

<a id="sym-638064"></a>

## FSimpleShapeElementKey::FSimpleShapeElementKey

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 33 · prototype

```
FSimpleShapeElementKey::FSimpleShapeElementKey()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638065"></a>

## FSimpleShapeElementKey::FSimpleShapeElementKey

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 35 · function

```
FSimpleShapeElementKey::FSimpleShapeElementKey(ESimpleShapeType TypeIn,int32 IndexIn,double VolumeIn)
```

AST · строки 35–37

```
36 Инициализирует — : Type(TypeIn), Index(IndexIn), Volume(VolumeIn)
37 Пустое тело функции.
```

<a id="sym-638066"></a>

## FilterContained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 42 · function

```
void FilterContained(const FSimpleShapeSet3d & Geometry,const FSphereShape3d & Sphere,const TArray<FSimpleShapeElementKey> & Elements,int32 k,TArray<bool> & RemovedInOut)
```

AST · строки 42–82

```
44 Объявляет — int32 N = Elements.Num();
45 Цикл — for (int32 j = k + 1; j < N; ++j)
47   Если (RemovedInOut[j] == false)
49     Объявляет — bool bContained = false;
50     Объявляет — int32 ElemIdx = Elements[j].Index;
51     Если (Elements[j].Type == ESimpleShapeType::Sphere)
53       Записывает в bContained значение UE::Geometry::IsInside<double>(Sphere.Sphere, Geometry.Spheres[ElemIdx].Sphere)
55     Иначе
55       Если (Elements[j].Type == ESimpleShapeType::Box)
57         Записывает в bContained значение UE::Geometry::IsInside<double>(Sphere.Sphere, Geometry.Boxes[ElemIdx].Box)
59       Иначе
59         Если (Elements[j].Type == ESimpleShapeType::Capsule)
61           Записывает в bContained значение UE::Geometry::IsInside<double>(Sphere.Sphere, Geometry.Capsules[ElemIdx].Capsule)
63         Иначе
63           Если (Elements[j].Type == ESimpleShapeType::Convex)
65             Записывает в bContained значение UE::Geometry::IsInside(Sphere.Sphere, Geometry.Convexes[ElemIdx].Mesh.VerticesItr())
67           Иначе
67             Если (Elements[j].Type == ESimpleShapeType::LevelSet)
69               Записывает в bContained значение UE::Geometry::IsInside(Sphere.Sphere, Geometry.LevelSets[ElemIdx].GetGridBox())
71             Иначе
73               Вызывает ensure(false)
76     Если (bContained)
78       Записывает в RemovedInOut[j] значение true
```

<a id="sym-638067"></a>

## FilterContained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 87 · function

```
void FilterContained(const FSimpleShapeSet3d & Geometry,const UE::Geometry::FCapsuleShape3d & Capsule,const TArray<FSimpleShapeElementKey> & Elements,int32 k,TArray<bool> & RemovedInOut)
```

AST · строки 87–127

```
89 Объявляет — int32 N = Elements.Num();
90 Цикл — for (int32 j = k + 1; j < N; ++j)
92   Если (RemovedInOut[j] == false)
94     Объявляет — bool bContained = false;
95     Объявляет — int32 ElemIdx = Elements[j].Index;
96     Если (Elements[j].Type == ESimpleShapeType::Sphere)
98       Записывает в bContained значение UE::Geometry::IsInside<double>(Capsule.Capsule, Geometry.Spheres[ElemIdx].Sphere)
100     Иначе
100       Если (Elements[j].Type == ESimpleShapeType::Box)
102         Записывает в bContained значение UE::Geometry::IsInside<double>(Capsule.Capsule, Geometry.Boxes[ElemIdx].Box)
104       Иначе
104         Если (Elements[j].Type == ESimpleShapeType::Capsule)
106           Записывает в bContained значение UE::Geometry::IsInside<double>(Capsule.Capsule, Geometry.Capsules[ElemIdx].Capsule)
108         Иначе
108           Если (Elements[j].Type == ESimpleShapeType::Convex)
110             Записывает в bContained значение UE::Geometry::IsInside(Capsule.Capsule, Geometry.Convexes[ElemIdx].Mesh.VerticesItr())
112           Иначе
112             Если (Elements[j].Type == ESimpleShapeType::LevelSet)
114               Записывает в bContained значение UE::Geometry::IsInside(Capsule.Capsule, Geometry.LevelSets[ElemIdx].GetGridBox())
116             Иначе
118               Вызывает ensure(false)
121     Если (bContained)
123       Записывает в RemovedInOut[j] значение true
```

<a id="sym-638068"></a>

## FilterContained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 132 · function

```
void FilterContained(const FSimpleShapeSet3d & Geometry,const FBoxShape3d & Box,const TArray<FSimpleShapeElementKey> & Elements,int32 k,TArray<bool> & RemovedInOut)
```

AST · строки 132–172

```
134 Объявляет — int32 N = Elements.Num();
135 Цикл — for (int32 j = k + 1; j < N; ++j)
137   Если (RemovedInOut[j] == false)
139     Объявляет — bool bContained = false;
140     Объявляет — int32 ElemIdx = Elements[j].Index;
141     Если (Elements[j].Type == ESimpleShapeType::Sphere)
143       Записывает в bContained значение UE::Geometry::IsInside<double>(Box.Box, Geometry.Spheres[ElemIdx].Sphere)
145     Иначе
145       Если (Elements[j].Type == ESimpleShapeType::Box)
147         Записывает в bContained значение UE::Geometry::IsInside<double>(Box.Box, Geometry.Boxes[ElemIdx].Box)
149       Иначе
149         Если (Elements[j].Type == ESimpleShapeType::Capsule)
151           Записывает в bContained значение UE::Geometry::IsInside<double>(Box.Box, Geometry.Capsules[ElemIdx].Capsule)
153         Иначе
153           Если (Elements[j].Type == ESimpleShapeType::Convex)
155             Записывает в bContained значение UE::Geometry::IsInside(Box.Box, Geometry.Convexes[ElemIdx].Mesh.VerticesItr())
157           Иначе
157             Если (Elements[j].Type == ESimpleShapeType::LevelSet)
159               Записывает в bContained значение UE::Geometry::IsInside(Box.Box, Geometry.LevelSets[ElemIdx].GetGridBox())
161             Иначе
163               Вызывает ensure(false)
166     Если (bContained)
168       Записывает в RemovedInOut[j] значение true
```

<a id="sym-638069"></a>

## FilterContained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 178 · function

```
void FilterContained(const FSimpleShapeSet3d & Geometry,const FConvexShape3d & Convex,const TArray<FSimpleShapeElementKey> & Elements,int32 k,TArray<bool> & RemovedInOut)
```

AST · строки 178–226

```
180 Объявляет — TArray<FHalfspace3d> Planes;
181 Перебор — for (int32 tid : Convex.Mesh.TriangleIndicesItr())
183   Объявляет — FVector3d Normal, Centroid;
183   Объявляет — double Area;
184   Вызывает Convex.Mesh.GetTriInfo(tid, Normal, Area, Centroid)
185   Вызывает Planes.Add(FHalfspace3d(Normal, Centroid))
188 Объявляет — int32 N = Elements.Num();
189 Цикл — for (int32 j = k + 1; j < N; ++j)
191   Если (RemovedInOut[j] == false)
193     Объявляет — bool bContained = false;
194     Объявляет — int32 ElemIdx = Elements[j].Index;
195     Если (Elements[j].Type == ESimpleShapeType::Sphere)
197       Записывает в bContained значение UE::Geometry::IsInsideHull<double>(Planes, Geometry.Spheres[ElemIdx].Sphere)
199     Иначе
199       Если (Elements[j].Type == ESimpleShapeType::Box)
201         Записывает в bContained значение UE::Geometry::IsInsideHull<double>(Planes, Geometry.Boxes[ElemIdx].Box)
203       Иначе
203         Если (Elements[j].Type == ESimpleShapeType::Capsule)
205           Записывает в bContained значение UE::Geometry::IsInsideHull<double>(Planes, Geometry.Capsules[ElemIdx].Capsule)
207         Иначе
207           Если (Elements[j].Type == ESimpleShapeType::Convex)
209             Записывает в bContained значение UE::Geometry::IsInsideHull<double>(Planes, Geometry.Convexes[ElemIdx].Mesh.VerticesItr())
211           Иначе
211             Если (Elements[j].Type == ESimpleShapeType::LevelSet)
213               Записывает в bContained значение UE::Geometry::IsInsideHull<double>(Planes, Geometry.LevelSets[ElemIdx].GetGridBox())
215             Иначе
217               Вызывает ensure(false)
220     Если (bContained)
222       Записывает в RemovedInOut[j] значение true
```

<a id="sym-638070"></a>

## FilterContained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 229 · function

```
void FilterContained(const FSimpleShapeSet3d & Geometry,FLevelSetShape3d & LevelSetShape,const TArray<FSimpleShapeElementKey> & Elements,int32 k,TArray<bool> & RemovedInOut)
```

AST · строки 229–271

```
231 Объявляет — TTriLinearGridInterpolant<FDenseGrid3f> GridInterp(&LevelSetShape.Grid, FVector3d::ZeroVector, LevelSetShape.CellSize, LevelSetShape.Grid.GetDimensions());
233 Объявляет — int32 N = Elements.Num();
234 Цикл — for (int32 j = k + 1; j < N; ++j)
236   Если (RemovedInOut[j] == false)
238     Объявляет — bool bContained = false;
239     Объявляет — int32 ElemIdx = Elements[j].Index;
240     Если (Elements[j].Type == ESimpleShapeType::Sphere)
242       Записывает в bContained значение UE::Geometry::IsInside(GridInterp, LevelSetShape.GridTransform, Geometry.Spheres[ElemIdx].Sphere)
244     Иначе
244       Если (Elements[j].Type == ESimpleShapeType::Box)
246         Записывает в bContained значение UE::Geometry::IsInside(GridInterp, LevelSetShape.GridTransform, Geometry.Boxes[ElemIdx].Box)
248       Иначе
248         Если (Elements[j].Type == ESimpleShapeType::Capsule)
250           Записывает в bContained значение UE::Geometry::IsInside(GridInterp, LevelSetShape.GridTransform, Geometry.Capsules[ElemIdx].Capsule)
252         Иначе
252           Если (Elements[j].Type == ESimpleShapeType::Convex)
254             Записывает в bContained значение UE::Geometry::IsInside<double>(GridInterp, LevelSetShape.GridTransform, Geometry.Convexes[ElemIdx].Mesh.VerticesItr())
256           Иначе
256             Если (Elements[j].Type == ESimpleShapeType::LevelSet)
258               Записывает в bContained значение UE::Geometry::IsInside(GridInterp, LevelSetShape.GridTransform, Geometry.LevelSets[ElemIdx].GetGridBox())
260             Иначе
262               Вызывает ensure(false)
265     Если (bContained)
267       Записывает в RemovedInOut[j] значение true
```

<a id="sym-638071"></a>

## GetElementsList

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 274 · function

```
void GetElementsList(FSimpleShapeSet3d & GeometrySet,TArray<FSimpleShapeElementKey> & Elements)
```

AST · строки 274–298

```
276 Цикл — for (int32 k = 0; k < GeometrySet.Spheres.Num(); ++k)
278   Вызывает Elements.Add(FSimpleShapeElementKey(ESimpleShapeType::Sphere, k, GeometrySet.Spheres[k].Sphere.Volume()))
280 Цикл — for (int32 k = 0; k < GeometrySet.Boxes.Num(); ++k)
282   Вызывает Elements.Add(FSimpleShapeElementKey(ESimpleShapeType::Box, k, GeometrySet.Boxes[k].Box.Volume()))
284 Цикл — for (int32 k = 0; k < GeometrySet.Capsules.Num(); ++k)
286   Вызывает Elements.Add(FSimpleShapeElementKey(ESimpleShapeType::Capsule, k, GeometrySet.Capsules[k].Capsule.Volume()))
288 Цикл — for (int32 k = 0; k < GeometrySet.Convexes.Num(); ++k)
290   Объявляет — FVector2d VolArea = TMeshQueries<FDynamicMesh3>::GetVolumeArea(GeometrySet.Convexes[k].Mesh);
291   Вызывает Elements.Add(FSimpleShapeElementKey(ESimpleShapeType::Convex, k, VolArea.X))
293 Цикл — for (int32 k = 0; k < GeometrySet.LevelSets.Num(); ++k)
295   Вызывает Elements.Add(FSimpleShapeElementKey(ESimpleShapeType::LevelSet, k, GeometrySet.LevelSets[k].GetGridBox().Volume()))
```

<a id="sym-638072"></a>

## GetElementsSortedByDecreasing

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 300 · function

```
void GetElementsSortedByDecreasing(FSimpleShapeSet3d & GeometrySet,TArray<FSimpleShapeElementKey> & Elements)
```

AST · строки 300–305

```
302 Вызывает GetElementsList(GeometrySet, Elements)
304 Вызывает Elements.Sort([](const FSimpleShapeElementKey& A, const FSimpleShapeElementKey& B) { return A.Volume > B.Volume; })
```

<a id="sym-638073"></a>

## GetElementsSortedByDecreasing::__anoncb9895c20102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 304 · function

```
GetElementsSortedByDecreasing::__anoncb9895c20102(const FSimpleShapeElementKey& A, const FSimpleShapeElementKey& B)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — []
304 Возвращает A.Volume > B.Volume
```

<a id="sym-638074"></a>

## FSimpleShapeSet3d::RemoveContainedGeometry

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 308 · function

```
void FSimpleShapeSet3d::RemoveContainedGeometry()
```

AST · строки 308–389

```
310 Объявляет — TArray<FSimpleShapeElementKey> Elements;
311 Вызывает GetElementsSortedByDecreasing(*this, Elements)
313 Объявляет — int32 N = Elements.Num();
314 Объявляет — TArray<bool> Removed;
315 Вызывает Removed.Init(false, N)
318 Цикл — for (int32 k = 0; k < N; ++k)
320   Если (Removed[k])
320     Переходит к следующей итерации — continue;
322   Объявляет — ESimpleShapeType ElemType = Elements[k].Type;
323   Объявляет — int32 ElemIdx = (int32)Elements[k].Index;
325   Если (ElemType == ESimpleShapeType::Sphere)
327     Вызывает FilterContained(*this, Spheres[ElemIdx], Elements, k, Removed)
329   Иначе
329     Если (ElemType == ESimpleShapeType::Capsule)
331       Вызывает FilterContained(*this, Capsules[ElemIdx], Elements, k, Removed)
333     Иначе
333       Если (ElemType == ESimpleShapeType::Box)
335         Вызывает FilterContained(*this, Boxes[ElemIdx], Elements, k, Removed)
337       Иначе
337         Если (ElemType == ESimpleShapeType::Convex)
339           Вызывает FilterContained(*this, Convexes[ElemIdx], Elements, k, Removed)
341         Иначе
341           Если (ElemType == ESimpleShapeType::LevelSet)
344             Вызывает FilterContained(*this, LevelSets[ElemIdx], Elements, 0, Removed)
346           Иначе
348             Вызывает ensure(false)
354 Объявляет — FSimpleShapeSet3d NewSet;
355 Цикл — for (int32 k = 0; k < N; ++k)
357   Если (Removed[k] == false)
359     Объявляет — ESimpleShapeType ElemType = Elements[k].Type;
360     Объявляет — int32 ElemIdx = Elements[k].Index;
362     Выбор ветви — switch (ElemType)
364       Ветка ESimpleShapeType::Sphere
365         Вызывает NewSet.Spheres.Add(Spheres[ElemIdx])
366         Выходит из ближайшего цикла или switch — break;
367       Ветка ESimpleShapeType::Box
368         Вызывает NewSet.Boxes.Add(Boxes[ElemIdx])
369         Выходит из ближайшего цикла или switch — break;
370       Ветка ESimpleShapeType::Capsule
371         Вызывает NewSet.Capsules.Add(Capsules[ElemIdx])
372         Выходит из ближайшего цикла или switch — break;
373       Ветка ESimpleShapeType::Convex
374         Вызывает NewSet.Convexes.Add(Convexes[ElemIdx])
375         Выходит из ближайшего цикла или switch — break;
376       Ветка ESimpleShapeType::LevelSet
377         Вызывает NewSet.LevelSets.Add(LevelSets[ElemIdx])
378         Выходит из ближайшего цикла или switch — break;
384 Записывает в Spheres значение MoveTemp(NewSet.Spheres)
385 Записывает в Boxes значение MoveTemp(NewSet.Boxes)
386 Записывает в Capsules значение MoveTemp(NewSet.Capsules)
387 Записывает в Convexes значение MoveTemp(NewSet.Convexes)
388 Записывает в LevelSets значение MoveTemp(NewSet.LevelSets)
```

<a id="sym-638075"></a>

## TransformSphereShape

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 392 · function

```
void TransformSphereShape(FSphereShape3d & SphereShape,const TransformType & Transform)
```

AST · строки 392–397

```
394 Объявляет — double RadiusScale = Transform.GetScale3D().GetAbsMin();
395 Записывает в SphereShape.Sphere.Center значение Transform.TransformPosition(SphereShape.Sphere.Center)
396 Обновляет SphereShape.Sphere.Radius операцией *= с RadiusScale
```

<a id="sym-638076"></a>

## TransformBoxShape

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 399 · function

```
void TransformBoxShape(FBoxShape3d & BoxShape,const TransformType & Transform)
```

AST · строки 399–412

```
401 Вызывает BoxShape.Box.Frame.Transform(Transform)
411 Обновляет BoxShape.Box.Extents операцией *= с Transform.GetScale3D()
```

<a id="sym-638077"></a>

## TransformCapsuleShape

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 414 · function

```
void TransformCapsuleShape(UE::Geometry::FCapsuleShape3d & CapsuleShape,const TransformType & Transform)
```

AST · строки 414–429

```
416 Объявляет — FVector3d P0 = Transform.TransformPosition(CapsuleShape.Capsule.Segment.StartPoint());
417 Объявляет — FVector3d P1 = Transform.TransformPosition(CapsuleShape.Capsule.Segment.EndPoint());
419 Записывает в CapsuleShape.Capsule.Segment.Center значение 0.5 * (P0 + P1)
420 Записывает в CapsuleShape.Capsule.Segment.Direction значение (P1 - P0)
421 Записывает в CapsuleShape.Capsule.Segment.Extent значение Normalize(CapsuleShape.Capsule.Segment.Direction) * 0.5
423 Объявляет — double CurRadius = CapsuleShape.Capsule.Radius;
424 Объявляет — FFrame3d CapsuleFrame(CapsuleShape.Capsule.Segment.Center, CapsuleShape.Capsule.Segment.Direction);
425 Объявляет — FVector3d SideVec = CapsuleFrame.PointAt(FVector3d(CurRadius, CurRadius, 0)) - CapsuleFrame.Origin;
426 Объявляет — FVector3d NewSideVec = Transform.TransformVector(SideVec);
427 Объявляет — double RadiusScale = NewSideVec.Length() / SideVec.Length();
428 Обновляет CapsuleShape.Capsule.Radius операцией *= с RadiusScale
```

<a id="sym-638078"></a>

## TransformLevelSetShape

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 432 · function

```
void TransformLevelSetShape(UE::Geometry::FLevelSetShape3d & LevelSetShape,const TransformType & Transform)
```

AST · строки 432–437

```
434 Объявляет — const FTransform3d Sub(-0.5 * LevelSetShape.CellSize * FVector3d::One());
435 Объявляет — const FTransform3d Add(0.5 * LevelSetShape.CellSize * FVector3d::One());
436 Записывает в LevelSetShape.GridTransform значение LevelSetShape.GridTransform * Sub * (FTransform3d)Transform * Add
```

<a id="sym-638079"></a>

## TransformSphereShapeByArray

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 441 · function

```
void TransformSphereShapeByArray(FSphereShape3d & SphereShape,const TransformArrayType & TransformSequence)
```

AST · строки 441–449

```
443 Перебор — for (const auto& XForm : TransformSequence)
445   Записывает в SphereShape.Sphere.Center значение XForm.TransformPosition(SphereShape.Sphere.Center)
446   Объявляет — double RadiusScale = XForm.GetScale3D().GetAbsMin();
447   Обновляет SphereShape.Sphere.Radius операцией *= с RadiusScale
```

<a id="sym-638080"></a>

## TransformBoxShapeByArray

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 451 · function

```
void TransformBoxShapeByArray(FBoxShape3d & BoxShape,const TransformArrayType & TransformSequence)
```

AST · строки 451–457

```
453 Перебор — for (const auto& XForm : TransformSequence)
455   Вызывает TransformBoxShape(BoxShape, XForm)
```

<a id="sym-638081"></a>

## TransformCapsuleShapeByArray

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 459 · function

```
void TransformCapsuleShapeByArray(UE::Geometry::FCapsuleShape3d & CapsuleShape,const TransformArrayType & TransformSequence)
```

AST · строки 459–481

```
461 Объявляет — FVector3d P0 = CapsuleShape.Capsule.Segment.StartPoint();
462 Объявляет — FVector3d P1 = CapsuleShape.Capsule.Segment.EndPoint();
464 Объявляет — double CurRadius = CapsuleShape.Capsule.Radius;
465 Объявляет — FFrame3d CapsuleFrame(CapsuleShape.Capsule.Segment.Center, CapsuleShape.Capsule.Segment.Direction);
466 Объявляет — FVector3d InitialSideVec = CapsuleFrame.PointAt(FVector3d(CurRadius, CurRadius, 0)) - CapsuleFrame.Origin;
467 Объявляет — FVector3d NewSideVec = InitialSideVec;
469 Перебор — for (const auto& XForm : TransformSequence)
471   Записывает в P0 значение XForm.TransformPosition(P0)
472   Записывает в P1 значение XForm.TransformPosition(P1)
473   Записывает в NewSideVec значение XForm.TransformVector(NewSideVec)
476 Записывает в CapsuleShape.Capsule.Segment.Center значение 0.5 * (P0 + P1)
477 Записывает в CapsuleShape.Capsule.Segment.Direction значение (P1 - P0)
478 Записывает в CapsuleShape.Capsule.Segment.Extent значение Normalize(CapsuleShape.Capsule.Segment.Direction) * 0.5
479 Объявляет — double RadiusScale = NewSideVec.Length() / InitialSideVec.Length();
480 Обновляет CapsuleShape.Capsule.Radius операцией *= с RadiusScale
```

<a id="sym-638082"></a>

## TransformLevelSetShapeByArray

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 483 · function

```
void TransformLevelSetShapeByArray(UE::Geometry::FLevelSetShape3d & LevelSetShape,const TransformArrayType & TransformSequence)
```

AST · строки 483–496

```
485 Объявляет — const FTransform3d Sub(-0.5 * LevelSetShape.CellSize * FVector3d::One());
486 Объявляет — const FTransform3d Add(0.5 * LevelSetShape.CellSize * FVector3d::One());
488 Записывает в LevelSetShape.GridTransform значение LevelSetShape.GridTransform * Sub
490 Перебор — for (const auto& XForm : TransformSequence)
492   Записывает в LevelSetShape.GridTransform значение LevelSetShape.GridTransform * XForm
495 Записывает в LevelSetShape.GridTransform значение LevelSetShape.GridTransform * Add
```

<a id="sym-638083"></a>

## FSimpleShapeSet3d::Append

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 499 · function

```
void FSimpleShapeSet3d::Append(const FSimpleShapeSet3d & OtherShapeSet)
```

AST · строки 499–527

```
501 Перебор — for (FSphereShape3d SphereShape : OtherShapeSet.Spheres)
503   Вызывает Spheres.Add(SphereShape)
506 Перебор — for (FBoxShape3d BoxShape : OtherShapeSet.Boxes)
508   Вызывает Boxes.Add(BoxShape)
511 Перебор — for (UE::Geometry::FCapsuleShape3d CapsuleShape : OtherShapeSet.Capsules)
513   Вызывает Capsules.Add(CapsuleShape)
516 Вызывает Convexes.Reserve(Convexes.Num() + OtherShapeSet.Convexes.Num())
517 Перебор — for (const FConvexShape3d& ConvexShape : OtherShapeSet.Convexes)
519   Вызывает Convexes.Add(ConvexShape)
522 Вызывает LevelSets.Reserve(LevelSets.Num() + OtherShapeSet.LevelSets.Num())
523 Перебор — for (const FLevelSetShape3d& LevelSetShape : OtherShapeSet.LevelSets)
525   Вызывает LevelSets.Add(LevelSetShape)
```

<a id="sym-638084"></a>

## FSimpleShapeSet3d::Append

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 530 · function

```
void FSimpleShapeSet3d::Append(const FSimpleShapeSet3d & OtherShapeSet,const FTransform3d & Transform)
```

AST · строки 530–563

```
532 Перебор — for (FSphereShape3d SphereShape : OtherShapeSet.Spheres)
534   Вызывает TransformSphereShape(SphereShape, Transform)
535   Вызывает Spheres.Add(SphereShape)
538 Перебор — for (FBoxShape3d BoxShape : OtherShapeSet.Boxes)
540   Вызывает TransformBoxShape(BoxShape, Transform)
541   Вызывает Boxes.Add(BoxShape)
544 Перебор — for (UE::Geometry::FCapsuleShape3d CapsuleShape : OtherShapeSet.Capsules)
546   Вызывает TransformCapsuleShape(CapsuleShape, Transform)
547   Вызывает Capsules.Add(CapsuleShape)
550 Вызывает Convexes.Reserve(Convexes.Num() + OtherShapeSet.Convexes.Num())
551 Перебор — for (const FConvexShape3d& ConvexShape : OtherShapeSet.Convexes)
553   Вызывает Convexes.Add(ConvexShape)
554   Вызывает MeshTransforms::ApplyTransform(Convexes.Last().Mesh, Transform, true)
557 Вызывает LevelSets.Reserve(LevelSets.Num() + OtherShapeSet.LevelSets.Num())
558 Перебор — for (const FLevelSetShape3d& LevelSetShape : OtherShapeSet.LevelSets)
560   Вызывает LevelSets.Add(LevelSetShape)
561   Вызывает TransformLevelSetShape(LevelSets.Last(), Transform)
```

<a id="sym-638085"></a>

## FSimpleShapeSet3d::Append

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 567 · function

```
void FSimpleShapeSet3d::Append(const FSimpleShapeSet3d & OtherShapeSet,const TArray<FTransform3d> & TransformSequence)
```

AST · строки 567–603

```
569 Перебор — for (FSphereShape3d SphereShape : OtherShapeSet.Spheres)
571   Вызывает TransformSphereShapeByArray(SphereShape, TransformSequence)
572   Вызывает Spheres.Add(SphereShape)
575 Перебор — for (FBoxShape3d BoxShape : OtherShapeSet.Boxes)
577   Вызывает TransformBoxShapeByArray(BoxShape, TransformSequence)
578   Вызывает Boxes.Add(BoxShape)
581 Перебор — for (UE::Geometry::FCapsuleShape3d CapsuleShape : OtherShapeSet.Capsules)
583   Вызывает TransformCapsuleShapeByArray(CapsuleShape, TransformSequence)
584   Вызывает Capsules.Add(CapsuleShape)
587 Вызывает Convexes.Reserve(Convexes.Num() + OtherShapeSet.Convexes.Num())
588 Перебор — for (const FConvexShape3d& ConvexShape : OtherShapeSet.Convexes)
590   Вызывает Convexes.Add(ConvexShape)
591   Перебор — for (const FTransform3d& XForm : TransformSequence)
593     Вызывает MeshTransforms::ApplyTransform(Convexes.Last().Mesh, XForm, true)
597 Вызывает LevelSets.Reserve(LevelSets.Num() + OtherShapeSet.LevelSets.Num())
598 Перебор — for (const FLevelSetShape3d& LevelSetShape : OtherShapeSet.LevelSets)
600   Вызывает LevelSets.Add(LevelSetShape)
601   Вызывает TransformLevelSetShapeByArray(LevelSets.Last(), TransformSequence)
```

<a id="sym-638086"></a>

## FSimpleShapeSet3d::Append

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 606 · function

```
void FSimpleShapeSet3d::Append(const FSimpleShapeSet3d & OtherShapeSet,const FTransformSequence3d & TransformSequence)
```

AST · строки 606–642

```
608 Перебор — for (FSphereShape3d SphereShape : OtherShapeSet.Spheres)
610   Вызывает TransformSphereShapeByArray(SphereShape, TransformSequence.GetTransforms())
611   Вызывает Spheres.Add(SphereShape)
614 Перебор — for (FBoxShape3d BoxShape : OtherShapeSet.Boxes)
616   Вызывает TransformBoxShapeByArray(BoxShape, TransformSequence.GetTransforms())
617   Вызывает Boxes.Add(BoxShape)
620 Перебор — for (UE::Geometry::FCapsuleShape3d CapsuleShape : OtherShapeSet.Capsules)
622   Вызывает TransformCapsuleShapeByArray(CapsuleShape, TransformSequence.GetTransforms())
623   Вызывает Capsules.Add(CapsuleShape)
626 Вызывает Convexes.Reserve(Convexes.Num() + OtherShapeSet.Convexes.Num())
627 Перебор — for (const FConvexShape3d& ConvexShape : OtherShapeSet.Convexes)
629   Вызывает Convexes.Add(ConvexShape)
630   Перебор — for (const FTransformSRT3d& XForm : TransformSequence.GetTransforms())
632     Вызывает MeshTransforms::ApplyTransform(Convexes.Last().Mesh, XForm, true)
636 Вызывает LevelSets.Reserve(LevelSets.Num() + OtherShapeSet.LevelSets.Num())
637 Перебор — for (const FLevelSetShape3d& LevelSetShape : OtherShapeSet.LevelSets)
639   Вызывает LevelSets.Add(LevelSetShape)
640   Вызывает TransformLevelSetShapeByArray(LevelSets.Last(), TransformSequence.GetTransforms())
```

<a id="sym-638087"></a>

## FSimpleShapeSet3d::FilterByVolume

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 647 · function

```
void FSimpleShapeSet3d::FilterByVolume(int32 MaximumCount)
```

AST · строки 647–687

```
649 Объявляет — TArray<FSimpleShapeElementKey> Elements;
650 Вызывает GetElementsSortedByDecreasing(*this, Elements)
651 Если (Elements.Num() <= MaximumCount)
653   Завершает вызов без значения
656 Объявляет — FSimpleShapeSet3d NewSet;
657 Цикл — for (int32 k = 0; k < MaximumCount; ++k)
659   Объявляет — ESimpleShapeType ElemType = Elements[k].Type;
660   Объявляет — int32 ElemIdx = Elements[k].Index;
662   Выбор ветви — switch (ElemType)
664     Ветка ESimpleShapeType::Sphere
665       Вызывает NewSet.Spheres.Add(Spheres[ElemIdx])
666       Выходит из ближайшего цикла или switch — break;
667     Ветка ESimpleShapeType::Box
668       Вызывает NewSet.Boxes.Add(Boxes[ElemIdx])
669       Выходит из ближайшего цикла или switch — break;
670     Ветка ESimpleShapeType::Capsule
671       Вызывает NewSet.Capsules.Add(Capsules[ElemIdx])
672       Выходит из ближайшего цикла или switch — break;
673     Ветка ESimpleShapeType::Convex
674       Вызывает NewSet.Convexes.Add(Convexes[ElemIdx])
675       Выходит из ближайшего цикла или switch — break;
676     Ветка ESimpleShapeType::LevelSet
677       Вызывает NewSet.LevelSets.Add(LevelSets[ElemIdx])
678       Выходит из ближайшего цикла или switch — break;
682 Записывает в Spheres значение MoveTemp(NewSet.Spheres)
683 Записывает в Boxes значение MoveTemp(NewSet.Boxes)
684 Записывает в Capsules значение MoveTemp(NewSet.Capsules)
685 Записывает в Convexes значение MoveTemp(NewSet.Convexes)
686 Записывает в LevelSets значение MoveTemp(NewSet.LevelSets)
```

<a id="sym-638088"></a>

## FSimpleShapeSet3d::ApplyTransform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 691 · function

```
void FSimpleShapeSet3d::ApplyTransform(const FTransform3d & Transform)
```

AST · строки 691–717

```
693 Перебор — for (FSphereShape3d& SphereShape : Spheres)
695   Вызывает TransformSphereShape(SphereShape, Transform)
698 Перебор — for (FBoxShape3d& BoxShape : Boxes)
700   Вызывает TransformBoxShape(BoxShape, Transform)
703 Перебор — for (UE::Geometry::FCapsuleShape3d& CapsuleShape : Capsules)
705   Вызывает TransformCapsuleShape(CapsuleShape, Transform)
708 Перебор — for (FConvexShape3d& ConvexShape : Convexes)
710   Вызывает MeshTransforms::ApplyTransform(ConvexShape.Mesh, Transform, true)
713 Перебор — for (FLevelSetShape3d& LevelSetShape : LevelSets)
715   Вызывает TransformLevelSetShape(LevelSetShape, Transform)
```

<a id="sym-638089"></a>

## FSimpleShapeSet3d::MergeShapes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 719 · function

```
bool FSimpleShapeSet3d::MergeShapes(int32 MergeAboveCount,const FMergeShapesSettings & MergeSettings)
```

AST · строки 719–972

```
721 Объявляет — int32 NumShapes = TotalElementsNum();
723 Объявляет — int32 NonLevelSet = NumShapes - LevelSets.Num();
724 Если (NumShapes <= MergeAboveCount || NonLevelSet < 2)
727   Возвращает false
730 Операция — struct FSourceShapeRef { int32 SourceIdx = -1; ESimpleShapeType ShapeType; }
736 Объявляет — TArray<FVector> HullVertices;
737 Объявляет — TArray<int32> HullVertexCounts;
738 Объявляет — TArray<double> HullVolumes;
739 Объявляет — TArray<FSourceShapeRef> HullToShapeSource;
740 Объявляет — TUniquePtr<FDynamicMesh3> CollisionMesh;
741 Если (MergeSettings.bMergeShapesProtectNegativeSpace)
743   Записывает в CollisionMesh значение MakeUnique<FDynamicMesh3>()
746 Объявляет — auto AppendGeneratorToCollisionMesh = [&CollisionMesh](const FMeshShapeGenerator& Generator) { if (!CollisionMesh) { return; } checkSlow(CollisionMesh->IsCompact()); int32 NewVertStart = CollisionMesh->MaxVertexID(); for (FVector3d V : Generator.Vertices) { CollisionMesh->AppendVertex(V); } for (FIndex3i T : Generator.Triangles) { CollisionMesh->AppendTriangle(T.A + NewVertStart, T.B + NewVertStart, T.C + NewVertStart); } };
763 Объявляет — auto TransformVertices = [](TArrayView<FVector3d> Vertices, const FTransform& Transform) { for (FVector3d& Vertex : Vertices) { Vertex = Transform.TransformPosition(Vertex); } };
770 Объявляет — auto AppendHullVertices = [&HullToShapeSource, &HullVolumes, &HullVertices, &HullVertexCounts] (TArrayView<const FVector3d> Vertices, double Volume, const FSourceShapeRef ShapeSource, const FTransform* ShapeTransform = nullptr) { check(HullToShapeSource.Num() == HullVolumes.Num()); HullToShapeSource.Add(ShapeSource); int32 HullIdxStart = HullVertices.Num(); HullVertices.Append(Vertices); if (ShapeTransform) { for (int32 Idx = HullIdxStart; Idx < HullVertices.Num(); ++Idx) { HullVertices[Idx] = ShapeTransform->TransformPosition(HullVertices[Idx]); } } HullVertexCounts.Add(Vertices.Num()); HullVolumes.Add(Volume); };
787 Объявляет — auto GeneratorVolume = [](FMeshShapeGenerator* Generator) -> double { TIndexVectorMeshArrayAdapter<FIndex3i, double, FVector3d> GenMeshAdapter(&Generator->Vertices, &Generator->Triangles); FVector2d VolArea = TMeshQueries<TIndexVectorMeshArrayAdapter<FIndex3i, double, FVector3d>>::GetVolumeArea(GenMeshAdapter); return VolArea.X; };
797 Объявляет — constexpr int32 SphereStepsPerSide = 6;
798 Объявляет — constexpr int32 CapsuleCircleSteps = 16;
799 Объявляет — constexpr int32 CapsuleHemisphereSteps = 8;
801 Цикл — for (int32 BoxIdx = 0; BoxIdx < Boxes.Num(); ++BoxIdx)
803   Объявляет — FSourceShapeRef Source{ BoxIdx, ESimpleShapeType::Box };
804   Объявляет — FOrientedBox3d OrientedBox = Boxes[BoxIdx].Box;
805   Если (CollisionMesh)
807     Объявляет — FGridBoxMeshGenerator BoxGenerator;
808     Записывает в BoxGenerator.EdgeVertices значение FIndex3i(1, 1, 1)
809     Записывает в BoxGenerator.Box значение OrientedBox
810     Вызывает BoxGenerator.Generate()
811     Вызывает AppendHullVertices(BoxGenerator.Vertices, OrientedBox.Volume(), Source)
812     Вызывает AppendGeneratorToCollisionMesh(BoxGenerator)
814   Иначе
816     Объявляет — TArray<FVector3d, TFixedAllocator<8>> BoxVertices;
817     Вызывает OrientedBox.EnumerateCorners([&](FVector3d Corner) { BoxVertices.Add(Corner); })
818     Вызывает AppendHullVertices(BoxVertices, OrientedBox.Volume(), Source)
821 Цикл — for (int32 SphereIdx = 0; SphereIdx < Spheres.Num(); ++SphereIdx)
823   Объявляет — FSourceShapeRef Source{ SphereIdx, ESimpleShapeType::Sphere };
824   Объявляет — const FSphere3d& Sphere = Spheres[SphereIdx].Sphere;
825   Объявляет — FBoxSphereGenerator SphereGenerator;
826   Записывает в SphereGenerator.Box.Frame.Origin значение Sphere.Center
827   Записывает в SphereGenerator.Radius значение (float)FMath::Max(FMathf::ZeroTolerance, Sphere.Radius)
828   Объявляет — int32 StepsPerSide = FMath::Max(1, SphereStepsPerSide);
829   Записывает в SphereGenerator.EdgeVertices значение FIndex3i(StepsPerSide, StepsPerSide, StepsPerSide)
830   Вызывает SphereGenerator.Generate()
831   Объявляет — double Volume = GeneratorVolume(&SphereGenerator);
832   Вызывает AppendHullVertices(SphereGenerator.Vertices, Volume, Source)
833   Вызывает AppendGeneratorToCollisionMesh(SphereGenerator)
835 Цикл — for (int32 CapsuleIdx = 0; CapsuleIdx < Capsules.Num(); ++CapsuleIdx)
837   Объявляет — FSourceShapeRef Source{ CapsuleIdx, ESimpleShapeType::Capsule };
838   Объявляет — const FCapsule3d& Capsule = Capsules[CapsuleIdx].Capsule;
839   Объявляет — FCapsuleGenerator CapsuleGenerator;
840   Записывает в CapsuleGenerator.Radius значение Capsule.Radius
841   Записывает в CapsuleGenerator.SegmentLength значение Capsule.Segment.Length()
842   Записывает в CapsuleGenerator.NumHemisphereArcSteps значение FMath::Max(2, CapsuleHemisphereSteps)
843   Записывает в CapsuleGenerator.NumCircleSteps значение FMath::Max(3, CapsuleCircleSteps)
844   Вызывает CapsuleGenerator.Generate()
845   Объявляет — Geometry::FQuaterniond CapsuleRot(FVector3d::ZAxisVector, Capsule.Segment.Direction);
846   Объявляет — FTransform CapsuleTransform(FRotator(CapsuleRot), Capsule.Center() - Capsule.Segment.Direction * Capsule.Segment.Length() * .5);
847   Вызывает TransformVertices(CapsuleGenerator.Vertices, CapsuleTransform)
848   Объявляет — double Volume = GeneratorVolume(&CapsuleGenerator);
849   Вызывает AppendHullVertices(CapsuleGenerator.Vertices, Volume, Source)
850   Вызывает AppendGeneratorToCollisionMesh(CapsuleGenerator)
852 Цикл — for (int32 ConvexIdx = 0; ConvexIdx < Convexes.Num(); ++ConvexIdx)
854   Объявляет — FSourceShapeRef Source{ ConvexIdx, ESimpleShapeType::Convex };
855   Объявляет — const FDynamicMesh3& Mesh = Convexes[ConvexIdx].Mesh;
856   Объявляет — double Volume = TMeshQueries<FDynamicMesh3>::GetVolumeArea(Mesh).X;
857   Перебор — for (FVector3d V : Mesh.VerticesItr())
859     Вызывает HullVertices.Add(V)
861   Вызывает HullVertexCounts.Add(Mesh.VertexCount())
862   Вызывает HullVolumes.Add(Volume)
863   Вызывает HullToShapeSource.Add(Source)
864   Если (CollisionMesh)
866     Объявляет — FDynamicMeshEditor Editor(CollisionMesh.Get());
867     Объявляет — FMeshIndexMappings UnusedMappings;
868     Вызывает Editor.AppendMesh(&Mesh, UnusedMappings)
872 Объявляет — const int32 InitialNumConvex = HullVertexCounts.Num();
874 Если (InitialNumConvex <= 1)
876   Возвращает false
879 Объявляет — TArray<int32> HullVertexStarts;
880 Вызывает HullVertexStarts.SetNumUninitialized(InitialNumConvex)
881 Записывает в HullVertexStarts[0] значение 0
882 Цикл — for (int32 HullIdx = 1, LastEnd = HullVertexCounts[0]; HullIdx < InitialNumConvex; LastEnd += HullVertexCounts[HullIdx++])
884   Записывает в HullVertexStarts[HullIdx] значение LastEnd
887 Объявляет — TArray<TPair<int32, int32>> HullProximity;
889 Объявляет — FConvexDecomposition3 Decomposition;
890 Вызывает Decomposition.InitializeFromHulls(HullVertexStarts.Num(), [&HullVolumes](int32 HullIdx) { return HullVolumes[HullIdx]; }, [&HullVertexCounts](int32 HullIdx) { return HullVertexCounts[HullIdx]; }, [&HullVertexStarts, &HullVertices](int32 HullIdx, int32 VertIdx) { return HullVertices[HullVertexStarts[HullIdx] + VertIdx]; }, HullProximity)
893 Объявляет — double MinProximityOverlapTolerance = 0;
894 Объявляет — FSphereCovering NegativeSpace;
896 Если (MergeSettings.bMergeShapesProtectNegativeSpace)
898   Объявляет — FNegativeSpaceSampleSettings SampleSettings;
899   Записывает в SampleSettings.bOnlyConnectedToHull значение MergeSettings.bIgnoreInternalNegativeSpace
900   Записывает в SampleSettings.MinRadius значение MergeSettings.NegativeSpaceMinRadius
901   Записывает в SampleSettings.ReduceRadiusMargin значение MergeSettings.NegativeSpaceTolerance
902   Записывает в SampleSettings.MinRadius значение FMath::Max(1, (MergeSettings.NegativeSpaceMinRadius + MergeSettings.NegativeSpaceTolerance) * .5)
903   Записывает в SampleSettings.SampleMethod значение FNegativeSpaceSampleSettings::ESampleMethod::VoxelSearch
904   Записывает в SampleSettings.bRequireSearchSampleCoverage значение true
905   Записывает в SampleSettings.TargetNumSamples значение 1
907   Записывает в MinProximityOverlapTolerance значение FMath::Max(SampleSettings.ReduceRadiusMargin * .5, MinProximityOverlapTolerance)
908   Объявляет — FDynamicMeshAABBTree3 CollisionAABBTree(CollisionMesh.Get(), true);
909   Объявляет — TFastWindingTree<FDynamicMesh3> CollisionFastWinding(&CollisionAABBTree, true);
910   Вызывает NegativeSpace.AddNegativeSpace(CollisionFastWinding, SampleSettings, false)
912 Объявляет — FSphereCovering* UseNegativeSpace = NegativeSpace.Num() > 0 ? &NegativeSpace : nullptr;
916 Вызывает Decomposition.InitializeProximityFromDecompositionBoundingBoxOverlaps(.25, .1, MinProximityOverlapTolerance)
918 Объявляет — int32 MaxShapeCount = FMath::Max(0, MergeAboveCount - LevelSets.Num());
919 Записывает в Decomposition.RestrictMergeSearchToLocalAfterTestNumConnections значение 1000 + MaxShapeCount * MaxShapeCount
920 Объявляет — constexpr double ErrorTolerance = 0, MinThicknessTolerance = 0;
921 Вызывает Decomposition.MergeBest(MaxShapeCount, ErrorTolerance, MinThicknessTolerance, true, false, MaxShapeCount, UseNegativeSpace, nullptr /*optional FTransform for negative space*/)
924 Если (Decomposition.NumHulls() == InitialNumConvex)
926   Возвращает false
930 Объявляет — TArray<FSphereShape3d> SourceSpheres = MoveTemp(Spheres);
931 Объявляет — TArray<FBoxShape3d> SourceBoxes = MoveTemp(Boxes);
932 Объявляет — TArray<UE::Geometry::FCapsuleShape3d> SourceCapsules = MoveTemp(Capsules);
933 Объявляет — TArray<FConvexShape3d> SourceConvexes = MoveTemp(Convexes);
935 Цикл — for (int32 HullIdx = 0; HullIdx < Decomposition.Decomposition.Num(); ++HullIdx)
937   Объявляет — const FConvexDecomposition3::FConvexPart& Part = Decomposition.Decomposition[HullIdx];
939   Если (Part.HullSourceID >= 0)
941     Объявляет — const FSourceShapeRef& SourceRef = HullToShapeSource[Part.HullSourceID];
942     Объявляет — bool bHandledShape = true;
943     Выбор ветви — switch (SourceRef.ShapeType)
945       Ветка ESimpleShapeType::Box
946         Вызывает Boxes.Add(SourceBoxes[SourceRef.SourceIdx])
947         Выходит из ближайшего цикла или switch — break;
948       Ветка ESimpleShapeType::Sphere
949         Вызывает Spheres.Add(SourceSpheres[SourceRef.SourceIdx])
950         Выходит из ближайшего цикла или switch — break;
951       Ветка ESimpleShapeType::Capsule
952         Вызывает Capsules.Add(SourceCapsules[SourceRef.SourceIdx])
953         Выходит из ближайшего цикла или switch — break;
954       Ветка ESimpleShapeType::Convex
955         Вызывает Convexes.Add(MoveTemp(SourceConvexes[SourceRef.SourceIdx]))
956         Выходит из ближайшего цикла или switch — break;
957       Ветка default
959         Вызывает ensureMsgf(false, TEXT("Unhandled shape element type could not be restored from source shapes"))
960         Записывает в bHandledShape значение false
962     Если (bHandledShape)
964       Переходит к следующей итерации — continue;
968   Вызывает Convexes.Emplace(Decomposition.GetHullMesh(HullIdx))
971 Возвращает true
```

<a id="sym-638090"></a>

## FSimpleShapeSet3d::MergeShapes::__anoncb9895c20202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 747 · function

```
FSimpleShapeSet3d::MergeShapes::__anoncb9895c20202(const FMeshShapeGenerator& Generator)
```

Лямбда AST · строки 747–762

```
746 Захват лямбды — [&CollisionMesh]
748 Если (!CollisionMesh)
750   Завершает вызов без значения
752 Вызывает checkSlow(CollisionMesh->IsCompact())
753 Объявляет — int32 NewVertStart = CollisionMesh->MaxVertexID();
754 Перебор — for (FVector3d V : Generator.Vertices)
756   Вызывает CollisionMesh->AppendVertex(V)
758 Перебор — for (FIndex3i T : Generator.Triangles)
760   Вызывает CollisionMesh->AppendTriangle(T.A + NewVertStart, T.B + NewVertStart, T.C + NewVertStart)
```

<a id="sym-638091"></a>

## FSimpleShapeSet3d::MergeShapes::__anoncb9895c20302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 764 · function

```
FSimpleShapeSet3d::MergeShapes::__anoncb9895c20302(TArrayView<FVector3d> Vertices, const FTransform& Transform)
```

Лямбда AST · строки 764–769

```
763 Захват лямбды — []
765 Перебор — for (FVector3d& Vertex : Vertices)
767   Записывает в Vertex значение Transform.TransformPosition(Vertex)
```

<a id="sym-638092"></a>

## FSimpleShapeSet3d::MergeShapes::__anoncb9895c20402

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 772 · function

```
FSimpleShapeSet3d::MergeShapes::__anoncb9895c20402(TArrayView<const FVector3d> Vertices, double Volume, const FSourceShapeRef ShapeSource, const FTransform* ShapeTransform = nullptr)
```

Лямбда AST · строки 772–786

```
770 Захват лямбды — [&HullToShapeSource, &HullVolumes, &HullVertices, &HullVertexCounts]
773 Вызывает check(HullToShapeSource.Num() == HullVolumes.Num())
774 Вызывает HullToShapeSource.Add(ShapeSource)
775 Объявляет — int32 HullIdxStart = HullVertices.Num();
776 Вызывает HullVertices.Append(Vertices)
777 Если (ShapeTransform)
779   Цикл — for (int32 Idx = HullIdxStart; Idx < HullVertices.Num(); ++Idx)
781     Записывает в HullVertices[Idx] значение ShapeTransform->TransformPosition(HullVertices[Idx])
784 Вызывает HullVertexCounts.Add(Vertices.Num())
785 Вызывает HullVolumes.Add(Volume)
```

<a id="sym-638093"></a>

## FSimpleShapeSet3d::MergeShapes::__anoncb9895c20502

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 788 · function

```
double FSimpleShapeSet3d::MergeShapes::__anoncb9895c20502(FMeshShapeGenerator* Generator)
```

Лямбда AST · строки 788–792

```
787 Захват лямбды — []
789 Объявляет — TIndexVectorMeshArrayAdapter<FIndex3i, double, FVector3d> GenMeshAdapter(&Generator->Vertices, &Generator->Triangles);
790 Объявляет — FVector2d VolArea = TMeshQueries<TIndexVectorMeshArrayAdapter<FIndex3i, double, FVector3d>>::GetVolumeArea(GenMeshAdapter);
791 Возвращает VolArea.X
```

<a id="sym-638094"></a>

## FSimpleShapeSet3d::MergeShapes::__anoncb9895c20602

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 817 · function

```
FSimpleShapeSet3d::MergeShapes::__anoncb9895c20602(FVector3d Corner)
```

Лямбда AST · строки 817–817

```
817 Захват лямбды — [&]
817 Вызывает BoxVertices.Add(Corner)
```

<a id="sym-638095"></a>

## FSimpleShapeSet3d::MergeShapes::__anoncb9895c20702

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 891 · function

```
FSimpleShapeSet3d::MergeShapes::__anoncb9895c20702(int32 HullIdx)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-638095)

<a id="sym-638096"></a>

## FSimpleShapeSet3d::MergeShapes::__anoncb9895c20802

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 891 · function

```
FSimpleShapeSet3d::MergeShapes::__anoncb9895c20802(int32 HullIdx)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-638096)

<a id="sym-638097"></a>

## FSimpleShapeSet3d::MergeShapes::__anoncb9895c20902

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/ShapeApproximation/SimpleShapeSet3.cpp, строка 892 · function

```
FSimpleShapeSet3d::MergeShapes::__anoncb9895c20902(int32 HullIdx, int32 VertIdx)
```

Лямбда AST · строки 892–892

```
892 Захват лямбды — [&HullVertexStarts, &HullVertices]
892 Возвращает HullVertices[HullVertexStarts[HullIdx] + VertIdx]
```

<a id="sym-638098"></a>

## UE::MeshDeformation::ConstructConstrainedMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/ConstrainedMeshDeformer.cpp, строка 7 · function

```
TUniquePtr<UE::Solvers::IConstrainedMeshSolver> UE::MeshDeformation::ConstructConstrainedMeshDeformer(const ELaplacianWeightScheme WeightScheme,const FDynamicMesh3 & DynamicMesh)
```

Границы Ctags · строки 7–11

```
9 Объявляет — TUniquePtr<UE::Solvers::IConstrainedMeshSolver> Deformer(new FConstrainedMeshDeformer(DynamicMesh, WeightScheme));
10 Возвращает Deformer
```

<a id="sym-638099"></a>

## UE::MeshDeformation::ConstructUniformConstrainedMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/ConstrainedMeshDeformer.cpp, строка 13 · function

```
TUniquePtr<UE::Solvers::IConstrainedMeshSolver> UE::MeshDeformation::ConstructUniformConstrainedMeshDeformer(const UE::MeshDeformation::FDynamicGraph3d & Graph)
```

Границы Ctags · строки 13–17

```
15 Объявляет — TUniquePtr<UE::Solvers::IConstrainedMeshSolver> Deformer(new FConstrainedMeshDeformer(Graph));
16 Возвращает Deformer
```

<a id="sym-638100"></a>

## UE::MeshDeformation::ConstructSoftMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/ConstrainedMeshDeformer.cpp, строка 19 · function

```
TUniquePtr<UE::Solvers::IConstrainedLaplacianMeshSolver> UE::MeshDeformation::ConstructSoftMeshDeformer(const FDynamicMesh3 & DynamicMesh)
```

Границы Ctags · строки 19–23

```
21 Объявляет — TUniquePtr<UE::Solvers::IConstrainedLaplacianMeshSolver> Deformer(new FSoftMeshDeformer(DynamicMesh));
22 Возвращает Deformer
```

<a id="sym-638101"></a>

## UE::MeshDeformation::ConstructConstrainedMeshSmoother

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/ConstrainedMeshSmoother.cpp, строка 7 · function

```
TUniquePtr<UE::Solvers::IConstrainedMeshSolver> UE::MeshDeformation::ConstructConstrainedMeshSmoother(const ELaplacianWeightScheme WeightScheme,const FDynamicMesh3 & DynamicMesh)
```

Границы Ctags · строки 7–11

```
9 Объявляет — TUniquePtr<UE::Solvers::IConstrainedMeshSolver> Deformer(new FBiHarmonicMeshSmoother(DynamicMesh, WeightScheme));
10 Возвращает Deformer
```

<a id="sym-638102"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshSmoother,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-638103"></a>

## ComputeDistSqrd

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 18 · function

```
double ComputeDistSqrd(const FSOAPositions & VecA,const FSOAPositions & VecB)
```

AST · строки 18–58

```
20 Объявляет — const int32 NumA = VecA.Num();
21 Объявляет — const int32 NumB = VecB.Num();
22 Вызывает checkSlow(NumA == NumB)
24 Ветка препроцессора — #if 0
26   Объявляет — double Tmp = (VecA.Array(0) - VecB.Array(0)).dot(VecA.Array(0) - VecB.Array(0)) + (VecA.Array(1) - VecB.Array(1)).dot(VecA.Array(1) - VecB.Array(1)) + (VecA.Array(2) - VecB.Array(2)).dot(VecA.Array(2) - VecB.Array(2));
33 Объявляет — double DistSqrd = 0.;
35 Объявляет — const auto& AX = VecA.Array(0);
36 Объявляет — const auto& AY = VecA.Array(1);
37 Объявляет — const auto& AZ = VecA.Array(2);
39 Объявляет — const auto& BX = VecB.Array(0);
40 Объявляет — const auto& BY = VecB.Array(1);
41 Объявляет — const auto& BZ = VecB.Array(2);
44 Цикл — for (int32 i = 0; i < NumA; ++i)
46   Объявляет — double TmpX = AX(i) - BX(i);
47   Объявляет — double TmpY = AY(i) - BY(i);
48   Объявляет — double TmpZ = AZ(i) - BZ(i);
50   Обновляет TmpX операцией *= с TmpX
51   Обновляет TmpY операцией *= с TmpY
52   Обновляет TmpZ операцией *= с TmpZ
53   Объявляет — double TmpT = TmpX + TmpY + TmpZ;
54   Обновляет DistSqrd операцией += с TmpT
57 Возвращает DistSqrd
```

<a id="sym-638104"></a>

## FConstrainedMeshDeformationSolver::~FConstrainedMeshDeformationSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 61 · function

```
FConstrainedMeshDeformationSolver::~FConstrainedMeshDeformationSolver()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-638105"></a>

## FConstrainedMeshDeformationSolver::FConstrainedMeshDeformationSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 65 · function

```
FConstrainedMeshDeformationSolver::FConstrainedMeshDeformationSolver(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme Scheme,const EMatrixSolverType MatrixSolverType)
```

AST · строки 65–73

```
66 Инициализирует — : VertexCount(DynamicMesh.VertexCount())
68 Объявляет — FSparseMatrixD LaplacianInternal;
69 Объявляет — FSparseMatrixD LaplacianBoundary;
70 Вызывает ConstructLaplacian(Scheme, DynamicMesh, VtxLinearization, LaplacianInternal, LaplacianBoundary)
72 Вызывает Init(DynamicMesh, Scheme, MatrixSolverType, LaplacianInternal, LaplacianBoundary)
```

<a id="sym-638106"></a>

## FConstrainedMeshDeformationSolver::AddConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 75 · function

```
void FConstrainedMeshDeformationSolver::AddConstraint(const int32 VtxId,const double Weight,const FVector3d & Pos,const bool bPostFix)
```

AST · строки 75–102

```
77 Объявляет — const auto& ToIndex = VtxLinearization.ToIndex();
79 Если (VtxId > ToIndex.Num())
81   Завершает вызов без значения
84 Объявляет — const int32 Index = ToIndex[VtxId];
87 Если (Index != FDynamicMesh3::InvalidID && Index < InternalVertexCount)
89   Записывает в bConstraintPositionsDirty значение true
90   Записывает в bConstraintWeightsDirty значение true
92   Объявляет — FConstraintPosition NewConstraint;
93   Записывает в NewConstraint.ElementID значение VtxId
94   Записывает в NewConstraint.ConstraintIndex значение Index
95   Записывает в NewConstraint.Position значение Pos
96   Записывает в NewConstraint.Weight значение Weight
97   Записывает в NewConstraint.bPostFix значение bPostFix
99   Вызывает ConstraintPositionMap.Add(TTuple<int32, FConstraintPosition>(Index, NewConstraint))
100   Вызывает ConstraintWeightMap.Add(TTuple<int32, double>(Index, Weight))
```

<a id="sym-638107"></a>

## FConstrainedMeshDeformationSolver::UpdateConstraintPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 105 · function

```
bool FConstrainedMeshDeformationSolver::UpdateConstraintPosition(const int32 VtxId,const FVector3d & Pos,const bool bPostFix)
```

AST · строки 105–130

```
107 Объявляет — bool Result = false;
108 Объявляет — const auto& ToIndex = VtxLinearization.ToIndex();
110 Если (VtxId > ToIndex.Num())
112   Возвращает Result
115 Объявляет — const int32 Index = ToIndex[VtxId];
118 Если (Index != FDynamicMesh3::InvalidID && Index < InternalVertexCount)
120   Объявляет — FConstraintPosition* Found = ConstraintPositionMap.Find(Index);
121   Если (ensure(Found != nullptr))
123     Записывает в Found->Position значение Pos
124     Записывает в Found->bPostFix значение bPostFix
125     Записывает в bConstraintPositionsDirty значение true
126     Записывает в Result значение true
129 Возвращает Result
```

<a id="sym-638108"></a>

## FConstrainedMeshDeformationSolver::UpdateConstraintWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 132 · function

```
bool FConstrainedMeshDeformationSolver::UpdateConstraintWeight(const int32 VtxId,const double Weight)
```

AST · строки 132–153

```
134 Объявляет — bool Result = false;
135 Объявляет — const auto& ToIndex = VtxLinearization.ToIndex();
137 Если (VtxId > ToIndex.Num())
139   Возвращает Result
142 Объявляет — const int32 Index = ToIndex[VtxId];
143 Если (Index != FDynamicMesh3::InvalidID && Index < InternalVertexCount)
145   Записывает в bConstraintWeightsDirty значение true
148   Вызывает ConstraintWeightMap.Add(TTuple<int32, double>(Index, Weight))
150   Записывает в Result значение ConstraintPositionMap.Contains(VtxId)
152 Возвращает Result
```

<a id="sym-638109"></a>

## FConstrainedMeshDeformationSolver::IsConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 156 · function

```
bool FConstrainedMeshDeformationSolver::IsConstrained(const int32 VtxId) const
```

AST · строки 156–175

```
158 Объявляет — bool Result = false;
160 Объявляет — const auto& ToIndex = VtxLinearization.ToIndex();
162 Если (VtxId > ToIndex.Num())
164   Возвращает Result
167 Объявляет — const int32 Index = ToIndex[VtxId];
169 Если (Index != FDynamicMesh3::InvalidID && Index < InternalVertexCount)
171   Записывает в Result значение ConstraintWeightMap.Contains(Index)
174 Возвращает Result
```

<a id="sym-638110"></a>

## FConstrainedMeshDeformationSolver::UpdateSolverConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 177 · function

```
void FConstrainedMeshDeformationSolver::UpdateSolverConstraints()
```

AST · строки 177–190

```
179 Если (bConstraintWeightsDirty)
181   Вызывает ConstrainedSolver->SetConstraintWeights(ConstraintWeightMap)
182   Записывает в bConstraintWeightsDirty значение false
185 Если (bConstraintPositionsDirty)
187   Вызывает ConstrainedSolver->SetContraintPositions(ConstraintPositionMap)
188   Записывает в bConstraintPositionsDirty значение false
```

<a id="sym-638111"></a>

## FConstrainedMeshDeformationSolver::CopyInternalPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 192 · function

```
bool FConstrainedMeshDeformationSolver::CopyInternalPositions(const FSOAPositions & PositionalVector,TArray<FVector3d> & LinearArray) const
```

AST · строки 192–224

```
196 Объявляет — const int32 Num = PositionalVector.Num();
199 Если (!PositionalVector.bHasSize(Num))
201   Возвращает false
204 Вызывает checkSlow(Num == InternalVertexCount)
207 Объявляет — const auto& ToVtxId = VtxLinearization.ToId();
208 Объявляет — const int32 MaxVtxId = ToVtxId.Num();
210 Если (LinearArray.Num() != MaxVtxId)
212   Возвращает false
216 Цикл — for (int32 i = 0; i < InternalVertexCount; ++i)
218   Объявляет — const int32 VtxId = ToVtxId[i];
220   Записывает в LinearArray[VtxId] значение FVector3d(PositionalVector.X(i), PositionalVector.Y(i), PositionalVector.Z(i))
223 Возвращает true
```

<a id="sym-638112"></a>

## FConstrainedMeshDeformationSolver::CopyBoundaryPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 226 · function

```
bool FConstrainedMeshDeformationSolver::CopyBoundaryPositions(TArray<FVector3d> & LinearArray) const
```

AST · строки 226–245

```
228 Объявляет — const auto& ToVtxId = VtxLinearization.ToId();
229 Объявляет — const int32 MaxVtxId = ToVtxId.Num();
231 Если (LinearArray.Num() != MaxVtxId)
233   Возвращает false
236 Объявляет — int32 BoundaryVertexCount = VertexCount - InternalVertexCount;
238 Цикл — for (int32 i = 0; i < BoundaryVertexCount; ++i)
240   Объявляет — const int32 VtxId = ToVtxId[i + InternalVertexCount];
241   Записывает в LinearArray[VtxId] значение FVector3d(BoundaryPositions.X(i), BoundaryPositions.Y(i), BoundaryPositions.Z(i))
244 Возвращает true
```

<a id="sym-638113"></a>

## FConstrainedMeshDeformationSolver::UpdateWithPostFixConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 249 · function

```
void FConstrainedMeshDeformationSolver::UpdateWithPostFixConstraints(FSOAPositions & PositionVector) const
```

AST · строки 249–266

```
251 Перебор — for (const auto& ConstraintPosition : ConstraintPositionMap)
253   Объявляет — const int32 Index = ConstraintPosition.Key;
254   Объявляет — const FConstraintPosition& Constraint = ConstraintPosition.Value;
256   Вызывает checkSlow(Index < InternalVertexCount)
260   Если (Constraint.bPostFix)
262     Объявляет — const FVector3d& Pos = Constraint.Position;
263     Вызывает PositionVector.SetXYZ(Index, Pos)
```

<a id="sym-638114"></a>

## FConstrainedMeshDeformationSolver::SetMaxIterations

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 271 · function

```
bool FConstrainedMeshDeformationSolver::SetMaxIterations(int32 MaxIterations)
```

AST · строки 271–280

```
273 Объявляет — IIterativeMatrixSolverBase* Solver = ConstrainedSolver->GetMatrixSolverIterativeBase();
274 Если (Solver)
276   Вызывает Solver->SetIterations(MaxIterations)
277   Возвращает true
279 Возвращает false
```

<a id="sym-638115"></a>

## FConstrainedMeshDeformationSolver::SetTolerance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 282 · function

```
bool FConstrainedMeshDeformationSolver::SetTolerance(double Tol)
```

AST · строки 282–291

```
284 Объявляет — IIterativeMatrixSolverBase* Solver = ConstrainedSolver->GetMatrixSolverIterativeBase();
285 Если (Solver)
287   Вызывает Solver->SetTolerance(Tol)
288   Возвращает true
290 Возвращает false
```

<a id="sym-638116"></a>

## FSoftMeshDeformationSolver::FSoftMeshDeformationSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 304 · function

```
FSoftMeshDeformationSolver::FSoftMeshDeformationSolver(const FDynamicMesh3 & DynamicMesh)
```

AST · строки 304–336

```
306 Объявляет — EMatrixSolverType MatrixSolverType = EMatrixSolverType::LU;
308 Операция — typedef FSparseMatrixD::Scalar ScalarT;
309 Операция — typedef Eigen::Triplet<ScalarT> MatrixTripletT;
312 Вызывает VtxLinearization.Reset(DynamicMesh)
314 Объявляет — const TArray<int32>& ToMeshV = VtxLinearization.ToId();
315 Объявляет — const TArray<int32>& ToIndex = VtxLinearization.ToIndex();
316 Объявляет — const int32 NumVerts = VtxLinearization.NumVerts();
318 Объявляет — FEigenSparseMatrixAssembler LaplacianAssembler(NumVerts, NumVerts);
320 Вызывает UE::MeshDeformation::ConstructFullCotangentLaplacian<double>(DynamicMesh, VtxLinearization, LaplacianAssembler, UE::MeshDeformation::ECotangentWeightMode::ClampedMagnitude, UE::MeshDeformation::ECotangentAreaMode::VoronoiArea)
324 Объявляет — FSparseMatrixD CotangentLaplacian;
325 Вызывает LaplacianAssembler.ExtractResult(CotangentLaplacian)
327 Вызывает checkSlow(CotangentLaplacian.rows() == CotangentLaplacian.cols())
329 Объявляет — TUniquePtr<FSparseMatrixD> LTLPtr(new FSparseMatrixD(CotangentLaplacian.rows(), CotangentLaplacian.cols()));
330 Объявляет — FSparseMatrixD& LTLMatrix = *(LTLPtr);
334 Записывает в LTLMatrix значение CotangentLaplacian.transpose() * CotangentLaplacian
335 Вызывает ConstrainedSolver.Reset(new FConstrainedSolver(LTLPtr, MatrixSolverType))
```

<a id="sym-638117"></a>

## FSoftMeshDeformationSolver::~FSoftMeshDeformationSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 338 · function

```
FSoftMeshDeformationSolver::~FSoftMeshDeformationSolver()
```

AST · строки 338–340

```
339 Пустое тело функции.
```

<a id="sym-638118"></a>

## FSoftMeshDeformationSolver::UpdateSolverConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 344 · function

```
void FSoftMeshDeformationSolver::UpdateSolverConstraints()
```

AST · строки 344–357

```
346 Если (bConstraintWeightsDirty)
348   Вызывает ConstrainedSolver->SetConstraintWeights(ConstraintMap)
349   Записывает в bConstraintWeightsDirty значение false
352 Если (bConstraintPositionsDirty)
354   Вызывает ConstrainedSolver->SetContraintPositions(ConstraintMap)
355   Записывает в bConstraintPositionsDirty значение false
```

<a id="sym-638119"></a>

## FSoftMeshDeformationSolver::AddConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 361 · function

```
void FSoftMeshDeformationSolver::AddConstraint(const int32 VtxId,const double Weight,const FVector3d & Position,const bool bPostFix)
```

AST · строки 361–377

```
363 Если (ensure(VtxLinearization.IsValidId(VtxId)) == false)
363   Завершает вызов без значения
364 Объявляет — int32 Index = VtxLinearization.GetIndex(VtxId);
366 Объявляет — FPositionConstraint NewConstraint;
367 Записывает в NewConstraint.ElementID значение VtxId
368 Записывает в NewConstraint.ConstraintIndex значение Index
369 Записывает в NewConstraint.Position значение Position
370 Записывает в NewConstraint.Weight значение Weight
371 Записывает в NewConstraint.bPostFix значение bPostFix
373 Вызывает ConstraintMap.Add(Index, NewConstraint)
375 Записывает в bConstraintPositionsDirty значение true
376 Записывает в bConstraintWeightsDirty значение true
```

<a id="sym-638120"></a>

## FSoftMeshDeformationSolver::UpdateConstraintPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 380 · function

```
bool FSoftMeshDeformationSolver::UpdateConstraintPosition(const int32 VtxId,const FVector3d & NewPosition,const bool bPostFix)
```

AST · строки 380–394

```
382 Если (ensure(VtxLinearization.IsValidId(VtxId)) == false)
382   Возвращает false
383 Объявляет — int32 Index = VtxLinearization.GetIndex(VtxId);
385 Объявляет — FPositionConstraint* Found = ConstraintMap.Find(Index);
386 Если (ensure(Found != nullptr))
388   Записывает в Found->Position значение NewPosition
389   Записывает в Found->bPostFix значение bPostFix
390   Записывает в bConstraintPositionsDirty значение true
391   Возвращает true
393 Возвращает false
```

<a id="sym-638121"></a>

## FSoftMeshDeformationSolver::UpdateConstraintWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 397 · function

```
bool FSoftMeshDeformationSolver::UpdateConstraintWeight(const int32 VtxId,const double NewWeight)
```

AST · строки 397–410

```
399 Если (ensure(VtxLinearization.IsValidId(VtxId)) == false)
399   Возвращает false
400 Объявляет — int32 Index = VtxLinearization.GetIndex(VtxId);
402 Объявляет — FPositionConstraint* Found = ConstraintMap.Find(Index);
403 Если (ensure(Found != nullptr))
405   Записывает в Found->Weight значение NewWeight
406   Записывает в bConstraintWeightsDirty значение true
407   Возвращает true
409 Возвращает false
```

<a id="sym-638122"></a>

## FSoftMeshDeformationSolver::IsConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 413 · function

```
bool FSoftMeshDeformationSolver::IsConstrained(const int32 VtxId) const
```

AST · строки 413–418

```
415 Если (VtxLinearization.IsValidId(VtxId) == false)
415   Возвращает false
416 Объявляет — int32 Index = VtxLinearization.GetIndex(VtxId);
417 Возвращает ConstraintMap.Contains(Index)
```

<a id="sym-638123"></a>

## FSoftMeshDeformationSolver::ClearConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 421 · function

```
void FSoftMeshDeformationSolver::ClearConstraints()
```

AST · строки 421–426

```
423 Вызывает ConstraintMap.Empty()
424 Записывает в bConstraintPositionsDirty значение true
425 Записывает в bConstraintWeightsDirty значение true
```

<a id="sym-638124"></a>

## FSoftMeshDeformationSolver::UpdateLaplacianScale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 430 · function

```
void FSoftMeshDeformationSolver::UpdateLaplacianScale(double UniformScale)
```

Выполняет присваивание LaplacianScale из UniformScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 430–433

```
432 Записывает в LaplacianScale значение UniformScale
```

<a id="sym-638125"></a>

## FSoftMeshDeformationSolver::HasLaplacianScale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 435 · function

```
bool FSoftMeshDeformationSolver::HasLaplacianScale() const
```

Результат определяет оператор != для левого операнда LaplacianScale и правого операнда 1.0.

AST · строки 435–438

```
437 Возвращает LaplacianScale != 1.0
```

<a id="sym-638126"></a>

## FSoftMeshDeformationSolver::GetLaplacianScale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.cpp, строка 440 · function

```
double FSoftMeshDeformationSolver::GetLaplacianScale(int32 Index) const
```

AST · строки 440–443

```
442 Возвращает LaplacianScale
```

<a id="sym-638127"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::FConstrainedMeshDeformationSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 39 · prototype

```
UE_API UE::Geometry::FConstrainedMeshDeformationSolver::FConstrainedMeshDeformationSolver(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme Scheme,const EMatrixSolverType MatrixSolverType)
```

[Разбор связанной реализации](symbols-0639.md#sym-638105)

<a id="sym-638128"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::~FConstrainedMeshDeformationSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 40 · prototype

```
UE_API UE::Geometry::FConstrainedMeshDeformationSolver::~FConstrainedMeshDeformationSolver()
```

[Разбор связанной реализации](symbols-0639.md#sym-638104)

<a id="sym-638129"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::FConstrainedMeshDeformationSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 44 · prototype

```
UE::Geometry::FConstrainedMeshDeformationSolver::FConstrainedMeshDeformationSolver(const MeshType & Mesh,const EMatrixSolverType MatrixSolverType)
```

[Разбор связанной реализации](symbols-0639.md#sym-638146)

Комментарий исходника

```
Create the solver using a generic mesh type. Assume uniform weight scheme.
```

<a id="sym-638130"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::AddConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 47 · prototype

```
UE_API void UE::Geometry::FConstrainedMeshDeformationSolver::AddConstraint(const int32 VtxId,const double Weight,const FVector3d & Pos,const bool bPostFix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638106)

Комментарий исходника

```
Add constraint associated with given vertex id.  Boundary vertices will be ignored
```

<a id="sym-638131"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::UpdateConstraintPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 50 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshDeformationSolver::UpdateConstraintPosition(const int32 VtxId,const FVector3d & Position,const bool bPostFix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638107)

Комментарий исходника

```
Update the position of an existing constraint.  Bool return if a corresponding constraint weight exists. Boundary vertices will be ignored (and return false).
```

<a id="sym-638132"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::UpdateConstraintWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 53 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshDeformationSolver::UpdateConstraintWeight(const int32 VtxId,const double Weight)
```

[Разбор связанной реализации](symbols-0639.md#sym-638108)

Комментарий исходника

```
The underlying solver will have to refactor the matrix if this is done. Bool return if a corresponding constraint position exists. Boundary vertices will be ignored (and return false).
```

<a id="sym-638133"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::ClearConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 56 · function

```
void UE::Geometry::FConstrainedMeshDeformationSolver::ClearConstraints()
```

AST · строки 56–56

```
56 Вызывает FConstrainedMeshDeformationSolver::ClearConstraintPositions()
56 Вызывает FConstrainedMeshDeformationSolver::ClearConstraintWeights()
```

<a id="sym-638134"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::ClearConstraintWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 58 · function

```
void UE::Geometry::FConstrainedMeshDeformationSolver::ClearConstraintWeights()
```

AST · строки 58–58

```
58 Вызывает ConstraintWeightMap.Empty()
58 Записывает в bConstraintWeightsDirty значение true
```

<a id="sym-638135"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::ClearConstraintPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 60 · function

```
void UE::Geometry::FConstrainedMeshDeformationSolver::ClearConstraintPositions()
```

AST · строки 60–60

```
60 Вызывает ConstraintPositionMap.Empty()
60 Записывает в bConstraintPositionsDirty значение true
```

<a id="sym-638136"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::IsConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 64 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshDeformationSolver::IsConstrained(const int32 VtxId) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638109)

Комментарий исходника

```
Test if for constraint associated with given vertex id. Will return false for any boundary vert.
```

<a id="sym-638137"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::Deform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 66 · function

```
bool UE::Geometry::FConstrainedMeshDeformationSolver::Deform(TArray<FVector3d> & PositionBuffer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-638138"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::UpdateSolverConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 70 · prototype

```
UE_API void UE::Geometry::FConstrainedMeshDeformationSolver::UpdateSolverConstraints()
```

[Разбор связанной реализации](symbols-0639.md#sym-638110)

Комментарий исходника

```
Sync constraints with internal solver.  If in the process any internal matrix factoring is dirty, it will be rebuilt.
Note: this is called from within the Deform() method.   Only call this method if you want to trigger the matrix refactor yourself.
```

<a id="sym-638139"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::SetMaxIterations

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 77 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshDeformationSolver::SetMaxIterations(int32 MaxIterations)
```

[Разбор связанной реализации](symbols-0639.md#sym-638114)

<a id="sym-638140"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::SetTolerance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 78 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshDeformationSolver::SetTolerance(double Tol)
```

[Разбор связанной реализации](symbols-0639.md#sym-638115)

<a id="sym-638141"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::Init

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 85 · function

```
void UE::Geometry::FConstrainedMeshDeformationSolver::Init(const MeshType & Mesh,const ELaplacianWeightScheme Scheme,const EMatrixSolverType MatrixSolverType,const FSparseMatrixD & LaplacianInternal,const FSparseMatrixD & LaplacianBoundary)
```

AST · строки 85–128

```
88 Объявляет — const int32 BoundaryVertexCount = VtxLinearization.NumBoundaryVerts();
91 Записывает в InternalVertexCount значение VertexCount - BoundaryVertexCount
95 Объявляет — const auto ToVertId = VtxLinearization.ToId();
96 Вызывает BoundaryPositions.SetZero(BoundaryVertexCount)
97 Цикл — for (int32 i = 0; i < BoundaryVertexCount; ++i)
99   Объявляет — const int32 VtxId = ToVertId[i + InternalVertexCount];
100   Объявляет — const FVector3d Pos = Mesh.GetVertex(VtxId);
101   Вызывает BoundaryPositions.SetXYZ(i, Pos)
105 Вызывает checkSlow(LaplacianInternal.rows() == LaplacianInternal.cols())
107 Объявляет — TUniquePtr<FSparseMatrixD> LTLPtr(new FSparseMatrixD(LaplacianInternal.rows(), LaplacianInternal.cols()));
108 Объявляет — FSparseMatrixD& LTLMatrix = *(LTLPtr);
110 Объявляет — bool bIsLaplacianSymmetric = (Scheme == ELaplacianWeightScheme::Valence || Scheme == ELaplacianWeightScheme::Uniform);
112 Если (bIsLaplacianSymmetric)
115   Записывает в LTLMatrix значение LaplacianInternal * LaplacianInternal
116   Записывает в BoundaryOperator значение -1. * LaplacianInternal * LaplacianBoundary
118   Вызывает ConstrainedSolver.Reset(new FConstrainedSolver(LTLPtr, MatrixSolverType))
120 Иначе
123   Записывает в LTLMatrix значение LaplacianInternal.transpose() * LaplacianInternal
124   Записывает в BoundaryOperator значение -1. * LaplacianInternal.transpose() * LaplacianBoundary
126   Вызывает ConstrainedSolver.Reset(new FConstrainedSolver(LTLPtr, MatrixSolverType))
```

<a id="sym-638142"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::ExtractInteriorVertexPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 131 · function

```
void UE::Geometry::FConstrainedMeshDeformationSolver::ExtractInteriorVertexPositions(const MeshType & Mesh,FSOAPositions & VertexPositions) const
```

AST · строки 131–143

```
133 Вызывает VertexPositions.SetZero(InternalVertexCount)
135 Объявляет — const auto& ToVtxId = VtxLinearization.ToId();
137 Цикл — for (int32 i = 0; i < InternalVertexCount; ++i)
139   Объявляет — const int32 VtxId = ToVtxId[i];
140   Объявляет — const FVector3d& Pos = Mesh.GetVertex(VtxId);
141   Вызывает VertexPositions.SetXYZ(i, Pos)
```

<a id="sym-638143"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::UpdateWithPostFixConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 148 · prototype

```
UE_API void UE::Geometry::FConstrainedMeshDeformationSolver::UpdateWithPostFixConstraints(FSOAPositions & PositionalVector) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638113)

Комментарий исходника

```
void UpdateMeshWithConstraints();
Respect any bPostFix constraints by moving those vertices to position defined by said constraint.
```

<a id="sym-638144"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::CopyInternalPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 154 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshDeformationSolver::CopyInternalPositions(const FSOAPositions & PositionalVector,TArray<FVector3d> & LinearArray) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638111)

Комментарий исходника

```
converts the positionalvector to a TArray<FVector3d> where the offset in the array is implicitly the
VtxId in the mesh, and not ness the matrix row id
NB: the resulting array is treated as sparse and may have un-initialized elements.
```

<a id="sym-638145"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::CopyBoundaryPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 156 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshDeformationSolver::CopyBoundaryPositions(TArray<FVector3d> & LinearArray) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638112)

<a id="sym-638146"></a>

## UE::Geometry::FConstrainedMeshDeformationSolver::FConstrainedMeshDeformationSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 192 · function

```
UE::Geometry::FConstrainedMeshDeformationSolver::FConstrainedMeshDeformationSolver(const MeshType & Mesh,const EMatrixSolverType MatrixSolverType)
```

AST · строки 192–200

```
193 Инициализирует — : VertexCount(Mesh.VertexCount())
195 Объявляет — FSparseMatrixD LaplacianInternal;
196 Объявляет — FSparseMatrixD LaplacianBoundary;
197 Вызывает ConstructUniformLaplacian(Mesh, VtxLinearization, LaplacianInternal, LaplacianBoundary)
199 Вызывает Init(Mesh, ELaplacianWeightScheme::Uniform, MatrixSolverType, LaplacianInternal, LaplacianBoundary)
```

<a id="sym-638147"></a>

## UE::Geometry::FSoftMeshDeformationSolver::FSoftMeshDeformationSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 220 · prototype

```
UE_API UE::Geometry::FSoftMeshDeformationSolver::FSoftMeshDeformationSolver(const FDynamicMesh3 & DynamicMesh)
```

[Разбор связанной реализации](symbols-0639.md#sym-638116)

<a id="sym-638148"></a>

## UE::Geometry::FSoftMeshDeformationSolver::~FSoftMeshDeformationSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 221 · prototype

```
UE_API UE::Geometry::FSoftMeshDeformationSolver::~FSoftMeshDeformationSolver()
```

[Разбор связанной реализации](symbols-0639.md#sym-638117)

<a id="sym-638149"></a>

## UE::Geometry::FSoftMeshDeformationSolver::AddConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 228 · prototype

```
UE_API void UE::Geometry::FSoftMeshDeformationSolver::AddConstraint(const int32 VtxId,const double Weight,const FVector3d & Position,const bool bPostFix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638119)

Комментарий исходника

```
Add constraint associated with given vertex id.  Boundary vertices will be ignored
```

<a id="sym-638150"></a>

## UE::Geometry::FSoftMeshDeformationSolver::UpdateConstraintPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 231 · prototype

```
UE_API bool UE::Geometry::FSoftMeshDeformationSolver::UpdateConstraintPosition(const int32 VtxId,const FVector3d & Position,const bool bPostFix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638120)

Комментарий исходника

```
Update the position of an existing constraint.  Bool return if a corresponding constraint weight exists. Boundary vertices will be ignored (and return false).
```

<a id="sym-638151"></a>

## UE::Geometry::FSoftMeshDeformationSolver::UpdateConstraintWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 234 · prototype

```
UE_API bool UE::Geometry::FSoftMeshDeformationSolver::UpdateConstraintWeight(const int32 VtxId,const double Weight)
```

[Разбор связанной реализации](symbols-0639.md#sym-638121)

Комментарий исходника

```
The underlying solver will have to refactor the matrix if this is done. Bool return if a corresponding constraint position exists. Boundary vertices will be ignored (and return false).
```

<a id="sym-638152"></a>

## UE::Geometry::FSoftMeshDeformationSolver::ClearConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 237 · prototype

```
UE_API void UE::Geometry::FSoftMeshDeformationSolver::ClearConstraints()
```

[Разбор связанной реализации](symbols-0639.md#sym-638123)

Комментарий исходника

```
Clear all constraints associated with this smoother
```

<a id="sym-638153"></a>

## UE::Geometry::FSoftMeshDeformationSolver::ClearConstraintWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 240 · function

```
void UE::Geometry::FSoftMeshDeformationSolver::ClearConstraintWeights()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 240–240

```
240 Вызывает check(false)
```

<a id="sym-638154"></a>

## UE::Geometry::FSoftMeshDeformationSolver::ClearConstraintPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 241 · function

```
void UE::Geometry::FSoftMeshDeformationSolver::ClearConstraintPositions()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 241–241

```
241 Вызывает check(false)
```

<a id="sym-638155"></a>

## UE::Geometry::FSoftMeshDeformationSolver::IsConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 244 · prototype

```
UE_API bool UE::Geometry::FSoftMeshDeformationSolver::IsConstrained(const int32 VtxId) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638122)

Комментарий исходника

```
Test if for constraint associated with given vertex id. Will return false for any boundary vert.
```

<a id="sym-638156"></a>

## UE::Geometry::FSoftMeshDeformationSolver::Deform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 246 · function

```
bool UE::Geometry::FSoftMeshDeformationSolver::Deform(TArray<FVector3d> & PositionBuffer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–246

```
246 Возвращает false
```

<a id="sym-638157"></a>

## UE::Geometry::FSoftMeshDeformationSolver::UpdateLaplacianScale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 255 · prototype

```
UE_API void UE::Geometry::FSoftMeshDeformationSolver::UpdateLaplacianScale(double UniformScale)
```

[Разбор связанной реализации](symbols-0639.md#sym-638124)

Комментарий исходника

```
Update global scale applied to Laplacian vectors before solve.
```

<a id="sym-638158"></a>

## UE::Geometry::FSoftMeshDeformationSolver::UpdateSolverConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 262 · prototype

```
UE_API void UE::Geometry::FSoftMeshDeformationSolver::UpdateSolverConstraints()
```

[Разбор связанной реализации](symbols-0639.md#sym-638118)

Комментарий исходника

```
Sync constraints with internal solver.  If in the process any internal matrix factoring is dirty, it will be rebuilt.
Note: this is called from within the Deform() method.   Only call this method if you want to trigger the matrix refactor yourself.
```

<a id="sym-638159"></a>

## UE::Geometry::FSoftMeshDeformationSolver::HasLaplacianScale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 281 · prototype

```
UE_API bool UE::Geometry::FSoftMeshDeformationSolver::HasLaplacianScale() const
```

[Разбор связанной реализации](symbols-0639.md#sym-638125)

<a id="sym-638160"></a>

## UE::Geometry::FSoftMeshDeformationSolver::GetLaplacianScale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformationSolver.h, строка 282 · prototype

```
UE_API double UE::Geometry::FSoftMeshDeformationSolver::GetLaplacianScale(int32 LinearVtxIndex) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638126)

<a id="sym-638161"></a>

## FConstrainedMeshDeformer::FConstrainedMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.cpp, строка 10 · function

```
FConstrainedMeshDeformer::FConstrainedMeshDeformer(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme LaplacianType)
```

AST · строки 10–38

```
11 Инициализирует — : FConstrainedMeshDeformationSolver(DynamicMesh, LaplacianType, EMatrixSolverType::LU) , LaplacianVectors(FConstrainedMeshDeformationSolver::InternalVertexCount)
21 Вызывает ExtractInteriorVertexPositions(DynamicMesh, OriginalInteriorPositions)
27 Объявляет — const auto& Biharmonic = ConstrainedSolver->Biharmonic();
32 Вызывает checkSlow(LaplacianVectors.Num() == OriginalInteriorPositions.Num())
34 Цикл — for (int32 i = 0; i < 3; ++i)
36   Записывает в LaplacianVectors.Array(i) значение Biharmonic * OriginalInteriorPositions.Array(i)
```

<a id="sym-638162"></a>

## FConstrainedMeshDeformer::Deform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.cpp, строка 41 · function

```
bool FConstrainedMeshDeformer::Deform(TArray<FVector3d> & PositionBuffer)
```

AST · строки 41–82

```
45 Вызывает UpdateSolverConstraints()
48 Если (InternalVertexCount == 0)
50   Возвращает false
54 Объявляет — FSOAPositions SolutionVector(InternalVertexCount);
58 Объявляет — bool bSuccess = ConstrainedSolver->SolveWithGuess(OriginalInteriorPositions, LaplacianVectors, SolutionVector);
62 Вызывает UpdateWithPostFixConstraints(SolutionVector)
65 Объявляет — int32 MaxVtxId = VtxLinearization.ToId().Num();
66 Вызывает PositionBuffer.Empty(MaxVtxId)
67 Вызывает PositionBuffer.AddUninitialized(MaxVtxId)
73 Вызывает CopyInternalPositions(SolutionVector, PositionBuffer)
77 Вызывает CopyBoundaryPositions(PositionBuffer)
80 Возвращает bSuccess
```

<a id="sym-638163"></a>

## FSoftMeshDeformer::FSoftMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.cpp, строка 94 · function

```
FSoftMeshDeformer::FSoftMeshDeformer(const FDynamicMesh3 & DynamicMesh)
```

AST · строки 94–123

```
95 Инициализирует — : FSoftMeshDeformationSolver(DynamicMesh)
97 Объявляет — int32 NumVertices = VtxLinearization.NumVerts();
98 Записывает в LaplacianVectors значение FSOAPositions(NumVertices)
104 Вызывает OriginalPositions.SetZero(NumVertices)
105 Объявляет — const TArray<int32>& ToVtxId = VtxLinearization.ToId();
106 Цикл — for (int32 i = 0; i < NumVertices; ++i)
108   Вызывает OriginalPositions.SetXYZ(i, DynamicMesh.GetVertex(ToVtxId[i]))
114 Объявляет — const auto& Biharmonic = ConstrainedSolver->Biharmonic();
119 Цикл — for (int32 i = 0; i < 3; ++i)
121   Записывает в LaplacianVectors.Array(i) значение Biharmonic * OriginalPositions.Array(i)
```

<a id="sym-638164"></a>

## FSoftMeshDeformer::Deform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.cpp, строка 126 · function

```
bool FSoftMeshDeformer::Deform(TArray<FVector3d> & PositionBuffer)
```

AST · строки 126–179

```
129 Вызывает UpdateSolverConstraints()
132 Объявляет — FSOAPositions SolutionVector(VtxLinearization.NumVerts());
135 Объявляет — bool bSuccess = false;
136 Если (HasLaplacianScale())
138   Объявляет — FSOAPositions ScaledLaplacians = LaplacianVectors;
139   Объявляет — int32 NumVectors = ScaledLaplacians.Num();
140   Цикл — for (int32 k = 0; k < NumVectors; ++k)
142     Вызывает ScaledLaplacians.Set(k, GetLaplacianScale(k) * ScaledLaplacians.Get(k))
144   Записывает в bSuccess значение ConstrainedSolver->SolveWithGuess(OriginalPositions, ScaledLaplacians, SolutionVector)
146 Иначе
149   Записывает в bSuccess значение ConstrainedSolver->SolveWithGuess(OriginalPositions, LaplacianVectors, SolutionVector)
153 Перебор — for (const auto& Constraint : ConstraintMap)
155   Объявляет — const int32 Index = Constraint.Key;
156   Если (Constraint.Value.bPostFix)
158     Вызывает SolutionVector.SetXYZ(Index, Constraint.Value.Position)
163 Объявляет — int32 MaxVtxId = VtxLinearization.ToId().Num();
164 Вызывает PositionBuffer.Empty(MaxVtxId)
165 Вызывает PositionBuffer.AddUninitialized(MaxVtxId)
168 Объявляет — int32 NumVertices = VtxLinearization.NumVerts();
169 Объявляет — const TArray<int32>& ToVtxId = VtxLinearization.ToId();
170 Цикл — for (int32 i = 0; i < NumVertices; ++i)
172   Объявляет — const int32 VtxId = ToVtxId[i];
173   Записывает в PositionBuffer[VtxId] значение FVector3d(SolutionVector.X(i), SolutionVector.Y(i), SolutionVector.Z(i))
177 Возвращает bSuccess
```

<a id="sym-638165"></a>

## UE::Geometry::FConstrainedMeshDeformer::FConstrainedMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.h, строка 27 · prototype

```
UE_API UE::Geometry::FConstrainedMeshDeformer::FConstrainedMeshDeformer(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme LaplacianType)
```

[Разбор связанной реализации](symbols-0639.md#sym-638161)

<a id="sym-638166"></a>

## UE::Geometry::FConstrainedMeshDeformer::~FConstrainedMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.h, строка 28 · prototype

```
UE::Geometry::FConstrainedMeshDeformer::~FConstrainedMeshDeformer()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638167"></a>

## UE::Geometry::FConstrainedMeshDeformer::FConstrainedMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.h, строка 32 · prototype

```
UE::Geometry::FConstrainedMeshDeformer::FConstrainedMeshDeformer(const MeshT & Mesh)
```

[Разбор связанной реализации](symbols-0639.md#sym-638169)

Комментарий исходника

```
Generic mesh type, assume uniform weight scheme
```

<a id="sym-638168"></a>

## UE::Geometry::FConstrainedMeshDeformer::Deform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.h, строка 34 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshDeformer::Deform(TArray<FVector3d> & PositionBuffer)
```

[Разбор связанной реализации](symbols-0639.md#sym-638162)

<a id="sym-638169"></a>

## UE::Geometry::FConstrainedMeshDeformer::FConstrainedMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.h, строка 44 · function

```
UE::Geometry::FConstrainedMeshDeformer::FConstrainedMeshDeformer(const MeshT & Mesh)
```

AST · строки 44–68

```
44 Инициализирует — : FConstrainedMeshDeformationSolver(Mesh, EMatrixSolverType::LU), LaplacianVectors(FConstrainedMeshDeformationSolver::InternalVertexCount)
52 Вызывает ExtractInteriorVertexPositions(Mesh, OriginalInteriorPositions)
57 Объявляет — const auto& Biharmonic = ConstrainedSolver->Biharmonic();
62 Вызывает checkSlow(LaplacianVectors.Num() == OriginalInteriorPositions.Num())
64 Цикл — for (int32 i = 0; i < 3; ++i)
66   Записывает в LaplacianVectors.Array(i) значение Biharmonic * OriginalInteriorPositions.Array(i)
```

<a id="sym-638170"></a>

## UE::Geometry::FSoftMeshDeformer::FSoftMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.h, строка 81 · prototype

```
UE_API UE::Geometry::FSoftMeshDeformer::FSoftMeshDeformer(const FDynamicMesh3 & DynamicMesh)
```

[Разбор связанной реализации](symbols-0639.md#sym-638163)

<a id="sym-638171"></a>

## UE::Geometry::FSoftMeshDeformer::~FSoftMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.h, строка 82 · prototype

```
UE::Geometry::FSoftMeshDeformer::~FSoftMeshDeformer()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638172"></a>

## UE::Geometry::FSoftMeshDeformer::Deform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshDeformers.h, строка 84 · prototype

```
UE_API bool UE::Geometry::FSoftMeshDeformer::Deform(TArray<FVector3d> & PositionBuffer)
```

[Разбор связанной реализации](symbols-0639.md#sym-638164)

<a id="sym-638173"></a>

## FBiHarmonicMeshSmoother::ComputeSmoothedMeshPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshSmoothers.cpp, строка 9 · function

```
bool FBiHarmonicMeshSmoother::ComputeSmoothedMeshPositions(TArray<FVector3d> & UpdatedPositions)
```

AST · строки 9–56

```
12 Вызывает UpdateSolverConstraints()
15 Объявляет — FSOAPositions SourceVector(InternalVertexCount);
17 Если (InternalVertexCount != VertexCount)
19   Цикл — for (int32 dir = 0; dir < 3; ++dir)
21     Записывает в SourceVector.Array(dir) значение BoundaryOperator * BoundaryPositions.Array(dir)
24 Иначе
26   Вызывает SourceVector.SetZero(InternalVertexCount)
31 Объявляет — FSOAPositions SolutionVector(InternalVertexCount);
33 Объявляет — bool bSuccess = ConstrainedSolver->Solve(SourceVector, SolutionVector);
38 Вызывает UpdateWithPostFixConstraints(SolutionVector)
41 Объявляет — int32 MaxVtxId = VtxLinearization.ToId().Num();
42 Вызывает UpdatedPositions.Empty(MaxVtxId)
43 Вызывает UpdatedPositions.AddUninitialized(MaxVtxId)
49 Вызывает CopyInternalPositions(SolutionVector, UpdatedPositions)
53 Вызывает CopyBoundaryPositions(UpdatedPositions)
55 Возвращает bSuccess
```

<a id="sym-638174"></a>

## FCGBiHarmonicMeshSmoother::ComputeSmoothedMeshPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshSmoothers.cpp, строка 63 · function

```
bool FCGBiHarmonicMeshSmoother::ComputeSmoothedMeshPositions(TArray<FVector3d> & UpdatedPositions)
```

AST · строки 63–113

```
67 Вызывает UpdateSolverConstraints()
70 Объявляет — FSOAPositions SourceVector(InternalVertexCount);
72 Если (InternalVertexCount != VertexCount)
74   Цикл — for (int32 dir = 0; dir < 3; ++dir)
76     Записывает в SourceVector.Array(dir) значение BoundaryOperator * BoundaryPositions.Array(dir)
79 Иначе
81   Вызывает SourceVector.SetZero(InternalVertexCount)
88 Объявляет — FSOAPositions SolutionVector(InternalVertexCount);
90 Объявляет — bool bSuccess = ConstrainedSolver->Solve(SourceVector, SolutionVector);
95 Вызывает UpdateWithPostFixConstraints(SolutionVector)
98 Объявляет — int32 MaxVtxId = VtxLinearization.ToId().Num();
99 Вызывает UpdatedPositions.Empty(MaxVtxId)
100 Вызывает UpdatedPositions.AddUninitialized(MaxVtxId)
106 Вызывает CopyInternalPositions(SolutionVector, UpdatedPositions)
110 Вызывает CopyBoundaryPositions(UpdatedPositions)
112 Возвращает bSuccess
```

<a id="sym-638175"></a>

## UE::Geometry::FBiHarmonicMeshSmoother::FBiHarmonicMeshSmoother

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshSmoothers.h, строка 28 · function

```
UE::Geometry::FBiHarmonicMeshSmoother::FBiHarmonicMeshSmoother(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme Scheme)
```

AST · строки 28–30

```
28 Инициализирует — : MyBaseType(DynamicMesh, Scheme, EMatrixSolverType::LU)
30 Пустое тело функции.
```

<a id="sym-638176"></a>

## UE::Geometry::FBiHarmonicMeshSmoother::Deform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshSmoothers.h, строка 32 · function

```
bool UE::Geometry::FBiHarmonicMeshSmoother::Deform(TArray<FVector3d> & UpdatedPositions)
```

Возвращает результат ComputeSmoothedMeshPositions с аргументами UpdatedPositions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает ComputeSmoothedMeshPositions(UpdatedPositions)
```

<a id="sym-638177"></a>

## UE::Geometry::FBiHarmonicMeshSmoother::ComputeSmoothedMeshPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshSmoothers.h, строка 38 · prototype

```
bool UE::Geometry::FBiHarmonicMeshSmoother::ComputeSmoothedMeshPositions(TArray<FVector3d> & UpdatedPositions)
```

[Разбор связанной реализации](symbols-0639.md#sym-638173)

Комментарий исходника

```
(Direct) Solve the constrained system and populate the UpdatedPositions with the result
```

<a id="sym-638178"></a>

## UE::Geometry::FCGBiHarmonicMeshSmoother::FCGBiHarmonicMeshSmoother

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshSmoothers.h, строка 57 · function

```
UE::Geometry::FCGBiHarmonicMeshSmoother::FCGBiHarmonicMeshSmoother(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme Scheme)
```

AST · строки 57–59

```
57 Инициализирует — : MyBaseType(DynamicMesh, Scheme, EMatrixSolverType::BICGSTAB)
59 Пустое тело функции.
```

<a id="sym-638179"></a>

## UE::Geometry::FCGBiHarmonicMeshSmoother::Deform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshSmoothers.h, строка 61 · function

```
bool UE::Geometry::FCGBiHarmonicMeshSmoother::Deform(TArray<FVector3d> & UpdatedPositions)
```

Возвращает результат ComputeSmoothedMeshPositions с аргументами UpdatedPositions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ComputeSmoothedMeshPositions(UpdatedPositions)
```

<a id="sym-638180"></a>

## UE::Geometry::FCGBiHarmonicMeshSmoother::ComputeSmoothedMeshPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedMeshSmoothers.h, строка 67 · prototype

```
bool UE::Geometry::FCGBiHarmonicMeshSmoother::ComputeSmoothedMeshPositions(TArray<FVector3d> & UpdatedPositions)
```

[Разбор связанной реализации](symbols-0639.md#sym-638174)

Комментарий исходника

```
(Iterative) Solve the constrained system and populate the UpdatedPositions with the result
```

<a id="sym-638181"></a>

## UE::Geometry::FConstrainedSolver::FDummyTimeLogger::FDummyTimeLogger

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 51 · function

```
UE::Geometry::FConstrainedSolver::FDummyTimeLogger::FDummyTimeLogger(FString InMsg=TEXT ("Scoped action"),FOutputDevice * InDevice=GLog)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-638182"></a>

## UE::Geometry::FConstrainedSolver::FConstrainedSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 59 · function

```
UE::Geometry::FConstrainedSolver::FConstrainedSolver(TUniquePtr<FSparseMatrixD> & SymmatrixMatrixOperator,const EMatrixSolverType MatrixSolverType)
```

AST · строки 59–67

```
60 Инициализирует — : ConstraintPositions((int32)SymmatrixMatrixOperator->cols())
62 Вызывает checkSlow(SymmatrixMatrixOperator->cols() <= MAX_int32)
63 Вызывает SymmetricMatrixPtr.Reset(SymmatrixMatrixOperator.Release())
65 Записывает в bMatrixSolverDirty значение true
66 Записывает в MatrixSolver значение ConstructMatrixSolver(MatrixSolverType)
```

<a id="sym-638183"></a>

## UE::Geometry::FConstrainedSolver::SetConstraintWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 71 · function

```
void UE::Geometry::FConstrainedSolver::SetConstraintWeights(const TMap<int32,double> & WeightMap)
```

AST · строки 71–102

```
73 Операция — typedef FSparseMatrixD::Scalar ScalarT;
74 Операция — typedef Eigen::Triplet<ScalarT> MatrixTripletT;
76 Вызывает ClearWeights()
78 Объявляет — std::vector<MatrixTripletT> MatrixTripelList;
79 Вызывает MatrixTripelList.reserve(WeightMap.Num())
81 Перебор — for (const auto& WeightPair : WeightMap)
83   Объявляет — const int32 i = WeightPair.Key;
84   Объявляет — double Weight = WeightPair.Value;
86   Вызывает checkSlow(i < SymmetricMatrixPtr->cols())
89   Обновляет Weight операцией *= с Weight
92   Вызывает MatrixTripelList.push_back(MatrixTripletT(i, i, Weight))
97 Вызывает WeightsSqrdMatrix.setFromTriplets(MatrixTripelList.begin(), MatrixTripelList.end())
98 Вызывает WeightsSqrdMatrix.makeCompressed()
101 Вызывает UpdateSolverWithContraints()
```

<a id="sym-638184"></a>

## UE::Geometry::FConstrainedSolver::SetConstraintWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 106 · function

```
void UE::Geometry::FConstrainedSolver::SetConstraintWeights(const TMap<int32,UE::Solvers::FPositionConstraint> & ConstraintMap)
```

AST · строки 106–137

```
108 Операция — typedef FSparseMatrixD::Scalar ScalarT;
109 Операция — typedef Eigen::Triplet<ScalarT> MatrixTripletT;
111 Вызывает ClearWeights()
113 Объявляет — std::vector<MatrixTripletT> MatrixTripleList;
114 Вызывает MatrixTripleList.reserve(ConstraintMap.Num())
116 Перебор — for (const auto& ConstraintPair : ConstraintMap)
118   Объявляет — const int32 i = ConstraintPair.Key;
119   Объявляет — double Weight = ConstraintPair.Value.Weight;
121   Вызывает checkSlow(i < SymmetricMatrixPtr->cols())
124   Обновляет Weight операцией *= с Weight
127   Вызывает MatrixTripleList.push_back(MatrixTripletT(i, i, Weight))
132 Вызывает WeightsSqrdMatrix.setFromTriplets(MatrixTripleList.begin(), MatrixTripleList.end())
133 Вызывает WeightsSqrdMatrix.makeCompressed()
136 Вызывает UpdateSolverWithContraints()
```

<a id="sym-638185"></a>

## UE::Geometry::FConstrainedSolver::SetContraintPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 141 · function

```
void UE::Geometry::FConstrainedSolver::SetContraintPositions(const TMap<int32,UE::Solvers::FPositionConstraint> & PositionMap)
```

AST · строки 141–159

```
143 Вызывает ClearConstraintPositions()
145 Перебор — for (const auto& PositionPair : PositionMap)
147   Объявляет — const int32 i = PositionPair.Key;
148   Объявляет — const FVector3d& Pos = PositionPair.Value.Position;
150   Вызывает checkSlow(i < SymmetricMatrixPtr->cols())
154   Вызывает ConstraintPositions.SetX(i, Pos.X)
155   Вызывает ConstraintPositions.SetY(i, Pos.Y)
156   Вызывает ConstraintPositions.SetZ(i, Pos.Z)
```

<a id="sym-638186"></a>

## UE::Geometry::FConstrainedSolver::GetWeightSqrd

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 161 · function

```
ScalarType UE::Geometry::FConstrainedSolver::GetWeightSqrd(int32 VtxIndex) const
```

Возвращает результат WeightsSqrdMatrix.coeff с аргументами VtxIndex, VtxIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает WeightsSqrdMatrix.coeff(VtxIndex, VtxIndex)
```

<a id="sym-638187"></a>

## UE::Geometry::FConstrainedSolver::GetMatrixSolverBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 169 · function

```
IMatrixSolverBase * UE::Geometry::FConstrainedSolver::GetMatrixSolverBase()
```

Возвращает результат MatrixSolver.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает MatrixSolver.Get()
```

<a id="sym-638188"></a>

## UE::Geometry::FConstrainedSolver::GetMatrixSolverBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 171 · function

```
const IMatrixSolverBase * UE::Geometry::FConstrainedSolver::GetMatrixSolverBase() const
```

Возвращает результат MatrixSolver.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает MatrixSolver.Get()
```

<a id="sym-638189"></a>

## UE::Geometry::FConstrainedSolver::GetMatrixSolverIterativeBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 176 · function

```
IIterativeMatrixSolverBase * UE::Geometry::FConstrainedSolver::GetMatrixSolverIterativeBase()
```

AST · строки 176–184

```
178 Объявляет — IIterativeMatrixSolverBase* IterativeBasePtr = NULL;
179 Если (MatrixSolver->bIsIterative())
181   Записывает в IterativeBasePtr значение (IIterativeMatrixSolverBase*)MatrixSolver.Get()
183 Возвращает IterativeBasePtr
```

<a id="sym-638190"></a>

## UE::Geometry::FConstrainedSolver::GetMatrixSolverIterativeBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 185 · function

```
const IIterativeMatrixSolverBase * UE::Geometry::FConstrainedSolver::GetMatrixSolverIterativeBase() const
```

AST · строки 185–193

```
187 Объявляет — const IIterativeMatrixSolverBase* IterativeBasePtr = NULL;
188 Если (MatrixSolver->bIsIterative())
190   Записывает в IterativeBasePtr значение (const IIterativeMatrixSolverBase*)MatrixSolver.Get()
192 Возвращает IterativeBasePtr
```

<a id="sym-638191"></a>

## UE::Geometry::FConstrainedSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 199 · function

```
bool UE::Geometry::FConstrainedSolver::Solve(const FSOAPositions & SourceVector,FSOAPositions & SolutionVector) const
```

AST · строки 199–223

```
201 Вызывает checkSlow(bMatrixSolverDirty == false)
203 Если (MatrixSolver->bSucceeded() == false)
205   Возвращает false
208 Объявляет — FConstrainedSolverTimeLogger Timer(TEXT("Post-setup solve time"));
210 Объявляет — FSparseMatrixD& SymmetricMatrix = *SymmetricMatrixPtr;
212 Объявляет — FSOAPositions RHSVector((int32)SymmetricMatrix.cols());
213 Цикл — for (int32 Dir = 0; Dir < 3; ++Dir)
215   Записывает в RHSVector.Array(Dir) значение SourceVector.Array(Dir) + WeightsSqrdMatrix * ConstraintPositions.Array(Dir)
218 Вызывает MatrixSolver->Solve(RHSVector, SolutionVector)
220 Объявляет — bool bSuccess = MatrixSolver->bSucceeded();
222 Возвращает bSuccess
```

<a id="sym-638192"></a>

## UE::Geometry::FConstrainedSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 230 · function

```
bool UE::Geometry::FConstrainedSolver::Solve(FSOAPositions & SolutionVector) const
```

AST · строки 230–252

```
232 Вызывает checkSlow(bMatrixSolverDirty == false)
234 Если (MatrixSolver->bSucceeded() == false)
236   Возвращает false
239 Объявляет — FConstrainedSolverTimeLogger Timer(TEXT("Post-setup solve time"));
241 Объявляет — FSparseMatrixD& SymmetricMatrix = *SymmetricMatrixPtr;
242 Объявляет — FSOAPositions RHSVector((int32)SymmetricMatrix.cols());
243 Цикл — for (int32 Dir = 0; Dir < 3; ++Dir)
245   Записывает в RHSVector.Array(Dir) значение WeightsSqrdMatrix * ConstraintPositions.Array(Dir)
248 Вызывает MatrixSolver->Solve(RHSVector, SolutionVector)
250 Объявляет — bool bSuccess = MatrixSolver->bSucceeded();
251 Возвращает bSuccess
```

<a id="sym-638193"></a>

## UE::Geometry::FConstrainedSolver::SolveWithGuess

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 260 · function

```
bool UE::Geometry::FConstrainedSolver::SolveWithGuess(const FSOAPositions & Guess,FSOAPositions & SolutionVector) const
```

AST · строки 260–286

```
262 Вызывает checkSlow(bMatrixSolverDirty == false)
264 Если (MatrixSolver->bIsIterative())
266   Объявляет — const IIterativeMatrixSolverBase* IterativeSolver = (IIterativeMatrixSolverBase*)MatrixSolver.Get();
268   Объявляет — FConstrainedSolverTimeLogger Timmer(TEXT("Post-setup solve time"));
270   Объявляет — FSparseMatrixD& SymmetricMatrix = *SymmetricMatrixPtr;
271   Объявляет — FSOAPositions RHSVector((int32)SymmetricMatrix.cols());
272   Цикл — for (int32 Dir = 0; Dir < 3; ++Dir)
274     Записывает в RHSVector.Array(Dir) значение WeightsSqrdMatrix * ConstraintPositions.Array(Dir)
277   Вызывает IterativeSolver->SolveWithGuess(Guess, RHSVector, SolutionVector)
279   Объявляет — bool bSuccess = IterativeSolver->bSucceeded();
280   Возвращает bSuccess
282 Иначе
284   Возвращает Solve(SolutionVector)
```

<a id="sym-638194"></a>

## UE::Geometry::FConstrainedSolver::SolveWithGuess

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 294 · function

```
bool UE::Geometry::FConstrainedSolver::SolveWithGuess(const FSOAPositions & Guess,const FSOAPositions & SourceVector,FSOAPositions & SolutionVector) const
```

AST · строки 294–322

```
296 Вызывает checkSlow(bMatrixSolverDirty == false)
298 Если (MatrixSolver->bIsIterative())
300   Объявляет — const IIterativeMatrixSolverBase* IterativeSolver = (IIterativeMatrixSolverBase*)MatrixSolver.Get();
302   Объявляет — FConstrainedSolverTimeLogger Timmer(TEXT("Post-setup solve time"));
304   Объявляет — FSparseMatrixD& SymmetricMatrix = *SymmetricMatrixPtr;
306   Объявляет — FSOAPositions RHSVector((int32)SymmetricMatrix.cols());
307   Цикл — for (int32 Dir = 0; Dir < 3; ++Dir)
309     Записывает в RHSVector.Array(Dir) значение SourceVector.Array(Dir) + WeightsSqrdMatrix * ConstraintPositions.Array(Dir)
312   Вызывает IterativeSolver->SolveWithGuess(Guess, RHSVector, SolutionVector)
314   Объявляет — bool bSuccess = IterativeSolver->bSucceeded();
316   Возвращает bSuccess
318 Иначе
320   Возвращает Solve(SourceVector, SolutionVector)
```

<a id="sym-638195"></a>

## UE::Geometry::FConstrainedSolver::Biharmonic

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 325 · function

```
const FSparseMatrixD & UE::Geometry::FConstrainedSolver::Biharmonic() const
```

Границы Ctags · строки 325–325

```
325 Возвращает *SymmetricMatrixPtr
```

<a id="sym-638196"></a>

## UE::Geometry::FConstrainedSolver::ClearConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 331 · function

```
void UE::Geometry::FConstrainedSolver::ClearConstraints()
```

AST · строки 331–335

```
333 Вызывает ClearConstraintPositions()
334 Вызывает ClearWeights()
```

<a id="sym-638197"></a>

## UE::Geometry::FConstrainedSolver::ClearConstraintPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 337 · function

```
void UE::Geometry::FConstrainedSolver::ClearConstraintPositions()
```

AST · строки 337–344

```
339 Объявляет — const FSparseMatrixD& SymmetricMatrix = *SymmetricMatrixPtr;
340 Объявляет — const int32 NumColumns = (int32)SymmetricMatrix.cols();
342 Вызывает ConstraintPositions.SetZero(NumColumns)
```

<a id="sym-638198"></a>

## UE::Geometry::FConstrainedSolver::ClearWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 345 · function

```
void UE::Geometry::FConstrainedSolver::ClearWeights()
```

AST · строки 345–353

```
347 Вызывает WeightsSqrdMatrix.setZero()
349 Вызывает WeightsSqrdMatrix.resize(SymmetricMatrixPtr->rows(), SymmetricMatrixPtr->cols())
352 Записывает в bMatrixSolverDirty значение true
```

<a id="sym-638199"></a>

## UE::Geometry::FConstrainedSolver::UpdateSolverWithContraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/ConstrainedPoissonSolver.h, строка 356 · function

```
void UE::Geometry::FConstrainedSolver::UpdateSolverWithContraints()
```

AST · строки 356–377

```
358 Объявляет — FConstrainedSolverTimeLogger Timmer(TEXT("Matrix setup time"));
362 Объявляет — FSparseMatrixD& SymmetricMatrix = *SymmetricMatrixPtr;
365 Записывает в LHSMatrix значение SymmetricMatrix + WeightsSqrdMatrix
367 Вызывает LHSMatrix.makeCompressed()
369 Объявляет — const bool bIsSymmetric = true;
372 Вызывает MatrixSolver->Reset()
374 Вызывает MatrixSolver->SetUp(LHSMatrix, bIsSymmetric)
376 Записывает в bMatrixSolverDirty значение false
```

<a id="sym-638200"></a>

## UE::Geometry::RandomDenseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/DenseMatrix.cpp, строка 12 · function

```
void UE::Geometry::RandomDenseMatrix(TDenseMatrix<ScalarType,RowsAtCompileTime,ColsAtCompileTime> & OutMatrix,const int32 InRowsAtRunTime,const int32 InColsAtRunTime,const FRandomStream & InRandomStream)
```

AST · строки 12–19

```
17 Объявляет — auto RandNumFunc = [&InRandomStream]() { return InRandomStream.FRandRange(-1.0f, 1.0f); };
18 Записывает в OutMatrix значение TDenseMatrix<ScalarType, RowsAtCompileTime, ColsAtCompileTime>::NullaryExpr(InRowsAtRunTime, InColsAtRunTime, RandNumFunc)
```

<a id="sym-638201"></a>

## UE::Geometry::RandomDenseMatrix::__anonb793ef4a0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/DenseMatrix.cpp, строка 17 · function

```
UE::Geometry::RandomDenseMatrix::__anonb793ef4a0102()
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — [&InRandomStream]
17 Возвращает InRandomStream.FRandRange(-1.0f, 1.0f)
```

<a id="sym-638202"></a>

## UE::Geometry::SliceDenseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/DenseMatrix.cpp, строка 22 · function

```
bool UE::Geometry::SliceDenseMatrix(const TDenseMatrix<ScalarType,RowsAtCompileTime,ColsAtCompileTime> & InMatrix,const TArray<int> & InRowsToSlice,const TArray<int> & InColsToSlice,TDenseMatrixX<ScalarType> & OutSlicedMatrix)
```

AST · строки 22–71

```
27 Объявляет — const int32 NumRows = static_cast<int32>(InMatrix.rows());
28 Объявляет — const int32 NumCols = static_cast<int32>(InMatrix.cols());
29 Объявляет — int32 NumRowsSliced = InRowsToSlice.Num();
30 Объявляет — int32 NumColsSliced = InColsToSlice.Num();
32 Если (NumRowsSliced == 0 && NumColsSliced == 0)
35   Записывает в OutSlicedMatrix значение InMatrix
36   Возвращает true
39 Если (NumRows == 0 || NumCols == 0)
41   Возвращает true
44 Если (NumRowsSliced == 0)
46   Записывает в NumRowsSliced значение NumRows
49 Если (NumColsSliced == 0)
51   Записывает в NumColsSliced значение NumCols
54 Вызывает OutSlicedMatrix.resize(NumRowsSliced, NumColsSliced)
55 Цикл — for (int SlicedRowIndex = 0; SlicedRowIndex < NumRowsSliced; ++SlicedRowIndex)
57   Цикл — for (int SlicedColIndex = 0; SlicedColIndex < NumColsSliced; ++SlicedColIndex)
59     Объявляет — const int RowIndex = InRowsToSlice[SlicedRowIndex];
60     Объявляет — const int ColIndex = InColsToSlice[SlicedColIndex];
61     Если (RowIndex < 0 || RowIndex >= NumRows || ColIndex < 0 || ColIndex >= NumCols)
63       Возвращает false
66     Записывает в OutSlicedMatrix(SlicedRowIndex, SlicedColIndex) значение InMatrix(RowIndex, ColIndex)
70 Возвращает true
```

<a id="sym-638203"></a>

## UE::Geometry::SliceDenseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/DenseMatrix.cpp, строка 74 · function

```
bool UE::Geometry::SliceDenseMatrix(const TDenseMatrix<ScalarType,RowsAtCompileTime,ColsAtCompileTime> & InMatrix,const TArray<int> & InRowsToSlice,TDenseMatrixX<ScalarType> & OutSlicedMatrix)
```

AST · строки 74–82

```
78 Объявляет — TArray<int> EmptyColArray;
79 Вызывает SliceDenseMatrix(InMatrix, InRowsToSlice, EmptyColArray, OutSlicedMatrix)
81 Возвращает true
```

<a id="sym-638204"></a>

## UE::Geometry::UE::Geometry::RandomDenseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/DenseMatrix.cpp, строка 86 · prototype

```
void UE::Geometry::UE::Geometry::RandomDenseMatrix(class Eigen::Matrix<double,-1,1,0,-1,1> &,int,int,struct FRandomStream const &)
```

Комментарий исходника

```
Explicit template instatiation
```

<a id="sym-638205"></a>

## UE::Geometry::UE::Geometry::SliceDenseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/DenseMatrix.cpp, строка 87 · prototype

```
bool UE::Geometry::UE::Geometry::SliceDenseMatrix(class Eigen::Matrix<double,-1,1,0,-1,1> const &,class TArray<int,class TSizedDefaultAllocator<32>> const &,class TArray<int,class TSizedDefaultAllocator<32>> const &,class Eigen::Matrix<double,-1,-1,0,-1,-1> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-638206"></a>

## UE::Geometry::UE::Geometry::SliceDenseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/DenseMatrix.cpp, строка 88 · prototype

```
bool UE::Geometry::UE::Geometry::SliceDenseMatrix(class Eigen::Matrix<double,-1,1,0,-1,1> const &,class TArray<int,class TSizedDefaultAllocator<32>> const &,class Eigen::Matrix<double,-1,-1,0,-1,-1> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-638207"></a>

## UE::Geometry::RandomDenseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/DenseMatrix.h, строка 74 · prototype

```
void UE::Geometry::RandomDenseMatrix(TDenseMatrix<ScalarType,RowsAtCompileTime,ColsAtCompileTime> & OutMatrix,const int32 InRowsAtRunTime,const int32 InColsAtRunTime,const FRandomStream & InRandomStream)
```

[Разбор связанной реализации](symbols-0639.md#sym-638200)

Комментарий исходника

```
Initialize a Dense Matrix with random values from the stream.

@param OutMatrix        Matrix will be resized and populated with the random values from the stream.
@param InRowsAtRunTime  Number of rows in the output matrix.
@param InColsAtRunTime  Number of columns in the output matrix.
@param InRandomStream   Random stream used for fetching random values.
```

<a id="sym-638208"></a>

## UE::Geometry::SliceDenseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/DenseMatrix.h, строка 90 · prototype

```
bool UE::Geometry::SliceDenseMatrix(const TDenseMatrix<ScalarType,RowsAtCompileTime,ColsAtCompileTime> & InMatrix,const TArray<int> & InRowsToSlice,const TArray<int> & InColsToSlice,TDenseMatrixX<ScalarType> & OutSlicedMatrix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638202)

Комментарий исходника

```
Slice the matrix such that OutSlicedMatrix = InMatrix[InRowsToSlice, InColsToSlice].

@param InMatrix The matrix we are slicing.
@param InRowsToSlice Rows slice mask. If empty all rows will be used. 
@param InColsToSlice Columns slice mask. If empty all columns will be used.
@param OutSlicedMatrix The sliced matrix.

@return true if slicing succeeds, false otherwise. Slicing can fail if one of the input parameters is invalid.
```

<a id="sym-638209"></a>

## UE::Geometry::SliceDenseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/DenseMatrix.h, строка 105 · prototype

```
bool UE::Geometry::SliceDenseMatrix(const TDenseMatrix<ScalarType,RowsAtCompileTime,ColsAtCompileTime> & InMatrix,const TArray<int> & InRowsToSlice,TDenseMatrixX<ScalarType> & OutSlicedMatrix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638203)

Комментарий исходника

```
Slice the matrix only along the rows such that OutSlicedMatrix = InMatrix[InRowsToSlice, :].

@param InMatrix The matrix we are slicing.
@param InRowsToSlice Rows slice mask. If empty all rows will be used.
@param OutSlicedMatrix The sliced matrix.

@return true if slicing succeeds, false otherwise. Slicing can fail if one of the input parameters is invalid.
```

<a id="sym-638210"></a>

## ConstructUmbrellaLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 30 · function

```
void ConstructUmbrellaLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary)
```

AST · строки 30–43

```
33 Вызывает VertexMap.Reset(DynamicMesh)
34 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
35 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
36 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
38 Объявляет — FEigenSparseMatrixAssembler Interior(NumInteriorVerts, NumInteriorVerts);
39 Объявляет — FEigenSparseMatrixAssembler Boundary(NumInteriorVerts, NumBoundaryVerts);
40 Вызывает UE::MeshDeformation::ConstructUmbrellaLaplacian<double>(DynamicMesh, VertexMap, Interior, Boundary)
41 Вызывает Interior.ExtractResult(LaplacianInterior)
42 Вызывает Boundary.ExtractResult(LaplacianBoundary)
```

<a id="sym-638211"></a>

## ConstructValenceWeightedLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 46 · function

```
void ConstructValenceWeightedLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary)
```

AST · строки 46–59

```
49 Вызывает VertexMap.Reset(DynamicMesh)
50 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
51 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
52 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
54 Объявляет — FEigenSparseMatrixAssembler Interior(NumInteriorVerts, NumInteriorVerts);
55 Объявляет — FEigenSparseMatrixAssembler Boundary(NumInteriorVerts, NumBoundaryVerts);
56 Вызывает UE::MeshDeformation::ConstructValenceWeightedLaplacian<double>(DynamicMesh, VertexMap, Interior, Boundary)
57 Вызывает Interior.ExtractResult(LaplacianInterior)
58 Вызывает Boundary.ExtractResult(LaplacianBoundary)
```

<a id="sym-638212"></a>

## ConstructMeanValueWeightLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 63 · function

```
void ConstructMeanValueWeightLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary)
```

AST · строки 63–76

```
66 Вызывает VertexMap.Reset(DynamicMesh)
67 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
68 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
69 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
71 Объявляет — FEigenSparseMatrixAssembler Interior(NumInteriorVerts, NumInteriorVerts);
72 Объявляет — FEigenSparseMatrixAssembler Boundary(NumInteriorVerts, NumBoundaryVerts);
73 Вызывает UE::MeshDeformation::ConstructMeanValueWeightLaplacian<double>(DynamicMesh, VertexMap, Interior, Boundary)
74 Вызывает Interior.ExtractResult(LaplacianInterior)
75 Вызывает Boundary.ExtractResult(LaplacianBoundary)
```

<a id="sym-638213"></a>

## ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 81 · function

```
void ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & AreaMatrix,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary)
```

AST · строки 81–96

```
84 Вызывает VertexMap.Reset(DynamicMesh)
85 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
86 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
87 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
89 Объявляет — FEigenSparseMatrixAssembler Interior(NumInteriorVerts, NumInteriorVerts);
90 Объявляет — FEigenSparseMatrixAssembler Boundary(NumInteriorVerts, NumBoundaryVerts);
91 Объявляет — FEigenSparseMatrixAssembler Area(NumInteriorVerts, NumInteriorVerts);
92 Вызывает UE::MeshDeformation::ConstructCotangentLaplacian<double>(DynamicMesh, VertexMap, Area, Interior, Boundary)
93 Вызывает Interior.ExtractResult(LaplacianInterior)
94 Вызывает Boundary.ExtractResult(LaplacianBoundary)
95 Вызывает Area.ExtractResult(AreaMatrix)
```

<a id="sym-638214"></a>

## ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 99 · function

```
void ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary,const bool bClampWeights)
```

AST · строки 99–112

```
102 Вызывает VertexMap.Reset(DynamicMesh)
103 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
104 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
105 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
107 Объявляет — FEigenSparseMatrixAssembler Interior(NumInteriorVerts, NumInteriorVerts);
108 Объявляет — FEigenSparseMatrixAssembler Boundary(NumInteriorVerts, NumBoundaryVerts);
109 Вызывает UE::MeshDeformation::ConstructCotangentLaplacian<double>(DynamicMesh, VertexMap, Interior, Boundary, bClampWeights)
110 Вызывает Interior.ExtractResult(LaplacianInterior)
111 Вызывает Boundary.ExtractResult(LaplacianBoundary)
```

<a id="sym-638215"></a>

## ConstructIDTCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 114 · function

```
void ConstructIDTCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary,const bool bClampWeights)
```

AST · строки 114–127

```
117 Вызывает VertexMap.Reset(DynamicMesh)
118 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
119 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
120 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
122 Объявляет — FEigenSparseMatrixAssembler Interior(NumInteriorVerts, NumInteriorVerts);
123 Объявляет — FEigenSparseMatrixAssembler Boundary(NumInteriorVerts, NumBoundaryVerts);
124 Вызывает UE::MeshDeformation::ConstructIDTCotangentLaplacian<double>(DynamicMesh, VertexMap, Interior, Boundary, bClampWeights)
125 Вызывает Interior.ExtractResult(LaplacianInterior)
126 Вызывает Boundary.ExtractResult(LaplacianBoundary)
```

<a id="sym-638216"></a>

## ConstructScaledCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 129 · function

```
double ConstructScaledCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary,const bool bClampAreas)
```

AST · строки 129–175

```
131 Операция — typedef FSparseMatrixD::Scalar ScalarT;
132 Операция — typedef Eigen::Triplet<ScalarT> MatrixTripletT;
135 Объявляет — FSparseMatrixD AreaMatrix;
136 Объявляет — FSparseMatrixD CotangentInterior;
137 Объявляет — FSparseMatrixD CotangentBoundary;
138 Вызывает ConstructCotangentLaplacian(DynamicMesh, VertexMap, AreaMatrix, CotangentInterior, CotangentBoundary)
141 Объявляет — const int32 Rank = (int32)AreaMatrix.cols();
142 Объявляет — double AveArea = 0.;
143 Цикл — for (int32 i = 0; i < Rank; ++i)
145   Объявляет — double Area = AreaMatrix.coeff(i, i);
146   Вызывает checkSlow(Area > 0.)
147   Обновляет AveArea операцией += с Area
149 Обновляет AveArea операцией /= с (double)Rank
151 Объявляет — std::vector<MatrixTripletT> ScaledInvAreaTriplets;
152 Вызывает ScaledInvAreaTriplets.reserve(Rank)
153 Цикл — for (int32 i = 0; i < Rank; ++i)
155   Объявляет — double Area = AreaMatrix.coeff(i, i);
156   Объявляет — double ScaledInvArea = AveArea / Area;
157   Если (bClampAreas)
159     Записывает в ScaledInvArea значение FMathd::Clamp(ScaledInvArea, 0.5, 5.)
162   Вызывает ScaledInvAreaTriplets.push_back(MatrixTripletT(i, i, ScaledInvArea))
165 Объявляет — FSparseMatrixD ScaledInvAreaMatrix(Rank, Rank);
166 Вызывает ScaledInvAreaMatrix.setFromTriplets(ScaledInvAreaTriplets.begin(), ScaledInvAreaTriplets.end())
167 Вызывает ScaledInvAreaMatrix.makeCompressed()
169 Записывает в LaplacianBoundary значение ScaledInvAreaMatrix * CotangentBoundary
170 Вызывает LaplacianBoundary.makeCompressed()
171 Записывает в LaplacianInterior значение ScaledInvAreaMatrix * CotangentInterior
172 Вызывает LaplacianInterior.makeCompressed()
174 Возвращает AveArea
```

<a id="sym-638217"></a>

## ConstructLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 181 · function

```
void ConstructLaplacian(const ELaplacianWeightScheme Scheme,const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary)
```

AST · строки 181–218

```
184 Выбор ветви — switch (Scheme)
186   Ветка default
187   Ветка ELaplacianWeightScheme::Uniform
188     Вызывает ConstructUniformLaplacian(DynamicMesh, VertexMap, LaplacianInterior, LaplacianBoundary)
189     Выходит из ближайшего цикла или switch — break;
190   Ветка ELaplacianWeightScheme::Umbrella
191     Вызывает ConstructUmbrellaLaplacian(DynamicMesh, VertexMap, LaplacianInterior, LaplacianBoundary)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка ELaplacianWeightScheme::Valence
194     Вызывает ConstructValenceWeightedLaplacian(DynamicMesh, VertexMap, LaplacianInterior, LaplacianBoundary)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка ELaplacianWeightScheme::Cotangent
198     Объявляет — bool bClampWeights = false;
199     Вызывает ConstructScaledCotangentLaplacian(DynamicMesh, VertexMap, LaplacianInterior, LaplacianBoundary, bClampWeights)
200     Выходит из ближайшего цикла или switch — break;
202   Ветка ELaplacianWeightScheme::ClampedCotangent
204     Объявляет — bool bClampWeights = true;
205     Вызывает ConstructScaledCotangentLaplacian(DynamicMesh, VertexMap, LaplacianInterior, LaplacianBoundary, bClampWeights)
206     Выходит из ближайшего цикла или switch — break;
208   Ветка ELaplacianWeightScheme::IDTCotanget
210     Объявляет — bool bClampWeights = true;
211     Вызывает ConstructIDTCotangentLaplacian(DynamicMesh, VertexMap, LaplacianInterior, LaplacianBoundary, bClampWeights)
212     Выходит из ближайшего цикла или switch — break;
214   Ветка ELaplacianWeightScheme::MeanValue
215     Вызывает ConstructMeanValueWeightLaplacian(DynamicMesh, VertexMap, LaplacianInterior, LaplacianBoundary)
216     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-638218"></a>

## ExtractBoundaryVerts

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 230 · function

```
void ExtractBoundaryVerts(const FVertexLinearization & VertexMap,TArray<int32> & BoundaryVerts)
```

AST · строки 230–242

```
232 Объявляет — int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
233 Объявляет — int32 NumInternalVerts = VertexMap.NumVerts() - NumBoundaryVerts;
234 Вызывает BoundaryVerts.Empty(NumBoundaryVerts)
236 Объявляет — const auto& ToId = VertexMap.ToId();
237 Цикл — for (int32 i = NumInternalVerts; i < VertexMap.NumVerts(); ++i)
239   Объявляет — int32 VtxId = ToId[i];
240   Вызывает BoundaryVerts.Add(VtxId)
```

<a id="sym-638219"></a>

## ConstructUmbrellaLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 244 · function

```
TUniquePtr<FSparseMatrixD> ConstructUmbrellaLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,TArray<int32> * BoundaryVerts)
```

AST · строки 244–257

```
246 Объявляет — TUniquePtr<FSparseMatrixD> LaplacianMatrix(new FSparseMatrixD);
247 Объявляет — FSparseMatrixD BoundaryMatrix;
249 Вызывает ConstructUmbrellaLaplacian(DynamicMesh, VertexMap, *LaplacianMatrix, BoundaryMatrix)
251 Если (BoundaryVerts)
253   Вызывает ExtractBoundaryVerts(VertexMap, *BoundaryVerts)
256 Возвращает LaplacianMatrix
```

<a id="sym-638220"></a>

## ConstructValenceWeightedLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 260 · function

```
TUniquePtr<FSparseMatrixD> ConstructValenceWeightedLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,TArray<int32> * BoundaryVerts)
```

AST · строки 260–274

```
262 Объявляет — TUniquePtr<FSparseMatrixD> LaplacianMatrix(new FSparseMatrixD);
263 Объявляет — FSparseMatrixD BoundaryMatrix;
265 Вызывает ConstructValenceWeightedLaplacian(DynamicMesh, VertexMap, *LaplacianMatrix, BoundaryMatrix)
267 Если (BoundaryVerts)
269   Вызывает ExtractBoundaryVerts(VertexMap, *BoundaryVerts)
272 Возвращает LaplacianMatrix
```

<a id="sym-638221"></a>

## ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 277 · function

```
TUniquePtr<FSparseMatrixD> ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & AreaMatrix,TArray<int32> * BoundaryVerts)
```

AST · строки 277–290

```
279 Объявляет — TUniquePtr<FSparseMatrixD> LaplacianMatrix(new FSparseMatrixD);
280 Объявляет — FSparseMatrixD BoundaryMatrix;
282 Вызывает ConstructCotangentLaplacian(DynamicMesh, VertexMap, AreaMatrix, *LaplacianMatrix, BoundaryMatrix)
284 Если (BoundaryVerts)
286   Вызывает ExtractBoundaryVerts(VertexMap, *BoundaryVerts)
289 Возвращает LaplacianMatrix
```

<a id="sym-638222"></a>

## ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 294 · function

```
TUniquePtr<FSparseMatrixD> ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,const bool bClampWeights,TArray<int32> * BoundaryVerts)
```

AST · строки 294–307

```
296 Объявляет — TUniquePtr<FSparseMatrixD> LaplacianMatrix(new FSparseMatrixD);
297 Объявляет — FSparseMatrixD BoundaryMatrix;
299 Вызывает ConstructCotangentLaplacian(DynamicMesh, VertexMap, *LaplacianMatrix, BoundaryMatrix, bClampWeights)
301 Если (BoundaryVerts)
303   Вызывает ExtractBoundaryVerts(VertexMap, *BoundaryVerts)
306 Возвращает LaplacianMatrix
```

<a id="sym-638223"></a>

## ConstructIDTCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 309 · function

```
TUniquePtr<FSparseMatrixD> ConstructIDTCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,const bool bClampWeights,TArray<int32> * BoundaryVerts)
```

AST · строки 309–322

```
311 Объявляет — TUniquePtr<FSparseMatrixD> LaplacianMatrix(new FSparseMatrixD);
312 Объявляет — FSparseMatrixD BoundaryMatrix;
314 Вызывает ConstructIDTCotangentLaplacian(DynamicMesh, VertexMap, *LaplacianMatrix, BoundaryMatrix, bClampWeights)
316 Если (BoundaryVerts)
318   Вызывает ExtractBoundaryVerts(VertexMap, *BoundaryVerts)
321 Возвращает LaplacianMatrix
```

<a id="sym-638224"></a>

## ConstructMeanValueWeightLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.cpp, строка 325 · function

```
TUniquePtr<FSparseMatrixD> ConstructMeanValueWeightLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,TArray<int32> * BoundaryVerts)
```

AST · строки 325–338

```
327 Объявляет — TUniquePtr<FSparseMatrixD> LaplacianMatrix(new FSparseMatrixD);
328 Объявляет — FSparseMatrixD BoundaryMatrix;
330 Вызывает ConstructMeanValueWeightLaplacian(DynamicMesh, VertexMap, *LaplacianMatrix, BoundaryMatrix)
332 Если (BoundaryVerts)
334   Вызывает ExtractBoundaryVerts(VertexMap, *BoundaryVerts)
337 Возвращает LaplacianMatrix
```

<a id="sym-638225"></a>

## ConstructLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 30 · prototype

```
void ConstructLaplacian(const ELaplacianWeightScheme Scheme,const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary)
```

[Разбор связанной реализации](symbols-0639.md#sym-638217)

Комментарий исходника

```
Construct a sparse matrix representation of the requested "Laplacian" type operator.

The mesh itself is assumed to have N interior vertices, and M boundary vertices.


@param Scheme             Selects the actual type of "laplacian" constructed.
@param DynamicMesh        The triangle mesh
@param VertexMap          On return, Additional arrays used to map between vertexID and offset in a linear array (i.e. the row).
                          The vertices are ordered so that last M ( = VertexMap.NumBoundaryVerts() )  correspond to those on the boundary.
@param LaplacianInterior  On return, the laplacian operator that acts on the interior vertices: sparse  N x N matrix
@param LaplacianBoundary  On return, the portion of the operator that acts on the boundary vertices: sparse  N x M matrix

  LaplacianInterior * Vector_InteriorVerts + LaplacianBoundary * Vector_BoundaryVerts = Full Laplacian applied to interior vertices.
```

<a id="sym-638226"></a>

## ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 46 · prototype

```
void ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary,const bool bClampWeights)
```

[Разбор связанной реализации](symbols-0639.md#sym-638214)

<a id="sym-638227"></a>

## ConstructLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 53 · prototype

```
TUniquePtr<FSparseMatrixD> ConstructLaplacian(const ELaplacianWeightScheme Scheme,const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,TArray<int32> * BoundaryVerts=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-638228"></a>

## ConstructUmbrellaLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 58 · prototype

```
TUniquePtr<FSparseMatrixD> ConstructUmbrellaLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,TArray<int32> * BoundaryVerts=NULL)
```

[Разбор связанной реализации](symbols-0639.md#sym-638219)

<a id="sym-638229"></a>

## ConstructValenceWeightedLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 62 · prototype

```
TUniquePtr<FSparseMatrixD> ConstructValenceWeightedLaplacian(const FDynamicMesh3 & DynamicMesh3,FVertexLinearization & VertexMap,TArray<int32> * BoundaryVerts=NULL)
```

[Разбор связанной реализации](symbols-0639.md#sym-638220)

<a id="sym-638230"></a>

## ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 66 · prototype

```
TUniquePtr<FSparseMatrixD> ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,const bool bClampWeights=false,TArray<int32> * BoundaryVerts=NULL)
```

[Разбор связанной реализации](symbols-0639.md#sym-638222)

<a id="sym-638231"></a>

## ConstructIDTCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 71 · prototype

```
TUniquePtr<FSparseMatrixD> ConstructIDTCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,const bool bClampWeights=false,TArray<int32> * BoundaryVerts=NULL)
```

[Разбор связанной реализации](symbols-0639.md#sym-638223)

<a id="sym-638232"></a>

## ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 76 · prototype

```
TUniquePtr<FSparseMatrixD> ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,FSparseMatrixD & AreaMatrix,TArray<int32> * BoundaryVerts=NULL)
```

[Разбор связанной реализации](symbols-0639.md#sym-638221)

<a id="sym-638233"></a>

## ConstructMeanValueWeightLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 81 · prototype

```
TUniquePtr<FSparseMatrixD> ConstructMeanValueWeightLaplacian(const FDynamicMesh3 & DynamicMesh,FVertexLinearization & VertexMap,TArray<int32> * BoundaryVerts=NULL)
```

[Разбор связанной реализации](symbols-0639.md#sym-638224)

<a id="sym-638234"></a>

## ExtractBoundaryVerts

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 85 · prototype

```
void ExtractBoundaryVerts(const FVertexLinearization & VertexMap,TArray<int32> & BoundaryVerts)
```

[Разбор связанной реализации](symbols-0639.md#sym-638218)

<a id="sym-638235"></a>

## ConstructUniformLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 89 · function

```
void ConstructUniformLaplacian(const MeshType & Mesh,FVertexLinearization & VertexMap,FSparseMatrixD & LaplacianInterior,FSparseMatrixD & LaplacianBoundary)
```

AST · строки 89–102

```
92 Вызывает VertexMap.Reset(Mesh)
93 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
94 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
95 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
97 Объявляет — FEigenSparseMatrixAssembler Interior(NumInteriorVerts, NumInteriorVerts);
98 Объявляет — FEigenSparseMatrixAssembler Boundary(NumInteriorVerts, NumBoundaryVerts);
99 Вызывает UE::MeshDeformation::ConstructUniformLaplacian<double>(Mesh, VertexMap, Interior, Boundary)
100 Вызывает Interior.ExtractResult(LaplacianInterior)
101 Вызывает Boundary.ExtractResult(LaplacianBoundary)
```

<a id="sym-638236"></a>

## ConstructUniformLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/LaplacianOperators.h, строка 105 · function

```
TUniquePtr<FSparseMatrixD> ConstructUniformLaplacian(const MeshType & Mesh,FVertexLinearization & VertexMap,TArray<int32> * BoundaryVerts)
```

AST · строки 105–118

```
107 Объявляет — TUniquePtr<FSparseMatrixD> LaplacianMatrix(new FSparseMatrixD);
108 Объявляет — FSparseMatrixD BoundaryMatrix;
110 Вызывает ConstructUniformLaplacian(Mesh, VertexMap, *LaplacianMatrix, BoundaryMatrix)
112 Если (BoundaryVerts)
114   Вызывает ExtractBoundaryVerts(VertexMap, *BoundaryVerts)
117 Возвращает LaplacianMatrix
```

<a id="sym-638237"></a>

## UE::Geometry::MatrixSolverName

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 24 · function

```
FString UE::Geometry::MatrixSolverName(const EMatrixSolverType SolverType)
```

AST · строки 24–54

```
26 Объявляет — FString String;
27 Выбор ветви — switch (SolverType)
29   Ветка EMatrixSolverType::LU
30     Записывает в String значение FString(TEXT(" Direct LU "))
31     Выходит из ближайшего цикла или switch — break;
32   Ветка EMatrixSolverType::QR
33     Записывает в String значение FString(TEXT(" Direct QR "))
34     Выходит из ближайшего цикла или switch — break;
35   Ветка EMatrixSolverType::BICGSTAB
36     Записывает в String значение FString(TEXT(" Iterative BiConjugate Gradient "))
37     Выходит из ближайшего цикла или switch — break;
38   Ветка EMatrixSolverType::PCG
39     Записывает в String значение FString(TEXT(" Iterative Preconditioned Conjugate Gradient "))
40     Выходит из ближайшего цикла или switch — break;
41   Ветка препроцессора — #ifndef EIGEN_MPL2_ONLY
42     Ветка EMatrixSolverType::LDLT
43       Записывает в String значение FString(TEXT(" Direct Cholesky "))
44       Выходит из ближайшего цикла или switch — break;
46   Ветка EMatrixSolverType::FastestPSD
47     Записывает в String значение FString(TEXT(" Fastest positive semidefinite "))
48     Выходит из ближайшего цикла или switch — break;
49   Ветка default
50     Вызывает check(0)
53 Возвращает String
```

<a id="sym-638238"></a>

## UE::Geometry::IMatrixSolverBase::IMatrixSolverBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 76 · function

```
UE::Geometry::IMatrixSolverBase::IMatrixSolverBase()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-638239"></a>

## UE::Geometry::IMatrixSolverBase::~IMatrixSolverBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 77 · prototype

```
UE::Geometry::IMatrixSolverBase::~IMatrixSolverBase()
```

[Разбор связанной реализации](symbols-0639.md#sym-638254)

<a id="sym-638240"></a>

## UE::Geometry::IMatrixSolverBase::bIsIterative

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 78 · prototype

```
bool UE::Geometry::IMatrixSolverBase::bIsIterative() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638241"></a>

## UE::Geometry::IMatrixSolverBase::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 79 · prototype

```
void UE::Geometry::IMatrixSolverBase::Solve(const RealVectorType & BVector,RealVectorType & SolVector) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638242"></a>

## UE::Geometry::IMatrixSolverBase::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 80 · prototype

```
void UE::Geometry::IMatrixSolverBase::Solve(const VectorType & BVector,VectorType & SolVector) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638243"></a>

## UE::Geometry::IMatrixSolverBase::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 81 · prototype

```
void UE::Geometry::IMatrixSolverBase::Solve(const FSOAPositions & BVectors,FSOAPositions & SolVectors) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638244"></a>

## UE::Geometry::IMatrixSolverBase::SetUp

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 83 · prototype

```
void UE::Geometry::IMatrixSolverBase::SetUp(const FSparseMatrixD & Matrix,bool bIsSymmetric)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638245"></a>

## UE::Geometry::IMatrixSolverBase::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 85 · prototype

```
void UE::Geometry::IMatrixSolverBase::Reset()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638246"></a>

## UE::Geometry::IMatrixSolverBase::bSucceeded

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 86 · prototype

```
bool UE::Geometry::IMatrixSolverBase::bSucceeded() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638247"></a>

## UE::Geometry::IIterativeMatrixSolverBase::IIterativeMatrixSolverBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 93 · function

```
UE::Geometry::IIterativeMatrixSolverBase::IIterativeMatrixSolverBase()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-638248"></a>

## UE::Geometry::IIterativeMatrixSolverBase::~IIterativeMatrixSolverBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 95 · prototype

```
UE::Geometry::IIterativeMatrixSolverBase::~IIterativeMatrixSolverBase()
```

[Разбор связанной реализации](symbols-0639.md#sym-638255)

<a id="sym-638249"></a>

## UE::Geometry::IIterativeMatrixSolverBase::SetIterations

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 96 · prototype

```
void UE::Geometry::IIterativeMatrixSolverBase::SetIterations(int32 MaxIterations)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638250"></a>

## UE::Geometry::IIterativeMatrixSolverBase::SetTolerance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 97 · prototype

```
void UE::Geometry::IIterativeMatrixSolverBase::SetTolerance(double Tol)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638251"></a>

## UE::Geometry::IIterativeMatrixSolverBase::SolveWithGuess

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 98 · prototype

```
void UE::Geometry::IIterativeMatrixSolverBase::SolveWithGuess(const RealVectorType & GuessVector,const RealVectorType & BVector,RealVectorType & SolVector) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638252"></a>

## UE::Geometry::IIterativeMatrixSolverBase::SolveWithGuess

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 99 · prototype

```
void UE::Geometry::IIterativeMatrixSolverBase::SolveWithGuess(const VectorType & GuessVector,const VectorType & BVector,VectorType & SolVector) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638253"></a>

## UE::Geometry::IIterativeMatrixSolverBase::SolveWithGuess

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixBase.h, строка 100 · prototype

```
void UE::Geometry::IIterativeMatrixSolverBase::SolveWithGuess(const FSOAPositions & GuessVector,const FSOAPositions & BVector,FSOAPositions & SolVector) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638254"></a>

## UE::Geometry::IMatrixSolverBase::~IMatrixSolverBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.cpp, строка 10 · function

```
UE::Geometry::IMatrixSolverBase::~IMatrixSolverBase()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-638255"></a>

## UE::Geometry::IIterativeMatrixSolverBase::~IIterativeMatrixSolverBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.cpp, строка 11 · function

```
UE::Geometry::IIterativeMatrixSolverBase::~IIterativeMatrixSolverBase()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-638256"></a>

## UE::Geometry::ConstructMatrixSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.cpp, строка 13 · function

```
TUniquePtr<IMatrixSolverBase> UE::Geometry::ConstructMatrixSolver(const EMatrixSolverType & MatrixSolverType)
```

AST · строки 13–48

```
15 Объявляет — TUniquePtr<IMatrixSolverBase> ResultPtr;
17 Выбор ветви — switch (MatrixSolverType)
19   Ветка default
21   Ветка EMatrixSolverType::LU
22     Вызывает ResultPtr.Reset(new FLUMatrixSolver())
23     Выходит из ближайшего цикла или switch — break;
24   Ветка EMatrixSolverType::QR
25     Вызывает ResultPtr.Reset(new FQRMatrixSolver())
26     Выходит из ближайшего цикла или switch — break;
27   Ветка EMatrixSolverType::PCG
28     Вызывает ResultPtr.Reset(new FPCGMatrixSolver())
29     Выходит из ближайшего цикла или switch — break;
30   Ветка EMatrixSolverType::BICGSTAB
31     Вызывает ResultPtr.Reset(new FBiCGMatrixSolver())
32     Выходит из ближайшего цикла или switch — break;
33   Ветка препроцессора — #ifndef EIGEN_MPL2_ONLY
34     Ветка EMatrixSolverType::LDLT
35       Вызывает ResultPtr.Reset(new FLDLTMatrixSolver())
36       Выходит из ближайшего цикла или switch — break;
38   Ветка EMatrixSolverType::FastestPSD
39   Ветка препроцессора — #ifndef EIGEN_MPL2_ONLY
40     Вызывает ResultPtr.Reset(new FLDLTMatrixSolver())
41     Ветка препроцессора — #else
42       Вызывает ResultPtr.Reset(new FLUMatrixSolver())
44   Выходит из ближайшего цикла или switch — break;
47 Возвращает ResultPtr
```

<a id="sym-638257"></a>

## UE::Geometry::ConstructMatrixSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 41 · prototype

```
TUniquePtr<IMatrixSolverBase> UE::Geometry::ConstructMatrixSolver(const EMatrixSolverType & MatrixSolverType)
```

[Разбор связанной реализации](symbols-0639.md#sym-638256)

Комментарий исходника

```
Matrix Solver Factory
```

<a id="sym-638258"></a>

## UE::Geometry::TMatrixSolver::TMatrixSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 48 · function

```
UE::Geometry::TMatrixSolver::TMatrixSolver()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-638259"></a>

## UE::Geometry::TMatrixSolver::~TMatrixSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 49 · function

```
UE::Geometry::TMatrixSolver::~TMatrixSolver()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-638260"></a>

## UE::Geometry::TMatrixSolver::bIsIterative

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 51 · function

```
bool UE::Geometry::TMatrixSolver::bIsIterative() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-638261"></a>

## UE::Geometry::TMatrixSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 53 · function

```
void UE::Geometry::TMatrixSolver::Solve(const RealVectorType & BVector,RealVectorType & SolVector) const
```

AST · строки 53–59

```
55 Если (ensure(bSetup))
57   Записывает в SolVector значение MatrixSolver.solve(BVector)
```

<a id="sym-638262"></a>

## UE::Geometry::TMatrixSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 61 · function

```
void UE::Geometry::TMatrixSolver::Solve(const VectorType & BVector,VectorType & SolVector) const
```

AST · строки 61–67

```
63 Если (ensure(bSetup))
65   Записывает в SolVector значение MatrixSolver.solve(BVector)
```

<a id="sym-638263"></a>

## UE::Geometry::TMatrixSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 69 · function

```
void UE::Geometry::TMatrixSolver::Solve(const FSOAPositions & BVectors,FSOAPositions & SolVectors) const
```

AST · строки 69–77

```
71 Объявляет — const bool bForceSingleThreaded = false;
72 Если (ensure(bSetup))
74   Вызывает ParallelFor(3, [&](int Dir) { SolVectors.Array(Dir) = MatrixSolver.solve(BVectors.Array(Dir)); }, bForceSingleThreaded)
```

<a id="sym-638264"></a>

## UE::Geometry::TMatrixSolver::Solve::__anon76993cdb0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 75 · function

```
UE::Geometry::TMatrixSolver::Solve::__anon76993cdb0102(int Dir)
```

Лямбда AST · строки 75–75

```
74 Захват лямбды — [&]
75 Записывает в SolVectors.Array(Dir) значение MatrixSolver.solve(BVectors.Array(Dir))
```

<a id="sym-638265"></a>

## UE::Geometry::TMatrixSolver::SetUp

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 79 · function

```
void UE::Geometry::TMatrixSolver::SetUp(const FSparseMatrixD & SparseMatrix,bool bIsSymmetric)
```

AST · строки 79–83

```
81 Вызывает SetSymmetry(bIsSymmetric)
82 Вызывает SetUp(SparseMatrix)
```

<a id="sym-638266"></a>

## UE::Geometry::TMatrixSolver::SetSymmetry

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 85 · prototype

```
void UE::Geometry::TMatrixSolver::SetSymmetry(bool bIsSymmetric)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-0639.md#sym-638265)

<a id="sym-638267"></a>

## UE::Geometry::TMatrixSolver::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 89 · function

```
void UE::Geometry::TMatrixSolver::Reset()
```

Выполняет присваивание bSetup из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–93

```
92 Записывает в bSetup значение false
```

<a id="sym-638268"></a>

## UE::Geometry::TMatrixSolver::bSucceeded

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 95 · function

```
bool UE::Geometry::TMatrixSolver::bSucceeded() const
```

AST · строки 95–100

```
97 Объявляет — const auto Info = MatrixSolver.info();
98 Объявляет — bool bSuccess = bSetup && (Info == Eigen::ComputationInfo::Success);
99 Возвращает bSuccess
```

<a id="sym-638269"></a>

## UE::Geometry::TMatrixSolver::SetUp

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 105 · function

```
void UE::Geometry::TMatrixSolver::SetUp(const FSparseMatrixD & SparseMatrix)
```

AST · строки 105–122

```
107 Если (SparseMatrix.rows() == 0)
109   Завершает вызов без значения
117 Вызывает MatrixSolver.analyzePattern(SparseMatrix)
118 Вызывает MatrixSolver.factorize(SparseMatrix)
121 Записывает в bSetup значение (MatrixSolver.info() == Eigen::ComputationInfo::Success)
```

<a id="sym-638270"></a>

## UE::Geometry::TMatrixSolver::SolverType::SetSymmetry

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 158 · function

```
void UE::Geometry::TMatrixSolver::SolverType::SetSymmetry(bool bIsSymmetric)
```

Передаёт управление MatrixSolver.isSymmetric с аргументами bIsSymmetric. Сам вызов записан как отдельная инструкция.

AST · строки 158–158

```
158 Вызывает MatrixSolver.isSymmetric(bIsSymmetric)
```

<a id="sym-638271"></a>

## UE::Geometry::TMatrixSolver::SolverType::SetSymmetry

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 161 · function

```
void UE::Geometry::TMatrixSolver::SolverType::SetSymmetry(bool bIsSymmetric)
```

Границы Ctags · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-638272"></a>

## UE::Geometry::TIterativeMatrixSolver::TIterativeMatrixSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 170 · function

```
UE::Geometry::TIterativeMatrixSolver::TIterativeMatrixSolver()
```

AST · строки 170–170

```
170 Вызывает MatrixSolver.setMaxIterations(1000)
170 Вызывает MatrixSolver.setTolerance(1e-4)
```

<a id="sym-638273"></a>

## UE::Geometry::TIterativeMatrixSolver::~TIterativeMatrixSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 171 · function

```
UE::Geometry::TIterativeMatrixSolver::~TIterativeMatrixSolver()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-638274"></a>

## UE::Geometry::TIterativeMatrixSolver::bIsIterative

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 173 · function

```
bool UE::Geometry::TIterativeMatrixSolver::bIsIterative() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 173–173

```
173 Возвращает true
```

<a id="sym-638275"></a>

## UE::Geometry::TIterativeMatrixSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 175 · function

```
void UE::Geometry::TIterativeMatrixSolver::Solve(const RealVectorType & BVector,RealVectorType & SolVector) const
```

AST · строки 175–181

```
177 Если (bSetup)
179   Записывает в SolVector значение MatrixSolver.solve(BVector)
```

<a id="sym-638276"></a>

## UE::Geometry::TIterativeMatrixSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 183 · function

```
void UE::Geometry::TIterativeMatrixSolver::Solve(const VectorType & BVector,VectorType & SolVector) const
```

AST · строки 183–189

```
185 Если (bSetup)
187   Записывает в SolVector значение MatrixSolver.solve(BVector)
```

<a id="sym-638277"></a>

## UE::Geometry::TIterativeMatrixSolver::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 191 · function

```
void UE::Geometry::TIterativeMatrixSolver::Solve(const FSOAPositions & BVectors,FSOAPositions & SolVectors) const
```

AST · строки 191–199

```
193 Объявляет — const bool bForceSingleThreaded = false;
194 Если (bSetup)
196   Вызывает ParallelFor(3, [&](int Dir) { SolVectors.Array(Dir) = MatrixSolver.solve(BVectors.Array(Dir)); }, bForceSingleThreaded)
```

<a id="sym-638278"></a>

## UE::Geometry::TIterativeMatrixSolver::Solve::__anon76993cdb0202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 197 · function

```
UE::Geometry::TIterativeMatrixSolver::Solve::__anon76993cdb0202(int Dir)
```

Лямбда AST · строки 197–197

```
196 Захват лямбды — [&]
197 Записывает в SolVectors.Array(Dir) значение MatrixSolver.solve(BVectors.Array(Dir))
```

<a id="sym-638279"></a>

## UE::Geometry::TIterativeMatrixSolver::SolveWithGuess

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 201 · function

```
void UE::Geometry::TIterativeMatrixSolver::SolveWithGuess(const RealVectorType & GuessVector,const RealVectorType & BVector,RealVectorType & SolVector) const
```

AST · строки 201–208

```
204 Если (bSetup)
206   Записывает в SolVector значение MatrixSolver.solveWithGuess(BVector, GuessVector)
```

<a id="sym-638280"></a>

## UE::Geometry::TIterativeMatrixSolver::SolveWithGuess

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 210 · function

```
void UE::Geometry::TIterativeMatrixSolver::SolveWithGuess(const VectorType & GuessVector,const VectorType & BVector,VectorType & SolVector) const
```

AST · строки 210–217

```
213 Если (bSetup)
215   Записывает в SolVector значение MatrixSolver.solveWithGuess(BVector, GuessVector)
```

<a id="sym-638281"></a>

## UE::Geometry::TIterativeMatrixSolver::SolveWithGuess

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 219 · function

```
void UE::Geometry::TIterativeMatrixSolver::SolveWithGuess(const FSOAPositions & GuessVectors,const FSOAPositions & BVectors,FSOAPositions & SolVectors) const
```

AST · строки 219–227

```
221 Объявляет — const bool bForceSingleThreaded = false;
222 Если (bSetup)
224   Вызывает ParallelFor(3, [&](int Dir) { SolVectors.Array(Dir) = MatrixSolver.solveWithGuess(BVectors.Array(Dir), GuessVectors.Array(Dir)); }, bForceSingleThreaded)
```

<a id="sym-638282"></a>

## UE::Geometry::TIterativeMatrixSolver::SolveWithGuess::__anon76993cdb0302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 225 · function

```
UE::Geometry::TIterativeMatrixSolver::SolveWithGuess::__anon76993cdb0302(int Dir)
```

Лямбда AST · строки 225–225

```
224 Захват лямбды — [&]
225 Записывает в SolVectors.Array(Dir) значение MatrixSolver.solveWithGuess(BVectors.Array(Dir), GuessVectors.Array(Dir))
```

<a id="sym-638283"></a>

## UE::Geometry::TIterativeMatrixSolver::SetUp

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 228 · function

```
void UE::Geometry::TIterativeMatrixSolver::SetUp(const FSparseMatrixD & SparseMatrix,bool bIsSymmetric)
```

Передаёт управление SetUp с аргументами SparseMatrix. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает SetUp(SparseMatrix)
```

<a id="sym-638284"></a>

## UE::Geometry::TIterativeMatrixSolver::SetIterations

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 233 · function

```
void UE::Geometry::TIterativeMatrixSolver::SetIterations(int32 MaxIterations)
```

Передаёт управление MatrixSolver.setMaxIterations с аргументами MaxIterations. Сам вызов записан как отдельная инструкция.

AST · строки 233–233

```
233 Вызывает MatrixSolver.setMaxIterations(MaxIterations)
```

<a id="sym-638285"></a>

## UE::Geometry::TIterativeMatrixSolver::SetTolerance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 234 · function

```
void UE::Geometry::TIterativeMatrixSolver::SetTolerance(double Tol)
```

Передаёт управление MatrixSolver.setTolerance с аргументами Tol. Сам вызов записан как отдельная инструкция.

AST · строки 234–234

```
234 Вызывает MatrixSolver.setTolerance(Tol)
```

<a id="sym-638286"></a>

## UE::Geometry::TIterativeMatrixSolver::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 236 · function

```
void UE::Geometry::TIterativeMatrixSolver::Reset()
```

Выполняет присваивание bSetup из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–240

```
239 Записывает в bSetup значение false
```

<a id="sym-638287"></a>

## UE::Geometry::TIterativeMatrixSolver::bSucceeded

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 242 · function

```
bool UE::Geometry::TIterativeMatrixSolver::bSucceeded() const
```

AST · строки 242–247

```
244 Объявляет — const auto Info = MatrixSolver.info();
245 Объявляет — bool bSuccess = bSetup && (Info == Eigen::ComputationInfo::Success);
246 Возвращает bSuccess
```

<a id="sym-638288"></a>

## UE::Geometry::TIterativeMatrixSolver::SetUp

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MatrixSolver.h, строка 250 · function

```
void UE::Geometry::TIterativeMatrixSolver::SetUp(const FSparseMatrixD & SparseMatrix)
```

AST · строки 250–258

```
252 Вызывает MatrixSolver.analyzePattern(SparseMatrix)
253 Вызывает MatrixSolver.factorize(SparseMatrix)
255 Записывает в bSetup значение (MatrixSolver.info() == Eigen::ComputationInfo::Success)
257 Объявляет — int32 n = Eigen::nbThreads();
```

<a id="sym-638289"></a>

## FMeshDiffusionIntegrator::FMeshDiffusionIntegrator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.cpp, строка 8 · function

```
FMeshDiffusionIntegrator::FMeshDiffusionIntegrator(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme Scheme,FProgressCancel * Progress)
```

AST · строки 8–17

```
10 Записывает в Id значение 0
11 Записывает в bIsSymmetric значение false
12 Записывает в MinDiagonalValue значение 0
14 Записывает в VertexCount значение DynamicMesh.VertexCount()
16 Записывает в ProgressCancel значение Progress
```

<a id="sym-638290"></a>

## FMeshDiffusionIntegrator::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.cpp, строка 19 · function

```
void FMeshDiffusionIntegrator::Initialize(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme Scheme)
```

AST · строки 19–78

```
25 Вызывает ConstructOperators(Scheme, DynamicMesh, bIsSymmetric, VtxLinearization, DiffusionOperator, BoundaryOperator)
27 Объявляет — const int32 BoundaryVertexCount = VtxLinearization.NumBoundaryVerts();
28 Записывает в InternalVertexCount значение VertexCount - BoundaryVertexCount
31 Вызывает Tmp[0].SetZero(InternalVertexCount)
32 Вызывает Tmp[1].SetZero(InternalVertexCount)
34 Объявляет — const auto& ToVertId = VtxLinearization.ToId();
37 Цикл — for (int32 i = 0; i < InternalVertexCount; ++i)
39   Объявляет — const int32 VtxId = ToVertId[i];
40   Объявляет — const FVector3d Pos = DynamicMesh.GetVertex(VtxId);
41   Вызывает Tmp[0].SetXYZ(i, Pos)
46 Вызывает BoundaryPositions.SetZero(BoundaryVertexCount)
47 Цикл — for (int32 i = 0; i < BoundaryVertexCount; ++i)
49   Объявляет — const int32 VtxId = ToVertId[i + InternalVertexCount];
50   Объявляет — const FVector3d Pos = DynamicMesh.GetVertex(VtxId);
51   Вызывает BoundaryPositions.SetXYZ(i, Pos)
55 Объявляет — const FSparseMatrixD& M = DiffusionOperator;
58 Объявляет — int32 Rank = (int32)M.rows();
59 Записывает в MinDiagonalValue значение FSparseMatrixD::Scalar(0)
60 Цикл — for (int32 i = 0; i < Rank; ++i)
62   Объявляет — auto Diag = M.coeff(i, i);
63   Записывает в MinDiagonalValue значение FMath::Min(Diag, MinDiagonalValue)
66 Вызывает checkSlow(Rank == InternalVertexCount)
68 Ветка препроцессора — #if 0
71   Объявляет — std::stringstream ss;
72   Операция — ss << Eigen::MatrixXd(M) << std::endl
74   Объявляет — FString Foo = ss.str().c_str();
75   Вызывает FPlatformMisc::LowLevelOutputDebugString(*Foo)
```

<a id="sym-638291"></a>

## FMeshDiffusionIntegrator::Integrate_ForwardEuler

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.cpp, строка 82 · function

```
void FMeshDiffusionIntegrator::Integrate_ForwardEuler(const int32 NumSteps,const double Speed)
```

AST · строки 82–100

```
84 Объявляет — double Alpha = FMath::Clamp(Speed, 0., 1.);
86 Объявляет — FSparseMatrixD::Scalar TimeStep = -Alpha / MinDiagonalValue;
87 Записывает в Id значение 0
88 Цикл — for (int32 s = 0; s < NumSteps; ++s)
90   Если (ProgressCancel && ProgressCancel->Cancelled())
90     Завершает вызов без значения
92   Объявляет — int32 SrcBuffer = Id;
93   Записывает в Id значение 1 - Id
94   Записывает в Tmp[Id].Array(0) значение Tmp[SrcBuffer].Array(0) + TimeStep * (DiffusionOperator * Tmp[SrcBuffer].Array(0) + BoundaryOperator * BoundaryPositions.Array(0))
95   Записывает в Tmp[Id].Array(1) значение Tmp[SrcBuffer].Array(1) + TimeStep * (DiffusionOperator * Tmp[SrcBuffer].Array(1) + BoundaryOperator * BoundaryPositions.Array(1))
96   Записывает в Tmp[Id].Array(2) значение Tmp[SrcBuffer].Array(2) + TimeStep * (DiffusionOperator * Tmp[SrcBuffer].Array(2) + BoundaryOperator * BoundaryPositions.Array(2))
```

<a id="sym-638292"></a>

## FMeshDiffusionIntegrator::Integrate_BackwardEuler

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.cpp, строка 104 · function

```
void FMeshDiffusionIntegrator::Integrate_BackwardEuler(const EMatrixSolverType MatrixSolverType,const int32 NumSteps,const double TimeStepSize)
```

AST · строки 104–190

```
125 Объявляет — FSparseMatrixD Ident(DiffusionOperator.rows(), DiffusionOperator.cols());
126 Вызывает Ident.setIdentity()
128 Объявляет — FSparseMatrixD::Scalar TimeStep = FMath::Abs(TimeStepSize);
130 Объявляет — FSparseMatrixD SparseMatrix = Ident - TimeStep * DiffusionOperator;
133 Вызывает SparseMatrix.makeCompressed()
135 Объявляет — TUniquePtr<IMatrixSolverBase> MatrixSolver = ConstructMatrixSolver(MatrixSolverType);
137 Вызывает MatrixSolver->SetUp(SparseMatrix, bIsSymmetric)
139 Если (MatrixSolver->bSucceeded() == false)
141   Завершает вызов без значения
145 Объявляет — FSOAPositions Source(InternalVertexCount);
147 Если (MatrixSolver->bIsIterative())
149   Объявляет — IIterativeMatrixSolverBase* IterativeSolver = (IIterativeMatrixSolverBase*)MatrixSolver.Get();
151   Объявляет — bool bForceSingleThreaded = false;
152   Записывает в Id значение 0
153   Цикл — for (int32 s = 0; s < NumSteps; ++s)
155     Если (ProgressCancel && ProgressCancel->Cancelled())
155       Завершает вызов без значения
157     Объявляет — int32 SrcBuffer = Id;
158     Записывает в Id значение 1 - Id
160     Цикл — for (int32 i = 0; i < 3; ++i)
162       Записывает в Source.Array(i) значение Tmp[SrcBuffer].Array(i) + TimeStep * BoundaryOperator * BoundaryPositions.Array(i)
165     Вызывает IterativeSolver->SolveWithGuess(Tmp[SrcBuffer], Source, Tmp[Id])
169 Иначе
171   Объявляет — bool bForceSingleThreaded = false;
172   Записывает в Id значение 0
173   Цикл — for (int32 s = 0; s < NumSteps; ++s)
175     Если (ProgressCancel && ProgressCancel->Cancelled())
175       Завершает вызов без значения
177     Объявляет — int32 SrcBuffer = Id;
178     Записывает в Id значение 1 - Id
180     Цикл — for (int32 i = 0; i < 3; ++i)
182       Записывает в Source.Array(i) значение Tmp[SrcBuffer].Array(i) + TimeStep * BoundaryOperator * BoundaryPositions.Array(i)
185     Вызывает MatrixSolver->Solve(Source, Tmp[Id])
```

<a id="sym-638293"></a>

## FMeshDiffusionIntegrator::GetPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.cpp, строка 192 · function

```
void FMeshDiffusionIntegrator::GetPositions(TArray<FVector3d> & PositionBuffer) const
```

AST · строки 192–206

```
195 Объявляет — int32 MaxVtxId = VtxLinearization.ToId().Num();
196 Вызывает PositionBuffer.Empty(MaxVtxId)
197 Вызывает PositionBuffer.AddUninitialized(MaxVtxId)
199 Вызывает CopyInternalPositions(Tmp[Id], PositionBuffer)
204 Вызывает CopyBoundaryPositions(PositionBuffer)
```

<a id="sym-638294"></a>

## FMeshDiffusionIntegrator::CopyInternalPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.cpp, строка 208 · function

```
bool FMeshDiffusionIntegrator::CopyInternalPositions(const FSOAPositions & PositionalVector,TArray<FVector3d> & LinearArray) const
```

AST · строки 208–239

```
212 Объявляет — const int32 Num = PositionalVector.Num();
215 Если (!PositionalVector.bHasSize(Num))
217   Возвращает false
221 Объявляет — const auto& ToVtxId = VtxLinearization.ToId();
222 Объявляет — const int32 MaxVtxId = ToVtxId.Num();
223 Объявляет — const int32 BoundaryVertexCount = VtxLinearization.NumBoundaryVerts();
225 Если (MaxVtxId != LinearArray.Num())
227   Возвращает false
231 Цикл — for (int32 i = 0; i < InternalVertexCount; ++i)
233   Объявляет — const int32 VtxId = ToVtxId[i];
235   Записывает в LinearArray[VtxId] значение FVector3d(PositionalVector.X(i), PositionalVector.Y(i), PositionalVector.Z(i))
238 Возвращает true
```

<a id="sym-638295"></a>

## FMeshDiffusionIntegrator::CopyBoundaryPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.cpp, строка 241 · function

```
bool FMeshDiffusionIntegrator::CopyBoundaryPositions(TArray<FVector3d> & LinearArray) const
```

AST · строки 241–260

```
243 Объявляет — const auto& ToVtxId = VtxLinearization.ToId();
244 Объявляет — const int32 MaxVtxId = ToVtxId.Num();
246 Если (LinearArray.Num() != MaxVtxId)
248   Возвращает false
251 Объявляет — int32 BoundaryVertexCount = VertexCount - InternalVertexCount;
253 Цикл — for (int32 i = 0; i < BoundaryVertexCount; ++i)
255   Объявляет — const int32 VtxId = ToVtxId[i + InternalVertexCount];
256   Записывает в LinearArray[VtxId] значение FVector3d(BoundaryPositions.X(i), BoundaryPositions.Y(i), BoundaryPositions.Z(i))
259 Возвращает true
```

<a id="sym-638296"></a>

## UE::Geometry::FMeshDiffusionIntegrator::FMeshDiffusionIntegrator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.h, строка 28 · prototype

```
UE::Geometry::FMeshDiffusionIntegrator::FMeshDiffusionIntegrator(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme Scheme,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638289)

<a id="sym-638297"></a>

## UE::Geometry::FMeshDiffusionIntegrator::~FMeshDiffusionIntegrator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.h, строка 29 · prototype

```
UE::Geometry::FMeshDiffusionIntegrator::~FMeshDiffusionIntegrator()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638298"></a>

## UE::Geometry::FMeshDiffusionIntegrator::Integrate_ForwardEuler

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.h, строка 31 · prototype

```
void UE::Geometry::FMeshDiffusionIntegrator::Integrate_ForwardEuler(const int32 NumSteps,const double Speed)
```

[Разбор связанной реализации](symbols-0639.md#sym-638291)

<a id="sym-638299"></a>

## UE::Geometry::FMeshDiffusionIntegrator::Integrate_BackwardEuler

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.h, строка 34 · prototype

```
void UE::Geometry::FMeshDiffusionIntegrator::Integrate_BackwardEuler(const EMatrixSolverType MatrixSolverType,const int32 NumSteps,const double TimeStepSize)
```

[Разбор связанной реализации](symbols-0639.md#sym-638292)

Комментарий исходника

```
Note:
```

<a id="sym-638300"></a>

## UE::Geometry::FMeshDiffusionIntegrator::GetPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.h, строка 36 · prototype

```
void UE::Geometry::FMeshDiffusionIntegrator::GetPositions(TArray<FVector3d> & PositionArray) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638293)

<a id="sym-638301"></a>

## UE::Geometry::FMeshDiffusionIntegrator::ConstructOperators

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.h, строка 43 · prototype

```
void UE::Geometry::FMeshDiffusionIntegrator::ConstructOperators(const ELaplacianWeightScheme Scheme,const FDynamicMesh3 & Mesh,bool & bIsOperatorSymmetric,FVertexLinearization & Linearization,FSparseMatrixD & DiffusionOp,FSparseMatrixD & BoundaryOp)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638302"></a>

## UE::Geometry::FMeshDiffusionIntegrator::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.h, строка 50 · prototype

```
void UE::Geometry::FMeshDiffusionIntegrator::Initialize(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme Scheme)
```

[Разбор связанной реализации](symbols-0639.md#sym-638290)

<a id="sym-638303"></a>

## UE::Geometry::FMeshDiffusionIntegrator::CopyInternalPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.h, строка 55 · prototype

```
bool UE::Geometry::FMeshDiffusionIntegrator::CopyInternalPositions(const FSOAPositions & PositionalVector,TArray<FVector3d> & LinearArray) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638294)

Комментарий исходника

```
Copy the
```

<a id="sym-638304"></a>

## UE::Geometry::FMeshDiffusionIntegrator::CopyBoundaryPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionIntegrator.h, строка 57 · prototype

```
bool UE::Geometry::FMeshDiffusionIntegrator::CopyBoundaryPositions(TArray<FVector3d> & LinearArray) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638295)

<a id="sym-638305"></a>

## UE::Geometry::FLaplacianDiffusionMeshSmoother::FLaplacianDiffusionMeshSmoother

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionSmoothing.h, строка 21 · function

```
UE::Geometry::FLaplacianDiffusionMeshSmoother::FLaplacianDiffusionMeshSmoother(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme Scheme,FProgressCancel * Progress=nullptr)
```

AST · строки 21–25

```
22 Инициализирует — : FMeshDiffusionIntegrator(DynamicMesh, Scheme, Progress)
24 Вызывает Initialize(DynamicMesh, Scheme)
```

<a id="sym-638306"></a>

## UE::Geometry::FLaplacianDiffusionMeshSmoother::ConstructOperators

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionSmoothing.h, строка 29 · function

```
void UE::Geometry::FLaplacianDiffusionMeshSmoother::ConstructOperators(const ELaplacianWeightScheme Scheme,const FDynamicMesh3 & Mesh,bool & bIsOperatorSymmetric,FVertexLinearization & Linearization,FSparseMatrixD & DiffusionOp,FSparseMatrixD & BoundaryOp)
```

AST · строки 29–38

```
36 Записывает в bIsOperatorSymmetric значение bIsSymmetricLaplacian(Scheme)
37 Вызывает ConstructLaplacian(Scheme, Mesh, VtxLinearization, DiffusionOp, BoundaryOp)
```

<a id="sym-638307"></a>

## UE::Geometry::FBiHarmonicDiffusionMeshSmoother::FBiHarmonicDiffusionMeshSmoother

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionSmoothing.h, строка 51 · function

```
UE::Geometry::FBiHarmonicDiffusionMeshSmoother::FBiHarmonicDiffusionMeshSmoother(const FDynamicMesh3 & DynamicMesh,const ELaplacianWeightScheme Scheme,FProgressCancel * Progress=nullptr)
```

AST · строки 51–55

```
52 Инициализирует — : FMeshDiffusionIntegrator(DynamicMesh, Scheme, Progress)
54 Вызывает Initialize(DynamicMesh, Scheme)
```

<a id="sym-638308"></a>

## UE::Geometry::FBiHarmonicDiffusionMeshSmoother::ConstructOperators

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshDiffusionSmoothing.h, строка 59 · function

```
void UE::Geometry::FBiHarmonicDiffusionMeshSmoother::ConstructOperators(const ELaplacianWeightScheme Scheme,const FDynamicMesh3 & Mesh,bool & bIsOperatorSymmetric,FVertexLinearization & Linearization,FSparseMatrixD & DiffusionOp,FSparseMatrixD & BoundaryOp)
```

AST · строки 59–94

```
66 Записывает в bIsOperatorSymmetric значение true
68 Объявляет — FSparseMatrixD Laplacian;
69 Объявляет — FSparseMatrixD BoundaryTerms;
70 Вызывает ConstructLaplacian(Scheme, Mesh, VtxLinearization, Laplacian, BoundaryTerms)
72 Объявляет — bool bIsLaplacianSymmetric = bIsSymmetricLaplacian(Scheme);
80 Если (bIsLaplacianSymmetric)
82   Записывает в DiffusionOp значение -1. * Laplacian * Laplacian
83   Записывает в BoundaryOp значение -1. * Laplacian * BoundaryTerms
85 Иначе
87   Объявляет — FSparseMatrixD LTran = Laplacian.transpose();
88   Записывает в DiffusionOp значение -1. * LTran * Laplacian
89   Записывает в BoundaryOp значение -1. * LTran * BoundaryTerms
92 Вызывает DiffusionOp.makeCompressed()
93 Вызывает BoundaryOp.makeCompressed()
```

<a id="sym-638309"></a>

## FEigenDNCPSparseMatrixAssembler::FEigenDNCPSparseMatrixAssembler

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 28 · function

```
FEigenDNCPSparseMatrixAssembler::FEigenDNCPSparseMatrixAssembler(const int32 InNumVert)
```

AST · строки 28–57

```
30 Записывает в NumVert значение InNumVert
32 Записывает в Matrix значение MakeUnique<FSparseMatrixD>(2 * NumVert, 2 * NumVert)
34 Записывает в ReserveEntriesFunc значение [this](int32 NumElements) { EntryTriplets.reserve(NumElements); }
39 Записывает в AddEntryFunc значение [this](int32 RowIdx, int32 ColIdx, double Value) { // set upper-left block value EntryTriplets.push_back(MatrixTripletT(RowIdx, ColIdx, Value)); // set lower-right block value EntryTriplets.push_back(MatrixTripletT(NumVert + RowIdx, NumVert + ColIdx, Value)); }
47 Записывает в AddEntriesFunc значение [this](const FTupleData* Data, int32 NumData) { for (int32 Index = 0; Index < NumData; Index++) { // set upper-left block value EntryTriplets.push_back(MatrixTripletT(Data[Index].I, Data[Index].J, Data[Index].Value)); // set lower-right block value EntryTriplets.push_back(MatrixTripletT(NumVert + Data[Index].I, NumVert + Data[Index].J, Data[Index].Value)); } }
```

<a id="sym-638310"></a>

## FEigenDNCPSparseMatrixAssembler::FEigenDNCPSparseMatrixAssembler::__anon30af99590102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 35 · function

```
FEigenDNCPSparseMatrixAssembler::FEigenDNCPSparseMatrixAssembler::__anon30af99590102(int32 NumElements)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [this]
36 Вызывает EntryTriplets.reserve(NumElements)
```

<a id="sym-638311"></a>

## FEigenDNCPSparseMatrixAssembler::FEigenDNCPSparseMatrixAssembler::__anon30af99590202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 40 · function

```
FEigenDNCPSparseMatrixAssembler::FEigenDNCPSparseMatrixAssembler::__anon30af99590202(int32 RowIdx, int32 ColIdx, double Value)
```

Лямбда AST · строки 40–45

```
39 Захват лямбды — [this]
42 Вызывает EntryTriplets.push_back(MatrixTripletT(RowIdx, ColIdx, Value))
44 Вызывает EntryTriplets.push_back(MatrixTripletT(NumVert + RowIdx, NumVert + ColIdx, Value))
```

<a id="sym-638312"></a>

## FEigenDNCPSparseMatrixAssembler::FEigenDNCPSparseMatrixAssembler::__anon30af99590302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 48 · function

```
FEigenDNCPSparseMatrixAssembler::FEigenDNCPSparseMatrixAssembler::__anon30af99590302(const FTupleData* Data, int32 NumData)
```

Лямбда AST · строки 48–56

```
47 Захват лямбды — [this]
49 Цикл — for (int32 Index = 0; Index < NumData; Index++)
52   Вызывает EntryTriplets.push_back(MatrixTripletT(Data[Index].I, Data[Index].J, Data[Index].Value))
54   Вызывает EntryTriplets.push_back(MatrixTripletT(NumVert + Data[Index].I, NumVert + Data[Index].J, Data[Index].Value))
```

<a id="sym-638313"></a>

## FEigenDNCPSparseMatrixAssembler::ExtractResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 59 · function

```
void FEigenDNCPSparseMatrixAssembler::ExtractResult(FSparseMatrixD & Result)
```

AST · строки 59–64

```
61 Вызывает Matrix->setFromTriplets(EntryTriplets.begin(), EntryTriplets.end())
62 Вызывает Matrix->makeCompressed()
63 Вызывает Result.swap(*Matrix)
```

<a id="sym-638314"></a>

## FConstrainedMeshUVSolver::FConstrainedMeshUVSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 79 · function

```
FConstrainedMeshUVSolver::FConstrainedMeshUVSolver(const FDynamicMesh3 & DynamicMesh)
```

AST · строки 79–85

```
80 Инициализирует — : IConstrainedMeshUVSolver(), Mesh(DynamicMesh)
84 Вызывает VtxLinearization.Reset(DynamicMesh, false)
```

<a id="sym-638315"></a>

## FConstrainedMeshUVSolver::AddConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 88 · function

```
void FConstrainedMeshUVSolver::AddConstraint(const int32 VtxId,const double Weight,const FVector2d & Pos,const bool bPostFix)
```

AST · строки 88–104

```
90 Если ( ensure(VtxLinearization.IsValidId(VtxId)) == false)
90   Завершает вызов без значения
91 Объявляет — int32 Index = VtxLinearization.GetIndex(VtxId);
93 Объявляет — FUVConstraint NewConstraint;
94 Записывает в NewConstraint.ElementID значение VtxId
95 Записывает в NewConstraint.ConstraintIndex значение Index
96 Записывает в NewConstraint.Position значение Pos
97 Записывает в NewConstraint.Weight значение Weight
98 Записывает в NewConstraint.bPostFix значение bPostFix
100 Вызывает ConstraintMap.Add(Index, NewConstraint)
102 Записывает в bConstraintPositionsDirty значение true
103 Записывает в bConstraintWeightsDirty значение true
```

<a id="sym-638316"></a>

## FConstrainedMeshUVSolver::UpdateConstraintPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 107 · function

```
bool FConstrainedMeshUVSolver::UpdateConstraintPosition(const int32 VtxId,const FVector2d & NewPosition,const bool bPostFix)
```

AST · строки 107–121

```
109 Если (ensure(VtxLinearization.IsValidId(VtxId)) == false)
109   Возвращает false
110 Объявляет — int32 Index = VtxLinearization.GetIndex(VtxId);
112 Объявляет — FUVConstraint* Found = ConstraintMap.Find(Index);
113 Если (ensure(Found != nullptr))
115   Записывает в Found->Position значение NewPosition
116   Записывает в Found->bPostFix значение bPostFix
117   Записывает в bConstraintPositionsDirty значение true
118   Возвращает true
120 Возвращает false
```

<a id="sym-638317"></a>

## FConstrainedMeshUVSolver::UpdateConstraintWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 124 · function

```
bool FConstrainedMeshUVSolver::UpdateConstraintWeight(const int32 VtxId,const double NewWeight)
```

AST · строки 124–137

```
126 Если (ensure(VtxLinearization.IsValidId(VtxId)) == false)
126   Возвращает false
127 Объявляет — int32 Index = VtxLinearization.GetIndex(VtxId);
129 Объявляет — FUVConstraint* Found = ConstraintMap.Find(Index);
130 Если ( ensure(Found != nullptr) )
132   Записывает в Found->Weight значение NewWeight
133   Записывает в bConstraintWeightsDirty значение true
134   Возвращает true
136 Возвращает false
```

<a id="sym-638318"></a>

## FConstrainedMeshUVSolver::IsConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 140 · function

```
bool FConstrainedMeshUVSolver::IsConstrained(const int32 VtxId) const
```

AST · строки 140–145

```
142 Если (VtxLinearization.IsValidId(VtxId) == false)
142   Возвращает false
143 Объявляет — int32 Index = VtxLinearization.GetIndex(VtxId);
144 Возвращает ConstraintMap.Contains(Index)
```

<a id="sym-638319"></a>

## FConstrainedMeshUVSolver::ClearConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 148 · function

```
void FConstrainedMeshUVSolver::ClearConstraints()
```

AST · строки 148–153

```
150 Вызывает ConstraintMap.Empty()
151 Записывает в bConstraintPositionsDirty значение true
152 Записывает в bConstraintWeightsDirty значение true
```

<a id="sym-638320"></a>

## FConformalMeshUVSolver::ConstructVectorAreaMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 160 · function

```
void FConformalMeshUVSolver::ConstructVectorAreaMatrix(FSparseMatrixD & OutAreaMatrix)
```

AST · строки 160–204

```
162 Объявляет — const int32 NumVert = VtxLinearization.NumVerts();
164 Объявляет — FMeshBoundaryLoops Loops(&Mesh, true);
167 Объявляет — int32 NumTripletEntries = 0;
168 Перебор — for (const FEdgeLoop& Loop : Loops.Loops)
170   Обновляет NumTripletEntries операцией += с 4*Loop.GetVertexCount()
173 Объявляет — std::vector<MatrixTripletT> Triplets;
174 Вызывает Triplets.reserve(NumTripletEntries)
176 Перебор — for (FEdgeLoop& Loop : Loops.Loops)
178   Объявляет — const int32 NumLoopVert = Loop.GetVertexCount();
179   Цикл — for (int32 Idx = 0; Idx < NumLoopVert; ++Idx)
184     Объявляет — const int32 EdgeVertex1 = Loop.Vertices[(Idx + 1) % NumLoopVert];
185     Объявляет — const int32 EdgeVertex2 = Loop.Vertices[Idx];
187     Объявляет — const int32 U1 = VtxLinearization.GetIndex(EdgeVertex1);
188     Объявляет — const int32 V1 = U1 + NumVert;
190     Объявляет — const int32 U2 = VtxLinearization.GetIndex(EdgeVertex2);
191     Объявляет — const int32 V2 = U2 + NumVert;
193     Вызывает Triplets.push_back(MatrixTripletT(U1, V2, 1))
194     Вызывает Triplets.push_back(MatrixTripletT(U2, V1, -1))
197     Вызывает Triplets.push_back(MatrixTripletT(V2, U1, 1))
198     Вызывает Triplets.push_back(MatrixTripletT(V1, U2, -1))
202 Вызывает OutAreaMatrix.resize(2 * NumVert, 2 * NumVert)
203 Вызывает OutAreaMatrix.setFromTriplets(Triplets.begin(), Triplets.end())
```

<a id="sym-638321"></a>

## FConformalMeshUVSolver::ConstructWeightedVectorAreaMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 207 · function

```
void FConformalMeshUVSolver::ConstructWeightedVectorAreaMatrix(FSparseMatrixD & OutAreaMatrix,double & OutMaxTriArea,const double InSmallTriangleArea)
```

AST · строки 207–274

```
211 Объявляет — const int32 NumVert = VtxLinearization.NumVerts();
213 Объявляет — std::vector<MatrixTripletT> Triplets;
215 Объявляет — const int32 NumTripletEntries = 4*3*Mesh.TriangleCount();
216 Вызывает Triplets.reserve(NumTripletEntries)
220 Объявляет — TArray<double> TriAreasArray;
221 Вызывает TriAreasArray.SetNum(Mesh.MaxTriangleID())
222 Записывает в OutMaxTriArea значение -1
223 Перебор — for (const int32 TriId : Mesh.TriangleIndicesItr())
225   Объявляет — const double TriArea = Mesh.GetTriArea(TriId);
226   Записывает в OutMaxTriArea значение FMathd::Max(OutMaxTriArea, TriArea)
227   Записывает в TriAreasArray[TriId] значение TriArea
230 Перебор — for (const int32 TriId : Mesh.TriangleIndicesItr())
232   Объявляет — const FIndex3i TriVert = Mesh.GetTriangle(TriId);
234   Объявляет — double TriArea = TriAreasArray[TriId];
236   Если (TriArea < InSmallTriangleArea)
238     Записывает в TriArea значение InSmallTriangleArea
244   Обновляет TriArea операцией /= с OutMaxTriArea
246   Объявляет — const double Value = 1.0/TriArea;
249   Цикл — for (int32 VertIndex = 0; VertIndex < 3; ++VertIndex)
254     Объявляет — const int32 EdgeVertex1 = TriVert[(VertIndex + 1) % 3];
255     Объявляет — const int32 EdgeVertex2 = TriVert[VertIndex];
257     Объявляет — const int32 U1 = VtxLinearization.GetIndex(EdgeVertex1);
258     Объявляет — const int32 V1 = U1 + NumVert;
260     Объявляет — const int32 U2 = VtxLinearization.GetIndex(EdgeVertex2);
261     Объявляет — const int32 V2 = U2 + NumVert;
263     Вызывает Triplets.push_back(MatrixTripletT(U1, V2, Value))
264     Вызывает Triplets.push_back(MatrixTripletT(V1, U2, -Value))
267     Вызывает Triplets.push_back(MatrixTripletT(V2, U1, Value))
268     Вызывает Triplets.push_back(MatrixTripletT(U2, V1, -Value))
272 Вызывает OutAreaMatrix.resize(2 * NumVert, 2 * NumVert)
273 Вызывает OutAreaMatrix.setFromTriplets(Triplets.begin(), Triplets.end())
```

<a id="sym-638322"></a>

## FConformalMeshUVSolver::ConstructConformalEnergyMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 277 · function

```
void FConformalMeshUVSolver::ConstructConformalEnergyMatrix(FSparseMatrixD & OutConfromalEnergy,const bool bInAreaWeighted,const double InSmallTriangleArea,FSparseMatrixD * OutCotangentMatrix,FSparseMatrixD * OutAreaMatrix)
```

AST · строки 277–319

```
283 Объявляет — using namespace UE::MeshDeformation;
285 Объявляет — const int32 NumVerts = VtxLinearization.NumVerts();
288 Объявляет — FEigenDNCPSparseMatrixAssembler DNCPLaplacianAssembler(NumVerts);
290 Вызывает ConstructFullCotangentLaplacian<double>(Mesh, VtxLinearization, DNCPLaplacianAssembler, bInAreaWeighted ? ECotangentWeightMode::TriangleArea : ECotangentWeightMode::ClampedMagnitude, ECotangentAreaMode::NoArea)
296 Объявляет — FSparseMatrixD CotangentMatrixLocal;
297 Объявляет — FSparseMatrixD* CotangentMatrix = OutCotangentMatrix == nullptr ? &CotangentMatrixLocal : OutCotangentMatrix;
298 Вызывает DNCPLaplacianAssembler.ExtractResult(*CotangentMatrix)
300 Объявляет — FSparseMatrixD AreaMatrixLocal;
301 Объявляет — FSparseMatrixD* AreaMatrix = OutAreaMatrix == nullptr ? &AreaMatrixLocal : OutAreaMatrix;
306 Если (bInAreaWeighted)
308   Объявляет — double MaxTriArea;
309   Вызывает ConstructWeightedVectorAreaMatrix(*AreaMatrix, MaxTriArea, InSmallTriangleArea)
311   Записывает в OutConfromalEnergy значение -MaxTriArea*(*CotangentMatrix) - *AreaMatrix
313 Иначе
315   Вызывает ConstructVectorAreaMatrix(*AreaMatrix)
317   Записывает в OutConfromalEnergy значение -1*(*CotangentMatrix) - *AreaMatrix
```

<a id="sym-638323"></a>

## FLeastSquaresConformalMeshUVSolver::ConstructSystemMatrices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 326 · function

```
void FLeastSquaresConformalMeshUVSolver::ConstructSystemMatrices(FSparseMatrixD & OutSystemMatrix)
```

AST · строки 326–350

```
328 Объявляет — const int32 NumVerts = VtxLinearization.NumVerts();
330 Вызывает ConstructConformalEnergyMatrix(OutSystemMatrix)
336 Перебор — for (const TPair<int32, FUVConstraint>& ElemPair : ConstraintMap)
338   Объявляет — const int32 RowIdx = ElemPair.Value.ConstraintIndex;
341   Обновляет OutSystemMatrix.row(RowIdx) операцией *= с 0
342   Обновляет OutSystemMatrix.row(RowIdx + NumVerts) операцией *= с 0
345   Записывает в OutSystemMatrix.coeffRef(RowIdx, RowIdx) значение 1.0
346   Записывает в OutSystemMatrix.coeffRef(RowIdx + NumVerts, RowIdx + NumVerts) значение 1.0
349 Вызывает OutSystemMatrix.makeCompressed()
```

<a id="sym-638324"></a>

## FLeastSquaresConformalMeshUVSolver::SolveParameterization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 352 · function

```
bool FLeastSquaresConformalMeshUVSolver::SolveParameterization(const FSparseMatrixD & InSystemMatrix,const EMatrixSolverType InSolverType,FColumnVectorD & OutSolution)
```

AST · строки 352–383

```
356 Объявляет — const int32 NumVerts = VtxLinearization.NumVerts();
359 Объявляет — TUniquePtr<IMatrixSolverBase> MatrixSolver = ConstructMatrixSolver(InSolverType);
360 Вызывает MatrixSolver->SetUp(InSystemMatrix, false)
361 Если (MatrixSolver->bSucceeded() == false)
363   Возвращает false
367 Объявляет — FColumnVectorD RHSVector(2 * NumVerts);
368 Вызывает RHSVector.setZero()
369 Перебор — for (const TPair<int32, FUVConstraint>& ElemPair : ConstraintMap)
371   Объявляет — const int32 RowIdx = ElemPair.Value.ConstraintIndex;
373   Записывает в RHSVector(RowIdx) значение ElemPair.Value.Position.X
374   Записывает в RHSVector(RowIdx + NumVerts) значение ElemPair.Value.Position.Y
378 Вызывает OutSolution.resize(2 * NumVerts, 1)
379 Вызывает MatrixSolver->Solve(RHSVector, OutSolution)
380 Объявляет — const bool bSuccess = MatrixSolver->bSucceeded();
382 Возвращает bSuccess
```

<a id="sym-638325"></a>

## FLeastSquaresConformalMeshUVSolver::SolveUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 386 · function

```
bool FLeastSquaresConformalMeshUVSolver::SolveUVs(const FDynamicMesh3 * InMeshPtr,TArray<FVector2d> & OutUVBuffer)
```

AST · строки 386–429

```
389 Вызывает checkSlow(InMeshPtr->IsSameAs(Mesh, FDynamicMesh3::FSameAsOptions()))
392 Объявляет — FSparseMatrixD SystemMatrix;
393 Вызывает ConstructSystemMatrices(SystemMatrix)
396 Объявляет — FColumnVectorD Solution;
397 Объявляет — bool bSolveOK = SolveParameterization(SystemMatrix, EMatrixSolverType::LU, Solution);
399 Если (ensure(bSolveOK) == false)
403   Записывает в bSolveOK значение SolveParameterization(SystemMatrix, EMatrixSolverType::QR, Solution)
406 Вызывает OutUVBuffer.SetNum(Mesh.MaxVertexID())
407 Если (ensure(bSolveOK))
410   Объявляет — const int32 NumVerts = VtxLinearization.NumVerts();
411   Цикл — for (int32 Idx = 0; Idx < VtxLinearization.NumVerts(); ++Idx)
413     Объявляет — const int32 VertexID = VtxLinearization.GetId(Idx);
414     Записывает в OutUVBuffer[VertexID] значение FVector2d(Solution(Idx), Solution(Idx + NumVerts))
417 Иначе
421   Цикл — for (int32 Idx = 0; Idx < VtxLinearization.NumVerts(); ++Idx)
423     Объявляет — const int32 VertexID = VtxLinearization.GetId(Idx);
424     Записывает в OutUVBuffer[VertexID] значение FVector2d::Zero()
428 Возвращает bSolveOK
```

<a id="sym-638326"></a>

## FSpectralConformalMeshUVSolver::ConstructSystemMatrices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 436 · function

```
void FSpectralConformalMeshUVSolver::ConstructSystemMatrices(FSparseMatrixD & OutConformalEnergy,FSparseMatrixD & OutMatrixB,FSparseMatrixD & OutMatrixE)
```

AST · строки 436–484

```
440 Объявляет — using namespace UE::MeshDeformation;
442 Объявляет — const int32 NumVerts = VtxLinearization.NumVerts();
446 Объявляет — const double SmallTriangleArea = UE::MeshDeformation::CotanTriangleData::SmallTriangleArea;
447 Вызывает ConstructConformalEnergyMatrix(OutConformalEnergy, bPreserveIrregularity, SmallTriangleArea)
448 Вызывает OutConformalEnergy.makeCompressed()
451 Объявляет — const int32 NumBndrVerts = ConstraintMap.Num();
452 Объявляет — std::vector<MatrixTripletT> TripletsB;
453 Вызывает TripletsB.reserve(2*NumBndrVerts)
455 Перебор — for (const TPair<int32, FUVConstraint>& ElemPair : ConstraintMap)
457   Объявляет — const int32 RowIdx = ElemPair.Value.ConstraintIndex;
458   Вызывает checkSlow(RowIdx < NumVerts)
460   Вызывает TripletsB.push_back(MatrixTripletT(RowIdx, RowIdx, 1.0))
461   Вызывает TripletsB.push_back(MatrixTripletT(RowIdx + NumVerts, RowIdx + NumVerts, 1.0))
464 Записывает в OutMatrixB значение FSparseMatrixD(2*NumVerts, 2*NumVerts)
465 Вызывает OutMatrixB.setFromTriplets(TripletsB.begin(), TripletsB.end())
466 Вызывает OutMatrixB.makeCompressed()
469 Объявляет — std::vector<MatrixTripletT> TripletsE;
470 Вызывает TripletsE.reserve(2*NumBndrVerts)
472 Объявляет — const ScalarT SqrtBndrNum = 1.0/FMath::Sqrt(static_cast<ScalarT>(NumBndrVerts));
473 Перебор — for (const TPair<int32, FUVConstraint>& ElemPair : ConstraintMap)
475   Объявляет — const int32 RowIdx = ElemPair.Value.ConstraintIndex;
477   Вызывает TripletsE.push_back(MatrixTripletT(RowIdx, 0, SqrtBndrNum))
478   Вызывает TripletsE.push_back(MatrixTripletT(RowIdx + NumVerts, 1, SqrtBndrNum))
481 Записывает в OutMatrixE значение FSparseMatrixD(2*NumVerts, 2)
482 Вызывает OutMatrixE.setFromTriplets(TripletsE.begin(), TripletsE.end())
483 Вызывает OutMatrixE.makeCompressed()
```

<a id="sym-638327"></a>

## FSpectralConformalMeshUVSolver::SolveParameterization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 487 · function

```
bool FSpectralConformalMeshUVSolver::SolveParameterization(const FSparseMatrixD & InSystemMatrix,const FSparseMatrixD & InMatrixB,const FSparseMatrixD & InMatrixE,FColumnVectorD & OutSolution)
```

AST с фрагментами · строки 487–565

```
492 Объявляет — static constexpr FSparseMatrixD::Scalar Eps = 1e-8;
493 Объявляет — FSparseMatrixD IdentityMat(InSystemMatrix.rows(), InSystemMatrix.cols());
494 Вызывает IdentityMat.setIdentity()
497 Объявляет — FSparseMatrixD SystemMatrixPSD = InSystemMatrix + Eps * IdentityMat;
501 Объявляет — FPowerMethod::MatrixOperator OpMatrixB;
502 Записывает в OpMatrixB.Product значение [&InMatrixB, &InMatrixE](const FPowerMethod::RealVectorType& InVector, FPowerMethod::RealVectorType& OutVector) { FPowerMethod::RealVectorType EEVector = (InMatrixE.transpose() * InVector).eval(); OutVector = InMatrixB * InVector - InMatrixE * EEVector; }
510 Объявляет — FPowerMethod::Parameters Parms;
511 Записывает в Parms.Tolerance значение 1e-10
514 Если (InitialUVs.IsSet() && ensure(InitialUVs.GetValue().Num() == Mesh.MaxVertexID()))
516   Объявляет — const int32 NumVerts = VtxLinearization.NumVerts();
518   Объявляет — FPowerMethod::RealVectorType InitialSolution;
519   Вызывает InitialSolution.resize(2*NumVerts)
521   Цикл — for (int32 Idx = 0; Idx < NumVerts; ++Idx)
523     Объявляет — const int32 VertexID = VtxLinearization.GetId(Idx);
524     Записывает в InitialSolution(Idx) значение InitialUVs.GetValue()[VertexID].X
525     Записывает в InitialSolution(Idx + NumVerts) значение InitialUVs.GetValue()[VertexID].Y
527   Записывает в Parms.InitialSolution значение InitialSolution
529 Иначе
529   Если (RandomStream.IsSet())
531     Объявляет — const int32 NumVerts = VtxLinearization.NumVerts();
532     Объявляет — FPowerMethod::RealVectorType InitialSolution;
533     Вызывает RandomDenseMatrix(InitialSolution, 2*NumVerts, 1, RandomStream.GetValue())
534     Записывает в Parms.InitialSolution значение InitialSolution
537 Объявляет — FPowerMethod::ScalarType EigenValue;
538 Объявляет — FPowerMethod::RealVectorType EigenVector;
539 Объявляет — TUniquePtr<FPowerMethod> PMSolverPtr = MakeUnique<FSparsePowerMethod>(SystemMatrixPSD, FSparsePowerMethod::FMatrixHints(true), Parms);
542 Записывает в PMSolverPtr->OpMatrixB значение OpMatrixB
544 Объявляет — FPowerMethod::ESolveStatus SolveStatus = PMSolverPtr->Solve(EigenValue, OutSolution);
546 Если (ensure(SolveStatus == FPowerMethod::ESolveStatus::Success || SolveStatus == FPowerMethod::ESolveStatus::NotConverged))
550   Если (SolveStatus == FPowerMethod::ESolveStatus::NotConverged)
552     Вызывает checkSlow(false)
553     Вызывает UE_LOG(LogTemp, Error, TEXT("Spectral Conformal UV Solver failed to converge. Resulting parametarization \
										 might be invalid. You alternatively can try the default Conformal solve instead."))
557   Возвращает true
559 Иначе
561   Вызывает UE_LOGF(LogTemp, Error, "Spectral Conformal UV Solver failed.")
563   Возвращает false
```

<a id="sym-638328"></a>

## FSpectralConformalMeshUVSolver::SolveParameterization::__anon30af99590402

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 504 · function

```
FSpectralConformalMeshUVSolver::SolveParameterization::__anon30af99590402(const FPowerMethod::RealVectorType& InVector, FPowerMethod::RealVectorType& OutVector)
```

Лямбда AST · строки 504–507

```
502 Захват лямбды — [&InMatrixB, &InMatrixE]
505 Объявляет — FPowerMethod::RealVectorType EEVector = (InMatrixE.transpose() * InVector).eval();
506 Записывает в OutVector значение InMatrixB * InVector - InMatrixE * EEVector
```

<a id="sym-638329"></a>

## FSpectralConformalMeshUVSolver::SolveUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 568 · function

```
bool FSpectralConformalMeshUVSolver::SolveUVs(const FDynamicMesh3 * InMeshPtr,TArray<FVector2d> & OutUVBuffer)
```

AST · строки 568–601

```
571 Вызывает checkSlow(InMeshPtr->IsSameAs(Mesh, FDynamicMesh3::FSameAsOptions()))
573 Объявляет — FSparseMatrixD SystemMatrix, MatrixB, MatrixE;
574 Вызывает ConstructSystemMatrices(SystemMatrix, MatrixB, MatrixE)
576 Объявляет — FColumnVectorD Solution;
577 Объявляет — const bool bSolveOK = SolveParameterization(SystemMatrix, MatrixB, MatrixE, Solution);
579 Вызывает OutUVBuffer.SetNum(Mesh.MaxVertexID())
580 Если (ensure(bSolveOK))
582   Объявляет — const int32 NumVerts = VtxLinearization.NumVerts();
583   Цикл — for (int32 Idx = 0; Idx < VtxLinearization.NumVerts(); ++Idx)
585     Объявляет — const int32 VertexID = VtxLinearization.GetId(Idx);
586     Записывает в OutUVBuffer[VertexID] значение FVector2d(Solution(Idx), Solution(Idx + NumVerts))
589 Иначе
593   Цикл — for (int32 Idx = 0; Idx < VtxLinearization.NumVerts(); ++Idx)
595     Объявляет — const int32 VertexID = VtxLinearization.GetId(Idx);
596     Записывает в OutUVBuffer[VertexID] значение FVector2d::Zero()
600 Возвращает bSolveOK
600 Операция — ;
```

<a id="sym-638330"></a>

## FSpectralConformalMeshUVSolver::SetInitialSolution

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 603 · function

```
void FSpectralConformalMeshUVSolver::SetInitialSolution(const TArray<FVector2d> & InInitialUVs)
```

AST · строки 603–607

```
605 Вызывает RandomStream.Reset()
606 Записывает в InitialUVs значение InInitialUVs
```

<a id="sym-638331"></a>

## FSpectralConformalMeshUVSolver::SetInitialSolution

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.cpp, строка 609 · function

```
void FSpectralConformalMeshUVSolver::SetInitialSolution(const FRandomStream & InRandomStream)
```

AST · строки 609–613

```
611 Вызывает InitialUVs.Reset()
612 Записывает в RandomStream значение InRandomStream
```

<a id="sym-638332"></a>

## UE::Geometry::FConstrainedMeshUVSolver::FConstrainedMeshUVSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 30 · prototype

```
UE_API UE::Geometry::FConstrainedMeshUVSolver::FConstrainedMeshUVSolver(const FDynamicMesh3 & DynamicMesh)
```

[Разбор связанной реализации](symbols-0639.md#sym-638314)

<a id="sym-638333"></a>

## UE::Geometry::FConstrainedMeshUVSolver::~FConstrainedMeshUVSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 32 · prototype

```
UE::Geometry::FConstrainedMeshUVSolver::~FConstrainedMeshUVSolver()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638334"></a>

## UE::Geometry::FConstrainedMeshUVSolver::AddConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 35 · prototype

```
UE_API void UE::Geometry::FConstrainedMeshUVSolver::AddConstraint(const int32 VtxId,const double Weight,const FVector2d & Pos,const bool bPostFix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638315)

Комментарий исходника

```
Add constraint associated with given vertex id.
```

<a id="sym-638335"></a>

## UE::Geometry::FConstrainedMeshUVSolver::UpdateConstraintPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 38 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshUVSolver::UpdateConstraintPosition(const int32 VtxId,const FVector2d & Position,const bool bPostFix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638316)

Комментарий исходника

```
Update the position of an existing constraint. Bool return if a corresponding constraint weight exists.
```

<a id="sym-638336"></a>

## UE::Geometry::FConstrainedMeshUVSolver::UpdateConstraintWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 41 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshUVSolver::UpdateConstraintWeight(const int32 VtxId,const double Weight)
```

[Разбор связанной реализации](symbols-0639.md#sym-638317)

Комментарий исходника

```
The underlying solver will have to refactor the matrix if this is done. Bool return if a corresponding constraint position exists.
```

<a id="sym-638337"></a>

## UE::Geometry::FConstrainedMeshUVSolver::ClearConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 44 · prototype

```
UE_API void UE::Geometry::FConstrainedMeshUVSolver::ClearConstraints()
```

[Разбор связанной реализации](symbols-0639.md#sym-638319)

Комментарий исходника

```
Clear all constraints associated with this uv solver.
```

<a id="sym-638338"></a>

## UE::Geometry::FConstrainedMeshUVSolver::IsConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 47 · prototype

```
UE_API bool UE::Geometry::FConstrainedMeshUVSolver::IsConstrained(const int32 VtxId) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638318)

Комментарий исходника

```
Test if for constraint associated with given vertex id.
```

<a id="sym-638339"></a>

## UE::Geometry::FConformalMeshUVSolver::FConformalMeshUVSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 74 · function

```
UE::Geometry::FConformalMeshUVSolver::FConformalMeshUVSolver(const FDynamicMesh3 & InMesh)
```

AST · строки 74–78

```
75 Инициализирует — : FConstrainedMeshUVSolver(InMesh)
77 Пустое тело функции.
```

<a id="sym-638340"></a>

## UE::Geometry::FConformalMeshUVSolver::~FConformalMeshUVSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 80 · prototype

```
UE::Geometry::FConformalMeshUVSolver::~FConformalMeshUVSolver()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638341"></a>

## UE::Geometry::FConformalMeshUVSolver::ConstructConformalEnergyMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 95 · prototype

```
UE_API void UE::Geometry::FConformalMeshUVSolver::ConstructConformalEnergyMatrix(FSparseMatrixD & OutConfromalEnergy,const bool bInAreaWeighted=false,const double InSmallTriangleArea=SMALL_NUMBER,FSparseMatrixD * OutCotangentMatrix=nullptr,FSparseMatrixD * OutAreaMatrix=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638322)

Комментарий исходника

```
Construct the 2Vx2V (V is the number of vertices) conformal energy matrix C = L - A, which is equal to the 
difference between the (possibly area-weighted) cotangent Laplacian (L) and the vector area matrices (A). 

@param OutConfromalEnergy 	Conformal energy matrix.
@param bInAreaWeighted  		Should the entries of the cotangent Laplacian and the vector area matrices be  
								weighted by the areas of the triangles, they are computed on.
@param InSmallTriangleArea   The "floor" for the triangle area. Triangles with areas below this value are  
						   	    considered to be triangles with SmallTriangleArea area. Optional and only used
								if bAreaWeighted == true.
@param OutCotangentMatrix 	(optional) If not nullptr, then store the cotangent Laplacian matrix.
@param OutAreaMatrix 		(optional) If not nullptr, then store the vector area matrix.
```

<a id="sym-638342"></a>

## UE::Geometry::FConformalMeshUVSolver::ConstructVectorAreaMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 117 · prototype

```
UE_API void UE::Geometry::FConformalMeshUVSolver::ConstructVectorAreaMatrix(FSparseMatrixD & OutAreaMatrix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638320)

Комментарий исходника

```
Construct the 2Vx2V (V is the number of vertices) symmetric vector area matrix A. Given the vector X = [u;v] of 
the stacked UV coordinates, we can compute the signed 2D area of the parameterization using the quadratic form 
(1/4)*X'*A*X.

The area is computed using only the coordinates of the boundary vertices as the contributions from internal edges 
cancel out. Given a border edge ij:
A_{Ui,Vj} =  1, where Ui is the u index (into X) of vert_i and Vj is the v index of vert_j.
A_{Vi,Uj} = -1, where Vi is the v index of vert_i and Uj is the u index of vert_j.

To ensure the symmetry of A, we additionally set A_{Vj,Ui} = 1 and A_{Uj,Vi} = -1 since the area matrix A 
will be used as a quadratic coefficients matrix.

@param OutAreaMatrix The signed vector area matrix.
```

<a id="sym-638343"></a>

## UE::Geometry::FConformalMeshUVSolver::ConstructWeightedVectorAreaMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 138 · prototype

```
UE_API void UE::Geometry::FConformalMeshUVSolver::ConstructWeightedVectorAreaMatrix(FSparseMatrixD & OutAreaMatrix,double & OutMaxArea,const double InSmallTriangleArea=SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0639.md#sym-638321)

Комментарий исходника

```
Construct the 2Vx2V (V is the number of vertices) symmetric weighted area matrix A. This is similar to 
ConstructVectorAreaMatrix() method but the matrix coefficients are now scaled by the areas of the triangle on
which they are computed. This formulation is used to enforce insensitivity to sampling irregularity of the meshes.

Because of area scaling, we no longer can only use border edges, but all the directed edges will need to be 
considered. Given the directed edge ij of a triangle t:
A_{Ui,Vj} = 1/Area(t), where Ui is the u index (into X) of vert_i and Vj is the v index of vert_j.
A_{Vi,Uj} = -1/Area(t), where Vi is the v index of vert_i and Uj is the u index of vert_j.

To ensure the symmetry of A, we additionally set A_{Vj,Ui} = 1/Area(t) and A_{Uj,Vi} = -1/Area(t) since the area 
matrix A will be used as a quadratic coefficients matrix.
 
@param OutAreaMatrix  	   The signed weighted vector area matrix.
@param OutMaxArea		   The maximum area among all mesh triangles
@param InSmallTriangleArea  The "floor" for the triangle area. Triangles with areas below this value are  
						   	   considered to be triangles with SmallTriangleArea area.
```

<a id="sym-638344"></a>

## UE::Geometry::FLeastSquaresConformalMeshUVSolver::FLeastSquaresConformalMeshUVSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 155 · function

```
UE::Geometry::FLeastSquaresConformalMeshUVSolver::FLeastSquaresConformalMeshUVSolver(const FDynamicMesh3 & InMesh)
```

AST · строки 155–159

```
156 Инициализирует — : FConformalMeshUVSolver(InMesh)
158 Пустое тело функции.
```

<a id="sym-638345"></a>

## UE::Geometry::FLeastSquaresConformalMeshUVSolver::~FLeastSquaresConformalMeshUVSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 161 · prototype

```
UE::Geometry::FLeastSquaresConformalMeshUVSolver::~FLeastSquaresConformalMeshUVSolver()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638346"></a>

## UE::Geometry::FLeastSquaresConformalMeshUVSolver::SolveUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 163 · prototype

```
UE_API bool UE::Geometry::FLeastSquaresConformalMeshUVSolver::SolveUVs(const FDynamicMesh3 * InMesh,TArray<FVector2d> & OutUVBuffer)
```

[Разбор связанной реализации](symbols-0639.md#sym-638325)

<a id="sym-638347"></a>

## UE::Geometry::FLeastSquaresConformalMeshUVSolver::ConstructSystemMatrices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 172 · prototype

```
UE_API void UE::Geometry::FLeastSquaresConformalMeshUVSolver::ConstructSystemMatrices(FSparseMatrixD & OutSystemMatrix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638323)

Комментарий исходника

```
Create the "left-hand side" system matrix used in our linear solve. The matrix is equal to the conformal energy 
matrix (created with ConstructConformalEnergyMatrix()) but with the rows corresponding to the constraints 
(defined by ConstraintMap) to only have one non-zero value along the diagonal (set to one).
```

<a id="sym-638348"></a>

## UE::Geometry::FLeastSquaresConformalMeshUVSolver::SolveParameterization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 185 · prototype

```
UE_API bool UE::Geometry::FLeastSquaresConformalMeshUVSolver::SolveParameterization(const FSparseMatrixD & InSystemMatrix,const EMatrixSolverType InMatrixSolverType,FColumnVectorD & OutSolution)
```

[Разбор связанной реализации](symbols-0639.md#sym-638324)

Комментарий исходника

```
Solve the natural/free-boundary conformal parameterization problem defined by the given system matrix
(likely generated by ConstructSystemMatrices() above) using the specified linear solver.

Requires that FixedIndices/Positions pairs define at least two constraint points for the solution to be 
well-defined. Assumes that these rows are also constrained in the System Matrix.

@param OutSolution Array of UV coordinates if parameterization succeeded. Empty if the solve failed.

@return true if the solve succeded, false otherwise.
```

<a id="sym-638349"></a>

## UE::Geometry::FSpectralConformalMeshUVSolver::FSpectralConformalMeshUVSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 199 · function

```
UE::Geometry::FSpectralConformalMeshUVSolver::FSpectralConformalMeshUVSolver(const FDynamicMesh3 & InMesh,const bool bInPreserveIrregularity=false)
```

AST · строки 199–203

```
200 Инициализирует — : FConformalMeshUVSolver(InMesh), bPreserveIrregularity(bInPreserveIrregularity)
202 Пустое тело функции.
```

<a id="sym-638350"></a>

## UE::Geometry::FSpectralConformalMeshUVSolver::~FSpectralConformalMeshUVSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 205 · prototype

```
UE::Geometry::FSpectralConformalMeshUVSolver::~FSpectralConformalMeshUVSolver()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638351"></a>

## UE::Geometry::FSpectralConformalMeshUVSolver::SolveUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 207 · prototype

```
UE_API bool UE::Geometry::FSpectralConformalMeshUVSolver::SolveUVs(const FDynamicMesh3 * InMesh,TArray<FVector2d> & OutUVBuffer)
```

[Разбор связанной реализации](symbols-0639.md#sym-638329)

<a id="sym-638352"></a>

## UE::Geometry::FSpectralConformalMeshUVSolver::SetInitialSolution

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 228 · prototype

```
UE_API void UE::Geometry::FSpectralConformalMeshUVSolver::SetInitialSolution(const TArray<FVector2d> & InInitialUVs)
```

[Разбор связанной реализации](symbols-0639.md#sym-638330)

Комментарий исходника

```
Spectral conformal solver uses an iterative method to compute the final UVs. As most iterative methods 
it requires the initial guess of the solution. By default, we randomly set UV values between [-1, 1] and 
then converge to the correct solution. 
 
However, the solution is rotation invariant and it can be different given different initial guesses. Hence, 
to help make this method more deterministic, you can manually specify the initial per-vertex UVs. 
Same initial values will always produce the same solution.

@param InInitialUVs vector of UV coordinates for every vertex in the mesh.

@note resets RandomStream optional variable to avoid confusion as to which one to use.
```

<a id="sym-638353"></a>

## UE::Geometry::FSpectralConformalMeshUVSolver::SetInitialSolution

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 236 · prototype

```
UE_API void UE::Geometry::FSpectralConformalMeshUVSolver::SetInitialSolution(const FRandomStream & InRandomStream)
```

[Разбор связанной реализации](symbols-0639.md#sym-638331)

Комментарий исходника

```
@param InRandomStream  The stream will be used to sample random values for the initial UV solution. 
					      You can set the desired seed value in the stream.

@note resets InitialUVs optional variable to avoid confusion as to which one to use.
```

<a id="sym-638354"></a>

## UE::Geometry::FSpectralConformalMeshUVSolver::ConstructSystemMatrices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 250 · prototype

```
UE_API void UE::Geometry::FSpectralConformalMeshUVSolver::ConstructSystemMatrices(FSparseMatrixD & OutConformalEnergy,FSparseMatrixD & OutMatrixB,FSparseMatrixD & OutMatrixE)
```

[Разбор связанной реализации](symbols-0639.md#sym-638326)

Комментарий исходника

```
Construct the matrices needed for solving the general eigenvalue problem.

@param OutConformalEnergy Conformal energy matrix (created using ConstructConformalEnergyMatrix() method).
@param OutMatrixB 		 2V×2V diagonal matrix with 1 at each diagonal element corresponding to the boundary  
						 vertices (not including any of the internal boundaries) and 0 everywhere else.
@param OutMatrixE 		 2V×2V matrix such that E(i,1) (resp., E(i,2)) is 1/sqrt(V_b) for each u-coordinate 
					 		 (resp.,v-coordinate) of the boundary vertices (not including any of the internal 
							 boundaries) and 0 otherwise. V_b is the number of the boundary vertices.
```

<a id="sym-638355"></a>

## UE::Geometry::FSpectralConformalMeshUVSolver::SolveParameterization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/MeshUVSolver.h, строка 258 · prototype

```
UE_API bool UE::Geometry::FSpectralConformalMeshUVSolver::SolveParameterization(const FSparseMatrixD & InConformalEnergy,const FSparseMatrixD & InMatrixB,const FSparseMatrixD & InMatrixE,FColumnVectorD & OutSolution)
```

[Разбор связанной реализации](symbols-0639.md#sym-638327)

Комментарий исходника

```
Solve the general eigenvalue problem to compute the UV mapping using the matrices computed in 
ConstructSystemMatrices().
```

<a id="sym-638356"></a>

## FPowerMethod::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.cpp, строка 9 · function

```
FPowerMethod::ESolveStatus FPowerMethod::Solve(ScalarType & OutEigenValue,RealVectorType & OutEigenVector,bool bComputeLargest)
```

AST · строки 9–76

```
11 Если (VerifyUserParameters(bComputeLargest) == false)
13   Возвращает ESolveStatus::InvalidParameters
17 Если (this->SetupSolver(bComputeLargest) == false)
19   Возвращает ESolveStatus::NumericalIssue
23 Если (Parms.InitialSolution.IsSet())
25   Записывает в OutEigenVector значение Parms.InitialSolution.GetValue()
27 Иначе
29   Объявляет — const int32 Rows = OpMatrixA.Rows();
30   Объявляет — FRandomStream Stream;
31   Вызывает Stream.GenerateNewSeed()
32   Вызывает RandomDenseMatrix(OutEigenVector, Rows, 1, Stream)
35 Объявляет — bool bConverged = false;
36 Цикл — for (IterationNum = 0; IterationNum < Parms.MaxIterations; ++IterationNum)
39   Если (this->Iteration(OutEigenVector, bComputeLargest) == false)
41     Возвращает ESolveStatus::NumericalIssue
45   Объявляет — ScalarType SquaredMagnitude = OutEigenVector.squaredNorm();
46   Если (FMath::IsFinite(SquaredMagnitude) == false || FMath::IsNearlyZero(SquaredMagnitude))
48     Возвращает ESolveStatus::NumericalIssue
52   Вызывает this->Normalize(OutEigenVector)
55   Записывает в OutEigenValue значение this->RayleighQuotient(OutEigenVector)
56   Если (FMath::IsFinite(OutEigenValue) == false)
58     Возвращает ESolveStatus::NumericalIssue
61   Если (this->Converged(OutEigenValue, OutEigenVector))
63     Записывает в bConverged значение true
64     Выходит из ближайшего цикла или switch — break;
68 Если (bConverged)
70   Возвращает ESolveStatus::Success
72 Иначе
74   Возвращает ESolveStatus::NotConverged
```

<a id="sym-638357"></a>

## FPowerMethod::Converged

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.cpp, строка 78 · function

```
bool FPowerMethod::Converged(ScalarType Lambda,const RealVectorType & EVector)
```

AST · строки 78–97

```
80 Объявляет — RealVectorType AEVector;
81 Вызывает OpMatrixA.Product(EVector, AEVector)
83 Если (IsGeneralProblem())
85   Объявляет — RealVectorType BEVector;
86   Вызывает OpMatrixB.GetValue().Product(EVector, BEVector)
88   Записывает в IterationTol значение (AEVector- Lambda * BEVector).array().abs().maxCoeff()
90 Иначе
92   Записывает в IterationTol значение (AEVector - Lambda * EVector).array().abs().maxCoeff()
95 Вызывает checkSlow(FMath::IsFinite(IterationTol))
96 Возвращает IterationTol < Parms.Tolerance
```

<a id="sym-638358"></a>

## FPowerMethod::RayleighQuotient

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.cpp, строка 99 · function

```
FPowerMethod::ScalarType FPowerMethod::RayleighQuotient(const RealVectorType & EVector) const
```

AST · строки 99–123

```
101 Объявляет — ScalarType Divisor;
102 Если (IsGeneralProblem())
104   Объявляет — RealVectorType BEVector;
105   Вызывает OpMatrixB.GetValue().Product(EVector, BEVector)
106   Записывает в Divisor значение EVector.dot(BEVector)
108 Иначе
110   Записывает в Divisor значение EVector.dot(EVector)
113 Если (FMath::IsNearlyZero(Divisor))
115   Вызывает checkSlow(false)
116   Записывает в Divisor значение 1.0
119 Объявляет — RealVectorType AEVector;
120 Вызывает OpMatrixA.Product(EVector, AEVector)
122 Возвращает EVector.dot(AEVector)/Divisor
```

<a id="sym-638359"></a>

## FPowerMethod::SetupSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.cpp, строка 125 · function

```
bool FPowerMethod::SetupSolver(bool bComputeLargest)
```

AST · строки 125–142

```
127 Записывает в Solver значение nullptr
129 Если (bComputeLargest && IsGeneralProblem())
131   Записывает в Solver значение OpMatrixB.GetValue().Factorize()
132   Возвращает Solver != nullptr
135 Если (bComputeLargest == false)
137   Записывает в Solver значение OpMatrixA.Factorize()
138   Возвращает Solver != nullptr
141 Возвращает true
```

<a id="sym-638360"></a>

## FPowerMethod::Iteration

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.cpp, строка 144 · function

```
bool FPowerMethod::Iteration(RealVectorType & EVector,bool bComputeLargest)
```

AST · строки 144–189

```
146 Если (IsGeneralProblem())
148   Если (bComputeLargest)
150     Вызывает OpMatrixA.Product(EVector, EVector)
152   Иначе
154     Вызывает OpMatrixB.GetValue().Product(EVector, EVector)
158   Объявляет — RealVectorType EVectorSolve;
159   Вызывает Solver->Solve(EVector, EVectorSolve)
160   Если (Solver->bSucceeded() == false)
162     Возвращает false
165   Записывает в EVector значение EVectorSolve
167 Иначе
169   Если (bComputeLargest)
172     Вызывает OpMatrixA.Product(EVector, EVector)
174   Иначе
177     Объявляет — RealVectorType EVectorSolve;
178     Вызывает Solver->Solve(EVector, EVectorSolve)
179     Если (Solver->bSucceeded() == false)
181       Возвращает false
184     Записывает в EVector значение EVectorSolve
188 Возвращает true
```

<a id="sym-638361"></a>

## FPowerMethod::VerifyUserParameters

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.cpp, строка 191 · function

```
bool FPowerMethod::VerifyUserParameters(bool bComputeLargest) const
```

AST · строки 191–225

```
193 Если (OpMatrixA.Product == nullptr || OpMatrixA.Rows == nullptr)
195   Возвращает false
198 Если (IsGeneralProblem())
200   Если (OpMatrixB.GetValue().Product == nullptr || (bComputeLargest && OpMatrixB.GetValue().Factorize == nullptr))
202     Возвращает false
205 Иначе
207   Если (bComputeLargest == false && OpMatrixA.Factorize == nullptr)
209     Возвращает false
213 Если (Parms.MaxIterations <= 1 || Parms.Tolerance < 0)
215   Возвращает false
219 Если (Parms.InitialSolution.IsSet() && Parms.InitialSolution.GetValue().rows() != OpMatrixA.Rows())
221   Возвращает false
224 Возвращает true
```

<a id="sym-638362"></a>

## FSparsePowerMethod::CreateSparseMatrixOperator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.cpp, строка 227 · function

```
void FSparsePowerMethod::CreateSparseMatrixOperator(const FSparseMatrixD & InMatrix,const FMatrixHints & InMatrixHints,MatrixOperator & OutMatrixOp)
```

AST · строки 227–258

```
231 Вызывает checkSlow(InMatrix.rows() <= MAX_int32)
233 Объявляет — EMatrixSolverType MatrixSolverType = InMatrixHints.bIsPSD ? EMatrixSolverType::FastestPSD : EMatrixSolverType::LU;
234 Объявляет — bool bIsSymmetric = InMatrixHints.bIsSymmetric || InMatrixHints.bIsPSD;
236 Записывает в OutMatrixOp.Product значение [&InMatrix](const RealVectorType& InVector, RealVectorType& OutVector) { OutVector = InMatrix * InVector; }
241 Записывает в OutMatrixOp.Factorize значение [&InMatrix, MatrixSolverType, bIsSymmetric]() { TUniquePtr<IMatrixSolverBase> Solver = ConstructMatrixSolver(MatrixSolverType); Solver->SetUp(InMatrix, bIsSymmetric); if (Solver->bSucceeded() == false) { Solver = nullptr; } return Solver; }
254 Записывает в OutMatrixOp.Rows значение [&InMatrix]() { return (int32)InMatrix.rows(); }
```

<a id="sym-638363"></a>

## FSparsePowerMethod::CreateSparseMatrixOperator::__anon705f1d8f0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.cpp, строка 237 · function

```
FSparsePowerMethod::CreateSparseMatrixOperator::__anon705f1d8f0102(const RealVectorType& InVector, RealVectorType& OutVector)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [&InMatrix]
238 Записывает в OutVector значение InMatrix * InVector
```

<a id="sym-638364"></a>

## FSparsePowerMethod::CreateSparseMatrixOperator::__anon705f1d8f0202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.cpp, строка 242 · function

```
FSparsePowerMethod::CreateSparseMatrixOperator::__anon705f1d8f0202()
```

Лямбда AST · строки 242–252

```
241 Захват лямбды — [&InMatrix, MatrixSolverType, bIsSymmetric]
243 Объявляет — TUniquePtr<IMatrixSolverBase> Solver = ConstructMatrixSolver(MatrixSolverType);
244 Вызывает Solver->SetUp(InMatrix, bIsSymmetric)
246 Если (Solver->bSucceeded() == false)
248   Записывает в Solver значение nullptr
251 Возвращает Solver
```

<a id="sym-638365"></a>

## FSparsePowerMethod::CreateSparseMatrixOperator::__anon705f1d8f0302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.cpp, строка 255 · function

```
FSparsePowerMethod::CreateSparseMatrixOperator::__anon705f1d8f0302()
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — [&InMatrix]
256 Возвращает (int32)InMatrix.rows()
```

<a id="sym-638366"></a>

## UE::Geometry::FPowerMethod::FPowerMethod

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 73 · function

```
UE::Geometry::FPowerMethod::FPowerMethod(const Parameters & InParms)
```

AST · строки 73–77

```
74 Инициализирует — : Parms(InParms)
76 Пустое тело функции.
```

<a id="sym-638367"></a>

## UE::Geometry::FPowerMethod::FPowerMethod

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 79 · function

```
UE::Geometry::FPowerMethod::FPowerMethod(const MatrixOperator & InMatrixA,const Parameters & InParms)
```

AST · строки 79–83

```
80 Инициализирует — : OpMatrixA(InMatrixA), Parms(InParms)
82 Пустое тело функции.
```

<a id="sym-638368"></a>

## UE::Geometry::FPowerMethod::FPowerMethod

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 85 · function

```
UE::Geometry::FPowerMethod::FPowerMethod(const MatrixOperator & InMatrixA,const MatrixOperator & InMatrixB,const Parameters & InParms)
```

AST · строки 85–89

```
86 Инициализирует — : OpMatrixA(InMatrixA), OpMatrixB(InMatrixB), Parms(InParms)
88 Пустое тело функции.
```

<a id="sym-638369"></a>

## UE::Geometry::FPowerMethod::~FPowerMethod

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 91 · prototype

```
UE::Geometry::FPowerMethod::~FPowerMethod()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638370"></a>

## UE::Geometry::FPowerMethod::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 100 · prototype

```
UE_API ESolveStatus UE::Geometry::FPowerMethod::Solve(ScalarType & OutEigenValue,RealVectorType & OutEigenVector,bool bComputeLargest=false)
```

[Разбор связанной реализации](symbols-0639.md#sym-638356)

Комментарий исходника

```
Compute the eigen pair corresponding to the largest (smallest) eigenvalue.

@param OutEigenValue Computed largest (smallest) eigenvalue.
@param OutEigenVector Computed eigenvector corresponding to the largest (smallest) eigen value.
@param bComputeLargest If true (false) will compute the eigen pair corresponding to the largest (smallest) eigenvalue.
```

<a id="sym-638371"></a>

## UE::Geometry::FPowerMethod::GetConvergedTolerance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 103 · function

```
ScalarType UE::Geometry::FPowerMethod::GetConvergedTolerance()
```

AST · строки 103–106

```
105 Возвращает IterationTol
```

<a id="sym-638372"></a>

## UE::Geometry::FPowerMethod::GetConvergedIterations

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 109 · function

```
int32 UE::Geometry::FPowerMethod::GetConvergedIterations()
```

AST · строки 109–112

```
111 Возвращает IterationNum
```

<a id="sym-638373"></a>

## UE::Geometry::FPowerMethod::Converged

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 116 · prototype

```
UE_API bool UE::Geometry::FPowerMethod::Converged(ScalarType Lambda,const RealVectorType & EVector)
```

[Разбор связанной реализации](symbols-0639.md#sym-638357)

Комментарий исходника

```
Checks if we reached the convergence condition ||A*x - lambda*B*x||_Inf < Tolerance
```

<a id="sym-638374"></a>

## UE::Geometry::FPowerMethod::RayleighQuotient

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 119 · prototype

```
UE_API ScalarType UE::Geometry::FPowerMethod::RayleighQuotient(const RealVectorType & NormalizedEVector) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638358)

Комментарий исходника

```
Compute the eigenvalue corresponding to the given eigenvector using the Rayleigh Quotient: lambda = x'*A*x/x'*B*x
```

<a id="sym-638375"></a>

## UE::Geometry::FPowerMethod::Normalize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 122 · function

```
void UE::Geometry::FPowerMethod::Normalize(RealVectorType & EVector) const
```

Передаёт управление EVector.normalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает EVector.normalize()
```

<a id="sym-638376"></a>

## UE::Geometry::FPowerMethod::Iteration

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 128 · prototype

```
UE_API bool UE::Geometry::FPowerMethod::Iteration(RealVectorType & EVector,bool bComputeLargest)
```

[Разбор связанной реализации](symbols-0639.md#sym-638360)

Комментарий исходника

```
Single power iteration that computes the next approximation for the eigenvector.
```

<a id="sym-638377"></a>

## UE::Geometry::FPowerMethod::SetupSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 134 · prototype

```
UE_API bool UE::Geometry::FPowerMethod::SetupSolver(bool bComputeLargest)
```

[Разбор связанной реализации](symbols-0639.md#sym-638359)

Комментарий исходника

```
In some cases we need to solve a linear system on every iteration. This method is called outside of the loop 
to pre-factorize any matrices used in the solve.
```

<a id="sym-638378"></a>

## UE::Geometry::FPowerMethod::VerifyUserParameters

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 137 · prototype

```
UE_API bool UE::Geometry::FPowerMethod::VerifyUserParameters(bool bComputeLargest) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638361)

Комментарий исходника

```
Check that the input user parameters are valid and matrix operators are set
```

<a id="sym-638379"></a>

## UE::Geometry::FPowerMethod::IsGeneralProblem

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 140 · function

```
bool UE::Geometry::FPowerMethod::IsGeneralProblem() const
```

Возвращает результат OpMatrixB.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает OpMatrixB.IsSet()
```

<a id="sym-638380"></a>

## UE::Geometry::FSparsePowerMethod::FMatrixHints::FMatrixHints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 192 · function

```
UE::Geometry::FSparsePowerMethod::FMatrixHints::FMatrixHints()
```

AST · строки 192–193

```
193 Пустое тело функции.
```

<a id="sym-638381"></a>

## UE::Geometry::FSparsePowerMethod::FMatrixHints::FMatrixHints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 195 · function

```
UE::Geometry::FSparsePowerMethod::FMatrixHints::FMatrixHints(bool bSetAll)
```

AST · строки 195–198

```
196 Инициализирует — : bIsSymmetric(bSetAll), bIsPSD(bSetAll)
198 Пустое тело функции.
```

<a id="sym-638382"></a>

## UE::Geometry::FSparsePowerMethod::FMatrixHints::FMatrixHints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 200 · function

```
UE::Geometry::FSparsePowerMethod::FMatrixHints::FMatrixHints(bool bIsSymmetric,bool bIsPSD)
```

AST · строки 200–203

```
201 Инициализирует — : bIsSymmetric(bIsSymmetric), bIsPSD(bIsPSD)
203 Пустое тело функции.
```

<a id="sym-638383"></a>

## UE::Geometry::FSparsePowerMethod::FSparsePowerMethod

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 209 · function

```
UE::Geometry::FSparsePowerMethod::FSparsePowerMethod(const FSparseMatrixD & InMatrixA,const FMatrixHints & InHintsA=FMatrixHints (),const Parameters & InParms=Parameters ())
```

AST · строки 209–216

```
212 Инициализирует — : FPowerMethod(InParms)
215 Вызывает CreateSparseMatrixOperator(InMatrixA, InHintsA, OpMatrixA)
```

<a id="sym-638384"></a>

## UE::Geometry::FSparsePowerMethod::FSparsePowerMethod

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 218 · function

```
UE::Geometry::FSparsePowerMethod::FSparsePowerMethod(const FSparseMatrixD & InMatrixA,const FSparseMatrixD & InMatrixB,const FMatrixHints & InHintsA=FMatrixHints (),const FMatrixHints & InHintsB=FMatrixHints (),const Parameters & InParms=Parameters ())
```

AST · строки 218–230

```
223 Инициализирует — : FPowerMethod(InParms)
226 Вызывает CreateSparseMatrixOperator(InMatrixA, InHintsA, OpMatrixA)
228 Записывает в OpMatrixB значение MatrixOperator()
229 Вызывает CreateSparseMatrixOperator(InMatrixB, InHintsB, OpMatrixB.GetValue())
```

<a id="sym-638385"></a>

## UE::Geometry::FSparsePowerMethod::~FSparsePowerMethod

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 232 · prototype

```
UE::Geometry::FSparsePowerMethod::~FSparsePowerMethod()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638386"></a>

## UE::Geometry::FSparsePowerMethod::CreateSparseMatrixOperator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/PowerMethodSolver.h, строка 240 · prototype

```
UE_API void UE::Geometry::FSparsePowerMethod::CreateSparseMatrixOperator(const FSparseMatrixD & InMatrix,const FMatrixHints & InHints,MatrixOperator & OutMatrixOp)
```

[Разбор связанной реализации](symbols-0639.md#sym-638362)

Комментарий исходника

```
Convenience method to set up the Product(), Factorize() and Rows() TFunctions for the MatrixOperator.

@note InMatrix is captured by reference by all TFunctions and hence we assume that the lifetime of the
referenced matrix extends past the use of the OutMatrixOp.
```

<a id="sym-638387"></a>

## FQuadraticProgramming::FQuadraticProgramming

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 10 · function

```
FQuadraticProgramming::FQuadraticProgramming(const FSparseMatrixD * InMatrixQ,const FColumnVectorD * InVectorF)
```

AST · строки 10–16

```
11 Инициализирует — : MatrixQ(InMatrixQ), VectorF(InVectorF)
15 Вызывает checkSlow(InMatrixQ)
```

<a id="sym-638388"></a>

## FQuadraticProgramming::SetEnableParallelization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 18 · function

```
void FQuadraticProgramming::SetEnableParallelization(const bool bEnable)
```

Выполняет присваивание bUseParallel из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в bUseParallel значение bEnable
```

<a id="sym-638389"></a>

## FQuadraticProgramming::SetFixedConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 23 · function

```
bool FQuadraticProgramming::SetFixedConstraints(const TArray<int> * InFixedRowIndices,const FSparseMatrixD * InFixedValues)
```

AST · строки 23–39

```
25 Если (InFixedRowIndices && InFixedValues && InFixedRowIndices->Num() == InFixedValues->rows())
27   Если (InFixedRowIndices->Num() <= MatrixQ->rows() && InFixedValues->rows() <= MatrixQ->rows())
29     Записывает в FixedRowIndices значение InFixedRowIndices
30     Записывает в FixedValuesSparse значение InFixedValues
31     Записывает в FixedValuesDense значение nullptr
32     Записывает в bFixedConstraintsSet значение true
34     Возвращает true
38 Возвращает false
```

<a id="sym-638390"></a>

## FQuadraticProgramming::SetFixedConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 41 · function

```
bool FQuadraticProgramming::SetFixedConstraints(const TArray<int> * InFixedRowIndices,const FDenseMatrixD * InFixedValues)
```

AST · строки 41–57

```
43 Если (InFixedRowIndices && InFixedValues && InFixedRowIndices->Num() == InFixedValues->rows())
45   Если (InFixedRowIndices->Num() <= MatrixQ->rows() && InFixedValues->rows() <= MatrixQ->rows())
47     Записывает в FixedRowIndices значение InFixedRowIndices
48     Записывает в FixedValuesDense значение InFixedValues
49     Записывает в FixedValuesSparse значение nullptr
50     Записывает в bFixedConstraintsSet значение true
52     Возвращает true
56 Возвращает false
```

<a id="sym-638391"></a>

## FQuadraticProgramming::PreFactorize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 59 · function

```
bool FQuadraticProgramming::PreFactorize()
```

AST · строки 59–134

```
64 Если (bFixedConstraintsSet)
93   Объявляет — const int32 NumParameters = static_cast<int32>(MatrixQ->rows());
94   Объявляет — const int32 NumFixed = FixedRowIndices->Num();
95   Объявляет — const int32 NumVariables = NumParameters - NumFixed;
99   Объявляет — TBitArray<FDefaultBitArrayAllocator> IsParameterVariable(true, NumParameters);
100   Перебор — for (const int FixedRowIdx : *FixedRowIndices)
102     Записывает в IsParameterVariable[FixedRowIdx] значение false
106   Вызывает VariableRowIndices.SetNumUninitialized(NumVariables)
107   Цикл — for (int ParameterRowIdx = 0, VariableRowIdx = 0; ParameterRowIdx < NumParameters; ++ParameterRowIdx)
109     Если (IsParameterVariable[ParameterRowIdx])
111       Записывает в VariableRowIndices[VariableRowIdx++] значение ParameterRowIdx
116   Объявляет — FSparseMatrixD VariablesQ;
117   Вызывает SliceSparseMatrix(*MatrixQ, VariableRowIndices, VariableRowIndices, VariablesQ)
120   Объявляет — const EMatrixSolverType MatrixSolverType = EMatrixSolverType::FastestPSD;
121   Объявляет — const bool bIsSymmetric = true;
122   Записывает в Solver значение ConstructMatrixSolver(MatrixSolverType)
123   Вызывает Solver->SetUp(VariablesQ, bIsSymmetric)
124   Если (!ensure(Solver->bSucceeded()))
126     Записывает в Solver значение nullptr
127     Возвращает false
130   Возвращает true
133 Возвращает false
```

<a id="sym-638392"></a>

## FQuadraticProgramming::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 136 · function

```
bool FQuadraticProgramming::Solve(FDenseMatrixD & Solution,const bool bVariablesOnly)
```

AST · строки 136–256

```
138 Объявляет — FDateTime StartTime = FDateTime::UtcNow();
139 Если (bFixedConstraintsSet)
141   Если (!ensureMsgf(Solver, TEXT("Solver was not setup. Call the SetUp() method first.")))
143     Возвращает false
146   Если (!ensureMsgf((FixedValuesSparse == nullptr && FixedValuesDense != nullptr) || (FixedValuesSparse != nullptr && FixedValuesDense == nullptr), TEXT("Either the fixed constraints were not setup or both sparse and dense constraints are setup.")))
150     Возвращает false
153   Объявляет — const int32 FixedValuesCols = FixedValuesSparse ? (int32)FixedValuesSparse->cols() : (int32)FixedValuesDense->cols();
156   Объявляет — FSparseMatrixD VariablesFixedQ;
157   Вызывает SliceSparseMatrix(*MatrixQ, VariableRowIndices, *FixedRowIndices, VariablesFixedQ)
160   Объявляет — FDenseMatrixD VariablesF;
161   Если (VectorF)
163     Вызывает SliceDenseMatrix(*VectorF, VariableRowIndices, VariablesF)
167   Объявляет — const FDenseMatrixD::Index SolutionRows = bVariablesOnly ? static_cast<FDenseMatrixD::Index>(VariableRowIndices.Num()) : MatrixQ->rows();
168   Вызывает Solution.resize(SolutionRows, FixedValuesCols)
169   Вызывает Solution.setZero()
173   Объявляет — TArray<int32> NonZeroFixedValuesCols;
174   Если (FixedValuesSparse)
176     Цикл — for (int32 ColdIdx = 0; ColdIdx < FixedValuesSparse->outerSize(); ++ColdIdx)
178       Если (!VectorF && FixedValuesSparse->innerVector(ColdIdx).nonZeros() > 0)
180         Вызывает NonZeroFixedValuesCols.Add(ColdIdx)
186   Объявляет — TArray<bool> SolveSucceeded;
187   Вызывает SolveSucceeded.Init(true, static_cast<int32>(Solution.cols()))
188   Объявляет — const int32 NumIterations = FixedValuesSparse ? NonZeroFixedValuesCols.Num() : FixedValuesCols;
189   Вызывает ParallelFor(NumIterations, [&](int32 IterIdx) { const int32 ColIdx = FixedValuesSparse ? NonZeroFixedValuesCols[IterIdx] : IterIdx; FColumnVectorD FixedVector; if (FixedValuesSparse) { FixedVector = FixedValuesSparse->col(ColIdx); } else { FixedVector = FixedValuesDense->col(ColIdx); } // The -(f_v + Q_vf * x_f) vector. If the linear coefficients were not specified, skip f_v. FColumnVectorD VectorB; if (VectorF) { VectorB = -1 * (VariablesF + VariablesFixedQ * FixedVector); } else { VectorB = -1 * VariablesFixedQ * FixedVector; } FColumnVectorD VariablesVector; Solver->Solve(VectorB, VariablesVector); if (ensure(Solver->bSucceeded())) { if (bVariablesOnly) { // Copy over only the variable values to the solution matrix Solution.col(ColIdx) = VariablesVector; } else { // Copy over the fixed and variable values to the solution matrix for (int RowIdx = 0; RowIdx < FixedRowIndices->Num(); ++RowIdx) { Solution((*FixedRowIndices)[RowIdx], ColIdx) = FixedVector(RowIdx); } for (int RowIdx = 0; RowIdx < VariableRowIndices.Num(); ++RowIdx) { Solution(VariableRowIndices[RowIdx], ColIdx) = VariablesVector(RowIdx); } } } else { SolveSucceeded[ColIdx] = false; } }, bUseParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
244   Перебор — for (const bool bSuccess : SolveSucceeded)
246     Если (!bSuccess)
248       Возвращает false
253 Записывает в SolveTimeElapsedInSec значение (FDateTime::UtcNow() - StartTime).GetTotalSeconds()
255 Возвращает true
```

<a id="sym-638393"></a>

## FQuadraticProgramming::Solve::__anon6b98d4a70102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 190 · function

```
FQuadraticProgramming::Solve::__anon6b98d4a70102(int32 IterIdx)
```

Лямбда AST · строки 190–241

```
189 Захват лямбды — [&]
191 Объявляет — const int32 ColIdx = FixedValuesSparse ? NonZeroFixedValuesCols[IterIdx] : IterIdx;
192 Объявляет — FColumnVectorD FixedVector;
193 Если (FixedValuesSparse)
195   Записывает в FixedVector значение FixedValuesSparse->col(ColIdx)
197 Иначе
199   Записывает в FixedVector значение FixedValuesDense->col(ColIdx)
204 Объявляет — FColumnVectorD VectorB;
205 Если (VectorF)
207   Записывает в VectorB значение -1 * (VariablesF + VariablesFixedQ * FixedVector)
209 Иначе
211   Записывает в VectorB значение -1 * VariablesFixedQ * FixedVector
214 Объявляет — FColumnVectorD VariablesVector;
215 Вызывает Solver->Solve(VectorB, VariablesVector)
216 Если (ensure(Solver->bSucceeded()))
218   Если (bVariablesOnly)
221     Записывает в Solution.col(ColIdx) значение VariablesVector
223   Иначе
226     Цикл — for (int RowIdx = 0; RowIdx < FixedRowIndices->Num(); ++RowIdx)
228       Записывает в Solution((*FixedRowIndices)[RowIdx], ColIdx) значение FixedVector(RowIdx)
231     Цикл — for (int RowIdx = 0; RowIdx < VariableRowIndices.Num(); ++RowIdx)
233       Записывает в Solution(VariableRowIndices[RowIdx], ColIdx) значение VariablesVector(RowIdx)
237 Иначе
239   Записывает в SolveSucceeded[ColIdx] значение false
```

<a id="sym-638394"></a>

## FQuadraticProgramming::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 258 · function

```
bool FQuadraticProgramming::Solve(FSparseMatrixD & Solution,const bool bVariablesOnly,const double Tolerance)
```

AST · строки 258–286

```
263 Объявляет — FDenseMatrixD SolutionDense;
264 Если (!Solve(SolutionDense, bVariablesOnly))
266   Возвращает false
269 Объявляет — std::vector<Eigen::Triplet<FSparseMatrixD::Scalar>> Triplets;
270 Цикл — for (int32 ColIdx = 0; ColIdx < SolutionDense.cols(); ++ColIdx)
272   Цикл — for (int32 RowIdx = 0; RowIdx < SolutionDense.rows(); ++RowIdx)
274     Объявляет — FDenseMatrixD::Scalar Value = SolutionDense(RowIdx, ColIdx);
275     Если (FMath::Abs<FDenseMatrixD::Scalar>(Value) > (FDenseMatrixD::Scalar)Tolerance)
277       Вызывает Triplets.emplace_back(RowIdx, ColIdx, Value)
282 Вызывает Solution.resize(SolutionDense.rows(), SolutionDense.cols())
283 Вызывает Solution.setFromTriplets(Triplets.begin(), Triplets.end())
285 Возвращает true
```

<a id="sym-638395"></a>

## FQuadraticProgramming::SolveWithFixedConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 293 · function

```
bool FQuadraticProgramming::SolveWithFixedConstraints(const FSparseMatrixD & MatrixQ,const FColumnVectorD * VectorF,const TArray<int> & FixedRowIndices,const FSparseMatrixD & FixedValues,FDenseMatrixD & Solution,const bool bVariablesOnly,TArray<int> * VariableRowIndices)
```

AST · строки 293–314

```
301 Объявляет — FQuadraticProgramming QP(&MatrixQ, VectorF);
302 Если (!QP.SetFixedConstraints(&FixedRowIndices, &FixedValues))
304   Возвращает false
307 Если (!QP.PreFactorize())
309   Возвращает false
312 Записывает в *VariableRowIndices значение QP.GetVariableRowIndices()
313 Возвращает QP.Solve(Solution, bVariablesOnly)
```

<a id="sym-638396"></a>

## FQuadraticProgramming::SolveWithFixedConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 316 · function

```
bool FQuadraticProgramming::SolveWithFixedConstraints(const FSparseMatrixD & MatrixQ,const FColumnVectorD * VectorF,const TArray<int> & FixedRowIndices,const FSparseMatrixD & FixedValues,FSparseMatrixD & Solution,const bool bVariablesOnly,const double Tolerance,TArray<int> * VariableRowIndices)
```

AST · строки 316–339

```
325 Объявляет — FQuadraticProgramming QP(&MatrixQ, VectorF);
326 Если (!QP.SetFixedConstraints(&FixedRowIndices, &FixedValues))
328   Возвращает false
331 Если (!QP.PreFactorize())
333   Возвращает false
336 Записывает в *VariableRowIndices значение QP.GetVariableRowIndices()
338 Возвращает QP.Solve(Solution, bVariablesOnly, Tolerance)
```

<a id="sym-638397"></a>

## FQuadraticProgramming::GetSolveTimeElapsedInSec

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 346 · function

```
double FQuadraticProgramming::GetSolveTimeElapsedInSec() const
```

AST · строки 346–349

```
348 Возвращает SolveTimeElapsedInSec
```

<a id="sym-638398"></a>

## FQuadraticProgramming::GetVariableRowIndices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.cpp, строка 351 · function

```
TArray<int> FQuadraticProgramming::GetVariableRowIndices() const
```

AST · строки 351–354

```
353 Возвращает VariableRowIndices
```

<a id="sym-638399"></a>

## UE::Geometry::FQuadraticProgramming::FQuadraticProgramming

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 70 · prototype

```
UE_API UE::Geometry::FQuadraticProgramming::FQuadraticProgramming(const FSparseMatrixD * InMatrixQ,const FColumnVectorD * InVectorF=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638387)

<a id="sym-638400"></a>

## UE::Geometry::FQuadraticProgramming::SetEnableParallelization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 73 · prototype

```
UE_API void UE::Geometry::FQuadraticProgramming::SetEnableParallelization(const bool bEnable)
```

[Разбор связанной реализации](symbols-0639.md#sym-638388)

Комментарий исходника

```
If true, will solve for each column x \in X in parallel. By default, parallelization is enabled.
```

<a id="sym-638401"></a>

## UE::Geometry::FQuadraticProgramming::SetFixedConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 76 · prototype

```
UE_API bool UE::Geometry::FQuadraticProgramming::SetFixedConstraints(const TArray<int> * InFixedRowIndices,const FSparseMatrixD * InFixedValues)
```

[Разбор связанной реализации](symbols-0639.md#sym-638389)

Комментарий исходника

```
Set the fixed constraints either via a sparse or a dense matrix. Calls are mutually exclusive.
```

<a id="sym-638402"></a>

## UE::Geometry::FQuadraticProgramming::SetFixedConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 77 · prototype

```
UE_API bool UE::Geometry::FQuadraticProgramming::SetFixedConstraints(const TArray<int> * InFixedRowIndices,const FDenseMatrixD * InFixedValues)
```

[Разбор связанной реализации](symbols-0639.md#sym-638390)

<a id="sym-638403"></a>

## UE::Geometry::FQuadraticProgramming::PreFactorize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 80 · prototype

```
UE_API bool UE::Geometry::FQuadraticProgramming::PreFactorize()
```

[Разбор связанной реализации](symbols-0639.md#sym-638391)

Комментарий исходника

```
Pre-factorizes the matrices and sets up the solver.
```

<a id="sym-638404"></a>

## UE::Geometry::FQuadraticProgramming::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 86 · prototype

```
UE_API bool UE::Geometry::FQuadraticProgramming::Solve(FDenseMatrixD & Solution,const bool bVariablesOnly=false)
```

[Разбор связанной реализации](symbols-0639.md#sym-638392)

Комментарий исходника

```
@param Solution The result of the solve as a dense matrix.
@param bVariablesOnly If true, the Solution matrix only contains the rows for non-fixed (variable) rows (set via SetFixedConstraints function).
```

<a id="sym-638405"></a>

## UE::Geometry::FQuadraticProgramming::Solve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 93 · prototype

```
UE_API bool UE::Geometry::FQuadraticProgramming::Solve(FSparseMatrixD & Solution,const bool bVariablesOnly=false,const double Tolerance=SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0639.md#sym-638394)

Комментарий исходника

```
@param Solution The result of the solve as a sparse matrix.
@param bVariablesOnly If true, the Solution matrix only contains the rows for non-fixed (variable) rows (set via SetFixedConstraints function).
@param Tolerance Convert dense solution to sparse by pruning any values with their absolute value below the Tolerance.
```

<a id="sym-638406"></a>

## UE::Geometry::FQuadraticProgramming::SolveWithFixedConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 100 · prototype

```
UE_API bool UE::Geometry::FQuadraticProgramming::SolveWithFixedConstraints(const FSparseMatrixD & MatrixQ,const FColumnVectorD * VectorF,const TArray<int> & FixedRowIndices,const FSparseMatrixD & FixedValues,FDenseMatrixD & Solution,const bool bVariablesOnly=false,TArray<int> * VariableRowIndices=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638395)

<a id="sym-638407"></a>

## UE::Geometry::FQuadraticProgramming::SolveWithFixedConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 101 · prototype

```
UE_API bool UE::Geometry::FQuadraticProgramming::SolveWithFixedConstraints(const FSparseMatrixD & MatrixQ,const FColumnVectorD * VectorF,const TArray<int> & FixedRowIndices,const FSparseMatrixD & FixedValues,FSparseMatrixD & Solution,const bool bVariablesOnly=false,const double Tolerance=SMALL_NUMBER,TArray<int> * VariableRowIndices=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638396)

<a id="sym-638408"></a>

## UE::Geometry::FQuadraticProgramming::GetSolveTimeElapsedInSec

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 109 · prototype

```
UE_API double UE::Geometry::FQuadraticProgramming::GetSolveTimeElapsedInSec() const
```

[Разбор связанной реализации](symbols-0639.md#sym-638397)

Комментарий исходника

```
How long did the last call to Solve() take in seconds.
```

<a id="sym-638409"></a>

## UE::Geometry::FQuadraticProgramming::GetVariableRowIndices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/QuadraticProgramming.h, строка 112 · prototype

```
UE_API TArray<int> UE::Geometry::FQuadraticProgramming::GetVariableRowIndices() const
```

[Разбор связанной реализации](symbols-0639.md#sym-638398)

Комментарий исходника

```
Array of row indices into MatrixQ representing variables (non-fixed).
```

<a id="sym-638410"></a>

## UE::Geometry::SliceSparseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.cpp, строка 10 · function

```
bool UE::Geometry::SliceSparseMatrix(const FSparseMatrixD & InMatrix,const TArray<int> & InRowsToSlice,const TArray<int> & InColsToSlice,FSparseMatrixD & OutSlicedMatrix)
```

AST · строки 10–108

```
15 Объявляет — const int32 NumRows = static_cast<int32>(InMatrix.rows());
16 Объявляет — const int32 NumCols = static_cast<int32>(InMatrix.cols());
17 Объявляет — const int32 NumNonZeros = static_cast<int32>(InMatrix.nonZeros());
18 Объявляет — const int32 NumRowsSliced = InRowsToSlice.Num();
19 Объявляет — const int32 NumColsSliced = InColsToSlice.Num();
21 Если (NumRowsSliced == 0 && NumColsSliced == 0)
24   Записывает в OutSlicedMatrix значение InMatrix
25   Возвращает true
28 Если (NumRows == 0 || NumCols == 0)
30   Возвращает true
33 Объявляет — bool bUseAllRows = false;
34 Если (NumRowsSliced == 0)
36   Записывает в bUseAllRows значение true
39 Объявляет — bool bUseAllCols = false;
40 Если (NumColsSliced == 0)
42   Записывает в bUseAllCols значение true
46 Объявляет — TMap<int, int> ToSlicedRowIndexMap;
47 Вызывает ToSlicedRowIndexMap.Reserve(NumRowsSliced)
49 Объявляет — TMap<int, int> ToSlicedColIndexMap;
50 Вызывает ToSlicedColIndexMap.Reserve(NumColsSliced)
52 Цикл — for (int Idx = 0; Idx < NumRowsSliced; ++Idx)
54   Объявляет — const int Row = InRowsToSlice[Idx];
55   Если (Row < 0 || Row >= NumRows)
57     Возвращает false
59   Вызывает ToSlicedRowIndexMap.Add(Row, Idx)
62 Цикл — for (int Idx = 0; Idx < NumColsSliced; ++Idx)
64   Объявляет — const int Col = InColsToSlice[Idx];
65   Если (Col < 0 || Col >= NumCols)
67     Возвращает false
69   Вызывает ToSlicedColIndexMap.Add(Col, Idx)
73 Объявляет — std::vector<Eigen::Triplet<FSparseMatrixD::Scalar>> Triplets;
74 Объявляет — const float NonZeroProbabilityPerEntry = static_cast<float>(NumNonZeros) / static_cast<float>(NumRows) / static_cast<float>(NumCols);
77 Объявляет — const float SlicedNumEntries = static_cast<float>(NumRowsSliced) * static_cast<float>(NumColsSliced);
78 Объявляет — const int SlicedNonZeroEstimate = static_cast<int>(NonZeroProbabilityPerEntry * SlicedNumEntries);
79 Если (!ensure(SlicedNonZeroEstimate >= 0))
81   Возвращает false
84 Вызывает Triplets.reserve(SlicedNonZeroEstimate)
87 Цикл — for (int OuterIdx = 0; OuterIdx < InMatrix.outerSize(); ++OuterIdx)
89   Цикл — for (typename FSparseMatrixD::InnerIterator It(InMatrix, OuterIdx); It; ++It)
91     Объявляет — const int Row = static_cast<int>(It.row());
92     Объявляет — const int Col = static_cast<int>(It.col());
93     Если ((bUseAllRows || ToSlicedRowIndexMap.Contains(Row)) && (bUseAllCols || ToSlicedColIndexMap.Contains(Col)))
96       Объявляет — const int SlicedRow = ToSlicedRowIndexMap[Row];
97       Объявляет — const int SlicedCol = ToSlicedColIndexMap[Col];
98       Вызывает checkSlow(SlicedRow < NumRowsSliced && SlicedCol < NumColsSliced)
99       Вызывает Triplets.emplace_back(SlicedRow, SlicedCol, It.value())
104 Вызывает OutSlicedMatrix.resize(NumRowsSliced, NumColsSliced)
105 Вызывает OutSlicedMatrix.setFromTriplets(Triplets.begin(), Triplets.end())
107 Возвращает true
```

<a id="sym-638411"></a>

## UE::Geometry::FEigenSparseMatrixAssembler::FEigenSparseMatrixAssembler

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.h, строка 72 · function

```
UE::Geometry::FEigenSparseMatrixAssembler::FEigenSparseMatrixAssembler(int32 RowsI,int32 ColsJ)
```

AST · строки 72–93

```
74 Записывает в Matrix значение MakeUnique<FSparseMatrixD>(RowsI, ColsJ)
76 Записывает в ReserveEntriesFunc значение [this](int32 NumElements) { EntryTriplets.reserve(NumElements); }
81 Записывает в AddEntryFunc значение [this](int32 i, int32 j, double Value) { EntryTriplets.push_back(MatrixTripletT(i, j, Value)); }
86 Записывает в AddEntriesFunc значение [this](const FTupleData* Data, int32 NumData) { const MatrixTripletT* MatrixTriplet = reinterpret_cast<const MatrixTripletT*>(Data); static_assert(sizeof(MatrixTripletT) == sizeof(FTupleData)); EntryTriplets.insert(EntryTriplets.end(), MatrixTriplet, MatrixTriplet + NumData); }
```

<a id="sym-638412"></a>

## UE::Geometry::FEigenSparseMatrixAssembler::FEigenSparseMatrixAssembler::__anonb4f25d6e0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.h, строка 77 · function

```
UE::Geometry::FEigenSparseMatrixAssembler::FEigenSparseMatrixAssembler::__anonb4f25d6e0102(int32 NumElements)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Вызывает EntryTriplets.reserve(NumElements)
```

<a id="sym-638413"></a>

## UE::Geometry::FEigenSparseMatrixAssembler::FEigenSparseMatrixAssembler::__anonb4f25d6e0202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.h, строка 82 · function

```
UE::Geometry::FEigenSparseMatrixAssembler::FEigenSparseMatrixAssembler::__anonb4f25d6e0202(int32 i, int32 j, double Value)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this]
83 Вызывает EntryTriplets.push_back(MatrixTripletT(i, j, Value))
```

<a id="sym-638414"></a>

## UE::Geometry::FEigenSparseMatrixAssembler::FEigenSparseMatrixAssembler::__anonb4f25d6e0302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.h, строка 87 · function

```
UE::Geometry::FEigenSparseMatrixAssembler::FEigenSparseMatrixAssembler::__anonb4f25d6e0302(const FTupleData* Data, int32 NumData)
```

Лямбда AST · строки 87–92

```
86 Захват лямбды — [this]
88 Объявляет — const MatrixTripletT* MatrixTriplet = reinterpret_cast<const MatrixTripletT*>(Data);
89 Операция — static_assert(sizeof(MatrixTripletT) == sizeof(FTupleData));
91 Вызывает EntryTriplets.insert(EntryTriplets.end(), MatrixTriplet, MatrixTriplet + NumData)
```

<a id="sym-638415"></a>

## UE::Geometry::FEigenSparseMatrixAssembler::ExtractResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.h, строка 95 · function

```
void UE::Geometry::FEigenSparseMatrixAssembler::ExtractResult(FSparseMatrixD & Result)
```

AST · строки 95–101

```
97 Вызывает Matrix->setFromTriplets(EntryTriplets.begin(), EntryTriplets.end())
98 Вызывает Matrix->makeCompressed()
100 Вызывает Result.swap(*Matrix)
```

<a id="sym-638416"></a>

## UE::Geometry::FSOAPositions::FSOAPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.h, строка 118 · function

```
UE::Geometry::FSOAPositions::FSOAPositions(int32 Size)
```

AST · строки 118–119

```
118 Инициализирует — : UE::Geometry::TVector3Arrays<double>(Size)
119 Пустое тело функции.
```

<a id="sym-638417"></a>

## UE::Geometry::FSOAPositions::FSOAPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.h, строка 121 · function

```
UE::Geometry::FSOAPositions::FSOAPositions()
```

AST · строки 121–122

```
122 Пустое тело функции.
```

<a id="sym-638418"></a>

## UE::Geometry::FSOAPositions::Array

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.h, строка 124 · function

```
VectorType UE::Geometry::FSOAPositions::Array(int32 i)
```

AST · строки 124–128

```
126 Объявляет — TArray<ScalarType>& Column = (i == 0) ? XVector : (i == 1) ? YVector : ZVector;
127 Возвращает (Column.Num() > 0) ? VectorType(&Column[0], Column.Num()) : VectorType(nullptr, 0)
```

<a id="sym-638419"></a>

## UE::Geometry::FSOAPositions::Array

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.h, строка 129 · function

```
ConstVectorType UE::Geometry::FSOAPositions::Array(int32 i) const
```

AST · строки 129–133

```
131 Объявляет — const TArray<ScalarType>& Column = (i == 0) ? XVector : (i == 1) ? YVector : ZVector;
132 Возвращает (Column.Num() > 0) ? ConstVectorType(&Column[0], Column.Num()) : ConstVectorType(nullptr, 0)
```

<a id="sym-638420"></a>

## UE::Geometry::SliceSparseMatrix

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/Internal/SparseMatrix.h, строка 147 · prototype

```
bool UE::Geometry::SliceSparseMatrix(const FSparseMatrixD & InMatrix,const TArray<int> & InRowsToSlice,const TArray<int> & InColsToSlice,FSparseMatrixD & OutSlicedMatrix)
```

[Разбор связанной реализации](symbols-0639.md#sym-638410)

Комментарий исходника

```
Slice the matrix such that OutSlicedMatrix = InMatrix[InRowsToSlice, InColsToSlice].

@param InMatrix The matrix we are slicing.
@param InRowsToSlice Rows slice mask. If empty all rows will be used. 
@param InColsToSlice Columns slice mask. If empty all columns will be used.
@param OutSlicedMatrix The sliced matrix.

@return true if slicing succeeds, false otherwise. Slicing can fail if one of the input parameters is invalid.
```

<a id="sym-638421"></a>

## LaplacianSchemeName

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshLaplacian.cpp, строка 7 · function

```
FString LaplacianSchemeName(const ELaplacianWeightScheme Scheme)
```

AST · строки 7–38

```
9 Объявляет — FString LaplacianName;
10 Выбор ветви — switch (Scheme)
12   Ветка ELaplacianWeightScheme::ClampedCotangent
13     Записывает в LaplacianName значение FString(TEXT("Clamped Cotangent Laplacian"))
14     Выходит из ближайшего цикла или switch — break;
15   Ветка ELaplacianWeightScheme::Cotangent
16     Записывает в LaplacianName значение FString(TEXT("Cotangent Laplacian"))
17     Выходит из ближайшего цикла или switch — break;
18   Ветка ELaplacianWeightScheme::Umbrella
19     Записывает в LaplacianName значение FString(TEXT("Umbrella Laplacian"))
20     Выходит из ближайшего цикла или switch — break;
21   Ветка ELaplacianWeightScheme::MeanValue
22     Записывает в LaplacianName значение FString(TEXT("MeanValue Laplacian"))
23     Выходит из ближайшего цикла или switch — break;
24   Ветка ELaplacianWeightScheme::Uniform
25     Записывает в LaplacianName значение FString(TEXT("Uniform Laplacian"))
26     Выходит из ближайшего цикла или switch — break;
27   Ветка ELaplacianWeightScheme::Valence
28     Записывает в LaplacianName значение FString(TEXT("Valence Laplacian"))
29     Выходит из ближайшего цикла или switch — break;
30   Ветка ELaplacianWeightScheme::IDTCotanget
31     Записывает в LaplacianName значение FString(TEXT("Intrinsic Delaunay Triangulation Contangent Laplacian"))
32     Выходит из ближайшего цикла или switch — break;
33   Ветка default
34     Вызывает check(0 && "Unknown Laplacian Weight Scheme Enum")
37 Возвращает LaplacianName
```

<a id="sym-638422"></a>

## bIsSymmetricLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshLaplacian.cpp, строка 43 · function

```
bool bIsSymmetricLaplacian(const ELaplacianWeightScheme Scheme)
```

AST · строки 43–73

```
45 Объявляет — bool bSymmetric = false;
46 Выбор ветви — switch (Scheme)
48   Ветка ELaplacianWeightScheme::ClampedCotangent
49     Записывает в bSymmetric значение false
50     Выходит из ближайшего цикла или switch — break;
51   Ветка ELaplacianWeightScheme::Cotangent
52     Записывает в bSymmetric значение false
53     Выходит из ближайшего цикла или switch — break;
54   Ветка ELaplacianWeightScheme::Umbrella
55     Записывает в bSymmetric значение false
56     Выходит из ближайшего цикла или switch — break;
57   Ветка ELaplacianWeightScheme::MeanValue
58     Записывает в bSymmetric значение false
59     Выходит из ближайшего цикла или switch — break;
60   Ветка ELaplacianWeightScheme::Uniform
61     Записывает в bSymmetric значение true
62     Выходит из ближайшего цикла или switch — break;
63   Ветка ELaplacianWeightScheme::Valence
64     Записывает в bSymmetric значение true
65     Выходит из ближайшего цикла или switch — break;
66   Ветка ELaplacianWeightScheme::IDTCotanget
67     Записывает в bSymmetric значение false
68     Выходит из ближайшего цикла или switch — break;
69   Ветка default
70     Вызывает check(0)
72 Возвращает bSymmetric
```

<a id="sym-638423"></a>

## UE::MeshDeformation::ConstructNaturalConformalParamSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshParameterizationSolvers.cpp, строка 7 · function

```
TUniquePtr<UE::Solvers::IConstrainedMeshUVSolver> UE::MeshDeformation::ConstructNaturalConformalParamSolver(const FDynamicMesh3 & DynamicMesh)
```

Границы Ctags · строки 7–11

```
9 Объявляет — TUniquePtr<UE::Solvers::IConstrainedMeshUVSolver> Solver(new FLeastSquaresConformalMeshUVSolver(DynamicMesh));
10 Возвращает Solver
```

<a id="sym-638424"></a>

## UE::MeshDeformation::ConstructSpectralConformalParamSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshParameterizationSolvers.cpp, строка 13 · function

```
TUniquePtr<UE::Solvers::IConstrainedMeshUVSolver> UE::MeshDeformation::ConstructSpectralConformalParamSolver(const FDynamicMesh3 & DynamicMesh,bool bPreserveIrregularity)
```

Границы Ctags · строки 13–17

```
15 Объявляет — TUniquePtr<UE::Solvers::IConstrainedMeshUVSolver> Solver(new FSpectralConformalMeshUVSolver(DynamicMesh, bPreserveIrregularity));
16 Возвращает Solver
```

<a id="sym-638425"></a>

## UE::MeshDeformation::ComputeSmoothing_BiHarmonic

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 11 · function

```
void UE::MeshDeformation::ComputeSmoothing_BiHarmonic(const ELaplacianWeightScheme WeightScheme,const FDynamicMesh3 & OriginalMesh,const double Speed,const double Intensity,const int32 NumIterations,TArray<FVector3d> & PositionArray,FProgressCancel * Progress)
```

Границы Ctags · строки 11–52

```
26 Ветка препроцессора — #ifndef EIGEN_MPL2_ONLY
27   Объявляет — const EMatrixSolverType MatrixSolverType = EMatrixSolverType::LTL;
28   Ветка препроцессора — #else
33     Объявляет — const EMatrixSolverType MatrixSolverType = (bIsSymmetricLaplacian(WeightScheme)) ? EMatrixSolverType::PCG : EMatrixSolverType::LU;
38 Ветка препроцессора — #ifdef TIME_LAPLACIAN_SMOOTHERS
39   Объявляет — FString DebugLogString = FString::Printf(TEXT("Biharmonic Smoothing of mesh with %d verts "), OriginalMesh.VertexCount()) + LaplacianSchemeName(WeightScheme) + MatrixSolverName(MatrixSolverType);
41   Объявляет — FScopedDurationTimeLogger Timer(DebugLogString);
44 Объявляет — const double TimeStep = Speed * FMath::Min(Intensity, 1.e6);
46 Объявляет — FBiHarmonicDiffusionMeshSmoother BiHarmonicDiffusionSmoother(OriginalMesh, WeightScheme, Progress);
48 Вызывает BiHarmonicDiffusionSmoother.Integrate_BackwardEuler(MatrixSolverType, NumIterations, TimeStep)
50 Вызывает BiHarmonicDiffusionSmoother.GetPositions(PositionArray)
```

<a id="sym-638426"></a>

## UE::MeshDeformation::ComputeSmoothing_ImplicitBiHarmonicPCG

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 54 · function

```
void UE::MeshDeformation::ComputeSmoothing_ImplicitBiHarmonicPCG(const ELaplacianWeightScheme WeightScheme,const FDynamicMesh3 & OriginalMesh,const double Speed,const double Weight,const int32 MaxIterations,TArray<FVector3d> & PositionArray)
```

Границы Ctags · строки 54–92

```
68 Ветка препроцессора — #ifdef TIME_LAPLACIAN_SMOOTHERS
69   Объявляет — FString DebugLogString = FString::Printf(TEXT("PCG Biharmonic Smoothing of mesh with %d verts "), OriginalMesh.VertexCount()) + LaplacianSchemeName(WeightScheme);
71   Объявляет — FScopedDurationTimeLogger Timer(DebugLogString);
73 Если (MaxIterations < 1)
73   Завершает вызов без значения
75 Объявляет — FCGBiHarmonicMeshSmoother Smoother(OriginalMesh, WeightScheme);
78 Объявляет — const bool bPostFix = false;
80 Перебор — for (int32 VertId : OriginalMesh.VertexIndicesItr())
82   Объявляет — FVector3d Pos = OriginalMesh.GetVertex(VertId);
84   Вызывает Smoother.AddConstraint(VertId, Weight, Pos, bPostFix)
87 Вызывает Smoother.SetMaxIterations(MaxIterations)
88 Вызывает Smoother.SetTolerance(1.e-4)
90 Объявляет — bool bSuccess = Smoother.ComputeSmoothedMeshPositions(PositionArray);
```

<a id="sym-638427"></a>

## UE::MeshDeformation::ComputeSmoothing_Diffusion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 94 · function

```
void UE::MeshDeformation::ComputeSmoothing_Diffusion(const ELaplacianWeightScheme WeightScheme,const FDynamicMesh3 & OriginalMesh,bool bForwardEuler,const double Speed,const double Intensity,const int32 IterationCount,TArray<FVector3d> & PositionArray,FProgressCancel * Progress)
```

Границы Ctags · строки 94–129

```
97 Ветка препроцессора — #ifndef EIGEN_MPL2_ONLY
98   Объявляет — const EMatrixSolverType MatrixSolverType = EMatrixSolverType::LTL;
99   Ветка препроцессора — #else
100     Объявляет — const EMatrixSolverType MatrixSolverType = EMatrixSolverType::LU;
105 Ветка препроцессора — #ifdef TIME_LAPLACIAN_SMOOTHERS
106   Объявляет — FString DebugLogString = FString::Printf(TEXT("Diffusion Smoothing of mesh with %d verts"), OriginalMesh.VertexCount());
107   Если (!bForwardEuler)
109     Обновляет DebugLogString операцией += с MatrixSolverName(MatrixSolverType)
112   Объявляет — FScopedDurationTimeLogger Timer(DebugLogString);
114 Если (IterationCount < 1)
114   Завершает вызов без значения
116 Объявляет — FLaplacianDiffusionMeshSmoother Smoother(OriginalMesh, WeightScheme, Progress);
118 Если (bForwardEuler)
120   Вызывает Smoother.Integrate_ForwardEuler(IterationCount, Speed)
122 Иначе
124   Объявляет — const double TimeStep = Speed * FMath::Min(Intensity, 1.e6);
125   Вызывает Smoother.Integrate_BackwardEuler(MatrixSolverType, IterationCount, TimeStep)
128 Вызывает Smoother.GetPositions(PositionArray)
```

<a id="sym-638428"></a>

## UE::MeshDeformation::ComputeSmoothing_Forward

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 132 · function

```
void UE::MeshDeformation::ComputeSmoothing_Forward(bool bUniformWeightScheme,bool bSmoothBoundary,const FDynamicMesh3 & OriginalMesh,TFunctionRef<double (int VID,bool bOnBoundary)> GetSmoothingAlpha,const int32 NumIterations,TArray<FVector3d> & PositionArray,FProgressCancel * Progress)
```

Границы Ctags · строки 132–221

```
135 Объявляет — int32 NV = OriginalMesh.MaxVertexID();
138 Объявляет — TArray<bool> IsBoundary;
139 Объявляет — TArray<int32> BoundaryVerts;
140 Вызывает IsBoundary.SetNum(NV)
141 Вызывает ParallelFor(NV, [&OriginalMesh, &IsBoundary](int32 VID) { IsBoundary[VID] = OriginalMesh.IsBoundaryVertex(VID) && OriginalMesh.IsReferencedVertex(VID); })
146 Цикл — for (int32 VID = 0; VID < NV; ++VID)
148   Если (IsBoundary[VID])
150     Вызывает BoundaryVerts.Add(VID)
154 Объявляет — TArray<FVector3d> SecondBuffer;
155 Вызывает SecondBuffer.SetNumUninitialized(NV)
157 Объявляет — TArray<FVector3d>* CurrentPositions = &PositionArray, *NextPositions = &SecondBuffer;
159 Цикл — for (int32 Iter = 0; Iter < NumIterations; ++Iter)
161   Если (Progress && Progress->Cancelled())
161     Завершает вызов без значения
164   Вызывает ParallelFor(NV, [bUniformWeightScheme, &OriginalMesh, &GetSmoothingAlpha, &IsBoundary, &CurrentPositions, &NextPositions](int32 VID) { if (OriginalMesh.IsReferencedVertex(VID) == false || IsBoundary[VID]) { (*NextPositions)[VID] = (*CurrentPositions)[VID]; return; } FVector3d Centroid; if (bUniformWeightScheme) { Centroid = FMeshWeights::UniformCentroid(OriginalMesh, VID, [&CurrentPositions](int32 NbrVID) { return (*CurrentPositions)[NbrVID]; }); } else { Centroid = FMeshWeights::CotanCentroidSafe(OriginalMesh, VID, [&CurrentPositions](int32 NbrVID) { return (*CurrentPositions)[NbrVID]; }, 1.0); // This code does not work because the mean curvature increases as things get smaller. Need to normalize it, // however that *also* doesn't really work because there is a maximum step size based on edge length, and as edges // collapse to nearly zero length, progress stops. Need to refine while smoothing. //FVector3d Uniform = FMeshWeights::UniformCentroid(*ResultMesh, vid, [&](int32 nbrvid) { return PositionBuffer[nbrvid]; }); //FVector3d MeanCurvNorm = UE::MeshCurvature::MeanCurvatureNormal(*ResultMesh, vid, [&](int32 nbrvid) { return PositionBuffer[nbrvid]; }); //Centroid = PositionBuffer[vid] - 0.5*MeanCurvNorm; //if (Centroid.DistanceSquared(PositionBuffer[vid]) > Uniform.DistanceSquared(PositionBuffer[vid])) //{ // Centroid = Uniform; //} } double UseAlpha = GetSmoothingAlpha(VID, false); (*NextPositions)[VID] = Lerp((*CurrentPositions)[VID], Centroid, UseAlpha); })
200   Если (bSmoothBoundary)
202     Вызывает ParallelFor(BoundaryVerts.Num(), [&OriginalMesh, &GetSmoothingAlpha, &CurrentPositions, &NextPositions, &IsBoundary, &BoundaryVerts](int32 BdryIdx) { int32 VID = BoundaryVerts[BdryIdx]; FVector3d Centroid = FMeshWeights::FilteredUniformCentroid(OriginalMesh, VID, [&CurrentPositions](int32 NbrVID) { return (*CurrentPositions)[NbrVID]; }, [&IsBoundary](int32 NbrVID) { return IsBoundary[NbrVID]; }); double UseAlpha = GetSmoothingAlpha(VID, true); (*NextPositions)[VID] = Lerp((*CurrentPositions)[VID], Centroid, UseAlpha); })
214   Вызывает Swap(CurrentPositions, NextPositions)
217 Если (CurrentPositions != &PositionArray)
219   Записывает в PositionArray значение MoveTemp(*CurrentPositions)
```

<a id="sym-638429"></a>

## UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 142 · function

```
UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0102(int32 VID)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [&OriginalMesh, &IsBoundary]
143 Записывает в IsBoundary[VID] значение OriginalMesh.IsBoundaryVertex(VID) && OriginalMesh.IsReferencedVertex(VID)
```

<a id="sym-638430"></a>

## UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 165 · function

```
UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0202(int32 VID)
```

Лямбда AST · строки 165–197

```
164 Захват лямбды — [bUniformWeightScheme, &OriginalMesh, &GetSmoothingAlpha, &IsBoundary, &CurrentPositions, &NextPositions]
166 Если (OriginalMesh.IsReferencedVertex(VID) == false || IsBoundary[VID])
168   Записывает в (*NextPositions)[VID] значение (*CurrentPositions)[VID]
169   Завершает вызов без значения
172 Объявляет — FVector3d Centroid;
173 Если (bUniformWeightScheme)
175   Записывает в Centroid значение FMeshWeights::UniformCentroid(OriginalMesh, VID, [&CurrentPositions](int32 NbrVID) { return (*CurrentPositions)[NbrVID]; })
177 Иначе
179   Записывает в Centroid значение FMeshWeights::CotanCentroidSafe(OriginalMesh, VID, [&CurrentPositions](int32 NbrVID) { return (*CurrentPositions)[NbrVID]; }, 1.0)
194 Объявляет — double UseAlpha = GetSmoothingAlpha(VID, false);
195 Записывает в (*NextPositions)[VID] значение Lerp((*CurrentPositions)[VID], Centroid, UseAlpha)
```

<a id="sym-638431"></a>

## UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0202::__anonc74aa7df0302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 175 · function

```
UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0202::__anonc74aa7df0302(int32 NbrVID)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [&CurrentPositions]
175 Возвращает (*CurrentPositions)[NbrVID]
```

<a id="sym-638432"></a>

## UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0202::__anonc74aa7df0402

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 179 · function

```
UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0202::__anonc74aa7df0402(int32 NbrVID)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [&CurrentPositions]
179 Возвращает (*CurrentPositions)[NbrVID]
```

<a id="sym-638433"></a>

## UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0502

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 204 · function

```
UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0502(int32 BdryIdx)
```

Лямбда AST · строки 204–211

```
203 Захват лямбды — [&OriginalMesh, &GetSmoothingAlpha, &CurrentPositions, &NextPositions, &IsBoundary, &BoundaryVerts]
205 Объявляет — int32 VID = BoundaryVerts[BdryIdx];
206 Объявляет — FVector3d Centroid = FMeshWeights::FilteredUniformCentroid(OriginalMesh, VID, [&CurrentPositions](int32 NbrVID) { return (*CurrentPositions)[NbrVID]; }, [&IsBoundary](int32 NbrVID) { return IsBoundary[NbrVID]; });
209 Объявляет — double UseAlpha = GetSmoothingAlpha(VID, true);
210 Записывает в (*NextPositions)[VID] значение Lerp((*CurrentPositions)[VID], Centroid, UseAlpha)
```

<a id="sym-638434"></a>

## UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0502::__anonc74aa7df0602

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 207 · function

```
UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0502::__anonc74aa7df0602(int32 NbrVID)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [&CurrentPositions]
207 Возвращает (*CurrentPositions)[NbrVID]
```

<a id="sym-638435"></a>

## UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0502::__anonc74aa7df0702

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/MeshSmoothing.cpp, строка 208 · function

```
UE::MeshDeformation::ComputeSmoothing_Forward::__anonc74aa7df0502::__anonc74aa7df0702(int32 NbrVID)
```

Лямбда AST · строки 208–208

```
208 Захват лямбды — [&IsBoundary]
208 Возвращает IsBoundary[NbrVID]
```

<a id="sym-638436"></a>

## UE::MeshDeformation::CotanTriangleData::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/PrecomputedMeshWeightData.cpp, строка 8 · function

```
void UE::MeshDeformation::CotanTriangleData::Initialize(const FDynamicMesh3 & DynamicMesh,int32 SrcTriId)
```

Границы Ctags · строки 8–108

```
10 Записывает в TriId значение SrcTriId
13 Объявляет — FIndex3i EdgeIds = DynamicMesh.GetTriEdges(TriId);
15 Объявляет — FVector3d VertA, VertB, VertC;
16 Вызывает DynamicMesh.GetTriVertices(TriId, VertA, VertB, VertC)
18 Объявляет — const FVector3d EdgeAB(VertB - VertA);
19 Объявляет — const FVector3d EdgeAC(VertC - VertA);
20 Объявляет — const FVector3d EdgeBC(VertC - VertB);
23 Записывает в OppositeEdge[0] значение EdgeIds[1]
24 Записывает в OppositeEdge[1] значение EdgeIds[2]
25 Записывает в OppositeEdge[2] значение EdgeIds[0]
31 Объявляет — const double TwiceArea = EdgeAB.Cross(EdgeAC).Length();
42 Если (TwiceArea > 2. * SmallTriangleArea)
52   Записывает в Cotangent[0] значение EdgeAB.Dot(EdgeAC) / TwiceArea
53   Записывает в Cotangent[1] значение -EdgeAB.Dot(EdgeBC) / TwiceArea
54   Записывает в Cotangent[2] значение EdgeAC.Dot(EdgeBC) / TwiceArea
56   Записывает в Area значение 0.5 * TwiceArea
58   Если (bIsObtuse())
63     Записывает в VoronoiArea[0] значение 0.25 * Area
64     Записывает в VoronoiArea[1] значение 0.25 * Area
65     Записывает в VoronoiArea[2] значение 0.25 * Area
67     Цикл — for (int i = 0; i < 3; ++i)
69       Если (Cotangent[i] < 0.)
71         Записывает в VoronoiArea[i] значение 0.5 * Area
75   Иначе
79     Объявляет — const double EdgeABSqLength = EdgeAB.SquaredLength();
80     Объявляет — const double EdgeACSqLength = EdgeAC.SquaredLength();
81     Объявляет — const double EdgeBCSqLength = EdgeBC.SquaredLength();
83     Записывает в VoronoiArea[0] значение EdgeABSqLength * Cotangent[2] + EdgeACSqLength * Cotangent[1]
84     Записывает в VoronoiArea[1] значение EdgeABSqLength * Cotangent[2] + EdgeBCSqLength * Cotangent[0]
85     Записывает в VoronoiArea[2] значение EdgeACSqLength * Cotangent[1] + EdgeBCSqLength * Cotangent[0]
87     Объявляет — const double Inv8 = .125;
89     Обновляет VoronoiArea[0] операцией *= с Inv8
90     Обновляет VoronoiArea[1] операцией *= с Inv8
91     Обновляет VoronoiArea[2] операцией *= с Inv8
94 Иначе
97   Объявляет — double CotOf60 = 1. / FMathd::Sqrt(3.f);
98   Записывает в Cotangent[0] значение CotOf60
99   Записывает в Cotangent[1] значение CotOf60
100   Записывает в Cotangent[2] значение CotOf60
102   Записывает в VoronoiArea[0] значение SmallTriangleArea / 3.
103   Записывает в VoronoiArea[1] значение SmallTriangleArea / 3.
104   Записывает в VoronoiArea[2] значение SmallTriangleArea / 3.
106   Записывает в Area значение SmallTriangleArea
```

<a id="sym-638437"></a>

## UE::MeshDeformation::MeanValueTriangleData::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/PrecomputedMeshWeightData.cpp, строка 111 · function

```
void UE::MeshDeformation::MeanValueTriangleData::Initialize(const FDynamicMesh3 & DynamicMesh,int32 SrcTriId)
```

Границы Ctags · строки 111–157

```
113 Записывает в TriId значение SrcTriId
116 Записывает в TriVtxIds значение DynamicMesh.GetTriangle(TriId)
117 Записывает в TriEdgeIds значение DynamicMesh.GetTriEdges(TriId)
119 Объявляет — FVector3d VertA, VertB, VertC;
120 Вызывает DynamicMesh.GetTriVertices(TriId, VertA, VertB, VertC)
122 Объявляет — const FVector3d EdgeAB(VertB - VertA);
123 Объявляет — const FVector3d EdgeAC(VertC - VertA);
124 Объявляет — const FVector3d EdgeBC(VertC - VertB);
126 Записывает в EdgeLength[0] значение EdgeAB.Length()
127 Записывает в EdgeLength[1] значение EdgeAC.Length()
128 Записывает в EdgeLength[2] значение EdgeBC.Length()
130 Объявляет — constexpr double SmallEdge = 1e-4;
132 Записывает в bDegenerate значение (EdgeLength[0] < SmallEdge || EdgeLength[1] < SmallEdge || EdgeLength[2] < SmallEdge)
136 Объявляет — const double ABdotAC = EdgeAB.Dot(EdgeAC);
137 Объявляет — const double BCdotBA = -EdgeBC.Dot(EdgeAB);
138 Объявляет — const double CAdotCB = EdgeAC.Dot(EdgeBC);
141 Объявляет — const double RegularizingConst = 1.e-6;
142 Записывает в TanHalfAngle[0] значение (EdgeLength[0] * EdgeLength[1] - ABdotAC) / (EdgeLength[0] * EdgeLength[1] + ABdotAC + RegularizingConst)
143 Записывает в TanHalfAngle[1] значение (EdgeLength[0] * EdgeLength[2] - BCdotBA) / (EdgeLength[0] * EdgeLength[2] + BCdotBA + RegularizingConst)
144 Записывает в TanHalfAngle[2] значение (EdgeLength[1] * EdgeLength[2] - CAdotCB) / (EdgeLength[1] * EdgeLength[2] + CAdotCB + RegularizingConst)
148 Записывает в TanHalfAngle[0] значение FMathd::Sqrt(FMathd::Abs(TanHalfAngle[0]))
149 Записывает в TanHalfAngle[1] значение FMathd::Sqrt(FMathd::Abs(TanHalfAngle[1]))
150 Записывает в TanHalfAngle[2] значение FMathd::Sqrt(FMathd::Abs(TanHalfAngle[2]))
151 Ветка препроцессора — #if 0
153   Объявляет — double totalAngle = 2. * (std::atan(TanHalfAngle[0]) + std::atan(TanHalfAngle[1]) + std::atan(TanHalfAngle[2]));
155   Объявляет — double angleError = M_PI - totalAngle;
```

<a id="sym-638438"></a>

## UE::MeshDeformation::ConstructEdgeCotanWeightsDataArray

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Solvers/PrecomputedMeshWeightData.cpp, строка 159 · function

```
void UE::MeshDeformation::ConstructEdgeCotanWeightsDataArray(const FDynamicMesh3 & Mesh,TArray<double> & EdgeWeightsDataArray,double ClampMin,double ClampMax)
```

Границы Ctags · строки 159–180

```
161 Объявляет — TArray<UE::MeshDeformation::CotanTriangleData> CotangentTriangleDataArray;
162 Вызывает CotangentTriangleDataArray.SetNumUninitialized(Mesh.MaxTriangleID())
164 Перебор — for (const int32 TriID : Mesh.TriangleIndicesItr())
166   Вызывает CotangentTriangleDataArray[TriID].Initialize(Mesh, TriID)
169 Вызывает EdgeWeightsDataArray.SetNumUninitialized(Mesh.MaxEdgeID())
170 Перебор — for (const int32 EdgeId : Mesh.EdgeIndicesItr())
172   Объявляет — const FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EdgeId);
174   Объявляет — const double CotanAlpha = CotangentTriangleDataArray[Edge.Tri[0]].GetOpposingCotangent(EdgeId);
176   Объявляет — const double CotanBeta = (Edge.Tri[1] != FDynamicMesh3::InvalidID) ? CotangentTriangleDataArray[Edge.Tri[1]].GetOpposingCotangent(EdgeId) : 0.0;
178   Записывает в EdgeWeightsDataArray[EdgeId] значение FMathd::Clamp(CotanAlpha + CotanBeta, ClampMin, ClampMax)
```

<a id="sym-638439"></a>

## UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::FDynamicMeshDisplacementPolicy

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Tessellation/AdaptiveDisplacement.cpp, строка 22 · function

```
UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::FDynamicMeshDisplacementPolicy(const FDynamicMesh3 & InMesh,const FMeshConstraints & InMeshConstraints,const TBitArray<> & InActiveTriangles,const FDisplacementMap & InDisplacementMap,const double InSampleRate,const double InTargetError,const float InCenter,const float InMagnitude,const float InFeatureSensitivity,const FDynamicMeshUVOverlay * InUVOverlay)
```

AST · строки 22–48

```
33 Инициализирует — : Mesh(InMesh) , MeshConstraints(InMeshConstraints) , ActiveTriangles(InActiveTriangles) , DisplacementMap(InDisplacementMap) , SampleRate(InSampleRate) , TargetError(InTargetError) , Center(InCenter) , Magnitude(InMagnitude) , FeatureSensitivity(InFeatureSensitivity) , UVOverlay(InUVOverlay) , MaxRefinementLevel(10) , DisplacementBoundsRefinements(1) , LongestEdgeRatioThreshold(0.95f)
47 Вызывает check(Mesh.HasVertexNormals())
```

<a id="sym-638440"></a>

## UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::TransformUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Tessellation/AdaptiveDisplacement.cpp, строка 50 · function

```
FVector2f UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::TransformUVs(const FVector2f UV) const
```

AST · строки 50–56

```
55 Возвращает UV
```

<a id="sym-638441"></a>

## UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::GetVertexDisplacement

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Tessellation/AdaptiveDisplacement.cpp, строка 58 · function

```
FVector3d UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::GetVertexDisplacement(int32 VertexIndex,const int TriIndex) const
```

AST · строки 58–70

```
60 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriIndex);
61 Объявляет — const int LocalVtxIdx = IndexUtil::FindTriIndex(VertexIndex, Triangle);
63 Объявляет — const FIndex3i UVTri = UVOverlay->GetTriangle(TriIndex);
64 Объявляет — const FVector2f UV = TransformUVs(UVOverlay->GetElement(UVTri[LocalVtxIdx]));
66 Если (UV[0] < 0.f || UV[0] > 1.f || UV[1] < 0.f || UV[1] > 1.f)
67   Возвращает FVector3d(0.f)
69 Возвращает FVector3d(Mesh.GetVertexNormal(VertexIndex) * (DisplacementMap.Sample(UV) - Center) * Magnitude)
```

<a id="sym-638442"></a>

## UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::GetTransformedTriUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Tessellation/AdaptiveDisplacement.cpp, строка 72 · function

```
void UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::GetTransformedTriUVs(const int TriIndex,FVector2f UVs[3]) const
```

AST · строки 72–79

```
74 Вызывает UVOverlay->GetTriElements(TriIndex, UVs[0], UVs[1], UVs[2])
76 Записывает в UVs[0] значение TransformUVs(UVs[0])
77 Записывает в UVs[1] значение TransformUVs(UVs[1])
78 Записывает в UVs[2] значение TransformUVs(UVs[2])
```

<a id="sym-638443"></a>

## UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::GetDisplacement

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Tessellation/AdaptiveDisplacement.cpp, строка 81 · function

```
FVector3d UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::GetDisplacement(const FVector3d Barycentrics,const int TriIndex) const
```

AST · строки 81–105

```
83 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriIndex);
85 Объявляет — FVector3f TriNormals[3] = { Mesh.GetVertexNormal(Triangle[0]), Mesh.GetVertexNormal(Triangle[1]), Mesh.GetVertexNormal(Triangle[2]) };
89 Объявляет — FVector3f Normal = TriNormals[0] * static_cast<float>(Barycentrics.X) + TriNormals[1] * static_cast<float>(Barycentrics.Y) + TriNormals[2] * static_cast<float>(Barycentrics.Z);
92 Вызывает Normal.Normalize()
94 Объявляет — FVector2f UVs[3];
95 Вызывает GetTransformedTriUVs(TriIndex, UVs)
97 Объявляет — const FVector2f UV = UVs[0] * static_cast<float>(Barycentrics.X) + UVs[1] * static_cast<float>(Barycentrics.Y) + UVs[2] * static_cast<float>(Barycentrics.Z);
101 Если (UV[0] < 0.f || UV[0] > 1.f || UV[1] < 0.f || UV[1] > 1.f)
102   Возвращает FVector3d(0.)
104 Возвращает FVector3d(Normal) * (DisplacementMap.Sample(UV) - Center) * Magnitude
```

<a id="sym-638444"></a>

## UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::GetErrorBounds

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Tessellation/AdaptiveDisplacement.cpp, строка 107 · function

```
FVector2d UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::GetErrorBounds(const FVector3d * const Barycentrics,const FVector3d Displacement0,const FVector3d Displacement1,const FVector3d Displacement2,const int TriIndex) const
```

AST · строки 107–135

```
113 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriIndex);
115 Объявляет — FVector3f VertexNormals[3] = { Mesh.GetVertexNormal(Triangle[0]), Mesh.GetVertexNormal(Triangle[1]), Mesh.GetVertexNormal(Triangle[2]) };
120 Объявляет — FVector3d VertexNormals64[3] = { FVector3d(VertexNormals[0]), FVector3d(VertexNormals[1]), FVector3d(VertexNormals[2]) };
122 Объявляет — FVector2f UVs[3];
123 Вызывает GetTransformedTriUVs(TriIndex, UVs)
125 Объявляет — const FVector3d Displacements[] = { Displacement0, Displacement1, Displacement2 };
127 Объявляет — FVector3f Barycentrics3f[3] = { FVector3f(Barycentrics[0]), FVector3f(Barycentrics[1]), FVector3f(Barycentrics[2]) };
129 Объявляет — FVector2f UVBounds[2];
130 Вызывает UE::Geometry::TessellationUtil::CalculateUVBounds(Barycentrics3f, UVs, UVBounds)
132 Объявляет — FVector2f MagnitudeScaleBounds(Magnitude);
134 Возвращает UE::Geometry::TessellationUtil::CalculateErrorBounds<double>(Barycentrics, VertexNormals64, UVBounds, Displacements, DisplacementMap, Center, MagnitudeScaleBounds, DisplacementBoundsRefinements)
```

<a id="sym-638445"></a>

## UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::GetNumSamples

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Tessellation/AdaptiveDisplacement.cpp, строка 137 · function

```
int32 UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::GetNumSamples(const FVector3d * const Barycentrics,const FIndex3i & Triangle,const int TriIndex) const
```

AST · строки 137–143

```
139 Объявляет — FVector2f UVs[3];
140 Вызывает GetTransformedTriUVs(TriIndex, UVs)
142 Возвращает TessellationUtil::GetNumSamples( Barycentrics, UVs, FVector2f(static_cast<float>(DisplacementMap.GetSizeX()), static_cast<float>(DisplacementMap.GetSizeY())) )
```

<a id="sym-638446"></a>

## UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::ShouldRefine

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Tessellation/AdaptiveDisplacement.cpp, строка 145 · function

```
bool UE::Geometry::DisplacementInternals::FDynamicMeshDisplacementPolicy::ShouldRefine(const int32 TriIndex,const TArray<FVector3d> & Displacements,FVector3d & SplitVertexBary,const int32 Level) const
```

AST · строки 145–284

```
147 Если (Level >= MaxRefinementLevel)
149   Возвращает false
152 Если (TriIndex < ActiveTriangles.Num() && !ActiveTriangles[TriIndex])
156   Возвращает false
159 Объявляет — FVector3d P0, P1, P2;
160 Вызывает Mesh.GetTriVertices(TriIndex, P0, P1, P2)
162 Объявляет — const FVector3d Edge01 = P1 - P0;
163 Объявляет — const FVector3d Edge12 = P2 - P1;
164 Объявляет — const FVector3d Edge20 = P0 - P2;
166 Объявляет — const FVector3d EdgeLengths( Edge01.Length(), Edge12.Length(), Edge20.Length() );
168 Записывает в SplitVertexBary значение FVector3d( 1./3., 1./3., 1./3. )
170 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriIndex);
172 Объявляет — FVector2f UVs[3];
173 Вызывает GetTransformedTriUVs(TriIndex, UVs)
176 Объявляет — const FVector2f MinUV(UVs[0].ComponentMin(UVs[1]).ComponentMin(UVs[2]));
177 Объявляет — const FVector2f MaxUV(UVs[0].ComponentMax(UVs[1]).ComponentMax(UVs[2]));
179 Если (MaxUV[0] < 0.f || MaxUV[1] < 0.f || MinUV[0] > 1.f || MinUV[1] > 1.f)
181   Возвращает false
184 Объявляет — const FVector3d Displacement0 = Displacements[Triangle.A];
185 Объявляет — const FVector3d Displacement1 = Displacements[Triangle.B];
186 Объявляет — const FVector3d Displacement2 = Displacements[Triangle.C];
188 Если (FeatureSensitivity > 0.f)
190   Объявляет — TFeatureSensitivityRefinementCheck<double> RefinementCheck(FeatureSensitivity, SampleRate, P0 + Displacement0, P1 + Displacement1, P2 + Displacement2);
192   Если (RefinementCheck.NeedsCheck())
194     Объявляет — bool bShouldSplit = false;
195     Цикл — for (int32 EdgeIdx = 0; EdgeIdx < 3; ++EdgeIdx)
197       Объявляет — const int EID = Mesh.GetTriEdge(TriIndex, EdgeIdx);
199       Объявляет — UE::Geometry::FEdgeConstraint EdgeConstraint = MeshConstraints.GetEdgeConstraint(EID);
202       Если (!EdgeConstraint.IsUnconstrained())
204         Записывает в bShouldSplit значение false
205         Выходит из ближайшего цикла или switch — break;
208       Объявляет — const Geometry::FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EID);
210       Если (bShouldSplit == false && Edge.Tri[1] != IndexConstants::InvalidID)
212         Объявляет — const int32 AdjTriIdx = (Edge.Tri[0] == TriIndex) ? Edge.Tri[1] : Edge.Tri[0];
214         Объявляет — const FIndex3i AdjTri = Mesh.GetTriangle(AdjTriIdx);
215         Объявляет — const int32 FarLocalIndex = IndexUtil::FindTriOtherIndex(Edge.Vert[0], Edge.Vert[1], AdjTri);
216         Объявляет — const int32 FarVID = AdjTri[FarLocalIndex];
218         Вызывает check(AdjTri[(FarLocalIndex+1)%3] == Edge.Vert[0] || AdjTri[(FarLocalIndex+1)%3] == Edge.Vert[1])
219         Вызывает check(AdjTri[(FarLocalIndex+2)%3] == Edge.Vert[0] || AdjTri[(FarLocalIndex+2)%3] == Edge.Vert[1])
221         Объявляет — const FVector3d P = Mesh.GetVertex(FarVID) + Displacements[FarVID];
223         Если (RefinementCheck.CheckCriterion(EdgeIdx, P))
225           Записывает в bShouldSplit значение true
230     Если (bShouldSplit)
232       Возвращает true
237 Если ( EdgeLengths[0] < SampleRate && EdgeLengths[1] < SampleRate && EdgeLengths[2] < SampleRate )
241   Возвращает false
245 Объявляет — const int32 LongestEdgeIdx = FMath::Max3Index( EdgeLengths[0], EdgeLengths[1], EdgeLengths[2] );
246 Объявляет — const double LongestEdge = EdgeLengths[LongestEdgeIdx];
247 Объявляет — const double RemainingEdgeLen = EdgeLengths[(LongestEdgeIdx+1)%3] + EdgeLengths[(LongestEdgeIdx+2)%3];
249 Если (LongestEdge > LongestEdgeRatioThreshold * RemainingEdgeLen)
252   Если (!Mesh.IsBoundaryEdge(Mesh.GetTriEdge(TriIndex, LongestEdgeIdx)))
254     Записывает в SplitVertexBary[LongestEdgeIdx] значение 0.5f
255     Записывает в SplitVertexBary[(LongestEdgeIdx+1)%3] значение 0.5f
256     Записывает в SplitVertexBary[(LongestEdgeIdx+2)%3] значение 0.0f
258     Возвращает true
261   Возвращает false
264 Объявляет — FVector3d Barycentrics[3] = { { 1.0f, 0.0f, 0.0f }, { 0.0f, 1.0f, 0.0f }, { 0.0f, 0.0f, 1.0f }, };
271 Объявляет — const FVector2d ErrorBounds = GetErrorBounds( Barycentrics, Displacement0, Displacement1, Displacement2, TriIndex);
278 Если (ErrorBounds[1] > TargetError)
280   Возвращает true
283 Возвращает false
```

<a id="sym-638447"></a>

## UE::Geometry::ApplyAdaptiveDisplacement

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Private/Tessellation/AdaptiveDisplacement.cpp, строка 306 · function

```
bool UE::Geometry::ApplyAdaptiveDisplacement(FDynamicMesh3 & Mesh,FDynamicMeshUVOverlay * UVOverlay,const FDisplacementMap & DisplacementMap,const FAdaptiveTessellatorOptions & Options,const float FeatureSensitivity,FMeshConstraints & MeshConstraints,TBitArray<> & ActiveTriangles,const bool bApplyPostOptimization)
```

AST · строки 306–353

```
316 Если (!Mesh.HasVertexNormals())
318   Возвращает false
321 Объявляет — FDynamicMesh3Policy DynamicMesh3Policy(Mesh, MeshConstraints);
323 Объявляет — DisplacementInternals::FDynamicMeshDisplacementPolicy DisplacementPolicy( Mesh, MeshConstraints, ActiveTriangles, DisplacementMap, Options.SampleRate, Options.TargetError, 0.f, 1.f, FeatureSensitivity, UVOverlay );
330 Операция — using TessellatorT = TAdaptiveTessellator<FDynamicMesh3Policy, DisplacementInternals::FDynamicMeshDisplacementPolicy>;
332 Объявляет — TessellatorT Tessellator(DynamicMesh3Policy, DisplacementPolicy, Options);
334 Если (bApplyPostOptimization)
336   Вызывает SplitLongEdges(Mesh)
338   Вызывает IntrinsicDelaunayFlipEdge(Mesh)
340   Объявляет — TBitArray<> IsInteriorVertex;
341   Вызывает IsInteriorVertex.Init(true, Mesh.MaxVertexID())
342   Перебор — for (const int32 EID : Mesh.BoundaryEdgeIndicesItr())
344     Объявляет — FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EID);
345     Записывает в IsInteriorVertex[Edge.Vert[0]] значение false
346     Записывает в IsInteriorVertex[Edge.Vert[1]] значение false
349   Вызывает RegularizeVolumePreserving(Mesh, true, IsInteriorVertex)
352 Возвращает true
```

<a id="sym-638448"></a>

## FDynamicMeshModule::StartupModule

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/DynamicMeshModule.h, строка 13 · prototype

```
void FDynamicMeshModule::StartupModule()
```

[Разбор связанной реализации](symbols-0637.md#sym-636163)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-638449"></a>

## FDynamicMeshModule::ShutdownModule

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/DynamicMeshModule.h, строка 14 · prototype

```
void FDynamicMeshModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0637.md#sym-636164)

<a id="sym-638450"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 11 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(ITriangleGroupSetAdapter)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-638451"></a>

## FaceGroupUtil::SetGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 25 · prototype

```
void FaceGroupUtil::SetGroupID(FDynamicMesh3 & Mesh,int32 to)
```

[Разбор связанной реализации](symbols-0637.md#sym-636165)

Комментарий исходника

```
Set group ID of all triangles in Mesh
```

<a id="sym-638452"></a>

## FaceGroupUtil::SetGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 30 · prototype

```
void FaceGroupUtil::SetGroupID(FDynamicMesh3 & Mesh,const TArrayView<const int32> & triangles,int32 to)
```

Комментарий исходника

```
Set group id of subset of triangles in Mesh
```

<a id="sym-638453"></a>

## FaceGroupUtil::SetGroupToGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 35 · prototype

```
void FaceGroupUtil::SetGroupToGroup(FDynamicMesh3 & Mesh,int32 from,int32 to)
```

[Разбор связанной реализации](symbols-0637.md#sym-636167)

Комментарий исходника

```
replace group id in Mesh
```

<a id="sym-638454"></a>

## FaceGroupUtil::HasMultipleGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 40 · prototype

```
bool FaceGroupUtil::HasMultipleGroups(const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636168)

Комментарий исходника

```
@return true if mesh has multiple face groups
```

<a id="sym-638455"></a>

## FaceGroupUtil::FindAllGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 45 · prototype

```
void FaceGroupUtil::FindAllGroups(const FDynamicMesh3 & Mesh,TSet<int32> & GroupsOut)
```

[Разбор связанной реализации](symbols-0637.md#sym-636169)

Комментарий исходника

```
find the set of group ids used in Mesh
```

<a id="sym-638456"></a>

## FaceGroupUtil::CountAllGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 50 · prototype

```
void FaceGroupUtil::CountAllGroups(const FDynamicMesh3 & Mesh,TArray<int32> & GroupCountsOut)
```

[Разбор связанной реализации](symbols-0637.md#sym-636170)

Комментарий исходника

```
count number of tris in each group in Mesh; TODO: does this need sparse storage?
```

<a id="sym-638457"></a>

## FaceGroupUtil::FindTriangleSetsByGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 56 · prototype

```
void FaceGroupUtil::FindTriangleSetsByGroup(const FDynamicMesh3 & Mesh,TArray<TArray<int32>> & GroupTrisOut,int32 IgnoreGID=-1)
```

[Разбор связанной реализации](symbols-0637.md#sym-636171)

Комментарий исходника

```
collect triangles by group id. Returns array of triangle lists (stored as arrays).
This requires 2 passes over Mesh, but each pass is linear
```

<a id="sym-638458"></a>

## FaceGroupUtil::FindTrianglesByGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 61 · prototype

```
bool FaceGroupUtil::FindTrianglesByGroup(FDynamicMesh3 & Mesh,int32 FindGroupID,TArray<int32> & TrianglesOut)
```

[Разбор связанной реализации](symbols-0637.md#sym-636172)

Комментарий исходника

```
find list of triangles in Mesh with specific group id
```

<a id="sym-638459"></a>

## FaceGroupUtil::SeparateMeshByGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 68 · prototype

```
void FaceGroupUtil::SeparateMeshByGroups(FDynamicMesh3 & Mesh,TArray<FDynamicMesh3> & SplitMeshes)
```

[Разбор связанной реализации](symbols-0637.md#sym-636173)

Комментарий исходника

```
split input Mesh into submeshes based on group ID
**does not** separate disconnected components w/ same group ID
```

<a id="sym-638460"></a>

## FaceGroupUtil::SeparateMeshByGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 73 · prototype

```
void FaceGroupUtil::SeparateMeshByGroups(FDynamicMesh3 & Mesh,TArray<TUniquePtr<FDynamicMesh3>> & SplitMeshes)
```

[Разбор связанной реализации](symbols-0637.md#sym-636175)

Комментарий исходника

```
split input Mesh into submeshes based on group ID
**does not** separate disconnected components w/ same group ID
```

<a id="sym-638461"></a>

## FaceGroupUtil::SeparateMeshByGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 80 · prototype

```
void FaceGroupUtil::SeparateMeshByGroups(FDynamicMesh3 & Mesh,TArray<FDynamicMesh3> & SplitMeshes,TArray<int32> & GroupIDs)
```

[Разбор связанной реализации](symbols-0637.md#sym-636177)

Комментарий исходника

```
split input Mesh into submeshes based on group ID
**does not** separate disconnected components w/ same group ID
```

<a id="sym-638462"></a>

## FaceGroupUtil::SeparateMeshByGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 85 · prototype

```
void FaceGroupUtil::SeparateMeshByGroups(FDynamicMesh3 & Mesh,TArray<TUniquePtr<FDynamicMesh3>> & SplitMeshes,TArray<int32> & GroupIDs)
```

[Разбор связанной реализации](symbols-0637.md#sym-636178)

Комментарий исходника

```
split input Mesh into submeshes based on group ID
**does not** separate disconnected components w/ same group ID
```

<a id="sym-638463"></a>

## UE::Geometry::FGroupVisualizationCache::UpdateGroupInfo_ConnectedComponents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 131 · prototype

```
UE_API void UE::Geometry::FGroupVisualizationCache::UpdateGroupInfo_ConnectedComponents(const FDynamicMesh3 & SourceMesh,const FPolygroupSet & GroupSet,bool bParallel=true)
```

[Разбор связанной реализации](symbols-0637.md#sym-636180)

Комментарий исходника

```
Update the GroupInfo array by finding group-connected components.
Note that this may result in multiple GroupInfo items with the same GroupID, if they are not connected-components.
Computing connected components is somewhat expensive. In addition, for each component, if it is more
than 2 triangles it will be "eroded" down a single triangle to determine the group "center", also somewhat expensive.
This step can be computed in parallel if bParallel is true.
```

<a id="sym-638464"></a>

## UE::Geometry::FGroupVisualizationCache::UpdateGroupInfo_ConnectedComponents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 143 · prototype

```
UE_API void UE::Geometry::FGroupVisualizationCache::UpdateGroupInfo_ConnectedComponents(const FDynamicMesh3 & SourceMesh,const ITriangleGroupSetAdapter & Adapter,bool bParallel=true)
```

[Разбор связанной реализации](symbols-0637.md#sym-636181)

Комментарий исходника

```
Update the GroupInfo array by finding group-connected components.
Note that this may result in multiple GroupInfo items with the same GroupID, if they are not connected-components.
Computing connected components is somewhat expensive. In addition, for each component, if it is more
than 2 triangles it will be "eroded" down a single triangle to determine the group "center", also somewhat expensive.
This step can be computed in parallel if bParallel is true.
```

<a id="sym-638465"></a>

## UE::Geometry::FGroupVisualizationCache::begin

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 153 · function

```
auto UE::Geometry::FGroupVisualizationCache::begin()
```

Возвращает результат GroupInfo.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает GroupInfo.begin()
```

<a id="sym-638466"></a>

## UE::Geometry::FGroupVisualizationCache::begin

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 154 · function

```
auto UE::Geometry::FGroupVisualizationCache::begin() const
```

Возвращает результат GroupInfo.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает GroupInfo.begin()
```

<a id="sym-638467"></a>

## UE::Geometry::FGroupVisualizationCache::end

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 155 · function

```
auto UE::Geometry::FGroupVisualizationCache::end()
```

Возвращает результат GroupInfo.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает GroupInfo.end()
```

<a id="sym-638468"></a>

## UE::Geometry::FGroupVisualizationCache::end

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/FaceGroupUtil.h, строка 156 · function

```
auto UE::Geometry::FGroupVisualizationCache::end() const
```

Возвращает результат GroupInfo.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает GroupInfo.end()
```

<a id="sym-638469"></a>

## UE::Geometry::FGroupTopologySelection::GetASelectedGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 35 · function

```
int32 UE::Geometry::FGroupTopologySelection::GetASelectedGroupID() const
```

AST · строки 35–38

```
37 Возвращает SelectedGroupIDs.Num() > 0 ? *TSet<int32>::TConstIterator(SelectedGroupIDs) : IndexConstants::InvalidID
```

<a id="sym-638470"></a>

## UE::Geometry::FGroupTopologySelection::GetASelectedCornerID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 39 · function

```
int32 UE::Geometry::FGroupTopologySelection::GetASelectedCornerID() const
```

AST · строки 39–42

```
41 Возвращает SelectedCornerIDs.Num() > 0 ? *TSet<int32>::TConstIterator(SelectedCornerIDs) : IndexConstants::InvalidID
```

<a id="sym-638471"></a>

## UE::Geometry::FGroupTopologySelection::GetASelectedEdgeID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 43 · function

```
int32 UE::Geometry::FGroupTopologySelection::GetASelectedEdgeID() const
```

AST · строки 43–46

```
45 Возвращает SelectedEdgeIDs.Num() > 0 ? *TSet<int32>::TConstIterator(SelectedEdgeIDs) : IndexConstants::InvalidID
```

<a id="sym-638472"></a>

## UE::Geometry::FGroupTopologySelection::FGroupTopologySelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 48 · function

```
UE::Geometry::FGroupTopologySelection::FGroupTopologySelection()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает Clear()
```

<a id="sym-638473"></a>

## UE::Geometry::FGroupTopologySelection::Clear

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 50 · function

```
void UE::Geometry::FGroupTopologySelection::Clear()
```

AST · строки 50–55

```
52 Вызывает SelectedGroupIDs.Reset()
53 Вызывает SelectedCornerIDs.Reset()
54 Вызывает SelectedEdgeIDs.Reset()
```

<a id="sym-638474"></a>

## UE::Geometry::FGroupTopologySelection::IsEmpty

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 57 · function

```
bool UE::Geometry::FGroupTopologySelection::IsEmpty() const
```

AST · строки 57–60

```
59 Возвращает SelectedCornerIDs.Num() == 0 && SelectedEdgeIDs.Num() == 0 && SelectedGroupIDs.Num() == 0
```

<a id="sym-638475"></a>

## UE::Geometry::FGroupTopologySelection::Append

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 62 · function

```
void UE::Geometry::FGroupTopologySelection::Append(const FGroupTopologySelection & Selection)
```

AST · строки 62–67

```
64 Вызывает SelectedCornerIDs.Append(Selection.SelectedCornerIDs)
65 Вызывает SelectedEdgeIDs.Append(Selection.SelectedEdgeIDs)
66 Вызывает SelectedGroupIDs.Append(Selection.SelectedGroupIDs)
```

<a id="sym-638476"></a>

## UE::Geometry::FGroupTopologySelection::Remove

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 70 · function

```
void UE::Geometry::FGroupTopologySelection::Remove(const FGroupTopologySelection & Selection)
```

AST · строки 70–78

```
75 Записывает в SelectedCornerIDs значение SelectedCornerIDs.Difference(Selection.SelectedCornerIDs)
76 Записывает в SelectedEdgeIDs значение SelectedEdgeIDs.Difference(Selection.SelectedEdgeIDs)
77 Записывает в SelectedGroupIDs значение SelectedGroupIDs.Difference(Selection.SelectedGroupIDs)
```

<a id="sym-638477"></a>

## UE::Geometry::FGroupTopologySelection::Toggle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 81 · function

```
void UE::Geometry::FGroupTopologySelection::Toggle(const FGroupTopologySelection & Selection)
```

AST · строки 81–95

```
83 Перебор — for (int32 i : Selection.SelectedCornerIDs)
85   Вызывает ToggleItem(SelectedCornerIDs, i)
87 Перебор — for (int32 i : Selection.SelectedEdgeIDs)
89   Вызывает ToggleItem(SelectedEdgeIDs, i)
91 Перебор — for (int32 i : Selection.SelectedGroupIDs)
93   Вызывает ToggleItem(SelectedGroupIDs, i)
```

<a id="sym-638478"></a>

## UE::Geometry::FGroupTopologySelection::Contains

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 98 · function

```
bool UE::Geometry::FGroupTopologySelection::Contains(const FGroupTopologySelection & Selection) const
```

AST · строки 98–103

```
100 Возвращает SelectedCornerIDs.Includes(Selection.SelectedCornerIDs) && SelectedEdgeIDs.Includes(Selection.SelectedEdgeIDs) && SelectedGroupIDs.Includes(Selection.SelectedGroupIDs)
```

<a id="sym-638479"></a>

## UE::Geometry::FGroupTopologySelection::operator ==

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 105 · function

```
bool UE::Geometry::FGroupTopologySelection::operator ==(const FGroupTopologySelection & Selection) const
```

AST · строки 105–112

```
107 Возвращает SelectedCornerIDs.Num() == Selection.SelectedCornerIDs.Num() && SelectedEdgeIDs.Num() == Selection.SelectedEdgeIDs.Num() && SelectedGroupIDs.Num() == Selection.SelectedGroupIDs.Num() // No need to also check Selection.Contains(*this) here since counts match and sets contain unique elements && Contains(Selection)
```

<a id="sym-638480"></a>

## UE::Geometry::FGroupTopologySelection::operator !=

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 114 · function

```
bool UE::Geometry::FGroupTopologySelection::operator !=(const FGroupTopologySelection & Selection) const
```

AST · строки 114–117

```
116 Возвращает !(*this == Selection)
```

<a id="sym-638481"></a>

## UE::Geometry::FGroupTopologySelection::IsSelectedTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 119 · prototype

```
bool UE::Geometry::FGroupTopologySelection::IsSelectedTriangle(const FDynamicMesh3 * Mesh,const FGroupTopology * Topology,int32 TriangleID) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638546)

<a id="sym-638482"></a>

## UE::Geometry::FGroupTopologySelection::ToggleItem

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 123 · function

```
void UE::Geometry::FGroupTopologySelection::ToggleItem(TSet<int32> & Set,int32 Item)
```

AST · строки 123–129

```
125 Если (Set.Remove(Item) == 0)
127   Вызывает Set.Add(Item)
```

<a id="sym-638483"></a>

## UE::Geometry::FGroupTopology::FGroupTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 154 · function

```
UE::Geometry::FGroupTopology::FGroupTopology()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-638484"></a>

## UE::Geometry::FGroupTopology::FGroupTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 155 · prototype

```
UE_API UE::Geometry::FGroupTopology::FGroupTopology(const FDynamicMesh3 * Mesh,bool bAutoBuild)
```

[Разбор связанной реализации](symbols-0637.md#sym-636185)

<a id="sym-638485"></a>

## UE::Geometry::FGroupTopology::FGroupTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 156 · prototype

```
UE_API UE::Geometry::FGroupTopology::FGroupTopology(const FDynamicMesh3 * Mesh,const FDynamicMeshPolygroupAttribute * GroupLayer,bool bAutoBuild)
```

[Разбор связанной реализации](symbols-0637.md#sym-636186)

<a id="sym-638486"></a>

## UE::Geometry::FGroupTopology::FGroupTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 161 · prototype

```
UE::Geometry::FGroupTopology::FGroupTopology(const FGroupTopology &)
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638487"></a>

## UE::Geometry::FGroupTopology::operator =

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 162 · prototype

```
FGroupTopology & UE::Geometry::FGroupTopology::operator =(const FGroupTopology &)
```

Явное объявление · строки 162–162

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-638488"></a>

## UE::Geometry::FGroupTopology::~FGroupTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 163 · prototype

```
UE::Geometry::FGroupTopology::~FGroupTopology()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638489"></a>

## UE::Geometry::FGroupTopology::RetargetOnClonedMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 171 · prototype

```
UE_API void UE::Geometry::FGroupTopology::RetargetOnClonedMesh(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636188)

Комментарий исходника

```
Keeps the structures of topology in place but points the mesh pointers to
a new cloned mesh. If the given mesh is not cloned, the topology will no
longer be consistent.
```

<a id="sym-638490"></a>

## UE::Geometry::FGroupTopology::GetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 173 · function

```
const FDynamicMesh3 * UE::Geometry::FGroupTopology::GetMesh() const
```

AST · строки 173–176

```
175 Возвращает Mesh
```

<a id="sym-638491"></a>

## UE::Geometry::FGroupTopology::RebuildTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 182 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::RebuildTopology()
```

[Разбор связанной реализации](symbols-0637.md#sym-636187)

Комментарий исходника

```
Build the group topology graph.
@return true on success, false if there was an error
```

<a id="sym-638492"></a>

## UE::Geometry::FGroupTopology::GetCurrentExtraCornerVids

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 197 · function

```
const TSet<int32> & UE::Geometry::FGroupTopology::GetCurrentExtraCornerVids() const
```

Границы Ctags · строки 197–197

```
197 Возвращает CurrentExtraCornerVids
```

<a id="sym-638493"></a>

## UE::Geometry::FGroupTopology::RebuildTopologyWithSpecificExtraCorners

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 205 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::RebuildTopologyWithSpecificExtraCorners(const TSet<int32> & ExtraCornerVids)
```

[Разбор связанной реализации](symbols-0637.md#sym-636222)

Комментарий исходника

```
Rebuilds the topology graph while ignoring ShouldAddExtraCornerAtVert and only determining whether
an extra corner should be forced by seeing whether the vertex is in the provided set. This is used to rebuild
the topology with a particular group of extra corners during client undo/redo operations where the behavior
of ShouldAddExtraCornerAtVert may have changed in the interim.
```

<a id="sym-638494"></a>

## UE::Geometry::FGroupTopology::GetGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 213 · function

```
int UE::Geometry::FGroupTopology::GetGroupID(int TriangleID) const
```

AST · строки 213–216

```
215 Возвращает FMath::Max(0, (GroupLayer != nullptr) ? GroupLayer->GetValue(TriangleID) : Mesh->GetTriangleGroup(TriangleID))
```

<a id="sym-638495"></a>

## UE::Geometry::FGroupTopology::FGroupEdge::OtherGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 279 · function

```
int UE::Geometry::FGroupTopology::FGroupEdge::OtherGroupID(int GroupID) const
```

AST · строки 279–283

```
281 Вызывает check(Groups.A == GroupID || Groups.B == GroupID)
282 Возвращает (Groups.A == GroupID) ? Groups.B : Groups.A
```

<a id="sym-638496"></a>

## UE::Geometry::FGroupTopology::FGroupEdge::IsConnectedToVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 286 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::FGroupEdge::IsConnectedToVertices(const TSet<int> & Vertices) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636184)

Комментарий исходника

```
@return true if any vertex in the Span is in the Vertices set
```

<a id="sym-638497"></a>

## UE::Geometry::FGroupTopology::GetCornerVertexID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 295 · prototype

```
UE_API int UE::Geometry::FGroupTopology::GetCornerVertexID(int CornerID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636191)

Комментарий исходника

```
@return the mesh vertex ID for the given Corner ID
```

<a id="sym-638498"></a>

## UE::Geometry::FGroupTopology::GetCornerIDFromVertexID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 298 · prototype

```
UE_API int32 UE::Geometry::FGroupTopology::GetCornerIDFromVertexID(int32 VertexID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636192)

Комментарий исходника

```
@return the Group ID for a given Vertex ID, or InvalidID if vertex is not a group corner
```

<a id="sym-638499"></a>

## UE::Geometry::FGroupTopology::FindGroupByID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 301 · prototype

```
UE_API const FGroup * UE::Geometry::FGroupTopology::FindGroupByID(int GroupID) const
```

Комментарий исходника

```
@return the FGroup for the given GroupID, or nullptr if not found
```

<a id="sym-638500"></a>

## UE::Geometry::FGroupTopology::GetGroupFaces

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 303 · function

```
const TArray<int> & UE::Geometry::FGroupTopology::GetGroupFaces(int GroupID) const
```

Возвращает результат GetGroupTriangles с аргументами GroupID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 303–303

```
303 Возвращает GetGroupTriangles(GroupID)
```

<a id="sym-638501"></a>

## UE::Geometry::FGroupTopology::GetGroupTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 305 · prototype

```
UE_API const TArray<int> & UE::Geometry::FGroupTopology::GetGroupTriangles(int GroupID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636194)

Комментарий исходника

```
@return the list of triangles in the given GroupID, or empty list if not found
```

<a id="sym-638502"></a>

## UE::Geometry::FGroupTopology::GetGroupNbrGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 307 · prototype

```
UE_API const TArray<int> & UE::Geometry::FGroupTopology::GetGroupNbrGroups(int GroupID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636195)

Комментарий исходника

```
@return the list of neighbour GroupIDs for the given GroupID, or empty list if not found
```

<a id="sym-638503"></a>

## UE::Geometry::FGroupTopology::IsGroupEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 310 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::IsGroupEdge(FMeshTriEdgeID TriEdgeID,bool bIncludeMeshBoundary=false) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636196)

Комментарий исходника

```
@return true if the mesh edge identified by FMeshTriEdgeID is a group boundary edge
```

<a id="sym-638504"></a>

## UE::Geometry::FGroupTopology::FindGroupEdgeID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 312 · prototype

```
UE_API int UE::Geometry::FGroupTopology::FindGroupEdgeID(int MeshEdgeID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636197)

Комментарий исходника

```
@return the ID of the FGroupEdge that contains the given Mesh Edge ID
```

<a id="sym-638505"></a>

## UE::Geometry::FGroupTopology::FindGroupEdgeID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 314 · prototype

```
UE_API int UE::Geometry::FGroupTopology::FindGroupEdgeID(FMeshTriEdgeID FMeshTriEdgeID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636198)

Комментарий исходника

```
@return the ID of the FGroupEdge that contains the given Mesh Edge ID
```

<a id="sym-638506"></a>

## UE::Geometry::FGroupTopology::GetGroupEdgeVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 316 · prototype

```
UE_API const TArray<int> & UE::Geometry::FGroupTopology::GetGroupEdgeVertices(int GroupEdgeID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636199)

Комментарий исходника

```
@return the list of vertices of a FGroupEdge identified by the GroupEdgeID
```

<a id="sym-638507"></a>

## UE::Geometry::FGroupTopology::GetGroupEdgeEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 318 · prototype

```
UE_API const TArray<int> & UE::Geometry::FGroupTopology::GetGroupEdgeEdges(int GroupEdgeID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636200)

Комментарий исходника

```
@return the list of edges of a FGroupEdge identified by the GroupEdgeID
```

<a id="sym-638508"></a>

## UE::Geometry::FGroupTopology::FindEdgeNbrGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 321 · prototype

```
UE_API void UE::Geometry::FGroupTopology::FindEdgeNbrGroups(int GroupEdgeID,TArray<int> & GroupsOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636202)

Комментарий исходника

```
Add the groups connected to the given GroupEdgeID to the GroupsOut list. This is not the either-side pair, but the set of groups on the one-ring of each connected corner.
```

<a id="sym-638509"></a>

## UE::Geometry::FGroupTopology::FindEdgeNbrGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 323 · prototype

```
UE_API void UE::Geometry::FGroupTopology::FindEdgeNbrGroups(const TArray<int> & GroupEdgeIDs,TArray<int> & GroupsOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636203)

Комментарий исходника

```
Add the groups connected to all the GroupEdgeIDs to the GroupsOut list. This is not the either-side pair, but the set of groups on the one-ring of each connected corner.
```

<a id="sym-638510"></a>

## UE::Geometry::FGroupTopology::FindEdgeNbrEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 326 · prototype

```
UE_API void UE::Geometry::FGroupTopology::FindEdgeNbrEdges(int GroupEdgeID,TArray<int> & EdgesOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636204)

Комментарий исходника

```
Add the edges connected to the given GroupEdgeID to the EdgesOut list. This is somewhat expensive.
```

<a id="sym-638511"></a>

## UE::Geometry::FGroupTopology::IsBoundaryEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 329 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::IsBoundaryEdge(int32 GroupEdgeID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636205)

Комментарий исходника

```
@return true if the FGroupEdge identified by the GroupEdgeID is on the mesh boundary
```

<a id="sym-638512"></a>

## UE::Geometry::FGroupTopology::IsSimpleGroupEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 331 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::IsSimpleGroupEdge(int32 GroupEdgeID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636201)

Комментарий исходника

```
@return true if group edge is a "simple" edge, meaning it only has one mesh edge
```

<a id="sym-638513"></a>

## UE::Geometry::FGroupTopology::IsIsolatedLoop

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 334 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::IsIsolatedLoop(int32 GroupEdgeID) const
```

Комментарий исходника

```
@return true if the FGroupEdge identified by the GroupEdgeID is an isolated loop (ie not connected to any other edges)
```

<a id="sym-638514"></a>

## UE::Geometry::FGroupTopology::GetEdgeArcLength

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 337 · prototype

```
UE_API double UE::Geometry::FGroupTopology::GetEdgeArcLength(int32 GroupEdgeID,TArray<double> * PerVertexLengthsOut=nullptr) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636207)

Комментарий исходника

```
@return arc length of edge, and optionally accumulated arclength distances for each edge vertex
```

<a id="sym-638515"></a>

## UE::Geometry::FGroupTopology::GetEdgeMidpoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 340 · prototype

```
UE_API FVector3d UE::Geometry::FGroupTopology::GetEdgeMidpoint(int32 GroupEdgeID,double * ArcLengthOut=nullptr,TArray<double> * PerVertexLengthsOut=nullptr) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636209)

Комментарий исходника

```
@return arclength midpoint of edge, and optionally arclength info
```

<a id="sym-638516"></a>

## UE::Geometry::FGroupTopology::GetEdgeAveragePosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 343 · prototype

```
UE_API FVector3d UE::Geometry::FGroupTopology::GetEdgeAveragePosition(int32 GroupEdgeID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636208)

Комментарий исходника

```
@return average position of edge (may not be on edge for curved edges)
```

<a id="sym-638517"></a>

## UE::Geometry::FGroupTopology::FindCornerNbrGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 346 · prototype

```
UE_API void UE::Geometry::FGroupTopology::FindCornerNbrGroups(int CornerID,TArray<int> & GroupsOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636210)

Комментарий исходника

```
Add all the groups connected to the given Corner to the GroupsOut list
```

<a id="sym-638518"></a>

## UE::Geometry::FGroupTopology::FindCornerNbrGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 348 · prototype

```
UE_API void UE::Geometry::FGroupTopology::FindCornerNbrGroups(const TArray<int> & CornerIDs,TArray<int> & GroupsOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636211)

Комментарий исходника

```
Add all the groups connected to the given Corners to the GroupsOut list
```

<a id="sym-638519"></a>

## UE::Geometry::FGroupTopology::ForCornerNbrEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 355 · prototype

```
UE_API void UE::Geometry::FGroupTopology::ForCornerNbrEdges(int CornerID,TFunctionRef<bool (int32 EdgeID)> ReturnTrueToContinue) const
```

Комментарий исходника

```
Helper that iterates over the group edges neighboring a particular corner.
@param ReturnTrueToContinue Function to call on all the group edges, which should return
 true if it wants iteration to continue, and false if it wants to exit early.
```

<a id="sym-638520"></a>

## UE::Geometry::FGroupTopology::FindCornerNbrEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 358 · prototype

```
UE_API void UE::Geometry::FGroupTopology::FindCornerNbrEdges(int CornerID,TArray<int> & EdgesOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636212)

Комментарий исходника

```
Add all the Edges connected to the given Corner to the EdgesOut list. This is somewhat expensive as there is no connection from Corners to Edges, must iterate over adjacent faces
```

<a id="sym-638521"></a>

## UE::Geometry::FGroupTopology::FindCornerNbrCorners

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 360 · prototype

```
UE_API void UE::Geometry::FGroupTopology::FindCornerNbrCorners(int CornerID,TArray<int> & CornersOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636215)

Комментарий исходника

```
Add all the Corners connected to the given Corner to the EdgesOut list. This is somewhat expensive as there is no connection from Corners to Corners, must iterate over adjacent faces/edges
```

<a id="sym-638522"></a>

## UE::Geometry::FGroupTopology::FindVertexNbrGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 363 · prototype

```
UE_API void UE::Geometry::FGroupTopology::FindVertexNbrGroups(int VertexID,TArray<int> & GroupsOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636216)

Комментарий исходника

```
Add all the groups connected to the given Mesh Vertex to the GroupsOut list
```

<a id="sym-638523"></a>

## UE::Geometry::FGroupTopology::FindVertexNbrGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 365 · prototype

```
UE_API void UE::Geometry::FGroupTopology::FindVertexNbrGroups(const TArray<int> & VertexIDs,TArray<int> & GroupsOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636217)

Комментарий исходника

```
Add all the groups connected to the given Mesh Vertices to the GroupsOut list
```

<a id="sym-638524"></a>

## UE::Geometry::FGroupTopology::ForGroupEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 373 · function

```
void UE::Geometry::FGroupTopology::ForGroupEdges(int GroupID,const FuncTakingFGroupEdgeAndInt & EdgeFunc) const
```

AST · строки 373–387

```
375 Объявляет — const FGroup* Group = FindGroupByID(GroupID);
376 Вызывает ensure(Group != nullptr)
377 Если (Group != nullptr)
379   Перебор — for (const FGroupBoundary& Boundary : Group->Boundaries)
381     Перебор — for (int EdgeIndex : Boundary.GroupEdges)
383       Вызывает EdgeFunc(Edges[EdgeIndex], EdgeIndex)
```

<a id="sym-638525"></a>

## UE::Geometry::FGroupTopology::ForGroupSetEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 395 · function

```
void UE::Geometry::FGroupTopology::ForGroupSetEdges(const IntIterableContainerType & GroupIDs,const FuncTakingFGroupEdgeAndInt & EdgeFunc) const
```

AST · строки 395–419

```
398 Объявляет — TArray<int> DoneEdges;
400 Перебор — for (int GroupID : GroupIDs)
402   Объявляет — const FGroup* Group = FindGroupByID(GroupID);
403   Вызывает ensure(Group != nullptr)
404   Если (Group != nullptr)
406     Перебор — for (const FGroupBoundary& Boundary : Group->Boundaries)
408       Перебор — for (int EdgeIndex : Boundary.GroupEdges)
410         Если (DoneEdges.Contains(EdgeIndex) == false)
412           Вызывает EdgeFunc(Edges[EdgeIndex], EdgeIndex)
413           Вызывает DoneEdges.Add(EdgeIndex)
```

<a id="sym-638526"></a>

## UE::Geometry::FGroupTopology::CollectGroupVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 422 · prototype

```
UE_API void UE::Geometry::FGroupTopology::CollectGroupVertices(int GroupID,TSet<int> & Vertices) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636218)

Комментарий исходника

```
Add all the vertices of the given GroupID to the Vertices set
```

<a id="sym-638527"></a>

## UE::Geometry::FGroupTopology::CollectGroupBoundaryVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 424 · prototype

```
UE_API void UE::Geometry::FGroupTopology::CollectGroupBoundaryVertices(int GroupID,TSet<int> & Vertices) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636219)

Комментарий исходника

```
Add all the group boundary vertices of the given GroupID to the Vertices set
```

<a id="sym-638528"></a>

## UE::Geometry::FGroupTopology::GetGroupEdgeTangent

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 430 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::GetGroupEdgeTangent(int GroupEdgeID,FVector3d & TangentOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636224)

Комментарий исходника

```
Calculate tangent of group edge, as direction from start to end endpoints
@return false if edge is degenerate or start == end
```

<a id="sym-638529"></a>

## UE::Geometry::FGroupTopology::GetGroupFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 435 · prototype

```
UE_API FFrame3d UE::Geometry::FGroupTopology::GetGroupFrame(int32 GroupID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636225)

Комментарий исходника

```
@return a 3D frame for the given group. Based on centroid of triangle centroids, so does not necessarily lie on group surface.
```

<a id="sym-638530"></a>

## UE::Geometry::FGroupTopology::GetSelectionFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 440 · prototype

```
UE_API FFrame3d UE::Geometry::FGroupTopology::GetSelectionFrame(const FGroupTopologySelection & Selection,FFrame3d * InitialLocalFrame=nullptr) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636226)

Комментарий исходника

```
@return a 3D frame for the given selection
```

<a id="sym-638531"></a>

## UE::Geometry::FGroupTopology::GetSelectionBounds

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 445 · prototype

```
UE_API FAxisAlignedBox3d UE::Geometry::FGroupTopology::GetSelectionBounds(const FGroupTopologySelection & Selection,TFunctionRef<FVector3d (const FVector3d &)> TransformFunc) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636227)

Комментарий исходника

```
@return A Bounding Box for the vertices of the current selection, with TransformFunc applied
```

<a id="sym-638532"></a>

## UE::Geometry::FGroupTopology::GetSelectedTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 451 · prototype

```
UE_API void UE::Geometry::FGroupTopology::GetSelectedTriangles(const FGroupTopologySelection & Selection,TArray<int32> & Triangles) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636229)

Комментарий исходника

```
Get the set of selected triangles for a given GroupTopologySelection
```

<a id="sym-638533"></a>

## UE::Geometry::FGroupTopology::IsEdgeAngleSharp

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 461 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::IsEdgeAngleSharp(const FDynamicMesh3 * Mesh,int32 SharedVid,const FIndex2i & AttachedGroupEdgeEids,double DotThreshold)
```

[Разбор связанной реализации](symbols-0637.md#sym-636230)

Комментарий исходника

```
Helper function for use with ShouldAddExtraCornerAtVert. Checks that the dot product of the two mesh edge
unit vectors starting from shared vertex is greater than or equal to the given threshold. Assumes that SharedVid 
actually is shared by the two edges, and returns false if either edge is degenerate.

@param DotThreshold Threshold usually set equal to FMathd::Cos(ThresholdDegrees * FMathd::DegToRad). The
  parameter is not degrees just to avoid that calculation on each invocation.
```

<a id="sym-638534"></a>

## UE::Geometry::FGroupTopology::IsCornerVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 482 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::IsCornerVertex(int VertexID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636189)

Комментарий исходника

```
@return true if given mesh vertex should be a Corner vertex. This looks at the actual mesh- it doesn't
 use the topology structures.
```

<a id="sym-638535"></a>

## UE::Geometry::FGroupTopology::ShouldVertBeCorner

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 491 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::ShouldVertBeCorner(int VertexID,bool * bIsExtraCornerOut=nullptr) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636190)

Комментарий исходника

```
Return true if the given vertex should be a corner based on the number of adjoining group edges or based on
ShouldAddExtraCornerAtVert, if provided.

@param bIsExtraCornerOut Set to true if the vertex didn't have 3 or more group adjoining edges, but was forced
 to be a corner by ShouldAddExtraCornerAtVert.
```

<a id="sym-638536"></a>

## UE::Geometry::FGroupTopology::ExtractGroupEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 495 · function

```
bool UE::Geometry::FGroupTopology::ExtractGroupEdges(FGroup & Group)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 495–495

```
495 Возвращает false
```

<a id="sym-638537"></a>

## UE::Geometry::FGroupTopology::GenerateBoundaryAndGroupEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 498 · prototype

```
UE_API bool UE::Geometry::FGroupTopology::GenerateBoundaryAndGroupEdges(FGroup & Group,TMap<int32,int32> & GroupEdgeMinEidToGroupEdgeID,TBitArray<> & VertCheckedForCorner)
```

[Разбор связанной реализации](symbols-0637.md#sym-636220)

Комментарий исходника

```
Generates group edges and boundary structs for given group. Returns false if failed to find group boundaries.
```

<a id="sym-638538"></a>

## UE::Geometry::FGroupTopology::MakeEdgeID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 501 · function

```
FIndex2i UE::Geometry::FGroupTopology::MakeEdgeID(int MeshEdgeID) const
```

Возвращает результат MakeEdgeGroupsPair с аргументами MeshEdgeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает MakeEdgeGroupsPair(MeshEdgeID)
```

<a id="sym-638539"></a>

## UE::Geometry::FGroupTopology::MakeEdgeID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 503 · function

```
FIndex2i UE::Geometry::FGroupTopology::MakeEdgeID(int Group1,int Group2) const
```

Возвращает результат MakeEdgeGroupsPair с аргументами Group1, Group2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–503

```
503 Возвращает MakeEdgeGroupsPair(Group1, Group2)
```

<a id="sym-638540"></a>

## UE::Geometry::FGroupTopology::MakeEdgeGroupsPair

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 505 · prototype

```
FIndex2i UE::Geometry::FGroupTopology::MakeEdgeGroupsPair(int MeshEdgeID) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638544)

<a id="sym-638541"></a>

## UE::Geometry::FGroupTopology::MakeEdgeGroupsPair

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 506 · prototype

```
FIndex2i UE::Geometry::FGroupTopology::MakeEdgeGroupsPair(int Group1,int Group2) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638545)

<a id="sym-638542"></a>

## UE::Geometry::FGroupTopology::FindExistingGroupEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 509 · function

```
int UE::Geometry::FGroupTopology::FindExistingGroupEdge(int GroupID,int OtherGroupID,int FirstVertexID,int SecondVertexID)
```

AST · строки 509–509

```
509 Возвращает 0
```

<a id="sym-638543"></a>

## UE::Geometry::FGroupTopology::GetAllVertexGroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 511 · prototype

```
UE_API void UE::Geometry::FGroupTopology::GetAllVertexGroups(int32 VertexID,TArray<int32> & GroupsOut) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636232)

<a id="sym-638544"></a>

## UE::Geometry::FGroupTopology::MakeEdgeGroupsPair

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 514 · function

```
FIndex2i UE::Geometry::FGroupTopology::MakeEdgeGroupsPair(int MeshEdgeID) const
```

AST · строки 514–526

```
516 Объявляет — FIndex2i EdgeTris = Mesh->GetEdgeT(MeshEdgeID);
518 Если (EdgeTris.B == FDynamicMesh3::InvalidID)
520   Возвращает FIndex2i(GetGroupID(EdgeTris.A), FDynamicMesh3::InvalidID)
522 Иначе
524   Возвращает MakeEdgeGroupsPair(GetGroupID(EdgeTris.A), GetGroupID(EdgeTris.B))
```

<a id="sym-638545"></a>

## UE::Geometry::FGroupTopology::MakeEdgeGroupsPair

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 528 · function

```
FIndex2i UE::Geometry::FGroupTopology::MakeEdgeGroupsPair(int Group1,int Group2) const
```

AST · строки 528–533

```
530 Вызывает check(Group1 != Group2)
531 Вызывает check(Group1 >= 0 && Group2 >= 0)
532 Возвращает (Group1 < Group2) ? FIndex2i(Group1, Group2) : FIndex2i(Group2, Group1)
```

<a id="sym-638546"></a>

## UE::Geometry::FGroupTopologySelection::IsSelectedTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 536 · function

```
bool UE::Geometry::FGroupTopologySelection::IsSelectedTriangle(const FDynamicMesh3 * Mesh,const FGroupTopology * Topology,int32 TriangleID) const
```

AST · строки 536–540

```
538 Объявляет — int GroupID = Topology->GetGroupID(TriangleID);
539 Возвращает SelectedGroupIDs.Contains(GroupID)
```

<a id="sym-638547"></a>

## UE::Geometry::FTriangleGroupTopology::FTriangleGroupTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 553 · function

```
UE::Geometry::FTriangleGroupTopology::FTriangleGroupTopology()
```

AST · строки 553–553

```
553 Пустое тело функции.
```

<a id="sym-638548"></a>

## UE::Geometry::FTriangleGroupTopology::FTriangleGroupTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 554 · prototype

```
UE_API UE::Geometry::FTriangleGroupTopology::FTriangleGroupTopology(const FDynamicMesh3 * Mesh,bool bAutoBuild)
```

[Разбор связанной реализации](symbols-0637.md#sym-636233)

<a id="sym-638549"></a>

## UE::Geometry::FTriangleGroupTopology::RebuildTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 556 · prototype

```
UE_API bool UE::Geometry::FTriangleGroupTopology::RebuildTopology()
```

[Разбор связанной реализации](symbols-0637.md#sym-636234)

<a id="sym-638550"></a>

## UE::Geometry::FTriangleGroupTopology::GetGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/GroupTopology.h, строка 558 · function

```
int UE::Geometry::FTriangleGroupTopology::GetGroupID(int TriangleID) const
```

AST · строки 558–561

```
560 Возвращает TriangleID
```

<a id="sym-638551"></a>

## UE::Geometry::FEdgeConstraint::FEdgeConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 58 · function

```
UE::Geometry::FEdgeConstraint::FEdgeConstraint()
```

AST · строки 58–64

```
60 Записывает в RefineFlags значение EEdgeRefineFlags::NoConstraint
61 Записывает в Target значение nullptr
62 Записывает в TrackingSetID значение -1
63 Записывает в DistanceToleranceSq значение -1.f
```

<a id="sym-638552"></a>

## UE::Geometry::FEdgeConstraint::FEdgeConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 66 · function

```
UE::Geometry::FEdgeConstraint::FEdgeConstraint(EEdgeRefineFlags ConstraintFlags)
```

AST · строки 66–71

```
68 Записывает в RefineFlags значение ConstraintFlags
69 Записывает в Target значение nullptr
70 Записывает в TrackingSetID значение -1
```

<a id="sym-638553"></a>

## UE::Geometry::FEdgeConstraint::FEdgeConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 73 · function

```
UE::Geometry::FEdgeConstraint::FEdgeConstraint(EEdgeRefineFlags ConstraintFlags,IProjectionTarget * TargetIn)
```

AST · строки 73–78

```
75 Записывает в RefineFlags значение ConstraintFlags
76 Записывает в Target значение TargetIn
77 Записывает в TrackingSetID значение -1
```

<a id="sym-638554"></a>

## UE::Geometry::FEdgeConstraint::CanFlip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 81 · function

```
bool UE::Geometry::FEdgeConstraint::CanFlip() const
```

AST · строки 81–84

```
83 Возвращает ((int)RefineFlags & (int)EEdgeRefineFlags::NoFlip) == 0
```

<a id="sym-638555"></a>

## UE::Geometry::FEdgeConstraint::CanSplit

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 87 · function

```
bool UE::Geometry::FEdgeConstraint::CanSplit() const
```

Возвращает результат CanSplit с аргументами RefineFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает CanSplit(RefineFlags)
```

<a id="sym-638556"></a>

## UE::Geometry::FEdgeConstraint::CanCollapse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 93 · function

```
bool UE::Geometry::FEdgeConstraint::CanCollapse() const
```

Возвращает результат CanCollapse с аргументами RefineFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает CanCollapse(RefineFlags)
```

<a id="sym-638557"></a>

## UE::Geometry::FEdgeConstraint::CanMergeTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 98 · function

```
bool UE::Geometry::FEdgeConstraint::CanMergeTopology() const
```

Возвращает результат CanMergeTopology с аргументами RefineFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает CanMergeTopology(RefineFlags)
```

<a id="sym-638558"></a>

## UE::Geometry::FEdgeConstraint::NoModifications

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 104 · function

```
bool UE::Geometry::FEdgeConstraint::NoModifications() const
```

Возвращает результат NoModifications с аргументами RefineFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает NoModifications(RefineFlags)
```

<a id="sym-638559"></a>

## UE::Geometry::FEdgeConstraint::IsUnconstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 110 · function

```
bool UE::Geometry::FEdgeConstraint::IsUnconstrained() const
```

AST · строки 110–113

```
112 Возвращает RefineFlags == EEdgeRefineFlags::NoConstraint && Target == nullptr
```

<a id="sym-638560"></a>

## UE::Geometry::FEdgeConstraint::Unconstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 116 · function

```
FEdgeConstraint UE::Geometry::FEdgeConstraint::Unconstrained()
```

Возвращает результат FEdgeConstraint с аргументами EEdgeRefineFlags::NoConstraint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает FEdgeConstraint(EEdgeRefineFlags::NoConstraint)
```

<a id="sym-638561"></a>

## UE::Geometry::FEdgeConstraint::NoFlips

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 119 · function

```
FEdgeConstraint UE::Geometry::FEdgeConstraint::NoFlips()
```

Возвращает результат FEdgeConstraint с аргументами EEdgeRefineFlags::NoFlip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает FEdgeConstraint(EEdgeRefineFlags::NoFlip)
```

<a id="sym-638562"></a>

## UE::Geometry::FEdgeConstraint::SplitsOnly

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 122 · function

```
FEdgeConstraint UE::Geometry::FEdgeConstraint::SplitsOnly()
```

Возвращает результат FEdgeConstraint с аргументами EEdgeRefineFlags::SplitsOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает FEdgeConstraint(EEdgeRefineFlags::SplitsOnly)
```

<a id="sym-638563"></a>

## UE::Geometry::FEdgeConstraint::FullyConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 125 · function

```
FEdgeConstraint UE::Geometry::FEdgeConstraint::FullyConstrained()
```

Возвращает результат FEdgeConstraint с аргументами EEdgeRefineFlags::FullyConstrained. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает FEdgeConstraint(EEdgeRefineFlags::FullyConstrained)
```

<a id="sym-638564"></a>

## UE::Geometry::FEdgeConstraint::CanFlip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 128 · function

```
bool UE::Geometry::FEdgeConstraint::CanFlip(const EEdgeRefineFlags Flags)
```

AST · строки 128–131

```
130 Возвращает ((int)Flags & (int)EEdgeRefineFlags::NoFlip) == 0
```

<a id="sym-638565"></a>

## UE::Geometry::FEdgeConstraint::CanSplit

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 134 · function

```
bool UE::Geometry::FEdgeConstraint::CanSplit(const EEdgeRefineFlags Flags)
```

AST · строки 134–137

```
136 Возвращает ((int)Flags & (int)EEdgeRefineFlags::NoSplit) == 0
```

<a id="sym-638566"></a>

## UE::Geometry::FEdgeConstraint::CanCollapse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 140 · function

```
bool UE::Geometry::FEdgeConstraint::CanCollapse(const EEdgeRefineFlags Flags)
```

AST · строки 140–143

```
142 Возвращает ((int)Flags & (int)EEdgeRefineFlags::NoCollapse) == 0
```

<a id="sym-638567"></a>

## UE::Geometry::FEdgeConstraint::CanMergeTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 145 · function

```
bool UE::Geometry::FEdgeConstraint::CanMergeTopology(const EEdgeRefineFlags Flags)
```

AST · строки 145–148

```
147 Возвращает ((int)Flags & (int)EEdgeRefineFlags::NoTopologyMerge) == 0
```

<a id="sym-638568"></a>

## UE::Geometry::FEdgeConstraint::NoModifications

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 151 · function

```
bool UE::Geometry::FEdgeConstraint::NoModifications(const EEdgeRefineFlags Flags)
```

AST · строки 151–154

```
153 Возвращает ((int)Flags & (int)EEdgeRefineFlags::FullyConstrained) == (int)EEdgeRefineFlags::FullyConstrained
```

<a id="sym-638569"></a>

## UE::Geometry::FVertexConstraint::FVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 181 · function

```
UE::Geometry::FVertexConstraint::FVertexConstraint()
```

AST · строки 181–186

```
181 Инициализирует — : bCannotDelete(false), bCanMove(false), FixedSetID(InvalidSetID), Target(nullptr)
186 Пустое тело функции.
```

<a id="sym-638570"></a>

## UE::Geometry::FVertexConstraint::FVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 188 · function

```
UE::Geometry::FVertexConstraint::FVertexConstraint(bool bCannotDelete,bool bCanMove,int FixedSetID=InvalidSetID)
```

AST · строки 188–193

```
188 Инициализирует — : bCannotDelete(bCannotDelete), bCanMove(bCanMove), FixedSetID(FixedSetID), Target(nullptr)
193 Пустое тело функции.
```

<a id="sym-638571"></a>

## UE::Geometry::FVertexConstraint::FVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 195 · function

```
UE::Geometry::FVertexConstraint::FVertexConstraint(IProjectionTarget * Target,int FixedSetID=InvalidSetID)
```

AST · строки 195–200

```
195 Инициализирует — : bCannotDelete(false), bCanMove(true), FixedSetID(FixedSetID), Target(Target)
200 Пустое тело функции.
```

<a id="sym-638572"></a>

## UE::Geometry::FVertexConstraint::IsUnconstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 202 · function

```
bool UE::Geometry::FVertexConstraint::IsUnconstrained() const
```

AST · строки 202–205

```
204 Возвращает ( (bCanMove == true) && (bCannotDelete == false) && (Target == nullptr) )
```

<a id="sym-638573"></a>

## UE::Geometry::FVertexConstraint::Unconstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 208 · function

```
FVertexConstraint UE::Geometry::FVertexConstraint::Unconstrained()
```

Возвращает результат FVertexConstraint с аргументами false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает FVertexConstraint(false, true)
```

<a id="sym-638574"></a>

## UE::Geometry::FVertexConstraint::FullyConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 211 · function

```
FVertexConstraint UE::Geometry::FVertexConstraint::FullyConstrained()
```

Возвращает результат FVertexConstraint с аргументами true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает FVertexConstraint(true, false)
```

<a id="sym-638575"></a>

## UE::Geometry::FVertexConstraint::PermanentMovable

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 214 · function

```
FVertexConstraint UE::Geometry::FVertexConstraint::PermanentMovable()
```

Возвращает результат FVertexConstraint с аргументами true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает FVertexConstraint(true, true)
```

<a id="sym-638576"></a>

## UE::Geometry::FVertexConstraint::CombineConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 218 · function

```
void UE::Geometry::FVertexConstraint::CombineConstraint(const FVertexConstraint & OtherConstraint)
```

AST · строки 218–224

```
220 Записывает в bCannotDelete значение bCannotDelete || OtherConstraint.bCannotDelete
221 Записывает в bCanMove значение bCanMove && OtherConstraint.bCanMove
223 Записывает в Target значение OtherConstraint.Target
```

<a id="sym-638577"></a>

## UE::Geometry::FMeshConstraintCurve::Project

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 233 · function

```
FVector3d UE::Geometry::FMeshConstraintCurve::Project(const FVector3d & Point,int)
```

AST · строки 233–247

```
235 Объявляет — int32 NearestSegmentIdx_Unused;
236 Объявляет — double DistSq_Unused, UnitParam_Unused;
237 Объявляет — FVector3d ClosestPoint;
238 Если (CurveUtil::ProjectToCurve<double, FVector3d>(Vertices, false, Point, DistSq_Unused, NearestSegmentIdx_Unused, ClosestPoint, UnitParam_Unused, nullptr))
240   Возвращает ClosestPoint
242 Иначе
245   Возвращает Point
```

<a id="sym-638578"></a>

## UE::Geometry::FMeshConstraints::FMeshConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 278 · function

```
UE::Geometry::FMeshConstraints::FMeshConstraints()
```

Выполняет присваивание FixedSetIDCounter из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–281

```
280 Записывает в FixedSetIDCounter значение 0
```

<a id="sym-638579"></a>

## UE::Geometry::FMeshConstraints::AllocateSetID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 284 · function

```
int UE::Geometry::FMeshConstraints::AllocateSetID()
```

AST · строки 284–287

```
286 Возвращает FixedSetIDCounter++
```

<a id="sym-638580"></a>

## UE::Geometry::FMeshConstraints::GetEdgeConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 290 · function

```
const TMap<int,FEdgeConstraint> & UE::Geometry::FMeshConstraints::GetEdgeConstraints() const
```

Границы Ctags · строки 290–293

```
292 Возвращает Edges
```

<a id="sym-638581"></a>

## UE::Geometry::FMeshConstraints::GetVertexConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 296 · function

```
const TMap<int,FVertexConstraint> & UE::Geometry::FMeshConstraints::GetVertexConstraints() const
```

Границы Ctags · строки 296–299

```
298 Возвращает Vertices
```

<a id="sym-638582"></a>

## UE::Geometry::FMeshConstraints::HasConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 303 · function

```
bool UE::Geometry::FMeshConstraints::HasConstraints() const
```

AST · строки 303–306

```
305 Возвращает Edges.Num() > 0 || Vertices.Num() > 0
```

<a id="sym-638583"></a>

## UE::Geometry::FMeshConstraints::HasEdgeConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 311 · function

```
bool UE::Geometry::FMeshConstraints::HasEdgeConstraint(int EdgeID) const
```

AST · строки 311–314

```
313 Возвращает Edges.Find(EdgeID) != nullptr
```

<a id="sym-638584"></a>

## UE::Geometry::FMeshConstraints::GetEdgeConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 317 · function

```
FEdgeConstraint UE::Geometry::FMeshConstraints::GetEdgeConstraint(int EdgeID) const
```

AST · строки 317–328

```
319 Объявляет — const FEdgeConstraint* Found = Edges.Find(EdgeID);
320 Если (Found == nullptr)
322   Возвращает FEdgeConstraint::Unconstrained()
324 Иначе
326   Возвращает *Found
```

<a id="sym-638585"></a>

## UE::Geometry::FMeshConstraints::GetEdgeConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 331 · function

```
bool UE::Geometry::FMeshConstraints::GetEdgeConstraint(int EdgeID,FEdgeConstraint & ConstraintOut) const
```

AST · строки 331–343

```
333 Объявляет — const FEdgeConstraint* Found = Edges.Find(EdgeID);
334 Если (Found == nullptr)
336   Возвращает false
338 Иначе
340   Записывает в ConstraintOut значение *Found
341   Возвращает true
```

<a id="sym-638586"></a>

## UE::Geometry::FMeshConstraints::SetOrUpdateEdgeConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 346 · function

```
void UE::Geometry::FMeshConstraints::SetOrUpdateEdgeConstraint(int EdgeID,const FEdgeConstraint & ec)
```

Передаёт управление Edges.Add с аргументами EdgeID, ec. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает Edges.Add(EdgeID, ec)
```

<a id="sym-638587"></a>

## UE::Geometry::FMeshConstraints::ClearEdgeConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 352 · function

```
void UE::Geometry::FMeshConstraints::ClearEdgeConstraint(int EdgeID)
```

Передаёт управление Edges.Remove с аргументами EdgeID. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает Edges.Remove(EdgeID)
```

<a id="sym-638588"></a>

## UE::Geometry::FMeshConstraints::FindConstrainedEdgesBySetID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 359 · function

```
void UE::Geometry::FMeshConstraints::FindConstrainedEdgesBySetID(int SetID,TArray<int> & FoundListOut) const
```

AST · строки 359–368

```
361 Перебор — for (const TPair<int, FEdgeConstraint>& pair : Edges)
363   Если (pair.Value.TrackingSetID == SetID)
365     Вызывает FoundListOut.Add(pair.Key)
```

<a id="sym-638589"></a>

## UE::Geometry::FMeshConstraints::HasVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 373 · function

```
bool UE::Geometry::FMeshConstraints::HasVertexConstraint(int VertexID) const
```

AST · строки 373–376

```
375 Возвращает Vertices.Find(VertexID) != nullptr
```

<a id="sym-638590"></a>

## UE::Geometry::FMeshConstraints::GetVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 380 · function

```
FVertexConstraint UE::Geometry::FMeshConstraints::GetVertexConstraint(int VertexID) const
```

AST · строки 380–391

```
382 Объявляет — const FVertexConstraint* Found = Vertices.Find(VertexID);
383 Если (Found == nullptr)
385   Возвращает FVertexConstraint::Unconstrained()
387 Иначе
389   Возвращает *Found
```

<a id="sym-638591"></a>

## UE::Geometry::FMeshConstraints::GetVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 394 · function

```
bool UE::Geometry::FMeshConstraints::GetVertexConstraint(int VertexID,FVertexConstraint & ConstraintOut) const
```

AST · строки 394–406

```
396 Объявляет — const FVertexConstraint* Found = Vertices.Find(VertexID);
397 Если (Found == nullptr)
399   Возвращает false
401 Иначе
403   Записывает в ConstraintOut значение *Found
404   Возвращает true
```

<a id="sym-638592"></a>

## UE::Geometry::FMeshConstraints::SetOrUpdateVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 409 · function

```
void UE::Geometry::FMeshConstraints::SetOrUpdateVertexConstraint(int VertexID,const FVertexConstraint & vc)
```

Передаёт управление Vertices.Add с аргументами VertexID, vc. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает Vertices.Add(VertexID, vc)
```

<a id="sym-638593"></a>

## UE::Geometry::FMeshConstraints::SetOrCombineVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 414 · function

```
void UE::Geometry::FMeshConstraints::SetOrCombineVertexConstraint(int VertexID,const FVertexConstraint & vc)
```

AST · строки 414–425

```
416 Объявляет — FVertexConstraint* Found = Vertices.Find(VertexID);
417 Если (Found != nullptr)
419   Вызывает Found->CombineConstraint(vc)
421 Иначе
423   Вызывает Vertices.Add(VertexID, vc)
```

<a id="sym-638594"></a>

## UE::Geometry::FMeshConstraints::ClearVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraints.h, строка 428 · function

```
void UE::Geometry::FMeshConstraints::ClearVertexConstraint(int VertexID)
```

Передаёт управление Vertices.Remove с аргументами VertexID. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает Vertices.Remove(VertexID)
```

<a id="sym-638595"></a>

## UE::Geometry::FMeshConstraintsUtil::ConstrainAllSeams

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraintsUtil.h, строка 35 · prototype

```
UE_API void UE::Geometry::FMeshConstraintsUtil::ConstrainAllSeams(FMeshConstraints & Constraints,const FDynamicMesh3 & Mesh,bool bAllowSplits,bool bAllowSmoothing,bool bParallel=true)
```

[Разбор связанной реализации](symbols-0637.md#sym-636235)

Комментарий исходника

```
Constrain all attribute seams for all overlays of a mesh
@param Constraints the set of constraints to add to
@param Mesh the mesh to constrain
@param bAllowSplits should we allow constrained edges to be split
@param bAllowSmoothing should we allow constrained vertices to be smoothed
@param bParallel should we run the algo in parallel
```

<a id="sym-638596"></a>

## UE::Geometry::FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraintsUtil.h, строка 49 · prototype

```
UE_API void UE::Geometry::FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams(FMeshConstraints & Constraints,const FDynamicMesh3 & Mesh,EEdgeRefineFlags MeshBoundaryConstraint,EEdgeRefineFlags GroupBoundaryConstraint,EEdgeRefineFlags MaterialBoundaryConstraint,bool bAllowSeamSplits,bool bAllowSeamSmoothing,bool bAllowSeamCollpase=false,bool bParallel=true)
```

[Разбор связанной реализации](symbols-0637.md#sym-636237)

Комментарий исходника

```
Constrain all attribute seams for all overlays of a mesh and different types of boundaries on the mesh
@param Constraints the set of constraints to add to
@param Mesh the mesh to constrain
@param MeshBoundaryConstraint the constraints to place on Mesh boundaries
@param GroupBoundaryConstraint the constraints to place on boundaries between polygon groups
@param MaterialBoundaryConstraint the constraints to place on boundaries between different materials
@param bAllowSplits should we allow constrained edges to be split
@param bAllowSmoothing should we allow constrained vertices to be smoothed
@param bAllowSeamCollapse should we allow seam edges to collapse
@param bParallel should we run the algo in parallel
```

<a id="sym-638597"></a>

## UE::Geometry::FMeshConstraintsUtil::ConstrainSeamsInEdgeROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraintsUtil.h, строка 66 · prototype

```
UE_API void UE::Geometry::FMeshConstraintsUtil::ConstrainSeamsInEdgeROI(FMeshConstraints & Constraints,const FDynamicMesh3 & Mesh,const TArray<int> & EdgeROI,bool bAllowSplits,bool bAllowSmoothing,bool bParallel=true)
```

[Разбор связанной реализации](symbols-0637.md#sym-636239)

Комментарий исходника

```
Constrain all attribute seams for all overlays of a mesh, for edges in the edge array. This includes edges in 
s	 * EdgeROI that are seams, as well as vertices incident to edges in EdgeROI that are on seams.
@param Constraints the set of constraints to add to
@param Mesh the mesh to constrain
@param EdgeROI list of edges to try to constrain
@param bAllowSplits should we allow constrained edges to be split
@param bAllowSmoothing should we allow constrained vertices to be smoothed
```

<a id="sym-638598"></a>

## UE::Geometry::FMeshConstraintsUtil::ConstrainROIBoundariesInEdgeROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraintsUtil.h, строка 78 · prototype

```
UE_API void UE::Geometry::FMeshConstraintsUtil::ConstrainROIBoundariesInEdgeROI(FMeshConstraints & Constraints,const FDynamicMesh3 & Mesh,const TSet<int> & EdgeROI,const TSet<int> & TriangleROI,bool bAllowSplits,bool bAllowSmoothing)
```

[Разбор связанной реализации](symbols-0637.md#sym-636241)

Комментарий исходника

```
Constrain each edge in the EdgeROI set that is incident on exactly one triangle in the TriangleROI set
@param Constraints the set of constraints to add to
@param Mesh the mesh to constrain
@param EdgeROI set of edges to try to constrain
@param TriangleROI set of triangles that determine whether an edge is a "boundary"
@param bAllowSplits should we allow constrained edges to be split
@param bAllowSmoothing should we allow constrained vertices to be smoothed
```

<a id="sym-638599"></a>

## UE::Geometry::FMeshConstraintsUtil::ConstrainSeams

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraintsUtil.h, строка 92 · function

```
void UE::Geometry::FMeshConstraintsUtil::ConstrainSeams(FMeshConstraints & Constraints,const FDynamicMesh3 & Mesh,const TDynamicMeshOverlay<RealType,ElementSize> & Overlay)
```

AST · строки 92–104

```
94 Перебор — for (int EdgeID : Mesh.EdgeIndicesItr())
96   Если (Overlay.IsSeamEdge(EdgeID))
98     Вызывает Constraints.SetOrUpdateEdgeConstraint(EdgeID, FEdgeConstraint::FullyConstrained())
99     Объявляет — FIndex2i EdgeVerts = Mesh.GetEdgeV(EdgeID);
100     Вызывает Constraints.SetOrUpdateVertexConstraint(EdgeVerts.A, FVertexConstraint::FullyConstrained())
101     Вызывает Constraints.SetOrUpdateVertexConstraint(EdgeVerts.B, FVertexConstraint::FullyConstrained())
```

<a id="sym-638600"></a>

## UE::Geometry::FMeshConstraintsUtil::FullyConstrainEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraintsUtil.h, строка 114 · function

```
void UE::Geometry::FMeshConstraintsUtil::FullyConstrainEdges(FMeshConstraints & Constraints,const FDynamicMesh3 & Mesh,iter BeginEdges,iter EndEdges)
```

AST · строки 114–128

```
116 Цикл с условием — while (BeginEdges != EndEdges)
118   Объявляет — int EdgeID = *BeginEdges;
119   Если (Mesh.IsEdge(EdgeID))
121     Вызывает Constraints.SetOrUpdateEdgeConstraint(EdgeID, FEdgeConstraint::FullyConstrained())
122     Объявляет — FIndex2i EdgeVerts = Mesh.GetEdgeV(EdgeID);
123     Вызывает Constraints.SetOrUpdateVertexConstraint(EdgeVerts.A, FVertexConstraint::FullyConstrained())
124     Вызывает Constraints.SetOrUpdateVertexConstraint(EdgeVerts.B, FVertexConstraint::FullyConstrained())
126   Операция — BeginEdges++
```

<a id="sym-638601"></a>

## UE::Geometry::FMeshConstraintsUtil::FullyConstrainEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraintsUtil.h, строка 138 · function

```
void UE::Geometry::FMeshConstraintsUtil::FullyConstrainEdges(FMeshConstraints & Constraints,const FDynamicMesh3 & Mesh,EnumerableType Enumerable)
```

AST · строки 138–150

```
140 Перебор — for ( int EdgeID : Enumerable)
142   Если (Mesh.IsEdge(EdgeID))
144     Вызывает Constraints.SetOrUpdateEdgeConstraint(EdgeID, FEdgeConstraint::FullyConstrained())
145     Объявляет — FIndex2i EdgeVerts = Mesh.GetEdgeV(EdgeID);
146     Вызывает Constraints.SetOrUpdateVertexConstraint(EdgeVerts.A, FVertexConstraint::FullyConstrained())
147     Вызывает Constraints.SetOrUpdateVertexConstraint(EdgeVerts.B, FVertexConstraint::FullyConstrained())
```

<a id="sym-638602"></a>

## UE::Geometry::FMeshConstraintsUtil::ConstrainEdgeBoundariesAndSeams

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraintsUtil.h, строка 166 · prototype

```
UE_API bool UE::Geometry::FMeshConstraintsUtil::ConstrainEdgeBoundariesAndSeams(const int EdgeID,const FDynamicMesh3 & Mesh,const EEdgeRefineFlags MeshBoundaryConstraint,const EEdgeRefineFlags GroupBoundaryConstraint,const EEdgeRefineFlags MaterialBoundaryConstraint,const EEdgeRefineFlags SeamEdgeConstraint,const bool bAllowSeamSmoothing,FEdgeConstraint & EdgeConstraint,FVertexConstraint & VertexConstraintA,FVertexConstraint & VertexConstraintB)
```

[Разбор связанной реализации](symbols-0637.md#sym-636242)

Комментарий исходника

```
Constrain all attribute seams for all overlays of a mesh and different types of boundaries on the mesh
@param EdgeID the edge in Mesh to constrain
@param Mesh the mesh to constrain
@param MeshBoundaryConstraint the constraint policy for Mesh boundaries
@param GroupBoundaryConstraint the constraint policy for boundaries between polygon groups
@param MaterialBoundaryConstraint the constraint policy for boundaries between different materials
@param SeamEdgeConstraint  the constraint policy for attribute (e.g. uv, normals ) seams
@param bAllowSmoothing should we allow constrained vertices to be smoothed
@param EdgeConstraint [out] edge constraint to be updated
@param VertexConstraintA [out] vertex constraint to be updated on return
@param VertexConstraintB [out] vertex constraint to be updated on return
@return false if no constraint is needed for this edge
```

<a id="sym-638603"></a>

## UE::Geometry::FMeshConstraintsUtil::SetBoundaryConstraintsWithProjection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraintsUtil.h, строка 194 · prototype

```
UE_API void UE::Geometry::FMeshConstraintsUtil::SetBoundaryConstraintsWithProjection(FMeshConstraints & Constraints,const EBoundaryType BoundaryToConstrain,const FDynamicMesh3 & Mesh,double CornerAngleThreshold=45.0,float CurveConstraintToleranceDistance=-1.f)
```

[Разбор связанной реализации](symbols-0637.md#sym-636247)

Комментарий исходника

```
Create polycurve projection targets at group boundaries. 
Vertices on multiple boundaries are fixed, as well as vertices at boundary "corners" 
(where the angle formed between adjacent boundary edges is above a given threshold.)

@param Constraints (out) constraint data to add new constraints to
@param Mesh the mesh to constrain
@param CornerAngleThreshold angle threshold (in degrees) above which adjacent edges are considered a corner
@param CurveConstraintToleranceDistance threshold distance used to limit how far edges should be allowed to deviate from their constraint curves
```

<a id="sym-638604"></a>

## UE::Geometry::FMeshConstraintsUtil::FMeshConstraintsUtil

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshConstraintsUtil.h, строка 202 · prototype

```
UE::Geometry::FMeshConstraintsUtil::FMeshConstraintsUtil()
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-638605"></a>

## UE::MeshCurvature::MeanCurvatureNormal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshCurvature.h, строка 24 · prototype

```
FVector3d UE::MeshCurvature::MeanCurvatureNormal(const FDynamicMesh3 & Mesh,int32 VertexIndex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636250)

Комментарий исходника

```
Calculate the Discrete Mean-Curvature Normal at a vertex as defined by discrete differential geometry.
Based on Eq 8 from "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds", Meyer et al 2002
The Discrete Mean-Curvature Normal is (2.0 * MeanCurvature * SurfaceNormal)    ((unclear why it has the 2.0))
```

<a id="sym-638606"></a>

## UE::MeshCurvature::MeanCurvatureNormal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshCurvature.h, строка 33 · prototype

```
FVector3d UE::MeshCurvature::MeanCurvatureNormal(const FDynamicMesh3 & Mesh,int32 VertexIndex,TFunctionRef<FVector3d (int32)> VertexPositionFunc)
```

[Разбор связанной реализации](symbols-0637.md#sym-636252)

Комментарий исходника

```
Calculate the Discrete Mean-Curvature Normal at a vertex as defined by discrete differential geometry.
Based on Eq 8 from "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds", Meyer et al 2002
The Discrete Mean-Curvature Normal is (2.0 * MeanCurvature * SurfaceNormal)    ((unclear why it has the 2.0))
@param VertexPositionFunc use positions returned by this function instead of mesh positions
```

<a id="sym-638607"></a>

## UE::MeshCurvature::GaussianCurvature

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshCurvature.h, строка 41 · prototype

```
double UE::MeshCurvature::GaussianCurvature(const FDynamicMesh3 & Mesh,int32 VertexIndex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636255)

Комментарий исходника

```
Calculate the Discrete Gaussian Curvature at a vertex as defined by discrete differential geometry
Based on Eq 9 from "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds", Meyer et al 2002
```

<a id="sym-638608"></a>

## UE::MeshCurvature::GaussianCurvature

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshCurvature.h, строка 48 · prototype

```
double UE::MeshCurvature::GaussianCurvature(const FDynamicMesh3 & Mesh,int32 VertexIndex,TFunctionRef<FVector3d (int32)> VertexPositionFunc)
```

[Разбор связанной реализации](symbols-0637.md#sym-636257)

Комментарий исходника

```
Calculate the Discrete Gaussian Curvature at a vertex as defined by discrete differential geometry
Based on Eq 9 from "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds", Meyer et al 2002
@param VertexPositionFunc use positions returned by this function instead of mesh positions
```

<a id="sym-638609"></a>

## UE::Geometry::FMeshVertexCurvatureCache::Num

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshCurvature.h, строка 83 · function

```
int32 UE::Geometry::FMeshVertexCurvatureCache::Num() const
```

Возвращает результат Curvatures.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает Curvatures.Num()
```

<a id="sym-638610"></a>

## UE::Geometry::FMeshVertexCurvatureCache::operator []

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshCurvature.h, строка 84 · function

```
const FVertexCurvature & UE::Geometry::FMeshVertexCurvatureCache::operator [](int32 Index) const
```

Возвращает результат индексирования Curvatures значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Curvatures.

Границы Ctags · строки 84–84

```
84 Возвращает Curvatures[Index]
```

<a id="sym-638611"></a>

## UE::Geometry::FMeshVertexCurvatureCache::BuildAll

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshCurvature.h, строка 86 · prototype

```
UE_API void UE::Geometry::FMeshVertexCurvatureCache::BuildAll(const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636258)

<a id="sym-638612"></a>

## UE::Geometry::FMeshDerivatives::InteriorAngleGradient

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshDerivatives.h, строка 30 · prototype

```
FVector3d UE::Geometry::FMeshDerivatives::InteriorAngleGradient(const FDynamicMesh3 & Mesh,int32 TriangleIndex,int32 VertexIndex,int32 WRTVertexIndex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636260)

Комментарий исходника

```
Gradient of the interior angle of a vertex within a triangle

@param Mesh			 Surface mesh to consider
@param TriangleIndex  The triangle whose interior angle is considered
@param VertexIndex	 The vertex whose interior angle gradient is computed (note this a global mesh vertex index, not [0,1,2])
@param WRTVertexIndex The gradient is computed with respect to this vertex's position
@return 3x1 gradient of interior angle with respect to the specified vertex position
```

<a id="sym-638613"></a>

## UE::Geometry::FMeshDerivatives::TriangleNormalGradient

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshDerivatives.h, строка 40 · prototype

```
FMatrix3d UE::Geometry::FMeshDerivatives::TriangleNormalGradient(const FDynamicMesh3 & Mesh,int32 TriangleIndex,int32 WRTVertexIndex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636261)

Комментарий исходника

```
Gradient of the unit-length triangle normal

@param Mesh			 Surface mesh to consider
@param TriangleIndex  Which triangle to compute the normal gradient for
@param WRTVertexIndex The gradient is computed with respect to this vertex's position
@return 3x3 Jacobian of the the triangle normal with respect to the specified vertex position
```

<a id="sym-638614"></a>

## UE::Geometry::FMeshDerivatives::TriangleAreaScaledNormalGradient

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshDerivatives.h, строка 50 · prototype

```
FMatrix3d UE::Geometry::FMeshDerivatives::TriangleAreaScaledNormalGradient(const FDynamicMesh3 & Mesh,int32 TriangleIndex,int32 WRTVertexIndex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636262)

Комментарий исходника

```
Gradient of the triangle normal scaled by triangle area

@param Mesh           Surface mesh to consider
@param TriangleIndex  Triangle for which to compute the gradient of the area-scaled normal
@param WRTVertexIndex The gradient is computed with respect to this vertex's position
@return 3x3 Jacobian of the the area-scaled triangle normal with respect to the specified vertex position
```

<a id="sym-638615"></a>

## UE::Geometry::FMeshPaths::FMeshPaths

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshPaths.h, строка 24 · function

```
UE::Geometry::FMeshPaths::FMeshPaths(const FDynamicMesh3 * Mesh,const TSet<int> & Edges)
```

AST · строки 24–27

```
24 Инициализирует — : Mesh(Mesh), Edges(Edges)
27 Пустое тело функции.
```

<a id="sym-638616"></a>

## UE::Geometry::FMeshPaths::Compute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshPaths.h, строка 37 · prototype

```
UE_API bool UE::Geometry::FMeshPaths::Compute()
```

[Разбор связанной реализации](symbols-0637.md#sym-636265)

Комментарий исходника

```
Find connected simple paths made up of edges in the input Edges structure
```

<a id="sym-638617"></a>

## UE::Geometry::FMeshPaths::GetNextEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshPaths.h, строка 50 · prototype

```
UE_API int UE::Geometry::FMeshPaths::GetNextEdge(int CurrentEdge,int FromVertex,int & CrossedVertex) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636264)

Комментарий исходника

```
Find an edge adjacent to CurrentEdge which is in both the Edges and UnvisitedEdges set.
Consider only edges incident on CrossedVertex, which is the vertex belonging to CurrentEdge that is not FromVertex.
Do not consider an adjacent edge if CrossedVertex is incident on more than 2 input Edges (i.e. we've hit a corner).
```

<a id="sym-638618"></a>

## UE::Geometry::FMeshRefinerBaseFixLayout::~FMeshRefinerBaseFixLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 22 · prototype

```
UE::Geometry::FMeshRefinerBaseFixLayout::~FMeshRefinerBaseFixLayout()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638619"></a>

## UE::Geometry::FMeshRefinerBase::FMeshRefinerBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 43 · function

```
UE::Geometry::FMeshRefinerBase::FMeshRefinerBase(FDynamicMesh3 * MeshIn)
```

Выполняет присваивание this->Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в this->Mesh значение MeshIn
```

<a id="sym-638620"></a>

## UE::Geometry::FMeshRefinerBase::FMeshRefinerBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 48 · function

```
UE::Geometry::FMeshRefinerBase::FMeshRefinerBase()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-638621"></a>

## UE::Geometry::FMeshRefinerBase::FMeshRefinerBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 102 · prototype

```
UE::Geometry::FMeshRefinerBase::FMeshRefinerBase(const FMeshRefinerBase &)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-638622"></a>

## UE::Geometry::FMeshRefinerBase::FMeshRefinerBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 103 · prototype

```
UE::Geometry::FMeshRefinerBase::FMeshRefinerBase(FMeshRefinerBase &&)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-638623"></a>

## UE::Geometry::FMeshRefinerBase::operator =

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 104 · prototype

```
FMeshRefinerBase & UE::Geometry::FMeshRefinerBase::operator =(const FMeshRefinerBase &)
```

Явное объявление · строки 104–104

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-638624"></a>

## UE::Geometry::FMeshRefinerBase::operator =

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 105 · prototype

```
FMeshRefinerBase & UE::Geometry::FMeshRefinerBase::operator =(FMeshRefinerBase &&)
```

Явное объявление · строки 105–105

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-638625"></a>

## UE::Geometry::FMeshRefinerBase::~FMeshRefinerBase

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 106 · prototype

```
UE::Geometry::FMeshRefinerBase::~FMeshRefinerBase()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638626"></a>

## UE::Geometry::FMeshRefinerBase::GetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 109 · function

```
FDynamicMesh3 * UE::Geometry::FMeshRefinerBase::GetMesh()
```

AST · строки 109–109

```
109 Возвращает Mesh
```

<a id="sym-638627"></a>

## UE::Geometry::FMeshRefinerBase::GetConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 112 · function

```
const TOptional<FMeshConstraints> & UE::Geometry::FMeshRefinerBase::GetConstraints()
```

Границы Ctags · строки 112–112

```
112 Возвращает Constraints
```

<a id="sym-638628"></a>

## UE::Geometry::FMeshRefinerBase::SetExternalConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 118 · function

```
void UE::Geometry::FMeshRefinerBase::SetExternalConstraints(TOptional<FMeshConstraints> ConstraintsIn)
```

AST · строки 118–118

```
118 Записывает в Constraints значение MoveTemp(ConstraintsIn)
```

<a id="sym-638629"></a>

## UE::Geometry::FMeshRefinerBase::ProjectionTarget

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 122 · function

```
IProjectionTarget * UE::Geometry::FMeshRefinerBase::ProjectionTarget()
```

AST · строки 122–122

```
122 Возвращает this->ProjTarget
```

<a id="sym-638630"></a>

## UE::Geometry::FMeshRefinerBase::SetProjectionTarget

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 125 · function

```
void UE::Geometry::FMeshRefinerBase::SetProjectionTarget(IProjectionTarget * TargetIn)
```

Выполняет присваивание this->ProjTarget из TargetIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в this->ProjTarget значение TargetIn
```

<a id="sym-638631"></a>

## UE::Geometry::FMeshRefinerBase::GetEdgeFlipTolerance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 132 · function

```
double UE::Geometry::FMeshRefinerBase::GetEdgeFlipTolerance()
```

AST · строки 132–132

```
132 Возвращает EdgeFlipTolerance
```

<a id="sym-638632"></a>

## UE::Geometry::FMeshRefinerBase::SetEdgeFlipTolerance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 135 · function

```
void UE::Geometry::FMeshRefinerBase::SetEdgeFlipTolerance(double NewTolerance)
```

AST · строки 135–135

```
135 Записывает в EdgeFlipTolerance значение VectorUtil::Clamp(NewTolerance, -1.0, 1.0)
```

<a id="sym-638633"></a>

## UE::Geometry::FMeshRefinerBase::Cancelled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 142 · function

```
bool UE::Geometry::FMeshRefinerBase::Cancelled()
```

AST · строки 142–145

```
144 Возвращает (Progress == nullptr) ? false : Progress->Cancelled()
```

<a id="sym-638634"></a>

## UE::Geometry::FMeshRefinerBase::ComputeEdgeFlipMetric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 157 · function

```
double UE::Geometry::FMeshRefinerBase::ComputeEdgeFlipMetric(const FVector3d & Direction0,const FVector3d & Direction1) const
```

AST · строки 157–168

```
159 Если (EdgeFlipTolerance == 0)
161   Возвращает Direction0.Dot(Direction1)
163 Иначе
165   Объявляет — double ZeroTolerance = FMathd::ZeroTolerance;
166   Возвращает Normalized(Direction0, ZeroTolerance).Dot(Normalized(Direction1, ZeroTolerance))
```

<a id="sym-638635"></a>

## UE::Geometry::FMeshRefinerBase::CheckIfCollapseCreatesFlipOrInvalid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 181 · prototype

```
bool UE::Geometry::FMeshRefinerBase::CheckIfCollapseCreatesFlipOrInvalid(int vid,int vother,const FVector3d & newv,int tc,int td) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636266)

Комментарий исходника

```
Check if edge collapse will create a face-normal flip.
Also checks if collapse would violate link condition, since we are iterating over one-ring anyway.
This only checks one-ring of vid, so you have to call it twice, with vid and vother reversed, to check both one-rings
@param vid first vertex of edge
@param vother other vertex of edge
@param newv new vertex position after collapse
@param tc triangle on one side of edge
@param td triangle on other side of edge
```

<a id="sym-638636"></a>

## UE::Geometry::FMeshRefinerBase::CheckIfCollapseCreatesTinyTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 199 · prototype

```
bool UE::Geometry::FMeshRefinerBase::CheckIfCollapseCreatesTinyTriangle(int vid,int vother,const FVector3d & newv,int tc,int td) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636267)

Комментарий исходника

```
Check if edge collapse will create a triangle with small area (either all vertices are close together, or in a sliver configuration)
This only checks one-ring of vid, so you have to call it twice, with vid and vother reversed, to check both one-rings
@param vid first vertex of edge
@param vother other vertex of edge
@param newv new vertex position after collapse
@param tc triangle on one side of edge
@param td triangle on other side of edge
```

<a id="sym-638637"></a>

## UE::Geometry::FMeshRefinerBase::CheckIfFlipInvertsNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 210 · prototype

```
bool UE::Geometry::FMeshRefinerBase::CheckIfFlipInvertsNormals(int a,int b,int c,int d,int t0) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636268)

Комментарий исходника

```
Check if edge flip might reverse normal direction.
Not entirely clear on how to best implement this test. Currently checking if any normal-pairs are reversed.
@param a first vertex of edge
@param b second vertex of edge
@param c opposing vertex 1
@param d opposing vertex 2
@param t0 index of triangle containing [a,b,c]
```

<a id="sym-638638"></a>

## UE::Geometry::FMeshRefinerBase::CheckIfFlipCreatesTinyTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 220 · prototype

```
bool UE::Geometry::FMeshRefinerBase::CheckIfFlipCreatesTinyTriangle(int OriginalEdgeVertexA,int OriginalEdgeVertexB,int OppositeEdgeVertexC,int OppositeEdgeVertexD,int OriginalTriangleIndex) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636269)

Комментарий исходника

```
Check if edge flip might create a triangle with small area (either all vertices are close together, or in a sliver configuration)
@param a first vertex of edge
@param b second vertex of edge
@param c opposing vertex 1
@param d opposing vertex 2
@param t0 index of triangle containing [a,b,c]
```

<a id="sym-638639"></a>

## UE::Geometry::FMeshRefinerBase::CanCollapseEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 236 · prototype

```
bool UE::Geometry::FMeshRefinerBase::CanCollapseEdge(int eid,int a,int b,int c,int d,int tc,int td,int & collapse_to) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636270)

Комментарий исходника

```
Figure out if we can collapse edge eid=[a,b] under current constraint set.
First we resolve vertex constraints using CanCollapseVertex(). However this
does not catch some topological cases at the edge-constraint level, which
which we will only be able to detect once we know if we are losing a or b.
See comments on CanCollapseVertex() for what collapse_to is for.
@param a first vertex of edge
@param b second vertex of edge
@param c opposing vertex 1
@param d opposing vertex 2
@param tc index of triangle [a,b,c]
@param td index of triangle [a,b,d]
@param collapse_to either a or b if we should collapse to one of those, or -1 if either is acceptable
```

<a id="sym-638640"></a>

## UE::Geometry::FMeshRefinerBase::CanCollapseVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 249 · prototype

```
bool UE::Geometry::FMeshRefinerBase::CanCollapseVertex(int eid,int a,int b,int & collapse_to) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636271)

Комментарий исходника

```
Resolve vertex constraints for collapsing edge eid=[a,b]. Generally we would
collapse a to b, and set the new position as 0.5*(v_a+v_b). However if a *or* b
are constrained, then we want to keep that vertex and collapse to its position.
This vertex (a or b) will be returned in collapse_to, which is -1 otherwise.
If a *and* b are constrained, then things are complicated (and documented below).
@param eid edge ID
@param a first vertex of edge
@param b second vertex of edge*
@param collapse_to either a or b if we should collapse to one of those, or -1 if either is acceptable
```

<a id="sym-638641"></a>

## UE::Geometry::FMeshRefinerBase::IsVertexPositionConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 255 · function

```
bool UE::Geometry::FMeshRefinerBase::IsVertexPositionConstrained(int VertexID)
```

AST · строки 255–263

```
257 Если (Constraints)
259   Объявляет — FVertexConstraint vc = Constraints->GetVertexConstraint(VertexID);
260   Возвращает (!vc.bCanMove || vc.Target != nullptr)
262 Возвращает false
```

<a id="sym-638642"></a>

## UE::Geometry::FMeshRefinerBase::GetVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 268 · function

```
FVertexConstraint UE::Geometry::FMeshRefinerBase::GetVertexConstraint(int VertexID)
```

AST · строки 268–275

```
270 Если (Constraints)
272   Возвращает Constraints->GetVertexConstraint(VertexID)
274 Возвращает FVertexConstraint::Unconstrained()
```

<a id="sym-638643"></a>

## UE::Geometry::FMeshRefinerBase::GetVertexConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 280 · function

```
bool UE::Geometry::FMeshRefinerBase::GetVertexConstraint(int VertexID,FVertexConstraint & OutConstraint)
```

AST · строки 280–284

```
282 Возвращает Constraints && Constraints->GetVertexConstraint(VertexID, OutConstraint)
```

<a id="sym-638644"></a>

## UE::Geometry::FMeshRefinerBase::SetMeshChangeTracker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 293 · prototype

```
void UE::Geometry::FMeshRefinerBase::SetMeshChangeTracker(FDynamicMeshChangeTracker * Tracker)
```

[Разбор связанной реализации](symbols-0637.md#sym-636272)

<a id="sym-638645"></a>

## UE::Geometry::FMeshRefinerBase::SaveTriangleBeforeModify

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 296 · prototype

```
void UE::Geometry::FMeshRefinerBase::SaveTriangleBeforeModify(int32 TriangleID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636273)

<a id="sym-638646"></a>

## UE::Geometry::FMeshRefinerBase::SaveEdgeBeforeModify

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 297 · prototype

```
void UE::Geometry::FMeshRefinerBase::SaveEdgeBeforeModify(int32 EdgeID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636276)

<a id="sym-638647"></a>

## UE::Geometry::FMeshRefinerBase::SaveVertexTrianglesBeforeModify

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 298 · prototype

```
void UE::Geometry::FMeshRefinerBase::SaveVertexTrianglesBeforeModify(int32 VertexID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636274)

<a id="sym-638648"></a>

## UE::Geometry::FMeshRefinerBase::RuntimeDebugCheck

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 305 · prototype

```
void UE::Geometry::FMeshRefinerBase::RuntimeDebugCheck(int EdgeID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636277)

Комментарий исходника

```
testing/debug/profiling stuff
```

<a id="sym-638649"></a>

## UE::Geometry::FMeshRefinerBase::DoDebugChecks

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 306 · prototype

```
void UE::Geometry::FMeshRefinerBase::DoDebugChecks(bool bEndOfPass=false)
```

[Разбор связанной реализации](symbols-0637.md#sym-636278)

<a id="sym-638650"></a>

## UE::Geometry::FMeshRefinerBase::DebugCheckUVSeamConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 307 · prototype

```
void UE::Geometry::FMeshRefinerBase::DebugCheckUVSeamConstraints()
```

[Разбор связанной реализации](symbols-0637.md#sym-636279)

<a id="sym-638651"></a>

## UE::Geometry::FMeshRefinerBase::DebugCheckVertexConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshRefinerBase.h, строка 308 · prototype

```
void UE::Geometry::FMeshRefinerBase::DebugCheckVertexConstraints()
```

[Разбор связанной реализации](symbols-0637.md#sym-636280)

<a id="sym-638652"></a>

## UE::Geometry::TMeshSimplification::TMeshSimplification

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 164 · function

```
UE::Geometry::TMeshSimplification::TMeshSimplification(FDynamicMesh3 * m)
```

AST · строки 164–171

```
164 Инициализирует — : FMeshRefinerBase(m)
166 Записывает в NormalOverlay значение nullptr
167 Если (FDynamicMeshAttributeSet* Attributes = m->Attributes())
169   Записывает в NormalOverlay значение Attributes->PrimaryNormals()
```

<a id="sym-638653"></a>

## UE::Geometry::TMeshSimplification::SimplifyToTriangleCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 181 · prototype

```
void UE::Geometry::TMeshSimplification::SimplifyToTriangleCount(int TriangleCount)
```

[Разбор связанной реализации](symbols-0637.md#sym-636304)

Комментарий исходника

```
Simplify mesh until we reach a specific triangle count, unless geometric error criterion stops
the decimation earlier.

Note that because triangles are removed in pairs, the resulting count may be TriangleCount-1.
@param TriangleCount the target triangle count
```

<a id="sym-638654"></a>

## UE::Geometry::TMeshSimplification::SimplifyToVertexCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 187 · prototype

```
void UE::Geometry::TMeshSimplification::SimplifyToVertexCount(int VertexCount)
```

[Разбор связанной реализации](symbols-0637.md#sym-636305)

Комментарий исходника

```
Simplify mesh until it has a specific vertex count
@param VertexCount the target vertex count
```

<a id="sym-638655"></a>

## UE::Geometry::TMeshSimplification::SimplifyToEdgeLength

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 193 · prototype

```
void UE::Geometry::TMeshSimplification::SimplifyToEdgeLength(double MinEdgeLength)
```

[Разбор связанной реализации](symbols-0637.md#sym-636306)

Комментарий исходника

```
Simplify mesh until no edges smaller than min length remain. This is not a great criteria.
@param MinEdgeLength collapse any edge longer than this
```

<a id="sym-638656"></a>

## UE::Geometry::TMeshSimplification::SimplifyToMaxError

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 199 · prototype

```
void UE::Geometry::TMeshSimplification::SimplifyToMaxError(double MaxError)
```

[Разбор связанной реализации](symbols-0637.md#sym-636307)

Комментарий исходника

```
Simplify mesh until the quadric error of an edge collapse exceeds the specified criteria.
@param MaxError collapse an edge if the corresponding quadric error exceeds this
```

<a id="sym-638657"></a>

## UE::Geometry::TMeshSimplification::__anon47d0ae2e0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 209 · function

```
UE::Geometry::TMeshSimplification::__anon47d0ae2e0102(int32)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — []
209 Возвращает true
```

<a id="sym-638658"></a>

## UE::Geometry::TMeshSimplification::SimplifyToMinimalPlanar

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 207 · prototype

```
void UE::Geometry::TMeshSimplification::SimplifyToMinimalPlanar(double CoplanarAngleTolDeg=0.001,TFunctionRef<bool (int32 EdgeID)> EdgeFilterPredicate=[](int32){})
```

[Разбор связанной реализации](symbols-0637.md#sym-636312)

Комментарий исходника

```
Maximally collapse mesh in a way that does not change shape at all.
This process does not involve quadric error at all.
@param AngleTolDeg two triangles are considered coplanar if their normals are within this angle tolerance
@param EdgeFilterPredicate only edges that pass this predicate will be considered for collapse. Default all true.
```

<a id="sym-638659"></a>

## UE::Geometry::TMeshSimplification::FastCollapsePass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 221 · prototype

```
void UE::Geometry::TMeshSimplification::FastCollapsePass(double MinEdgeLength,int Rounds=1,bool bMeshIsClosedHint=false,uint32 MinTriangleCount=0)
```

[Разбор связанной реализации](symbols-0637.md#sym-636319)

Комментарий исходника

```
Does N rounds of collapsing edges longer than fMinEdgeLength. Does not use Quadrics or priority queue.
This is a quick way to get triangle count down on huge meshes (eg like marching cubes output). 
@param MinEdgeLength collapse any edge longer than this
@param Rounds number of collapse rounds
@param MeshIsClosedHint if you know the mesh is closed, this pass this true to avoid some precomputes
@param MinTriangleCount halt fast collapse if mesh falls below this triangle count
```

<a id="sym-638660"></a>

## UE::Geometry::TMeshSimplification::TMeshSimplification

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 227 · function

```
UE::Geometry::TMeshSimplification::TMeshSimplification()
```

AST · строки 227–229

```
228 Пустое тело функции.
```

<a id="sym-638661"></a>

## UE::Geometry::TMeshSimplification::EnableInlineProjection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 232 · function

```
bool UE::Geometry::TMeshSimplification::EnableInlineProjection() const
```

Результат определяет оператор == для левого операнда ProjectionMode и правого операнда ETargetProjectionMode::Inline.

AST · строки 232–232

```
232 Возвращает ProjectionMode == ETargetProjectionMode::Inline
```

<a id="sym-638662"></a>

## UE::Geometry::TMeshSimplification::ShouldIgnoreStoppingCriteria

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 237 · function

```
bool UE::Geometry::TMeshSimplification::ShouldIgnoreStoppingCriteria() const
```

AST · строки 237–240

```
239 Возвращает MaxResultTriangleCount > 0 && Mesh->TriangleCount() > MaxResultTriangleCount
```

<a id="sym-638663"></a>

## UE::Geometry::TMeshSimplification::DoSimplify

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 257 · prototype

```
void UE::Geometry::TMeshSimplification::DoSimplify()
```

[Разбор связанной реализации](symbols-0637.md#sym-636303)

Комментарий исходника

```
Top-level function that does the simplification
```

<a id="sym-638664"></a>

## UE::Geometry::TMeshSimplification::StartEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 267 · function

```
int UE::Geometry::TMeshSimplification::StartEdges()
```

AST · строки 267–271

```
269 Записывает в MaxEdgeID значение static_cast<uint64>(Mesh->MaxEdgeID())
270 Возвращает 0
```

<a id="sym-638665"></a>

## UE::Geometry::TMeshSimplification::GetNextEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 273 · function

```
int UE::Geometry::TMeshSimplification::GetNextEdge(int CurEdgeID,bool & bDoneOut)
```

AST · строки 273–279

```
275 Объявляет — constexpr uint64 ModuloPrime = 4294967311ull;
276 Объявляет — int new_eid = static_cast<int>((static_cast<uint64>(CurEdgeID) + ModuloPrime) % MaxEdgeID);
277 Записывает в bDoneOut значение (new_eid == 0)
278 Возвращает new_eid
```

<a id="sym-638666"></a>

## UE::Geometry::TMeshSimplification::InitializeVertexQuadrics

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 286 · prototype

```
void UE::Geometry::TMeshSimplification::InitializeVertexQuadrics()
```

[Разбор связанной реализации](symbols-0637.md#sym-636291)

<a id="sym-638667"></a>

## UE::Geometry::TMeshSimplification::InitializeSeamQuadrics

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 289 · prototype

```
void UE::Geometry::TMeshSimplification::InitializeSeamQuadrics()
```

[Разбор связанной реализации](symbols-0637.md#sym-636289)

<a id="sym-638668"></a>

## UE::Geometry::TMeshSimplification::InitializeTriQuadrics

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 295 · prototype

```
void UE::Geometry::TMeshSimplification::InitializeTriQuadrics()
```

[Разбор связанной реализации](symbols-0637.md#sym-636288)

<a id="sym-638669"></a>

## UE::Geometry::TMeshSimplification::RegularizeUsesNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 297 · function

```
bool UE::Geometry::TMeshSimplification::RegularizeUsesNormals() const
```

AST · строки 297–300

```
299 Возвращает RegularizeWeight > 0 && RegularizeMethod == ERegularizeSimplificationMethod::NormalLine
```

<a id="sym-638670"></a>

## UE::Geometry::TMeshSimplification::ComputeFaceQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 304 · prototype

```
FQuadricErrorType UE::Geometry::TMeshSimplification::ComputeFaceQuadric(const int tid,FVector3d & nface,FVector3d & c,double & Area) const
```

Реализация для этой записи пока не установлена.

<a id="sym-638671"></a>

## UE::Geometry::TMeshSimplification::AssembleEdgeQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 307 · prototype

```
FQuadricErrorType UE::Geometry::TMeshSimplification::AssembleEdgeQuadric(const FDynamicMesh3::FEdge & edge) const
```

Комментарий исходника

```
uses pre-computed vertex, face and seam quadrics to construct the edge quadric.
```

<a id="sym-638672"></a>

## UE::Geometry::TMeshSimplification::MergeVertexQuadricsToEdgeQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 309 · prototype

```
FQuadricErrorType UE::Geometry::TMeshSimplification::MergeVertexQuadricsToEdgeQuadric(const FDynamicMesh3::FEdge & edge) const
```

Реализация для этой записи пока не установлена.

<a id="sym-638673"></a>

## UE::Geometry::TMeshSimplification::UpdateVertexAttributes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 311 · prototype

```
void UE::Geometry::TMeshSimplification::UpdateVertexAttributes(int edgeID,int va,int vb)
```

Реализация для этой записи пока не установлена.

<a id="sym-638674"></a>

## UE::Geometry::TMeshSimplification::QEdge::QEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 320 · function

```
UE::Geometry::TMeshSimplification::QEdge::QEdge()
```

Выполняет присваивание eid из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–320

```
320 Записывает в eid значение 0
```

<a id="sym-638675"></a>

## UE::Geometry::TMeshSimplification::QEdge::QEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 322 · function

```
UE::Geometry::TMeshSimplification::QEdge::QEdge(int edge_id,const FQuadricErrorType & qin,const FVector3d & pt)
```

AST · строки 322–327

```
324 Записывает в eid значение edge_id
325 Записывает в q значение qin
326 Записывает в collapse_pt значение pt
```

<a id="sym-638676"></a>

## UE::Geometry::TMeshSimplification::FEdgeError::operator <

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 337 · function

```
bool UE::Geometry::TMeshSimplification::FEdgeError::operator <(const FEdgeError & e2) const
```

Результат определяет оператор < для левого операнда error и правого операнда e2.error.

AST · строки 337–340

```
339 Возвращает error < e2.error
```

<a id="sym-638677"></a>

## UE::Geometry::TMeshSimplification::InitializeQueue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 343 · prototype

```
void UE::Geometry::TMeshSimplification::InitializeQueue()
```

[Разбор связанной реализации](symbols-0637.md#sym-636297)

<a id="sym-638678"></a>

## UE::Geometry::TMeshSimplification::OptimalPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 346 · prototype

```
FVector3d UE::Geometry::TMeshSimplification::OptimalPoint(int eid,const FQuadricErrorType & q,int ea,int eb)
```

[Разбор связанной реализации](symbols-0637.md#sym-636298)

Комментарий исходника

```
return point that minimizes quadric error for edge [ea,eb]
```

<a id="sym-638679"></a>

## UE::Geometry::TMeshSimplification::GetProjectedPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 348 · function

```
FVector3d UE::Geometry::TMeshSimplification::GetProjectedPoint(const FVector3d & pos)
```

AST · строки 348–355

```
350 Если (EnableInlineProjection() && ProjTarget != nullptr)
352   Возвращает ProjTarget->Project(pos)
354 Возвращает pos
```

<a id="sym-638680"></a>

## UE::Geometry::TMeshSimplification::UpdateNeighborhood

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 359 · prototype

```
void UE::Geometry::TMeshSimplification::UpdateNeighborhood(const FDynamicMesh3::FEdgeCollapseInfo & collapseInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636301)

Комментарий исходника

```
update queue weight for each edge in vertex one-ring and rebuild and quadrics necessary
```

<a id="sym-638681"></a>

## UE::Geometry::TMeshSimplification::Reproject

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 362 · function

```
void UE::Geometry::TMeshSimplification::Reproject()
```

AST · строки 362–371

```
364 Вызывает ProfileBeginProject()
365 Если (ProjTarget != nullptr && ProjectionMode == ETargetProjectionMode::AfterRefinement)
367   Вызывает FullProjectionPass()
368   Вызывает DoDebugChecks()
370 Вызывает ProfileEndProject()
```

<a id="sym-638682"></a>

## UE::Geometry::TMeshSimplification::Precompute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 379 · prototype

```
void UE::Geometry::TMeshSimplification::Precompute(bool bMeshIsClosed=false)
```

[Разбор связанной реализации](symbols-0637.md#sym-636302)

<a id="sym-638683"></a>

## UE::Geometry::TMeshSimplification::IsBoundaryVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 381 · function

```
bool UE::Geometry::TMeshSimplification::IsBoundaryVertex(int vid) const
```

Возвращает результат индексирования IsBoundaryVtxCache значением vid. Проверка допустимости индекса внутри оператора [] зависит от типа IsBoundaryVtxCache.

AST · строки 381–384

```
383 Возвращает IsBoundaryVtxCache[vid]
```

<a id="sym-638684"></a>

## UE::Geometry::TMeshSimplification::CanCollapseEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 404 · prototype

```
bool UE::Geometry::TMeshSimplification::CanCollapseEdge(int edgeID,int a,int b,int c,int d,int t0,int t1,int & collapse_to,FCollapseInfo * OutCollapseInfo=nullptr) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636320)

Комментарий исходника

```
Figure out if we can collapse edge eid=[a,b] under current constraint set
Similar to the base class FMeshRefinerBase::CanCollapseEdge, but with
simplifier-specific modifications (some more flexibility and restrictions depending on CollapseMode)

@param OutCollapseInfo If non-null, we can allow more edge collapses that require some additional post-collapse updates
See the similar base class for description of the other parameters.
```

<a id="sym-638685"></a>

## UE::Geometry::TMeshSimplification::CollapseEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 411 · prototype

```
ESimplificationResult UE::Geometry::TMeshSimplification::CollapseEdge(int edgeID,FVector3d vNewPos,FDynamicMesh3::FEdgeCollapseInfo & collapseInfo,int32 RequireKeepVert=-1)
```

[Разбор связанной реализации](symbols-0637.md#sym-636323)

Комментарий исходника

```
Collapse given edge. 
@param RequireCollapseToVert if >= 0 and after constraints/etc the vertex we will collapse "to" cannot be this vertex, do not collapse
```

<a id="sym-638686"></a>

## UE::Geometry::TMeshSimplification::RemoveIsolatedTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 417 · prototype

```
bool UE::Geometry::TMeshSimplification::RemoveIsolatedTriangle(int tID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636331)

Комментарий исходника

```
Remove an isolated triangle.
@return false if the triangle shares a vertex with another triangle
```

<a id="sym-638687"></a>

## UE::Geometry::TMeshSimplification::OnEdgeCollapse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 421 · prototype

```
void UE::Geometry::TMeshSimplification::OnEdgeCollapse(int edgeID,int va,int vb,const FDynamicMesh3::FEdgeCollapseInfo & collapseInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636332)

Комментарий исходника

```
subclasses can override this to implement custom behavior...
```

<a id="sym-638688"></a>

## UE::Geometry::TMeshSimplification::OnRemoveIsolatedTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 424 · prototype

```
void UE::Geometry::TMeshSimplification::OnRemoveIsolatedTriangle(int tId)
```

Комментарий исходника

```
subclasses can override this to implement custom behavior...
```

<a id="sym-638689"></a>

## UE::Geometry::TMeshSimplification::FullProjectionPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 427 · prototype

```
void UE::Geometry::TMeshSimplification::FullProjectionPass()
```

[Разбор связанной реализации](symbols-0637.md#sym-636335)

Комментарий исходника

```
Project vertices onto projection target.
```

<a id="sym-638690"></a>

## UE::Geometry::TMeshSimplification::ProjectVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 429 · prototype

```
void UE::Geometry::TMeshSimplification::ProjectVertex(int vID,IProjectionTarget * targetIn)
```

[Разбор связанной реализации](symbols-0637.md#sym-636338)

<a id="sym-638691"></a>

## UE::Geometry::TMeshSimplification::GetProjectedCollapsePosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 432 · prototype

```
FVector3d UE::Geometry::TMeshSimplification::GetProjectedCollapsePosition(int vid,const FVector3d & vNewPos)
```

[Разбор связанной реализации](symbols-0637.md#sym-636339)

Комментарий исходника

```
used by collapse-edge to get projected position for new vertex
```

<a id="sym-638692"></a>

## UE::Geometry::TMeshSimplification::ApplyToProjectVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 434 · prototype

```
void UE::Geometry::TMeshSimplification::ApplyToProjectVertices(const TFunction<void (int)> & apply_f)
```

[Разбор связанной реализации](symbols-0637.md#sym-636337)

<a id="sym-638693"></a>

## UE::Geometry::TMeshSimplification::CheckIfCollapseWithinGeometricTolerance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 445 · prototype

```
bool UE::Geometry::TMeshSimplification::CheckIfCollapseWithinGeometricTolerance(int vid,int vother,const FVector3d & newv,int tc,int td)
```

[Разбор связанной реализации](symbols-0637.md#sym-636327)

Комментарий исходника

```
Check if edge collapse would violate geometric error criteria
@param vid first vertex of edge
@param vother other vertex of edge
@param newv new vertex position after collapse
@param tc triangle on one side of edge
@param td triangle on other side of edge
```

<a id="sym-638694"></a>

## UE::Geometry::TMeshSimplification::CheckIfCollapseWithinEdgeConstraintsTolerance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 455 · prototype

```
bool UE::Geometry::TMeshSimplification::CheckIfCollapseWithinEdgeConstraintsTolerance(int VKeep,int VRemove,const FVector3d & NewPosition,int TC)
```

[Разбор связанной реализации](symbols-0637.md#sym-636325)

Комментарий исходника

```
Check if edge collapse would violate edge constraint tolerance
@param VKeep First edge vertex
@param VRemove Other edge vertex
@param NewPosition New vertex position after collapse
@param TC triangle on one side of edge
@return true if collapsing the edge won't move constrained edge midpoints too far from their projection targets
```

<a id="sym-638695"></a>

## UE::Geometry::TMeshSimplification::ProfileBeginPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 472 · function

```
void UE::Geometry::TMeshSimplification::ProfileBeginPass()
```

AST · строки 472–483

```
474 Если (ENABLE_PROFILING)
476   Записывает в COUNT_COLLAPSES значение 0
477   Записывает в COUNT_ITERATIONS значение 0
```

<a id="sym-638696"></a>

## UE::Geometry::TMeshSimplification::ProfileEndPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 485 · function

```
void UE::Geometry::TMeshSimplification::ProfileEndPass()
```

AST · строки 485–496

```
487 Если (ENABLE_PROFILING)
```

<a id="sym-638697"></a>

## UE::Geometry::TMeshSimplification::ProfileBeginOps

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 498 · function

```
void UE::Geometry::TMeshSimplification::ProfileBeginOps()
```

AST · строки 498–501

```
499 Пустое тело функции.
```

<a id="sym-638698"></a>

## UE::Geometry::TMeshSimplification::ProfileEndOps

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 502 · function

```
void UE::Geometry::TMeshSimplification::ProfileEndOps()
```

AST · строки 502–505

```
503 Пустое тело функции.
```

<a id="sym-638699"></a>

## UE::Geometry::TMeshSimplification::ProfileBeginSetup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 506 · function

```
void UE::Geometry::TMeshSimplification::ProfileBeginSetup()
```

AST · строки 506–509

```
507 Пустое тело функции.
```

<a id="sym-638700"></a>

## UE::Geometry::TMeshSimplification::ProfileEndSetup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 510 · function

```
void UE::Geometry::TMeshSimplification::ProfileEndSetup()
```

AST · строки 510–513

```
511 Пустое тело функции.
```

<a id="sym-638701"></a>

## UE::Geometry::TMeshSimplification::ProfileBeginProject

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 515 · function

```
void UE::Geometry::TMeshSimplification::ProfileBeginProject()
```

AST · строки 515–518

```
516 Пустое тело функции.
```

<a id="sym-638702"></a>

## UE::Geometry::TMeshSimplification::ProfileEndProject

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 519 · function

```
void UE::Geometry::TMeshSimplification::ProfileEndProject()
```

AST · строки 519–522

```
520 Пустое тело функции.
```

<a id="sym-638703"></a>

## UE::Geometry::TMeshSimplification::ProfileBeginCollapse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 524 · function

```
void UE::Geometry::TMeshSimplification::ProfileBeginCollapse()
```

AST · строки 524–527

```
525 Пустое тело функции.
```

<a id="sym-638704"></a>

## UE::Geometry::TMeshSimplification::ProfileEndCollapse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 528 · function

```
void UE::Geometry::TMeshSimplification::ProfileEndCollapse()
```

AST · строки 528–531

```
529 Пустое тело функции.
```

<a id="sym-638705"></a>

## UE::Geometry::TMeshSimplification::ApplyScalingAndRegularizationToVertexQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplification.h, строка 535 · prototype

```
void UE::Geometry::TMeshSimplification::ApplyScalingAndRegularizationToVertexQuadric(FQuadricErrorType & Q,int32 VID,double AreaSum,FVector3d Normal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636292)

<a id="sym-638706"></a>

## UE::Geometry::TQuadricAttributeData::Add

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 30 · function

```
void UE::Geometry::TQuadricAttributeData::Add(RealType Weight,const TQuadricAttributeData & Other)
```

AST · строки 30–42

```
32 Обновляет Axx операцией += с Weight * Other.Axx
33 Обновляет Axy операцией += с Weight * Other.Axy
34 Обновляет Axz операцией += с Weight * Other.Axz
35 Обновляет Ayy операцией += с Weight * Other.Ayy
36 Обновляет Ayz операцией += с Weight * Other.Ayz
37 Обновляет Azz операцией += с Weight * Other.Azz
38 Обновляет bx операцией += с Weight * Other.bx
39 Обновляет by операцией += с Weight * Other.by
40 Обновляет bz операцией += с Weight * Other.bz
41 Обновляет c операцией += с Weight * Other.c
```

<a id="sym-638707"></a>

## UE::Geometry::TQuadricAttributeData::AccumulateFromWedge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 45 · function

```
void UE::Geometry::TQuadricAttributeData::AccumulateFromWedge(RealType AreaTerm,const TVector<RealType> & G,RealType D)
```

AST · строки 45–57

```
47 Обновляет Axx операцией += с AreaTerm * G.X * G.X
48 Обновляет Axy операцией += с AreaTerm * G.X * G.Y
49 Обновляет Axz операцией += с AreaTerm * G.X * G.Z
50 Обновляет Ayy операцией += с AreaTerm * G.Y * G.Y
51 Обновляет Ayz операцией += с AreaTerm * G.Y * G.Z
52 Обновляет Azz операцией += с AreaTerm * G.Z * G.Z
53 Обновляет bx операцией += с AreaTerm * G.X * D
54 Обновляет by операцией += с AreaTerm * G.Y * D
55 Обновляет bz операцией += с AreaTerm * G.Z * D
56 Обновляет c операцией += с AreaTerm * D * D
```

<a id="sym-638708"></a>

## UE::Geometry::TQuadricAttributeData::ComputeCorrection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 60 · function

```
RealType UE::Geometry::TQuadricAttributeData::ComputeCorrection(const TVector<RealType> & P) const
```

AST · строки 60–72

```
62 Объявляет — TVector<RealType> AxP( Axx * P.X + Axy * P.Y + Axz * P.Z, Axy * P.X + Ayy * P.Y + Ayz * P.Z, Axz * P.X + Ayz * P.Y + Azz * P.Z);
67 Объявляет — RealType QuadraticTerm = P.Dot(AxP);
68 Объявляет — RealType LinearTerm = RealType(2.) * (bx * P.X + by * P.Y + bz * P.Z);
69 Объявляет — RealType ConstantTerm = c;
71 Возвращает QuadraticTerm + LinearTerm + ConstantTerm
```

<a id="sym-638709"></a>

## UE::Geometry::TQuadricNoAttributeData::Add

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 79 · function

```
void UE::Geometry::TQuadricNoAttributeData::Add(RealType,const TQuadricNoAttributeData &)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-638710"></a>

## UE::Geometry::TQuadricNoAttributeData::AccumulateFromWedge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 80 · function

```
void UE::Geometry::TQuadricNoAttributeData::AccumulateFromWedge(RealType,const TVector<RealType> &,RealType)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-638711"></a>

## UE::Geometry::TQuadricNoAttributeData::ComputeCorrection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 82 · function

```
RealType UE::Geometry::TQuadricNoAttributeData::ComputeCorrection(const TVector<RealType> &) const
```

AST · строки 82–86

```
84 Вызывает ensureMsgf(false, TEXT("No attribute quadric data available. Correction term not available."))
85 Возвращает RealType(0)
```

<a id="sym-638712"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::FAttrWedgeQuadricData::Scale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 124 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::FAttrWedgeQuadricData::Scale(const RealType Wt)
```

AST · строки 124–130

```
126 Обновляет G[0] операцией *= с Wt
127 Обновляет G[1] операцией *= с Wt
128 Обновляет G[2] операцией *= с Wt
129 Обновляет D операцией *= с Wt
```

<a id="sym-638713"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::FAttrWedgeQuadricData::AccumulateQuadricData

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 132 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::FAttrWedgeQuadricData::AccumulateQuadricData(const FAttrWedgeQuadricData & FaceQuadricData)
```

AST · строки 132–142

```
134 Вызывает ensure(FaceQuadricData.TotalAreaTerm >= 0.)
136 Обновляет G[0] операцией += с FaceQuadricData.G[0]
137 Обновляет G[1] операцией += с FaceQuadricData.G[1]
138 Обновляет G[2] операцией += с FaceQuadricData.G[2]
139 Обновляет D операцией += с FaceQuadricData.D
140 Обновляет TotalAreaTerm операцией += с FaceQuadricData.TotalAreaTerm
141 Записывает в AttrWeight значение FaceQuadricData.AttrWeight
```

<a id="sym-638714"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::FAttrWedgeQuadricData::RemoveQuadricData

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 144 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::FAttrWedgeQuadricData::RemoveQuadricData(const FAttrWedgeQuadricData & FaceQuadricData)
```

AST · строки 144–154

```
146 Обновляет G[0] операцией -= с FaceQuadricData.G[0]
147 Обновляет G[1] операцией -= с FaceQuadricData.G[1]
148 Обновляет G[2] операцией -= с FaceQuadricData.G[2]
149 Обновляет D операцией -= с FaceQuadricData.D
150 Обновляет TotalAreaTerm операцией -= с FaceQuadricData.TotalAreaTerm
151 Записывает в AttrWeight значение FaceQuadricData.AttrWeight
153 Записывает в TotalAreaTerm значение FMath::Max(0., TotalAreaTerm)
```

<a id="sym-638715"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::FAttrWedgeQuadricData::AccumulateToPositionQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 156 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::FAttrWedgeQuadricData::AccumulateToPositionQuadric(TAttrBasedQuadricErrorV2 & FaceQuadric) const
```

AST · строки 156–182

```
158 Объявляет — const RealType AreaTerm = FaceQuadric.TotalAreaTerm;
160 Вызывает ensure(AreaTerm >= 0.)
162 Цикл — for (int i=0; i<3; ++i)
164   Обновляет FaceQuadric.Axx операцией += с AreaTerm * G[i].X * G[i].X
165   Обновляет FaceQuadric.Axy операцией += с AreaTerm * G[i].X * G[i].Y
166   Обновляет FaceQuadric.Axz операцией += с AreaTerm * G[i].X * G[i].Z
168   Обновляет FaceQuadric.Ayy операцией += с AreaTerm * G[i].Y * G[i].Y
169   Обновляет FaceQuadric.Ayz операцией += с AreaTerm * G[i].Y * G[i].Z
171   Обновляет FaceQuadric.Azz операцией += с AreaTerm * G[i].Z * G[i].Z
173   Обновляет FaceQuadric.bx операцией += с AreaTerm * G[i].X * D[i]
174   Обновляет FaceQuadric.by операцией += с AreaTerm * G[i].Y * D[i]
175   Обновляет FaceQuadric.bz операцией += с AreaTerm * G[i].Z * D[i]
177   Обновляет FaceQuadric.c операцией += с AreaTerm * D[i] * D[i]
180   Вызывает FaceQuadric.AttributeData.AccumulateFromWedge(AreaTerm, G[i], D[i])
```

<a id="sym-638716"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::FScopedAttributeDataBuilder::CalcGandD

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 205 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::FScopedAttributeDataBuilder::CalcGandD(const FVector3f & W0,const FVector3f & W1,const FVector3f & W2,TVector<RealType> G[3],TVector<RealType> & D) const
```

AST · строки 205–225

```
207 Если (IsValid)
209   Цикл — for (int i = 0; i < 3; ++i)
211     Объявляет — const FVector3d Attr = FVector3d(W0[i], W1[i], W2[i]);
212     Объявляет — const FVector3d DataVec(Attr[2] - Attr[0], Attr[1] - Attr[0], 0.);
213     Записывает в G[i] значение CoBasisMatrix * DataVec
214     Записывает в D[i] значение Attr[0] - P0.Dot(G[i])
217 Иначе
219   Цикл — for (int i = 0; i < 3; ++i)
221     Записывает в G[i] значение TVector<RealType>::Zero()
222     Записывает в D[i] значение (W0[i] + W1[i] + W2[i]) / 3.
```

<a id="sym-638717"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::FScopedAttributeDataBuilder::FScopedAttributeDataBuilder

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 228 · function

```
UE::Geometry::TAttrBasedQuadricErrorV2::FScopedAttributeDataBuilder::FScopedAttributeDataBuilder(TAttrBasedQuadricErrorV2 & InQuadric,const TVector<RealType> & InP0,const TVector<RealType> & InP1,const TVector<RealType> & InP2,const TVector<RealType> & InN,const RealType ScaleCorrection)
```

AST · строки 228–250

```
235 Инициализирует — : Quadric(InQuadric), P0(InP0)
241 Записывает в AttributeScaling значение ScaleCorrection
243 Объявляет — const TMatrix3<RealType> BasisMatrix(InP2-InP0, InP1-InP0, InN, true);
244 Объявляет — const RealType Det = BasisMatrix.Determinant();
245 Если (FMath::Abs(Det) > 1.e-8)
247   Записывает в CoBasisMatrix значение BasisMatrix.Inverse()
248   Записывает в IsValid значение true
```

<a id="sym-638718"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::FScopedAttributeDataBuilder::AddWedgeAttribute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 252 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::FScopedAttributeDataBuilder::AddWedgeAttribute(const FIndex3i & AttrTri,const FVector3f & W0,const FVector3f & W1,const FVector3f & W2,const RealType AttrWeight)
```

AST · строки 252–275

```
254 Объявляет — FAttrWedgeQuadricData AttrWedgeQuadricData;
255 Вызывает CalcGandD(W0, W1, W2, AttrWedgeQuadricData.G, AttrWedgeQuadricData.D)
257 Записывает в AttrWedgeQuadricData.TotalAreaTerm значение Quadric.TotalAreaTerm
258 Записывает в AttrWedgeQuadricData.AttrWeight значение AttrWeight * AttributeScaling
260 Обновляет AttrWedgeQuadricData.G[0] операцией *= с AttrWeight * AttributeScaling
261 Обновляет AttrWedgeQuadricData.G[1] операцией *= с AttrWeight * AttributeScaling
262 Обновляет AttrWedgeQuadricData.G[2] операцией *= с AttrWeight * AttributeScaling
263 Обновляет AttrWedgeQuadricData.D операцией *= с AttrWeight * AttributeScaling
265 Вызывает AttrWedgeQuadricData.AccumulateToPositionQuadric(Quadric)
267 Обновляет AttrWedgeQuadricData.G[0] операцией *= с Quadric.TotalAreaTerm
268 Обновляет AttrWedgeQuadricData.G[1] операцией *= с Quadric.TotalAreaTerm
269 Обновляет AttrWedgeQuadricData.G[2] операцией *= с Quadric.TotalAreaTerm
270 Обновляет AttrWedgeQuadricData.D операцией *= с Quadric.TotalAreaTerm
272 Записывает в AttrWedgeQuadricData.AttrTri значение AttrTri
273 Вызывает Quadric.AttrWedgeQuadricDatas.Add(AttrWedgeQuadricData)
274 Вызывает Quadric.WedgeCount.Add(1)
```

<a id="sym-638719"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::FScopedAttributeDataBuilder::AddMissingWedgeAttribute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 277 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::FScopedAttributeDataBuilder::AddMissingWedgeAttribute()
```

Передаёт управление Quadric.WedgeCount.Add с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает Quadric.WedgeCount.Add(0)
```

<a id="sym-638720"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::TAttrBasedQuadricErrorV2

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 321 · function

```
UE::Geometry::TAttrBasedQuadricErrorV2::TAttrBasedQuadricErrorV2()
```

AST · строки 321–324

```
322 Инициализирует — : BaseStruct()
323 Пустое тело функции.
```

<a id="sym-638721"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::TAttrBasedQuadricErrorV2

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 327 · function

```
UE::Geometry::TAttrBasedQuadricErrorV2::TAttrBasedQuadricErrorV2(const TVector<RealType> & P0,const TVector<RealType> & P1,const TVector<RealType> & P2,const FOptions & Options)
```

AST · строки 327–348

```
331 Инициализирует — : BaseStruct()
333 Выбор ветви — switch (Options.QuadricVariant)
335   Ветка EQuadricVariant::PlaneQuadric
336     Вызывает MakeProbabilisticPlaneQuadric(P0, P1, P2, Options.SigmaN )
337     Выходит из ближайшего цикла или switch — break;
338   Ветка EQuadricVariant::TriangleQuadric
339     Вызывает MakeProbabilisticTriangleQuadric(P0, P1, P2, Options.SigmaN )
340     Выходит из ближайшего цикла или switch — break;
341   Ветка default
342     Вызывает ensureMsgf(false, TEXT("Invalid quadric variant. Must be either plane or triangle quadric."))
345 Объявляет — const TVector<RealType> Normal = VectorUtil::Normal(P0, P1, P2);
346 Записывает в GVol значение Normal
347 Записывает в DVol значение ( Normal | P0 )
```

<a id="sym-638722"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::TAttrBasedQuadricErrorV2

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 351 · function

```
UE::Geometry::TAttrBasedQuadricErrorV2::TAttrBasedQuadricErrorV2(const TAttrBasedQuadricErrorV2 & Q0,const TAttrBasedQuadricErrorV2 & Q1)
```

AST · строки 351–359

```
352 Инициализирует — : BaseStruct(Q0, Q1)
354 Вызывает check(false)
355 Записывает в Area значение Q0.Area + Q1.Area
356 Записывает в GVol значение Q0.GVol + Q1.GVol
357 Записывает в DVol значение Q0.DVol + Q1.DVol
358 Записывает в TotalAreaTerm значение Q0.TotalAreaTerm + Q1.TotalAreaTerm
```

<a id="sym-638723"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::TAttrBasedQuadricErrorV2

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 366 · function

```
UE::Geometry::TAttrBasedQuadricErrorV2::TAttrBasedQuadricErrorV2(const TAttrBasedQuadricErrorV2 & VertexQuadric0,const TAttrBasedQuadricErrorV2 & VertexQuadric1,const TAttrBasedQuadricErrorV2 * TriangleQuadricA,const TAttrBasedQuadricErrorV2 * TriangleQuadricB,const int LocalEdgeIndexA,const int LocalEdgeIndexB,const RealType RemoveScale)
```

AST · строки 366–388

```
374 Инициализирует — : BaseStruct(VertexQuadric0, VertexQuadric1)
376 Записывает в Area значение VertexQuadric0.Area + VertexQuadric1.Area
377 Записывает в GVol значение VertexQuadric0.GVol + VertexQuadric1.GVol
378 Записывает в DVol значение VertexQuadric0.DVol + VertexQuadric1.DVol
379 Записывает в TotalAreaTerm значение VertexQuadric0.TotalAreaTerm + VertexQuadric1.TotalAreaTerm
381 Вызывает checkSlow(VertexQuadric0.WedgeCount.Num() == VertexQuadric1.WedgeCount.Num())
383 Записывает в bCanCollapse значение MergeVertexQuadricsToEdgeQuadric(VertexQuadric0, VertexQuadric1, TriangleQuadricA, TriangleQuadricB, LocalEdgeIndexA, LocalEdgeIndexB, RemoveScale)
384 Вызывает checkSlow(!bCanCollapse || (WedgeCount.Num() == VertexQuadric0.WedgeCount.Num()))
386 Вызывает AttributeData.Add(1.0, VertexQuadric0.AttributeData)
387 Вызывает AttributeData.Add(1.0, VertexQuadric1.AttributeData)
```

<a id="sym-638724"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::Zero

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 390 · function

```
TAttrBasedQuadricErrorV2 UE::Geometry::TAttrBasedQuadricErrorV2::Zero()
```

Возвращает результат TAttrBasedQuadricErrorV2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает TAttrBasedQuadricErrorV2()
```

<a id="sym-638725"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::AccumulateFaceQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 395 · prototype

```
void UE::Geometry::TAttrBasedQuadricErrorV2::AccumulateFaceQuadric(const int CornerIdx,RealType TriArea,RealType Weight,const TAttrBasedQuadricErrorV2 & FaceQuadric)
```

[Разбор связанной реализации](symbols-0639.md#sym-638750)

Комментарий исходника

```
If this is a vertex, accumulate a face quadric on to it.
\param CornerIdx local vertex index [0..3) of the center vertex within the triangle of the face quadric
```

<a id="sym-638726"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::RemoveFaceQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 400 · prototype

```
void UE::Geometry::TAttrBasedQuadricErrorV2::RemoveFaceQuadric(const int CornerIdx,RealType TriArea,RealType RemoveScale,const TAttrBasedQuadricErrorV2 & FaceQuadric)
```

[Разбор связанной реализации](symbols-0639.md#sym-638751)

Комментарий исходника

```
If this is a vertex, remove a face quadric from it (undoing accumulate face quadric)
\param CornerIdx local vertex index [0..3) of the center vertex within the triangle of the face quadric
```

<a id="sym-638727"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::Scale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 402 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::Scale(RealType Wt)
```

AST · строки 402–410

```
404 Вызывает BaseStruct::Scale(Wt)
406 Перебор — for (FAttrWedgeQuadricData& AttrWedgeQuadricData : AttrWedgeQuadricDatas)
408   Вызывает AttrWedgeQuadricData.Scale(Wt)
```

<a id="sym-638728"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::OptimalPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 415 · prototype

```
bool UE::Geometry::TAttrBasedQuadricErrorV2::OptimalPoint(UE::Math::TVector<RealType> & OutResult,RealType MinThresh=1000.0* TMathUtil<RealType>::Epsilon) const
```

Комментарий исходника

```
The optimal point minimizing the quadric error with respect to a volume conserving constraint
```

<a id="sym-638729"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::ComputeAttributes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 418 · prototype

```
FAttrArray UE::Geometry::TAttrBasedQuadricErrorV2::ComputeAttributes(const TVector<RealType> & P) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638756)

Комментарий исходника

```
Scale-correct attributes
```

<a id="sym-638730"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::Evaluate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 421 · function

```
RealType UE::Geometry::TAttrBasedQuadricErrorV2::Evaluate(const TVector<RealType> & P) const
```

AST · строки 421–425

```
423 Объявляет — FAttrArray WedgeAttr = ComputeScaledAttributes(P);
424 Возвращает Evaluate(P, WedgeAttr)
```

<a id="sym-638731"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::EvaluateGeometryOnly

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 428 · prototype

```
RealType UE::Geometry::TAttrBasedQuadricErrorV2::EvaluateGeometryOnly(const TVector<RealType> & P) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638758)

Комментарий исходника

```
geometry quadrics only
```

<a id="sym-638732"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::ValidateArea

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 431 · prototype

```
bool UE::Geometry::TAttrBasedQuadricErrorV2::ValidateArea() const
```

[Разбор связанной реализации](symbols-0639.md#sym-638759)

Комментарий исходника

```
For each attribute, checks whether the area of all wedges adds up to the total area of the quadric.
```

<a id="sym-638733"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::GetArea

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 434 · function

```
RealType UE::Geometry::TAttrBasedQuadricErrorV2::GetArea() const
```

AST · строки 434–437

```
436 Возвращает Area
```

<a id="sym-638734"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::CanCollapse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 440 · function

```
bool UE::Geometry::TAttrBasedQuadricErrorV2::CanCollapse() const
```

AST · строки 440–440

```
440 Возвращает bCanCollapse
```

<a id="sym-638735"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::GetAttributeCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 442 · function

```
int UE::Geometry::TAttrBasedQuadricErrorV2::GetAttributeCount() const
```

Возвращает результат WedgeCount.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает WedgeCount.Num()
```

<a id="sym-638736"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::GetWedgeCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 447 · function

```
int UE::Geometry::TAttrBasedQuadricErrorV2::GetWedgeCount(int AttributeIndex) const
```

Возвращает результат индексирования WedgeCount значением AttributeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа WedgeCount.

AST · строки 447–450

```
449 Возвращает WedgeCount[AttributeIndex]
```

<a id="sym-638737"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::IsWedgeActive

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 452 · function

```
bool UE::Geometry::TAttrBasedQuadricErrorV2::IsWedgeActive(int WedgeIndex) const
```

AST · строки 452–455

```
454 Возвращает AttrWedgeQuadricDatas[WedgeIndex].TotalAreaTerm > 0.
```

<a id="sym-638738"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::GetWedgeAttributeIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 457 · function

```
const FIndex3i & UE::Geometry::TAttrBasedQuadricErrorV2::GetWedgeAttributeIndex(int WedgeIndex) const
```

Границы Ctags · строки 457–460

```
459 Возвращает AttrWedgeQuadricDatas[WedgeIndex].AttrTri
```

<a id="sym-638739"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::OptimalPointImpl

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 465 · prototype

```
bool UE::Geometry::TAttrBasedQuadricErrorV2::OptimalPointImpl(TVector<RealType> & OutResult) const
```

Реализация для этой записи пока не установлена.

<a id="sym-638740"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::ComputeScaledAttributes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 467 · prototype

```
FAttrArray UE::Geometry::TAttrBasedQuadricErrorV2::ComputeScaledAttributes(const TVector<RealType> & P) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638755)

<a id="sym-638741"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::Evaluate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 469 · prototype

```
RealType UE::Geometry::TAttrBasedQuadricErrorV2::Evaluate(const TVector<RealType> & P,const FAttrArray & ScaledWedgeAttrs) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638757)

<a id="sym-638742"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::MergeVertexQuadricsToEdgeQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 471 · prototype

```
bool UE::Geometry::TAttrBasedQuadricErrorV2::MergeVertexQuadricsToEdgeQuadric(const TAttrBasedQuadricErrorV2 & VertexQuadric0,const TAttrBasedQuadricErrorV2 & VertexQuadric1,const TAttrBasedQuadricErrorV2 * TriangleQuadricA,const TAttrBasedQuadricErrorV2 * TriangleQuadricB,const int LocalEdgeIndexA,const int LocalEdgeIndexB,const RealType RemoveScale)
```

[Разбор связанной реализации](symbols-0639.md#sym-638749)

<a id="sym-638743"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::AAddOuterProduct

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 480 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::AAddOuterProduct(const TVector<RealType> & V)
```

AST · строки 480–488

```
482 Обновляет BaseStruct::Axx операцией += с V.X * V.X
483 Обновляет BaseStruct::Axy операцией += с V.X * V.Y
484 Обновляет BaseStruct::Axz операцией += с V.X * V.Z
485 Обновляет BaseStruct::Ayy операцией += с V.Y * V.Y
486 Обновляет BaseStruct::Ayz операцией += с V.Y * V.Z
487 Обновляет BaseStruct::Azz операцией += с V.Z * V.Z
```

<a id="sym-638744"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::AAddCrossProductSquaredTranspose

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 490 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::AAddCrossProductSquaredTranspose(const TVector<RealType> & V)
```

AST · строки 490–503

```
492 Объявляет — const RealType V0Sqr = V.X * V.X;
493 Объявляет — const RealType V1Sqr = V.Y * V.Y;
494 Объявляет — const RealType V2Sqr = V.Z * V.Z;
496 Обновляет BaseStruct::Axx операцией += с V1Sqr + V2Sqr
497 Обновляет BaseStruct::Ayy операцией += с V0Sqr + V2Sqr
498 Обновляет BaseStruct::Azz операцией += с V0Sqr + V1Sqr
500 Обновляет BaseStruct::Axy операцией -= с V.X * V.Y
501 Обновляет BaseStruct::Axz операцией -= с V.X * V.Z
502 Обновляет BaseStruct::Ayz операцией -= с V.Y * V.Z
```

<a id="sym-638745"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::AScale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 505 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::AScale(const RealType Alpha)
```

AST · строки 505–514

```
507 Обновляет BaseStruct::Axx операцией *= с Alpha
508 Обновляет BaseStruct::Ayy операцией *= с Alpha
509 Обновляет BaseStruct::Azz операцией *= с Alpha
511 Обновляет BaseStruct::Axy операцией *= с Alpha
512 Обновляет BaseStruct::Axz операцией *= с Alpha
513 Обновляет BaseStruct::Ayz операцией *= с Alpha
```

<a id="sym-638746"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::MakeProbabilisticPlaneQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 516 · prototype

```
void UE::Geometry::TAttrBasedQuadricErrorV2::MakeProbabilisticPlaneQuadric(const TVector<RealType> & P0,const TVector<RealType> & P1,const TVector<RealType> & P2,const RealType SigmaN)
```

[Разбор связанной реализации](symbols-0639.md#sym-638752)

<a id="sym-638747"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::MakeTriangleQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 522 · prototype

```
void UE::Geometry::TAttrBasedQuadricErrorV2::MakeTriangleQuadric(const TVector<RealType> & P0,const TVector<RealType> & P1,const TVector<RealType> & P2)
```

[Разбор связанной реализации](symbols-0639.md#sym-638753)

<a id="sym-638748"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::MakeProbabilisticTriangleQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 527 · prototype

```
void UE::Geometry::TAttrBasedQuadricErrorV2::MakeProbabilisticTriangleQuadric(const TVector<RealType> & P0,const TVector<RealType> & P1,const TVector<RealType> & P2,const RealType SigmaN)
```

[Разбор связанной реализации](symbols-0639.md#sym-638754)

<a id="sym-638749"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::MergeVertexQuadricsToEdgeQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 547 · function

```
bool UE::Geometry::TAttrBasedQuadricErrorV2::MergeVertexQuadricsToEdgeQuadric(const TAttrBasedQuadricErrorV2 & VertexQuadric0,const TAttrBasedQuadricErrorV2 & VertexQuadric1,const TAttrBasedQuadricErrorV2 * TriangleQuadricA,const TAttrBasedQuadricErrorV2 * TriangleQuadricB,const int LocalEdgeIndexA,const int LocalEdgeIndexB,const RealType RemoveScale)
```

AST · строки 547–678

```
556 Вызывает WedgeCount.Init(0, VertexQuadric0.WedgeCount.Num())
557 Вызывает checkSlow(VertexQuadric0.WedgeCount.Num() == VertexQuadric1.WedgeCount.Num())
561 Объявляет — int Src0WedgeBegin = 0;
562 Объявляет — int Src1WedgeBegin = 0;
563 Объявляет — int TriAWedgeBegin = 0;
564 Объявляет — int TriBWedgeBegin = 0;
566 Объявляет — int MergedWedgeBegin = 0;
568 Объявляет — const int NextLocalEdgeIndexA = (LocalEdgeIndexA + 1) % 3;
569 Объявляет — const int NextLocalEdgeIndexB = (LocalEdgeIndexB + 1) % 3;
571 Объявляет — TArray<FAttrWedgeQuadricData, TInlineAllocator<InlineAttrElements>> MergedAttrWedgeQuadricDatas;
572 Объявляет — TArray<int, TInlineAllocator<InlineAttrElements>> MergedWedgeCount;
579 Объявляет — bool CheckFailed = false;
581 Цикл — for (int i=0; i<VertexQuadric0.WedgeCount.Num(); ++i)
583   Объявляет — const int NSrc0 = VertexQuadric0.WedgeCount[i];
584   Объявляет — const int NSrc1 = VertexQuadric1.WedgeCount[i];
586   Объявляет — const int NTriA = TriangleQuadricA ? TriangleQuadricA->WedgeCount[i] : 0;
587   Объявляет — const int NTriB = TriangleQuadricB ? TriangleQuadricB->WedgeCount[i] : 0;
590   Цикл — for (int j=0; j<NSrc0; ++j)
592     Вызывает MergedAttrWedgeQuadricDatas.Add(VertexQuadric0.AttrWedgeQuadricDatas[Src0WedgeBegin + j])
594   Объявляет — int NMerged = NSrc0;
597   Цикл — for (int j=0; j<NSrc1; ++j)
600     Объявляет — const FIndex3i& AttrTri1 = VertexQuadric1.AttrWedgeQuadricDatas[Src1WedgeBegin + j].AttrTri;
601     Вызывает checkSlow(AttrTri1.B == IndexConstants::InvalidID && AttrTri1.C == IndexConstants::InvalidID)
602     Объявляет — const int EID1 = AttrTri1.A;
604     Объявляет — int MergeIdx = IndexConstants::InvalidID;
605     Цикл — for (int k=0; k<NMerged; ++k)
607       Объявляет — const FIndex3i& AttrTri0 = MergedAttrWedgeQuadricDatas[MergedWedgeBegin + k].AttrTri;
608       Вызывает checkSlow(AttrTri0.C == IndexConstants::InvalidID)
609       Объявляет — const int EID0 = AttrTri0.A;
611       Если (NTriA > 0)
613         Вызывает checkSlow(NTriA == 1)
614         Объявляет — const FIndex3i AttrTriA = TriangleQuadricA->AttrWedgeQuadricDatas[TriAWedgeBegin].AttrTri;
616         Объявляет — const int EIDA_0 = AttrTriA[LocalEdgeIndexA];
617         Объявляет — const int EIDA_1 = AttrTriA[NextLocalEdgeIndexA];
619         Если ((EIDA_0 == EID0 && EIDA_1 == EID1) || (EIDA_0 == EID1 && EIDA_1 == EID0))
621           Если (!(MergeIdx == IndexConstants::InvalidID || MergeIdx == MergedWedgeBegin + k))
622             Записывает в CheckFailed значение true
624           Записывает в MergeIdx значение MergedWedgeBegin + k
628       Если (NTriB > 0)
630         Вызывает checkSlow(NTriB == 1)
631         Объявляет — const FIndex3i AttrTriB = TriangleQuadricB->AttrWedgeQuadricDatas[TriBWedgeBegin].AttrTri;
633         Объявляет — const int EIDB_0 = AttrTriB[LocalEdgeIndexB];
634         Объявляет — const int EIDB_1 = AttrTriB[NextLocalEdgeIndexB];
636         Если ((EIDB_0 == EID0 && EIDB_1 == EID1) || (EIDB_0 == EID1 && EIDB_1 == EID0))
638           Если (!(MergeIdx == IndexConstants::InvalidID || MergeIdx == MergedWedgeBegin + k))
639             Записывает в CheckFailed значение true
641           Записывает в MergeIdx значение MergedWedgeBegin + k
646     Объявляет — const int EID = VertexQuadric1.AttrWedgeQuadricDatas[Src1WedgeBegin + j].AttrTri[0];
647     Если (MergeIdx == IndexConstants::InvalidID)
650       Записывает в MergeIdx значение MergedAttrWedgeQuadricDatas.AddZeroed()
651       Записывает в MergedAttrWedgeQuadricDatas[MergeIdx].AttrTri значение FIndex3i( EID, IndexConstants::InvalidID, IndexConstants::InvalidID )
652       Операция — NMerged++
654     Иначе
656       Записывает в MergedAttrWedgeQuadricDatas[MergeIdx].AttrTri[1] значение EID
660     Вызывает MergedAttrWedgeQuadricDatas[MergeIdx].AccumulateQuadricData(VertexQuadric1.AttrWedgeQuadricDatas[Src1WedgeBegin + j])
664   Обновляет MergedWedgeBegin операцией += с NMerged
665   Вызывает MergedWedgeCount.Add(NMerged)
667   Обновляет Src0WedgeBegin операцией += с NSrc0
668   Обновляет Src1WedgeBegin операцией += с NSrc1
669   Обновляет TriAWedgeBegin операцией += с NTriA
670   Обновляет TriBWedgeBegin операцией += с NTriB
674 Записывает в AttrWedgeQuadricDatas значение MoveTemp(MergedAttrWedgeQuadricDatas)
675 Записывает в WedgeCount значение MoveTemp(MergedWedgeCount)
677 Возвращает !CheckFailed
```

<a id="sym-638750"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::AccumulateFaceQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 681 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::AccumulateFaceQuadric(const int CornerIdx,RealType TriArea,RealType Weight,const TAttrBasedQuadricErrorV2 & FaceQuadric)
```

AST · строки 681–774

```
684 Вызывает ensure(TriArea > -UE_DOUBLE_KINDA_SMALL_NUMBER)
686 Обновляет GVol операцией += с TriArea * FaceQuadric.GVol
687 Обновляет DVol операцией += с TriArea * FaceQuadric.DVol
688 Обновляет Area операцией += с TriArea
689 Обновляет TotalAreaTerm операцией += с FaceQuadric.TotalAreaTerm
691 Вызывает BaseStruct::Add(Weight, FaceQuadric)
692 Вызывает AttributeData.Add(Weight, FaceQuadric.AttributeData)
694 Если (WedgeCount.IsEmpty())
696   Вызывает WedgeCount.Init(0, FaceQuadric.WedgeCount.Num())
699 Объявляет — int SrcWedgeBegin = 0;
700 Объявляет — int DstWedgeBegin = 0;
701 Объявляет — int MergedWedgeBegin = 0;
703 Объявляет — TArray<FAttrWedgeQuadricData, TInlineAllocator<InlineAttrElements>> MergedAttrWedgeQuadricDatas;
704 Объявляет — TArray<int, TInlineAllocator<InlineAttrElements>> MergedWedgeCount;
707 Цикл — for (int i=0; i<FaceQuadric.WedgeCount.Num(); ++i)
709   Объявляет — const int NSrc = FaceQuadric.WedgeCount[i];
710   Объявляет — const int NDst = WedgeCount[i];
712   Вызывает check(NSrc < 2)
715   Цикл — for (int j=0; j<NDst; ++j)
717     Вызывает MergedAttrWedgeQuadricDatas.Add(AttrWedgeQuadricDatas[DstWedgeBegin + j])
719   Объявляет — int NMerged = NDst;
722   Цикл — for (int j=0; j<NSrc; ++j) //-V1008
725     Объявляет — int EID = FaceQuadric.AttrWedgeQuadricDatas[SrcWedgeBegin + j].AttrTri[CornerIdx];
727     Объявляет — int MergeIdx = IndexConstants::InvalidID;
728     Цикл — for (int k=0; k<NMerged; ++k)
730       Объявляет — const FIndex3i AttrTri = MergedAttrWedgeQuadricDatas[MergedWedgeBegin + k].AttrTri;
731       Вызывает check(AttrTri.C == IndexConstants::InvalidID)
732       Если (AttrTri.A == EID || AttrTri.B == EID)
735         Записывает в MergeIdx значение MergedWedgeBegin + k
736         Выходит из ближайшего цикла или switch — break;
739     Если (MergeIdx == IndexConstants::InvalidID)
742       Записывает в MergeIdx значение MergedAttrWedgeQuadricDatas.AddZeroed()
743       Операция — NMerged++
744       Записывает в MergedAttrWedgeQuadricDatas[MergeIdx].AttrTri значение FIndex3i(EID, IndexConstants::InvalidID, IndexConstants::InvalidID)
747     Вызывает MergedAttrWedgeQuadricDatas[MergeIdx].AccumulateQuadricData(FaceQuadric.AttrWedgeQuadricDatas[SrcWedgeBegin + j])
750   Обновляет MergedWedgeBegin операцией += с NMerged
751   Вызывает MergedWedgeCount.Add(NMerged)
752   Вызывает check(MergedAttrWedgeQuadricDatas.Num() == MergedWedgeBegin)
754   Обновляет DstWedgeBegin операцией += с NDst
755   Обновляет SrcWedgeBegin операцией += с NSrc
758 Ветка препроцессора — #if !UE_BUILD_SHIPPING
761   Вызывает check(MergedWedgeCount.Num() == FaceQuadric.WedgeCount.Num())
763   Объявляет — int MergedWedgeSum = 0;
764   Перебор — for (int N : MergedWedgeCount)
766     Обновляет MergedWedgeSum операцией += с N
768   Вызывает check(MergedWedgeSum == MergedAttrWedgeQuadricDatas.Num())
772 Записывает в AttrWedgeQuadricDatas значение MoveTemp(MergedAttrWedgeQuadricDatas)
773 Записывает в WedgeCount значение MoveTemp(MergedWedgeCount)
```

<a id="sym-638751"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::RemoveFaceQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 777 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::RemoveFaceQuadric(const int CornerIdx,RealType TriArea,RealType RemoveScale,const TAttrBasedQuadricErrorV2 & FaceQuadric)
```

AST · строки 777–833

```
780 Вызывает ensure(TriArea >= -UE_DOUBLE_KINDA_SMALL_NUMBER)
781 Обновляет GVol операцией -= с TriArea * FaceQuadric.GVol
782 Обновляет DVol операцией -= с TriArea * FaceQuadric.DVol
783 Обновляет Area операцией -= с TriArea
785 Обновляет TotalAreaTerm операцией -= с FaceQuadric.TotalAreaTerm
789 Вызывает BaseStruct::Add(-RemoveScale, FaceQuadric)
790 Вызывает AttributeData.Add(-RemoveScale, FaceQuadric.AttributeData)
792 Объявляет — int SrcWedgeBegin = 0;
793 Объявляет — int DstWedgeBegin = 0;
795 Вызывает check(FaceQuadric.WedgeCount.Num() == WedgeCount.Num())
798 Цикл — for (int i=0; i<FaceQuadric.WedgeCount.Num(); ++i)
800   Объявляет — const int NSrc = FaceQuadric.WedgeCount[i];
801   Объявляет — const int NDst = WedgeCount[i];
803   Вызывает checkSlow(NSrc < 2)
805   Объявляет — bool Found = false;
808   Цикл — for (int j=0; j<NSrc; ++j) //-V1008
811     Объявляет — const int EID = FaceQuadric.AttrWedgeQuadricDatas[SrcWedgeBegin + j].AttrTri[CornerIdx];
813     Цикл — for (int k=0; k<NDst; ++k)
815       Объявляет — const FIndex3i AttrTri = AttrWedgeQuadricDatas[DstWedgeBegin + k].AttrTri;
816       Вызывает checkSlow(AttrTri.C == IndexConstants::InvalidID)
818       Если (AttrTri.A == EID || AttrTri.B == EID)
821         Записывает в Found значение true
823         Вызывает AttrWedgeQuadricDatas[DstWedgeBegin + k].RemoveQuadricData(FaceQuadric.AttrWedgeQuadricDatas[SrcWedgeBegin + j])
824         Выходит из ближайшего цикла или switch — break;
827     Вызывает checkSlow(Found)
830   Обновляет DstWedgeBegin операцией += с NDst
831   Обновляет SrcWedgeBegin операцией += с NSrc
```

<a id="sym-638752"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::MakeProbabilisticPlaneQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 836 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::MakeProbabilisticPlaneQuadric(const TVector<RealType> & P0,const TVector<RealType> & P1,const TVector<RealType> & P2,const RealType SigmaN)
```

AST · строки 836–875

```
842 Объявляет — const TVector<RealType> Normal { VectorUtil::NormalArea(P0, P1, P2, Area) };
843 Объявляет — const TVector<RealType> P = (P0 + P1 + P2) * (1./3.);
845 Записывает в TotalAreaTerm значение Area
847 Записывает в BaseStruct::Axx значение TotalAreaTerm * Normal.X * Normal.X
848 Записывает в BaseStruct::Axy значение TotalAreaTerm * Normal.X * Normal.Y
849 Записывает в BaseStruct::Axz значение TotalAreaTerm * Normal.X * Normal.Z
850 Записывает в BaseStruct::Ayy значение TotalAreaTerm * Normal.Y * Normal.Y
851 Записывает в BaseStruct::Ayz значение TotalAreaTerm * Normal.Y * Normal.Z
852 Записывает в BaseStruct::Azz значение TotalAreaTerm * Normal.Z * Normal.Z
854 Объявляет — RealType dotNP = Normal | P;
856 Записывает в BaseStruct::bx значение TotalAreaTerm * -dotNP * Normal.X
857 Записывает в BaseStruct::by значение TotalAreaTerm * -dotNP * Normal.Y
858 Записывает в BaseStruct::bz значение TotalAreaTerm * -dotNP * Normal.Z
860 Записывает в BaseStruct::c значение TotalAreaTerm * dotNP * dotNP
862 Объявляет — const RealType SigmaN2 = SigmaN * SigmaN;
863 Если (SigmaN > 0.)
865   Обновляет BaseStruct::Axx операцией += с TotalAreaTerm * SigmaN2
866   Обновляет BaseStruct::Ayy операцией += с TotalAreaTerm * SigmaN2
867   Обновляет BaseStruct::Azz операцией += с TotalAreaTerm * SigmaN2
869   Обновляет BaseStruct::bx операцией -= с TotalAreaTerm * SigmaN2 * P.X
870   Обновляет BaseStruct::by операцией -= с TotalAreaTerm * SigmaN2 * P.Y
871   Обновляет BaseStruct::bz операцией -= с TotalAreaTerm * SigmaN2 * P.Z
873   Обновляет BaseStruct::c операцией += с TotalAreaTerm * SigmaN2 * P.Dot(P)
```

<a id="sym-638753"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::MakeTriangleQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 878 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::MakeTriangleQuadric(const TVector<RealType> & P0,const TVector<RealType> & P1,const TVector<RealType> & P2)
```

AST · строки 878–899

```
883 Записывает в Area значение VectorUtil::Area(P0, P1, P2)
884 Записывает в TotalAreaTerm значение Area * Area
886 Объявляет — const TVector<RealType> P0xP1 = P0 ^ P1;
887 Объявляет — const TVector<RealType> P1xP2 = P1 ^ P2;
888 Объявляет — const TVector<RealType> P2xP0 = P2 ^ P0;
890 Объявляет — const TVector<RealType> S = P0xP1 + P1xP2 + P2xP0;
891 Объявляет — const RealType Det = P0xP1.Dot(P2);
893 Вызывает AAddOuterProduct(S)
894 Записывает в BaseStruct::bx значение -S.X * Det
895 Записывает в BaseStruct::by значение -S.Y * Det
896 Записывает в BaseStruct::bz значение -S.Z * Det
898 Записывает в BaseStruct::c значение Det * Det
```

<a id="sym-638754"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::MakeProbabilisticTriangleQuadric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 902 · function

```
void UE::Geometry::TAttrBasedQuadricErrorV2::MakeProbabilisticTriangleQuadric(const TVector<RealType> & P0,const TVector<RealType> & P1,const TVector<RealType> & P2,const RealType Sigma)
```

AST · строки 902–950

```
908 Записывает в Area значение VectorUtil::Area(P0, P1, P2)
909 Записывает в TotalAreaTerm значение Area * Area
911 Объявляет — const RealType SigmaSqr = Sigma * Sigma;
913 Объявляет — const TVector<RealType> P0xP1 = P0 ^ P1;
914 Объявляет — const TVector<RealType> P1xP2 = P1 ^ P2;
915 Объявляет — const TVector<RealType> P2xP0 = P2 ^ P0;
917 Объявляет — const RealType Det = P0xP1.Dot(P2);
919 Объявляет — const TVector<RealType> S = P0xP1 + P1xP2 + P2xP0;
921 Объявляет — const TVector<RealType> P1P0 = P0 - P1;
922 Объявляет — const TVector<RealType> P2P1 = P1 - P2;
923 Объявляет — const TVector<RealType> P0P2 = P2 - P0;
925 Вызывает AAddCrossProductSquaredTranspose(P1P0)
926 Вызывает AAddCrossProductSquaredTranspose(P2P1)
927 Вызывает AAddCrossProductSquaredTranspose(P0P2)
928 Вызывает AScale(SigmaSqr)
930 Вызывает AAddOuterProduct(S)
932 Объявляет — const RealType SigmaQ = SigmaSqr * SigmaSqr;
934 Обновляет BaseStruct::Axx операцией += с 6. * SigmaQ
935 Обновляет BaseStruct::Ayy операцией += с 6. * SigmaQ
936 Обновляет BaseStruct::Azz операцией += с 6. * SigmaQ
938 Объявляет — TVector<RealType> B = S * Det - ((P1P0 ^ P0xP1) + (P2P1 ^ P1xP2) + (P0P2 ^ P2xP0)) * SigmaSqr + (P0 + P1 + P2) * (2.0 * SigmaQ);
942 Записывает в BaseStruct::bx значение -B.X
943 Записывает в BaseStruct::by значение -B.Y
944 Записывает в BaseStruct::bz значение -B.Z
946 Записывает в BaseStruct::c значение Det * Det + SigmaSqr * (P0xP1.Dot(P0xP1) + P1xP2.Dot(P1xP2) + P2xP0.Dot(P2xP0)) + 2.0 * SigmaQ * (P0.Dot(P0) + P1.Dot(P1) + P2.Dot(P2)) + 6.0 * SigmaQ * SigmaSqr
```

<a id="sym-638755"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::ComputeScaledAttributes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 953 · function

```
TAttrBasedQuadricErrorV2<RealType>::FAttrArray UE::Geometry::TAttrBasedQuadricErrorV2::ComputeScaledAttributes(const TVector<RealType> & P) const
```

AST · строки 953–976

```
956 Объявляет — FAttrArray WedgeAttrs;
957 Вызывает WedgeAttrs.SetNum(AttrWedgeQuadricDatas.Num())
959 Цикл — for (int i=0; i<AttrWedgeQuadricDatas.Num(); ++i)
961   Объявляет — TVector<RealType>& Attr = WedgeAttrs[i];
962   Если (AttrWedgeQuadricDatas[i].TotalAreaTerm > UE_DOUBLE_KINDA_SMALL_NUMBER)
964     Записывает в Attr.X значение AttrWedgeQuadricDatas[i].G[0].Dot(P) + AttrWedgeQuadricDatas[i].D[0]
965     Записывает в Attr.Y значение AttrWedgeQuadricDatas[i].G[1].Dot(P) + AttrWedgeQuadricDatas[i].D[1]
966     Записывает в Attr.Z значение AttrWedgeQuadricDatas[i].G[2].Dot(P) + AttrWedgeQuadricDatas[i].D[2]
967     Обновляет Attr операцией /= с AttrWedgeQuadricDatas[i].TotalAreaTerm
969   Иначе
971     Записывает в Attr значение TVector<RealType>(0.)
975 Возвращает WedgeAttrs
```

<a id="sym-638756"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::ComputeAttributes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 979 · function

```
TAttrBasedQuadricErrorV2<RealType>::FAttrArray UE::Geometry::TAttrBasedQuadricErrorV2::ComputeAttributes(const TVector<RealType> & P) const
```

AST · строки 979–988

```
981 Объявляет — FAttrArray ScaledAttributes = ComputeScaledAttributes(P);
983 Цикл — for (int i=0; i<AttrWedgeQuadricDatas.Num(); ++i)
985   Обновляет ScaledAttributes[i] операцией /= с AttrWedgeQuadricDatas[i].AttrWeight
987 Возвращает ScaledAttributes
```

<a id="sym-638757"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::Evaluate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 991 · function

```
RealType UE::Geometry::TAttrBasedQuadricErrorV2::Evaluate(const TVector<RealType> & P,const FAttrArray & ScaledWedgeAttrs) const
```

AST · строки 991–1044

```
1009 Объявляет — const RealType ptCp = P.Dot(BaseStruct::MultiplyA(P));
1011 Объявляет — RealType attrDotAttr = 0.;
1012 Объявляет — TVector<RealType> BS { 0. };
1014 Вызывает ensure(ScaledWedgeAttrs.Num() == AttrWedgeQuadricDatas.Num())
1016 Объявляет — int AttrIdx = 0;
1017 Перебор — for (const FAttrWedgeQuadricData& AttrWedgeQuadricData : AttrWedgeQuadricDatas)
1019   Объявляет — const TVector<RealType> (&G)[3] = AttrWedgeQuadricData.G;
1020   Объявляет — const TVector<RealType>& V = ScaledWedgeAttrs[AttrIdx];
1021   Обновляет attrDotAttr операцией += с V.Dot(V) * AttrWedgeQuadricData.TotalAreaTerm
1023   Обновляет BS операцией -= с G[0] * V[0]
1024   Обновляет BS операцией -= с G[1] * V[1]
1025   Обновляет BS операцией -= с G[2] * V[2]
1027   Операция — ++AttrIdx
1029 Объявляет — RealType PBS = P.Dot(BS);
1031 Объявляет — const RealType QuadraticTerm = ptCp + 2.0 * PBS + attrDotAttr;
1032 Объявляет — RealType LinearTerm = RealType(2.) * (BaseStruct::bx * P.X + BaseStruct::by * P.Y + BaseStruct::bz * P.Z);
1033 Объявляет — RealType ConstantTerm = BaseStruct::c;
1035 Записывает в AttrIdx значение 0
1036 Перебор — for (const FAttrWedgeQuadricData& AttrWedgeQuadricData : AttrWedgeQuadricDatas)
1038   Объявляет — const TVector<RealType>& D = AttrWedgeQuadricData.D;
1039   Обновляет LinearTerm операцией -= с RealType(2.) * D.Dot(ScaledWedgeAttrs[AttrIdx])
1040   Операция — ++AttrIdx
1043 Возвращает QuadraticTerm + LinearTerm + ConstantTerm
```

<a id="sym-638758"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::EvaluateGeometryOnly

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 1048 · function

```
RealType UE::Geometry::TAttrBasedQuadricErrorV2::EvaluateGeometryOnly(const TVector<RealType> & P) const
```

AST · строки 1048–1061

```
1055 Объявляет — RealType QuadraticTerm = P.Dot(BaseStruct::MultiplyA(P));
1056 Объявляет — RealType LinearTerm = RealType(2.) * (BaseStruct::bx * P.X + BaseStruct::by * P.Y + BaseStruct::bz * P.Z);
1057 Объявляет — RealType ConstantTerm = BaseStruct::c;
1060 Возвращает QuadraticTerm + LinearTerm + ConstantTerm - AttributeData.ComputeCorrection(P)
```

<a id="sym-638759"></a>

## UE::Geometry::TAttrBasedQuadricErrorV2::ValidateArea

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshSimplificationQuadrics.h, строка 1064 · function

```
bool UE::Geometry::TAttrBasedQuadricErrorV2::ValidateArea() const
```

AST · строки 1064–1090

```
1066 Объявляет — int WedgeBegin = 0;
1067 Цикл — for (int i=0; i<WedgeCount.Num(); ++i)
1069   Объявляет — RealType AttrTotalAreaTerm = 0.;
1070   Объявляет — const int N = WedgeCount[i];
1072   Если (N == 0)
1074     Переходит к следующей итерации — continue;
1077   Цикл — for (int j=0; j<N; ++j)
1079     Обновляет AttrTotalAreaTerm операцией += с AttrWedgeQuadricDatas[WedgeBegin + j].TotalAreaTerm
1081   Обновляет WedgeBegin операцией += с N
1083   Объявляет — const RealType RelError = FMath::Abs(AttrTotalAreaTerm - TotalAreaTerm) / TotalAreaTerm;
1084   Если (RelError > 1.e-12)
1086     Возвращает false
1089 Возвращает true
```

<a id="sym-638760"></a>

## UE::Geometry::FMeshWeights::UniformCentroid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 28 · prototype

```
UE_API FVector3d UE::Geometry::FMeshWeights::UniformCentroid(const FDynamicMesh3 & Mesh,int32 VertexIndex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636360)

Комментарий исходника

```
Compute uniform centroid of a vertex one-ring.
These weights are strictly positive and all equal to 1 / valence
```

<a id="sym-638761"></a>

## UE::Geometry::FMeshWeights::UniformCentroid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 34 · prototype

```
UE_API FVector3d UE::Geometry::FMeshWeights::UniformCentroid(const FDynamicMesh3 & Mesh,int32 VertexIndex,TFunctionRef<FVector3d (int32)> VertexPositionFunc)
```

[Разбор связанной реализации](symbols-0637.md#sym-636361)

Комментарий исходника

```
Compute uniform centroid of a vertex one-ring.
These weights are strictly positive and all equal to 1 / valence
```

<a id="sym-638762"></a>

## UE::Geometry::FMeshWeights::FilteredUniformCentroid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 40 · prototype

```
UE_API FVector3d UE::Geometry::FMeshWeights::FilteredUniformCentroid(const FDynamicMesh3 & Mesh,int32 VertexIndex,TFunctionRef<FVector3d (int32)> VertexPositionFunc,TFunctionRef<bool (int32)> VertexFilterFunc)
```

[Разбор связанной реализации](symbols-0637.md#sym-636362)

Комментарий исходника

```
Compute uniform centroid of a subset of vertex one-ring (eg boundary vertices)
These weights are strictly positive and all equal to 1 / valence
```

<a id="sym-638763"></a>

## UE::Geometry::FMeshWeights::MeanValueCentroid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 46 · prototype

```
UE_API FVector3d UE::Geometry::FMeshWeights::MeanValueCentroid(const FDynamicMesh3 & Mesh,int32 VertexIndex,double WeightClamp=FMathf::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636364)

Комментарий исходника

```
Compute mean-value centroid of a vertex one-ring.
These weights are strictly positive.
```

<a id="sym-638764"></a>

## UE::Geometry::FMeshWeights::MeanValueCentroid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 52 · prototype

```
UE_API FVector3d UE::Geometry::FMeshWeights::MeanValueCentroid(const FDynamicMesh3 & Mesh,int32 VertexIndex,TFunctionRef<FVector3d (int32)> VertexPositionFunc,double WeightClamp=FMathf::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636366)

Комментарий исходника

```
Compute mean-value centroid of a vertex one-ring.
These weights are strictly positive.
```

<a id="sym-638765"></a>

## UE::Geometry::FMeshWeights::CotanCentroid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 59 · prototype

```
UE_API FVector3d UE::Geometry::FMeshWeights::CotanCentroid(const FDynamicMesh3 & Mesh,int32 VertexIndex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636368)

Комментарий исходника

```
Compute cotan-weighted centroid of a vertex one-ring.
These weights are numerically unstable if any of the triangles are degenerate.
We catch these problems and return input vertex as centroid
```

<a id="sym-638766"></a>

## UE::Geometry::FMeshWeights::CotanCentroid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 66 · prototype

```
UE_API FVector3d UE::Geometry::FMeshWeights::CotanCentroid(const FDynamicMesh3 & Mesh,int32 VertexIndex,TFunctionRef<FVector3d (int32)> VertexPositionFunc)
```

[Разбор связанной реализации](symbols-0637.md#sym-636370)

Комментарий исходника

```
Compute cotan-weighted centroid of a vertex one-ring.
These weights are numerically unstable if any of the triangles are degenerate.
We catch these problems and return input vertex as centroid
```

<a id="sym-638767"></a>

## UE::Geometry::FMeshWeights::CotanCentroidSafe

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 76 · prototype

```
UE_API FVector3d UE::Geometry::FMeshWeights::CotanCentroidSafe(const FDynamicMesh3 & Mesh,int32 VertexIndex,double DegenerateTol=100.0,bool * bFailedToUniform=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636372)

Комментарий исходника

```
Compute cotan-weighted centroid of a vertex one-ring, with some weight analysis/clamping to avoid vertices getting "stuck"
in explicit integration/iterations. If failure is detected, Uniform centroid is returned, which does cause some tangential flow
@param DegenerateTol if any weights are larger than this value, return uniform weights instead. Should be > 1.
@param bFailedToUniform will be set to true if non-null and result was clamped
```

<a id="sym-638768"></a>

## UE::Geometry::FMeshWeights::CotanCentroidSafe

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 84 · prototype

```
UE_API FVector3d UE::Geometry::FMeshWeights::CotanCentroidSafe(const FDynamicMesh3 & Mesh,int32 VertexIndex,TFunctionRef<FVector3d (int32)> VertexPositionFunc,double DegenerateTol=100.0,bool * bFailedToUniform=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636374)

Комментарий исходника

```
Compute cotan-weighted centroid of a vertex one-ring, with some weight analysis/clamping to avoid vertices getting "stuck"
in explicit integration/iterations. If failure is detected, Uniform centroid is returned, which does cause some tangential flow
@param DegenerateTol if any weights are larger than this value, return uniform weights instead. Should be > 1.
@param bFailedToUniform will be set to true if non-null and result was clamped
```

<a id="sym-638769"></a>

## UE::Geometry::FMeshWeights::CotanWeightsBlendSafe

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 95 · prototype

```
UE_API void UE::Geometry::FMeshWeights::CotanWeightsBlendSafe(const FDynamicMesh3 & Mesh,int32 VertexIndex,TFunctionRef<void (int32,double)> BlendingFunc,double DegenerateTol=100.0,bool * bFailedToUniform=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636376)

Комментарий исходника

```
Compute cotan-weighted blend for a vertex one-ring, with some weight analysis/clamping to avoid vertices getting "stuck"
in explicit integration/iterations. If failure is detected, Uniform centroid is returned, which does cause some tangential flow.
Equivalent to CotanCentroidSafe() if the weights are used to blend vertex positions, but can be used to weight other properties.
@param BlendingFunc BlendingFunc(NbrVertexID, Weight) will be called for every one-ring neighbour vertex
@param DegenerateTol if any weights are larger than this value, return uniform weights instead. Should be > 1.
@param bFailedToUniform will be set to true if non-null and result was clamped
```

<a id="sym-638770"></a>

## UE::Geometry::FMeshWeights::VoronoiArea

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 103 · prototype

```
UE_API double UE::Geometry::FMeshWeights::VoronoiArea(const FDynamicMesh3 & Mesh,int32 VertexIndex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636379)

Комментарий исходника

```
Compute the Mixed Voronoi Area associated with a vertex.
Based on Fig 4 from "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds", Meyer et al 2002,
```

<a id="sym-638771"></a>

## UE::Geometry::FMeshWeights::VoronoiArea

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 109 · prototype

```
UE_API double UE::Geometry::FMeshWeights::VoronoiArea(const FDynamicMesh3 & Mesh,int32 VertexIndex,TFunctionRef<FVector3d (int32)> VertexPositionFunc)
```

[Разбор связанной реализации](symbols-0637.md#sym-636381)

Комментарий исходника

```
Compute the Mixed Voronoi Area associated with a vertex.
Based on Fig 4 from "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds", Meyer et al 2002,
```

<a id="sym-638772"></a>

## UE::Geometry::FMeshWeights::FMeshWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/MeshWeights.h, строка 113 · prototype

```
UE::Geometry::FMeshWeights::FMeshWeights()
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-638773"></a>

## UE::Geometry::FNormalFlowRemesher::FNormalFlowRemesher

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/NormalFlowRemesher.h, строка 24 · function

```
UE::Geometry::FNormalFlowRemesher::FNormalFlowRemesher(FDynamicMesh3 * MeshIn)
```

AST · строки 24–24

```
24 Инициализирует — : FQueueRemesher(MeshIn)
24 Пустое тело функции.
```

<a id="sym-638774"></a>

## UE::Geometry::FNormalFlowRemesher::BasicRemeshPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/NormalFlowRemesher.h, строка 52 · function

```
void UE::Geometry::FNormalFlowRemesher::BasicRemeshPass()
```

Передаёт управление RemeshWithFaceProjection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает RemeshWithFaceProjection()
```

<a id="sym-638775"></a>

## UE::Geometry::FNormalFlowRemesher::RemeshWithFaceProjection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/NormalFlowRemesher.h, строка 65 · prototype

```
UE_API void UE::Geometry::FNormalFlowRemesher::RemeshWithFaceProjection()
```

[Разбор связанной реализации](symbols-0637.md#sym-636382)

Комментарий исходника

```
Do remeshing with face-aligned projection. During the Projection step of RemeshIteration, perform N passes of
face-aligned projection (N = FaceProjectionPassesPerRemeshIteration).
Additionally, do M passes of face-aligned projection after remeshing has finished (M = NumExtraProjectionIterations).
```

<a id="sym-638776"></a>

## UE::Geometry::FNormalFlowRemesher::TrackedFaceProjectionPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/NormalFlowRemesher.h, строка 68 · prototype

```
UE_API void UE::Geometry::FNormalFlowRemesher::TrackedFaceProjectionPass(double & MaxDistanceMoved,bool bIsTuningIteration)
```

[Разбор связанной реализации](symbols-0637.md#sym-636384)

Комментарий исходника

```
Perform face-aligned projection onto the target mesh. Queue edges whose lengths change because of it.
```

<a id="sym-638777"></a>

## UE::Geometry::FNormalFlowRemesher::TrackedFaceProjectionPass_Serial

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/NormalFlowRemesher.h, строка 69 · prototype

```
UE_API void UE::Geometry::FNormalFlowRemesher::TrackedFaceProjectionPass_Serial(double & MaxDistanceMoved,bool bIsTuningIteration)
```

[Разбор связанной реализации](symbols-0637.md#sym-636390)

<a id="sym-638778"></a>

## UE::Geometry::FNormalFlowRemesher::TrackedFullProjectionPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/NormalFlowRemesher.h, строка 72 · function

```
void UE::Geometry::FNormalFlowRemesher::TrackedFullProjectionPass(bool bParallel)
```

AST · строки 72–87

```
74 Цикл — for (int i = 0; i < FaceProjectionPassesPerRemeshIteration; ++i)
76   Объявляет — double ProjectionDistance;
77   Объявляет — constexpr bool bIsTuningIteration = false;
78   Если (bParallel)
80     Вызывает TrackedFaceProjectionPass(ProjectionDistance, bIsTuningIteration)
82   Иначе
84     Вызывает TrackedFaceProjectionPass_Serial(ProjectionDistance, bIsTuningIteration)
```

<a id="sym-638779"></a>

## UE::Geometry::FNormalFlowRemesher::InitializeVertexBufferForFacePass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/NormalFlowRemesher.h, строка 100 · function

```
void UE::Geometry::FNormalFlowRemesher::InitializeVertexBufferForFacePass()
```

AST · строки 100–124

```
102 Вызывает FQueueRemesher::InitializeVertexBufferForPass()
104 Если (TempWeightBuffer.Num() < Mesh->MaxVertexID())
106   Вызывает TempWeightBuffer.SetNum(2 * Mesh->MaxVertexID())
108 Вызывает TempWeightBuffer.Init(0.0, TempWeightBuffer.Num())
110 Объявляет — int NumTriangleVertices = 3 * Mesh->MaxTriangleID();
112 Если (ProjectionWeightBuffer.Num() < NumTriangleVertices)
114   Вызывает ProjectionWeightBuffer.SetNum(2 * NumTriangleVertices)
116 Вызывает ProjectionWeightBuffer.Init(0.0, ProjectionWeightBuffer.Num())
118 Если (ProjectionVertexBuffer.Num() < NumTriangleVertices)
120   Вызывает ProjectionVertexBuffer.SetNum(2 * NumTriangleVertices)
122 Вызывает ProjectionVertexBuffer.Init(FVector3d{ 0,0,0 }, ProjectionWeightBuffer.Num())
```

<a id="sym-638780"></a>

## UE::Geometry::FNormalFlowRemesher::EdgeFlipWouldReduceNormalError

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/NormalFlowRemesher.h, строка 139 · prototype

```
UE_API bool UE::Geometry::FNormalFlowRemesher::EdgeFlipWouldReduceNormalError(int EdgeID,double BadEdgeErrorThreshold=0.01,double ImprovementRatioThreshold=0.75) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636393)

Комментарий исходника

```
Test to see if flipping an edge would improve "normal error". Normal error for a triangle is:
0.5 * (1.0 - TriangleNormal \cdot ProjectedNormal),
where ProjectedNormal is the normal of the triangle returned by finding the closest point on ProjTarget. The normal 
error for an edge is the sum of errors for the edge's incident triangles.

@param EdgeID Edge to consider.
@param BadEdgeErrorThreshold Only edges with this error or greater are candidates for flipping.
@param ImprovementRatioThreshold New edge must have error less than old edge error times this ratio.

@return True iff (CurrentEdgeError > BadEdgeErrorThreshold) and (NewEdgeError < ImprovementRatioThreshold * CurrentEdgeError)
```

<a id="sym-638781"></a>

## UE::Geometry::FNormalFlowRemesher::TrackedEdgeFlipPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/NormalFlowRemesher.h, строка 142 · prototype

```
UE_API void UE::Geometry::FNormalFlowRemesher::TrackedEdgeFlipPass()
```

[Разбор связанной реализации](symbols-0637.md#sym-636394)

Комментарий исходника

```
Flip all edges for which EdgeFlipWouldReduceNormalError returns true
```

<a id="sym-638782"></a>

## UE::Geometry::FAverageOverlayToVertices::FAverageOverlayToVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/AverageOverlayToVertices.h, строка 56 · prototype

```
UE_API UE::Geometry::FAverageOverlayToVertices::FAverageOverlayToVertices(const FDynamicMesh3 & InMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636398)

<a id="sym-638783"></a>

## UE::Geometry::FAverageOverlayToVertices::~FAverageOverlayToVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/AverageOverlayToVertices.h, строка 58 · prototype

```
UE::Geometry::FAverageOverlayToVertices::~FAverageOverlayToVertices()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638784"></a>

## UE::Geometry::FAverageOverlayToVertices::AverageOverlay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/AverageOverlayToVertices.h, строка 72 · prototype

```
bool UE::Geometry::FAverageOverlayToVertices::AverageOverlay(const TDynamicMeshOverlay<RealType,ElementSize> * Overlay,TArray<RealType> & VertexValues,TArray<bool> & HasElements)
```

[Разбор связанной реализации](symbols-0637.md#sym-636399)

Комментарий исходника

```
Compute the per-vertex values which are the weighted average of all vertex element values stored in the overlay. 

@param Overlay      Overlay containing the element values to be averaged.
@param VertexValues Array of per-vertex averaged element values. The size is either equal to the 
                    ElementSize*Mesh.MaxVertexID() or ElementSize*Selection.Num() if Selection is not empty. 
@param HasElements  Array of per-vertex flags, indicating if the vertex had at least one element set in the  
                    overlay and contains correct averaged value.

@return true on success, false otherwise
```

<a id="sym-638785"></a>

## UE::Geometry::FExteriorVisibilitySampling::ComputePerTriangleOcclusion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/DetectExteriorVisibility.h, строка 35 · prototype

```
void UE::Geometry::FExteriorVisibilitySampling::ComputePerTriangleOcclusion(const FDynamicMesh3 & Mesh,TArray<bool> & OutTriOccluded,bool bPerPolyGroup,const FExteriorVisibilitySampling & SamplingParameters,TArrayView<const bool> SkipTris=TArrayView<const bool> ())
```

[Разбор связанной реализации](symbols-0637.md#sym-636413)

Комментарий исходника

```
Compute per-triangle visibility array for a triangle mesh
@param OutTriOccluded		For each valid triangle ID, OutTriOccluded[ID] will be true if that triangle is hidden, false if it is visible
@param bPerPolyGroup			If true, visiblity will be determined on a per group basis: If any triangle in a group is visible, the whole group will be marked as not-occluded
@param SamplingParameters	Parameters controlling how exterior visiblity is tested
@param SkipTris				True for triangles do not need visibility testing (will be marked as not occluded). If empty, no triangles will be skipped.
```

<a id="sym-638786"></a>

## UE::Geometry::FExteriorVisibilitySampling::ComputePerTriangleOcclusion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/DetectExteriorVisibility.h, строка 44 · prototype

```
void UE::Geometry::FExteriorVisibilitySampling::ComputePerTriangleOcclusion(const FDynamicMesh3 & Mesh,TFunctionRef<bool (int32)> IsTriTransparent,TArray<bool> & OutTriOccluded,bool bPerPolyGroup,const FExteriorVisibilitySampling & SamplingParameters,TArrayView<const bool> SkipTris=TArrayView<const bool> ())
```

[Разбор связанной реализации](symbols-0637.md#sym-636427)

Комментарий исходника

```
Compute per-triangle visibility array for a triangle mesh, with support for transparent (non-occluding) triangles
@param IsTriTransparent		Indicator function returns true if a triangle is 'transparent' (should not occlude, but can still be occluded)
@param OutTriOccluded		For each valid triangle ID, OutTriOccluded[ID] will be true if that triangle is hidden, false if it is visible
@param bPerPolyGroup			If true, visiblity will be determined on a per group basis: If any triangle in a group is visible, the whole group will be marked as not-occluded
@param SamplingParameters	Parameters controlling how exterior visiblity is tested
@param SkipTris				True for triangles do not need visibility testing (will be marked as not occluded). If empty, no triangles will be skipped.
```

<a id="sym-638787"></a>

## UE::Geometry::FExteriorVisibilitySampling::ComputePerTriangleOcclusionFromDirections

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/DetectExteriorVisibility.h, строка 57 · prototype

```
void UE::Geometry::FExteriorVisibilitySampling::ComputePerTriangleOcclusionFromDirections(const FDynamicMesh3 & Mesh,TFunctionRef<bool (int32)> IsTriTransparent,TArray<bool> & OutTriOccluded,bool bPerPolyGroup,TConstArrayView<FVector3d> InitialTestDirections,TConstArrayView<FVector3d> FullTestDirections,bool bAlsoSampleTriangleNormalDirections,const FExteriorVisibilitySampling & SamplingParameters,TArrayView<const bool> SkipTris=TArrayView<const bool> ())
```

[Разбор связанной реализации](symbols-0637.md#sym-636428)

Комментарий исходника

```
Compute per-triangle visibility array for a triangle mesh, with support for transparent (non-occluding) triangles, and with custom sampling directions (ignoring the NumSearchDirections parameter)
@param IsTriTransparent		Indicator function returns true if a triangle is 'transparent' (should not occlude, but can still be occluded)
@param OutTriOccluded		For each valid triangle ID, OutTriOccluded[ID] will be true if that triangle is hidden, false if it is visible
@param InitialViewTestDirections Initial directions to test for triangle visibility/occlusion. Note: directions are from mesh surface toward outside.
Use this to specify a small set of directions (e.g., cardinal directions) to test per triangle before using the full set, which can help improve the algorithm performance.
@param FullViewTestDirections Full set of directions to test for triangle visibility/occlusion. Note: directions are from mesh surface toward outside
@param bAlsoSampleTriangleNormalDirections Whether to also sample in the normal direction for each triangle. Can be disabled for greater control over the sampling directions.
@param bPerPolyGroup			If true, visiblity will be determined on a per group basis: If any triangle in a group is visible, the whole group will be marked as not-occluded
@param SamplingParameters	Parameters controlling how exterior visiblity is tested
@param SkipTris				True for triangles do not need visibility testing (will be marked as not occluded). If empty, no triangles will be skipped.
```

<a id="sym-638788"></a>

## UE::Geometry::FExteriorVisibilitySampling::GetRestrictedViewDirections

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/DetectExteriorVisibility.h, строка 62 · prototype

```
TArray<FVector3d> UE::Geometry::FExteriorVisibilitySampling::GetRestrictedViewDirections(TConstArrayView<FVector3d> RestrictViewDirections,double RestrictViewAngle,int32 NumSphereSamples)
```

[Разбор связанной реализации](symbols-0637.md#sym-636429)

<a id="sym-638789"></a>

## UE::Geometry::FDetectPerDynamicMeshExteriorVisibility::FDynamicMeshInstance::FDynamicMeshInstance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/DetectExteriorVisibility.h, строка 74 · prototype

```
UE::Geometry::FDetectPerDynamicMeshExteriorVisibility::FDynamicMeshInstance::FDynamicMeshInstance()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638790"></a>

## UE::Geometry::FDetectPerDynamicMeshExteriorVisibility::FDynamicMeshInstance::FDynamicMeshInstance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/DetectExteriorVisibility.h, строка 75 · function

```
UE::Geometry::FDetectPerDynamicMeshExteriorVisibility::FDynamicMeshInstance::FDynamicMeshInstance(FDynamicMesh3 * Mesh,const FTransform & InTransform)
```

AST · строки 75–78

```
75 Инициализирует — : SourceMesh(Mesh)
77 Вызывает Transforms.Append(InTransform)
```

<a id="sym-638791"></a>

## UE::Geometry::FDetectPerDynamicMeshExteriorVisibility::ComputeHidden

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/DetectExteriorVisibility.h, строка 100 · prototype

```
void UE::Geometry::FDetectPerDynamicMeshExteriorVisibility::ComputeHidden(TArray<bool> & OutIsOccluded,TArray<bool> * OutTransparentIsOccluded=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636430)

Комментарий исходника

```
Compute which source meshes are hidden
@param OutIsOccluded				Indicate if each mesh in Instances is hidden (true) or visible (false)
@param OutTransparentIsOccluded	If provided, indicate if each mesh in TransparentInstances is hidden (true) or visible (false). If not provided, TransparentInstances are not tested.
```

<a id="sym-638792"></a>

## UE::Geometry::FDisplaceMesh::DisplaceMeshWithVertexWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/DisplaceMesh.h, строка 21 · function

```
void UE::Geometry::FDisplaceMesh::DisplaceMeshWithVertexWeights(FDynamicMesh3 & Mesh,const FMeshNormals & Normals,const TArray<float> & VertexWeights,float Intensity)
```

AST · строки 21–43

```
26 Вызывает check(VertexWeights.Num() >= Mesh.MaxVertexID())
27 Вызывает check(Normals.GetNormals().Num() >= Mesh.MaxVertexID())
29 Объявляет — int NumVertices = Mesh.MaxVertexID();
31 Вызывает ParallelFor(NumVertices, [&Mesh, &VertexWeights, &Normals, Intensity](int32 VertexID) { if (!Mesh.IsVertex(VertexID)) { return; } float Offset = VertexWeights[VertexID]; FVector3d NewPosition = Mesh.GetVertexRef(VertexID) + (Offset * Intensity * Normals[VertexID]); Mesh.SetVertex(VertexID, NewPosition, false); })
42 Вызывает Mesh.UpdateChangeStamps(true, false)
```

<a id="sym-638793"></a>

## UE::Geometry::FDisplaceMesh::DisplaceMeshWithVertexWeights::__anon495898ab0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/DisplaceMesh.h, строка 32 · function

```
UE::Geometry::FDisplaceMesh::DisplaceMeshWithVertexWeights::__anon495898ab0102(int32 VertexID)
```

Лямбда AST · строки 32–41

```
31 Захват лямбды — [&Mesh, &VertexWeights, &Normals, Intensity]
33 Если (!Mesh.IsVertex(VertexID))
35   Завершает вызов без значения
38 Объявляет — float Offset = VertexWeights[VertexID];
39 Объявляет — FVector3d NewPosition = Mesh.GetVertexRef(VertexID) + (Offset * Intensity * Normals[VertexID]);
40 Вызывает Mesh.SetVertex(VertexID, NewPosition, false)
```

<a id="sym-638794"></a>

## UE::Geometry::FExtrudeBoundaryEdgesFixLayout::~FExtrudeBoundaryEdgesFixLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 24 · prototype

```
UE::Geometry::FExtrudeBoundaryEdgesFixLayout::~FExtrudeBoundaryEdgesFixLayout()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638795"></a>

## UE::Geometry::FExtrudeBoundaryEdges::FExtrudeFrame::FExtrudeFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 38 · function

```
UE::Geometry::FExtrudeBoundaryEdges::FExtrudeFrame::FExtrudeFrame()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-638796"></a>

## UE::Geometry::FExtrudeBoundaryEdges::FExtrudeFrame::FExtrudeFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 40 · function

```
UE::Geometry::FExtrudeBoundaryEdges::FExtrudeFrame::FExtrudeFrame(const FFrame3d & FrameIn)
```

AST · строки 40–42

```
41 Инициализирует — : Frame(FrameIn)
42 Пустое тело функции.
```

<a id="sym-638797"></a>

## UE::Geometry::FExtrudeBoundaryEdges::FExtrudeFrame::FExtrudeFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 43 · function

```
UE::Geometry::FExtrudeBoundaryEdges::FExtrudeFrame::FExtrudeFrame(const FFrame3d & FrameIn,const FVector3d & InFrameScaleDirection,double ScalingIn)
```

AST · строки 43–47

```
44 Инициализирует — : Frame(FrameIn) , InFrameScaleDirection(InFrameScaleDirection) , Scaling(ScalingIn)
47 Пустое тело функции.
```

<a id="sym-638798"></a>

## UE::Geometry::FExtrudeBoundaryEdges::FExtrudeFrame::FromFramePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 49 · prototype

```
UE_API FVector3d UE::Geometry::FExtrudeBoundaryEdges::FExtrudeFrame::FromFramePoint(FVector3d FramePoint) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636448)

<a id="sym-638799"></a>

## UE::Geometry::FExtrudeBoundaryEdges::FExtrudeFrame::ToFramePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 51 · prototype

```
UE_API FVector3d UE::Geometry::FExtrudeBoundaryEdges::FExtrudeFrame::ToFramePoint(FVector3d WorldPoint) const
```

Реализация для этой записи пока не установлена.

<a id="sym-638800"></a>

## UE::Geometry::FExtrudeBoundaryEdges::__anon916720660102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 91 · function

```
UE::Geometry::FExtrudeBoundaryEdges::__anon916720660102(const FVector3d& Position, const FExtrudeFrame& ExtrudeFrame, int32 SourceVid)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [this]
92 Возвращает ExtrudeFrame.FromFramePoint(FVector3d(this->DefaultOffsetDistance, 0, 0))
```

<a id="sym-638801"></a>

## UE::Geometry::FExtrudeBoundaryEdges::FExtrudeBoundaryEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 116 · prototype

```
UE_API UE::Geometry::FExtrudeBoundaryEdges::FExtrudeBoundaryEdges(FDynamicMesh3 * mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636439)

<a id="sym-638802"></a>

## UE::Geometry::FExtrudeBoundaryEdges::~FExtrudeBoundaryEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 118 · prototype

```
UE::Geometry::FExtrudeBoundaryEdges::~FExtrudeBoundaryEdges()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638803"></a>

## UE::Geometry::FExtrudeBoundaryEdges::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 124 · prototype

```
UE_API bool UE::Geometry::FExtrudeBoundaryEdges::Apply(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0637.md#sym-636440)

Комментарий исходника

```
Apply the operation to the input mesh.
@return true if the algorithm succeeds
```

<a id="sym-638804"></a>

## UE::Geometry::FExtrudeBoundaryEdges::GetInputEdgePairings

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 132 · prototype

```
UE_API bool UE::Geometry::FExtrudeBoundaryEdges::GetInputEdgePairings(const FDynamicMesh3 & Mesh,TArray<int32> & InputEids,bool bAssignAnyBoundaryNeighborToUnmatched,TArray<FNewVertSourceData> & NewVertDataOut,TMap<int32,FIndex2i> & EidToIndicesIntoNewVertsOut)
```

[Разбор связанной реализации](symbols-0637.md#sym-636442)

Комментарий исходника

```
Pairs up edges across vertices to help in extrusion frame calculation. Public because it is used by
the extrude edges activity to find an operational space for the gizmos used to set extrude distance.

@return false if there is an error.
```

<a id="sym-638805"></a>

## UE::Geometry::FExtrudeBoundaryEdges::GetExtrudeFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeBoundaryEdges.h, строка 142 · prototype

```
UE_API bool UE::Geometry::FExtrudeBoundaryEdges::GetExtrudeFrame(const FDynamicMesh3 & Mesh,int32 Vid,int32 IncomingEid,int32 OutgoingEid,FExtrudeFrame & ExtrudeFrameOut,double ScalingLimit)
```

[Разбор связанной реализации](symbols-0637.md#sym-636446)

Комментарий исходника

```
Gets an extrude frame given a vert and its neighboring boundary edges. Like GetInputEdgePairings,
public because it is used to set up UX for setting extrude distance.

@return false if there is an error.
```

<a id="sym-638806"></a>

## UE::Geometry::FExtrudeMeshFixLayout::~FExtrudeMeshFixLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeMesh.h, строка 27 · prototype

```
UE::Geometry::FExtrudeMeshFixLayout::~FExtrudeMeshFixLayout()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638807"></a>

## UE::Geometry::FExtrudeMesh::FExtrudeMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeMesh.h, строка 104 · prototype

```
UE_API UE::Geometry::FExtrudeMesh::FExtrudeMesh(FDynamicMesh3 * mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636450)

<a id="sym-638808"></a>

## UE::Geometry::FExtrudeMesh::~FExtrudeMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeMesh.h, строка 106 · prototype

```
UE::Geometry::FExtrudeMesh::~FExtrudeMesh()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638809"></a>

## UE::Geometry::FExtrudeMesh::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeMesh.h, строка 112 · function

```
EOperationValidationResult UE::Geometry::FExtrudeMesh::Validate()
```

AST · строки 112–119

```
118 Возвращает EOperationValidationResult::Ok
```

<a id="sym-638810"></a>

## UE::Geometry::FExtrudeMesh::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeMesh.h, строка 126 · prototype

```
UE_API bool UE::Geometry::FExtrudeMesh::Apply()
```

[Разбор связанной реализации](symbols-0637.md#sym-636452)

Комментарий исходника

```
Apply the Extrude operation to the input mesh.
@return true if the algorithm succeeds
```

<a id="sym-638811"></a>

## UE::Geometry::FExtrudeMesh::ApplyExtrude

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/ExtrudeMesh.h, строка 132 · prototype

```
UE_API bool UE::Geometry::FExtrudeMesh::ApplyExtrude(FExtrusionInfo & Region,FMeshNormals * UseNormals=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636453)

<a id="sym-638812"></a>

## UE::Geometry::FFFDLattice::FFFDLattice

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 51 · prototype

```
UE_API UE::Geometry::FFFDLattice::FFFDLattice(const FVector3i & InDims,const FDynamicMesh3 & InMesh,float Padding)
```

[Разбор связанной реализации](symbols-0637.md#sym-636456)

Комментарий исходника

```
Create a lattice that fits the given mesh and has the given resolution along each dimension. Also precompute
the weight of each mesh vertex inside the appropriate lattice cell.
```

<a id="sym-638813"></a>

## UE::Geometry::FFFDLattice::FFFDLattice

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 55 · prototype

```
UE_API UE::Geometry::FFFDLattice::FFFDLattice(const FVector3i & InDims,const FDynamicMesh3 * Mesh,float Padding,const FAxisAlignedBox3d & InInitialBounds,const FTransformSRT3d & LatticeTransform=FTransformSRT3d::Identity ())
```

[Разбор связанной реализации](symbols-0637.md#sym-636457)

Комментарий исходника

```
Create a lattice that fits the oriented box defined by the AABB and Transform, and has the given resolution along each dimension. Also precompute
the weight of each mesh vertex inside the appropriate lattice cell. Mesh vertices outside of the oriented bounding box should have a LatticeCell value of {-1, -1, -1}.
```

<a id="sym-638814"></a>

## UE::Geometry::FFFDLattice::VertexHasValidEmbedding

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 58 · prototype

```
UE_API bool UE::Geometry::FFFDLattice::VertexHasValidEmbedding(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636464)

Комментарий исходника

```
Whether the given vertex has a valid embedding, i.e. whether the original vertex location was inside a lattice cell and it would be affected by lattice deformation
```

<a id="sym-638815"></a>

## UE::Geometry::FFFDLattice::GetDeformedMeshVertexPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 62 · prototype

```
UE_API void UE::Geometry::FFFDLattice::GetDeformedMeshVertexPositions(const TArray<FVector3d> & LatticeControlPoints,TArray<FVector3d> & OutVertexPositions,ELatticeInterpolation Interpolation=ELatticeInterpolation::Linear,FLatticeExecutionInfo ExecutionInfo=FLatticeExecutionInfo (),FProgressCancel * Progress=nullptr) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636465)

Комментарий исходника

```
Using the Lattice's current control point positions and the original embedding information, compute the
deformed mesh vertex positions.
```

<a id="sym-638816"></a>

## UE::Geometry::FFFDLattice::GetRotatedOverlayNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 70 · prototype

```
UE_API void UE::Geometry::FFFDLattice::GetRotatedOverlayNormals(const TArray<FVector3d> & LatticeControlPoints,const FDynamicMeshNormalOverlay * NormalOverlay,TArray<FVector3f> & OutNormals,ELatticeInterpolation Interpolation=ELatticeInterpolation::Linear,FLatticeExecutionInfo ExecutionInfo=FLatticeExecutionInfo (),FProgressCancel * Progress=nullptr) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636467)

Комментарий исходника

```
Using the Lattice's current control point positions, the original embedding information, and the original
normals contained in an overlay, compute the new rotated normals
```

<a id="sym-638817"></a>

## UE::Geometry::FFFDLattice::GetRotatedMeshVertexNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 79 · prototype

```
UE_API void UE::Geometry::FFFDLattice::GetRotatedMeshVertexNormals(const TArray<FVector3d> & LatticeControlPoints,const TArray<FVector3f> & OriginalNormals,TArray<FVector3f> & OutNormals,ELatticeInterpolation Interpolation,FLatticeExecutionInfo ExecutionInfo,FProgressCancel * Progress) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636469)

Комментарий исходника

```
Using the Lattice's current control point positions, the original embedding information, and the original
normals, compute the new rotated normals
```

<a id="sym-638818"></a>

## UE::Geometry::FFFDLattice::GenerateInitialLatticePositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 87 · prototype

```
UE_API void UE::Geometry::FFFDLattice::GenerateInitialLatticePositions(TArray<FVector3d> & OutLatticePositions) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636459)

Комментарий исходника

```
Return the set of lattice corner positions in undeformed state
```

<a id="sym-638819"></a>

## UE::Geometry::FFFDLattice::GenerateLatticeEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 90 · prototype

```
UE_API void UE::Geometry::FFFDLattice::GenerateLatticeEdges(TArray<FVector2i> & OutLatticeEdges) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636460)

Комментарий исходника

```
Return the lattice edges by index. The indices refer to the array of lattice positions returned by GenerateInitialLatticePositions
```

<a id="sym-638820"></a>

## UE::Geometry::FFFDLattice::GetDimensions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 93 · function

```
const FVector3i & UE::Geometry::FFFDLattice::GetDimensions() const
```

Границы Ctags · строки 93–96

```
95 Возвращает Dimensions
```

<a id="sym-638821"></a>

## UE::Geometry::FFFDLattice::GetCellSize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 99 · function

```
const FVector3d & UE::Geometry::FFFDLattice::GetCellSize() const
```

Границы Ctags · строки 99–102

```
101 Возвращает CellSize
```

<a id="sym-638822"></a>

## UE::Geometry::FFFDLattice::GetInitialBounds

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 105 · function

```
const FAxisAlignedBox3d & UE::Geometry::FFFDLattice::GetInitialBounds() const
```

Границы Ctags · строки 105–108

```
107 Возвращает InitialBounds
```

<a id="sym-638823"></a>

## UE::Geometry::FFFDLattice::ControlPointIndexFromCoordinates

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 111 · function

```
int UE::Geometry::FFFDLattice::ControlPointIndexFromCoordinates(int i,int j,int k) const
```

AST · строки 111–115

```
113 Объявляет — int Idx = k + Dimensions.Z * (j + Dimensions.Y * i);
114 Возвращает Idx
```

<a id="sym-638824"></a>

## UE::Geometry::FFFDLattice::ControlPointIndexFromCoordinates

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 118 · function

```
int UE::Geometry::FFFDLattice::ControlPointIndexFromCoordinates(const FVector3i & Index) const
```

Возвращает результат ControlPointIndexFromCoordinates с аргументами Index.X, Index.Y, Index.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает ControlPointIndexFromCoordinates(Index.X, Index.Y, Index.Z)
```

<a id="sym-638825"></a>

## UE::Geometry::FFFDLattice::InitLattice

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 141 · prototype

```
void UE::Geometry::FFFDLattice::InitLattice(float Padding)
```

[Разбор связанной реализации](symbols-0637.md#sym-636458)

Комментарий исходника

```
Ccnstructor helper function for setting up lattice data
```

<a id="sym-638826"></a>

## UE::Geometry::FFFDLattice::ComputeInitialEmbedding

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 144 · prototype

```
UE_API void UE::Geometry::FFFDLattice::ComputeInitialEmbedding(const FDynamicMesh3 & Mesh,FLatticeExecutionInfo ExecutionInfo=FLatticeExecutionInfo ())
```

[Разбор связанной реализации](symbols-0637.md#sym-636462)

Комментарий исходника

```
For each vertex in Mesh, compute the lattice cell it resides in and its weighting
```

<a id="sym-638827"></a>

## UE::Geometry::FFFDLattice::ComputeTrilinearWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 147 · prototype

```
UE_API FVector3d UE::Geometry::FFFDLattice::ComputeTrilinearWeights(const FVector3d & Pt,FVector3i & GridCoordinates) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636461)

Комментарий исходника

```
Compute cell index and linear interpolation weights for a given point
```

<a id="sym-638828"></a>

## UE::Geometry::FFFDLattice::GetValuePair

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 150 · prototype

```
UE_API void UE::Geometry::FFFDLattice::GetValuePair(int I,int J,int K,FVector3d & A,FVector3d & B,const TArray<FVector3d> & LatticeControlPoints) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636471)

Комментарий исходника

```
Helper for linear interpolation. Returns lattice points at (I,J,K) and (I+1,J,K).
```

<a id="sym-638829"></a>

## UE::Geometry::FFFDLattice::InterpolatedPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 153 · prototype

```
UE_API FVector3d UE::Geometry::FFFDLattice::InterpolatedPosition(const FEmbedding & VertexEmbedding,const TArray<FVector3d> & LatticeControlPoints) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636473)

Комментарий исходника

```
Use the given cell index and weights to compute the interpolated position
```

<a id="sym-638830"></a>

## UE::Geometry::FFFDLattice::InterpolatedPositionCubic

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 154 · prototype

```
UE_API FVector3d UE::Geometry::FFFDLattice::InterpolatedPositionCubic(const FEmbedding & VertexEmbedding,const TArray<FVector3d> & LatticeControlPoints) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636472)

<a id="sym-638831"></a>

## UE::Geometry::FFFDLattice::LinearInterpolationJacobian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 156 · prototype

```
UE_API FMatrix3d UE::Geometry::FFFDLattice::LinearInterpolationJacobian(const FEmbedding & VertexEmbedding,const TArray<FVector3d> & LatticeControlPoints) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636474)

<a id="sym-638832"></a>

## UE::Geometry::FFFDLattice::CubicInterpolationJacobian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 157 · prototype

```
UE_API FMatrix3d UE::Geometry::FFFDLattice::CubicInterpolationJacobian(const FEmbedding & VertexEmbedding,const TArray<FVector3d> & LatticeControlPoints) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636475)

<a id="sym-638833"></a>

## UE::Geometry::FFFDLattice::ClosestLatticePosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 160 · prototype

```
UE_API FVector3d UE::Geometry::FFFDLattice::ClosestLatticePosition(const FVector3i & VirtualControlPointIndex,const TArray<FVector3d> & LatticeControlPoints) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636476)

Комментарий исходника

```
Clamp the given index to [0, Dims] and return the current lattice point position at the clamped index
```

<a id="sym-638834"></a>

## UE::Geometry::FFFDLattice::ExtrapolatedLatticePosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/FFDLattice.h, строка 163 · prototype

```
UE_API FVector3d UE::Geometry::FFFDLattice::ExtrapolatedLatticePosition(const FVector3i & VirtualPointIndex,const TArray<FVector3d> & LatticeControlPoints) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636477)

Комментарий исходника

```
Compute the extrapolated position for a "virtual" lattice control point outside of the actual lattice
```

<a id="sym-638835"></a>

## UE::Geometry::FEdgePath::FEdgePath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 47 · prototype

```
UE::Geometry::FEdgePath::FEdgePath()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638836"></a>

## UE::Geometry::FEdgePath::FEdgePath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 48 · prototype

```
UE::Geometry::FEdgePath::FEdgePath(const FEdgePath &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-638837"></a>

## UE::Geometry::FEdgePath::NumSegments

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 51 · prototype

```
int32 UE::Geometry::FEdgePath::NumSegments() const
```

Комментарий исходника

```
@return number of segments in path
```

<a id="sym-638838"></a>

## UE::Geometry::FEdgePath::MaxSegmentID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 54 · prototype

```
int32 UE::Geometry::FEdgePath::MaxSegmentID() const
```

[Разбор связанной реализации](symbols-0639.md#sym-638874)

Комментарий исходника

```
@return upper bound on the segment ID used in path.  i.e. all segment IDs < MaxSegmentID
```

<a id="sym-638839"></a>

## UE::Geometry::FEdgePath::IsSegment

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 57 · prototype

```
bool UE::Geometry::FEdgePath::IsSegment(int32 SID) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638875)

Комментарий исходника

```
@return true if the specified segment ID corresponds to a valid segment in path
```

<a id="sym-638840"></a>

## UE::Geometry::FEdgePath::GetSegment

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 60 · prototype

```
UE_API FDirectedSegment UE::Geometry::FEdgePath::GetSegment(int32 SID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636480)

Комментарий исходника

```
@return requested segment if it is part of the path, otherwise return invalid segment (with EID = InvalidID)
```

<a id="sym-638841"></a>

## UE::Geometry::FEdgePath::GetHeadSegmentID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 63 · prototype

```
UE_API int32 UE::Geometry::FEdgePath::GetHeadSegmentID() const
```

[Разбор связанной реализации](symbols-0637.md#sym-636478)

Комментарий исходника

```
@return the segment ID of the {first, last} segment in the path, or InvalidID if the path is empty
```

<a id="sym-638842"></a>

## UE::Geometry::FEdgePath::GetTailSegmentID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 64 · prototype

```
UE_API int32 UE::Geometry::FEdgePath::GetTailSegmentID() const
```

[Разбор связанной реализации](symbols-0637.md#sym-636479)

<a id="sym-638843"></a>

## UE::Geometry::FEdgePath::GetPrevSegmentID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 67 · prototype

```
UE_API int32 UE::Geometry::FEdgePath::GetPrevSegmentID(int32 SID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636481)

Комментарий исходника

```
@return segment ID of {previous, next} segment in the path, or InvalidID if if no {previous, next} exists or if SID itself is not in the path
```

<a id="sym-638844"></a>

## UE::Geometry::FEdgePath::GetNextSegmentID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 68 · prototype

```
UE_API int32 UE::Geometry::FEdgePath::GetNextSegmentID(int32 SID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636482)

<a id="sym-638845"></a>

## UE::Geometry::FEdgePath::AppendSegment

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 71 · prototype

```
UE_API int32 UE::Geometry::FEdgePath::AppendSegment(const FDirectedSegment & Segment)
```

[Разбор связанной реализации](symbols-0637.md#sym-636483)

Комментарий исходника

```
@return segment ID of a new segment appended to the tail of the path
```

<a id="sym-638846"></a>

## UE::Geometry::FEdgePath::InsertSegmentBefore

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 74 · prototype

```
UE_API int32 UE::Geometry::FEdgePath::InsertSegmentBefore(const FDirectedSegment & DirectedSegment,int32 SegmentIDToInsertBefore=InvalidID)
```

Комментарий исходника

```
@return segment ID of a new segment inserted before the specified existing segment. If SegmentIDToInsertBefore is InvalidID, then insert at head
```

<a id="sym-638847"></a>

## UE::Geometry::FEdgePath::RemoveSegment

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 77 · prototype

```
UE_API void UE::Geometry::FEdgePath::RemoveSegment(int32 SID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636485)

Комментарий исходника

```
remove specified segment from path. Note SID is added to an internal free list and maybe reused
```

<a id="sym-638848"></a>

## UE::Geometry::FDeformableEdgePath::FDeformableEdgePath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 121 · prototype

```
UE_API UE::Geometry::FDeformableEdgePath::FDeformableEdgePath(const FDynamicMesh3 & SurfaceMeshIn,const TArray<FEdgePath::FDirectedSegment> & OriginalPathAsDirectedSegments)
```

[Разбор связанной реализации](symbols-0637.md#sym-636487)

Комментарий исходника

```
Constructor assumes the directed segments are ordered from tail (at index 0) to head
```

<a id="sym-638849"></a>

## UE::Geometry::FDeformableEdgePath::~FDeformableEdgePath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 123 · prototype

```
UE::Geometry::FDeformableEdgePath::~FDeformableEdgePath()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638850"></a>

## UE::Geometry::FDeformableEdgePath::FDeformableEdgePath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 126 · prototype

```
UE::Geometry::FDeformableEdgePath::FDeformableEdgePath()
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-638851"></a>

## UE::Geometry::FDeformableEdgePath::FDeformableEdgePath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 127 · prototype

```
UE::Geometry::FDeformableEdgePath::FDeformableEdgePath(const FDeformableEdgePath &)
```

Явное объявление · строки 127–127

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-638852"></a>

## UE::Geometry::FDeformableEdgePath::Minimize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 145 · prototype

```
UE_API void UE::Geometry::FDeformableEdgePath::Minimize(FEdgePathDeformationInfo & DeformedPathInfo,const int32 MaxNumIterations=TMathUtilConstants<int32>::MaxReal)
```

Комментарий исходника

```
Minimize the deformable edge path with respect to the total path length.  
This minimization finds a local minimum in path length but may not find the shortest over all distance between to points.
In this sense the operation can be thought of as a path-straightening. 
@param DeformedPathInfo  - on return this info struct is populated
@param MaxNumIterations  - the maximum number of two-edge joints that may be replaced by shorter paths.
```

<a id="sym-638853"></a>

## UE::Geometry::FDeformableEdgePath::GetEdgePath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 150 · prototype

```
const FEdgePath & UE::Geometry::FDeformableEdgePath::GetEdgePath() const
```

[Разбор связанной реализации](symbols-0639.md#sym-638868)

Комментарий исходника

```
@return a const reference to the edge path.
```

<a id="sym-638854"></a>

## UE::Geometry::FDeformableEdgePath::GetPathLength

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 155 · prototype

```
double UE::Geometry::FDeformableEdgePath::GetPathLength() const
```

[Разбор связанной реализации](symbols-0639.md#sym-638869)

Комментарий исходника

```
@return Length of the path.
```

<a id="sym-638855"></a>

## UE::Geometry::FDeformableEdgePath::GetIntrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 160 · prototype

```
const FIntrinsicEdgeFlipMesh & UE::Geometry::FDeformableEdgePath::GetIntrinsicMesh() const
```

[Разбор связанной реализации](symbols-0639.md#sym-638870)

Комментарий исходника

```
@return const reference to the intrinsic mesh on which the EdgePath is defined.
```

<a id="sym-638856"></a>

## UE::Geometry::FDeformableEdgePath::AsSurfacePoints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 177 · prototype

```
UE_API TArray<FSurfacePoint> UE::Geometry::FDeformableEdgePath::AsSurfacePoints(double CoalesceThreshold=0.) const
```

Комментарий исходника

```
@return an array of surface points relative to the SurfaceMesh that define this path.
Note the first and last surfacepoints correspond to the start and end vertex, but all 
other surface points may be either edge crossings or vertex points.

@param CoalesceThreshold - In barycentric units [0,1], edge-crossings within this threshold are snapped to the nearest vertex
                           and any resulting repitition of vertex surface points are replaced with a single vertex surface point.
                           Due to numerical precision issues, a path that 'should' intersect a surface mesh vertex may appear
                           as a sequence of vertex adjacent edge-crossings very close to the vertex.. the threshold is applied in
                           a post-process coalesce those crossings into a single vertex crossing.
```

<a id="sym-638857"></a>

## UE::Geometry::FDeformableEdgePath::DeformJoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 195 · prototype

```
UE_API void UE::Geometry::FDeformableEdgePath::DeformJoint(FPathJoint & PathJoint)
```

Комментарий исходника

```
Replace the specified two connected edge segments (FPathJoint) in the main path with a new sub-path 
that connects the same end points. This new path is formed by flipping the adjacent edges to the 
left (or right) of the joint vertex and may have one, two, or more segments
```

<a id="sym-638858"></a>

## UE::Geometry::FDeformableEdgePath::DeformJoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 207 · prototype

```
UE_API bool UE::Geometry::FDeformableEdgePath::DeformJoint(const int32 IncomingEID,const int32 OutgoingEID,int32 JointVID,TArray<FEdgePath::FDirectedSegment> & DeformedPath,const bool bClockwise)
```

[Разбор связанной реализации](symbols-0637.md#sym-636490)

Комментарий исходника

```
Edge flip the adjacent edges to the JointVID and collect the DeformedPath that can be used to replace the local incoming and outgoing edge path
@param IncomingEID  - ID of incoming edge of joint
@param OutgoingEID  - ID of outgoing edge of joint
@param JointVID     - ID of Vertex where incoming and outgoing edges meet

@param DeformedPath - On return, holds directed segments that can be used to replace the joint
@param bClockwise   - When true, the deformation and new path are on the "left" of the original path, otherwise on the "right"
                      where the path is locally viewed as traveling from bottom to top
```

<a id="sym-638859"></a>

## UE::Geometry::FDeformableEdgePath::SegmentHeadVID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 213 · prototype

```
int32 UE::Geometry::FDeformableEdgePath::SegmentHeadVID(int32 SID) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638871)

Комментарий исходника

```
@return the ID of the vertex at the "head" of the specified segment
```

<a id="sym-638860"></a>

## UE::Geometry::FDeformableEdgePath::SegmentTailVID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 218 · prototype

```
int32 UE::Geometry::FDeformableEdgePath::SegmentTailVID(int32 SID) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638872)

Комментарий исходника

```
@return the ID of the vertex at the "tail" of the specified segment
```

<a id="sym-638861"></a>

## UE::Geometry::FDeformableEdgePath::IsJointFlexible

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 223 · prototype

```
UE_API bool UE::Geometry::FDeformableEdgePath::IsJointFlexible(const FPathJoint & PathJoint) const
```

Комментарий исходника

```
@return true if no part of the global path lies in the wedge (partial one-ring) on PathJoint.Interior side
```

<a id="sym-638862"></a>

## UE::Geometry::FDeformableEdgePath::UpdateJointAndQueue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 229 · prototype

```
UE_API void UE::Geometry::FDeformableEdgePath::UpdateJointAndQueue(int32 OutgoingSegmentID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636494)

Комментарий исходника

```
Compute data associated with the joint formed by the specified segment (outgoing), and the preceding segment (incoming) in the path.
Also update the JointAngleQueue that tracks straightness of each joint.
```

<a id="sym-638863"></a>

## UE::Geometry::FDeformableEdgePath::RemoveSegment

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 236 · prototype

```
UE_API void UE::Geometry::FDeformableEdgePath::RemoveSegment(int32 SID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636495)

Комментарий исходника

```
remove specified segment from the linked-list path
and clean up joint-related data for the joint that ends with this segment.
note: the joint data (e.g. joint angle queue) for the joint that started with this segment will be dirty.
```

<a id="sym-638864"></a>

## UE::Geometry::FDeformableEdgePath::ReplaceJointWithPath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 241 · prototype

```
UE_API void UE::Geometry::FDeformableEdgePath::ReplaceJointWithPath(const FPathJoint PathJoint,const TArray<FEdgePath::FDirectedSegment> & PathAsDirectedEdges)
```

Комментарий исходника

```
Splice in a path to replace the joint and update the joint angle queue.
```

<a id="sym-638865"></a>

## UE::Geometry::FDeformableEdgePath::OuterArcFlipEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 253 · prototype

```
UE_API bool UE::Geometry::FDeformableEdgePath::OuterArcFlipEdges(int32 StartEID,int32 EndEID,int32 CenterVID,bool bClockwise=false)
```

[Разбор связанной реализации](symbols-0637.md#sym-636497)

Комментарий исходника

```
Traveling either CCW or CW around vertex CenterVID, from edge StartEID to edge EndEID, flip edges adjacent to CVID.
return true on success, and false if one of the edges was a boundary edge.  

It is assumed the specified edges do in fact have vertex CVID in common, but this is not checked.

Note: in the false case, some of the edges may have been flipped before encountering the boundary edge
      - no attempt is made to restore the mesh.
```

<a id="sym-638866"></a>

## UE::Geometry::FDeformableEdgePath::ComputeWedgeAngles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 261 · prototype

```
UE_API void UE::Geometry::FDeformableEdgePath::ComputeWedgeAngles(int32 IncomingEID,int32 OutgoingEID,int32 CenterVID,double & LeftSideAngle,double & RightSideAngle) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636498)

Комментарий исходника

```
Compute the two angles formed at the vertex CenterVID by the two wedges formed by splitting the local one-ring by local path
specified as incoming and outgoing edges.

It is assumed the specified edges do in fact have vertex CVID in common, but this is not checked.
```

<a id="sym-638867"></a>

## UE::Geometry::SumPathLength

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 282 · prototype

```
double UE::Geometry::SumPathLength(const FDeformableEdgePath & DeformableEdgePath)
```

[Разбор связанной реализации](symbols-0637.md#sym-636501)

Комментарий исходника

```
@return the length of the path, computed by suming the path segment lengths.  Primarily for testing
as the result should match FDeformableEdgePath::GetPathLength()
```

<a id="sym-638868"></a>

## UE::Geometry::FDeformableEdgePath::GetEdgePath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 285 · function

```
const FEdgePath & UE::Geometry::FDeformableEdgePath::GetEdgePath() const
```

Границы Ctags · строки 285–288

```
287 Возвращает EdgePath
```

<a id="sym-638869"></a>

## UE::Geometry::FDeformableEdgePath::GetPathLength

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 290 · function

```
double UE::Geometry::FDeformableEdgePath::GetPathLength() const
```

AST · строки 290–293

```
292 Возвращает PathLength
```

<a id="sym-638870"></a>

## UE::Geometry::FDeformableEdgePath::GetIntrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 295 · function

```
const FIntrinsicEdgeFlipMesh & UE::Geometry::FDeformableEdgePath::GetIntrinsicMesh() const
```

Границы Ctags · строки 295–298

```
297 Возвращает EdgeFlipMesh
```

<a id="sym-638871"></a>

## UE::Geometry::FDeformableEdgePath::SegmentHeadVID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 300 · function

```
int32 UE::Geometry::FDeformableEdgePath::SegmentHeadVID(int32 SID) const
```

AST · строки 300–305

```
302 Объявляет — const auto Directed = EdgePath.GetSegment(SID);
303 Объявляет — const FIndex2i EdgeV = EdgeFlipMesh.GetEdgeV(Directed.EID);
304 Возвращает EdgeV[Directed.HeadIndex]
```

<a id="sym-638872"></a>

## UE::Geometry::FDeformableEdgePath::SegmentTailVID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 306 · function

```
int32 UE::Geometry::FDeformableEdgePath::SegmentTailVID(int32 SID) const
```

AST · строки 306–311

```
308 Объявляет — const auto Directed = EdgePath.GetSegment(SID);
309 Объявляет — const FIndex2i EdgeV = EdgeFlipMesh.GetEdgeV(Directed.EID);
310 Возвращает EdgeV[1 - Directed.HeadIndex]
```

<a id="sym-638873"></a>

## UE::Geometry::FEdgePath::NumSegments

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 314 · function

```
int UE::Geometry::FEdgePath::NumSegments() const
```

Возвращает результат PathLinkList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает PathLinkList.Num()
```

<a id="sym-638874"></a>

## UE::Geometry::FEdgePath::MaxSegmentID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 319 · function

```
int32 UE::Geometry::FEdgePath::MaxSegmentID() const
```

Возвращает результат DirectedSegmentRefCounts.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает DirectedSegmentRefCounts.GetMaxIndex()
```

<a id="sym-638875"></a>

## UE::Geometry::FEdgePath::IsSegment

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GeodesicPath.h, строка 324 · function

```
bool UE::Geometry::FEdgePath::IsSegment(int32 SID) const
```

Возвращает результат DirectedSegmentRefCounts.IsValid с аргументами SID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает DirectedSegmentRefCounts.IsValid(SID)
```

<a id="sym-638876"></a>

## UE::Geometry::FGroupEdgeInserter::FOptionalOutputParams::FOptionalOutputParams

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupEdgeInserter.h, строка 82 · function

```
UE::Geometry::FGroupEdgeInserter::FOptionalOutputParams::FOptionalOutputParams()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-638877"></a>

## UE::Geometry::FGroupEdgeInserter::InsertEdgeLoops

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupEdgeInserter.h, строка 102 · prototype

```
UE_API bool UE::Geometry::FGroupEdgeInserter::InsertEdgeLoops(const FEdgeLoopInsertionParams & Params,FOptionalOutputParams OptionalOut=FOptionalOutputParams (),FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636516)

<a id="sym-638878"></a>

## UE::Geometry::FGroupEdgeInserter::InsertGroupEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupEdgeInserter.h, строка 160 · prototype

```
UE_API bool UE::Geometry::FGroupEdgeInserter::InsertGroupEdge(FGroupEdgeInsertionParams & Params,FOptionalOutputParams OptionalOut=FOptionalOutputParams (),FProgressCancel * Progress=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-638879"></a>

## UE::Geometry::FVertexPositionCache::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 30 · function

```
void UE::Geometry::FVertexPositionCache::Reset()
```

AST · строки 30–34

```
32 Вызывает Vertices.Reset()
33 Вызывает Positions.Reset()
```

<a id="sym-638880"></a>

## UE::Geometry::FVertexPositionCache::AddVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 37 · function

```
void UE::Geometry::FVertexPositionCache::AddVertex(const FDynamicMesh3 * Mesh,int VertexID)
```

AST · строки 37–41

```
39 Вызывает Vertices.Add(VertexID)
40 Вызывает Positions.Add(Mesh->GetVertex(VertexID))
```

<a id="sym-638881"></a>

## UE::Geometry::FVertexPositionCache::SetPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 44 · function

```
void UE::Geometry::FVertexPositionCache::SetPositions(FDynamicMesh3 * Mesh) const
```

AST · строки 44–51

```
46 Объявляет — const int Num = Vertices.Num();
47 Цикл — for (int k = 0; k < Num; ++k)
49   Вызывает Mesh->SetVertex(Vertices[k], Positions[k])
```

<a id="sym-638882"></a>

## UE::Geometry::FGroupTopologyDeformer::~FGroupTopologyDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 74 · prototype

```
UE::Geometry::FGroupTopologyDeformer::~FGroupTopologyDeformer()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638883"></a>

## UE::Geometry::FGroupTopologyDeformer::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 77 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::Initialize(const FDynamicMesh3 * Mesh,const FGroupTopology * Topology)
```

[Разбор связанной реализации](symbols-0637.md#sym-636540)

Комментарий исходника

```
Set the Mesh and Topology to use for the deformation
```

<a id="sym-638884"></a>

## UE::Geometry::FGroupTopologyDeformer::GetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 79 · function

```
const FDynamicMesh3 * UE::Geometry::FGroupTopologyDeformer::GetMesh() const
```

AST · строки 79–79

```
79 Возвращает Mesh
```

<a id="sym-638885"></a>

## UE::Geometry::FGroupTopologyDeformer::GetTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 80 · function

```
const FGroupTopology * UE::Geometry::FGroupTopologyDeformer::GetTopology() const
```

AST · строки 80–80

```
80 Возвращает Topology
```

<a id="sym-638886"></a>

## UE::Geometry::FGroupTopologyDeformer::SetActiveHandleFaces

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 89 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::SetActiveHandleFaces(const TArray<int> & FaceGroupIDs)
```

[Разбор связанной реализации](symbols-0637.md#sym-636542)

Комментарий исходника

```
Set the active handle to the given Faces
```

<a id="sym-638887"></a>

## UE::Geometry::FGroupTopologyDeformer::SetActiveHandleCorners

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 94 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::SetActiveHandleCorners(const TArray<int> & TopologyCornerIDs)
```

[Разбор связанной реализации](symbols-0637.md#sym-636544)

Комментарий исходника

```
Set the active handle to the given Corners
```

<a id="sym-638888"></a>

## UE::Geometry::FGroupTopologyDeformer::SetActiveHandleEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 99 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::SetActiveHandleEdges(const TArray<int> & TopologyEdgeIDs)
```

[Разбор связанной реализации](symbols-0637.md#sym-636543)

Комментарий исходника

```
Set the active handle to the given Edges
```

<a id="sym-638889"></a>

## UE::Geometry::FGroupTopologyDeformer::SetActiveHandleFromSelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 105 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::SetActiveHandleFromSelection(const FGeometrySelection & Selection)
```

[Разбор связанной реализации](symbols-0637.md#sym-636545)

Комментарий исходника

```
Set the active handle from GeometrySelection
```

<a id="sym-638890"></a>

## UE::Geometry::FGroupTopologyDeformer::SetActiveHandle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 111 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::SetActiveHandle(const TArray<int> & FaceGroupIDs,const TArray<int> & TopologyEdgeIDs,const TArray<int> & TopologyCornerIDs)
```

[Разбор связанной реализации](symbols-0637.md#sym-636546)

Комментарий исходника

```
Set the active handle to the given Faces, Edges, Corners
```

<a id="sym-638891"></a>

## UE::Geometry::FGroupTopologyDeformer::UpdateSolution

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 121 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::UpdateSolution(FDynamicMesh3 * TargetMesh,const TFunction<FVector3d (FDynamicMesh3 * Mesh,int)> & HandleVertexDeformFunc)
```

[Разбор связанной реализации](symbols-0637.md#sym-636552)

Комментарий исходника

```
Update TargetMesh by first calling HandleVertexDeformFunc() to get new
handle vertex positions, then solving for new ROI vertex positions.
```

<a id="sym-638892"></a>

## UE::Geometry::FGroupTopologyDeformer::ClearSolution

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 126 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::ClearSolution(FDynamicMesh3 * TargetMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636551)

Комментарий исходника

```
Restore the Handle and ROI vertex positions to their initial state
```

<a id="sym-638893"></a>

## UE::Geometry::FGroupTopologyDeformer::GetHandleVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 131 · function

```
const TSet<int> & UE::Geometry::FGroupTopologyDeformer::GetHandleVertices() const
```

Границы Ctags · строки 131–131

```
131 Возвращает HandleVertices
```

<a id="sym-638894"></a>

## UE::Geometry::FGroupTopologyDeformer::GetModifiedVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 133 · function

```
const TSet<int> & UE::Geometry::FGroupTopologyDeformer::GetModifiedVertices() const
```

Границы Ctags · строки 133–133

```
133 Возвращает ModifiedVertices
```

<a id="sym-638895"></a>

## UE::Geometry::FGroupTopologyDeformer::GetModifiedOverlayNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 135 · function

```
const TSet<int> & UE::Geometry::FGroupTopologyDeformer::GetModifiedOverlayNormals() const
```

Границы Ctags · строки 135–135

```
135 Возвращает ModifiedOverlayNormals
```

<a id="sym-638896"></a>

## UE::Geometry::FGroupTopologyDeformer::EnumerateROIEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 138 · function

```
void UE::Geometry::FGroupTopologyDeformer::EnumerateROIEdges(TFunctionRef<void (const FEdgeSpan & EdgeSpan)> EdgeSpanFunc) const
```

AST · строки 138–144

```
140 Перебор — for (const FROIEdge& Edge : ROIEdges)
142   Вызывает EdgeSpanFunc(Edge.Span)
```

<a id="sym-638897"></a>

## UE::Geometry::FGroupTopologyDeformer::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 152 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::Reset()
```

[Разбор связанной реализации](symbols-0637.md#sym-636541)

Комментарий исходника

```
reset all internal data structures, eg when changing handle
```

<a id="sym-638898"></a>

## UE::Geometry::FGroupTopologyDeformer::CalculateROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 158 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::CalculateROI(const TArray<int> & HandleGroups,const TArray<int> & ROIGroups)
```

[Разбор связанной реализации](symbols-0637.md#sym-636548)

Комментарий исходника

```
Populate the internal ROI data structures based on the given HandleGroups and ROIGroups.
HandleGroups will be empty if the Handle is a set of Vertices or Edges.
```

<a id="sym-638899"></a>

## UE::Geometry::FGroupTopologyDeformer::SaveInitialPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 163 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::SaveInitialPositions()
```

[Разбор связанной реализации](symbols-0637.md#sym-636547)

Комментарий исходника

```
Save the positions of all vertices that will be modified
```

<a id="sym-638900"></a>

## UE::Geometry::FGroupTopologyDeformer::ComputeEncoding

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 168 · prototype

```
UE_API void UE::Geometry::FGroupTopologyDeformer::ComputeEncoding()
```

[Разбор связанной реализации](symbols-0637.md#sym-636550)

Комментарий исходника

```
Precompute the representation of the ROI vertices at the initial positions.
```

<a id="sym-638901"></a>

## UE::Geometry::FGroupTopologyDeformer::FEdgeVertexEncoding::FEdgeVertexEncoding

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/GroupTopologyDeformer.h, строка 207 · function

```
UE::Geometry::FGroupTopologyDeformer::FEdgeVertexEncoding::FEdgeVertexEncoding()
```

AST · строки 207–207

```
207 Записывает в T значение 0
207 Записывает в Delta значение FVector3d::Zero()
```

<a id="sym-638902"></a>

## UE::Geometry::HoleFillUtil::FillOverlayElements

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/HoleFillUtil.h, строка 32 · function

```
void UE::Geometry::HoleFillUtil::FillOverlayElements(const FDynamicMesh3 & Mesh,OverlayType * Overlay,EdgeEnumerateFn PerEdgeIDFn,TConstArrayView<int32> NewTriangles,int32 NewVertex=IndexConstants::InvalidID)
```

AST · строки 32–97

```
34 Объявляет — TMap<int32, int32> VIDToElementID;
35 Объявляет — bool bHasNewVertex = NewVertex != IndexConstants::InvalidID;
38 Вызывает PerEdgeIDFn([&Mesh, &Overlay, bHasNewVertex, &VIDToElementID](int32 EdgeID) { FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EdgeID); int32 SourceTID = Overlay->IsSetTriangle(Edge.Tri.A) ? Edge.Tri.A : ((Mesh.IsTriangle(Edge.Tri.B) && Overlay->IsSetTriangle(Edge.Tri.B)) ? Edge.Tri.B : IndexConstants::InvalidID); if (SourceTID != IndexConstants::InvalidID) { FIndex3i SetTri = Mesh.GetTriangle(SourceTID); FIndex3i SetElTri = Overlay->GetTriangle(SourceTID); for (int32 SubIdx = 0; SubIdx < 2; ++SubIdx) { int32 SourceElementID = SetElTri[SetTri.IndexOf(Edge.Vert[SubIdx])]; VIDToElementID.Add(Edge.Vert[SubIdx], SourceElementID); } } })
53 Объявляет — typename OverlayType::VectorType AvgValue(0);
54 Если (bHasNewVertex && !VIDToElementID.IsEmpty())
56   Перебор — for (TPair<int32, int32> VIDElemIDPair : VIDToElementID)
58     Обновляет AvgValue операцией += с Overlay->GetElement(VIDElemIDPair.Value)
60   Обновляет AvgValue операцией /= с (float)VIDToElementID.Num()
62 Перебор — for (int32 NewTID : NewTriangles)
64   Объявляет — FIndex3i NewTri = Mesh.GetTriangle(NewTID);
65   Объявляет — FIndex3i NewElTri;
66   Объявляет — bool bAllFound = true;
67   Объявляет — int32 AddElementSubIdx = IndexConstants::InvalidID;
68   Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
70     Объявляет — int32 VID = NewTri[SubIdx];
71     Если (int32* FoundElementID = VIDToElementID.Find(VID))
73       Записывает в NewElTri[SubIdx] значение *FoundElementID
75     Иначе
75       Если (VID == NewVertex)
78         Записывает в AddElementSubIdx значение SubIdx
80       Иначе
82         Записывает в bAllFound значение false
83         Выходит из ближайшего цикла или switch — break;
86   Если (bAllFound)
88     Если (AddElementSubIdx != IndexConstants::InvalidID)
90       Объявляет — int32 NewElementID = Overlay->AppendElement(AvgValue);
91       Вызывает VIDToElementID.Add(NewTri[AddElementSubIdx], NewElementID)
92       Записывает в NewElTri[AddElementSubIdx] значение NewElementID
94     Вызывает Overlay->SetTriangle(NewTID, NewElTri)
```

<a id="sym-638903"></a>

## UE::Geometry::HoleFillUtil::FillOverlayElements::__anon881dcce60102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/HoleFillUtil.h, строка 39 · function

```
UE::Geometry::HoleFillUtil::FillOverlayElements::__anon881dcce60102(int32 EdgeID)
```

Лямбда AST · строки 39–52

```
38 Захват лямбды — [&Mesh, &Overlay, bHasNewVertex, &VIDToElementID]
40 Объявляет — FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EdgeID);
41 Объявляет — int32 SourceTID = Overlay->IsSetTriangle(Edge.Tri.A) ? Edge.Tri.A : ((Mesh.IsTriangle(Edge.Tri.B) && Overlay->IsSetTriangle(Edge.Tri.B)) ? Edge.Tri.B : IndexConstants::InvalidID);
42 Если (SourceTID != IndexConstants::InvalidID)
44   Объявляет — FIndex3i SetTri = Mesh.GetTriangle(SourceTID);
45   Объявляет — FIndex3i SetElTri = Overlay->GetTriangle(SourceTID);
46   Цикл — for (int32 SubIdx = 0; SubIdx < 2; ++SubIdx)
48     Объявляет — int32 SourceElementID = SetElTri[SetTri.IndexOf(Edge.Vert[SubIdx])];
49     Вызывает VIDToElementID.Add(Edge.Vert[SubIdx], SourceElementID)
```

<a id="sym-638904"></a>

## UE::Geometry::HoleFillUtil::FillColorOverlay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/HoleFillUtil.h, строка 109 · function

```
void UE::Geometry::HoleFillUtil::FillColorOverlay(FDynamicMesh3 & Mesh,TConstArrayView<int32> HoleEdges,TConstArrayView<int32> NewTriangles,int32 NewVertex=IndexConstants::InvalidID)
```

AST · строки 109–126

```
111 Если (Mesh.HasAttributes() && Mesh.Attributes()->HasPrimaryColors())
113   Вызывает FillOverlayElements<FDynamicMeshColorOverlay>(Mesh, Mesh.Attributes()->PrimaryColors(), [&Mesh, HoleEdges](TFunctionRef<void(int32)> ProcessEID) { for (int32 EID : HoleEdges) { if (Mesh.IsEdge(EID)) { ProcessEID(EID); } } }, NewTriangles, NewVertex)
```

<a id="sym-638905"></a>

## UE::Geometry::HoleFillUtil::FillColorOverlay::__anon881dcce60202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/HoleFillUtil.h, строка 115 · function

```
UE::Geometry::HoleFillUtil::FillColorOverlay::__anon881dcce60202(TFunctionRef<void(int32)> ProcessEID)
```

Лямбда AST · строки 115–123

```
114 Захват лямбды — [&Mesh, HoleEdges]
116 Перебор — for (int32 EID : HoleEdges)
118   Если (Mesh.IsEdge(EID))
120     Вызывает ProcessEID(EID)
```

<a id="sym-638906"></a>

## UE::Geometry::HoleFillUtil::FillColorOverlay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/HoleFillUtil.h, строка 138 · function

```
void UE::Geometry::HoleFillUtil::FillColorOverlay(FDynamicMesh3 & Mesh,const TArray<TArray<int32>> & HoleVertexLoops,TConstArrayView<int32> NewTriangles,int32 NewVertex=IndexConstants::InvalidID)
```

AST · строки 138–159

```
140 Если (Mesh.HasAttributes() && Mesh.Attributes()->HasPrimaryColors())
142   Вызывает FillOverlayElements<FDynamicMeshColorOverlay>(Mesh, Mesh.Attributes()->PrimaryColors(), [&Mesh, &HoleVertexLoops](TFunctionRef<void(int32)> ProcessEID) { for (const TArray<int32>& Loop : HoleVertexLoops) { for (int32 Idx = 0, PrevIdx = Loop.Num() - 1; Idx < Loop.Num(); PrevIdx = Idx++) { int32 EID = Mesh.FindEdge(Loop[Idx], Loop[PrevIdx]); if (EID != IndexConstants::InvalidID) { ProcessEID(EID); } } } }, NewTriangles, NewVertex )
```

<a id="sym-638907"></a>

## UE::Geometry::HoleFillUtil::FillColorOverlay::__anon881dcce60302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/HoleFillUtil.h, строка 144 · function

```
UE::Geometry::HoleFillUtil::FillColorOverlay::__anon881dcce60302(TFunctionRef<void(int32)> ProcessEID)
```

Лямбда AST · строки 144–156

```
143 Захват лямбды — [&Mesh, &HoleVertexLoops]
145 Перебор — for (const TArray<int32>& Loop : HoleVertexLoops)
147   Цикл — for (int32 Idx = 0, PrevIdx = Loop.Num() - 1; Idx < Loop.Num(); PrevIdx = Idx++)
149     Объявляет — int32 EID = Mesh.FindEdge(Loop[Idx], Loop[PrevIdx]);
150     Если (EID != IndexConstants::InvalidID)
152       Вызывает ProcessEID(EID)
```

<a id="sym-638908"></a>

## UE::Geometry::IHoleFiller::~IHoleFiller

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/HoleFiller.h, строка 18 · prototype

```
UE::Geometry::IHoleFiller::~IHoleFiller()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-638909"></a>

## UE::Geometry::IHoleFiller::Fill

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/HoleFiller.h, строка 20 · prototype

```
bool UE::Geometry::IHoleFiller::Fill(int32 GroupID=-1)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-638910"></a>

## UE::Geometry::FInsetMeshRegion::FInsetMeshRegion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/InsetMeshRegion.h, строка 113 · prototype

```
UE_API UE::Geometry::FInsetMeshRegion::FInsetMeshRegion(FDynamicMesh3 * mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636554)

<a id="sym-638911"></a>

## UE::Geometry::FInsetMeshRegion::~FInsetMeshRegion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/InsetMeshRegion.h, строка 115 · prototype

```
UE_API UE::Geometry::FInsetMeshRegion::~FInsetMeshRegion()
```

[Разбор связанной реализации](symbols-0637.md#sym-636555)

<a id="sym-638912"></a>

## UE::Geometry::FInsetMeshRegion::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/InsetMeshRegion.h, строка 121 · function

```
EOperationValidationResult UE::Geometry::FInsetMeshRegion::Validate()
```

AST · строки 121–128

```
127 Возвращает EOperationValidationResult::Ok
```

<a id="sym-638913"></a>

## UE::Geometry::FInsetMeshRegion::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/InsetMeshRegion.h, строка 135 · prototype

```
UE_API bool UE::Geometry::FInsetMeshRegion::Apply()
```

[Разбор связанной реализации](symbols-0637.md#sym-636556)

Комментарий исходника

```
Apply the Inset operation to the input mesh.
@return true if the algorithm succeeds
```

<a id="sym-638914"></a>

## UE::Geometry::FInsetMeshRegion::ApplyInset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/InsetMeshRegion.h, строка 140 · prototype

```
UE_API bool UE::Geometry::FInsetMeshRegion::ApplyInset(FInsetInfo & Region,FMeshNormals * UseNormals=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636557)

<a id="sym-638915"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint::FSurfacePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 34 · prototype

```
UE_API UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint::FSurfacePoint()
```

[Разбор связанной реализации](symbols-0637.md#sym-636559)

Комментарий исходника

```
constructors respect the correct position type
```

<a id="sym-638916"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint::FSurfacePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 35 · prototype

```
UE_API UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint::FSurfacePoint(const int32 VID)
```

Реализация для этой записи пока не установлена.

<a id="sym-638917"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint::FSurfacePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 36 · prototype

```
UE_API UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint::FSurfacePoint(const int32 EdgeID,const double Alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-638918"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint::FSurfacePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 37 · prototype

```
UE_API UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint::FSurfacePoint(const int32 TriID,const FVector3d & BaryCentrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-638919"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint::FSurfacePositionUnion::FSurfacePositionUnion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 55 · function

```
UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint::FSurfacePositionUnion::FSurfacePositionUnion()
```

Выполняет присваивание VertexPosition.VID из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в VertexPosition.VID значение -1
```

<a id="sym-638920"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::AsR3Position

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 74 · prototype

```
FVector3d UE::Geometry::IntrinsicCorrespondenceUtils::AsR3Position(const FSurfacePoint & SurfacePoint,const FDynamicMesh3 & Mesh,bool & bValidPoint)
```

Комментарий исходника

```
@return the R3 position of this surface point as applied to the input Mesh
on return bValidPoint will be false if the edge / vertex / triangle ID referenced by this surface
point is not an element of the mesh in question

@param SurfacePoint - Position defined relative to the Mesh
@param Mesh         - Dynamic mesh that defines a surface
@param bValidPoint  - will be false if the vert, edge or tri that defines the surface point is not a member of Mesh
```

<a id="sym-638921"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::IsVertexPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 79 · function

```
bool UE::Geometry::IntrinsicCorrespondenceUtils::IsVertexPoint(const FSurfacePoint & SurfacePoint)
```

Результат определяет оператор == для левого операнда SurfacePoint.PositionType и правого операнда FSurfacePoint::EPositionType::Vertex.

AST · строки 79–82

```
81 Возвращает SurfacePoint.PositionType == FSurfacePoint::EPositionType::Vertex
```

<a id="sym-638922"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::IsEdgePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 86 · function

```
bool UE::Geometry::IntrinsicCorrespondenceUtils::IsEdgePoint(const FSurfacePoint & SurfacePoint)
```

Результат определяет оператор == для левого операнда SurfacePoint.PositionType и правого операнда FSurfacePoint::EPositionType::Edge.

AST · строки 86–89

```
88 Возвращает SurfacePoint.PositionType == FSurfacePoint::EPositionType::Edge
```

<a id="sym-638923"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::IsFacePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 93 · function

```
bool UE::Geometry::IntrinsicCorrespondenceUtils::IsFacePoint(const FSurfacePoint & SurfacePoint)
```

Результат определяет оператор == для левого операнда SurfacePoint.PositionType и правого операнда FSurfacePoint::EPositionType::Triangle.

AST · строки 93–96

```
95 Возвращает SurfacePoint.PositionType == FSurfacePoint::EPositionType::Triangle
```

<a id="sym-638924"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FMeshConnection::FMeshConnection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 101 · function

```
UE::Geometry::IntrinsicCorrespondenceUtils::FMeshConnection::FMeshConnection()
```

AST · строки 101–101

```
101 Инициализирует — : SurfaceMesh(nullptr)
101 Пустое тело функции.
```

<a id="sym-638925"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FMeshConnection::FMeshConnection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 103 · prototype

```
UE_API UE::Geometry::IntrinsicCorrespondenceUtils::FMeshConnection::FMeshConnection(const FDynamicMesh3 & SurfMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636564)

<a id="sym-638926"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FMeshConnection::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 106 · prototype

```
UE_API void UE::Geometry::IntrinsicCorrespondenceUtils::FMeshConnection::Reset(const FDynamicMesh3 & SurfMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636566)

Комментарий исходника

```
Reset the connection to the given (not owned) surface mesh
```

<a id="sym-638927"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FMeshConnection::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 109 · prototype

```
UE_API void UE::Geometry::IntrinsicCorrespondenceUtils::FMeshConnection::Reset(TUniquePtr<FDynamicMesh3> & SurfMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636565)

Комментарий исходника

```
Reset the connection to used a internally owned surface mesh
```

<a id="sym-638928"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::FNormalCoordinates

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 129 · function

```
UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::FNormalCoordinates()
```

AST · строки 129–129

```
129 Инициализирует — : MyBase()
129 Пустое тело функции.
```

<a id="sym-638929"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::FNormalCoordinates

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 131 · prototype

```
UE_API UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::FNormalCoordinates(const FDynamicMesh3 & SurfMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636567)

<a id="sym-638930"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 134 · prototype

```
UE_API void UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::Reset(const FDynamicMesh3 & SurfMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636569)

Комментарий исходника

```
Reset the connection to the given (not owned) surface mesh
```

<a id="sym-638931"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 137 · prototype

```
UE_API void UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::Reset(TUniquePtr<FDynamicMesh3> & SurfMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636568)

Комментарий исходника

```
Reset the connection to used an internally owned surface mesh
```

<a id="sym-638932"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumEdgeCrossing

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 152 · prototype

```
int32 UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumEdgeCrossing(const int32 IntrinsicEID) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638942)

Комментарий исходника

```
@return the number of surface edges that cross this intrinsic edge.  
Note: it is the responsibility of the caller to ensure IntrinsicEID is a valid edge on the intrinsic mesh.
```

<a id="sym-638933"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::IsSurfaceEdgeSegment

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 160 · prototype

```
bool UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::IsSurfaceEdgeSegment(const int32 IntrinsicEID) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638943)

Комментарий исходника

```
@return true if the specified intrinsic edge ( indicated by IntrinsicEID) is a segment of a surface edge.  
Note: By construction the initial intrinsic edges will have the same ID as the corresponding surface mesh edges, but edge splits 
will disrupt this.
Also note: it is the responsibility of the caller to ensure IntrinsicEID is a valid edge on the intrinsic mesh.
```

<a id="sym-638934"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumCornerEmanatingRefEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 167 · prototype

```
int32 UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumCornerEmanatingRefEdges(const FIndex3i & IntrinsicTriEIDs,const int32 TriCornerIndex) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638944)

Комментарий исходника

```
@return number of surface edges within the specified intrinsic triangle that are adjacent to the specified triangle corner.
This excludes any surface edges that are along the intrinsic triangle boundary edges.
note it is assumed that IntrinsicTriEIDs are edge ID of an intrinsic triangle, but no checking is done.
```

<a id="sym-638935"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumCornerCrossingRefEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 173 · prototype

```
int32 UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumCornerCrossingRefEdges(const FIndex3i & IntrinsicTriEIDs,const int32 TriCornerIndex) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638945)

Комментарий исходника

```
@return number of surface edges that cross corner the specified corner of the intrinsic triangle defined by the given edges.
note, it is assumed that IntrinsicTriEIDs are edge ID of an intrinsic triangle, but no checking is done.
```

<a id="sym-638936"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::OnFlipEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 180 · prototype

```
UE_API bool UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::OnFlipEdge(const int32 T0ID,const FIndex3i & BeforeT0EIDs,const int32 T0OppVID,const int32 T1ID,const FIndex3i & BeforeT1EIDs,const int32 T1OppVID,const int32 FlippedEID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636572)

Комментарий исходника

```
Update the NormalCoords and RoundaboutOrder after an intrinsic mesh edge flip. TriAEID, and TriBEID are the
triangle edges of the two affected triangles prior (!) to flipping the specified edge.
@return false if something failed
```

<a id="sym-638937"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::GetNthEdgeID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 187 · prototype

```
UE_API int32 UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::GetNthEdgeID(const int32 VID,const int32 N) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636575)

Комментарий исходника

```
@return the edgeID of the N-th out-going edge in the SurfaceMesh (counting CCW from the reference edge for this vertex).
```

<a id="sym-638938"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::GetEdgeOrder

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 193 · prototype

```
UE_API int32 UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::GetEdgeOrder(const int32 VID,const int32 SurfaceEID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636577)

Комментарий исходника

```
@return the Order of the edge EID about VID (counting CCW from the surface reference edge for this vertex).
Note: this assumes that edge EID is adjacent to vertex VID - otherwise -1 is returned.
```

<a id="sym-638939"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::RebuildNormalCoordinates

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 203 · prototype

```
UE_API void UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::RebuildNormalCoordinates(const FDynamicMesh3 & SurfMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636570)

Комментарий исходника

```
rebuild the normal coordinate data in this connection. Assumes the base connection data is consistent with this surface mesh
```

<a id="sym-638940"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FSignpost::FSignpost

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 215 · prototype

```
UE_API UE::Geometry::IntrinsicCorrespondenceUtils::FSignpost::FSignpost(const FDynamicMesh3 & SurfaceMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636578)

<a id="sym-638941"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FSignpost::OnFlipEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 226 · prototype

```
UE_API void UE::Geometry::IntrinsicCorrespondenceUtils::FSignpost::OnFlipEdge(const int32 EID,const FIndex2i AdjTris,const FIndex2i OpposingVerts,const FIndex2i PreFlipIndexOf,const double Opp0NewInternalAngle,const double Opp1NewInternalAngle)
```

Комментарий исходника

```
Update the signpost after an edge flip.  This requires information about the both the pre and post flip state.
@param EID                  - edge that was flipped
@param AdjTris              - IDs of the tris adjacent to flipped edge 
@param OpposingVerts        - verts opposite the edge, pre-flip.  i.e. EdgeFlipInfo.OpposingVerts
@param PreFlipIndexOf       - edge index in the EID in the pre-fliped tris. i.e. {GetTriEdges(Tris[0]).IndexOf(EID), GetTriEdges(Tris[1]).IndexOf(EID)}; 
@param Opp0NewInternalAngle - internal angle of opposing vert 0 after the flip. i.e. InternalAngles[Tris[1]][1]
@param Opp1NewInternalAngle - internal angle of opposing vert 1 after the flip. i.e  InternalAngles[Tris[0]][1];
```

<a id="sym-638942"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumEdgeCrossing

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 245 · function

```
int32 UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumEdgeCrossing(const int32 IntrinsicEID) const
```

AST · строки 245–248

```
247 Возвращает TMathUtil<int32>::Max(0, NormalCoord[IntrinsicEID])
```

<a id="sym-638943"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::IsSurfaceEdgeSegment

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 250 · function

```
bool UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::IsSurfaceEdgeSegment(const int32 IntrinsicEID) const
```

AST · строки 250–253

```
252 Возвращает NormalCoord[IntrinsicEID] == -1
```

<a id="sym-638944"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumCornerEmanatingRefEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 257 · function

```
int32 UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumCornerEmanatingRefEdges(const FIndex3i & IntrinsicTriEIDs,const int32 TriCornerIndex) const
```

AST · строки 257–275

```
260 Объявляет — const int32 k_index = TriCornerIndex;
261 Объявляет — const int32 i_index = (TriCornerIndex + 1) % 3;
262 Объявляет — const int32 j_index = (TriCornerIndex + 2) % 3;
264 Объявляет — const int32 Edgeij = IntrinsicTriEIDs[i_index];
265 Объявляет — const int32 Edgejk = IntrinsicTriEIDs[j_index];
266 Объявляет — const int32 Edgeki = IntrinsicTriEIDs[k_index];
268 Объявляет — const int32 N_ij = NumEdgeCrossing(Edgeij);
269 Объявляет — const int32 N_jk = NumEdgeCrossing(Edgejk);
270 Объявляет — const int32 N_ki = NumEdgeCrossing(Edgeki);
274 Возвращает TMathUtil<int32>::Max(0, N_ij - N_jk - N_ki)
```

<a id="sym-638945"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumCornerCrossingRefEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 277 · function

```
int32 UE::Geometry::IntrinsicCorrespondenceUtils::FNormalCoordinates::NumCornerCrossingRefEdges(const FIndex3i & IntrinsicTriEIDs,const int32 TriCornerIndex) const
```

AST · строки 277–298

```
279 Объявляет — const int32 k_index = TriCornerIndex;
280 Объявляет — const int32 i_index = (TriCornerIndex + 1) % 3;
281 Объявляет — const int32 j_index = (TriCornerIndex + 2) % 3;
283 Объявляет — const int32 Edgeij = IntrinsicTriEIDs[i_index];
284 Объявляет — const int32 Edgejk = IntrinsicTriEIDs[j_index];
285 Объявляет — const int32 Edgeki = IntrinsicTriEIDs[k_index];
287 Объявляет — const int32 N_ij = NumEdgeCrossing(Edgeij);
288 Объявляет — const int32 N_jk = NumEdgeCrossing(Edgejk);
289 Объявляет — const int32 N_ki = NumEdgeCrossing(Edgeki);
293 Объявляет — const int32 Ejk_i = NumCornerEmanatingRefEdges(IntrinsicTriEIDs, i_index);
294 Объявляет — const int32 Eki_j = NumCornerEmanatingRefEdges(IntrinsicTriEIDs, j_index);
297 Возвращает (TMathUtil<int32>::Max(0, N_jk + N_ki - N_ij) - Ejk_i - Eki_j) / 2
```

<a id="sym-638946"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::VisitVertexAdjacentElements

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 306 · function

```
bool UE::Geometry::IntrinsicCorrespondenceUtils::VisitVertexAdjacentElements(const MeshType & Mesh,const int32 VID,const int32 StartEID,FunctorType & Functor)
```

AST · строки 306–374

```
308 Объявляет — constexpr static int InvalidID = IndexConstants::InvalidID;
310 Если (!Mesh.IsEdge(StartEID) || !Mesh.IsVertex(VID))
312   Возвращает false
315 Объявляет — const int32 EndEID = [&] { int32 EEID = StartEID; for (int32 EID : Mesh.VtxEdgesItr(VID)) { if (EID != StartEID && Mesh.IsBoundaryEdge(EID)) { EEID = EID; break; } } return EEID; }();
329 Объявляет — int32 CurEID = StartEID;
330 Объявляет — FIndex2i CurEdgeT = Mesh.GetEdgeT(CurEID);
331 Объявляет — int32 CurTID = CurEdgeT[0];
332 Объявляет — FIndex3i CurTriEIDs = Mesh.GetTriEdges(CurTID);
333 Объявляет — int32 IndexOf = CurTriEIDs.IndexOf(CurEID);
335 Если (Mesh.GetTriangle(CurTID)[IndexOf] != VID)
337   Записывает в CurTID значение CurEdgeT[1]
338   Если (CurTID == FDynamicMesh3::InvalidID)
340     Вызывает checkSlow(0)
341     Возвращает false
343   Записывает в CurTriEIDs значение Mesh.GetTriEdges(CurTID)
344   Записывает в IndexOf значение CurTriEIDs.IndexOf(StartEID)
347 Объявляет — const int32 NextEdgeOffset = 2;
348 Тело цикла — do
351   Если (Functor(CurTID, CurEID, IndexOf))
353     Выходит из ближайшего цикла или switch — break;
357   Записывает в CurEID значение CurTriEIDs[(NextEdgeOffset + IndexOf) % 3]
358   Записывает в CurEdgeT значение Mesh.GetEdgeT(CurEID)
359   Записывает в CurTID значение (CurEdgeT[0] == CurTID) ? CurEdgeT[1] : CurEdgeT[0]
361   Если (CurTID == InvalidID)
363     Вызывает checkSlow(CurEID == EndEID)
364     Выходит из ближайшего цикла или switch — break;
367   Записывает в CurTriEIDs значение Mesh.GetTriEdges(CurTID)
368   Записывает в IndexOf значение CurTriEIDs.IndexOf(CurEID)
370   Вызывает checkSlow(Mesh.GetTriangle(CurTID)[IndexOf] == VID)
348 Условие продолжения — (CurEID != StartEID)
373 Возвращает true
```

<a id="sym-638947"></a>

## UE::Geometry::IntrinsicCorrespondenceUtils::VisitVertexAdjacentElements::__anonf22ce9770102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicCorrespondenceUtils.h, строка 316 · function

```
UE::Geometry::IntrinsicCorrespondenceUtils::VisitVertexAdjacentElements::__anonf22ce9770102
```

Лямбда AST · строки 316–327

```
315 Захват лямбды — [&]
317 Объявляет — int32 EEID = StartEID;
318 Перебор — for (int32 EID : Mesh.VtxEdgesItr(VID))
320   Если (EID != StartEID && Mesh.IsBoundaryEdge(EID))
322     Записывает в EEID значение EID
323     Выходит из ближайшего цикла или switch — break;
326 Возвращает EEID
```

<a id="sym-638948"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::FSimpleIntrinsicEdgeFlipMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 80 · function

```
UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::FSimpleIntrinsicEdgeFlipMesh()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-638949"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::FSimpleIntrinsicEdgeFlipMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 83 · prototype

```
UE_API UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::FSimpleIntrinsicEdgeFlipMesh(const FDynamicMesh3 & SrcMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636637)

Комментарий исходника

```
Constructor does ID-matching deep copy the basic mesh topology (but no attributes or groups)
```

<a id="sym-638950"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::FSimpleIntrinsicEdgeFlipMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 85 · prototype

```
UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::FSimpleIntrinsicEdgeFlipMesh(const FSimpleIntrinsicEdgeFlipMesh &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-638951"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 88 · prototype

```
UE_API void UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::Clear()
```

[Разбор связанной реализации](symbols-0637.md#sym-636638)

Комментарий исходника

```
Discard all data
```

<a id="sym-638952"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 91 · prototype

```
UE_API void UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::Reset(const FDynamicMesh3 & SrcMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636639)

Комментарий исходника

```
Reset the mesh to an ID-matching deep copy the basic mesh topology (but no attributes or groups)
```

<a id="sym-638953"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::FlipEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 102 · prototype

```
UE_API EMeshResult UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::FlipEdge(int32 EID,FEdgeFlipInfo & EdgeFlipInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636646)

Комментарий исходника

```
Flip a single edge in the Intrinsic Mesh.
Note: After a successful flip, both triangles will share the same orientation (matching that of the pre-flip Edge.Tri.A)
even if they had different orientations (e.g. cw & ccw) prior to flipping. 
      
@param EID indicates the edge to flip.
@param EdgeFlipInfo [out] populated on return.

@return a success or failure info.
```

<a id="sym-638954"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdgeLength

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 106 · function

```
double UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdgeLength(int32 EID) const
```

AST · строки 106–110

```
108 Вызывает checkSlow(IsEdge(EID))
109 Возвращает EdgeLengths[EID]
```

<a id="sym-638955"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetTriEdgeLengths

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 116 · function

```
FVector3d UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetTriEdgeLengths(const int32 TID) const
```

AST · строки 116–120

```
118 Вызывает checkSlow(IsTriangle(TID))
119 Возвращает GetEdgeLengthTriple(GetTriEdges(TID))
```

<a id="sym-638956"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetTriInternalAngleR

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 128 · function

```
double UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetTriInternalAngleR(const int32 TID,const int32 IndexOf) const
```

AST · строки 128–132

```
130 Вызывает checkSlow(IndexOf == 0 || IndexOf == 1 || IndexOf == 2)
131 Возвращает InternalAngles[TID][IndexOf]
```

<a id="sym-638957"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::EdgeOpposingAngles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 144 · prototype

```
UE_API FVector2d UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::EdgeOpposingAngles(int32 EID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636647)

Комментарий исходника

```
return FVector2( alpha_{ij} , beta_{ij} )
where alpha_{ij} and beta_{ij} are the two interior angles
opposite the specified edge, EID.

Expected angles are in the [0,2pi) range

Note: if EID is a mesh boundary beta_{ij} is replaced by -MAX_DOUBLE
```

<a id="sym-638958"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::EdgeCotanWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 154 · prototype

```
UE_API double UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::EdgeCotanWeight(int32 EID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636648)

Комментарий исходника

```
return 1/2 ( cot(alpha_{ij}) + cot(beta_{ij}) )
where alpha_{ij} and beta_{ij} are the to interior angles
opposite the specified edge, EID.

Note: if EID is a mesh boundary, cot(alpha_ij) is returned
```

<a id="sym-638959"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::EdgeIndicesItr

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 160 · function

```
FRefCountVector::IndexEnumerable UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::EdgeIndicesItr() const
```

Возвращает результат EdgeRefCounts.Indices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает EdgeRefCounts.Indices()
```

<a id="sym-638960"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::VtxEdgesItr

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 166 · function

```
FSmallListSet::ValueEnumerable UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::VtxEdgesItr(int32 VID) const
```

AST · строки 166–170

```
168 Вызывает checkSlow(VertexRefCounts.IsValid(VID))
169 Возвращает VertexEdgeLists.Values(VID)
```

<a id="sym-638961"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetVtxEdgeCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 173 · function

```
int32 UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetVtxEdgeCount(int32 VID) const
```

AST · строки 173–176

```
175 Возвращает VertexRefCounts.IsValid(VID) ? VertexEdgeLists.GetCount(VID) : -1
```

<a id="sym-638962"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::TriangleCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 179 · function

```
int32 UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::TriangleCount() const
```

AST · строки 179–182

```
181 Возвращает (int32)TriangleRefCounts.GetCount()
```

<a id="sym-638963"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::EdgeCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 185 · function

```
int32 UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::EdgeCount() const
```

AST · строки 185–188

```
187 Возвращает (int32)EdgeRefCounts.GetCount()
```

<a id="sym-638964"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::MaxEdgeID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 191 · function

```
int32 UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::MaxEdgeID() const
```

AST · строки 191–194

```
193 Возвращает (int32)EdgeRefCounts.GetMaxIndex()
```

<a id="sym-638965"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::IsEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 197 · function

```
bool UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::IsEdge(int32 EdgeID) const
```

Возвращает результат EdgeRefCounts.IsValid с аргументами EdgeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает EdgeRefCounts.IsValid(EdgeID)
```

<a id="sym-638966"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::IsBoundaryEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 203 · function

```
bool UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::IsBoundaryEdge(int32 EdgeID) const
```

AST · строки 203–207

```
205 Вызывает checkSlow(IsEdge(EdgeID))
206 Возвращает Edges[EdgeID].Tri[1] == InvalidID
```

<a id="sym-638967"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 210 · function

```
FEdge UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdge(int32 EdgeID) const
```

AST · строки 210–214

```
212 Вызывает checkSlow(IsEdge(EdgeID))
213 Возвращает Edges[EdgeID]
```

<a id="sym-638968"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdgeV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 217 · function

```
FIndex2i UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdgeV(int32 EdgeID) const
```

AST · строки 217–221

```
219 Вызывает checkSlow(IsEdge(EdgeID))
220 Возвращает Edges[EdgeID].Vert
```

<a id="sym-638969"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdgeT

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 224 · function

```
FIndex2i UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdgeT(int32 EdgeID) const
```

AST · строки 224–228

```
226 Вызывает checkSlow(IsEdge(EdgeID))
227 Возвращает Edges[EdgeID].Tri
```

<a id="sym-638970"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdgeOpposingV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 231 · prototype

```
UE_API FIndex2i UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdgeOpposingV(int32 EID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636640)

Комментарий исходника

```
@return the vertex pair opposite specified edge. The second vertex may be InvalidID
```

<a id="sym-638971"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::IsVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 234 · function

```
bool UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::IsVertex(int32 VertexID) const
```

Возвращает результат VertexRefCounts.IsValid с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает VertexRefCounts.IsValid(VertexID)
```

<a id="sym-638972"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::IsBoundaryVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 240 · function

```
bool UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::IsBoundaryVertex(int32 VertexID) const
```

AST · строки 240–253

```
242 Если (IsVertex(VertexID))
244   Перебор — for (int32 EID : VertexEdgeLists.Values(VertexID))
246     Если (Edges[EID].Tri[1] == InvalidID)
248       Возвращает true
252 Возвращает false
```

<a id="sym-638973"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 256 · function

```
FVector3d UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetVertex(int32 VertexID) const
```

AST · строки 256–260

```
258 Вызывает checkSlow(IsVertex(VertexID))
259 Возвращает Vertices[VertexID]
```

<a id="sym-638974"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::MaxVertexID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 263 · function

```
int32 UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::MaxVertexID() const
```

AST · строки 263–266

```
265 Возвращает (int32)VertexRefCounts.GetMaxIndex()
```

<a id="sym-638975"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::MaxTriangleID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 269 · function

```
int32 UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::MaxTriangleID() const
```

AST · строки 269–272

```
271 Возвращает (int32)TriangleRefCounts.GetMaxIndex()
```

<a id="sym-638976"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::TriangleIndicesItr

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 275 · function

```
FRefCountVector::IndexEnumerable UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::TriangleIndicesItr() const
```

Возвращает результат TriangleRefCounts.Indices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает TriangleRefCounts.Indices()
```

<a id="sym-638977"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::IsTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 281 · function

```
bool UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::IsTriangle(int32 TriangleID) const
```

Возвращает результат TriangleRefCounts.IsValid с аргументами TriangleID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает TriangleRefCounts.IsValid(TriangleID)
```

<a id="sym-638978"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 287 · function

```
FIndex3i UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetTriangle(int32 TriangleID) const
```

AST · строки 287–291

```
289 Вызывает checkSlow(IsTriangle(TriangleID))
290 Возвращает Triangles[TriangleID]
```

<a id="sym-638979"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetTriangleRef

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 294 · function

```
const FIndex3i & UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetTriangleRef(int TriangleID) const
```

Границы Ctags · строки 294–298

```
296 Вызывает checkSlow(IsTriangle(TriangleID))
297 Возвращает Triangles[TriangleID]
```

<a id="sym-638980"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetTriEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 301 · function

```
FIndex3i UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetTriEdges(int32 TriangleID) const
```

AST · строки 301–305

```
303 Вызывает checkSlow(IsTriangle(TriangleID))
304 Возвращает TriangleEdges[TriangleID]
```

<a id="sym-638981"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::Permute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 312 · function

```
Vector3Type UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::Permute(int32 Index,const Vector3Type & Src) const
```

AST · строки 312–316

```
314 Вызывает checkSlow(Index == 0 || Index == 1 || Index == 2)
315 Возвращает Vector3Type(Src[Index], Src[AddOneModThree[Index]], Src[AddTwoModThree[Index]])
```

<a id="sym-638982"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::AreSameOrientation

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 324 · function

```
bool UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::AreSameOrientation(int32 EID) const
```

AST · строки 324–342

```
326 Если (!IsEdge(EID))
326   Возвращает true
328 Объявляет — const FSimpleIntrinsicEdgeFlipMesh::FEdge Edge = GetEdge(EID);
331 Если (Edge.Tri.B == FSimpleIntrinsicEdgeFlipMesh::InvalidID)
331   Возвращает true
333 Объявляет — const FIndex3i TriA = GetTriangle(Edge.Tri.A);
334 Объявляет — const FIndex3i TriB = GetTriangle(Edge.Tri.B);
335 Объявляет — const int V0 = Edge.Vert.A;
336 Объявляет — const int V1 = Edge.Vert.B;
337 Объявляет — const bool bOrderedAB = (IndexUtil::FindTriOrderedEdge(V0, V1, TriA) != FSimpleIntrinsicEdgeFlipMesh::InvalidID && IndexUtil::FindTriOrderedEdge(V1, V0, TriB) != FSimpleIntrinsicEdgeFlipMesh::InvalidID);
338 Объявляет — const bool bOrderedBA = (IndexUtil::FindTriOrderedEdge(V1, V0, TriA) != FSimpleIntrinsicEdgeFlipMesh::InvalidID && IndexUtil::FindTriOrderedEdge(V0, V1, TriB) != FSimpleIntrinsicEdgeFlipMesh::InvalidID);
341 Возвращает bOrderedAB || bOrderedBA
```

<a id="sym-638983"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdgeLengthTriple

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 347 · function

```
FVector3d UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetEdgeLengthTriple(const FIndex3i & EIDs) const
```

Возвращает результат FVector3d с аргументами EdgeLengths[EIDs.A], EdgeLengths[EIDs.B], EdgeLengths[EIDs.C]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает FVector3d(EdgeLengths[EIDs.A], EdgeLengths[EIDs.B], EdgeLengths[EIDs.C])
```

<a id="sym-638984"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::ComputeTriInternalAnglesR

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 358 · prototype

```
UE_API FVector3d UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::ComputeTriInternalAnglesR(const int32 TID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636644)

Комментарий исходника

```
computes the angles based on the edge lengths, so must have valid EdgeLengths for this tri before calling.
the order of the angles matches the order of the vertices that define the triangle, e.g. if (a, b, c) = GetTriangle()
the (angle at a, angle at b, angle at c) = ComputeTriInternalAnglesR
```

<a id="sym-638985"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetOpposingVerticesDistance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 364 · prototype

```
UE_API double UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetOpposingVerticesDistance(int32 EID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636645)

Комментарий исходника

```
@return the intrinsic distance between the two vertices opposite the specified edge
NB: Will fail if EID is a boundary edge.
```

<a id="sym-638986"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::FlipEdgeTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 373 · prototype

```
UE_API EMeshResult UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::FlipEdgeTopology(int32 eab,FEdgeFlipInfo & FlipInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636643)

Комментарий исходника

```
update the mesh topology (e.g. triangles and edges) by doing an edge flip, but does not update the intrinsic edge lengths or angles.
Note: this requires precomputed FlipInfo.bHadSameOrientation.
```

<a id="sym-638987"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::SetEdgeVerticesInternal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 376 · function

```
void UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::SetEdgeVerticesInternal(int32 EdgeID,int32 a,int32 b)
```

AST · строки 376–384

```
378 Если (a > b)
380   Вызывает Swap(a, b)
382 Записывает в Edges[EdgeID].Vert[0] значение a
383 Записывает в Edges[EdgeID].Vert[1] значение b
```

<a id="sym-638988"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::SetEdgeTrianglesInternal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 386 · function

```
void UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::SetEdgeTrianglesInternal(int32 EdgeID,int32 t0,int32 t1)
```

AST · строки 386–390

```
388 Записывает в Edges[EdgeID].Tri[0] значение t0
389 Записывает в Edges[EdgeID].Tri[1] значение t1
```

<a id="sym-638989"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::ReplaceEdgeTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 392 · prototype

```
UE_API int32 UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::ReplaceEdgeTriangle(int32 eID,int32 tOld,int32 tNew)
```

[Разбор связанной реализации](symbols-0637.md#sym-636642)

Комментарий исходника

```
replace tOld with tNew in an existing edge
```

<a id="sym-638990"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::ReplaceTriangleEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 394 · function

```
int32 UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::ReplaceTriangleEdge(int32 tID,int32 eOld,int32 eNew)
```

AST · строки 394–406

```
396 Объявляет — FIndex3i& TriEdgeIDs = TriangleEdges[tID];
397 Цикл — for (int32 j = 0; j < 3; ++j)
399   Если (TriEdgeIDs[j] == eOld)
401     Записывает в TriEdgeIDs[j] значение eNew
402     Возвращает j
405 Возвращает -1
```

<a id="sym-638991"></a>

## UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetOrientedEdgeV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 413 · prototype

```
UE_API FIndex2i UE::Geometry::FSimpleIntrinsicEdgeFlipMesh::GetOrientedEdgeV(int32 EID,int32 TID) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636641)

Комментарий исходника

```
@return vertex pair in specified edge, oriented by the given triangle.  
note: the vertices may be the same.
note: assumes EID is an edge in Triangle TID
```

<a id="sym-638992"></a>

## UE::Geometry::FSimpleIntrinsicMesh::FSimpleIntrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 466 · function

```
UE::Geometry::FSimpleIntrinsicMesh::FSimpleIntrinsicMesh()
```

AST · строки 466–466

```
466 Пустое тело функции.
```

<a id="sym-638993"></a>

## UE::Geometry::FSimpleIntrinsicMesh::FSimpleIntrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 469 · function

```
UE::Geometry::FSimpleIntrinsicMesh::FSimpleIntrinsicMesh(const FDynamicMesh3 & SrcMesh)
```

AST · строки 469–470

```
469 Инициализирует — : MyBase(SrcMesh)
470 Пустое тело функции.
```

<a id="sym-638994"></a>

## UE::Geometry::FSimpleIntrinsicMesh::FSimpleIntrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 473 · prototype

```
UE::Geometry::FSimpleIntrinsicMesh::FSimpleIntrinsicMesh(const FSimpleIntrinsicMesh &)
```

Явное объявление · строки 473–473

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-638995"></a>

## UE::Geometry::FSimpleIntrinsicMesh::PokeTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 484 · prototype

```
UE_API EMeshResult UE::Geometry::FSimpleIntrinsicMesh::PokeTriangle(int32 TID,const FVector3d & BaryCoordinates,FPokeTriangleInfo & PokeInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636652)

Комментарий исходника

```
Insert a new vertex inside an intrinsic triangle, ie do a 1 to 3 triangle split
@param TID             - index of triangle to poke
@param BaryCoordinates - barycentric coordinates of poke position
@param PokeInfo        - returned information about new and modified mesh elements

@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-638996"></a>

## UE::Geometry::FSimpleIntrinsicMesh::SplitEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 499 · prototype

```
UE_API EMeshResult UE::Geometry::FSimpleIntrinsicMesh::SplitEdge(int32 EdgeAB,FEdgeSplitInfo & SplitInfo,double SplitParameterT=0.5)
```

[Разбор связанной реализации](symbols-0637.md#sym-636653)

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

<a id="sym-638997"></a>

## UE::Geometry::FSimpleIntrinsicMesh::PokeTriangleTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 507 · prototype

```
UE_API EMeshResult UE::Geometry::FSimpleIntrinsicMesh::PokeTriangleTopology(int32 TID,FPokeTriangleInfo & PokeInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636650)

Комментарий исходника

```
Updates the mesh connectivity by adding a new vertex at the vertex-averaged location. Note: this does not update any of the intrinsic lengths, positions, angles, etc.
those quantities must be updated after.  See ::PokeTriangle()
```

<a id="sym-638998"></a>

## UE::Geometry::FSimpleIntrinsicMesh::SplitEdgeTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 513 · prototype

```
UE_API EMeshResult UE::Geometry::FSimpleIntrinsicMesh::SplitEdgeTopology(int32 EdgeAB,FEdgeSplitInfo & SplitInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636651)

Комментарий исходника

```
Updates the mesh connectivity by adding a new vertex at the vertex-averaged location. Note: this does not update any of the intrinsic lengths, positions, angles, etc.
those quantities must be updated after.  See ::SplitEdge()
```

<a id="sym-638999"></a>

## UE::Geometry::FSimpleIntrinsicMesh::AllocateEdgesList

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 516 · function

```
void UE::Geometry::FSimpleIntrinsicMesh::AllocateEdgesList(int32 VertexID)
```

AST · строки 516–523

```
518 Если (VertexID < (int)VertexEdgeLists.Size())
520   Вызывает VertexEdgeLists.Clear(VertexID)
522 Вызывает VertexEdgeLists.AllocateAt(VertexID)
```

<a id="sym-639000"></a>

## UE::Geometry::FSimpleIntrinsicMesh::AppendVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 526 · function

```
int32 UE::Geometry::FSimpleIntrinsicMesh::AppendVertex(const FVector3d & vPos)
```

AST · строки 526–532

```
528 Объявляет — int32 newVertID = VertexRefCounts.Allocate();
529 Вызывает Vertices.InsertAt(vPos, newVertID)
530 Вызывает AllocateEdgesList(newVertID)
531 Возвращает newVertID
```

