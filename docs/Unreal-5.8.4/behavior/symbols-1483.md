# Записи 1482001–1483000

[По модулям](README.md) · [Предыдущий том](symbols-1482.md) · [Следующий том](symbols-1484.md)

<a id="sym-1482001"></a>

## ARecastNavMesh::FindNearestPoly

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2540 · function

```
NavNodeRef ARecastNavMesh::FindNearestPoly(FVector const & Loc,FVector const & Extent,FSharedConstNavQueryFilter Filter,const UObject * QueryOwner) const
```

AST · строки 2540–2549

```
2542 Объявляет — NavNodeRef PolyRef = 0;
2543 Если (RecastNavMeshImpl)
2545   Записывает в PolyRef значение RecastNavMeshImpl->FindNearestPoly(Loc, Extent, GetRightFilterRef(Filter), QueryOwner)
2548 Возвращает PolyRef
```

<a id="sym-1482002"></a>

## ARecastNavMesh::FindDistanceToWall

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2551 · function

```
FVector::FReal ARecastNavMesh::FindDistanceToWall(const FVector & StartLoc,FSharedConstNavQueryFilter Filter,FVector::FReal MaxDistance,FVector * OutClosestPointOnWall) const
```

AST · строки 2551–2595

```
2553 Если (HasValidNavmesh() == false)
2555   Возвращает 0.
2558 Объявляет — const FNavigationQueryFilter& FilterToUse = GetRightFilterRef(Filter);
2560 Вызывает INITIALIZE_NAVQUERY(NavQuery, FilterToUse.GetMaxSearchNodes())
2561 Объявляет — const dtQueryFilter* QueryFilter = ((const FRecastQueryFilter*)(FilterToUse.GetImplementation()))->GetAsDetourQueryFilter();
2563 Если (QueryFilter == nullptr)
2565   Вызывает UE_VLOG(this, LogNavigation, Warning, TEXT("ARecastNavMesh::FindDistanceToWall failing due to QueryFilter == NULL"))
2566   Возвращает 0.
2569 Объявляет — const FVector NavExtent = GetModifiedQueryExtent(GetDefaultQueryExtent());
2570 Объявляет — const FVector::FReal Extent[3] = { NavExtent.X, NavExtent.Z, NavExtent.Y };
2572 Объявляет — const FVector RecastStart = Unreal2RecastPoint(StartLoc);
2574 Объявляет — NavNodeRef StartNode = INVALID_NAVNODEREF;
2575 Вызывает NavQuery.findNearestPoly(&RecastStart.X, Extent, QueryFilter, &StartNode, NULL)
2577 Если (StartNode != INVALID_NAVNODEREF)
2579   Объявляет — FVector::FReal TmpHitPos[3], TmpHitNormal[3];
2580   Объявляет — FVector::FReal DistanceToWall = 0.f;
2581   Объявляет — const dtStatus RaycastStatus = NavQuery.findDistanceToWall(StartNode, &RecastStart.X, MaxDistance, QueryFilter , &DistanceToWall, TmpHitPos, TmpHitNormal);
2584   Если (dtStatusSucceed(RaycastStatus))
2586     Если (OutClosestPointOnWall)
2588       Записывает в *OutClosestPointOnWall значение Recast2UnrealPoint(TmpHitPos)
2590     Возвращает DistanceToWall
2594 Возвращает 0.
```

<a id="sym-1482003"></a>

## ARecastNavMesh::UpdateCustomLink

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2597 · function

```
void ARecastNavMesh::UpdateCustomLink(const INavLinkCustomInterface * CustomLink)
```

AST · строки 2597–2617

```
2599 Объявляет — TSubclassOf<UNavArea> AreaClass = CustomLink->GetLinkAreaClass();
2600 Объявляет — const FNavLinkId UserId = CustomLink->GetId();
2601 Объявляет — const int32 AreaId = GetAreaID(AreaClass);
2602 Если (AreaId >= 0 && RecastNavMeshImpl)
2604   Объявляет — UNavArea* DefArea = (UNavArea*)(AreaClass->GetDefaultObject());
2605   Объявляет — const uint16 PolyFlags = DefArea->GetAreaFlags() | ARecastNavMesh::GetNavLinkFlag();
2607   Вызывает RecastNavMeshImpl->UpdateNavigationLinkArea(UserId, IntCastChecked<uint8>(AreaId), PolyFlags)
2608   Ветка препроцессора — #if WITH_NAVMESH_SEGMENT_LINKS
2610     Вызывает RecastNavMeshImpl->UpdateSegmentLinkArea((int32)UserId.GetId(), IntCastChecked<uint8>(AreaId), PolyFlags)
2613   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2614     Вызывает RequestDrawingUpdate(false)
```

<a id="sym-1482004"></a>

## ARecastNavMesh::UpdateNavigationLinkArea

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2619 · function

```
void ARecastNavMesh::UpdateNavigationLinkArea(FNavLinkId UserId,TSubclassOf<UNavArea> AreaClass) const
```

AST · строки 2619–2629

```
2621 Объявляет — int32 AreaId = GetAreaID(AreaClass);
2622 Если (AreaId >= 0 && RecastNavMeshImpl)
2624   Объявляет — UNavArea* DefArea = (UNavArea*)(AreaClass->GetDefaultObject());
2625   Объявляет — const uint16 PolyFlags = DefArea->GetAreaFlags() | ARecastNavMesh::GetNavLinkFlag();
2627   Вызывает RecastNavMeshImpl->UpdateNavigationLinkArea(UserId, IntCastChecked<uint8>(AreaId), PolyFlags)
```

<a id="sym-1482005"></a>

## ARecastNavMesh::UpdateSegmentLinkArea

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2632 · function

```
void ARecastNavMesh::UpdateSegmentLinkArea(int32 UserId,TSubclassOf<UNavArea> AreaClass) const
```

AST · строки 2632–2642

```
2634 Объявляет — int32 AreaId = GetAreaID(AreaClass);
2635 Если (AreaId >= 0 && RecastNavMeshImpl)
2637   Объявляет — UNavArea* DefArea = (UNavArea*)(AreaClass->GetDefaultObject());
2638   Объявляет — const uint16 PolyFlags = DefArea->GetAreaFlags() | ARecastNavMesh::GetNavLinkFlag();
2640   Вызывает RecastNavMeshImpl->UpdateSegmentLinkArea(UserId, IntCastChecked<uint8>(AreaId), PolyFlags)
```

<a id="sym-1482006"></a>

## ARecastNavMesh::GetPolyCenter

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2645 · function

```
bool ARecastNavMesh::GetPolyCenter(NavNodeRef PolyID,FVector & OutCenter) const
```

AST · строки 2645–2648

```
2647 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->GetPolyCenter(PolyID, OutCenter)
```

<a id="sym-1482007"></a>

## ARecastNavMesh::GetPolyVerts

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2650 · function

```
bool ARecastNavMesh::GetPolyVerts(NavNodeRef PolyID,TArray<FVector> & OutVerts) const
```

AST · строки 2650–2653

```
2652 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->GetPolyVerts(PolyID, OutVerts)
```

<a id="sym-1482008"></a>

## ARecastNavMesh::GetRandomPointInPoly

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2655 · function

```
bool ARecastNavMesh::GetRandomPointInPoly(NavNodeRef PolyID,FVector & OutPoint) const
```

AST · строки 2655–2658

```
2657 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->GetRandomPointInPoly(PolyID, OutPoint)
```

<a id="sym-1482009"></a>

## ARecastNavMesh::GetPolySurfaceArea

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2660 · function

```
FVector::FReal ARecastNavMesh::GetPolySurfaceArea(NavNodeRef PolyID) const
```

AST · строки 2660–2663

```
2662 Возвращает RecastNavMeshImpl ? RecastNavMeshImpl->GetPolySurfaceArea(PolyID) : 0
```

<a id="sym-1482010"></a>

## ARecastNavMesh::GetPolyAreaID

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2665 · function

```
uint32 ARecastNavMesh::GetPolyAreaID(NavNodeRef PolyID) const
```

AST · строки 2665–2674

```
2667 Объявляет — uint32 AreaID = RECAST_DEFAULT_AREA;
2668 Если (RecastNavMeshImpl)
2670   Записывает в AreaID значение RecastNavMeshImpl->GetPolyAreaID(PolyID)
2673 Возвращает AreaID
```

<a id="sym-1482011"></a>

## ARecastNavMesh::SetPolyArea

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2676 · function

```
bool ARecastNavMesh::SetPolyArea(NavNodeRef PolyID,TSubclassOf<UNavArea> AreaClass)
```

AST · строки 2676–2693

```
2678 Объявляет — bool bSuccess = false;
2679 Если (AreaClass && RecastNavMeshImpl)
2681   Объявляет — dtNavMesh* NavMesh = RecastNavMeshImpl->GetRecastMesh();
2682   Объявляет — const int32 AreaId = GetAreaID(AreaClass);
2683   Объявляет — const uint16 AreaFlags = AreaClass->GetDefaultObject<UNavArea>()->GetAreaFlags();
2685   Если (AreaId != INDEX_NONE && NavMesh)
2688     Записывает в bSuccess значение dtStatusSucceed(NavMesh->setPolyArea(PolyID, IntCastChecked<unsigned char>(AreaId)))
2689     Записывает в bSuccess значение (bSuccess && dtStatusSucceed(NavMesh->setPolyFlags(PolyID, AreaFlags)))
2692 Возвращает bSuccess
```

<a id="sym-1482012"></a>

## ARecastNavMesh::SetPolyArrayArea

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2695 · function

```
void ARecastNavMesh::SetPolyArrayArea(const TArray<FNavPoly> & Polys,TSubclassOf<UNavArea> AreaClass)
```

AST · строки 2695–2712

```
2697 Если (AreaClass && RecastNavMeshImpl)
2699   Объявляет — dtNavMesh* NavMesh = RecastNavMeshImpl->GetRecastMesh();
2700   Объявляет — const int32 AreaId = GetAreaID(AreaClass);
2701   Объявляет — const uint16 AreaFlags = AreaClass->GetDefaultObject<UNavArea>()->GetAreaFlags();
2703   Если (AreaId != INDEX_NONE && NavMesh)
2705     Цикл — for (int32 Idx = 0; Idx < Polys.Num(); Idx++)
2707       Вызывает NavMesh->setPolyArea(Polys[Idx].Ref, IntCastChecked<unsigned char>(AreaId))
2708       Вызывает NavMesh->setPolyFlags(Polys[Idx].Ref, AreaFlags)
```

<a id="sym-1482013"></a>

## ARecastNavMesh::ReplaceAreaInTileBounds

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2714 · function

```
int32 ARecastNavMesh::ReplaceAreaInTileBounds(const FBox & Bounds,TSubclassOf<UNavArea> OldArea,TSubclassOf<UNavArea> NewArea,bool ReplaceLinks,TArray<NavNodeRef> * OutTouchedNodes)
```

AST · строки 2714–2783

```
2716 Если (!ensureMsgf(Bounds.IsValid, TEXT("%hs Bounds is not valid"), __FUNCTION__))
2718   Возвращает 0
2721 Объявляет — int32 PolysTouched = 0;
2723 Если (RecastNavMeshImpl && RecastNavMeshImpl->GetRecastMesh())
2725   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMesh_ReplaceAreaInTiles)
2727   Объявляет — const int32 OldAreaID = GetAreaID(OldArea);
2728   Вызывает ensure(OldAreaID != INDEX_NONE)
2729   Объявляет — const int32 NewAreaID = GetAreaID(NewArea);
2730   Вызывает ensure(NewAreaID != INDEX_NONE)
2731   Вызывает ensure(NewAreaID != OldAreaID)
2734   Объявляет — const dtNavMesh* DetourNavMesh = RecastNavMeshImpl->GetRecastMesh();
2735   Объявляет — dtNavMesh const* const ConstDetourNavMesh = RecastNavMeshImpl->GetRecastMesh();
2737   Объявляет — const FVector RcNavMeshOrigin = Unreal2RecastPoint(NavMeshOriginOffset);
2738   Объявляет — const float TileSizeInWorldUnits = GetTileSizeUU();
2739   Объявляет — const FRcTileBox TileBox(Bounds, RcNavMeshOrigin, TileSizeInWorldUnits);
2741   Цикл — for (int32 TileY = TileBox.YMin; TileY <= TileBox.YMax; ++TileY)
2743     Цикл — for (int32 TileX = TileBox.XMin; TileX <= TileBox.XMax; ++TileX)
2745       Объявляет — const int32 MaxTiles = ConstDetourNavMesh->getTileCountAt(TileX, TileY);
2746       Если (MaxTiles == 0)
2748         Переходит к следующей итерации — continue;
2751       Объявляет — TArray<const dtMeshTile*> Tiles;
2752       Вызывает Tiles.AddZeroed(MaxTiles)
2753       Объявляет — const int32 NumTiles = ConstDetourNavMesh->getTilesAt(TileX, TileY, Tiles.GetData(), MaxTiles);
2754       Цикл — for (int32 i = 0; i < NumTiles; i++)
2756         Объявляет — dtTileRef TileRef = ConstDetourNavMesh->getTileRef(Tiles[i]);
2757         Если (TileRef)
2759           Объявляет — const int32 TileIndex = (int32)ConstDetourNavMesh->decodePolyIdTile(TileRef);
2760           Объявляет — const dtMeshTile* Tile = DetourNavMesh->getTile(TileIndex);
2762           Объявляет — const int32 MaxPolys = Tile && Tile->header ? (ReplaceLinks ? Tile->header->polyCount : Tile->header->offMeshBase) : 0;
2765           Если (MaxPolys > 0)
2767             Объявляет — dtPoly* Poly = Tile->polys;
2768             Цикл — for (int32 PolyIndex = 0; PolyIndex < MaxPolys; PolyIndex++, Poly++)
2770               Если (Poly->getArea() == OldAreaID)
2772                 Вызывает Poly->setArea(IntCastChecked<unsigned char>(NewAreaID))
2773                 Операция — ++PolysTouched
2782 Возвращает PolysTouched
```

<a id="sym-1482014"></a>

## ARecastNavMesh::GetPolyFlags

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2785 · function

```
bool ARecastNavMesh::GetPolyFlags(NavNodeRef PolyID,uint16 & PolyFlags,uint16 & AreaFlags) const
```

AST · строки 2785–2801

```
2787 Объявляет — bool bFound = false;
2788 Если (RecastNavMeshImpl)
2790   Объявляет — uint8 AreaType = RECAST_DEFAULT_AREA;
2791   Записывает в bFound значение RecastNavMeshImpl->GetPolyData(PolyID, PolyFlags, AreaType)
2792   Если (bFound)
2794     Объявляет — const UClass* AreaClass = GetAreaClass(AreaType);
2795     Объявляет — const UNavArea* DefArea = AreaClass ? ((UClass*)AreaClass)->GetDefaultObject<UNavArea>() : NULL;
2796     Записывает в AreaFlags значение DefArea ? DefArea->GetAreaFlags() : 0
2800 Возвращает bFound
```

<a id="sym-1482015"></a>

## ARecastNavMesh::GetPolyFlags

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2803 · function

```
bool ARecastNavMesh::GetPolyFlags(NavNodeRef PolyID,FNavMeshNodeFlags & Flags) const
```

AST · строки 2803–2822

```
2805 Объявляет — bool bFound = false;
2806 Если (RecastNavMeshImpl)
2808   Объявляет — uint16 PolyFlags = 0;
2810   Записывает в bFound значение RecastNavMeshImpl->GetPolyData(PolyID, PolyFlags, Flags.Area)
2811   Если (bFound)
2813     Объявляет — const UClass* AreaClass = GetAreaClass(Flags.Area);
2814     Объявляет — const UNavArea* DefArea = AreaClass ? ((UClass*)AreaClass)->GetDefaultObject<UNavArea>() : NULL;
2815     Записывает в Flags.AreaFlags значение DefArea ? DefArea->GetAreaFlags() : 0
2817     Записывает в Flags.PathFlags значение (PolyFlags & GetNavLinkFlag()) ? 4 : 0
2821 Возвращает bFound
```

<a id="sym-1482016"></a>

## ARecastNavMesh::GetPolyNeighbors

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2824 · function

```
bool ARecastNavMesh::GetPolyNeighbors(NavNodeRef PolyID,TArray<FNavigationPortalEdge> & Neighbors) const
```

AST · строки 2824–2827

```
2826 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->GetPolyNeighbors(PolyID, Neighbors)
```

<a id="sym-1482017"></a>

## ARecastNavMesh::GetPolyNeighbors

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2829 · function

```
bool ARecastNavMesh::GetPolyNeighbors(NavNodeRef PolyID,TArray<NavNodeRef> & Neighbors) const
```

AST · строки 2829–2832

```
2831 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->GetPolyNeighbors(PolyID, Neighbors)
```

<a id="sym-1482018"></a>

## ARecastNavMesh::GetPolyEdges

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2834 · function

```
bool ARecastNavMesh::GetPolyEdges(NavNodeRef PolyID,TArray<FNavigationPortalEdge> & Neighbors) const
```

AST · строки 2834–2843

```
2836 Объявляет — bool bFound = false;
2837 Если (RecastNavMeshImpl)
2839   Записывает в bFound значение RecastNavMeshImpl->GetPolyEdges(PolyID, Neighbors)
2842 Возвращает bFound
```

<a id="sym-1482019"></a>

## ARecastNavMesh::GetPolyWallSegments

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2845 · function

```
bool ARecastNavMesh::GetPolyWallSegments(NavNodeRef PolyID,FSharedConstNavQueryFilter Filter,const UObject * QueryOwner,TArray<FNavigationPortalEdge> & OutNeighbors) const
```

AST · строки 2845–2854

```
2847 Объявляет — bool bFound = false;
2848 Если (RecastNavMeshImpl)
2850   Записывает в bFound значение RecastNavMeshImpl->GetPolyWallSegments(PolyID, GetRightFilterRef(Filter), QueryOwner, OutNeighbors)
2853 Возвращает bFound
```

<a id="sym-1482020"></a>

## ARecastNavMesh::GetClosestPointOnPoly

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2856 · function

```
bool ARecastNavMesh::GetClosestPointOnPoly(NavNodeRef PolyID,const FVector & TestPt,FVector & PointOnPoly) const
```

AST · строки 2856–2859

```
2858 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->GetClosestPointOnPoly(PolyID, TestPt, PointOnPoly)
```

<a id="sym-1482021"></a>

## ARecastNavMesh::GetPolyTileIndex

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2861 · function

```
bool ARecastNavMesh::GetPolyTileIndex(NavNodeRef PolyID,uint32 & PolyIndex,uint32 & TileIndex) const
```

AST · строки 2861–2864

```
2863 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->GetPolyTileIndex(PolyID, PolyIndex, TileIndex)
```

<a id="sym-1482022"></a>

## ARecastNavMesh::GetLinkEndPoints

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2866 · function

```
bool ARecastNavMesh::GetLinkEndPoints(NavNodeRef LinkPolyID,FVector & PointA,FVector & PointB) const
```

AST · строки 2866–2869

```
2868 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->GetLinkEndPoints(LinkPolyID, PointA, PointB)
```

<a id="sym-1482023"></a>

## ARecastNavMesh::IsCustomLink

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2871 · function

```
bool ARecastNavMesh::IsCustomLink(NavNodeRef LinkPolyID) const
```

AST · строки 2871–2874

```
2873 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->IsCustomLink(LinkPolyID)
```

<a id="sym-1482024"></a>

## ARecastNavMesh::GetClusterBounds

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2877 · function

```
bool ARecastNavMesh::GetClusterBounds(NavNodeRef ClusterRef,FBox & OutBounds) const
```

AST · строки 2877–2880

```
2879 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->GetClusterBounds(ClusterRef, OutBounds)
```

<a id="sym-1482025"></a>

## ARecastNavMesh::GetPolysWithinPathingDistance

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2883 · function

```
bool ARecastNavMesh::GetPolysWithinPathingDistance(FVector const & StartLoc,const FVector::FReal PathingDistance,TArray<NavNodeRef> & FoundPolys,FSharedConstNavQueryFilter Filter,const UObject * QueryOwner,FRecastDebugPathfindingData * DebugData) const
```

AST · строки 2883–2887

```
2886 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->GetPolysWithinPathingDistance(StartLoc, PathingDistance, GetRightFilterRef(Filter), QueryOwner, FoundPolys, DebugData)
```

<a id="sym-1482026"></a>

## ARecastNavMesh::GetDebugGeometryForTile

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2890 · function

```
bool ARecastNavMesh::GetDebugGeometryForTile(FRecastDebugGeometry & OutGeometry,int32 TileIndex) const
```

AST · строки 2890–2904

```
2892 Если (RecastNavMeshImpl)
2894   Объявляет — FNavTileRef TileRef;
2895   Если (TileIndex != INDEX_NONE)
2897     Объявляет — TArray<FNavTileRef> TileRefs;
2898     Вызывает FNavTileRef::DeprecatedMakeTileRefsFromTileIds(RecastNavMeshImpl, { static_cast<uint32>(TileIndex) }, TileRefs)
2899     Записывает в TileRef значение TileRefs[0]
2901   Возвращает GetDebugGeometryForTile(OutGeometry, TileRef)
2903 Возвращает true
```

<a id="sym-1482027"></a>

## ARecastNavMesh::GetDebugGeometryForTile

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2906 · function

```
bool ARecastNavMesh::GetDebugGeometryForTile(FRecastDebugGeometry & OutGeometry,FNavTileRef TileRef) const
```

AST · строки 2906–2913

```
2908 Если (RecastNavMeshImpl)
2910   Возвращает RecastNavMeshImpl->GetDebugGeometryForTile(OutGeometry, TileRef)
2912 Возвращает true
```

<a id="sym-1482028"></a>

## ARecastNavMesh::RequestDrawingUpdate

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2915 · function

```
void ARecastNavMesh::RequestDrawingUpdate(bool bForce)
```

AST · строки 2915–2938

```
2917 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2918   Если (bForce || UNavMeshRenderingComponent::IsNavigationShowFlagSet(GetWorld()))
2920     Если (bForce)
2922       Объявляет — UNavMeshRenderingComponent* NavRenderingComp = Cast<UNavMeshRenderingComponent>(RenderingComp);
2923       Если (NavRenderingComp)
2925         Вызывает NavRenderingComp->ForceUpdate()
2929     Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.Requesting navmesh redraw"), STAT_FSimpleDelegateGraphTask_RequestingNavmeshRedraw, STATGROUP_TaskGraphTasks)
2933     Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateUObject(this, &ARecastNavMesh::UpdateDrawing), GET_STATID(STAT_FSimpleDelegateGraphTask_RequestingNavmeshRedraw), NULL, ENamedThreads::GameThread)
```

<a id="sym-1482029"></a>

## ARecastNavMesh::UpdateDrawing

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2940 · function

```
void ARecastNavMesh::UpdateDrawing()
```

Передаёт управление UpdateNavMeshDrawing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2940–2943

```
2942 Вызывает UpdateNavMeshDrawing()
```

<a id="sym-1482030"></a>

## ARecastNavMesh::DrawDebugPathCorridor

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2945 · function

```
void ARecastNavMesh::DrawDebugPathCorridor(NavNodeRef const * PathPolys,int32 NumPathPolys,bool bPersistent) const
```

AST · строки 2945–2984

```
2947 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2948   Объявляет — static const FColor PathLineColor(255, 128, 0);
2949   Объявляет — UWorld* World = GetWorld();
2952   Объявляет — TArray<FVector> PolyVerts;
2953   Цикл — for (int32 PolyIdx=0; PolyIdx < NumPathPolys; ++PolyIdx)
2955     Если ( GetPolyVerts(PathPolys[PolyIdx], PolyVerts) )
2957       Цикл — for (int32 VertIdx=0; VertIdx < PolyVerts.Num()-1; ++VertIdx)
2959         Вызывает DrawDebugLine(World, PolyVerts[VertIdx], PolyVerts[VertIdx+1], PathLineColor, bPersistent)
2961       Вызывает DrawDebugLine(World, PolyVerts[PolyVerts.Num()-1], PolyVerts[0], PathLineColor, bPersistent)
2966   Если (NumPathPolys > 0)
2968     Объявляет — FVector PolyCenter;
2969     Объявляет — FVector NextPolyCenter;
2970     Если ( GetPolyCenter(PathPolys[0], NextPolyCenter) )
2972       Цикл — for (int32 PolyIdx=0; PolyIdx < NumPathPolys-1; ++PolyIdx)
2974         Записывает в PolyCenter значение NextPolyCenter
2975         Если ( GetPolyCenter(PathPolys[PolyIdx+1], NextPolyCenter) )
2977           Вызывает DrawDebugLine(World, PolyCenter, NextPolyCenter, PathLineColor, bPersistent)
2978           Вызывает DrawDebugBox(World, PolyCenter, FVector(5.f), PathLineColor, bPersistent)
```

<a id="sym-1482031"></a>

## ARecastNavMesh::OnNavMeshTilesUpdated

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2986 · function

```
void ARecastNavMesh::OnNavMeshTilesUpdated(const TArray<FNavTileRef> & ChangedTiles)
```

Передаёт управление InvalidateAffectedPaths с аргументами ChangedTiles. Сам вызов записан как отдельная инструкция.

AST · строки 2986–2989

```
2988 Вызывает InvalidateAffectedPaths(ChangedTiles)
```

<a id="sym-1482032"></a>

## ARecastNavMesh::CreateSegmentLinkConnections

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 2992 · function

```
void ARecastNavMesh::CreateSegmentLinkConnections(TSet<FNavTileRef> & TilesPendingSegmentLinks)
```

AST · строки 2992–3068

```
2994 Если (!RecastNavMeshImpl || !RecastNavMeshImpl->DetourNavMesh)
2996   Завершает вызов без значения
2999 Объявляет — TSet<FNavTileRef> ProcessedTiles;
3000 Вызывает ProcessedTiles.Reserve(TilesPendingSegmentLinks.Num())
3007 Объявляет — TArray<FNavTileRef> TilesPendingSegmentLinksArray = TilesPendingSegmentLinks.Array();
3009 Объявляет — auto TileSorter = [this](const FNavTileRef A, const FNavTileRef B) { const dtMeshTile* TileA = RecastNavMeshImpl->DetourNavMesh->getTileByRef(static_cast<dtTileRef>(A)); const dtMeshTile* TileB = RecastNavMeshImpl->DetourNavMesh->getTileByRef(static_cast<dtTileRef>(B)); return TileA && TileA->header && TileB && TileB->header && (TileA->header->x < TileB->header->x || TileA->header->y < TileB->header->y || TileA->header->layer < TileB->header->layer); };
3019 Вызывает TilesPendingSegmentLinksArray.Sort(TileSorter)
3021 Перебор — for (FNavTileRef TileRef : TilesPendingSegmentLinksArray)
3023   Если (ProcessedTiles.Contains(TileRef))
3025     Переходит к следующей итерации — continue;
3034   Объявляет — constexpr uint32 MaxNeighborsToBeSkipped = 8;
3035   Объявляет — const uint32 MaxSkippedNeighborTiles = MaxNeighborsToBeSkipped * ExpectedMaxLayersPerTile;
3037   Объявляет — TArray<dtTileRef> SkippedNeighborTiles;
3038   Вызывает SkippedNeighborTiles.AddUninitialized(MaxSkippedNeighborTiles)
3041   Объявляет — uint32 NumSkippedNeighborTiles = 0;
3042   Вызывает UE_LOGF(LogSegmentLink, Log, "1) %s and store skipped tiles", __FUNCTION__)
3043   Вызывает RecastNavMeshImpl->ProcessSegmentLinksForTile(TileRef, MaxSkippedNeighborTiles, SkippedNeighborTiles.GetData(), NumSkippedNeighborTiles)
3044   Вызывает ProcessedTiles.Add(TileRef)
3046   Если (NumSkippedNeighborTiles > MaxSkippedNeighborTiles)
3048     Вызывает UE_LOGF(LogNavigation, Warning, "The number of neighbor tiles skipped (%d) while connecting segment links exceeds the max allowed (%d). Consider increasing ExpectedMaxLayersPerTile in the NavMesh settings.", NumSkippedNeighborTiles, MaxSkippedNeighborTiles)
3050     Записывает в NumSkippedNeighborTiles значение MaxSkippedNeighborTiles
3054   Цикл — for (uint32 Index = 0; Index < NumSkippedNeighborTiles; ++Index)
3056     Объявляет — const FNavTileRef NeighborTileRef = FNavTileRef(SkippedNeighborTiles[Index]);
3057     Если (!ProcessedTiles.Contains(NeighborTileRef))
3061       Вызывает UE_LOGF(LogSegmentLink, Log, "2) %s process skipped tileRef %llu", __FUNCTION__, uint64(NeighborTileRef))
3062       Вызывает RecastNavMeshImpl->ProcessSegmentLinksForTile(NeighborTileRef)
3064       Вызывает ProcessedTiles.Add(NeighborTileRef)
```

<a id="sym-1482033"></a>

## ARecastNavMesh::CreateSegmentLinkConnections::__anon4dc8bccc0402

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3010 · function

```
ARecastNavMesh::CreateSegmentLinkConnections::__anon4dc8bccc0402(const FNavTileRef A, const FNavTileRef B)
```

Лямбда AST · строки 3010–3018

```
3009 Захват лямбды — [this]
3011 Объявляет — const dtMeshTile* TileA = RecastNavMeshImpl->DetourNavMesh->getTileByRef(static_cast<dtTileRef>(A));
3012 Объявляет — const dtMeshTile* TileB = RecastNavMeshImpl->DetourNavMesh->getTileByRef(static_cast<dtTileRef>(B));
3013 Возвращает TileA && TileA->header && TileB && TileB->header && (TileA->header->x < TileB->header->x || TileA->header->y < TileB->header->y || TileA->header->layer < TileB->header->layer)
```

<a id="sym-1482034"></a>

## ARecastNavMesh::InvalidateAffectedPaths

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3071 · function

```
void ARecastNavMesh::InvalidateAffectedPaths(const TArray<FNavTileRef> & ChangedTiles)
```

AST · строки 3071–3130

```
3073 Объявляет — const int32 PathsCount = ActivePaths.Num();
3074 Объявляет — const int32 ChangedTilesCount = ChangedTiles.Num();
3076 Если (ChangedTilesCount == 0 || PathsCount == 0)
3078   Завершает вызов без значения
3081 Объявляет — const dtNavMesh* DetourMesh = RecastNavMeshImpl->DetourNavMesh;
3082 Если (DetourMesh == nullptr)
3084   Завершает вызов без значения
3092 Объявляет — UE::TScopeLock PathLock(ActivePathsLock);
3094 Цикл — for (int32 PathIndex = PathsCount - 1; PathIndex >= 0; --PathIndex)
3096   Объявляет — FNavPathWeakPtr* WeakPathPtr = &ActivePaths[PathIndex];
3097   Объявляет — FNavPathSharedPtr SharedPath = WeakPathPtr->Pin();
3098   Если (WeakPathPtr->IsValid() == false)
3100     Вызывает ActivePaths.RemoveAtSwap(PathIndex, EAllowShrinking::No)
3102   Иначе
3104     Объявляет — const FNavigationPath* NavPath = SharedPath.Get();
3105     Объявляет — const FNavMeshPath* Path = NavPath ? NavPath->CastPath<FNavMeshPath>() : nullptr;
3107     Если (Path == nullptr || Path->IsReady() == false || Path->GetIgnoreInvalidation() == true)
3112       Переходит к следующей итерации — continue;
3115     Объявляет — const int32 PathLength = Path->PathCorridor.Num();
3116     Объявляет — const NavNodeRef* PathPoly = Path->PathCorridor.GetData();
3117     Цикл — for (int32 NodeIndex = 0; NodeIndex < PathLength; ++NodeIndex, ++PathPoly)
3119       Объявляет — const FNavTileRef NavTileRef = UE::NavMesh::Private::GetTileRefFromPolyRef(*DetourMesh, *PathPoly);
3120       Если (ChangedTiles.Contains(NavTileRef))
3122         Вызывает SharedPath->Invalidate()
3123         Вызывает ActivePaths.RemoveAtSwap(PathIndex, EAllowShrinking::No)
3124         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1482035"></a>

## ARecastNavMesh::GetNavigationDataChunk

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3132 · function

```
URecastNavMeshDataChunk * ARecastNavMesh::GetNavigationDataChunk(ULevel * InLevel) const
```

Возвращает результат GetNavigationDataChunk с аргументами InLevel->NavDataChunks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3132–3135

```
3134 Возвращает GetNavigationDataChunk(InLevel->NavDataChunks)
```

<a id="sym-1482036"></a>

## ARecastNavMesh::GetNavigationDataChunk

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3137 · function

```
URecastNavMeshDataChunk * ARecastNavMesh::GetNavigationDataChunk(const ANavigationDataChunkActor & InActor) const
```

AST · строки 3137–3140

```
3139 Возвращает GetNavigationDataChunk(InActor.GetNavDataChunk())
```

<a id="sym-1482037"></a>

## ARecastNavMesh::GetNavigationDataChunk

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3142 · function

```
URecastNavMeshDataChunk * ARecastNavMesh::GetNavigationDataChunk(const TArray<UNavigationDataChunk * > & InChunks) const
```

AST · строки 3142–3157

```
3144 Объявляет — FName ThisName = GetFName();
3145 Объявляет — int32 ChunkIndex = InChunks.IndexOfByPredicate([&](UNavigationDataChunk* Chunk) { return Chunk->NavigationDataName == ThisName; });
3150 Объявляет — URecastNavMeshDataChunk* RcNavDataChunk = nullptr;
3151 Если (ChunkIndex != INDEX_NONE)
3153   Записывает в RcNavDataChunk значение Cast<URecastNavMeshDataChunk>(InChunks[ChunkIndex])
3156 Возвращает RcNavDataChunk
```

<a id="sym-1482038"></a>

## ARecastNavMesh::GetNavigationDataChunk::__anon4dc8bccc0502

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3146 · function

```
ARecastNavMesh::GetNavigationDataChunk::__anon4dc8bccc0502(UNavigationDataChunk* Chunk)
```

Лямбда AST · строки 3146–3148

```
3145 Захват лямбды — [&]
3147 Возвращает Chunk->NavigationDataName == ThisName
```

<a id="sym-1482039"></a>

## ARecastNavMesh::EnsureBuildCompletion

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3159 · function

```
void ARecastNavMesh::EnsureBuildCompletion()
```

AST · строки 3159–3167

```
3161 Вызывает Super::EnsureBuildCompletion()
3166 Вызывает RecreateDefaultFilter()
```

<a id="sym-1482040"></a>

## ARecastNavMesh::OnNavMeshGenerationFinished

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3169 · function

```
void ARecastNavMesh::OnNavMeshGenerationFinished()
```

AST · строки 3169–3243

```
3174 Если (RequiresInitialRebuild())
3176   Вызывает ClearRequiresInitialRebuild()
3179 Объявляет — UWorld* World = GetWorld();
3181 Если (IsValid(World))
3183   Ветка препроцессора — #if WITH_EDITOR
3186     Если (!World->IsGameWorld())
3188       Объявляет — const auto& Levels = World->GetLevels();
3189       Перебор — for (auto Level : Levels)
3191         Если (Level->IsPersistentLevel())
3193           Переходит к следующей итерации — continue;
3196         Объявляет — URecastNavMeshDataChunk* NavDataChunk = GetNavigationDataChunk(Level);
3198         Если (SupportsStreaming())
3201           Объявляет — TArray<FNavTileRef> LevelTiles;
3202           Объявляет — TArray<FBox> LevelNavBounds = GetNavigableBoundsInLevel(Level);
3203           Вызывает RecastNavMeshImpl->GetNavMeshTilesIn(LevelNavBounds, LevelTiles)
3205           Если (LevelTiles.Num())
3208             Если (NavDataChunk == nullptr)
3210               Записывает в NavDataChunk значение NewObject<URecastNavMeshDataChunk>(Level)
3211               Записывает в NavDataChunk->NavigationDataName значение GetFName()
3212               Вызывает Level->NavDataChunks.Add(NavDataChunk)
3215             Объявляет — const EGatherTilesCopyMode CopyMode = RecastNavMeshImpl->NavMeshOwner->SupportsRuntimeGeneration() ? EGatherTilesCopyMode::CopyDataAndCacheData : EGatherTilesCopyMode::CopyData;
3216             Вызывает NavDataChunk->GetTiles(RecastNavMeshImpl, LevelTiles, CopyMode)
3217             Вызывает NavDataChunk->MarkPackageDirty()
3218             Переходит к следующей итерации — continue;
3223         Если (NavDataChunk)
3226           Вызывает NavDataChunk->ReleaseTiles()
3227           Вызывает NavDataChunk->MarkPackageDirty()
3228           Вызывает Level->NavDataChunks.Remove(NavDataChunk)
3234     Вызывает RequestDrawingUpdate(/*bForce=*/true)
3237   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
3238   Если (NavSys)
3240     Вызывает NavSys->OnNavigationGenerationFinished(*this)
```

<a id="sym-1482041"></a>

## ARecastNavMesh::LogMemUsed

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3246 · function

```
uint32 ARecastNavMesh::LogMemUsed() const
```

AST · строки 3246–3272

```
3248 Объявляет — const uint32 SuperMemUsed = Super::LogMemUsed();
3250 Объявляет — uint32 MemUsed = 0;
3252 Если (RecastNavMeshImpl && RecastNavMeshImpl->DetourNavMesh)
3254   Объявляет — const dtNavMesh* const ConstNavMesh = RecastNavMeshImpl->DetourNavMesh;
3256   Цикл — for (int TileIndex = 0; TileIndex < RecastNavMeshImpl->DetourNavMesh->getMaxTiles(); ++TileIndex)
3258     Объявляет — const dtMeshTile* Tile = ConstNavMesh->getTile(TileIndex);
3259     Если (Tile)
3261       Объявляет — dtMeshHeader* const H = (dtMeshHeader*)(Tile->header);
3262       Объявляет — const FDetourTileLayout TileLayout(*Tile);
3264       Обновляет MemUsed операцией += с TileLayout.TileSize
3269 Вызывает UE_LOGF(LogNavigation, Warning, "%ls: ARecastNavMesh: %u\n    self: %zu", *GetName(), MemUsed, sizeof(ARecastNavMesh))
3271 Возвращает MemUsed + SuperMemUsed
```

<a id="sym-1482042"></a>

## ARecastNavMesh::DumpDetailedMemoryStats

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3274 · function

```
void ARecastNavMesh::DumpDetailedMemoryStats() const
```

AST · строки 3274–3606

```
3276 Ветка препроцессора — #if WITH_RECAST
3277   Если (!RecastNavMeshImpl || !RecastNavMeshImpl->DetourNavMesh)
3279     Вызывает UE_LOGF(LogNavigation, Display, "%ls: No Detour navmesh data.", *GetName())
3280     Завершает вызов без значения
3283   Объявляет — const dtNavMesh* NavMesh = RecastNavMeshImpl->DetourNavMesh;
3284   Объявляет — const int32 MaxTiles = NavMesh->getMaxTiles();
3287   Объявляет — int32 TotalActiveTiles = 0;
3288   Объявляет — uint64 TotalTileDataBytes = 0;
3291   Объявляет — uint64 TotalHeaderBytes = 0;
3292   Объявляет — uint64 TotalVertBytes = 0;
3293   Объявляет — uint64 TotalPolyBytes = 0;
3294   Объявляет — uint64 TotalLinkBytes = 0;
3295   Объявляет — uint64 TotalDetailMeshBytes = 0;
3296   Объявляет — uint64 TotalDetailVertBytes = 0;
3297   Объявляет — uint64 TotalDetailTriBytes = 0;
3298   Объявляет — uint64 TotalBvTreeBytes = 0;
3299   Объявляет — uint64 TotalOffMeshConBytes = 0;
3300   Объявляет — uint64 TotalOffMeshSegBytes = 0;
3301   Объявляет — uint64 TotalClusterBytes = 0;
3302   Объявляет — uint64 TotalPolyClusterBytes = 0;
3305   Объявляет — int32 TilesWithBvTree = 0;
3306   Объявляет — int32 TilesWithoutBvTree = 0;
3307   Объявляет — int32 TotalPolyCount = 0;
3308   Объявляет — int32 TotalVertCount = 0;
3309   Объявляет — int32 TotalLinkCount = 0;
3310   Объявляет — int32 TotalBvNodeCount = 0;
3311   Объявляет — int32 TotalDetailVertCount = 0;
3312   Объявляет — int32 TotalDetailTriCount = 0;
3313   Объявляет — int32 TotalOffMeshConCount = 0;
3314   Объявляет — int32 MinPolysPerTile = MAX_int32;
3315   Объявляет — int32 MaxPolysPerTile = 0;
3318   Объявляет — uint64 TotalBaseLinksAllocated = 0;
3319   Объявляет — uint64 TotalLinksUsed = 0;
3320   Объявляет — int32 MaxPreAllocatedLinksInAnyTile = 0;
3321   Объявляет — uint64 TotalLinksPerPolySum = 0;
3322   Объявляет — int32 TotalPolyCountForAvg = 0;
3325   Объявляет — static constexpr int32 UtilBuckets = 10;
3326   Объявляет — int32 UtilBucketCount[UtilBuckets] = {0};
3329   Объявляет — int32 TilesWithDynamic = 0;
3330   Объявляет — uint64 TotalDynamicLinks = 0;
3331   Объявляет — int32 MaxDynamicInTile = 0;
3335   Объявляет — static constexpr int32 NumBuckets = 9;
3336   Объявляет — static constexpr int32 BucketMaxPolys[NumBuckets] = { 2, 4, 8, 16, 32, 64, 128, 256, MAX_int32 };
3337   Объявляет — static const char* BucketLabels[NumBuckets] = { "1-2", "3-4", "5-8", "9-16", "17-32", "33-64", "65-128", "129-256", "257+" };
3340   Объявляет — int32 BucketTileCount[NumBuckets] = {};
3341   Объявляет — uint64 BucketTotalBytes[NumBuckets] = {};
3342   Объявляет — uint64 BucketBvTreeBytes[NumBuckets] = {};
3343   Объявляет — uint64 BucketDetailBytes[NumBuckets] = {};
3346   Цикл — for (int32 TileIndex = 0; TileIndex < MaxTiles; ++TileIndex)
3348     Объявляет — const dtMeshTile* Tile = NavMesh->getTile(TileIndex);
3349     Если (!Tile || !Tile->header)
3351       Переходит к следующей итерации — continue;
3354     Операция — TotalActiveTiles++
3355     Объявляет — const dtMeshHeader* Header = Tile->header;
3356     Объявляет — const FDetourTileLayout TileLayout(*Tile);
3358     Обновляет TotalTileDataBytes операцией += с TileLayout.TileSize
3359     Обновляет TotalHeaderBytes операцией += с TileLayout.HeaderSize
3360     Обновляет TotalVertBytes операцией += с TileLayout.VertsSize
3361     Обновляет TotalPolyBytes операцией += с TileLayout.PolysSize
3362     Обновляет TotalLinkBytes операцией += с TileLayout.LinksSize
3363     Обновляет TotalDetailMeshBytes операцией += с TileLayout.DetailMeshesSize
3364     Обновляет TotalDetailVertBytes операцией += с TileLayout.DetailVertsSize
3365     Обновляет TotalDetailTriBytes операцией += с TileLayout.DetailTrisSize
3366     Обновляет TotalBvTreeBytes операцией += с TileLayout.BvTreeSize
3367     Обновляет TotalOffMeshConBytes операцией += с TileLayout.OffMeshConsSize
3368     Обновляет TotalOffMeshSegBytes операцией += с TileLayout.OffMeshSegsSize
3369     Обновляет TotalClusterBytes операцией += с TileLayout.ClustersSize
3370     Обновляет TotalPolyClusterBytes операцией += с TileLayout.PolyClustersSize
3372     Обновляет TotalPolyCount операцией += с Header->polyCount
3373     Обновляет TotalVertCount операцией += с Header->vertCount
3374     Обновляет TotalLinkCount операцией += с Header->maxLinkCount
3375     Обновляет TotalBvNodeCount операцией += с Header->bvNodeCount
3376     Обновляет TotalDetailVertCount операцией += с Header->detailVertCount
3377     Обновляет TotalDetailTriCount операцией += с Header->detailTriCount
3378     Обновляет TotalOffMeshConCount операцией += с Header->offMeshConCount
3381     Объявляет — int32 UsedBaseLinks = 0;
3382     Объявляет — int32 UsedDynamicLinks = 0;
3383     Цикл — for (int32 PolyIdx = 0; PolyIdx < Header->polyCount; ++PolyIdx)
3385       Объявляет — const dtPoly* Poly = &Tile->polys[PolyIdx];
3386       Объявляет — unsigned int LinkIdx = Poly->firstLink;
3387       Цикл с условием — while (LinkIdx != DT_NULL_LINK)
3389         Если (LinkIdx < (unsigned int)Header->maxLinkCount)
3391           Операция — UsedBaseLinks++
3393         Иначе
3395           Операция — UsedDynamicLinks++
3397         Объявляет — const dtLink& Link = NavMesh->getLink(Tile, LinkIdx);
3398         Записывает в LinkIdx значение Link.next
3402     Объявляет — const int32 UsedLinksInTile = UsedBaseLinks + UsedDynamicLinks;
3403     Обновляет TotalBaseLinksAllocated операцией += с Header->maxLinkCount
3404     Обновляет TotalLinksUsed операцией += с UsedLinksInTile
3405     Записывает в MaxPreAllocatedLinksInAnyTile значение FMath::Max(MaxPreAllocatedLinksInAnyTile, (int32)Header->maxLinkCount)
3408     Обновляет TotalDynamicLinks операцией += с UsedDynamicLinks
3409     Если (UsedDynamicLinks > 0)
3411       Операция — TilesWithDynamic++
3412       Записывает в MaxDynamicInTile значение FMath::Max(MaxDynamicInTile, UsedDynamicLinks)
3416     Обновляет TotalLinksPerPolySum операцией += с UsedLinksInTile
3417     Обновляет TotalPolyCountForAvg операцией += с Header->polyCount
3420     Объявляет — const float Utilization = Header->maxLinkCount > 0 ? (float)UsedBaseLinks / Header->maxLinkCount : 0.0f;
3422     Объявляет — const int32 BucketIdx = FMath::Clamp((int32)(Utilization * 10.0f), 0, UtilBuckets - 1);
3423     Операция — UtilBucketCount[BucketIdx]++
3425     Если (Header->bvNodeCount > 0)
3427       Операция — TilesWithBvTree++
3429     Иначе
3431       Операция — TilesWithoutBvTree++
3434     Записывает в MinPolysPerTile значение FMath::Min(MinPolysPerTile, (int32)Header->polyCount)
3435     Записывает в MaxPolysPerTile значение FMath::Max(MaxPolysPerTile, (int32)Header->polyCount)
3438     Цикл — for (int32 Bucket = 0; Bucket < NumBuckets; ++Bucket)
3440       Если ((int32)Header->polyCount <= BucketMaxPolys[Bucket])
3442         Операция — BucketTileCount[Bucket]++
3443         Обновляет BucketTotalBytes[Bucket] операцией += с TileLayout.TileSize
3444         Обновляет BucketBvTreeBytes[Bucket] операцией += с TileLayout.BvTreeSize
3445         Обновляет BucketDetailBytes[Bucket] операцией += с TileLayout.DetailMeshesSize + TileLayout.DetailVertsSize + TileLayout.DetailTrisSize
3447         Выходит из ближайшего цикла или switch — break;
3452   Если (TotalActiveTiles == 0)
3454     Вызывает UE_LOGF(LogNavigation, Display, "%ls: No active tiles.", *GetName())
3455     Завершает вызов без значения
3459   Объявляет — const uint64 TilePoolBytes = (uint64)MaxTiles * sizeof(dtMeshTile);
3460   Объявляет — const uint64 LookupTableBytes = (uint64)FMath::Max(1u, dtNextPow2(static_cast<unsigned int>(MaxTiles) / 4)) * sizeof(dtMeshTile*);
3464   Объявляет — constexpr float ToKB = 1.0f / 1024.0f;
3465   Объявляет — constexpr float ToMB = 1.0f / (1024.0f * 1024.0f);
3467   Вызывает UE_LOGF(LogNavigation, Display, "=======================================================================================================")
3468   Вызывает UE_LOGF(LogNavigation, Display, "  NavMesh Memory Report: %ls", *GetName())
3469   Вызывает UE_LOGF(LogNavigation, Display, "=======================================================================================================")
3470   Вызывает UE_LOGF(LogNavigation, Display, "  Max tiles (pool):    %d", MaxTiles)
3471   Вызывает UE_LOGF(LogNavigation, Display, "  Active tiles:        %d", TotalActiveTiles)
3472   Вызывает UE_LOGF(LogNavigation, Display, "  Pool utilization:    %.1f%%", 100.0f * (float)TotalActiveTiles / FMath::Max(MaxTiles, 1.f))
3474   Вызывает UE_LOGF(LogNavigation, Display, "")
3477   Вызывает UE_LOGF(LogNavigation, Display, "--- Overall Memory ---")
3478   Вызывает UE_LOGF(LogNavigation, Display, "  Tile data total:     %10llu bytes  (%.2f MB)", TotalTileDataBytes, (float)TotalTileDataBytes * ToMB)
3479   Вызывает UE_LOGF(LogNavigation, Display, "  Tile pool structs:   %10llu bytes  (%.2f MB)", TilePoolBytes, (float)TilePoolBytes * ToMB)
3480   Вызывает UE_LOGF(LogNavigation, Display, "  Lookup table:        %10llu bytes  (%.2f MB)", LookupTableBytes, (float)LookupTableBytes * ToMB)
3481   Вызывает UE_LOGF(LogNavigation, Display, "  TOTAL:               %10llu bytes  (%.2f MB)", (TotalTileDataBytes + TilePoolBytes + LookupTableBytes), (float)(TotalTileDataBytes + TilePoolBytes + LookupTableBytes) * ToMB)
3484   Вызывает UE_LOGF(LogNavigation, Display, "")
3487   Вызывает UE_LOGF(LogNavigation, Display, "--- Per-Section Breakdown (tile data only) ---")
3488   Вызывает UE_LOGF(LogNavigation, Display, "  %-20s %9s %7s %6s    %s", "Section", "Bytes", "MB", "%", "Description")
3491   Объявляет — auto LogSection = [&](const char* Name, uint64 Bytes, const char* Desc) { const float Pct = TotalTileDataBytes > 0 ? 100.0f * (float)Bytes / (float)TotalTileDataBytes : 0.0f; UE_LOGF(LogNavigation, Display, "  %-20s %9llu %7.2f %6.1f%%   %s", Name, Bytes, (float)Bytes * ToMB, Pct, Desc); };
3500   Вызывает LogSection("Header", TotalHeaderBytes, "")
3501   Вызывает LogSection("Vertices", TotalVertBytes, TCHAR_TO_ANSI(*FString::Printf(TEXT("%d verts, %d bytes/vert"), TotalVertCount, TotalVertCount > 0 ? (int32)(TotalVertBytes / TotalVertCount) : 0)))
3503   Вызывает LogSection("Polygons", TotalPolyBytes, TCHAR_TO_ANSI(*FString::Printf(TEXT("%d polys"), TotalPolyCount)))
3504   Вызывает LogSection("Links", TotalLinkBytes, TCHAR_TO_ANSI(*FString::Printf(TEXT("%d max links allocated"), TotalLinkCount)))
3505   Вызывает LogSection("Detail Meshes", TotalDetailMeshBytes, "")
3506   Вызывает LogSection("Detail Verts", TotalDetailVertBytes, TCHAR_TO_ANSI(*FString::Printf(TEXT("%d detail verts"), TotalDetailVertCount)))
3507   Вызывает LogSection("Detail Tris", TotalDetailTriBytes, TCHAR_TO_ANSI(*FString::Printf(TEXT("%d detail tris"), TotalDetailTriCount)))
3508   Вызывает LogSection("BV Tree", TotalBvTreeBytes, TCHAR_TO_ANSI(*FString::Printf(TEXT("%d nodes, %d/%d tiles have BV tree"), TotalBvNodeCount, TilesWithBvTree, TotalActiveTiles)))
3509   Вызывает LogSection("OffMesh Cons", TotalOffMeshConBytes, TCHAR_TO_ANSI(*FString::Printf(TEXT("%d connections"), TotalOffMeshConCount)))
3510   Вызывает LogSection("OffMesh Segs", TotalOffMeshSegBytes, "")
3511   Вызывает LogSection("Clusters", TotalClusterBytes, "")
3512   Вызывает LogSection("PolyClusters", TotalPolyClusterBytes, "")
3513   Вызывает UE_LOGF(LogNavigation, Display, "")
3516   Вызывает UE_LOGF(LogNavigation, Display, "--- Per-Tile Statistics ---")
3517   Объявляет — const uint64 AvgTileBytes = TotalTileDataBytes / TotalActiveTiles;
3518   Вызывает UE_LOGF(LogNavigation, Display, "  Avg tile data size:  %llu bytes (%.4f MB)", AvgTileBytes, (float)AvgTileBytes * ToMB)
3519   Вызывает UE_LOGF(LogNavigation, Display, "  Min polys/tile:      %d", MinPolysPerTile)
3520   Вызывает UE_LOGF(LogNavigation, Display, "  Max polys/tile:      %d", MaxPolysPerTile)
3521   Вызывает UE_LOGF(LogNavigation, Display, "  Avg polys/tile:      %.1f", (float)TotalPolyCount / (float)TotalActiveTiles)
3522   Вызывает UE_LOGF(LogNavigation, Display, "")
3525   Вызывает UE_LOGF(LogNavigation, Display, "--- Tile Distribution by Poly Count ---")
3526   Вызывает UE_LOGF(LogNavigation, Display, "  %-16s %6s %6s     %9s  %10s  %10s  %10s   %10s  %10s", "Polys", "Tiles", "%", "Total KB", "Total MB", "BvTree KB", "BvTree MB", "Detail KB", "Detail MB")
3530   Цикл — for (int32 Bucket = 0; Bucket < NumBuckets; ++Bucket)
3532     Если (BucketTileCount[Bucket] == 0)
3534       Переходит к следующей итерации — continue;
3537     Объявляет — const float TilePercentage = 100.0f * (float)BucketTileCount[Bucket] / (float)TotalActiveTiles;
3538     Вызывает UE_LOGF(LogNavigation, Display, "  %-16hs %6d %6.1f%%     %9.1f  %10.2f  %10.1f  %10.2f   %10.1f  %10.2f", BucketLabels[Bucket], BucketTileCount[Bucket], TilePercentage, (float)BucketTotalBytes[Bucket] * ToKB, (float)BucketTotalBytes[Bucket] * ToMB, (float)BucketBvTreeBytes[Bucket] * ToKB, (float)BucketBvTreeBytes[Bucket] * ToMB, (float)BucketDetailBytes[Bucket] * ToKB, (float)BucketDetailBytes[Bucket] * ToMB)
3550   Вызывает UE_LOGF(LogNavigation, Display, "")
3553   Объявляет — const uint64 TotalAllocated = TotalBaseLinksAllocated + TotalDynamicLinks;
3554   Вызывает UE_LOGF(LogNavigation, Display, "--- Link Utilization Analysis ---")
3555   Вызывает UE_LOGF(LogNavigation, Display, "  Base pool allocated:   %llu links", TotalBaseLinksAllocated)
3556   Вызывает UE_LOGF(LogNavigation, Display, "  Dynamic used:        %llu links", TotalDynamicLinks)
3557   Вызывает UE_LOGF(LogNavigation, Display, "  Total allocated:       %llu links", TotalAllocated)
3558   Вызывает UE_LOGF(LogNavigation, Display, "  Links actually used:   %llu (%.1f%%)", TotalLinksUsed, 100.0f * (float)TotalLinksUsed / (float)FMath::Max((uint64)1, TotalAllocated))
3560   Объявляет — const uint64 WastedLinks = TotalAllocated > TotalLinksUsed ? TotalAllocated - TotalLinksUsed : 0;
3563   Вызывает UE_LOGF(LogNavigation, Display, "  Wasted links:          %llu (%.2f MB)", WastedLinks, (float)WastedLinks * (float)sizeof(dtLink) * ToMB)
3566   Вызывает UE_LOGF(LogNavigation, Display, "  Max preallocated links in any tile: %d", MaxPreAllocatedLinksInAnyTile)
3568   Если (TotalPolyCountForAvg > 0)
3570     Вызывает UE_LOGF(LogNavigation, Display, "  Links per poly:        avg=%.2f", (float)TotalLinksPerPolySum / (float)TotalPolyCountForAvg)
3574   Вызывает UE_LOGF(LogNavigation, Display, "")
3575   Вызывает UE_LOGF(LogNavigation, Display, "--- Tile Utilization Distribution ---")
3576   Вызывает UE_LOGF(LogNavigation, Display, "  Utilization    Tiles     %%")
3577   Цикл — for (int32 i = 0; i < UtilBuckets; ++i)
3579     Если (UtilBucketCount[i] > 0)
3581       Вызывает UE_LOGF(LogNavigation, Display, "  %3d%%-%3d%%     %6d   %5.1f%%", i * 10, (i + 1) * 10, UtilBucketCount[i], 100.0f * (float)UtilBucketCount[i] / (float)TotalActiveTiles)
3587   Вызывает UE_LOGF(LogNavigation, Display, "")
3590   Вызывает UE_LOGF(LogNavigation, Display, "--- Dynamic Allocation Statistics ---")
3591   Вызывает UE_LOGF(LogNavigation, Display, "  Tiles using dynamic: %d (%.1f%%)", TilesWithDynamic, 100.0f * (float)TilesWithDynamic / (float)FMath::Max(TotalActiveTiles, 1))
3593   Вызывает UE_LOGF(LogNavigation, Display, "  Total dynamic links: %llu (%.1f%% of used links)", TotalDynamicLinks, TotalLinksUsed > 0 ? 100.0f * (float)TotalDynamicLinks / (float)TotalLinksUsed : 0.0f)
3596   Вызывает UE_LOGF(LogNavigation, Display, "  Max dynamic in tile: %d links", MaxDynamicInTile)
3597   Вызывает UE_LOGF(LogNavigation, Display, "  Dynamic memory:      %.2f MB", (float)TotalDynamicLinks * (float)sizeof(dtLink) * ToMB)
3600   Вызывает UE_LOGF(LogNavigation, Display, "=======================================================================================================")
3601   Вызывает UE_LOGF(LogNavigation, Display, "")
3603   Ветка препроцессора — #else // WITH_RECAST
3604     Вызывает UE_LOGF(LogNavigation, Display, "%ls: Recast not available.", *GetName())
```

<a id="sym-1482043"></a>

## ARecastNavMesh::DumpDetailedMemoryStats::__anon4dc8bccc0602

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3492 · function

```
ARecastNavMesh::DumpDetailedMemoryStats::__anon4dc8bccc0602(const char* Name, uint64 Bytes, const char* Desc)
```

Лямбда AST · строки 3492–3498

```
3491 Захват лямбды — [&]
3493 Объявляет — const float Pct = TotalTileDataBytes > 0 ? 100.0f * (float)Bytes / (float)TotalTileDataBytes : 0.0f;
3496 Вызывает UE_LOGF(LogNavigation, Display, "  %-20s %9llu %7.2f %6.1f%%   %s", Name, Bytes, (float)Bytes * ToMB, Pct, Desc)
```

<a id="sym-1482044"></a>

## ARecastNavMesh::GetDefaultForbiddenFlags

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3609 · function

```
uint16 ARecastNavMesh::GetDefaultForbiddenFlags() const
```

AST · строки 3609–3612

```
3611 Возвращает FPImplRecastNavMesh::GetFilterForbiddenFlags((const FRecastQueryFilter*)DefaultQueryFilter->GetImplementation())
```

<a id="sym-1482045"></a>

## ARecastNavMesh::SetDefaultForbiddenFlags

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3614 · function

```
void ARecastNavMesh::SetDefaultForbiddenFlags(uint16 ForbiddenAreaFlags)
```

AST · строки 3614–3617

```
3616 Вызывает FPImplRecastNavMesh::SetFilterForbiddenFlags((FRecastQueryFilter*)DefaultQueryFilter->GetImplementation(), ForbiddenAreaFlags)
```

<a id="sym-1482046"></a>

## ARecastNavMesh::SetMaxSimultaneousTileGenerationJobsCount

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3619 · function

```
void ARecastNavMesh::SetMaxSimultaneousTileGenerationJobsCount(int32 NewJobsCountLimit)
```

AST · строки 3619–3631

```
3621 Объявляет — const int32 NewCount = NewJobsCountLimit > 0 ? NewJobsCountLimit : 1;
3622 Если (MaxSimultaneousTileGenerationJobsCount != NewCount)
3624   Записывает в MaxSimultaneousTileGenerationJobsCount значение NewCount
3625   Если (GetGenerator() != nullptr)
3627     Объявляет — FRecastNavMeshGenerator* MyGenerator = static_cast<FRecastNavMeshGenerator*>(GetGenerator());
3628     Вызывает MyGenerator->SetMaxTileGeneratorTasks(NewCount)
```

<a id="sym-1482047"></a>

## ARecastNavMesh::FilterPolys

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3633 · function

```
bool ARecastNavMesh::FilterPolys(TArray<NavNodeRef> & PolyRefs,const FRecastQueryFilter * Filter,const UObject * QueryOwner) const
```

AST · строки 3633–3642

```
3635 Объявляет — bool bSuccess = false;
3636 Если (RecastNavMeshImpl)
3638   Записывает в bSuccess значение RecastNavMeshImpl->FilterPolys(PolyRefs, Filter, QueryOwner)
3641 Возвращает bSuccess
```

<a id="sym-1482048"></a>

## ARecastNavMesh::ApplyWorldOffset

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3644 · function

```
void ARecastNavMesh::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 3644–3653

```
3646 Если (RecastNavMeshImpl)
3648   Вызывает RecastNavMeshImpl->ApplyWorldOffset(InOffset, bWorldShift)
3651 Вызывает Super::ApplyWorldOffset(InOffset, bWorldShift)
3652 Вызывает RequestDrawingUpdate()
```

<a id="sym-1482049"></a>

## ARecastNavMesh::FillNavigationDataChunkActor

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3655 · function

```
void ARecastNavMesh::FillNavigationDataChunkActor(const FBox & QueryBounds,ANavigationDataChunkActor & DataChunkActor,FBox & OutTilesBounds) const
```

AST · строки 3655–3682

```
3657 Если (!RecastNavMeshImpl)
3659   Завершает вызов без значения
3662 Если (!ensureMsgf(QueryBounds.IsValid, TEXT("%hs QueryBounds is not valid"), __FUNCTION__))
3664   Завершает вызов без значения
3667 Вызывает UE_LOGF(LogNavigation, Verbose, "%ls Bounds pos: (%ls)  size: (%ls).", ANSI_TO_TCHAR(__FUNCTION__), *QueryBounds.GetCenter().ToString(), *QueryBounds.GetSize().ToString())
3669 Объявляет — const TArray<FBox> Boxes({ QueryBounds });
3670 Объявляет — TArray<FNavTileRef> TileRefs;
3671 Вызывает RecastNavMeshImpl->GetNavMeshTilesIn(Boxes, TileRefs)
3672 Если (!TileRefs.IsEmpty())
3675   Объявляет — URecastNavMeshDataChunk* DataChunk = NewObject<URecastNavMeshDataChunk>(&DataChunkActor);
3676   Записывает в DataChunk->NavigationDataName значение GetFName()
3677   Вызывает DataChunkActor.GetMutableNavDataChunk().Add(DataChunk)
3679   Вызывает DataChunk->GetTiles(RecastNavMeshImpl, TileRefs, SupportsRuntimeGeneration() ? EGatherTilesCopyMode::CopyDataAndCacheData : EGatherTilesCopyMode::CopyData)
3680   Вызывает DataChunk->GetTilesBounds(*RecastNavMeshImpl, TileRefs, OutTilesBounds)
```

<a id="sym-1482050"></a>

## ARecastNavMesh::OnStreamingNavDataAdded

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3684 · function

```
void ARecastNavMesh::OnStreamingNavDataAdded(ANavigationDataChunkActor & InActor)
```

AST · строки 3684–3727

```
3686 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMesh_OnStreamingNavDataAdded)
3688 Если (SupportsStreaming() && RecastNavMeshImpl)
3690   Вызывает UE_VLOG_BOX(this, LogNavigation, Log, InActor.GetBounds(), FColor::Blue, TEXT(""))
3692   Объявляет — URecastNavMeshDataChunk* NavDataChunk = GetNavigationDataChunk(InActor);
3693   Если (NavDataChunk)
3695     Вызывает AttachNavMeshDataChunk(*NavDataChunk)
3698   Если (IsWorldPartitionedDynamicNavmesh())
3701     Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
3702     Если (NavSys)
3704       Объявляет — FNavigationOctreeFilter Filter;
3705       Записывает в Filter.bIncludeGeometry значение true
3706       Записывает в Filter.bExcludeLoadedData значение true
3708       Объявляет — TArray<FNavigationOctreeElement> NavElements;
3709       Вызывает NavSys->FindElementsInNavOctree(InActor.GetBounds(), Filter, NavElements)
3711       Перебор — for (const FNavigationOctreeElement& NavElement : NavElements)
3713         Вызывает UE_VLOG_BOX(this, LogNavigation, Verbose, NavElement.Bounds.GetBox(), FColor::Orange, TEXT(""))
3715         Вызывает NavSys->AddDirtyArea( NavElement.Bounds.GetBox(), ENavigationDirtyFlag::All, [SourceElement = NavElement.Data->SourceElement] { return SourceElement; }, "Streaming data added")
```

<a id="sym-1482051"></a>

## ARecastNavMesh::OnStreamingNavDataAdded::__anon4dc8bccc0702

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3719 · function

```
ARecastNavMesh::OnStreamingNavDataAdded::__anon4dc8bccc0702
```

Лямбда AST · строки 3719–3721

```
3718 Захват лямбды — [SourceElement = NavElement.Data->SourceElement]
3720 Возвращает SourceElement
```

<a id="sym-1482052"></a>

## ARecastNavMesh::OnStreamingNavDataRemoved

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3729 · function

```
void ARecastNavMesh::OnStreamingNavDataRemoved(ANavigationDataChunkActor & InActor)
```

AST · строки 3729–3743

```
3731 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMesh_OnStreamingNavDataRemoved)
3733 Если (SupportsStreaming() && RecastNavMeshImpl)
3735   Вызывает UE_VLOG_BOX(this, LogNavigation, Log, InActor.GetBounds(), FColor::Red, TEXT(""))
3737   Объявляет — URecastNavMeshDataChunk* NavDataChunk = GetNavigationDataChunk(InActor);
3738   Если (NavDataChunk)
3740     Вызывает DetachNavMeshDataChunk(*NavDataChunk)
```

<a id="sym-1482053"></a>

## ARecastNavMesh::OnStreamingLevelAdded

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3745 · function

```
void ARecastNavMesh::OnStreamingLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 3745–3757

```
3747 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMesh_OnStreamingLevelAdded)
3749 Если (SupportsStreaming() && RecastNavMeshImpl)
3751   Объявляет — URecastNavMeshDataChunk* NavDataChunk = GetNavigationDataChunk(InLevel);
3752   Если (NavDataChunk)
3754     Вызывает AttachNavMeshDataChunk(*NavDataChunk)
```

<a id="sym-1482054"></a>

## ARecastNavMesh::AttachNavMeshDataChunk

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3759 · function

```
void ARecastNavMesh::AttachNavMeshDataChunk(URecastNavMeshDataChunk & NavDataChunk)
```

AST · строки 3759–3767

```
3761 Объявляет — const TArray<FNavTileRef> AttachedIndices = NavDataChunk.AttachTiles(*this);
3762 Если (AttachedIndices.Num() > 0)
3764   Вызывает InvalidateAffectedPaths(AttachedIndices)
3765   Вызывает RequestDrawingUpdate()
```

<a id="sym-1482055"></a>

## ARecastNavMesh::OnStreamingLevelRemoved

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3769 · function

```
void ARecastNavMesh::OnStreamingLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 3769–3781

```
3771 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMesh_OnStreamingLevelRemoved)
3773 Если (SupportsStreaming() && RecastNavMeshImpl)
3775   Объявляет — URecastNavMeshDataChunk* NavDataChunk = GetNavigationDataChunk(InLevel);
3776   Если (NavDataChunk)
3778     Вызывает DetachNavMeshDataChunk(*NavDataChunk)
```

<a id="sym-1482056"></a>

## ARecastNavMesh::GetWorldPartitionNavigationDataBuilderOverlap

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3784 · function

```
double ARecastNavMesh::GetWorldPartitionNavigationDataBuilderOverlap() const
```

AST · строки 3784–3787

```
3786 Возвращает TileSizeUU
```

<a id="sym-1482057"></a>

## ARecastNavMesh::DetachNavMeshDataChunk

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3790 · function

```
void ARecastNavMesh::DetachNavMeshDataChunk(URecastNavMeshDataChunk & NavDataChunk)
```

AST · строки 3790–3798

```
3792 Объявляет — const TArray<FNavTileRef> DetachedIndices = NavDataChunk.DetachTiles(*this);
3793 Если (DetachedIndices.Num() > 0)
3795   Вызывает InvalidateAffectedPaths(DetachedIndices)
3796   Вызывает RequestDrawingUpdate()
```

<a id="sym-1482058"></a>

## ARecastNavMesh::AdjustLocationWithFilter

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3800 · function

```
bool ARecastNavMesh::AdjustLocationWithFilter(const FVector & StartLoc,FVector & OutAdjustedLocation,const FNavigationQueryFilter & Filter,const UObject * QueryOwner) const
```

AST · строки 3800–3834

```
3802 Если (HasValidNavmesh() == false)
3804   Возвращает false
3807 Вызывает INITIALIZE_NAVQUERY(NavQuery, Filter.GetMaxSearchNodes())
3809 Объявляет — const FVector NavExtent = GetModifiedQueryExtent(GetDefaultQueryExtent());
3810 Объявляет — const FVector::FReal Extent[3] = { NavExtent.X, NavExtent.Z, NavExtent.Y };
3812 Объявляет — const dtQueryFilter* QueryFilter = ((const FRecastQueryFilter*)(Filter.GetImplementation()))->GetAsDetourQueryFilter();
3813 Вызывает ensure(QueryFilter)
3815 Объявляет — FVector RecastStart = Unreal2RecastPoint(StartLoc);
3816 Объявляет — FVector RecastAdjustedPoint = Unreal2RecastPoint(StartLoc);
3817 Объявляет — NavNodeRef StartPolyID = INVALID_NAVNODEREF;
3818 Вызывает NavQuery.findNearestPoly(&RecastStart.X, Extent, QueryFilter, &StartPolyID, &RecastAdjustedPoint.X)
3820 Если (FVector::DistSquared(RecastStart, RecastAdjustedPoint) < KINDA_SMALL_NUMBER)
3822   Записывает в OutAdjustedLocation значение StartLoc
3823   Возвращает false
3825 Иначе
3827   Записывает в OutAdjustedLocation значение Recast2UnrealPoint(RecastAdjustedPoint)
3831   Обновляет OutAdjustedLocation операцией += с (OutAdjustedLocation - StartLoc).GetSafeNormal() * 0.1f
3832   Возвращает true
```

<a id="sym-1482059"></a>

## ARecastNavMesh::FindPath

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3836 · function

```
FPathFindingResult ARecastNavMesh::FindPath(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query)
```

AST · строки 3836–3896

```
3838 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastPathfinding)
3839 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Pathfinding)
3841 Объявляет — const ANavigationData* Self = Query.NavData.Get();
3842 Если (Self == nullptr)
3844   Возвращает ENavigationQueryResult::Error
3847 Вызывает check(Cast<const ARecastNavMesh>(Self))
3848 Объявляет — const ARecastNavMesh* RecastNavMesh = (const ARecastNavMesh*)Self;
3849 Если (RecastNavMesh->RecastNavMeshImpl == nullptr)
3851   Возвращает ENavigationQueryResult::Error
3854 Объявляет — FPathFindingResult Result(ENavigationQueryResult::Error);
3856 Объявляет — FNavigationPath* NavPath = Query.PathInstanceToFill.Get();
3857 Объявляет — FNavMeshPath* NavMeshPath = NavPath ? NavPath->CastPath<FNavMeshPath>() : nullptr;
3859 Если (NavMeshPath)
3861   Записывает в Result.Path значение Query.PathInstanceToFill
3862   Вызывает NavMeshPath->ResetForRepath()
3864 Иначе
3866   Записывает в Result.Path значение Self->CreatePathInstance<FNavMeshPath>(Query)
3867   Записывает в NavPath значение Result.Path.Get()
3868   Записывает в NavMeshPath значение NavPath ? NavPath->CastPath<FNavMeshPath>() : nullptr
3871 Объявляет — const FNavigationQueryFilter* NavFilter = Query.QueryFilter.Get();
3872 Если (NavMeshPath && NavFilter)
3874   Вызывает NavMeshPath->ApplyFlags(Query.NavDataFlags)
3876   Объявляет — const FVector AdjustedEndLocation = NavFilter->GetAdjustedEndLocation(Query.EndLocation);
3877   Если ((Query.StartLocation - AdjustedEndLocation).IsNearlyZero() == true)
3879     Вызывает Result.Path->GetPathPoints().Reset()
3880     Вызывает Result.Path->GetPathPoints().Add(FNavPathPoint(AdjustedEndLocation))
3881     Записывает в Result.Result значение ENavigationQueryResult::Success
3883   Иначе
3885     Записывает в Result.Result значение RecastNavMesh->RecastNavMeshImpl->FindPath(Query.StartLocation, AdjustedEndLocation, Query.CostLimit, Query.bRequireNavigableEndLocation, *NavMeshPath, *NavFilter, Query.Owner.Get())
3887     Объявляет — const bool bPartialPath = Result.IsPartial();
3888     Если (bPartialPath)
3890       Записывает в Result.Result значение Query.bAllowPartialPaths ? ENavigationQueryResult::Success : ENavigationQueryResult::Fail
3895 Возвращает Result
```

<a id="sym-1482060"></a>

## ARecastNavMesh::TestPath

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3898 · function

```
bool ARecastNavMesh::TestPath(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query,int32 * NumVisitedNodes)
```

AST · строки 3898–3926

```
3900 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastTestPath)
3901 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Pathfinding)
3903 Объявляет — const ANavigationData* Self = Query.NavData.Get();
3904 Вызывает check(Cast<const ARecastNavMesh>(Self))
3906 Объявляет — const ARecastNavMesh* RecastNavMesh = (const ARecastNavMesh*)Self;
3907 Если (Self == NULL || RecastNavMesh->RecastNavMeshImpl == NULL)
3909   Возвращает false
3912 Объявляет — bool bPathExists = true;
3914 Объявляет — const FNavigationQueryFilter* NavFilter = Query.QueryFilter.Get();
3915 Если (NavFilter)
3917   Объявляет — const FVector AdjustedEndLocation = NavFilter->GetAdjustedEndLocation(Query.EndLocation);
3918   Если ((Query.StartLocation - AdjustedEndLocation).IsNearlyZero() == false)
3920     Объявляет — ENavigationQueryResult::Type Result = RecastNavMesh->RecastNavMeshImpl->TestPath(Query.StartLocation, AdjustedEndLocation, Query.bRequireNavigableEndLocation, *NavFilter, Query.Owner.Get(), NumVisitedNodes);
3921     Записывает в bPathExists значение (Result == ENavigationQueryResult::Success)
3925 Возвращает bPathExists
```

<a id="sym-1482061"></a>

## ARecastNavMesh::TestHierarchicalPath

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3928 · function

```
bool ARecastNavMesh::TestHierarchicalPath(const FNavAgentProperties & AgentProperties,const FPathFindingQuery & Query,int32 * NumVisitedNodes)
```

AST · строки 3928–3979

```
3930 Объявляет — const ANavigationData* Self = Query.NavData.Get();
3931 Вызывает check(Cast<const ARecastNavMesh>(Self))
3933 Объявляет — const ARecastNavMesh* RecastNavMesh = (const ARecastNavMesh*)Self;
3934 Если (Self == nullptr || RecastNavMesh->RecastNavMeshImpl == nullptr || RecastNavMesh->RecastNavMeshImpl->DetourNavMesh == nullptr)
3936   Возвращает false
3939 Объявляет — const bool bCanUseHierachicalPath = (Query.QueryFilter == RecastNavMesh->GetDefaultQueryFilter());
3940 Объявляет — bool bPathExists = true;
3942 Объявляет — const FNavigationQueryFilter* NavFilter = Query.QueryFilter.Get();
3943 Если (NavFilter)
3945   Объявляет — const FVector AdjustedEndLocation = NavFilter->GetAdjustedEndLocation(Query.EndLocation);
3946   Если ((Query.StartLocation - AdjustedEndLocation).IsNearlyZero() == false)
3948     Объявляет — bool bUseFallbackSearch = false;
3949     Если (bCanUseHierachicalPath)
3951       Ветка препроцессора — #if WITH_NAVMESH_CLUSTER_LINKS
3952         Объявляет — ENavigationQueryResult::Type Result = RecastNavMesh->RecastNavMeshImpl->TestClusterPath(Query.StartLocation, AdjustedEndLocation, NumVisitedNodes);
3953         Записывает в bPathExists значение (Result == ENavigationQueryResult::Success)
3955         Если (Result == ENavigationQueryResult::Error)
3957           Записывает в bUseFallbackSearch значение true
3959         Ветка препроцессора — #else
3960           Вызывает UE_LOGF(LogNavigation, Error, "Navmesh requires generation of clusters for hierarchical path. Set WITH_NAVMESH_CLUSTER_LINKS to 1 to generate them.")
3961           Записывает в bPathExists значение false
3964     Иначе
3966       Вызывает UE_LOGF(LogNavigation, Log, "Hierarchical path finding test failed: filter doesn't match!")
3967       Записывает в bUseFallbackSearch значение true
3970     Если (bUseFallbackSearch)
3972       Объявляет — ENavigationQueryResult::Type Result = RecastNavMesh->RecastNavMeshImpl->TestPath(Query.StartLocation, AdjustedEndLocation, Query.bRequireNavigableEndLocation, *NavFilter, Query.Owner.Get(), NumVisitedNodes);
3973       Записывает в bPathExists значение (Result == ENavigationQueryResult::Success)
3978 Возвращает bPathExists
```

<a id="sym-1482062"></a>

## ARecastNavMesh::NavMeshRaycast

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3981 · function

```
bool ARecastNavMesh::NavMeshRaycast(const ANavigationData * Self,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FSharedConstNavQueryFilter QueryFilter,const UObject * QueryOwner,FRaycastResult & Result)
```

AST · строки 3981–3996

```
3983 Вызывает check(Cast<const ARecastNavMesh>(Self))
3985 Объявляет — const ARecastNavMesh* RecastNavMesh = (const ARecastNavMesh*)Self;
3986 Если (Self == NULL || RecastNavMesh->RecastNavMeshImpl == NULL)
3988   Записывает в HitLocation значение RayStart
3989   Возвращает true
3992 Вызывает RecastNavMesh->RecastNavMeshImpl->Raycast(RayStart, RayEnd, RecastNavMesh->GetRightFilterRef(QueryFilter), QueryOwner, Result)
3993 Записывает в HitLocation значение Result.HasHit() ? (RayStart + (RayEnd - RayStart) * Result.HitTime) : RayEnd
3995 Возвращает Result.HasHit()
```

<a id="sym-1482063"></a>

## ARecastNavMesh::NavMeshRaycast

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 3998 · function

```
bool ARecastNavMesh::NavMeshRaycast(const ANavigationData * Self,NavNodeRef RayStartNode,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FSharedConstNavQueryFilter QueryFilter,const UObject * Querier)
```

Возвращает результат NavMeshRaycast с аргументами Self, RayStartNode, RayStart, RayEnd, HitLocation, nullptr, QueryFilter, Querier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3998–4001

```
4000 Возвращает NavMeshRaycast(Self, RayStartNode, RayStart, RayEnd, HitLocation, nullptr, QueryFilter, Querier)
```

<a id="sym-1482064"></a>

## ARecastNavMesh::NavMeshRaycast

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4003 · function

```
bool ARecastNavMesh::NavMeshRaycast(const ANavigationData * Self,NavNodeRef RayStartNode,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FNavigationRaycastAdditionalResults * AdditionalResults,FSharedConstNavQueryFilter QueryFilter,const UObject * QueryOwner)
```

AST · строки 4003–4027

```
4005 Вызывает check(Cast<const ARecastNavMesh>(Self))
4007 Объявляет — const ARecastNavMesh* RecastNavMesh = (const ARecastNavMesh*)Self;
4008 Если (Self == NULL || RecastNavMesh->RecastNavMeshImpl == NULL)
4010   Записывает в HitLocation значение RayStart
4011   Если (AdditionalResults)
4013     Записывает в AdditionalResults->bIsRayEndInCorridor значение false
4015   Возвращает true
4018 Объявляет — FRaycastResult Result;
4019 Вызывает RecastNavMesh->RecastNavMeshImpl->Raycast(RayStart, RayEnd, RecastNavMesh->GetRightFilterRef(QueryFilter), QueryOwner, Result, RayStartNode)
4021 Записывает в HitLocation значение Result.HasHit() ? (RayStart + (RayEnd - RayStart) * Result.HitTime) : RayEnd
4022 Если (AdditionalResults)
4024   Записывает в AdditionalResults->bIsRayEndInCorridor значение Result.bIsRaycastEndInCorridor
4026 Возвращает Result.HasHit()
```

<a id="sym-1482065"></a>

## ARecastNavMesh::BatchRaycast

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4029 · function

```
void ARecastNavMesh::BatchRaycast(TArray<FNavigationRaycastWork> & Workload,FSharedConstNavQueryFilter Filter,const UObject * Querier) const
```

AST · строки 4029–4083

```
4031 Если (RecastNavMeshImpl == NULL || Workload.Num() == 0 || RecastNavMeshImpl->DetourNavMesh == NULL)
4033   Завершает вызов без значения
4036 Объявляет — const FNavigationQueryFilter& FilterToUse = GetRightFilterRef(Filter);
4038 Объявляет — FRecastSpeciaLinkFilter LinkFilter(FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld()), Querier);
4039 Вызывает INITIALIZE_NAVQUERY_WLINKFILTER(NavQuery, FilterToUse.GetMaxSearchNodes(), LinkFilter)
4040 Объявляет — const dtQueryFilter* QueryFilter = ((const FRecastQueryFilter*)(FilterToUse.GetImplementation()))->GetAsDetourQueryFilter();
4042 Если (QueryFilter == NULL)
4044   Вызывает UE_VLOG(this, LogNavigation, Warning, TEXT("FPImplRecastNavMesh::FindPath failing due to QueryFilter == NULL"))
4045   Завершает вызов без значения
4048 Объявляет — const FVector NavExtent = GetModifiedQueryExtent(GetDefaultQueryExtent());
4049 Объявляет — const FVector::FReal Extent[3] = { NavExtent.X, NavExtent.Z, NavExtent.Y };
4051 Перебор — for (FNavigationRaycastWork& WorkItem : Workload)
4053   Объявляет — ARecastNavMesh::FRaycastResult RaycastResult;
4055   Объявляет — const FVector RecastStart = Unreal2RecastPoint(WorkItem.RayStart);
4056   Объявляет — const FVector RecastEnd = Unreal2RecastPoint(WorkItem.RayEnd);
4058   Объявляет — NavNodeRef StartNode = INVALID_NAVNODEREF;
4059   Вызывает NavQuery.findNearestContainingPoly(&RecastStart.X, Extent, QueryFilter, &StartNode, NULL)
4061   Если (StartNode != INVALID_NAVNODEREF)
4063     Объявляет — FVector::FReal RecastHitNormal[3];
4065     Объявляет — const dtStatus RaycastStatus = NavQuery.raycast(StartNode, &RecastStart.X, &RecastEnd.X , QueryFilter, &RaycastResult.HitTime, RecastHitNormal , RaycastResult.CorridorPolys, &RaycastResult.CorridorPolysCount, RaycastResult.GetMaxCorridorSize());
4069     Если (dtStatusSucceed(RaycastStatus))
4071       Если (RaycastResult.HasHit())
4073         Записывает в WorkItem.bDidHit значение true
4074         Записывает в WorkItem.HitLocation значение FNavLocation(WorkItem.RayStart + (WorkItem.RayEnd - WorkItem.RayStart) * RaycastResult.HitTime, RaycastResult.GetLastNodeRef())
4076       Иначе
4078         Записывает в WorkItem.bIsRayEndInCorridor значение RaycastResult.bIsRaycastEndInCorridor
```

<a id="sym-1482066"></a>

## ARecastNavMesh::IsSegmentOnNavmesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4085 · function

```
bool ARecastNavMesh::IsSegmentOnNavmesh(const FVector & SegmentStart,const FVector & SegmentEnd,FSharedConstNavQueryFilter Filter,const UObject * QueryOwner) const
```

AST · строки 4085–4091

```
4087 Объявляет — FVector HitLocation;
4088 Объявляет — FRaycastResult Result;
4089 Объявляет — const bool bDidHit = NavMeshRaycast(this, SegmentStart, SegmentEnd, HitLocation, Filter, QueryOwner, Result);
4090 Возвращает Result.bIsRaycastEndInCorridor && !bDidHit
```

<a id="sym-1482067"></a>

## ARecastNavMesh::FindStraightPath

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4093 · function

```
bool ARecastNavMesh::FindStraightPath(const FVector & StartLoc,const FVector & EndLoc,const TArray<NavNodeRef> & PathCorridor,TArray<FNavPathPoint> & PathPoints,TArray<FNavLinkId> * CustomLinks) const
```

AST · строки 4093–4096

```
4095 Возвращает RecastNavMeshImpl && RecastNavMeshImpl->FindStraightPath(StartLoc, EndLoc, PathCorridor, PathPoints, CustomLinks)
```

<a id="sym-1482068"></a>

## ARecastNavMesh::DebugPathfinding

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4098 · function

```
int32 ARecastNavMesh::DebugPathfinding(const FPathFindingQuery & Query,TArray<FRecastDebugPathfindingData> & Steps)
```

AST · строки 4098–4117

```
4100 Объявляет — int32 NumSteps = 0;
4102 Объявляет — const ANavigationData* Self = Query.NavData.Get();
4103 Вызывает check(Cast<const ARecastNavMesh>(Self))
4105 Объявляет — const ARecastNavMesh* RecastNavMesh = (const ARecastNavMesh*)Self;
4106 Если (Self == NULL || RecastNavMesh->RecastNavMeshImpl == NULL)
4108   Возвращает false
4111 Если ((Query.StartLocation - Query.EndLocation).IsNearlyZero() == false)
4113   Записывает в NumSteps значение RecastNavMesh->RecastNavMeshImpl->DebugPathfinding(Query.StartLocation, Query.EndLocation, Query.CostLimit, Query.bRequireNavigableEndLocation, *(Query.QueryFilter.Get()), Query.Owner.Get(), Steps)
4116 Возвращает NumSteps
```

<a id="sym-1482069"></a>

## ARecastNavMesh::UpdateNavVersion

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4119 · function

```
void ARecastNavMesh::UpdateNavVersion()
```

Выполняет присваивание NavMeshVersion из NAVMESHVER_LATEST. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4119–4122

```
4121 Записывает в NavMeshVersion значение NAVMESHVER_LATEST
```

<a id="sym-1482070"></a>

## ARecastNavMesh::CanUpdateNavMeshInEditor

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4126 · function

```
bool ARecastNavMesh::CanUpdateNavMeshInEditor() const
```

AST · строки 4126–4136

```
4128 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
4129 Если (!HasAnyFlags(RF_ClassDefaultObject) && NavSys && NavSys->GetIsAutoUpdateEnabled())
4132   Возвращает true
4135 Возвращает false
```

<a id="sym-1482071"></a>

## ARecastNavMesh::PostEditChangeChainProperty

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4138 · function

```
void ARecastNavMesh::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 4138–4219

```
4140 Объявляет — static const FName NAME_Generation = FName("Generation");
4141 Объявляет — static const FName NAME_NavMeshResolutionParams = FName("NavMeshResolutionParams");
4143 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
4145 Если (PropertyChangedChainEvent.Property != NULL)
4147   Объявляет — FName CategoryName = FObjectEditorUtils::GetCategoryFName(PropertyChangedChainEvent.Property);
4150   Объявляет — FProperty* MemberProperty = nullptr;
4152   Объявляет — const FEditPropertyChain::TDoubleLinkedListNode* PropertyNode = PropertyChangedChainEvent.PropertyChain.GetActiveMemberNode();
4153   Если (PropertyNode)
4155     Записывает в MemberProperty значение PropertyNode->GetValue()
4156     Если (MemberProperty)
4158       Записывает в CategoryName значение FObjectEditorUtils::GetCategoryFName(MemberProperty)
4162   Если (CategoryName == NAME_Generation)
4164     Объявляет — static const FName NAME_NavLinkJumpConfigs = GET_MEMBER_NAME_CHECKED(ARecastNavMesh, NavLinkJumpConfigs);
4166     Объявляет — const FName PropName = PropertyChangedChainEvent.Property->GetFName();
4167     Объявляет — bool bRebuild = false;
4169     Если (PropName == GET_MEMBER_NAME_CHECKED(FNavMeshResolutionParam, CellSize))
4171       Объявляет — const int32 ChangedIndex = PropertyChangedChainEvent.GetArrayIndex(NAME_NavMeshResolutionParams.ToString());
4172       Если (ChangedIndex != INDEX_NONE)
4174         Объявляет — float& RefCellSize = NavMeshResolutionParams[ChangedIndex].CellSize;
4175         Записывает в RefCellSize значение UE::NavMesh::Private::GetClampedCellSize(RefCellSize)
4177         Записывает в TileSizeUU значение UE::NavMesh::Private::GetClampedTileSizeUU(TileSizeUU, RefCellSize, AgentRadius)
4180         Объявляет — const float RefCellCount = FMath::TruncToFloat( TileSizeUU / RefCellSize);
4181         Записывает в TileSizeUU значение RefCellCount * RefCellSize
4184         Цикл — for (uint8 Index = 0; Index < (uint8)ENavigationDataResolution::MAX; Index++)
4186           Если (Index != ChangedIndex)
4188             Объявляет — float& ResolutionCellSize = NavMeshResolutionParams[Index].CellSize;
4189             Объявляет — const int32 ResolutionCellCount = FMath::RoundToInt(TileSizeUU / ResolutionCellSize);
4190             Записывает в ResolutionCellSize значение UE::NavMesh::Private::GetClampedCellSize(TileSizeUU / (float)ResolutionCellCount)
4194         Записывает в bRebuild значение true
4197     Иначе
4197       Если (PropName == GET_MEMBER_NAME_CHECKED(FNavMeshResolutionParam, CellHeight))
4199         Записывает в bRebuild значение true
4201       Иначе
4201         Если (MemberProperty && (MemberProperty->GetFName() == NAME_NavLinkJumpConfigs))
4203           Записывает в bRebuild значение true
4206     Если (bRebuild)
4209       Вызывает FillConfig(NavDataConfig)
4211       Если (CanUpdateNavMeshInEditor() && PropName != GET_MEMBER_NAME_CHECKED(ARecastNavMesh, MaxSimultaneousTileGenerationJobsCount))
4214         Вызывает RebuildAll()
```

<a id="sym-1482072"></a>

## ARecastNavMesh::PostEditChangeProperty

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4221 · function

```
void ARecastNavMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 4221–4297

```
4223 Объявляет — static const FName NAME_Generation = FName("Generation");
4224 Объявляет — static const FName NAME_Display = FName("Display");
4225 Объявляет — static const FName NAME_RuntimeGeneration = FName("RuntimeGeneration");
4226 Объявляет — static const FName NAME_TileNumberHardLimit = GET_MEMBER_NAME_CHECKED(ARecastNavMesh, TileNumberHardLimit);
4227 Объявляет — static const FName NAME_Query = FName("Query");
4229 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
4231 Если (PropertyChangedEvent.Property != NULL)
4233   Объявляет — const FName CategoryName = FObjectEditorUtils::GetCategoryFName(PropertyChangedEvent.Property);
4234   Если (CategoryName == NAME_Generation)
4236     Объявляет — const FName PropName = PropertyChangedEvent.Property->GetFName();
4238     Если (PropName == GET_MEMBER_NAME_CHECKED(ARecastNavMesh, AgentRadius))
4246       Вызывает UE_LOGF(LogNavigation, Warning, "Changing AgentRadius directly on RecastNavMesh instance is unsupported. Please use Project Settings > NavigationSystem > SupportedAgents to change AgentRadius")
4248     Иначе
4248       Если (PropName == GET_MEMBER_NAME_CHECKED(ARecastNavMesh, TileSizeUU))
4250         Вызывает SetCellSize(ENavigationDataResolution::Default, UE::NavMesh::Private::GetClampedCellSize(GetCellSize(ENavigationDataResolution::Default)))
4251         Записывает в TileSizeUU значение UE::NavMesh::Private::GetClampedTileSizeUU(TileSizeUU, GetCellSize(ENavigationDataResolution::Default), AgentRadius)
4254         Цикл — for (uint8 Index = 0; Index < (uint8)ENavigationDataResolution::MAX; Index++)
4256           Объявляет — const int32 CellCount = FMath::RoundToInt(TileSizeUU / GetCellSize((ENavigationDataResolution)Index));
4257           Объявляет — const float NewCellSize = UE::NavMesh::Private::GetClampedCellSize(TileSizeUU / (float)CellCount);
4258           Вызывает SetCellSize((ENavigationDataResolution)Index, NewCellSize)
4262         Вызывает FillConfig(NavDataConfig)
4264       Иначе
4264         Если (PropName == NAME_TileNumberHardLimit)
4266           Записывает в TileNumberHardLimit значение 1 << (FMath::CeilToInt(FMath::Log2(static_cast<float>(TileNumberHardLimit))))
4267           Вызывает UpdatePolyRefBitsPreview()
4270     Если (CanUpdateNavMeshInEditor() && PropName != GET_MEMBER_NAME_CHECKED(ARecastNavMesh, MaxSimultaneousTileGenerationJobsCount))
4273       Вызывает RebuildAll()
4276   Иначе
4276     Если (CategoryName == NAME_Display)
4278       Вызывает RequestDrawingUpdate()
4280     Иначе
4280       Если (PropertyChangedEvent.Property->GetFName() == NAME_RuntimeGeneration)
4285         Если (RuntimeGeneration == ERuntimeGenerationType::Static)
4287           Объявляет — const FString EngineIniFilename = FPaths::ConvertRelativePathToFull(GetDefault<UEngine>()->GetDefaultConfigFilename());
4288           Вызывает GConfig->SetString(TEXT("/Script/NavigationSystem.RecastNavMesh"), *NAME_RuntimeGeneration.ToString(), TEXT("Static"), *EngineIniFilename)
4289           Вызывает GConfig->Flush(false)
4292       Иначе
4292         Если (CategoryName == NAME_Query)
4294           Вызывает RecreateDefaultFilter()
```

<a id="sym-1482073"></a>

## ARecastNavMesh::PostEditUndo

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4299 · function

```
void ARecastNavMesh::PostEditUndo()
```

AST · строки 4299–4309

```
4303 Если (RecastNavMeshImpl == nullptr)
4305   Записывает в RecastNavMeshImpl значение new FPImplRecastNavMesh(this)
4308 Вызывает Super::PostEditUndo()
```

<a id="sym-1482074"></a>

## ARecastNavMesh::PostTransacted

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4311 · function

```
void ARecastNavMesh::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 4311–4363

```
4313 Вызывает Super::PostTransacted(TransactionEvent)
4315 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
4319   Если (CanUpdateNavMeshInEditor())
4321     Операция — struct FNavMeshGenerationPropertyNames { FNavMeshGenerationPropertyNames() { static const FName NAME_Generation = FName("Generation"); // Assume almost all matches in the "Generation" category will trigger a rebuild. for (TFieldIterator<FProperty> PropertyIt(ARecastNavMesh::StaticClass()); PropertyIt; ++PropertyIt) { const FProperty* Property = *PropertyIt; const FName CategoryName = FObjectEditorUtils::GetCategoryFName(Property); if (CategoryName != NAME_Generation) continue; const FName PropName = Property->GetFName(); if (PropName != GET_MEMBER_NAME_CHECKED(ARecastNavMesh, MaxSimultaneousTileGenerationJobsCount)) ValidProperties.Add(PropName); } } TArray<FName> ValidProperties; }
4345     Объявляет — static FNavMeshGenerationPropertyNames BuiltPropertyNames;
4347     Объявляет — const TArray<FName>& PropertiesChanged = TransactionEvent.GetChangedProperties();
4349     Объявляет — const bool bRebuildNavMesh = PropertiesChanged.ContainsByPredicate([](const FName Name) { return BuiltPropertyNames.ValidProperties.Contains(Name); });
4354     Если (bRebuildNavMesh)
4357       Вызывает FillConfig(NavDataConfig)
4359       Вызывает RebuildAll()
```

<a id="sym-1482075"></a>

## ARecastNavMesh::PostTransacted::FNavMeshGenerationPropertyNames::FNavMeshGenerationPropertyNames

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4323 · function

```
ARecastNavMesh::PostTransacted::FNavMeshGenerationPropertyNames::FNavMeshGenerationPropertyNames()
```

AST · строки 4323–4341

```
4325 Объявляет — static const FName NAME_Generation = FName("Generation");
4329 Цикл — for (TFieldIterator<FProperty> PropertyIt(ARecastNavMesh::StaticClass()); PropertyIt; ++PropertyIt)
4331   Объявляет — const FProperty* Property = *PropertyIt;
4332   Объявляет — const FName CategoryName = FObjectEditorUtils::GetCategoryFName(Property);
4333   Если (CategoryName != NAME_Generation)
4334     Переходит к следующей итерации — continue;
4336   Объявляет — const FName PropName = Property->GetFName();
4337   Если (PropName != GET_MEMBER_NAME_CHECKED(ARecastNavMesh, MaxSimultaneousTileGenerationJobsCount))
4338     Вызывает ValidProperties.Add(PropName)
```

<a id="sym-1482076"></a>

## ARecastNavMesh::PostTransacted::__anon4dc8bccc0802

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4350 · function

```
ARecastNavMesh::PostTransacted::__anon4dc8bccc0802(const FName Name)
```

Лямбда AST · строки 4350–4352

```
4349 Захват лямбды — []
4351 Возвращает BuiltPropertyNames.ValidProperties.Contains(Name)
```

<a id="sym-1482077"></a>

## ARecastNavMesh::NeedsRebuild

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4368 · function

```
bool ARecastNavMesh::NeedsRebuild() const
```

AST · строки 4368–4377

```
4370 Объявляет — bool bLooksLikeNeeded = !RecastNavMeshImpl || RecastNavMeshImpl->GetRecastMesh() == 0 || bHasNoTileData;
4371 Если (NavDataGenerator.IsValid())
4373   Возвращает bLooksLikeNeeded || NavDataGenerator->GetNumRemaningBuildTasks() > 0
4376 Возвращает bLooksLikeNeeded
```

<a id="sym-1482078"></a>

## ARecastNavMesh::SupportsRuntimeGeneration

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4379 · function

```
bool ARecastNavMesh::SupportsRuntimeGeneration() const
```

AST · строки 4379–4383

```
4382 Возвращает (RuntimeGeneration != ERuntimeGenerationType::Static) || RequiresInitialRebuild()
```

<a id="sym-1482079"></a>

## ARecastNavMesh::SupportsStreaming

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4385 · function

```
bool ARecastNavMesh::SupportsStreaming() const
```

AST · строки 4385–4390

```
4389 Возвращает (RuntimeGeneration != ERuntimeGenerationType::Dynamic) || bIsWorldPartitioned
```

<a id="sym-1482080"></a>

## ARecastNavMesh::IsWorldPartitionedDynamicNavmesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4392 · function

```
bool ARecastNavMesh::IsWorldPartitionedDynamicNavmesh() const
```

AST · строки 4392–4395

```
4394 Возвращает bIsWorldPartitioned && SupportsRuntimeGeneration()
```

<a id="sym-1482081"></a>

## ARecastNavMesh::CreateGeneratorInstance

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4397 · function

```
FRecastNavMeshGenerator * ARecastNavMesh::CreateGeneratorInstance()
```

AST · строки 4397–4400

```
4399 Возвращает new FRecastNavMeshGenerator(*this)
```

<a id="sym-1482082"></a>

## ARecastNavMesh::IsUsingActiveTilesGeneration

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4402 · function

```
bool ARecastNavMesh::IsUsingActiveTilesGeneration(const UNavigationSystemV1 & NavSys) const
```

AST · строки 4402–4405

```
4404 Возвращает SupportsRuntimeGeneration() && (NavSys.IsActiveTilesGenerationEnabled() || bIsWorldPartitioned)
```

<a id="sym-1482083"></a>

## ARecastNavMesh::PostLoadPreRebuild

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4407 · function

```
void ARecastNavMesh::PostLoadPreRebuild()
```

AST с фрагментами · строки 4407–4429

```
4409 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Deprecated // If any, unregister previous generated links proxy. UnregisterGeneratedLinksProxy();
4413 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (FNavLinkGenerationJumpConfig& NavLinkJumpConfig : NavLinkJumpConfigs)
4418 Вызывает UnregisterGeneratedLinksProxy(NavLinkJumpConfig)
4420 Записывает в NavLinkJumpConfig.LinkProxy значение nullptr
4423 Если (NavLinkJumpConfig.bEnabled && NavLinkJumpConfig.LinkProxyClass.Get() != nullptr)
4426   Вызывает CreateAndRegisterJumpLinksProxy(NavLinkJumpConfig)
```

<a id="sym-1482084"></a>

## ARecastNavMesh::ConditionalConstructGenerator

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4431 · function

```
void ARecastNavMesh::ConditionalConstructGenerator()
```

AST · строки 4431–4457

```
4433 Если (NavDataGenerator.IsValid())
4435   Вызывает NavDataGenerator->CancelBuild()
4436   Вызывает NavDataGenerator.Reset()
4439 Объявляет — UWorld* World = GetWorld();
4440 Вызывает check(World)
4441 Объявляет — const bool bRequiresGenerator = SupportsRuntimeGeneration() || !World->IsGameWorld();
4442 Если (bRequiresGenerator)
4444   Объявляет — FRecastNavMeshGenerator* Generator = CreateGeneratorInstance();
4445   Если (Generator)
4447     Записывает в NavDataGenerator значение MakeShareable((FNavDataGenerator*)Generator)
4448     Вызывает Generator->Init()
4451   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
4452   Если (NavSys)
4454     Вызывает RestrictBuildingToActiveTiles(IsUsingActiveTilesGeneration(*NavSys))
```

<a id="sym-1482085"></a>

## ARecastNavMesh::IsVoxelCacheEnabled

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4459 · function

```
bool ARecastNavMesh::IsVoxelCacheEnabled()
```

AST · строки 4459–4469

```
4461 Ветка препроцессора — #if RECAST_ASYNC_REBUILDING
4464   Возвращает false
4465   Ветка препроцессора — #else
4466     Объявляет — ARecastNavMesh* DefOb = (ARecastNavMesh*)ARecastNavMesh::StaticClass()->GetDefaultObject();
4467     Возвращает DefOb && DefOb->bUseVoxelCache
```

<a id="sym-1482086"></a>

## ARecastNavMesh::GetNamedFilter

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4471 · function

```
const FRecastQueryFilter * ARecastNavMesh::GetNamedFilter(ERecastNamedFilter::Type FilterType)
```

AST · строки 4471–4475

```
4473 Вызывает check(FilterType < ERecastNamedFilter::NamedFiltersCount)
4474 Возвращает NamedFilters[FilterType]
```

<a id="sym-1482087"></a>

## ARecastNavMesh::UpdateNavObject

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4479 · function

```
void ARecastNavMesh::UpdateNavObject()
```

Передаёт управление OnNavMeshUpdate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4479–4482

```
4481 Вызывает OnNavMeshUpdate.Broadcast()
```

<a id="sym-1482088"></a>

## ARecastNavMesh::HasValidNavmesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4485 · function

```
bool ARecastNavMesh::HasValidNavmesh() const
```

AST · строки 4485–4492

```
4487 Ветка препроцессора — #if WITH_RECAST
4488   Возвращает (RecastNavMeshImpl && RecastNavMeshImpl->DetourNavMesh && RecastNavMeshImpl->DetourNavMesh->isEmpty() == false)
4489   Ветка препроцессора — #else
4490     Возвращает false
```

<a id="sym-1482089"></a>

## ARecastNavMesh::HasCompleteDataInTile

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4495 · function

```
bool ARecastNavMesh::HasCompleteDataInTile(const int32 TileX,const int32 TileY) const
```

AST · строки 4495–4509

```
4497 Вызывает check(RecastNavMeshImpl && RecastNavMeshImpl->DetourNavMesh)
4498 Объявляет — const int32 NumTiles = RecastNavMeshImpl->DetourNavMesh->getTileCountAt(TileX, TileY);
4499 Если (NumTiles <= 0)
4501   Объявляет — const bool bHasFailsafeData = bStoreEmptyTileLayers && RecastNavMeshImpl->HasTileCacheLayers(TileX, TileY);
4502   Если (!bHasFailsafeData)
4504     Возвращает false
4508 Возвращает true
```

<a id="sym-1482090"></a>

## ARecastNavMesh::HasCompleteDataInRadius

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4511 · function

```
bool ARecastNavMesh::HasCompleteDataInRadius(const FVector & TestLocation,FVector::FReal TestRadius) const
```

AST · строки 4511–4554

```
4513 Если (HasValidNavmesh() == false)
4515   Возвращает false
4518 Объявляет — const dtNavMesh* NavMesh = RecastNavMeshImpl->DetourNavMesh;
4519 Объявляет — const dtNavMeshParams* NavParams = RecastNavMeshImpl->DetourNavMesh->getParams();
4520 Объявляет — const float NavTileSize = GetTileSizeUU();
4521 Объявляет — const FVector RcNavOrigin(NavParams->orig[0], NavParams->orig[1], NavParams->orig[2]);
4523 Объявляет — const FBox RcBounds = Unreal2RecastBox(FBox::BuildAABB(TestLocation, FVector(TestRadius, TestRadius, 0)));
4524 Объявляет — const FVector RcTestLocation = Unreal2RecastPoint(TestLocation);
4526 Объявляет — const int32 MinTileX = IntCastChecked<int32>(FMath::FloorToInt((RcBounds.Min.X - RcNavOrigin.X) / NavTileSize));
4527 Объявляет — const int32 MaxTileX = IntCastChecked<int32>(FMath::CeilToInt((RcBounds.Max.X - RcNavOrigin.X) / NavTileSize));
4528 Объявляет — const int32 MinTileY = IntCastChecked<int32>(FMath::FloorToInt((RcBounds.Min.Z - RcNavOrigin.Z) / NavTileSize));
4529 Объявляет — const int32 MaxTileY = IntCastChecked<int32>(FMath::CeilToInt((RcBounds.Max.Z - RcNavOrigin.Z) / NavTileSize));
4530 Объявляет — const FVector RcTileExtent2D(NavTileSize * 0.5f, 0.f, NavTileSize * 0.5f);
4531 Объявляет — const FVector::FReal RadiusSq = FMath::Square(TestRadius);
4533 Цикл — for (int32 TileX = MinTileX; TileX <= MaxTileX; TileX++)
4535   Цикл — for (int32 TileY = MinTileY; TileY <= MaxTileY; TileY++)
4537     Объявляет — const FVector RcTileCenter( RcNavOrigin.X + ((static_cast<FVector::FReal>(TileX) + 0.5) * NavTileSize), RcTestLocation.Y, RcNavOrigin.Z + ((static_cast<FVector::FReal>(TileY) + 0.5) * NavTileSize));
4542     Объявляет — const bool bInside = FMath::SphereAABBIntersection(RcTestLocation, RadiusSq, FBox::BuildAABB(RcTileCenter, RcTileExtent2D));
4543     Если (bInside)
4545       Если (!HasCompleteDataInTile(TileX, TileY))
4547         Возвращает false
4553 Возвращает true
```

<a id="sym-1482091"></a>

## ARecastNavMesh::HasCompleteDataAroundSegment

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4556 · function

```
bool ARecastNavMesh::HasCompleteDataAroundSegment(const FVector & StartLocation,const FVector & EndLocation,FVector::FReal TestRadius) const
```

AST · строки 4556–4598

```
4558 Если (HasValidNavmesh() == false)
4560   Возвращает false
4563 Объявляет — const dtNavMeshParams* NavParams = RecastNavMeshImpl->DetourNavMesh->getParams();
4564 Объявляет — const float NavTileSize = GetTileSizeUU();
4565 Объявляет — const FVector RcNavOrigin(NavParams->orig[0], NavParams->orig[1], NavParams->orig[2]);
4567 Объявляет — FBox CapsuleBox(ForceInit);
4568 Обновляет CapsuleBox операцией += с StartLocation
4569 Обновляет CapsuleBox операцией += с EndLocation
4570 Записывает в CapsuleBox значение CapsuleBox.ExpandBy(FVector(TestRadius, TestRadius, 0))
4571 Объявляет — const FRcTileBox TileBox(CapsuleBox, RcNavOrigin, NavTileSize);
4573 Объявляет — const FVector RcStartLocation = Unreal2RecastPoint(StartLocation);
4574 Объявляет — const FVector RcEndLocation = Unreal2RecastPoint(EndLocation);
4575 Объявляет — const UE::Geometry::TSegment2<FVector::FReal> Segment (FVector2D(RcStartLocation.X, RcStartLocation.Z), FVector2D(RcEndLocation.X, RcEndLocation.Z));
4576 Объявляет — const FVector::FReal TestRadiusSquared = FMath::Square(TestRadius);
4578 Цикл — for (int32 TileX = TileBox.XMin; TileX <= TileBox.XMax; TileX++)
4580   Цикл — for (int32 TileY = TileBox.YMin; TileY <= TileBox.YMax; TileY++)
4582     Объявляет — const FVector2D RcTileMin(RcNavOrigin.X + (static_cast<float>(TileX) * NavTileSize), RcNavOrigin.Z + (static_cast<float>(TileY) * NavTileSize));
4583     Объявляет — const FBox2D RcTileAABB = FBox2D(RcTileMin, RcTileMin + FVector2D(NavTileSize, NavTileSize));
4585     Объявляет — UE::Geometry::TDistSegment2AxisAlignedBox2<FVector::FReal> SegmentTileDist(Segment, RcTileAABB);
4586     Объявляет — const FVector::FReal DistanceSquared = SegmentTileDist.GetSquared();
4587     Если (DistanceSquared <= TestRadiusSquared)
4589       Если (!HasCompleteDataInTile(TileX, TileY))
4591         Возвращает false
4597 Возвращает true
```

<a id="sym-1482092"></a>

## ARecastNavMesh::UpdateActiveTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4603 · function

```
void ARecastNavMesh::UpdateActiveTiles(const TArray<FNavigationInvokerRaw> & InvokerLocations)
```

AST · строки 4603–4771

```
4605 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ARecastNavMesh::UpdateActiveTiles)
4607 Если (HasValidNavmesh() == false)
4609   Завершает вызов без значения
4612 Объявляет — const FRecastNavMeshGenerator* MyGenerator = static_cast<FRecastNavMeshGenerator*>(GetGenerator());
4613 Если (MyGenerator == nullptr)
4615   Завершает вызов без значения
4618 Объявляет — const dtNavMeshParams* NavParams = GetRecastNavMeshImpl()->DetourNavMesh->getParams();
4619 Вызывает check(NavParams && MyGenerator)
4620 Объявляет — const FRecastBuildConfig& Config = MyGenerator->GetConfig();
4621 Объявляет — const FVector NavmeshOrigin = Recast2UnrealPoint(NavParams->orig);
4622 Объявляет — const FVector::FReal TileDim = Config.GetTileSizeUU();
4623 Если (!ensureMsgf(TileDim > 0, TEXT("TileSize can't be 0. Check the navmesh configuration.")))
4625   Завершает вызов без значения
4628 Объявляет — TSet<FIntPoint>& OldActiveSet = UpdateActiveTilesWorkingMem.OldActiveSet;
4629 Объявляет — TMap<FIntPoint, FNavMeshDirtyTileElement>& TilesInMinDistance = UpdateActiveTilesWorkingMem.TilesInMinDistanceMap;
4630 Объявляет — TSet<FIntPoint>& TilesInMaxDistance = UpdateActiveTilesWorkingMem.TilesInMaxDistance;
4631 Объявляет — TArray<FIntPoint>& TileToAppend = UpdateActiveTilesWorkingMem.TileToAppend;
4633 Объявляет — TSet<FIntPoint>& ActiveTiles = GetActiveTileSet();
4634 Объявляет — const int32 ActiveTilesCount = ActiveTiles.Num();
4635 Записывает в OldActiveSet значение ActiveTiles
4638 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ARecastNavMesh::Reserving)
4639 Вызывает TilesInMinDistance.Reset()
4640 Вызывает TilesInMaxDistance.Reset()
4641 Вызывает TileToAppend.Reset()
4643 Объявляет — const int32 ShrinkThreshold = static_cast<int32>(1.2 * ActiveTilesCount);
4644 Если (TilesInMinDistance.GetMaxIndex() > ShrinkThreshold)
4646   Вызывает TilesInMinDistance.Shrink()
4648 Если (TilesInMaxDistance.GetMaxIndex() > ShrinkThreshold)
4650   Вызывает TilesInMaxDistance.Shrink()
4652 Если (TileToAppend.Max() > ShrinkThreshold)
4654   Вызывает TileToAppend.Shrink()
4657 Вызывает TilesInMinDistance.Reserve(ActiveTilesCount)
4658 Вызывает TilesInMaxDistance.Reserve(ActiveTilesCount)
4659 Вызывает TileToAppend.Reserve(ActiveTilesCount)
4662 Вызывает ActiveTiles.Reset()
4665 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ARecastNavMesh::MinMaxDistance)
4666 Перебор — for (const FNavigationInvokerRaw& Invoker : InvokerLocations)
4668   Если (!Invoker.SupportedAgents.Contains(Config.AgentIndex))
4670     Переходит к следующей итерации — continue;
4673   Объявляет — const FVector InvokerRelativeLocation = (NavmeshOrigin - Invoker.Location);
4674   Объявляет — const FVector::FReal TileCenterDistanceToRemoveSq = FMath::Square(TileDim * UE_SQRT_2 / 2 + Invoker.RadiusMax);
4675   Объявляет — const FVector::FReal TileCenterDistanceToAddSq = FMath::Square(TileDim * UE_SQRT_2 / 2 + Invoker.RadiusMin);
4677   Объявляет — const int64 MinX = FMath::FloorToInt((InvokerRelativeLocation.X - Invoker.RadiusMax) / TileDim);
4678   Объявляет — const int64 MaxX = FMath::CeilToInt((InvokerRelativeLocation.X + Invoker.RadiusMax) / TileDim);
4679   Объявляет — const int64 MinY = FMath::FloorToInt((InvokerRelativeLocation.Y - Invoker.RadiusMax) / TileDim);
4680   Объявляет — const int64 MaxY = FMath::CeilToInt((InvokerRelativeLocation.Y + Invoker.RadiusMax) / TileDim);
4681   Вызывает ensureMsgf(IntFitsIn<int32>(MinX), TEXT("MinX %lld is out of tile coordinate range. Location: %f, Radius %f, TileSize: %f"), MinX, InvokerRelativeLocation.X, Invoker.RadiusMax, TileDim)
4682   Вызывает ensureMsgf(IntFitsIn<int32>(MaxX), TEXT("MaxX %lld is out of tile coordinate range. Location: %f, Radius %f, TileSize: %f"), MaxX, InvokerRelativeLocation.X, Invoker.RadiusMax, TileDim)
4683   Вызывает ensureMsgf(IntFitsIn<int32>(MinY), TEXT("MinY %lld is out of tile coordinate range. Location: %f, Radius %f, TileSize: %f"), MinY, InvokerRelativeLocation.Y, Invoker.RadiusMax, TileDim)
4684   Вызывает ensureMsgf(IntFitsIn<int32>(MaxY), TEXT("MaxY %lld is out of tile coordinate range. Location: %f, Radius %f, TileSize: %f"), MaxY, InvokerRelativeLocation.Y, Invoker.RadiusMax, TileDim)
4686   Объявляет — const int32 MinTileX = static_cast<int32>(FMath::Clamp(MinX, TNumericLimits<int32>::Min(), TNumericLimits<int32>::Max()));
4687   Объявляет — const int32 MaxTileX = static_cast<int32>(FMath::Clamp(MaxX, TNumericLimits<int32>::Min(), TNumericLimits<int32>::Max()));
4688   Объявляет — const int32 MinTileY = static_cast<int32>(FMath::Clamp(MinY, TNumericLimits<int32>::Min(), TNumericLimits<int32>::Max()));
4689   Объявляет — const int32 MaxTileY = static_cast<int32>(FMath::Clamp(MaxY, TNumericLimits<int32>::Min(), TNumericLimits<int32>::Max()));
4691   Цикл — for (int32 X = MinTileX; X <= MaxTileX; ++X)
4693     Цикл — for (int32 Y = MinTileY; Y <= MaxTileY; ++Y)
4695       Объявляет — const FVector::FReal DistanceSq = (InvokerRelativeLocation - FVector(X * TileDim + TileDim / 2, Y * TileDim + TileDim / 2, 0.f)).SizeSquared2D();
4696       Если (DistanceSq < TileCenterDistanceToRemoveSq)
4698         Вызывает TilesInMaxDistance.FindOrAdd(FIntPoint(X, Y))
4700         Если (DistanceSq < TileCenterDistanceToAddSq)
4703           Объявляет — FNavMeshDirtyTileElement* FoundTile = TilesInMinDistance.Find(FIntPoint(X, Y));
4704           Если (FoundTile)
4707             Записывает в FoundTile->InvokerPriority значение FMath::Max(FoundTile->InvokerPriority, Invoker.Priority)
4709           Иначе
4711             Вызывает TilesInMinDistance.Add(FIntPoint(X, Y), FNavMeshDirtyTileElement{FIntPoint(X,Y), DistanceSq, Invoker.Priority})
4712             Вызывает TileToAppend.Add(FIntPoint(X,Y))
4721 Вызывает ActiveTiles.Append(TileToAppend)
4723 Объявляет — TArray<FIntPoint> TilesToRemove;
4726 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ARecastNavMesh::CategorizeTiles)
4728 Вызывает TilesToRemove.Reserve(OldActiveSet.Num())
4729 Цикл — for(TSet<FIntPoint>::TIterator TileIt = OldActiveSet.CreateIterator(); TileIt; ++TileIt)
4731   Если (!TilesInMaxDistance.Contains(*TileIt))
4733     Вызывает TilesToRemove.Add(*TileIt)
4734     Вызывает TileIt.RemoveCurrent()
4736   Иначе
4738     Вызывает ActiveTiles.FindOrAdd(*TileIt)
4744 Объявляет — TArray<FNavMeshDirtyTileElement> TilesToUpdate;
4745 Вызывает TilesToUpdate.Reserve(ActiveTiles.Num())
4746 Перебор — for (const TTuple<FIntPoint, FNavMeshDirtyTileElement>& Pair : TilesInMinDistance)
4749   Объявляет — const FNavMeshDirtyTileElement& Tile = Pair.Value;
4750   Если (!OldActiveSet.Contains(Tile.Coordinates))
4752     Вызывает TilesToUpdate.Add(Tile)
4756 Вызывает UE_SUPPRESS(LogNavigation, Log, { if (TilesToRemove.Num() != 0 || TilesToUpdate.Num() != 0) { UE_VLOG(this, LogNavigation, Log, TEXT("Updating active tiles: %d to remove, %d to update"), TilesToRemove.Num(), TilesToUpdate.Num()); } })
4764 Вызывает RemoveTiles(TilesToRemove)
4765 Вызывает RebuildTile(TilesToUpdate)
4767 Если (TilesToRemove.Num() > 0 || TilesToUpdate.Num() > 0)
4769   Вызывает UpdateNavMeshDrawing()
```

<a id="sym-1482093"></a>

## ARecastNavMesh::RemoveTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4773 · function

```
void ARecastNavMesh::RemoveTiles(const TArray<FIntPoint> & Tiles)
```

AST · строки 4773–4785

```
4775 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ARecastNavMesh::RemoveTiles)
4777 Если (Tiles.Num() > 0)
4779   Объявляет — FRecastNavMeshGenerator* MyGenerator = static_cast<FRecastNavMeshGenerator*>(GetGenerator());
4780   Если (MyGenerator)
4782     Вызывает MyGenerator->RemoveTiles(Tiles)
```

<a id="sym-1482094"></a>

## ARecastNavMesh::RebuildTile

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4787 · function

```
void ARecastNavMesh::RebuildTile(const TArray<FNavMeshDirtyTileElement> & Tiles)
```

AST · строки 4787–4799

```
4789 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ARecastNavMesh::RebuildTile)
4791 Если (Tiles.Num() > 0)
4793   Объявляет — FRecastNavMeshGenerator* MyGenerator = static_cast<FRecastNavMeshGenerator*>(GetGenerator());
4794   Если (MyGenerator)
4796     Вызывает MyGenerator->ReAddTiles(Tiles)
```

<a id="sym-1482095"></a>

## ARecastNavMesh::DirtyTilesInBounds

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4801 · function

```
void ARecastNavMesh::DirtyTilesInBounds(const FBox & Bounds)
```

AST · строки 4801–4859

```
4803 Если (!ensureMsgf(Bounds.IsValid, TEXT("%hs Bounds is not valid"), __FUNCTION__))
4805   Завершает вызов без значения
4808 Если (HasValidNavmesh() == false)
4810   Завершает вызов без значения
4813 Объявляет — FRecastNavMeshGenerator* MyGenerator = static_cast<FRecastNavMeshGenerator*>(GetGenerator());
4814 Если (MyGenerator)
4816   Вызывает MyGenerator->DiscardCurrentBuildingTasks()
4819 Объявляет — const dtNavMesh* DetourNavMesh = RecastNavMeshImpl->GetRecastMesh();
4822 Объявляет — const int32 TileCount = GetNavMeshTilesCount();
4823 Объявляет — TArray<FIntPoint> TilesToRemove;
4824 Вызывает TilesToRemove.Reserve(TileCount)
4825 Цикл — for (int32 TileIndex = 0; TileIndex < TileCount; ++TileIndex)
4827   Объявляет — const dtMeshTile* Tile = DetourNavMesh->getTile(TileIndex);
4828   Объявляет — const dtMeshHeader* Header = Tile != nullptr ? Tile->header : nullptr;
4829   Если (Header)
4831     Вызывает TilesToRemove.Add(FIntPoint(Header->x, Header->y))
4834 Вызывает RemoveTiles(TilesToRemove)
4836 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
4837 Объявляет — const FBox OverlappingBounds = Bounds.Overlap(NavSys->GetWorldBounds());
4839 Если (OverlappingBounds.IsValid)
4842   Объявляет — TArray<FNavMeshDirtyTileElement> Tiles;
4843   Объявляет — const FVector RcNavMeshOrigin = Unreal2RecastPoint(NavMeshOriginOffset);
4844   Объявляет — const float TileSizeInWorldUnits = GetTileSizeUU();
4845   Объявляет — const FRcTileBox TileBox(OverlappingBounds, RcNavMeshOrigin, TileSizeInWorldUnits);
4847   Вызывает UE_LOGF(LogNavigation, VeryVerbose, "RebuildTilesFromBounds %i tiles: (%i,%i) to (%i,%i)", (TileBox.XMax-TileBox.XMin)*(TileBox.YMax-TileBox.YMin), TileBox.XMin, TileBox.YMin, TileBox.XMax, TileBox.YMax)
4849   Цикл — for (int32 TileY = TileBox.YMin; TileY <= TileBox.YMax; ++TileY)
4851     Цикл — for (int32 TileX = TileBox.XMin; TileX <= TileBox.XMax; ++TileX)
4854       Вызывает Tiles.Add(FNavMeshDirtyTileElement{FIntPoint(TileX, TileY), TNumericLimits<FVector::FReal>::Max(), ENavigationInvokerPriority::Default})
4857   Вызывает RebuildTile(Tiles)
```

<a id="sym-1482096"></a>

## ARecastNavMesh::GetDebugDataMap

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4862 · function

```
const TMap<FIntPoint,struct FRecastInternalDebugData> * ARecastNavMesh::GetDebugDataMap() const
```

AST · строки 4862–4869

```
4864 Если (RecastNavMeshImpl)
4866   Возвращает &RecastNavMeshImpl->DebugDataMap
4868 Возвращает nullptr
```

<a id="sym-1482097"></a>

## FRecastNavMeshCachedData::Construct

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4876 · function

```
FRecastNavMeshCachedData FRecastNavMeshCachedData::Construct(const ARecastNavMesh * RecastNavMeshActor)
```

AST · строки 4876–4913

```
4878 Вызывает check(RecastNavMeshActor)
4880 Объявляет — FRecastNavMeshCachedData CachedData;
4882 Записывает в CachedData.ActorOwner значение RecastNavMeshActor
4884 Записывает в CachedData.bUseSortFunction значение RecastNavMeshActor->bSortNavigationAreasByCost
4886 Объявляет — TArray<FSupportedAreaData> Areas;
4887 Вызывает RecastNavMeshActor->GetSupportedAreas(Areas)
4888 Вызывает FMemory::Memzero(CachedData.FlagsPerArea, sizeof(ARecastNavMesh::FNavPolyFlags) * RECAST_MAX_AREAS)
4890 Цикл — for (int32 i = 0; i < Areas.Num(); i++)
4892   Объявляет — const UClass* AreaClass = Areas[i].AreaClass;
4893   Объявляет — const UNavArea* DefArea = AreaClass ? ((UClass*)AreaClass)->GetDefaultObject<UNavArea>() : NULL;
4894   Если (DefArea)
4896     Вызывает CachedData.AreaClassToIdMap.Add(AreaClass, Areas[i].AreaID)
4897     Записывает в CachedData.FlagsPerArea[Areas[i].AreaID] значение DefArea->GetAreaFlags()
4901 Вызывает FMemory::Memcpy(CachedData.FlagsPerOffMeshLinkArea, CachedData.FlagsPerArea, sizeof(CachedData.FlagsPerArea))
4902 Объявляет — static const ARecastNavMesh::FNavPolyFlags NavLinkFlag = ARecastNavMesh::GetNavLinkFlag();
4903 Если (NavLinkFlag != 0)
4905   Объявляет — ARecastNavMesh::FNavPolyFlags* AreaFlag = CachedData.FlagsPerOffMeshLinkArea;
4906   Цикл — for (int32 AreaIndex = 0; AreaIndex < RECAST_MAX_AREAS; ++AreaIndex, ++AreaFlag)
4908     Обновляет *AreaFlag операцией |= с NavLinkFlag
4912 Возвращает CachedData
```

<a id="sym-1482098"></a>

## FRecastNavMeshCachedData::OnAreaAdded

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4915 · function

```
void FRecastNavMeshCachedData::OnAreaAdded(const UClass * AreaClass,int32 AreaID)
```

AST · строки 4915–4929

```
4917 Объявляет — const UNavArea* DefArea = AreaClass ? ((UClass*)AreaClass)->GetDefaultObject<UNavArea>() : NULL;
4918 Если (DefArea && AreaID >= 0)
4920   Вызывает AreaClassToIdMap.Add(AreaClass, AreaID)
4921   Записывает в FlagsPerArea[AreaID] значение DefArea->GetAreaFlags()
4923   Объявляет — static const ARecastNavMesh::FNavPolyFlags NavLinkFlag = ARecastNavMesh::GetNavLinkFlag();
4924   Если (NavLinkFlag != 0)
4926     Записывает в FlagsPerOffMeshLinkArea[AreaID] значение FlagsPerArea[AreaID] | NavLinkFlag
```

<a id="sym-1482099"></a>

## FRecastNavMeshCachedData::OnAreaRemoved

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4931 · function

```
void FRecastNavMeshCachedData::OnAreaRemoved(const UClass * AreaClass)
```

AST · строки 4931–4942

```
4933 Объявляет — const int32* AreaID = AreaClass ? AreaClassToIdMap.Find(AreaClass) : nullptr;
4935 Если (AreaID != nullptr)
4937   Вызывает AreaClassToIdMap.Remove(AreaClass)
4939   Записывает в FlagsPerArea[*AreaID] значение 0
4940   Записывает в FlagsPerOffMeshLinkArea[*AreaID] значение 0
```

<a id="sym-1482100"></a>

## ARecastNavMesh::GetNavLinkUserId

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4944 · function

```
FNavLinkId ARecastNavMesh::GetNavLinkUserId(NavNodeRef LinkPolyID) const
```

AST · строки 4944–4947

```
4946 Возвращает RecastNavMeshImpl ? RecastNavMeshImpl->GetNavLinkUserId(LinkPolyID) : FNavLinkId::Invalid
```

<a id="sym-1482101"></a>

## ARecastNavMesh::GetRecastMesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4949 · function

```
dtNavMesh * ARecastNavMesh::GetRecastMesh()
```

AST · строки 4949–4952

```
4951 Возвращает RecastNavMeshImpl ? RecastNavMeshImpl->GetRecastMesh() : nullptr
```

<a id="sym-1482102"></a>

## ARecastNavMesh::GetRecastMesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4954 · function

```
const dtNavMesh * ARecastNavMesh::GetRecastMesh() const
```

AST · строки 4954–4957

```
4956 Возвращает RecastNavMeshImpl ? RecastNavMeshImpl->GetRecastMesh() : nullptr
```

<a id="sym-1482103"></a>

## ARecastNavMesh::K2_ReplaceAreaInTileBounds

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMesh.cpp, строка 4963 · function

```
bool ARecastNavMesh::K2_ReplaceAreaInTileBounds(FBox Bounds,TSubclassOf<UNavArea> OldArea,TSubclassOf<UNavArea> NewArea,bool ReplaceLinks)
```

AST · строки 4963–4979

```
4965 Если (!ensureMsgf(Bounds.IsValid, TEXT("%hs Attempting to use Bounds which are not valid"), __FUNCTION__))
4967   Возвращает false
4970 Объявляет — bool bReplaced = false;
4971 Ветка препроцессора — #if WITH_RECAST
4972   Записывает в bReplaced значение ReplaceAreaInTileBounds(Bounds, OldArea, NewArea, ReplaceLinks) > 0
4973   Если (bReplaced)
4975     Вызывает RequestDrawingUpdate()
4978 Возвращает bReplaced
```

<a id="sym-1482104"></a>

## FRecastTileData::FRawData::FRawData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 21 · function

```
FRecastTileData::FRawData::FRawData(uint8 * InData)
```

Границы Ctags · строки 21–24

```
23 Пустое тело функции.
```

<a id="sym-1482105"></a>

## FRecastTileData::FRawData::~FRawData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 26 · function

```
FRecastTileData::FRawData::~FRawData()
```

Границы Ctags · строки 26–33

```
28 Ветка препроцессора — #if WITH_RECAST
29   Вызывает dtFree(RawData, DT_ALLOC_PERM_TILE_DATA)
30   Ветка препроцессора — #else
31     Вызывает FMemory::Free(RawData)
```

<a id="sym-1482106"></a>

## FRecastTileData::FRecastTileData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 35 · function

```
FRecastTileData::FRecastTileData()
```

AST · строки 35–45

```
36 Инициализирует — : OriginalX(0) , OriginalY(0) , X(0) , Y(0) , Layer(0) , TileDataSize(0) , TileCacheDataSize(0) , bAttached(false)
44 Пустое тело функции.
```

<a id="sym-1482107"></a>

## FRecastTileData::FRecastTileData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 47 · function

```
FRecastTileData::FRecastTileData(int32 DataSize,uint8 * RawData,int32 CacheDataSize,uint8 * CacheRawData)
```

AST · строки 47–59

```
48 Инициализирует — : OriginalX(0) , OriginalY(0) , X(0) , Y(0) , Layer(0) , TileDataSize(DataSize) , TileCacheDataSize(CacheDataSize) , bAttached(false)
57 Записывает в TileRawData значение MakeShareable(new FRawData(RawData))
58 Записывает в TileCacheRawData значение MakeShareable(new FRawData(CacheRawData))
```

<a id="sym-1482108"></a>

## DuplicateRecastRawData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 62 · function

```
uint8 * DuplicateRecastRawData(const uint8 * Src,int32 SrcSize)
```

AST · строки 62–71

```
64 Ветка препроцессора — #if WITH_RECAST
65   Объявляет — uint8* DupData = (uint8*)dtAlloc(SrcSize, DT_ALLOC_PERM_TILE_DATA);
66   Ветка препроцессора — #else
67     Объявляет — uint8* DupData = (uint8*)FMemory::Malloc(SrcSize);
69 Вызывает FMemory::Memcpy(DupData, Src, SrcSize)
70 Возвращает DupData
```

<a id="sym-1482109"></a>

## UE::NavMesh::Private::IsUsingActiveTileGeneration

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 75 · function

```
bool UE::NavMesh::Private::IsUsingActiveTileGeneration(const ARecastNavMesh & NavMesh)
```

AST · строки 75–85

```
77 Ветка препроцессора — #if WITH_RECAST
78   Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(NavMesh.GetWorld());
79   Если (NavSys)
81     Возвращает NavMesh.IsUsingActiveTilesGeneration(*NavSys)
84 Возвращает false
```

<a id="sym-1482110"></a>

## URecastNavMeshDataChunk::URecastNavMeshDataChunk

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 91 · function

```
URecastNavMeshDataChunk::URecastNavMeshDataChunk(const FObjectInitializer & ObjectInitializer)
```

AST · строки 91–94

```
92 Инициализирует — : Super(ObjectInitializer)
93 Пустое тело функции.
```

<a id="sym-1482111"></a>

## URecastNavMeshDataChunk::Serialize

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 96 · function

```
void URecastNavMeshDataChunk::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 96–152

```
98 Вызывает Super::Serialize(Ar)
100 Объявляет — int32 NavMeshVersion = NAVMESHVER_LATEST;
101 Операция — Ar << NavMeshVersion
104 Объявляет — int64 RecastNavMeshSizeBytes = 0;
105 Объявляет — int64 RecastNavMeshSizePos = Ar.Tell();
106 Операция — Ar << RecastNavMeshSizeBytes
108 Если (Ar.IsLoading())
110   Объявляет — auto CleanUpBadVersion = [&Ar, RecastNavMeshSizePos, RecastNavMeshSizeBytes]() { // incompatible, just skip over this data. Navmesh needs rebuilt. Ar.Seek(RecastNavMeshSizePos + RecastNavMeshSizeBytes); };
116   Если (NavMeshVersion < NAVMESHVER_MIN_COMPATIBLE)
118     Вызывает UE_LOGF(LogNavigation, Warning, "%ls: URecastNavMeshDataChunk: Nav mesh version %d < Min compatible %d. Nav mesh needs to be rebuilt. \n", *GetFullName(), NavMeshVersion, NAVMESHVER_MIN_COMPATIBLE)
120     Вызывает CleanUpBadVersion()
122   Иначе
122     Если (NavMeshVersion > NAVMESHVER_LATEST)
124       Вызывает UE_LOGF(LogNavigation, Warning, "%ls: URecastNavMeshDataChunk: Nav mesh version %d > NAVMESHVER_LATEST %d. Newer nav mesh should not be loaded by older versioned code. At a minimum the nav mesh needs to be rebuilt. \n", *GetFullName(), NavMeshVersion, NAVMESHVER_LATEST)
126       Вызывает CleanUpBadVersion()
128   Ветка препроцессора — #if WITH_RECAST
129     Объявляет — else if (RecastNavMeshSizeBytes > 4)
131     Вызывает SerializeRecastData(Ar, NavMeshVersion)
134   Операция — else { // empty, just skip over this data Ar.Seek(RecastNavMeshSizePos + RecastNavMeshSizeBytes)
```

<a id="sym-1482112"></a>

## URecastNavMeshDataChunk::Serialize::__anon40d0c01f0102

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 111 · function

```
URecastNavMeshDataChunk::Serialize::__anon40d0c01f0102()
```

Лямбда AST · строки 111–114

```
110 Захват лямбды — [&Ar, RecastNavMeshSizePos, RecastNavMeshSizeBytes]
113 Вызывает Ar.Seek(RecastNavMeshSizePos + RecastNavMeshSizeBytes)
```

<a id="sym-1482113"></a>

## URecastNavMeshDataChunk::SerializeRecastData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 155 · function

```
void URecastNavMeshDataChunk::SerializeRecastData(FArchive & Ar,int32 NavMeshVersion)
```

AST · строки 155–199

```
157 Объявляет — int32 TileNum = Tiles.Num();
158 Операция — Ar << TileNum
160 Если (Ar.IsLoading())
162   Вызывает Tiles.Empty(TileNum)
163   Цикл — for (int32 TileIdx = 0; TileIdx < TileNum; TileIdx++)
165     Объявляет — int32 TileDataSize = 0;
166     Операция — Ar << TileDataSize
169     Объявляет — uint8* TileRawData = nullptr;
170     Вызывает FPImplRecastNavMesh::SerializeRecastMeshTile(Ar, NavMeshVersion, TileRawData, TileDataSize)
172     Если (TileRawData != nullptr)
175       Объявляет — int32 TileCacheDataSize = 0;
176       Объявляет — uint8* TileCacheRawData = nullptr;
177       Вызывает FPImplRecastNavMesh::SerializeCompressedTileCacheData(Ar, NavMeshVersion, TileCacheRawData, TileCacheDataSize)
180       Объявляет — FRecastTileData TileData(TileDataSize, TileRawData, TileCacheDataSize, TileCacheRawData);
181       Вызывает Tiles.Add(TileData)
185 Иначе
185   Если (Ar.IsSaving())
187     Перебор — for (FRecastTileData& TileData : Tiles)
189       Если (TileData.TileRawData.IsValid())
192         Операция — Ar << TileData.TileDataSize
193         Вызывает FPImplRecastNavMesh::SerializeRecastMeshTile(Ar, NavMeshVersion, TileData.TileRawData->RawData, TileData.TileDataSize)
195         Вызывает FPImplRecastNavMesh::SerializeCompressedTileCacheData(Ar, NavMeshVersion, TileData.TileCacheRawData->RawData, TileData.TileCacheDataSize)
```

<a id="sym-1482114"></a>

## URecastNavMeshDataChunk::AttachTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 203 · function

```
TArray<FNavTileRef> URecastNavMeshDataChunk::AttachTiles(ARecastNavMesh & NavMesh)
```

AST · строки 203–213

```
205 Вызывает check(NavMesh.GetWorld())
206 Объявляет — const bool bIsGameWorld = NavMesh.GetWorld()->IsGameWorld();
209 Объявляет — const bool bKeepCopyOfData = !bIsGameWorld;
210 Объявляет — const bool bKeepCopyOfCacheData = !bIsGameWorld;
212 Возвращает AttachTiles(NavMesh, bKeepCopyOfData, bKeepCopyOfCacheData)
```

<a id="sym-1482115"></a>

## URecastNavMeshDataChunk::AttachTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 215 · function

```
TArray<FNavTileRef> URecastNavMeshDataChunk::AttachTiles(ARecastNavMesh & NavMesh,const bool bKeepCopyOfData,const bool bKeepCopyOfCacheData)
```

AST · строки 215–346

```
217 Вызывает UE_LOGF(LogNavigation, Verbose, "%ls Attaching to NavMesh - %ls", ANSI_TO_TCHAR(__FUNCTION__), *NavigationDataName.ToString())
219 Объявляет — TArray<FNavTileRef> Result;
220 Вызывает Result.Reserve(Tiles.Num())
222 Объявляет — dtNavMesh* DetourNavMesh = NavMesh.GetRecastMesh();
224 Если (DetourNavMesh != nullptr)
226   Объявляет — TSet<FIntPoint>* ActiveTiles = nullptr;
227   Если (UE::NavMesh::Private::IsUsingActiveTileGeneration(NavMesh))
229     Записывает в ActiveTiles значение &NavMesh.GetActiveTileSet()
230     Вызывает ActiveTiles->Reserve(ActiveTiles->Num() + Tiles.Num())
233   Перебор — for (FRecastTileData& TileData : Tiles)
235     Если (!TileData.bAttached && TileData.TileRawData.IsValid())
237       Если (TileData.TileRawData->RawData == nullptr)
239         Вызывает UE_LOGF(LogNavigation, Warning, "Null rawdata. This can be caused by the reuse of unloaded sublevels. 'LevelStreaming.ShouldReuseUnloadedButStillAroundLevels 0' can be used until this gets fixed.")
240         Переходит к следующей итерации — continue;
243       Объявляет — const dtMeshHeader* Header = (dtMeshHeader*)TileData.TileRawData->RawData;
244       Если (Header->version != DT_NAVMESH_VERSION)
246         Переходит к следующей итерации — continue;
250       Если (const dtMeshTile* PreExistingTile = DetourNavMesh->getTileAt(Header->x, Header->y, Header->layer))
252         Если (const dtTileRef PreExistingTileRef = DetourNavMesh->getTileRef(PreExistingTile))
254           Вызывает NavMesh.LogRecastTile(ANSI_TO_TCHAR(__FUNCTION__), FName("   "), FName("removing"), *DetourNavMesh, Header->x, Header->y, Header->layer, PreExistingTileRef)
256           Вызывает DetourNavMesh->removeTile(PreExistingTileRef, nullptr, nullptr)
261       Объявляет — dtTileRef TileRef = 0;
262       Объявляет — const dtMeshTile* MeshTile = nullptr;
264       Объявляет — dtStatus status = DetourNavMesh->addTile(TileData.TileRawData->RawData, TileData.TileDataSize, DT_TILE_FREE_DATA, 0, &TileRef);
266       Если (dtStatusFailed(status))
268         Если (dtStatusDetail(status, DT_OUT_OF_MEMORY))
270           Вызывает UE_LOGF(LogNavigation, Warning, "%ls> Failed to add tile (%d,%d:%d), %d tile limit reached! (from: %s). Increase AverageLayersPerTile or, if using FixedTilePoolSize, increase the TilePoolSize or use bigger tiles.", *NavMesh.GetName(), Header->x, Header->y, Header->layer, DetourNavMesh->getMaxTiles(), __FUNCTION__)
275         Переходит к следующей итерации — continue;
277       Иначе
279         Записывает в MeshTile значение DetourNavMesh->getTileByRef(TileRef)
280         Вызывает check(MeshTile)
282         Записывает в TileData.X значение MeshTile->header->x
283         Записывает в TileData.Y значение MeshTile->header->y
284         Записывает в TileData.Layer значение MeshTile->header->layer
285         Записывает в TileData.bAttached значение true
288       Вызывает NavMesh.LogRecastTile(ANSI_TO_TCHAR(__FUNCTION__), FName("   "), FName("added"), *DetourNavMesh, TileData.X, TileData.Y, TileData.Layer, TileRef)
290       Если (ActiveTiles)
292         Вызывает ActiveTiles->FindOrAdd(FIntPoint(TileData.X, TileData.Y))
295       Если (bKeepCopyOfData == false)
298         Записывает в TileData.TileDataSize значение 0
299         Записывает в TileData.TileRawData->RawData значение nullptr
301       Иначе
304         Записывает в TileData.TileRawData->RawData значение DuplicateRecastRawData(TileData.TileRawData->RawData, TileData.TileDataSize)
308       Если (TileData.TileCacheDataSize > 0)
310         Объявляет — FBox TileBBox = Recast2UnrealBox(MeshTile->header->bmin, MeshTile->header->bmax);
312         Объявляет — FNavMeshTileData LayerData(TileData.TileCacheRawData->RawData, TileData.TileCacheDataSize, TileData.Layer, TileBBox);
313         Вызывает NavMesh.GetRecastNavMeshImpl()->AddTileCacheLayer(TileData.X, TileData.Y, TileData.Layer, LayerData)
315         Если (bKeepCopyOfCacheData == false)
318           Записывает в TileData.TileCacheDataSize значение 0
319           Записывает в TileData.TileCacheRawData->RawData значение nullptr
321         Иначе
324           Записывает в TileData.TileCacheRawData->RawData значение DuplicateRecastRawData(TileData.TileCacheRawData->RawData, TileData.TileCacheDataSize)
328       Вызывает Result.Add(FNavTileRef(TileRef))
332   Ветка препроцессора — #if WITH_NAVMESH_SEGMENT_LINKS
334     Если (const FPImplRecastNavMesh* const NavMeshImpl = NavMesh.GetRecastNavMeshImpl())
336       Цикл — for (int32 Index = 0; Index < Result.Num(); ++Index)
338         Вызывает NavMeshImpl->ProcessSegmentLinksForTile(Result[Index])
344 Вызывает UE_LOGF(LogNavigation, Verbose, "Attached %d tiles to NavMesh - %ls", Result.Num(), *NavigationDataName.ToString())
345 Возвращает Result
```

<a id="sym-1482116"></a>

## URecastNavMeshDataChunk::DetachTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 348 · function

```
TArray<FNavTileRef> URecastNavMeshDataChunk::DetachTiles(ARecastNavMesh & NavMesh)
```

AST · строки 348–358

```
350 Вызывает check(NavMesh.GetWorld())
351 Объявляет — const bool bIsGameWorld = NavMesh.GetWorld()->IsGameWorld();
354 Объявляет — const bool bTakeDataOwnership = bIsGameWorld;
355 Объявляет — const bool bTakeCacheDataOwnership = bIsGameWorld;
357 Возвращает DetachTiles(NavMesh, bTakeDataOwnership, bTakeCacheDataOwnership)
```

<a id="sym-1482117"></a>

## URecastNavMeshDataChunk::DetachTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 360 · function

```
TArray<FNavTileRef> URecastNavMeshDataChunk::DetachTiles(ARecastNavMesh & NavMesh,const bool bTakeDataOwnership,const bool bTakeCacheDataOwnership)
```

AST · строки 360–459

```
362 Вызывает UE_LOGF(LogNavigation, Verbose, "%ls Detaching from %ls", ANSI_TO_TCHAR(__FUNCTION__), *NavigationDataName.ToString())
364 Объявляет — TArray<FNavTileRef> Result;
365 Вызывает Result.Reserve(Tiles.Num())
367 Объявляет — dtNavMesh* DetourNavMesh = NavMesh.GetRecastMesh();
369 Если (DetourNavMesh != nullptr)
371   Объявляет — TSet<FIntPoint>* ActiveTiles = nullptr;
372   Если (UE::NavMesh::Private::IsUsingActiveTileGeneration(NavMesh))
374     Записывает в ActiveTiles значение &NavMesh.GetActiveTileSet()
377   Объявляет — TArray<const dtMeshTile*> ExtraMeshTiles;
378   Вызывает check(NavMesh.GetWorld())
379   Объявляет — const bool bIsGameWorld = NavMesh.GetWorld()->IsGameWorld();
381   Объявляет — const bool bIsDynamic = bIsGameWorld && NavMesh.GetRuntimeGenerationMode() == ERuntimeGenerationType::Dynamic;
383   Перебор — for (FRecastTileData& TileData : Tiles)
385     Если (TileData.bAttached)
388       Объявляет — dtTileRef TileRef = 0;
389       Объявляет — const dtMeshTile* MeshTile = DetourNavMesh->getTileAt(TileData.X, TileData.Y, TileData.Layer);
390       Если (MeshTile)
392         Записывает в TileRef значение DetourNavMesh->getTileRef(MeshTile)
394         Если (bTakeCacheDataOwnership)
396           Объявляет — FNavMeshTileData TileCacheData = NavMesh.GetRecastNavMeshImpl()->GetTileCacheLayer(TileData.X, TileData.Y, TileData.Layer);
397           Если (TileCacheData.IsValid())
399             Записывает в TileData.TileCacheDataSize значение TileCacheData.DataSize
400             Записывает в TileData.TileCacheRawData->RawData значение TileCacheData.Release()
404         Вызывает NavMesh.LogRecastTile(ANSI_TO_TCHAR(__FUNCTION__), FName("   "), FName("removing"), *DetourNavMesh, TileData.X, TileData.Y, TileData.Layer, TileRef)
406         Вызывает NavMesh.GetRecastNavMeshImpl()->RemoveTileCacheLayer(TileData.X, TileData.Y, TileData.Layer)
408         Если (bTakeDataOwnership)
411           Вызывает DetourNavMesh->removeTile(TileRef, &TileData.TileRawData->RawData, &TileData.TileDataSize)
413         Иначе
416           Вызывает DetourNavMesh->removeTile(TileRef, nullptr, nullptr)
419         Если (ActiveTiles)
421           Вызывает ActiveTiles->Remove(FIntPoint(TileData.X, TileData.Y))
424         Вызывает Result.Add(FNavTileRef(TileRef))
427       Если (bIsDynamic)
430         Объявляет — const int32 MaxTiles = DetourNavMesh->getTileCountAt(TileData.X, TileData.Y);
431         Если (MaxTiles > 0)
433           Вызывает ExtraMeshTiles.SetNumZeroed(MaxTiles, EAllowShrinking::No)
434           Объявляет — const int32 MeshTilesCount = DetourNavMesh->getTilesAt(TileData.X, TileData.Y, ExtraMeshTiles.GetData(), MaxTiles);
435           Цикл — for (int32 i = 0; i < MeshTilesCount; ++i)
437             Объявляет — const dtMeshTile* ExtraMeshTile = ExtraMeshTiles[i];
438             Объявляет — dtTileRef ExtraTileRef = DetourNavMesh->getTileRef(ExtraMeshTile);
439             Если (ExtraTileRef)
441               Вызывает DetourNavMesh->removeTile(ExtraTileRef, nullptr, nullptr)
442               Вызывает Result.Add(FNavTileRef(ExtraTileRef))
450     Записывает в TileData.bAttached значение false
451     Записывает в TileData.X значение 0
452     Записывает в TileData.Y значение 0
453     Записывает в TileData.Layer значение 0
457 Вызывает UE_LOGF(LogNavigation, Verbose, "Detached %d tiles from NavMesh - %ls", Result.Num(), *NavigationDataName.ToString())
458 Возвращает Result
```

<a id="sym-1482118"></a>

## URecastNavMeshDataChunk::MoveTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 462 · function

```
void URecastNavMeshDataChunk::MoveTiles(FPImplRecastNavMesh & NavMeshImpl,const FIntPoint & Offset,const FVector::FReal RotationDeg,const FVector2D & RotationCenter)
```

AST · строки 462–509

```
464 Ветка препроцессора — #if WITH_RECAST
465   Вызывает UE_LOGF(LogNavigation, Verbose, "%ls Moving %i tiles on navmesh %ls.", ANSI_TO_TCHAR(__FUNCTION__), Tiles.Num(), *NavigationDataName.ToString())
467   Объявляет — dtNavMesh* NavMesh = NavMeshImpl.DetourNavMesh;
468   Если (NavMesh != nullptr)
470     Перебор — for (FRecastTileData& TileData : Tiles)
472       Если (TileData.TileCacheDataSize != 0)
474         Вызывает UE_LOGF(LogNavigation, Error, "   TileCacheRawData is expected to be empty. No support for moving the cache data yet.")
475         Переходит к следующей итерации — continue;
478       Если ((TileData.bAttached == false) && TileData.TileRawData.IsValid())
480         Объявляет — const FVector RcRotationCenter = Unreal2RecastPoint(FVector(RotationCenter.X, RotationCenter.Y, 0.f));
482         Объявляет — const FVector::FReal TileWidth = NavMesh->getParams()->tileWidth;
483         Объявляет — const FVector::FReal TileHeight = NavMesh->getParams()->tileHeight;
485         Объявляет — const dtMeshHeader* Header = (dtMeshHeader*)TileData.TileRawData->RawData;
486         Если (Header->version != DT_NAVMESH_VERSION)
488           Переходит к следующей итерации — continue;
492         Объявляет — int DeltaX = 0;
493         Объявляет — int DeltaY = 0;
494         Объявляет — FBox TileBox(Recast2UnrealPoint(Header->bmin), Recast2UnrealPoint(Header->bmax));
495         Объявляет — FVector RcTileCenter = Unreal2RecastPoint(TileBox.GetCenter());
496         Вызывает dtComputeTileOffsetFromRotation(&RcTileCenter.X, &RcRotationCenter.X, RotationDeg, TileWidth, TileHeight, DeltaX, DeltaY)
498         Объявляет — const int OffsetWithRotX = Offset.X + DeltaX;
499         Объявляет — const int OffsetWithRotY = Offset.Y + DeltaY;
501         Объявляет — const bool bSuccess = dtTransformTileData(TileData.TileRawData->RawData, TileData.TileDataSize, OffsetWithRotX, OffsetWithRotY, TileWidth, TileHeight, RotationDeg, NavMesh->getBVQuantFactor(Header->resolution));
502         Вызывает UE_CLOGF(bSuccess, LogNavigation, Verbose, "   Moved tile from (%i,%i) to (%i,%i).", TileData.OriginalX, TileData.OriginalY, (TileData.OriginalX + OffsetWithRotX), (TileData.OriginalY + OffsetWithRotY))
507   Вызывает UE_LOGF(LogNavigation, Verbose, "%ls Moving done.", ANSI_TO_TCHAR(__FUNCTION__))
```

<a id="sym-1482119"></a>

## URecastNavMeshDataChunk::GetNumTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 511 · function

```
int32 URecastNavMeshDataChunk::GetNumTiles() const
```

Возвращает результат Tiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–514

```
513 Возвращает Tiles.Num()
```

<a id="sym-1482120"></a>

## URecastNavMeshDataChunk::ReleaseTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 516 · function

```
void URecastNavMeshDataChunk::ReleaseTiles()
```

Передаёт управление Tiles.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает Tiles.Reset()
```

<a id="sym-1482121"></a>

## URecastNavMeshDataChunk::GetTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 522 · function

```
void URecastNavMeshDataChunk::GetTiles(const FPImplRecastNavMesh * NavMeshImpl,const TArray<int32> & TileIndices,const EGatherTilesCopyMode CopyMode,const bool bMarkAsAttached)
```

AST · строки 522–537

```
524 Вызывает Tiles.Empty(TileIndices.Num())
526 Ветка препроцессора — #if WITH_RECAST
527   Если (NavMeshImpl)
529     Объявляет — TArray<uint32> TileUnsignedIndices;
530     Вызывает TileUnsignedIndices.Append(TileIndices)
532     Объявляет — TArray<FNavTileRef> TileRefs;
533     Вызывает FNavTileRef::DeprecatedMakeTileRefsFromTileIds(NavMeshImpl, TileUnsignedIndices, TileRefs)
534     Вызывает GetTiles(NavMeshImpl, TileRefs, CopyMode, bMarkAsAttached)
```

<a id="sym-1482122"></a>

## URecastNavMeshDataChunk::GetTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 540 · function

```
void URecastNavMeshDataChunk::GetTiles(const FPImplRecastNavMesh * NavMeshImpl,const TArray<FNavTileRef> & TileRefs,const EGatherTilesCopyMode CopyMode,const bool bMarkAsAttached)
```

AST · строки 540–582

```
542 Вызывает Tiles.Empty(TileRefs.Num())
544 Объявляет — const dtNavMesh* NavMesh = NavMeshImpl->DetourNavMesh;
546 Перебор — for (const FNavTileRef TileRef : TileRefs)
548   Объявляет — const dtMeshTile* Tile = NavMesh->getTileByRef(static_cast<dtTileRef>(TileRef));
549   Если (Tile && Tile->header)
552     Объявляет — uint8* RawTileData = nullptr;
553     Если (CopyMode & EGatherTilesCopyMode::CopyData)
555       Записывает в RawTileData значение DuplicateRecastRawData(Tile->data, Tile->dataSize)
559     Объявляет — FNavMeshTileData TileCacheData;
560     Объявляет — uint8* RawTileCacheData = nullptr;
561     Если (CopyMode & EGatherTilesCopyMode::CopyCacheData)
563       Записывает в TileCacheData значение NavMeshImpl->GetTileCacheLayer(Tile->header->x, Tile->header->y, Tile->header->layer)
564       Если (TileCacheData.IsValid())
567         Записывает в RawTileCacheData значение DuplicateRecastRawData(TileCacheData.GetData(), TileCacheData.DataSize)
571     Объявляет — FRecastTileData RecastTileData(Tile->dataSize, RawTileData, TileCacheData.DataSize, RawTileCacheData);
572     Записывает в RecastTileData.OriginalX значение Tile->header->x
573     Записывает в RecastTileData.OriginalY значение Tile->header->y
574     Записывает в RecastTileData.X значение Tile->header->x
575     Записывает в RecastTileData.Y значение Tile->header->y
576     Записывает в RecastTileData.Layer значение Tile->header->layer
577     Записывает в RecastTileData.bAttached значение bMarkAsAttached
579     Вызывает Tiles.Add(RecastTileData)
```

<a id="sym-1482123"></a>

## URecastNavMeshDataChunk::GetTilesBounds

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshDataChunk.cpp, строка 586 · function

```
void URecastNavMeshDataChunk::GetTilesBounds(const FPImplRecastNavMesh & NavMeshImpl,const TArray<FNavTileRef> & TileRefs,FBox & OutBounds) const
```

AST · строки 586–600

```
588 Вызывает OutBounds.Init()
590 Объявляет — const dtNavMesh* NavMesh = NavMeshImpl.DetourNavMesh;
592 Перебор — for (const FNavTileRef TileRef : TileRefs)
594   Объявляет — const dtMeshTile* Tile = NavMesh->getTileByRef(static_cast<dtTileRef>(TileRef));
595   Если (Tile && Tile->header)
597     Обновляет OutBounds операцией += с Recast2UnrealBox(Tile->header->bmin, Tile->header->bmax)
```

<a id="sym-1482124"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 59 · prototype

```
CSV_DEFINE_CATEGORY(NAVREGEN,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1482125"></a>

## DoesBoxContainOrOverlapVector

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 102 · function

```
bool DoesBoxContainOrOverlapVector(const FBox & BigBox,const FVector & In)
```

AST · строки 102–107

```
104 Возвращает (In.X >= BigBox.Min.X) && (In.X <= BigBox.Max.X) && (In.Y >= BigBox.Min.Y) && (In.Y <= BigBox.Max.Y) && (In.Z >= BigBox.Min.Z) && (In.Z <= BigBox.Max.Z)
```

<a id="sym-1482126"></a>

## DoesBoxContainBox

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 109 · function

```
bool DoesBoxContainBox(const FBox & BigBox,const FBox & SmallBox)
```

AST · строки 109–112

```
111 Возвращает DoesBoxContainOrOverlapVector(BigBox, SmallBox.Min) && DoesBoxContainOrOverlapVector(BigBox, SmallBox.Max)
```

<a id="sym-1482127"></a>

## GetTilesCountHelper

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 114 · function

```
int32 GetTilesCountHelper(const dtNavMesh * DetourMesh)
```

AST · строки 114–130

```
116 Объявляет — int32 NumTiles = 0;
117 Если (DetourMesh)
119   Цикл — for (int32 i = 0; i < DetourMesh->getMaxTiles(); i++)
121     Объявляет — const dtMeshTile* TileData = DetourMesh->getTile(i);
122     Если (TileData && TileData->header && TileData->dataSize > 0)
124       Операция — NumTiles++
129 Возвращает NumTiles
```

<a id="sym-1482128"></a>

## ExportGeomToOBJFile

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 138 · function

```
void ExportGeomToOBJFile(const FString & InFileName,const TNavStatArray<FVector::FReal> & GeomCoords,const TNavStatArray<int32> & GeomFaces,const FString & AdditionalData)
```

AST · строки 138–234

```
140 Операция — #define USE_COMPRESSION 0
142 Ветка препроцессора — #if ALLOW_DEBUG_FILES
143   Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_TileGeometryExportToObjAsync)
145   Объявляет — FString FileName = InFileName;
147   Ветка препроцессора — #if USE_COMPRESSION
148     Обновляет FileName операцией += с TEXT("z")
149     Операция — struct FDataChunk { TArray<uint8> UncompressedBuffer; TArray<uint8> CompressedBuffer; void CompressBuffer() { const int32 HeaderSize = sizeof(int32); const int32 UncompressedSize = UncompressedBuffer.Num(); CompressedBuffer.Init(0, HeaderSize + FMath::Trunc(1.1f * UncompressedSize)); int32 CompressedSize = CompressedBuffer.Num() - HeaderSize; uint8* DestBuffer = CompressedBuffer.GetData(); FMemory::Memcpy(DestBuffer, &UncompressedSize, HeaderSize); DestBuffer += HeaderSize; FCompression::CompressMemory(NAME_Zlib, (void*)DestBuffer, CompressedSize, (void*)UncompressedBuffer.GetData(), UncompressedSize, COMPRESS_BiasMemory); CompressedBuffer.SetNum(CompressedSize + HeaderSize, EAllowShrinking::No); } }
168     Объявляет — FDataChunk AllDataChunks[3];
169     Объявляет — const int32 NumberOfChunks = sizeof(AllDataChunks) / sizeof(FDataChunk);
171     Объявляет — FMemoryWriter ArWriter(AllDataChunks[0].UncompressedBuffer);
172     Цикл — for (int32 i = 0; i < GeomCoords.Num(); i += 3)
174       Объявляет — FVector Vertex(GeomCoords[i + 0], GeomCoords[i + 1], GeomCoords[i + 2]);
175       Операция — ArWriter << Vertex
180     Объявляет — FMemoryWriter ArWriter(AllDataChunks[1].UncompressedBuffer);
181     Цикл — for (int32 i = 0; i < GeomFaces.Num(); i += 3)
183       Объявляет — FVector Face(GeomFaces[i + 0] + 1, GeomFaces[i + 1] + 1, GeomFaces[i + 2] + 1);
184       Операция — ArWriter << Face
189     Объявляет — auto AnsiAdditionalData = StringCast<ANSICHAR>(*AdditionalData);
190     Объявляет — FMemoryWriter ArWriter(AllDataChunks[2].UncompressedBuffer);
191     Вызывает ArWriter.Serialize((ANSICHAR*)AnsiAdditionalData.Get(), AnsiAdditionalData.Length())
194     Объявляет — FArchive* FileAr = IFileManager::Get().CreateDebugFileWriter(*FileName);
195     Если (FileAr != NULL)
197       Цикл — for (int32 Index = 0; Index < NumberOfChunks; ++Index)
199         Вызывает AllDataChunks[Index].CompressBuffer()
200         Объявляет — int32 BufferSize = AllDataChunks[Index].CompressedBuffer.Num();
201         Вызывает FileAr->Serialize(&BufferSize, sizeof(int32))
202         Вызывает FileAr->Serialize((void*)AllDataChunks[Index].CompressedBuffer.GetData(), AllDataChunks[Index].CompressedBuffer.Num())
204       Вызывает UE_LOGF(LogNavigation, Error, "UncompressedBuffer size:: %d ", AllDataChunks[0].UncompressedBuffer.Num() + AllDataChunks[1].UncompressedBuffer.Num() + AllDataChunks[2].UncompressedBuffer.Num())
205       Вызывает FileAr->Close()
208     Ветка препроцессора — #else
209       Объявляет — FArchive* FileAr = IFileManager::Get().CreateDebugFileWriter(*FileName);
210       Если (FileAr != NULL)
212         Цикл — for (int32 Index = 0; Index < GeomCoords.Num(); Index += 3)
214           Объявляет — FString LineToSave = FString::Printf(TEXT("v %f %f %f\n"), GeomCoords[Index + 0], GeomCoords[Index + 1], GeomCoords[Index + 2]);
215           Объявляет — auto AnsiLineToSave = StringCast<ANSICHAR>(*LineToSave);
216           Вызывает FileAr->Serialize((ANSICHAR*)AnsiLineToSave.Get(), AnsiLineToSave.Length())
219         Цикл — for (int32 Index = 0; Index < GeomFaces.Num(); Index += 3)
221           Объявляет — FString LineToSave = FString::Printf(TEXT("f %d %d %d\n"), GeomFaces[Index + 0] + 1, GeomFaces[Index + 1] + 1, GeomFaces[Index + 2] + 1);
222           Объявляет — auto AnsiLineToSave = StringCast<ANSICHAR>(*LineToSave);
223           Вызывает FileAr->Serialize((ANSICHAR*)AnsiLineToSave.Get(), AnsiLineToSave.Length())
226         Объявляет — auto AnsiAdditionalData = StringCast<ANSICHAR>(*AdditionalData);
227         Вызывает FileAr->Serialize((ANSICHAR*)AnsiAdditionalData.Get(), AnsiAdditionalData.Length())
228         Вызывает FileAr->Close()
232   Операция — #undef USE_COMPRESSION
```

<a id="sym-1482129"></a>

## ExportGeomToOBJFile::FDataChunk::CompressBuffer

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 153 · function

```
void ExportGeomToOBJFile::FDataChunk::CompressBuffer()
```

AST · строки 153–166

```
155 Объявляет — const int32 HeaderSize = sizeof(int32);
156 Объявляет — const int32 UncompressedSize = UncompressedBuffer.Num();
157 Вызывает CompressedBuffer.Init(0, HeaderSize + FMath::Trunc(1.1f * UncompressedSize))
159 Объявляет — int32 CompressedSize = CompressedBuffer.Num() - HeaderSize;
160 Объявляет — uint8* DestBuffer = CompressedBuffer.GetData();
161 Вызывает FMemory::Memcpy(DestBuffer, &UncompressedSize, HeaderSize)
162 Обновляет DestBuffer операцией += с HeaderSize
164 Вызывает FCompression::CompressMemory(NAME_Zlib, (void*)DestBuffer, CompressedSize, (void*)UncompressedBuffer.GetData(), UncompressedSize, COMPRESS_BiasMemory)
165 Вызывает CompressedBuffer.SetNum(CompressedSize + HeaderSize, EAllowShrinking::No)
```

<a id="sym-1482130"></a>

## FRecastVoxelCache::FRecastVoxelCache

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 236 · function

```
FRecastVoxelCache::FRecastVoxelCache(const uint8 * Memory)
```

AST · строки 236–274

```
238 Объявляет — uint8* BytesArr = (uint8*)Memory;
239 Если (Memory)
241   Записывает в NumTiles значение *((int32*)BytesArr)
241   Обновляет BytesArr операцией += с sizeof(int32)
242   Если (NumTiles > 0)
244     Записывает в Tiles значение (FTileInfo*)BytesArr
246     Объявляет — FTileInfo* iTile = Tiles;
247     Цикл — for (int i = 0; i < NumTiles; i++)
249       Записывает в iTile значение (FTileInfo*)BytesArr
249       Обновляет BytesArr операцией += с sizeof(FTileInfo)
250       Если (iTile->NumSpans)
252         Записывает в iTile->SpanData значение (rcSpanCache*)BytesArr
252         Обновляет BytesArr операцией += с sizeof(rcSpanCache) * iTile->NumSpans
254       Иначе
256         Записывает в iTile->SpanData значение 0
259       Записывает в iTile->NextTile значение (FTileInfo*)BytesArr
262     Записывает в iTile->NextTile значение 0
264   Иначе
266     Записывает в Tiles значение 0
269 Иначе
271   Записывает в NumTiles значение 0
272   Записывает в Tiles значение 0
```

<a id="sym-1482131"></a>

## FRecastGeometryCache::FRecastGeometryCache

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 276 · function

```
FRecastGeometryCache::FRecastGeometryCache(const uint8 * Memory)
```

AST · строки 276–281

```
278 Записывает в Header значение *((FHeader*)Memory)
279 Записывает в Verts значение (FVector::FReal*)(Memory + sizeof(FRecastGeometryCache))
280 Записывает в Indices значение (int32*)(Memory + sizeof(FRecastGeometryCache) + (sizeof(FVector::FReal) * Header.NumVerts * 3))
```

<a id="sym-1482132"></a>

## FRecastRawGeometryElement::GetRasterizationFlags

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 283 · function

```
rcRasterizationFlags FRecastRawGeometryElement::GetRasterizationFlags(const FCompositeNavModifier & InModifier)
```

AST · строки 283–300

```
285 Объявляет — int32 Flags = 0;
286 Если (InModifier.GetFillCollisionUnderneathForNavmesh())
290   Обновляет Flags операцией |= с RC_PROJECT_TO_BOTTOM
292 Если (InModifier.GetRasterizeAsFilledConvexVolume())
296   Обновляет Flags операцией |= с RC_RASTERIZE_AS_FILLED_CONVEX
299 Возвращает rcRasterizationFlags(Flags)
```

<a id="sym-1482133"></a>

## FRecastRawGeometryElement::GetCollisionAreaClass

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 302 · function

```
TSubclassOf<UNavAreaBase> FRecastRawGeometryElement::GetCollisionAreaClass(const FCompositeNavModifier & InModifier)
```

AST · строки 302–307

```
304 Объявляет — const TArray<FAreaNavModifier>& Areas = InModifier.GetAreas();
305 Вызывает ensureMsgf(Areas.Num() <= 1, TEXT("GetCollisionAreaClass expects to find at most one area modifier"))
306 Возвращает Areas.Num() > 0 ? Areas[0].GetAreaClass() : nullptr
```

<a id="sym-1482134"></a>

## RecastGeometryExport::FindEditorWorld

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 312 · function

```
UWorld * RecastGeometryExport::FindEditorWorld()
```

AST · строки 312–326

```
314 Если (GEngine)
316   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
318     Если (Context.WorldType == EWorldType::Editor)
320       Возвращает Context.World()
325 Возвращает NULL
```

<a id="sym-1482135"></a>

## RecastGeometryExport::StoreCollisionCache

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 329 · function

```
void RecastGeometryExport::StoreCollisionCache(FRecastGeometryExport & GeomExport)
```

AST · строки 329–392

```
331 Объявляет — const int32 NumFaces = GeomExport.IndexBuffer.Num() / 3;
332 Объявляет — const int32 NumVerts = GeomExport.VertexBuffer.Num() / 3;
334 Если (NumFaces == 0 || NumVerts == 0)
336   Вызывает GeomExport.Data->CollisionData.Empty()
337   Завершает вызов без значения
340 Объявляет — FRecastGeometryCache::FHeader HeaderInfo;
341 Записывает в HeaderInfo.NumFaces значение NumFaces
342 Записывает в HeaderInfo.NumVerts значение NumVerts
343 Записывает в HeaderInfo.SlopeOverride значение GeomExport.SlopeOverride
346 Объявляет — constexpr int32 HeaderSize = sizeof(FRecastGeometryCache);
347 Объявляет — const int64 CoordsSize = sizeof(FVector::FReal) * 3 * NumVerts;
348 Объявляет — const int64 IndicesSize = sizeof(int32) * 3 * NumFaces;
349 Объявляет — const int64 CacheSize64 = HeaderSize + CoordsSize + IndicesSize;
351 Если (!IntFitsIn<int32>(CacheSize64))
353   Вызывает UE_LOGF(LogNavigation, Warning, "%s Can't cache collision data (expected size would be %lld). " "See other warnings, like logs about collision geometry triangle count.", __FUNCTION__, CacheSize64)
358   Записывает в HeaderInfo.Validation.DataSize значение 0
359   Записывает в HeaderInfo.NumFaces значение 0
360   Записывает в HeaderInfo.NumVerts значение 0
361   Записывает в HeaderInfo.SlopeOverride значение GeomExport.SlopeOverride
364   Вызывает GeomExport.Data->CollisionData.Empty(HeaderSize)
365   Вызывает GeomExport.Data->CollisionData.AddUninitialized(HeaderSize)
367   Объявляет — uint8* RawMemory = GeomExport.Data->CollisionData.GetData();
368   Объявляет — FRecastGeometryCache* CacheMemory = (FRecastGeometryCache*)RawMemory;
370   Записывает в CacheMemory->Header значение HeaderInfo
371   Записывает в CacheMemory->Verts значение nullptr
372   Записывает в CacheMemory->Indices значение nullptr
373   Завершает вызов без значения
376 Объявляет — const int32 CacheSize = (int32)CacheSize64;
377 Записывает в HeaderInfo.Validation.DataSize значение CacheSize
380 Вызывает GeomExport.Data->CollisionData.Empty(CacheSize)
381 Вызывает GeomExport.Data->CollisionData.AddUninitialized(CacheSize)
384 Объявляет — uint8* RawMemory = GeomExport.Data->CollisionData.GetData();
385 Объявляет — FRecastGeometryCache* CacheMemory = (FRecastGeometryCache*)RawMemory;
386 Записывает в CacheMemory->Header значение HeaderInfo
387 Записывает в CacheMemory->Verts значение nullptr
388 Записывает в CacheMemory->Indices значение nullptr
390 Вызывает FMemory::Memcpy(RawMemory + HeaderSize, GeomExport.VertexBuffer.GetData(), CoordsSize)
391 Вызывает FMemory::Memcpy(RawMemory + HeaderSize + CoordsSize, GeomExport.IndexBuffer.GetData(), IndicesSize)
```

<a id="sym-1482136"></a>

## RecastGeometryExport::ExportChaosTriMesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 394 · function

```
void RecastGeometryExport::ExportChaosTriMesh(const Chaos::FTriangleMeshImplicitObject * const TriMesh,const FTransform & LocalToWorld,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,FBox & UnrealBounds)
```

AST · строки 394–466

```
398 Если (TriMesh == nullptr)
400   Завершает вызов без значения
403 Объявляет — using namespace Chaos;
405 Объявляет — int32 VertOffset = VertexBuffer.Num() / 3;
407 Объявляет — auto LambdaHelper = [&](const auto& Triangles) { int32 NumTris = Triangles.Num(); const Chaos::FTriangleMeshImplicitObject::ParticlesType& Vertices = TriMesh->Particles(); VertexBuffer.Reserve(VertexBuffer.Num() + NumTris * 9); IndexBuffer.Reserve(IndexBuffer.Num() + NumTris * 3); const bool bFlipCullMode = (LocalToWorld.GetDeterminant() < 0.f); const int32 IndexOrder[3] = { bFlipCullMode ? 0 : 2, 1, bFlipCullMode ? 2 : 0 }; #if SHOW_NAV_EXPORT_PREVIEW UWorld* DebugWorld = FindEditorWorld(); #endif // SHOW_NAV_EXPORT_PREVIEW for (int32 TriIdx = 0; TriIdx < NumTris; ++TriIdx) { for (int32 i = 0; i < 3; i++) { const FVector UnrealCoords = LocalToWorld.TransformPosition((FVector)Vertices.GetX(Triangles[TriIdx][i])); UnrealBounds += UnrealCoords; VertexBuffer.Add(UnrealCoords.X); VertexBuffer.Add(UnrealCoords.Y); VertexBuffer.Add(UnrealCoords.Z); } IndexBuffer.Add(VertOffset + IndexOrder[0]); IndexBuffer.Add(VertOffset + IndexOrder[1]); IndexBuffer.Add(VertOffset + IndexOrder[2]); #if SHOW_NAV_EXPORT_PREVIEW if (DebugWorld) { FVector V0(VertexBuffer[(VertOffset + IndexOrder[0]) * 3 + 0], VertexBuffer[(VertOffset + IndexOrder[0]) * 3 + 1], VertexBuffer[(VertOffset + IndexOrder[0]) * 3 + 2]); FVector V1(VertexBuffer[(VertOffset + IndexOrder[1]) * 3 + 0], VertexBuffer[(VertOffset + IndexOrder[1]) * 3 + 1], VertexBuffer[(VertOffset + IndexOrder[1]) * 3 + 2]); FVector V2(VertexBuffer[(VertOffset + IndexOrder[2]) * 3 + 0], VertexBuffer[(VertOffset + IndexOrder[2]) * 3 + 1], VertexBuffer[(VertOffset + IndexOrder[2]) * 3 + 2]); DrawDebugLine(DebugWorld, V0, V1, bFlipCullMode ? FColor::Red : FColor::Blue, true); DrawDebugLine(DebugWorld, V1, V2, bFlipCullMode ? FColor::Red : FColor::Blue, true); DrawDebugLine(DebugWorld, V2, V0, bFlipCullMode ? FColor::Red : FColor::Blue, true); } #endif // SHOW_NAV_EXPORT_PREVIEW VertOffset += 3; } };
457 Объявляет — const FTrimeshIndexBuffer& IdxBuffer = TriMesh->Elements();
458 Если (IdxBuffer.RequiresLargeIndices())
460   Вызывает LambdaHelper(IdxBuffer.GetLargeIndexBuffer())
462 Иначе
464   Вызывает LambdaHelper(IdxBuffer.GetSmallIndexBuffer())
```

<a id="sym-1482137"></a>

## RecastGeometryExport::ExportChaosTriMesh::__anon859edb930102

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 408 · function

```
RecastGeometryExport::ExportChaosTriMesh::__anon859edb930102(const auto& Triangles)
```

Лямбда AST · строки 408–454

```
407 Захват лямбды — [&]
409 Объявляет — int32 NumTris = Triangles.Num();
410 Объявляет — const Chaos::FTriangleMeshImplicitObject::ParticlesType& Vertices = TriMesh->Particles();
412 Вызывает VertexBuffer.Reserve(VertexBuffer.Num() + NumTris * 9)
413 Вызывает IndexBuffer.Reserve(IndexBuffer.Num() + NumTris * 3)
415 Объявляет — const bool bFlipCullMode = (LocalToWorld.GetDeterminant() < 0.f);
417 Объявляет — const int32 IndexOrder[3] = { bFlipCullMode ? 0 : 2, 1, bFlipCullMode ? 2 : 0 };
419 Ветка препроцессора — #if SHOW_NAV_EXPORT_PREVIEW
420   Объявляет — UWorld* DebugWorld = FindEditorWorld();
423 Цикл — for (int32 TriIdx = 0; TriIdx < NumTris; ++TriIdx)
425   Цикл — for (int32 i = 0; i < 3; i++)
427     Объявляет — const FVector UnrealCoords = LocalToWorld.TransformPosition((FVector)Vertices.GetX(Triangles[TriIdx][i]));
428     Обновляет UnrealBounds операцией += с UnrealCoords
430     Вызывает VertexBuffer.Add(UnrealCoords.X)
431     Вызывает VertexBuffer.Add(UnrealCoords.Y)
432     Вызывает VertexBuffer.Add(UnrealCoords.Z)
435   Вызывает IndexBuffer.Add(VertOffset + IndexOrder[0])
436   Вызывает IndexBuffer.Add(VertOffset + IndexOrder[1])
437   Вызывает IndexBuffer.Add(VertOffset + IndexOrder[2])
439   Ветка препроцессора — #if SHOW_NAV_EXPORT_PREVIEW
440     Если (DebugWorld)
442       Объявляет — FVector V0(VertexBuffer[(VertOffset + IndexOrder[0]) * 3 + 0], VertexBuffer[(VertOffset + IndexOrder[0]) * 3 + 1], VertexBuffer[(VertOffset + IndexOrder[0]) * 3 + 2]);
443       Объявляет — FVector V1(VertexBuffer[(VertOffset + IndexOrder[1]) * 3 + 0], VertexBuffer[(VertOffset + IndexOrder[1]) * 3 + 1], VertexBuffer[(VertOffset + IndexOrder[1]) * 3 + 2]);
444       Объявляет — FVector V2(VertexBuffer[(VertOffset + IndexOrder[2]) * 3 + 0], VertexBuffer[(VertOffset + IndexOrder[2]) * 3 + 1], VertexBuffer[(VertOffset + IndexOrder[2]) * 3 + 2]);
446       Вызывает DrawDebugLine(DebugWorld, V0, V1, bFlipCullMode ? FColor::Red : FColor::Blue, true)
447       Вызывает DrawDebugLine(DebugWorld, V1, V2, bFlipCullMode ? FColor::Red : FColor::Blue, true)
448       Вызывает DrawDebugLine(DebugWorld, V2, V0, bFlipCullMode ? FColor::Red : FColor::Blue, true)
452   Обновляет VertOffset операцией += с 3
```

<a id="sym-1482138"></a>

## RecastGeometryExport::ExportChaosConvexMesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 470 · function

```
void RecastGeometryExport::ExportChaosConvexMesh(const FKConvexElem * const Convex,const FTransform & LocalToWorld,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,FBox & UnrealBounds)
```

AST · строки 470–543

```
474 Объявляет — using namespace Chaos;
476 Если (Convex == nullptr)
478   Завершает вызов без значения
482 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NavMesh_ExportChaosConvexMesh)
484 Объявляет — int32 VertOffset = VertexBuffer.Num() / 3;
486 Вызывает VertexBuffer.Reserve(VertexBuffer.Num() + Convex->VertexData.Num() * 3)
487 Вызывает IndexBuffer.Reserve(IndexBuffer.Num() + Convex->IndexData.Num())
489 Ветка препроцессора — #if SHOW_NAV_EXPORT_PREVIEW
490   Объявляет — UWorld* DebugWorld = FindEditorWorld();
493 Если (Convex->VertexData.Num())
495   Если (Convex->IndexData.Num() == 0)
497     Вызывает UE_LOGF(LogNavigation, Verbose, "Zero indices in convex.")
498     Завершает вызов без значения
501   Если (Convex->IndexData.Num() % 3 != 0)
503     Вызывает UE_LOGF(LogNavigation, Verbose, "Invalid indices in convex.")
504     Завершает вызов без значения
508 Перебор — for (const FVector& Vertex : Convex->VertexData)
510   Объявляет — const FVector UnrealCoord = LocalToWorld.TransformPosition(Vertex);
511   Обновляет UnrealBounds операцией += с UnrealCoord
513   Вызывает VertexBuffer.Add(UnrealCoord.X)
514   Вызывает VertexBuffer.Add(UnrealCoord.Y)
515   Вызывает VertexBuffer.Add(UnrealCoord.Z)
518 Если (Convex->IndexData.Num() % 3 == 0)
520   Цикл — for (int32 i = 0; i < Convex->IndexData.Num(); i += 3)
522     Вызывает IndexBuffer.Add(VertOffset + Convex->IndexData[i])
523     Вызывает IndexBuffer.Add(VertOffset + Convex->IndexData[i + 2])
524     Вызывает IndexBuffer.Add(VertOffset + Convex->IndexData[i + 1])
528 Ветка препроцессора — #if SHOW_NAV_EXPORT_PREVIEW
529   Если (DebugWorld)
531     Цикл — for (int32 Index = VertOffset; Index < VertexBuffer.Num(); Index += 3)
533       Объявляет — FVector V0(VertexBuffer[IndexBuffer[Index] * 3], VertexBuffer[IndexBuffer[Index] * 3 + 1], VertexBuffer[IndexBuffer[Index] * 3] + 2);
534       Объявляет — FVector V1(VertexBuffer[IndexBuffer[Index + 1] * 3], VertexBuffer[IndexBuffer[Index + 1] * 3 + 1], VertexBuffer[IndexBuffer[Index + 1] * 3] + 2);
535       Объявляет — FVector V2(VertexBuffer[IndexBuffer[Index + 2] * 3], VertexBuffer[IndexBuffer[Index + 2] * 3 + 1], VertexBuffer[IndexBuffer[Index + 2] * 3] + 2);
537       Вызывает DrawDebugLine(DebugWorld, V0, V1, FColor::Blue, true)
538       Вызывает DrawDebugLine(DebugWorld, V1, V2, FColor::Blue, true)
539       Вызывает DrawDebugLine(DebugWorld, V2, V0, FColor::Blue, true)
```

<a id="sym-1482139"></a>

## RecastGeometryExport::ExportChaosHeightField

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 545 · function

```
void RecastGeometryExport::ExportChaosHeightField(const Chaos::FHeightField * const HeightField,const FTransform & LocalToWorld,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,FBox & UnrealBounds)
```

AST · строки 545–614

```
549 Объявляет — using namespace Chaos;
551 Если (HeightField == nullptr)
553   Завершает вызов без значения
556 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NavMesh_ExportChaosHeightField)
558 Объявляет — const int32 NumRows = HeightField->GetNumRows();
559 Объявляет — const int32 NumCols = HeightField->GetNumCols();
560 Объявляет — const int32 VertexCount = NumRows * NumCols;
562 Объявляет — const int32 VertOffset = VertexBuffer.Num() / 3;
563 Объявляет — const int32 NumQuads = (NumRows - 1) * (NumCols - 1);
565 Вызывает VertexBuffer.Reserve(VertexBuffer.Num() + VertexCount * 3)
566 Вызывает IndexBuffer.Reserve(IndexBuffer.Num() + NumQuads * 6)
568 Объявляет — const bool bMirrored = (LocalToWorld.GetDeterminant() < 0.f);
570 Цикл — for(int32 Y = 0; Y < NumRows; Y++)
572   Цикл — for(int32 X = 0; X < NumCols; X++)
574     Объявляет — const int32 SampleIdx = Y * NumCols + X;
576     Объявляет — const FVector UnrealCoords = LocalToWorld.TransformPosition(FVector(X, Y, HeightField->GetHeight(SampleIdx)));
577     Обновляет UnrealBounds операцией += с UnrealCoords
579     Вызывает VertexBuffer.Add(UnrealCoords.X)
580     Вызывает VertexBuffer.Add(UnrealCoords.Y)
581     Вызывает VertexBuffer.Add(UnrealCoords.Z)
585 Цикл — for(int32 Y = 0; Y < NumRows - 1; Y++)
587   Цикл — for(int32 X = 0; X < NumCols - 1; X++)
589     Если (HeightField->IsHole(X, Y))
591       Переходит к следующей итерации — continue;
594     Объявляет — const int32 I0 = Y * NumCols + X;
595     Объявляет — int32 I1 = I0 + 1;
596     Объявляет — int32 I2 = I0 + NumCols;
597     Объявляет — const int32 I3 = I2 + 1;
599     Если (bMirrored)
602       Вызывает Swap(I1, I2)
605     Вызывает IndexBuffer.Add(VertOffset + I0)
606     Вызывает IndexBuffer.Add(VertOffset + I3)
607     Вызывает IndexBuffer.Add(VertOffset + I1)
609     Вызывает IndexBuffer.Add(VertOffset + I0)
610     Вызывает IndexBuffer.Add(VertOffset + I2)
611     Вызывает IndexBuffer.Add(VertOffset + I3)
```

<a id="sym-1482140"></a>

## RecastGeometryExport::ExportChaosHeightFieldSlice

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 616 · function

```
void RecastGeometryExport::ExportChaosHeightFieldSlice(const FNavHeightfieldSamples & PrefetchedHeightfieldSamples,const int32 NumRows,const int32 NumCols,const FTransform & LocalToWorld,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,const FBox & SliceBox,FBox & UnrealBounds)
```

AST · строки 616–696

```
620 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NavMesh_ExportChaosHeightFieldSlice)
623 Объявляет — const FBox LocalBox = SliceBox.TransformBy(LocalToWorld.Inverse());
624 Объявляет — const bool bMirrored = (LocalToWorld.GetDeterminant() < 0.f);
626 Объявляет — const int32 MinX = FMath::Clamp(FMath::FloorToInt32(LocalBox.Min.X) - 1, 0, NumCols);
627 Объявляет — const int32 MinY = FMath::Clamp(FMath::FloorToInt32(LocalBox.Min.Y) - 1, 0, NumRows);
628 Объявляет — const int32 MaxX = FMath::Clamp(FMath::CeilToInt32(LocalBox.Max.X) + 1, 0, NumCols);
629 Объявляет — const int32 MaxY = FMath::Clamp(FMath::CeilToInt32(LocalBox.Max.Y) + 1, 0, NumRows);
630 Объявляет — const int32 SizeX = MaxX - MinX;
631 Объявляет — const int32 SizeY = MaxY - MinY;
633 Если (SizeX <= 0 || SizeY <= 0)
636   Завершает вызов без значения
639 Объявляет — const int32 VertOffset = VertexBuffer.Num() / 3;
640 Объявляет — const int32 NumVerts = SizeX * SizeY;
641 Объявляет — const int32 NumQuads = (SizeX - 1) * (SizeY - 1);
643 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastGeometryExport_AllocatingMemory)
644 Вызывает VertexBuffer.Reserve(VertexBuffer.Num() + NumVerts * 3)
645 Вызывает IndexBuffer.Reserve(IndexBuffer.Num() + NumQuads * 3 * 2)
648 Цикл — for (int32 IdxY = 0; IdxY < SizeY; IdxY++)
650   Цикл — for (int32 IdxX = 0; IdxX < SizeX; IdxX++)
652     Объявляет — const int32 CoordX = IdxX + MinX;
653     Объявляет — const int32 CoordY = IdxY + MinY;
654     Объявляет — const int32 SampleIdx = CoordY * NumCols + CoordX;
657     Объявляет — const FVector UnrealCoords = LocalToWorld.TransformPosition(FVector(CoordX, CoordY, PrefetchedHeightfieldSamples.Heights[SampleIdx]));
658     Вызывает VertexBuffer.Add(UnrealCoords.X)
659     Вызывает VertexBuffer.Add(UnrealCoords.Y)
660     Вызывает VertexBuffer.Add(UnrealCoords.Z)
664 Цикл — for (int32 IdxY = 0; IdxY < SizeY - 1; IdxY++)
666   Цикл — for (int32 IdxX = 0; IdxX < SizeX - 1; IdxX++)
668     Объявляет — const int32 CoordX = IdxX + MinX;
669     Объявляет — const int32 CoordY = IdxY + MinY;
670     Объявляет — const int32 SampleIdx = CoordY * (NumCols-1) + CoordX;
672     Объявляет — const bool bIsHole = PrefetchedHeightfieldSamples.Holes[SampleIdx];
673     Если (bIsHole)
675       Переходит к следующей итерации — continue;
678     Объявляет — const int32 I0 = IdxY * SizeX + IdxX;
679     Объявляет — int32 I1 = I0 + 1;
680     Объявляет — int32 I2 = I0 + SizeX;
681     Объявляет — const int32 I3 = I2 + 1;
682     Если (bMirrored)
684       Вызывает Swap(I1, I2)
687     Вызывает IndexBuffer.Add(VertOffset + I0)
688     Вызывает IndexBuffer.Add(VertOffset + I3)
689     Вызывает IndexBuffer.Add(VertOffset + I1)
691     Вызывает IndexBuffer.Add(VertOffset + I0)
692     Вызывает IndexBuffer.Add(VertOffset + I2)
693     Вызывает IndexBuffer.Add(VertOffset + I3)
```

<a id="sym-1482141"></a>

## RecastGeometryExport::ExportCustomMesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 699 · function

```
void RecastGeometryExport::ExportCustomMesh(const FVector * InVertices,int32 NumVerts,const int32 * InIndices,int32 NumIndices,const FTransform & LocalToWorld,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,FBox & UnrealBounds)
```

AST · строки 699–754

```
702 Если (NumVerts <= 0 || NumIndices <= 0)
704   Завершает вызов без значения
707 Если (InVertices == nullptr || InIndices == nullptr)
709   Завершает вызов без значения
712 Объявляет — int32 VertOffset = VertexBuffer.Num() / 3;
713 Вызывает VertexBuffer.Reserve(VertexBuffer.Num() + NumVerts*3)
714 Вызывает IndexBuffer.Reserve(IndexBuffer.Num() + NumIndices)
716 Объявляет — const bool bFlipCullMode = (LocalToWorld.GetDeterminant() < 0.f);
717 Объявляет — const int32 IndexOrder[3] = { bFlipCullMode ? 2 : 0, 1, bFlipCullMode ? 0 : 2 };
719 Ветка препроцессора — #if SHOW_NAV_EXPORT_PREVIEW
720   Объявляет — UWorld* DebugWorld = FindEditorWorld();
724 Цикл — for (int32 i = 0; i < NumVerts; ++i)
726   Объявляет — const FVector UnrealCoords = LocalToWorld.TransformPosition(InVertices[i]);
727   Обновляет UnrealBounds операцией += с UnrealCoords
729   Вызывает VertexBuffer.Add(UnrealCoords.X)
730   Вызывает VertexBuffer.Add(UnrealCoords.Y)
731   Вызывает VertexBuffer.Add(UnrealCoords.Z)
735 Цикл — for (int32 i = 0; i < NumIndices; i += 3)
737   Вызывает IndexBuffer.Add(InIndices[i + IndexOrder[0]] + VertOffset)
738   Вызывает IndexBuffer.Add(InIndices[i + IndexOrder[1]] + VertOffset)
739   Вызывает IndexBuffer.Add(InIndices[i + IndexOrder[2]] + VertOffset)
741   Ветка препроцессора — #if SHOW_NAV_EXPORT_PREVIEW
742     Если (DebugWorld)
744       Объявляет — FVector V0(VertexBuffer[(VertOffset + InIndices[i + IndexOrder[0]]) * 3+0], VertexBuffer[(VertOffset + InIndices[i + IndexOrder[0]]) * 3+1], VertexBuffer[(VertOffset + InIndices[i + IndexOrder[0]]) * 3+2]);
745       Объявляет — FVector V1(VertexBuffer[(VertOffset + InIndices[i + IndexOrder[1]]) * 3+0], VertexBuffer[(VertOffset + InIndices[i + IndexOrder[1]]) * 3+1], VertexBuffer[(VertOffset + InIndices[i + IndexOrder[1]]) * 3+2]);
746       Объявляет — FVector V2(VertexBuffer[(VertOffset + InIndices[i + IndexOrder[2]]) * 3+0], VertexBuffer[(VertOffset + InIndices[i + IndexOrder[2]]) * 3+1], VertexBuffer[(VertOffset + InIndices[i + IndexOrder[2]]) * 3+2]);
748       Вызывает DrawDebugLine(DebugWorld, V0, V1, bFlipCullMode ? FColor::Red : FColor::Blue, true)
749       Вызывает DrawDebugLine(DebugWorld, V1, V2, bFlipCullMode ? FColor::Red : FColor::Blue, true)
750       Вызывает DrawDebugLine(DebugWorld, V2, V0, bFlipCullMode ? FColor::Red : FColor::Blue, true)
```

<a id="sym-1482142"></a>

## RecastGeometryExport::AddFacesToRecast

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 757 · function

```
void RecastGeometryExport::AddFacesToRecast(TArray<FVector,OtherAllocator> & InVerts,TArray<int32,OtherAllocator> & InFaces,TNavStatArray<FVector::FReal> & OutVerts,TNavStatArray<int32> & OutIndices,FBox & UnrealBounds)
```

AST · строки 757–785

```
761 Объявляет — int32 StartVertOffset = OutVerts.Num();
762 Если (StartVertOffset > 0)
764   Объявляет — const int32 FirstIndex = OutIndices.AddUninitialized(InFaces.Num());
765   Цикл — for (int32 Idx=0; Idx < InFaces.Num(); ++Idx)
767     Записывает в OutIndices[FirstIndex + Idx] значение InFaces[Idx]+StartVertOffset
770 Иначе
772   Вызывает OutIndices.Append(InFaces)
776 Цикл — for (int32 i = 0; i < InVerts.Num(); i++)
778   Объявляет — const FVector& RecastCoords = InVerts[i];
779   Вызывает OutVerts.Add(RecastCoords.X)
780   Вызывает OutVerts.Add(RecastCoords.Y)
781   Вызывает OutVerts.Add(RecastCoords.Z)
783   Обновляет UnrealBounds операцией += с Recast2UnrealPoint(RecastCoords)
```

<a id="sym-1482143"></a>

## RecastGeometryExport::ExportRigidBodyConvexElements

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 787 · function

```
void RecastGeometryExport::ExportRigidBodyConvexElements(UBodySetup & BodySetup,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,TNavStatArray<int32> & ShapeBuffer,FBox & UnrealBounds,const FTransform & LocalToWorld)
```

AST · строки 787–803

```
790 Объявляет — const int32 ConvexCount = BodySetup.AggGeom.ConvexElems.Num();
791 Объявляет — FKConvexElem const* ConvexElem = BodySetup.AggGeom.ConvexElems.GetData();
793 Цикл — for (int32 i = 0; i < ConvexCount; ++i, ++ConvexElem)
796   Вызывает ShapeBuffer.Add(VertexBuffer.Num() / 3)
798   Если (ConvexElem->GetChaosConvexMesh())
800     Вызывает ExportChaosConvexMesh(ConvexElem, ConvexElem->GetTransform() * LocalToWorld, VertexBuffer, IndexBuffer, UnrealBounds)
```

<a id="sym-1482144"></a>

## RecastGeometryExport::ExportRigidBodyTriMesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 805 · function

```
void RecastGeometryExport::ExportRigidBodyTriMesh(UBodySetup & BodySetup,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,FBox & UnrealBounds,const FTransform & LocalToWorld)
```

AST · строки 805–815

```
808 Если (BodySetup.GetCollisionTraceFlag() == CTF_UseComplexAsSimple)
810   Перебор — for(const auto& TriMesh : BodySetup.TriMeshGeometries)
812     Вызывает ExportChaosTriMesh(TriMesh.GetReference(), LocalToWorld, VertexBuffer, IndexBuffer, UnrealBounds)
```

<a id="sym-1482145"></a>

## RecastGeometryExport::ExportRigidBodyBoxElements

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 817 · function

```
void RecastGeometryExport::ExportRigidBodyBoxElements(const FKAggregateGeom & AggGeom,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,TNavStatArray<int32> & ShapeBuffer,FBox & UnrealBounds,const FTransform & LocalToWorld,const int32 NumExistingVerts=0)
```

AST · строки 817–865

```
820 Цикл — for (int32 i = 0; i < AggGeom.BoxElems.Num(); i++)
822   Объявляет — const FKBoxElem& BoxInfo = AggGeom.BoxElems[i];
823   Объявляет — const FMatrix ElemTM = BoxInfo.GetTransform().ToMatrixWithScale() * LocalToWorld.ToMatrixWithScale();
824   Объявляет — const FVector Extent(BoxInfo.X * 0.5f, BoxInfo.Y * 0.5f, BoxInfo.Z * 0.5f);
826   Объявляет — const int32 VertBase = NumExistingVerts + (VertexBuffer.Num() / 3);
829   Вызывает ShapeBuffer.Add(VertBase)
832   Объявляет — FVector UnrealVerts[] = { ElemTM.TransformPosition(FVector(-Extent.X, -Extent.Y, Extent.Z)), ElemTM.TransformPosition(FVector( Extent.X, -Extent.Y, Extent.Z)), ElemTM.TransformPosition(FVector(-Extent.X, -Extent.Y, -Extent.Z)), ElemTM.TransformPosition(FVector( Extent.X, -Extent.Y, -Extent.Z)), ElemTM.TransformPosition(FVector(-Extent.X, Extent.Y, Extent.Z)), ElemTM.TransformPosition(FVector( Extent.X, Extent.Y, Extent.Z)), ElemTM.TransformPosition(FVector(-Extent.X, Extent.Y, -Extent.Z)), ElemTM.TransformPosition(FVector( Extent.X, Extent.Y, -Extent.Z)) };
843   Цикл — for (int32 iv = 0; iv < UE_ARRAY_COUNT(UnrealVerts); iv++)
845     Обновляет UnrealBounds операцией += с UnrealVerts[iv]
847     Вызывает VertexBuffer.Add(UnrealVerts[iv].X)
848     Вызывает VertexBuffer.Add(UnrealVerts[iv].Y)
849     Вызывает VertexBuffer.Add(UnrealVerts[iv].Z)
852   Вызывает IndexBuffer.Add(VertBase + 3)
852   Вызывает IndexBuffer.Add(VertBase + 2)
852   Вызывает IndexBuffer.Add(VertBase + 0)
853   Вызывает IndexBuffer.Add(VertBase + 3)
853   Вызывает IndexBuffer.Add(VertBase + 0)
853   Вызывает IndexBuffer.Add(VertBase + 1)
854   Вызывает IndexBuffer.Add(VertBase + 7)
854   Вызывает IndexBuffer.Add(VertBase + 3)
854   Вызывает IndexBuffer.Add(VertBase + 1)
855   Вызывает IndexBuffer.Add(VertBase + 7)
855   Вызывает IndexBuffer.Add(VertBase + 1)
855   Вызывает IndexBuffer.Add(VertBase + 5)
856   Вызывает IndexBuffer.Add(VertBase + 6)
856   Вызывает IndexBuffer.Add(VertBase + 7)
856   Вызывает IndexBuffer.Add(VertBase + 5)
857   Вызывает IndexBuffer.Add(VertBase + 6)
857   Вызывает IndexBuffer.Add(VertBase + 5)
857   Вызывает IndexBuffer.Add(VertBase + 4)
858   Вызывает IndexBuffer.Add(VertBase + 2)
858   Вызывает IndexBuffer.Add(VertBase + 6)
858   Вызывает IndexBuffer.Add(VertBase + 4)
859   Вызывает IndexBuffer.Add(VertBase + 2)
859   Вызывает IndexBuffer.Add(VertBase + 4)
859   Вызывает IndexBuffer.Add(VertBase + 0)
860   Вызывает IndexBuffer.Add(VertBase + 1)
860   Вызывает IndexBuffer.Add(VertBase + 0)
860   Вызывает IndexBuffer.Add(VertBase + 4)
861   Вызывает IndexBuffer.Add(VertBase + 1)
861   Вызывает IndexBuffer.Add(VertBase + 4)
861   Вызывает IndexBuffer.Add(VertBase + 5)
862   Вызывает IndexBuffer.Add(VertBase + 7)
862   Вызывает IndexBuffer.Add(VertBase + 6)
862   Вызывает IndexBuffer.Add(VertBase + 2)
863   Вызывает IndexBuffer.Add(VertBase + 7)
863   Вызывает IndexBuffer.Add(VertBase + 2)
863   Вызывает IndexBuffer.Add(VertBase + 3)
```

<a id="sym-1482146"></a>

## RecastGeometryExport::ExportRigidBodySphylElements

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 867 · function

```
void RecastGeometryExport::ExportRigidBodySphylElements(const FKAggregateGeom & AggGeom,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,TNavStatArray<int32> & ShapeBuffer,FBox & UnrealBounds,const FTransform & LocalToWorld,const int32 NumExistingVerts=0)
```

AST · строки 867–942

```
870 Объявляет — TArray<FVector> ArcVerts;
872 Цикл — for (int32 i = 0; i < AggGeom.SphylElems.Num(); i++)
874   Объявляет — const FKSphylElem& SphylInfo = AggGeom.SphylElems[i];
875   Объявляет — const FMatrix ElemTM = SphylInfo.GetTransform().ToMatrixWithScale() * LocalToWorld.ToMatrixWithScale();
877   Объявляет — const int32 VertBase = NumExistingVerts + (VertexBuffer.Num() / 3);
880   Вызывает ShapeBuffer.Add(VertBase)
882   Объявляет — const int32 NumSides = 16;
883   Объявляет — const int32 NumRings = (NumSides/2) + 1;
885   Вызывает ArcVerts.Reset()
886   Вызывает ArcVerts.AddZeroed(NumRings+1)
887   Цикл — for (int32 RingIdx=0; RingIdx<NumRings+1; RingIdx++)
889     Объявляет — FVector::FReal Angle;
890     Объявляет — FVector::FReal ZOffset;
891     Если (RingIdx <= NumSides/4)
893       Записывает в Angle значение ((FVector::FReal)RingIdx/(NumRings-1)) * (FVector::FReal)DOUBLE_PI
894       Записывает в ZOffset значение 0.5f * SphylInfo.Length
896     Иначе
898       Записывает в Angle значение ((FVector::FReal)(RingIdx-1)/(NumRings-1)) * (FVector::FReal)DOUBLE_PI
899       Записывает в ZOffset значение -0.5f * SphylInfo.Length
903     Объявляет — FVector SpherePos;
904     Записывает в SpherePos.X значение 0.0f
905     Записывает в SpherePos.Y значение SphylInfo.Radius * FMath::Sin(Angle)
906     Записывает в SpherePos.Z значение SphylInfo.Radius * FMath::Cos(Angle)
908     Записывает в ArcVerts[RingIdx] значение SpherePos + FVector(0,0,ZOffset)
912   Цикл — for (int32 SideIdx=0; SideIdx<NumSides+1; SideIdx++)
914     Объявляет — const FRotator ArcRotator(0, 360.f * ((float)SideIdx/NumSides), 0);
915     Объявляет — const FRotationMatrix ArcRot( ArcRotator );
916     Объявляет — const FMatrix ArcTM = ArcRot * ElemTM;
918     Цикл — for(int32 VertIdx=0; VertIdx<NumRings+1; VertIdx++)
920       Объявляет — const FVector UnrealVert = ArcTM.TransformPosition(ArcVerts[VertIdx]);
921       Обновляет UnrealBounds операцией += с UnrealVert
923       Вызывает VertexBuffer.Add(UnrealVert.X)
924       Вызывает VertexBuffer.Add(UnrealVert.Y)
925       Вызывает VertexBuffer.Add(UnrealVert.Z)
930   Цикл — for (int32 SideIdx=0; SideIdx<NumSides; SideIdx++)
932     Объявляет — const int32 a0start = VertBase + ((SideIdx+0) * (NumRings+1));
933     Объявляет — const int32 a1start = VertBase + ((SideIdx+1) * (NumRings+1));
935     Цикл — for (int32 RingIdx=0; RingIdx<NumRings; RingIdx++)
937       Вызывает IndexBuffer.Add(a0start + RingIdx + 0)
937       Вызывает IndexBuffer.Add(a1start + RingIdx + 0)
937       Вызывает IndexBuffer.Add(a0start + RingIdx + 1)
938       Вызывает IndexBuffer.Add(a1start + RingIdx + 0)
938       Вызывает IndexBuffer.Add(a1start + RingIdx + 1)
938       Вызывает IndexBuffer.Add(a0start + RingIdx + 1)
```

<a id="sym-1482147"></a>

## RecastGeometryExport::ExportRigidBodySphereElements

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 944 · function

```
void RecastGeometryExport::ExportRigidBodySphereElements(const FKAggregateGeom & AggGeom,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,TNavStatArray<int32> & ShapeBuffer,FBox & UnrealBounds,const FTransform & LocalToWorld,const int32 NumExistingVerts=0)
```

AST · строки 944–1006

```
947 Объявляет — TArray<FVector> ArcVerts;
949 Цикл — for (int32 i = 0; i < AggGeom.SphereElems.Num(); i++)
951   Объявляет — const FKSphereElem& SphereInfo = AggGeom.SphereElems[i];
952   Объявляет — const FMatrix ElemTM = SphereInfo.GetTransform().ToMatrixWithScale() * LocalToWorld.ToMatrixWithScale();
954   Объявляет — const int32 VertBase = NumExistingVerts + (VertexBuffer.Num() / 3);
957   Вызывает ShapeBuffer.Add(VertBase)
959   Объявляет — const int32 NumSides = 16;
960   Объявляет — const int32 NumRings = (NumSides/2) + 1;
962   Вызывает ArcVerts.Reset()
963   Вызывает ArcVerts.AddZeroed(NumRings+1)
964   Цикл — for (int32 RingIdx=0; RingIdx<NumRings+1; RingIdx++)
966     Объявляет — FVector::FReal Angle = ((FVector::FReal)RingIdx/NumRings) * (FVector::FReal)DOUBLE_PI;
969     Объявляет — FVector& ArcVert = ArcVerts[RingIdx];
970     Записывает в ArcVert.X значение 0.0f
971     Записывает в ArcVert.Y значение SphereInfo.Radius * FMath::Sin(Angle)
972     Записывает в ArcVert.Z значение SphereInfo.Radius * FMath::Cos(Angle)
976   Цикл — for (int32 SideIdx=0; SideIdx<NumSides+1; SideIdx++)
978     Объявляет — const FRotator ArcRotator(0, 360.f * ((float)SideIdx/NumSides), 0);
979     Объявляет — const FRotationMatrix ArcRot( ArcRotator );
980     Объявляет — const FMatrix ArcTM = ArcRot * ElemTM;
982     Цикл — for(int32 VertIdx=0; VertIdx<NumRings+1; VertIdx++)
984       Объявляет — const FVector UnrealVert = ArcTM.TransformPosition(ArcVerts[VertIdx]);
985       Обновляет UnrealBounds операцией += с UnrealVert
987       Вызывает VertexBuffer.Add(UnrealVert.X)
988       Вызывает VertexBuffer.Add(UnrealVert.Y)
989       Вызывает VertexBuffer.Add(UnrealVert.Z)
994   Цикл — for (int32 SideIdx=0; SideIdx<NumSides; SideIdx++)
996     Объявляет — const int32 a0start = VertBase + ((SideIdx+0) * (NumRings+1));
997     Объявляет — const int32 a1start = VertBase + ((SideIdx+1) * (NumRings+1));
999     Цикл — for (int32 RingIdx=0; RingIdx<NumRings; RingIdx++)
1001       Вызывает IndexBuffer.Add(a0start + RingIdx + 0)
1001       Вызывает IndexBuffer.Add(a1start + RingIdx + 0)
1001       Вызывает IndexBuffer.Add(a0start + RingIdx + 1)
1002       Вызывает IndexBuffer.Add(a1start + RingIdx + 0)
1002       Вызывает IndexBuffer.Add(a1start + RingIdx + 1)
1002       Вызывает IndexBuffer.Add(a0start + RingIdx + 1)
```

<a id="sym-1482148"></a>

## RecastGeometryExport::ExportRigidBodySetup

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1008 · function

```
void RecastGeometryExport::ExportRigidBodySetup(UBodySetup & BodySetup,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,FBox & UnrealBounds,const FTransform & LocalToWorld)
```

AST · строки 1008–1023

```
1012 Вызывает BodySetup.CreatePhysicsMeshes()
1014 Объявляет — static TNavStatArray<int32> TemporaryShapeBuffer;
1016 Вызывает ExportRigidBodyTriMesh(BodySetup, VertexBuffer, IndexBuffer, UnrealBounds, LocalToWorld)
1017 Вызывает ExportRigidBodyConvexElements(BodySetup, VertexBuffer, IndexBuffer, TemporaryShapeBuffer, UnrealBounds, LocalToWorld)
1018 Вызывает ExportRigidBodyBoxElements(BodySetup.AggGeom, VertexBuffer, IndexBuffer, TemporaryShapeBuffer, UnrealBounds, LocalToWorld)
1019 Вызывает ExportRigidBodySphylElements(BodySetup.AggGeom, VertexBuffer, IndexBuffer, TemporaryShapeBuffer, UnrealBounds, LocalToWorld)
1020 Вызывает ExportRigidBodySphereElements(BodySetup.AggGeom, VertexBuffer, IndexBuffer, TemporaryShapeBuffer, UnrealBounds, LocalToWorld)
1022 Вызывает TemporaryShapeBuffer.Reset()
```

<a id="sym-1482149"></a>

## RecastGeometryExport::ExportObject

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1025 · function

```
void RecastGeometryExport::ExportObject(const FNavigationElement & Element,FRecastGeometryExport & GeomExport)
```

AST · строки 1025–1047

```
1027 Объявляет — const EHasCustomNavigableGeometry::Type GeometryExportType = Element.GetGeometryExportType();
1028 Если (GeometryExportType == EHasCustomNavigableGeometry::DontExport)
1030   Завершает вызов без значения
1033 Объявляет — bool bDefaultGeometryExportRequired = true;
1034 Если (GeometryExportType != EHasCustomNavigableGeometry::No)
1036   Вызывает Element.CustomGeometryExportDelegate.ExecuteIfBound(Element, GeomExport, bDefaultGeometryExportRequired)
1039 Если (UBodySetup* BodySetup = Element.GetBodySetup())
1041   Если (bDefaultGeometryExportRequired)
1043     Вызывает ExportRigidBodySetup(*BodySetup, GeomExport.VertexBuffer, GeomExport.IndexBuffer, GeomExport.Data->Bounds, Element.GetTransform())
1045   Записывает в GeomExport.SlopeOverride значение BodySetup->WalkableSlopeOverride
```

<a id="sym-1482150"></a>

## RecastGeometryExport::ValidateGeometryExport

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1050 · function

```
void RecastGeometryExport::ValidateGeometryExport(const FRecastGeometryExport & GeomExport)
```

AST · строки 1050–1075

```
1052 Если (const UObject* Owner = GeomExport.Data->SourceElement->GetWeakUObject().Get())
1054   Если (const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Owner->GetWorld()))
1056     Объявляет — constexpr int32 CoordinatePerTriangle = 9;
1057     Если (NavSys->GeometryExportTriangleCountWarningThreshold > 0 && (GeomExport.VertexBuffer.Num() / CoordinatePerTriangle) > NavSys->GeometryExportTriangleCountWarningThreshold)
1060       Объявляет — static uint32 LastNameHash = 0;
1061       Объявляет — const FString FullName = GeomExport.Data->SourceElement.Get().GetFullName();
1062       Объявляет — const uint32 NameHash = GetTypeHash(FullName);
1063       Если (NameHash != LastNameHash)
1065         Вызывает UE_LOGF(LogNavigation, Warning, "Exporting collision geometry with too many triangles (%i). This might cause performance and memory issues." " Add a simple collision or change GeometryExportVertexCountWarningThreshold. See '%ls'.", GeomExport.VertexBuffer.Num() / CoordinatePerTriangle, *FullName)
1071       Записывает в LastNameHash значение NameHash
```

<a id="sym-1482151"></a>

## RecastGeometryExport::TransformVertexSoupToRecast

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1078 · function

```
void RecastGeometryExport::TransformVertexSoupToRecast(const TArray<FVector> & VertexSoup,TNavStatArray<FVector> & Verts,TNavStatArray<int32> & Faces)
```

AST · строки 1078–1102

```
1080 Если (VertexSoup.Num() == 0)
1082   Завершает вызов без значения
1085 Вызывает check(VertexSoup.Num() % 3 == 0)
1087 Объявляет — const int32 StaticFacesCount = VertexSoup.Num() / 3;
1088 Объявляет — int32 VertsCount = Verts.Num();
1089 Объявляет — const FVector* Vertex = VertexSoup.GetData();
1091 Цикл — for (int32 k = 0; k < StaticFacesCount; ++k, Vertex += 3)
1093   Вызывает Verts.Add(Unreal2RecastPoint(Vertex[0]))
1094   Вызывает Verts.Add(Unreal2RecastPoint(Vertex[1]))
1095   Вызывает Verts.Add(Unreal2RecastPoint(Vertex[2]))
1096   Вызывает Faces.Add(VertsCount + 2)
1097   Вызывает Faces.Add(VertsCount + 1)
1098   Вызывает Faces.Add(VertsCount + 0)
1100   Обновляет VertsCount операцией += с 3
```

<a id="sym-1482152"></a>

## RecastGeometryExport::ConvertCoordDataToRecast

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1104 · function

```
void RecastGeometryExport::ConvertCoordDataToRecast(TNavStatArray<FVector::FReal> & Coords)
```

AST · строки 1104–1123

```
1106 Если (Coords.Num() == 0)
1108   Завершает вызов без значения
1111 Объявляет — FVector::FReal* CoordPtr = Coords.GetData();
1112 Объявляет — const int32 MaxIt = Coords.Num() / 3;
1113 Цикл — for (int32 i = 0; i < MaxIt; i++)
1115   Записывает в CoordPtr[0] значение -CoordPtr[0]
1117   Объявляет — const FVector::FReal TmpV = -CoordPtr[1];
1118   Записывает в CoordPtr[1] значение CoordPtr[2]
1119   Записывает в CoordPtr[2] значение TmpV
1121   Обновляет CoordPtr операцией += с 3
```

<a id="sym-1482153"></a>

## RecastGeometryExport::ExportVertexSoup

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1125 · function

```
void RecastGeometryExport::ExportVertexSoup(const TArray<FVector> & VertexSoup,TNavStatArray<FVector::FReal> & VertexBuffer,TNavStatArray<int32> & IndexBuffer,FBox & UnrealBounds)
```

AST · строки 1125–1156

```
1127 Если (VertexSoup.Num())
1129   Вызывает check(VertexSoup.Num() % 3 == 0)
1131   Объявляет — int32 VertBase = VertexBuffer.Num() / 3;
1132   Вызывает VertexBuffer.Reserve(VertexSoup.Num() * 3)
1133   Вызывает IndexBuffer.Reserve(VertexSoup.Num() / 3)
1135   Объявляет — const int32 NumVerts = VertexSoup.Num();
1136   Цикл — for (int32 i = 0; i < NumVerts; i++)
1138     Объявляет — const FVector& UnrealCoords = VertexSoup[i];
1139     Обновляет UnrealBounds операцией += с UnrealCoords
1141     Объявляет — const FVector RecastCoords = Unreal2RecastPoint(UnrealCoords);
1142     Вызывает VertexBuffer.Add(RecastCoords.X)
1143     Вызывает VertexBuffer.Add(RecastCoords.Y)
1144     Вызывает VertexBuffer.Add(RecastCoords.Z)
1147   Объявляет — const int32 NumFaces = VertexSoup.Num() / 3;
1148   Цикл — for (int32 i = 0; i < NumFaces; i++)
1150     Вызывает IndexBuffer.Add(VertBase + 2)
1151     Вызывает IndexBuffer.Add(VertBase + 1)
1152     Вызывает IndexBuffer.Add(VertBase + 0)
1153     Обновляет VertBase операцией += с 3
```

<a id="sym-1482154"></a>

## FRecastGeometryExport::FRecastGeometryExport

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1160 · function

```
FRecastGeometryExport::FRecastGeometryExport(FNavigationRelevantData & InData)
```

AST · строки 1160–1164

```
1161 Инициализирует — : Data(&InData)
1163 Записывает в Data->Bounds значение FBox(ForceInit)
```

<a id="sym-1482155"></a>

## FRecastGeometryExport::ExportChaosTriMesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1166 · function

```
void FRecastGeometryExport::ExportChaosTriMesh(const Chaos::FTriangleMeshImplicitObject * const TriMesh,const FTransform & LocalToWorld)
```

Передаёт управление RecastGeometryExport::ExportChaosTriMesh с аргументами TriMesh, LocalToWorld, VertexBuffer, IndexBuffer, Data->Bounds. Сам вызов записан как отдельная инструкция.

AST · строки 1166–1169

```
1168 Вызывает RecastGeometryExport::ExportChaosTriMesh(TriMesh, LocalToWorld, VertexBuffer, IndexBuffer, Data->Bounds)
```

<a id="sym-1482156"></a>

## FRecastGeometryExport::ExportChaosConvexMesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1171 · function

```
void FRecastGeometryExport::ExportChaosConvexMesh(const FKConvexElem * const Convex,const FTransform & LocalToWorld)
```

Передаёт управление RecastGeometryExport::ExportChaosConvexMesh с аргументами Convex, LocalToWorld, VertexBuffer, IndexBuffer, Data->Bounds. Сам вызов записан как отдельная инструкция.

AST · строки 1171–1174

```
1173 Вызывает RecastGeometryExport::ExportChaosConvexMesh(Convex, LocalToWorld, VertexBuffer, IndexBuffer, Data->Bounds)
```

<a id="sym-1482157"></a>

## FRecastGeometryExport::ExportChaosHeightField

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1176 · function

```
void FRecastGeometryExport::ExportChaosHeightField(const Chaos::FHeightField * const Heightfield,const FTransform & LocalToWorld)
```

Передаёт управление RecastGeometryExport::ExportChaosHeightField с аргументами Heightfield, LocalToWorld, VertexBuffer, IndexBuffer, Data->Bounds. Сам вызов записан как отдельная инструкция.

AST · строки 1176–1179

```
1178 Вызывает RecastGeometryExport::ExportChaosHeightField(Heightfield, LocalToWorld, VertexBuffer, IndexBuffer, Data->Bounds)
```

<a id="sym-1482158"></a>

## FRecastGeometryExport::ExportChaosHeightFieldSlice

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1181 · function

```
void FRecastGeometryExport::ExportChaosHeightFieldSlice(const FNavHeightfieldSamples & PrefetchedHeightfieldSamples,const int32 NumRows,const int32 NumCols,const FTransform & LocalToWorld,const FBox & SliceBox)
```

Передаёт управление RecastGeometryExport::ExportChaosHeightFieldSlice с аргументами PrefetchedHeightfieldSamples, NumRows, NumCols, LocalToWorld, VertexBuffer, IndexBuffer, SliceBox, Data->Bounds. Сам вызов записан как отдельная инструкция.

AST · строки 1181–1184

```
1183 Вызывает RecastGeometryExport::ExportChaosHeightFieldSlice(PrefetchedHeightfieldSamples, NumRows, NumCols, LocalToWorld, VertexBuffer, IndexBuffer, SliceBox, Data->Bounds)
```

<a id="sym-1482159"></a>

## FRecastGeometryExport::ExportCustomMesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1186 · function

```
void FRecastGeometryExport::ExportCustomMesh(const FVector * InVertices,int32 NumVerts,const int32 * InIndices,int32 NumIndices,const FTransform & LocalToWorld)
```

AST · строки 1186–1195

```
1188 Если (NumIndices % 3 != 0)
1190   Вызывает UE_LOGF(LogNavigation, Warning, "%s: InIndices doesn't represent a list of triangles. Skipping it [Data Owner: %ls]", __FUNCTION__, *GetDataOwnerName())
1191   Завершает вызов без значения
1194 Вызывает RecastGeometryExport::ExportCustomMesh(InVertices, NumVerts, InIndices, NumIndices, LocalToWorld, VertexBuffer, IndexBuffer, Data->Bounds)
```

<a id="sym-1482160"></a>

## FRecastGeometryExport::ExportRigidBodySetup

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1197 · function

```
void FRecastGeometryExport::ExportRigidBodySetup(UBodySetup & BodySetup,const FTransform & LocalToWorld)
```

Передаёт управление RecastGeometryExport::ExportRigidBodySetup с аргументами BodySetup, VertexBuffer, IndexBuffer, Data->Bounds, LocalToWorld. Сам вызов записан как отдельная инструкция.

AST · строки 1197–1200

```
1199 Вызывает RecastGeometryExport::ExportRigidBodySetup(BodySetup, VertexBuffer, IndexBuffer, Data->Bounds, LocalToWorld)
```

<a id="sym-1482161"></a>

## FRecastGeometryExport::AddNavModifiers

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1202 · function

```
void FRecastGeometryExport::AddNavModifiers(const FCompositeNavModifier & Modifiers)
```

Передаёт управление Data->Modifiers.Add с аргументами Modifiers. Сам вызов записан как отдельная инструкция.

AST · строки 1202–1205

```
1204 Вызывает Data->Modifiers.Add(Modifiers)
```

<a id="sym-1482162"></a>

## FRecastGeometryExport::SetNavDataPerInstanceTransformDelegate

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1207 · function

```
void FRecastGeometryExport::SetNavDataPerInstanceTransformDelegate(const FNavDataPerInstanceTransformDelegate & InDelegate)
```

Выполняет присваивание Data->NavDataPerInstanceTransformDelegate из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1207–1210

```
1209 Записывает в Data->NavDataPerInstanceTransformDelegate значение InDelegate
```

<a id="sym-1482163"></a>

## FRecastGeometryExport::ConvertVertexBufferToRecast

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1212 · function

```
void FRecastGeometryExport::ConvertVertexBufferToRecast()
```

AST · строки 1212–1221

```
1214 Если (VertexBuffer.Num() % 3 != 0)
1216   Вызывает UE_LOGF(LogNavigation, Warning, "%s: try to convert a vertex buffer that doesn't contain a list of vertex triplets. Skipping it [Data Owner: %ls]", __FUNCTION__, *GetDataOwnerName())
1217   Завершает вызов без значения
1220 Вызывает RecastGeometryExport::ConvertCoordDataToRecast(VertexBuffer)
```

<a id="sym-1482164"></a>

## FRecastGeometryExport::StoreCollisionCache

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1223 · function

```
void FRecastGeometryExport::StoreCollisionCache()
```

Передаёт управление RecastGeometryExport::StoreCollisionCache с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 1223–1226

```
1225 Вызывает RecastGeometryExport::StoreCollisionCache(*this)
```

<a id="sym-1482165"></a>

## FRecastGeometryExport::TransformVertexSoupToRecast

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1228 · function

```
void FRecastGeometryExport::TransformVertexSoupToRecast(const TArray<FVector> & VertexSoup,TNavStatArray<FVector> & Verts,TNavStatArray<int32> & Faces)
```

Передаёт управление RecastGeometryExport::TransformVertexSoupToRecast с аргументами VertexSoup, Verts, Faces. Сам вызов записан как отдельная инструкция.

AST · строки 1228–1231

```
1230 Вызывает RecastGeometryExport::TransformVertexSoupToRecast(VertexSoup, Verts, Faces)
```

<a id="sym-1482166"></a>

## FRecastGeometryExport::GetDataOwnerName

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1233 · function

```
FString FRecastGeometryExport::GetDataOwnerName() const
```

AST · строки 1233–1236

```
1235 Возвращает Data ? Data->SourceElement.Get().GetName() : TEXT("No Data")
```

<a id="sym-1482167"></a>

## GrowConvexHull

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1238 · function

```
void GrowConvexHull(const FVector::FReal ExpandBy,const TArray<FVector> & Verts,TArray<FVector> & OutResult)
```

AST · строки 1238–1369

```
1240 Если (Verts.Num() < 3)
1242   Завершает вызов без значения
1245 Операция — struct FSimpleLine { FVector P1, P2; FSimpleLine() {} FSimpleLine(FVector Point1, FVector Point2) : P1(Point1), P2(Point2) { } static FVector Intersection(const FSimpleLine& Line1, const FSimpleLine& Line2) { const FVector::FReal A1 = Line1.P2.X - Line1.P1.X; const FVector::FReal B1 = Line2.P1.X - Line2.P2.X; const FVector::FReal C1 = Line2.P1.X - Line1.P1.X; const FVector::FReal A2 = Line1.P2.Y - Line1.P1.Y; const FVector::FReal B2 = Line2.P1.Y - Line2.P2.Y; const FVector::FReal C2 = Line2.P1.Y - Line1.P1.Y; const FVector::FReal Denominator = A2*B1 - A1*B2; if (Denominator != 0) { const FVector::FReal t = (B1*C2 - B2*C1) / Denominator; return Line1.P1 + t * (Line1.P2 - Line1.P1); } return FVector::ZeroVector; } }
1277 Объявляет — TArray<FVector> AllVerts(Verts);
1278 Вызывает AllVerts.Add(Verts[0])
1279 Вызывает AllVerts.Add(Verts[1])
1281 Объявляет — const int32 VertsCount = AllVerts.Num();
1282 Объявляет — const FQuat Rotation90(FVector(0, 0, 1), FMath::DegreesToRadians(90.0));
1284 Объявляет — FVector::FReal RotationAngle = TNumericLimits<FVector::FReal>::Max();
1285 Цикл — for (int32 Index = 0; Index < VertsCount - 2; ++Index)
1287   Объявляет — const FVector& V1 = AllVerts[Index + 0];
1288   Объявляет — const FVector& V2 = AllVerts[Index + 1];
1289   Объявляет — const FVector& V3 = AllVerts[Index + 2];
1291   Объявляет — const FVector V01 = (V1 - V2).GetSafeNormal();
1292   Объявляет — const FVector V12 = (V2 - V3).GetSafeNormal();
1293   Объявляет — const FVector NV1 = Rotation90.RotateVector(V01);
1294   Объявляет — const FVector::FReal d = FVector::DotProduct(NV1, V12);
1296   Если (d < 0)
1299     Записывает в RotationAngle значение -90
1300     Выходит из ближайшего цикла или switch — break;
1302   Иначе
1302     Если (d > 0)
1305       Записывает в RotationAngle значение 90
1306       Выходит из ближайшего цикла или switch — break;
1311 Если (RotationAngle >= BIG_NUMBER)
1313   Завершает вызов без значения
1316 Объявляет — const FVector::FReal ExpansionThreshold = 2 * ExpandBy;
1317 Объявляет — const FVector::FReal ExpansionThresholdSQ = ExpansionThreshold * ExpansionThreshold;
1318 Объявляет — const FQuat Rotation(FVector(0, 0, 1), FMath::DegreesToRadians(RotationAngle));
1319 Объявляет — FSimpleLine PreviousLine;
1320 Вызывает OutResult.Reserve(Verts.Num())
1321 Цикл — for (int32 Index = 0; Index < VertsCount-2; ++Index)
1323   Объявляет — const FVector& V1 = AllVerts[Index + 0];
1324   Объявляет — const FVector& V2 = AllVerts[Index + 1];
1325   Объявляет — const FVector& V3 = AllVerts[Index + 2];
1327   Объявляет — FSimpleLine Line1;
1328   Если (Index > 0)
1330     Записывает в Line1 значение PreviousLine
1332   Иначе
1334     Объявляет — const FVector V01 = (V1 - V2).GetSafeNormal();
1335     Объявляет — const FVector N1 = Rotation.RotateVector(V01).GetSafeNormal();
1336     Объявляет — const FVector MoveDir1 = N1 * ExpandBy;
1337     Записывает в Line1 значение FSimpleLine(V1 + MoveDir1, V2 + MoveDir1)
1340   Объявляет — const FVector V12 = (V2 - V3).GetSafeNormal();
1341   Объявляет — const FVector N2 = Rotation.RotateVector(V12).GetSafeNormal();
1342   Объявляет — const FVector MoveDir2 = N2 * ExpandBy;
1343   Объявляет — const FSimpleLine Line2(V2 + MoveDir2, V3 + MoveDir2);
1345   Объявляет — const FVector NewPoint = FSimpleLine::Intersection(Line1, Line2);
1346   Если (NewPoint == FVector::ZeroVector)
1349     Вызывает OutResult.Add(V2 + MoveDir2)
1351   Иначе
1353     Объявляет — const FVector VectorToNewPoint = NewPoint - V2;
1354     Объявляет — const FVector::FReal DistToNewVector = VectorToNewPoint.SizeSquared2D();
1355     Если (DistToNewVector > ExpansionThresholdSQ)
1358       Объявляет — const FVector HelpPos = V2 + VectorToNewPoint.GetSafeNormal2D() * ExpandBy * 1.4142;
1359       Вызывает OutResult.Add(HelpPos)
1361     Иначе
1363       Вызывает OutResult.Add(NewPoint)
1367   Записывает в PreviousLine значение Line2
```

<a id="sym-1482168"></a>

## GrowConvexHull::FSimpleLine::FSimpleLine

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1249 · function

```
GrowConvexHull::FSimpleLine::FSimpleLine()
```

AST · строки 1249–1249

```
1249 Пустое тело функции.
```

<a id="sym-1482169"></a>

## GrowConvexHull::FSimpleLine::FSimpleLine

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1251 · function

```
GrowConvexHull::FSimpleLine::FSimpleLine(FVector Point1,FVector Point2)
```

AST · строки 1251–1255

```
1252 Инициализирует — : P1(Point1), P2(Point2)
1253 Пустое тело функции.
```

<a id="sym-1482170"></a>

## GrowConvexHull::FSimpleLine::Intersection

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1256 · function

```
FVector GrowConvexHull::FSimpleLine::Intersection(const FSimpleLine & Line1,const FSimpleLine & Line2)
```

AST · строки 1256–1274

```
1258 Объявляет — const FVector::FReal A1 = Line1.P2.X - Line1.P1.X;
1259 Объявляет — const FVector::FReal B1 = Line2.P1.X - Line2.P2.X;
1260 Объявляет — const FVector::FReal C1 = Line2.P1.X - Line1.P1.X;
1262 Объявляет — const FVector::FReal A2 = Line1.P2.Y - Line1.P1.Y;
1263 Объявляет — const FVector::FReal B2 = Line2.P1.Y - Line2.P2.Y;
1264 Объявляет — const FVector::FReal C2 = Line2.P1.Y - Line1.P1.Y;
1266 Объявляет — const FVector::FReal Denominator = A2*B1 - A1*B2;
1267 Если (Denominator != 0)
1269   Объявляет — const FVector::FReal t = (B1*C2 - B2*C1) / Denominator;
1270   Возвращает Line1.P1 + t * (Line1.P2 - Line1.P1)
1273 Возвращает FVector::ZeroVector
```

<a id="sym-1482171"></a>

## FOffMeshData::FOffMeshData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1379 · function

```
FOffMeshData::FOffMeshData()
```

AST · строки 1379–1379

```
1379 Инициализирует — : AreaClassToIdMap(NULL), FlagsPerArea(NULL)
1379 Пустое тело функции.
```

<a id="sym-1482172"></a>

## FOffMeshData::Reserve

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1381 · function

```
void FOffMeshData::Reserve(const uint32 ElementsCount)
```

Передаёт управление LinkParams.Reserve с аргументами ElementsCount. Сам вызов записан как отдельная инструкция.

AST · строки 1381–1384

```
1383 Вызывает LinkParams.Reserve(ElementsCount)
```

<a id="sym-1482173"></a>

## FOffMeshData::AddLink

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1386 · function

```
void FOffMeshData::AddLink(const FNavigationLink & Link,const FTransform & LocalToWorld,float DefaultSnapHeight,TFunctionRef<void (dtOffMeshLinkCreateParams &)> AddAreaID)
```

AST · строки 1386–1410

```
1388 Объявляет — dtOffMeshLinkCreateParams NewInfo;
1389 Вызывает FMemory::Memzero(NewInfo)
1392 Вызывает StoreUnrealPoint(NewInfo.vertsA0, LocalToWorld.TransformPosition(Link.Left))
1393 Вызывает StoreUnrealPoint(NewInfo.vertsB0, LocalToWorld.TransformPosition(Link.Right))
1395 Записывает в NewInfo.type значение DT_OFFMESH_CON_POINT | (Link.Direction == ENavLinkDirection::BothWays ? DT_OFFMESH_CON_BIDIR : 0) | (Link.bSnapToCheapestArea ? DT_OFFMESH_CON_CHEAPAREA : 0) | (Link.bIsGenerated ? DT_OFFMESH_CON_GENERATED : 0) | (Link.Direction == ENavLinkDirection::RightToLeft ? DT_OFFMESH_CON_REVERSED : 0)
1401 Записывает в NewInfo.snapRadius значение Link.SnapRadius
1402 Записывает в NewInfo.snapHeight значение Link.bUseSnapHeight ? Link.SnapHeight : DefaultSnapHeight
1403 Записывает в NewInfo.userID значение Link.NavLinkId.GetId()
1405 Вызывает AddAreaID(NewInfo)
1409 Вызывает LinkParams.Add(NewInfo)
```

<a id="sym-1482174"></a>

## FOffMeshData::AddLinks

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1412 · function

```
void FOffMeshData::AddLinks(const TArray<FNavigationLink> & Links,const FTransform & LocalToWorld,int32 AgentIndex,float DefaultSnapHeight)
```

AST · строки 1412–1437

```
1414 Цикл — for (int32 LinkIndex = 0; LinkIndex < Links.Num(); ++LinkIndex)
1416   Объявляет — const FNavigationLink& Link = Links[LinkIndex];
1417   Если (!Link.SupportedAgents.Contains(AgentIndex))
1419     Переходит к следующей итерации — continue;
1422   Вызывает AddLink(Link, LocalToWorld, DefaultSnapHeight, [&] (dtOffMeshLinkCreateParams& NewInfo) { UClass* AreaClass = Link.GetAreaClass(); const int32* AreaID = AreaClassToIdMap->Find(AreaClass); if (AreaID != nullptr) { NewInfo.area = IntCastChecked<unsigned char>(*AreaID); NewInfo.polyFlag = FlagsPerArea[*AreaID]; } else { UE_LOGF(LogNavigation, Warning, "FRecastTileGenerator: Trying to use undefined area class while defining Off-Mesh links! (%ls)", *GetNameSafe(AreaClass)); } })
```

<a id="sym-1482175"></a>

## FOffMeshData::AddLinks::__anon859edb930202

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1423 · function

```
FOffMeshData::AddLinks::__anon859edb930202(dtOffMeshLinkCreateParams& NewInfo)
```

Лямбда AST · строки 1423–1435

```
1422 Захват лямбды — [&]
1424 Объявляет — UClass* AreaClass = Link.GetAreaClass();
1425 Объявляет — const int32* AreaID = AreaClassToIdMap->Find(AreaClass);
1426 Если (AreaID != nullptr)
1428   Записывает в NewInfo.area значение IntCastChecked<unsigned char>(*AreaID)
1429   Записывает в NewInfo.polyFlag значение FlagsPerArea[*AreaID]
1431 Иначе
1433   Вызывает UE_LOGF(LogNavigation, Warning, "FRecastTileGenerator: Trying to use undefined area class while defining Off-Mesh links! (%ls)", *GetNameSafe(AreaClass))
```

<a id="sym-1482176"></a>

## FOffMeshData::AddLinks

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1439 · function

```
void FOffMeshData::AddLinks(const TInlineGeneratedNavLinkArray & Links,const FTransform & LocalToWorld,int32 AgentIndex,float DefaultSnapHeight)
```

AST · строки 1439–1456

```
1441 Цикл — for (int32 LinkIndex = 0; LinkIndex < Links.Num(); ++LinkIndex)
1443   Объявляет — const FGeneratedNavigationLink& Link = Links[LinkIndex];
1444   Если (!Link.SupportedAgents.Contains(AgentIndex))
1446     Переходит к следующей итерации — continue;
1449   Вызывает AddLink(Link, LocalToWorld, DefaultSnapHeight, [&] (dtOffMeshLinkCreateParams& NewInfo) { // area and polyFlag have already been resolved for generated links, jut copy them NewInfo.area = Link.generatedLinkArea; NewInfo.polyFlag = Link.generatedLinkPolyFlag; })
```

<a id="sym-1482177"></a>

## FOffMeshData::AddLinks::__anon859edb930302

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1450 · function

```
FOffMeshData::AddLinks::__anon859edb930302(dtOffMeshLinkCreateParams& NewInfo)
```

Лямбда AST · строки 1450–1454

```
1449 Захват лямбды — [&]
1452 Записывает в NewInfo.area значение Link.generatedLinkArea
1453 Записывает в NewInfo.polyFlag значение Link.generatedLinkPolyFlag
```

<a id="sym-1482178"></a>

## FOffMeshData::AddSegmentLinks

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1459 · function

```
void FOffMeshData::AddSegmentLinks(const TArray<FNavigationSegmentLink> & Links,const FTransform & LocalToWorld,int32 AgentIndex,float DefaultSnapHeight)
```

AST · строки 1459–1497

```
1461 Цикл — for (int32 LinkIndex = 0; LinkIndex < Links.Num(); ++LinkIndex)
1463   Объявляет — const FNavigationSegmentLink& Link = Links[LinkIndex];
1464   Если (!Link.SupportedAgents.Contains(AgentIndex))
1466     Переходит к следующей итерации — continue;
1469   Объявляет — dtOffMeshLinkCreateParams NewInfo;
1470   Вызывает FMemory::Memzero(NewInfo)
1473   Вызывает StoreUnrealPoint(NewInfo.vertsA0, LocalToWorld.TransformPosition(Link.LeftStart))
1474   Вызывает StoreUnrealPoint(NewInfo.vertsA1, LocalToWorld.TransformPosition(Link.LeftEnd))
1475   Вызывает StoreUnrealPoint(NewInfo.vertsB0, LocalToWorld.TransformPosition(Link.RightStart))
1476   Вызывает StoreUnrealPoint(NewInfo.vertsB1, LocalToWorld.TransformPosition(Link.RightEnd))
1478   Записывает в NewInfo.type значение DT_OFFMESH_CON_SEGMENT | (Link.Direction == ENavLinkDirection::BothWays ? DT_OFFMESH_CON_BIDIR : 0)
1479   Записывает в NewInfo.snapRadius значение Link.SnapRadius
1480   Записывает в NewInfo.snapHeight значение Link.bUseSnapHeight ? Link.SnapHeight : DefaultSnapHeight
1481   Записывает в NewInfo.userID значение Link.NavLinkId.GetId()
1483   Объявляет — UClass* AreaClass = Link.GetAreaClass();
1484   Объявляет — const int32* AreaID = AreaClassToIdMap->Find(AreaClass);
1485   Если (AreaID != NULL)
1487     Записывает в NewInfo.area значение IntCastChecked<unsigned char>(*AreaID)
1488     Записывает в NewInfo.polyFlag значение FlagsPerArea[*AreaID]
1490   Иначе
1492     Вызывает UE_LOGF(LogNavigation, Warning, "FRecastTileGenerator: Trying to use undefined area class while defining Off-Mesh links! (%ls)", *GetNameSafe(AreaClass))
1495   Вызывает LinkParams.Add(NewInfo)
```

<a id="sym-1482179"></a>

## FOffMeshData::StoreUnrealPoint

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1502 · function

```
void FOffMeshData::StoreUnrealPoint(FVector::FReal * dest,const FVector & UnrealPt)
```

AST · строки 1502–1508

```
1504 Объявляет — const FVector RecastPt = Unreal2RecastPoint(UnrealPt);
1505 Записывает в dest[0] значение RecastPt.X
1506 Записывает в dest[1] значение RecastPt.Y
1507 Записывает в dest[2] значение RecastPt.Z
```

<a id="sym-1482180"></a>

## FNavMeshBuildContext::FNavMeshBuildContext

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1518 · function

```
FNavMeshBuildContext::FNavMeshBuildContext(FRecastTileGenerator & InTileGenerator)
```

AST · строки 1518–1524

```
1519 Инициализирует — : rcContext(true) #if RECAST_INTERNAL_DEBUG_DATA , InternalDebugData(InTileGenerator.GetMutableDebugData())
1523 Пустое тело функции.
```

<a id="sym-1482181"></a>

## FNavMeshBuildContext::doLog

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1535 · function

```
void FNavMeshBuildContext::doLog(const rcLogCategory category,const char * Msg,const int32)
```

AST · строки 1535–1549

```
1537 Выбор ветви — switch (category)
1539   Ветка RC_LOG_ERROR
1540     Вызывает UE_LOGF(LogNavigation, Error, "Recast: %s", Msg)
1541     Выходит из ближайшего цикла или switch — break;
1542   Ветка RC_LOG_WARNING
1543     Вызывает UE_LOGF(LogNavigation, Log, "Recast: %s", Msg)
1544     Выходит из ближайшего цикла или switch — break;
1545   Ветка default
1546     Вызывает UE_LOGF(LogNavigation, VeryVerbose, "Recast: %s", Msg)
1547     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1482182"></a>

## FNavMeshBuildContext::doDtLog

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1551 · function

```
void FNavMeshBuildContext::doDtLog(const char * Msg,const int32)
```

Передаёт управление UE_LOGF с аргументами LogNavigation, Error, "Recast: %s", Msg. Сам вызов записан как отдельная инструкция.

AST · строки 1551–1554

```
1553 Вызывает UE_LOGF(LogNavigation, Error, "Recast: %s", Msg)
```

<a id="sym-1482183"></a>

## FTileCacheCompressor::maxCompressedSize

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1565 · function

```
int32 FTileCacheCompressor::maxCompressedSize(const int32 bufferSize)
```

AST · строки 1565–1575

```
1567 Если (GNavmeshUseOodleCompression)
1569   Возвращает FOodleDataCompression::CompressedBufferSizeNeeded(bufferSize) + sizeof(FCompressedCacheHeader)
1571 Иначе
1573   Возвращает FMath::TruncToInt(static_cast<float>(bufferSize) * 1.1f) + sizeof(FCompressedCacheHeader)
```

<a id="sym-1482184"></a>

## FTileCacheCompressor::compress

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1577 · function

```
dtStatus FTileCacheCompressor::compress(const uint8 * buffer,const int32 bufferSize,uint8 * compressed,const int32 maxCompressedSize,int32 * outCompressedSize)
```

AST · строки 1577–1615

```
1580 Объявляет — const int32 HeaderSize = sizeof(FCompressedCacheHeader);
1582 Объявляет — FCompressedCacheHeader DataHeader;
1583 Записывает в DataHeader.UncompressedSize значение bufferSize
1584 Вызывает FMemory::Memcpy((void*)compressed, &DataHeader, HeaderSize)
1586 Объявляет — uint8* DataPtr = compressed + HeaderSize;
1587 Объявляет — int32 DataSize = maxCompressedSize - HeaderSize;
1589 Если (GNavmeshUseOodleCompression)
1591   Объявляет — const int64 CompressedSize = FOodleDataCompression::CompressParallel((void*)DataPtr, DataSize, (const void*)buffer, bufferSize, GNavmeshTileCacheCompressor, GNavmeshTileCacheCompressionLevel);
1592   Если (CompressedSize > 0)
1594     Записывает в *outCompressedSize значение IntCastChecked<int32>(CompressedSize + HeaderSize)
1595     Возвращает DT_SUCCESS
1597   Иначе
1599     Возвращает DT_FAILURE
1602 Иначе
1604   Если (FCompression::CompressMemory(NAME_Zlib, (void*)DataPtr, DataSize, (const void*)buffer, bufferSize, COMPRESS_BiasMemory))
1606     Записывает в *outCompressedSize значение DataSize + HeaderSize
1607     Возвращает DT_SUCCESS
1609   Иначе
1611     Возвращает DT_FAILURE
```

<a id="sym-1482185"></a>

## FTileCacheCompressor::decompress

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1617 · function

```
dtStatus FTileCacheCompressor::decompress(const uint8 * compressed,const int32 compressedSize,uint8 * buffer,const int32 maxBufferSize,int32 * outDecompressedSize)
```

AST · строки 1617–1652

```
1620 Объявляет — const int32 HeaderSize = sizeof(FCompressedCacheHeader);
1622 Объявляет — FCompressedCacheHeader DataHeader;
1623 Вызывает FMemory::Memcpy(&DataHeader, (void*)compressed, HeaderSize)
1625 Объявляет — const uint8* DataPtr = compressed + HeaderSize;
1626 Объявляет — const int32 DataSize = compressedSize - HeaderSize;
1628 Если (GNavmeshUseOodleCompression)
1630   Если (FOodleDataCompression::Decompress((void*)buffer, DataHeader.UncompressedSize, (const void*)DataPtr, DataSize))
1632     Записывает в *outDecompressedSize значение DataHeader.UncompressedSize
1633     Возвращает DT_SUCCESS
1635   Иначе
1637     Возвращает DT_FAILURE
1640 Иначе
1642   Если (FCompression::UncompressMemory(NAME_Zlib, (void*)buffer, DataHeader.UncompressedSize, (const void*)DataPtr, DataSize))
1644     Записывает в *outDecompressedSize значение DataHeader.UncompressedSize
1645     Возвращает DT_SUCCESS
1647   Иначе
1649     Возвращает DT_FAILURE
```

<a id="sym-1482186"></a>

## FTileCacheAllocator::reset

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1657 · function

```
void FTileCacheAllocator::reset()
```

AST · строки 1657–1660

```
1659 Вызывает check(0 && "dtTileCacheAlloc.reset() is not supported!")
```

<a id="sym-1482187"></a>

## FTileCacheAllocator::alloc

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1662 · function

```
void * FTileCacheAllocator::alloc(const int32 Size)
```

Возвращает результат dtAlloc с аргументами Size, DT_ALLOC_TEMP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1662–1665

```
1664 Возвращает dtAlloc(Size, DT_ALLOC_TEMP)
```

<a id="sym-1482188"></a>

## FTileCacheAllocator::free

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1667 · function

```
void FTileCacheAllocator::free(void * Data)
```

Передаёт управление dtFree с аргументами Data, DT_ALLOC_TEMP. Сам вызов записан как отдельная инструкция.

AST · строки 1667–1670

```
1669 Вызывает dtFree(Data, DT_ALLOC_TEMP)
```

<a id="sym-1482189"></a>

## FVoxelCacheRasterizeContext::FVoxelCacheRasterizeContext

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1679 · function

```
FVoxelCacheRasterizeContext::FVoxelCacheRasterizeContext()
```

Выполняет присваивание RasterizeHF из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1679–1682

```
1681 Записывает в RasterizeHF значение NULL
```

<a id="sym-1482190"></a>

## FVoxelCacheRasterizeContext::~FVoxelCacheRasterizeContext

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1684 · function

```
FVoxelCacheRasterizeContext::~FVoxelCacheRasterizeContext()
```

AST · строки 1684–1688

```
1686 Вызывает rcFreeHeightField(RasterizeHF)
1687 Записывает в RasterizeHF значение 0
```

<a id="sym-1482191"></a>

## FVoxelCacheRasterizeContext::Create

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1690 · function

```
void FVoxelCacheRasterizeContext::Create(int32 FieldSize,FVector::FReal CellSize,FVector::FReal CellHeight)
```

AST · строки 1690–1700

```
1692 Если (RasterizeHF == NULL)
1694   Объявляет — const FVector::FReal DummyBounds[3] = { 0 };
1695   Объявляет — const bool bAllocateTempSpanColumns = true;
1697   Записывает в RasterizeHF значение rcAllocHeightfield()
1698   Вызывает rcCreateHeightfield(NULL, *RasterizeHF, FieldSize, FieldSize, DummyBounds, DummyBounds, CellSize, CellHeight, bAllocateTempSpanColumns)
```

<a id="sym-1482192"></a>

## FVoxelCacheRasterizeContext::Reset

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1702 · function

```
void FVoxelCacheRasterizeContext::Reset()
```

Передаёт управление rcResetHeightfield с аргументами *RasterizeHF. Сам вызов записан как отдельная инструкция.

AST · строки 1702–1705

```
1704 Вызывает rcResetHeightfield(*RasterizeHF)
```

<a id="sym-1482193"></a>

## FVoxelCacheRasterizeContext::SetupForTile

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1707 · function

```
void FVoxelCacheRasterizeContext::SetupForTile(const FVector::FReal * TileBMin,const FVector::FReal * TileBMax,const FVector::FReal RasterizationLowPadding,const FVector::FReal RasterizationHighPadding)
```

AST · строки 1707–1718

```
1709 Вызывает Reset()
1711 Вызывает rcVcopy(RasterizeHF->bmin, TileBMin)
1712 Вызывает rcVcopy(RasterizeHF->bmax, TileBMax)
1714 Обновляет RasterizeHF->bmin[0] операцией -= с RasterizationLowPadding
1715 Обновляет RasterizeHF->bmin[2] операцией -= с RasterizationLowPadding
1716 Обновляет RasterizeHF->bmax[0] операцией += с RasterizationHighPadding
1717 Обновляет RasterizeHF->bmax[2] операцией += с RasterizationHighPadding
```

<a id="sym-1482194"></a>

## GetTileCacheSizeHelper

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1725 · function

```
uint32 GetTileCacheSizeHelper(TArray<FNavMeshTileData> & CompressedTiles)
```

AST · строки 1725–1734

```
1727 Объявляет — uint32 TotalMemory = 0;
1728 Цикл — for (int32 i = 0; i < CompressedTiles.Num(); i++)
1730   Обновляет TotalMemory операцией += с CompressedTiles[i].DataSize
1733 Возвращает TotalMemory
```

<a id="sym-1482195"></a>

## FRecastTileGenerator::FRecastTileGenerator

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1740 · function

```
FRecastTileGenerator::FRecastTileGenerator(FRecastNavMeshGenerator & ParentGenerator,const FIntPoint & Location,const double PendingTileCreationTime)
```

AST · строки 1740–1780

```
1741 Инициализирует — : TimeSliceManager(ParentGenerator.GetTimeSliceManager()) , RasterizeGeometryWorldRecastCoordsBounds(ForceInit)
1744 Записывает в bUpdateGeometry значение true
1745 Записывает в bHasLowAreaModifiers значение false
1746 Записывает в bHasGeometryToRasterizeAsFilledConvexVolume значение false
1748 Записывает в TileX значение Location.X
1749 Записывает в TileY значение Location.Y
1751 Записывает в TileCreationTime значение PendingTileCreationTime
1754 Записывает в TileConfig значение ParentGenerator.GetConfig()
1756 Записывает в TileDebugSettings значение ParentGenerator.GetTileDebugSettings()
1757 Записывает в Version значение ParentGenerator.GetVersion()
1758 Записывает в AdditionalCachedData значение ParentGenerator.GetAdditionalCachedData()
1760 Записывает в ParentGeneratorWeakPtr значение ((FNavDataGenerator&)ParentGenerator).AsShared()
1762 Записывает в RasterizeGeomRecastState значение ERasterizeGeomRecastTimeSlicedState::MarkWalkableTriangles
1763 Записывает в RasterizeGeomState значение ERasterizeGeomTimeSlicedState::RasterizeGeometryTransformCoordsAndFlipIndices
1764 Записывает в GenerateRecastFilterState значение EGenerateRecastFilterTimeSlicedState::FilterLowHangingWalkableObstacles
1765 Записывает в GenRecastFilterLedgeSpansYStart значение 0
1766 Записывает в DoWorkTimeSlicedState значение EDoWorkTimeSlicedState::GatherGeometryFromSources
1767 Записывает в GenerateTileTimeSlicedState значение EGenerateTileTimeSlicedState::GenerateCompressedLayers
1769 Записывает в GenerateNavDataTimeSlicedState значение EGenerateNavDataTimeSlicedState::Init
1770 Записывает в GenNavDataLayerTimeSlicedIdx значение 0
1771 Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::Init
1772 Записывает в RasterizeTrianglesTimeSlicedRawGeomIdx значение 0
1773 Записывает в RasterizeTrianglesTimeSlicedInstTransformIdx значение 0
1775 Вызывает check(ParentGenerator.GetOwner())
1776 Записывает в TileTimeSliceSettings.FilterLedgeSpansMaxYProcess значение ParentGenerator.GetOwner()->TimeSliceFilterLedgeSpansMaxYProcess
1778 Записывает в SolidHF значение nullptr
1779 Записывает в CompactHF значение nullptr
```

<a id="sym-1482196"></a>

## FRecastTileGenerator::~FRecastTileGenerator

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1782 · function

```
FRecastTileGenerator::~FRecastTileGenerator()
```

AST · строки 1782–1790

```
1784 Вызывает rcFreeHeightField(SolidHF)
1785 Вызывает rcFreeCompactHeightfield(CompactHF)
1787 Вызывает GenNavDataTimeSlicedGenerationContext.Reset()
1788 Вызывает GenNavDataTimeSlicedAllocator.Reset()
1789 Вызывает GenCompressedlayersTimeSlicedRasterContext.Reset()
```

<a id="sym-1482197"></a>

## FRecastTileGenerator::Setup

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1792 · function

```
void FRecastTileGenerator::Setup(const FRecastNavMeshGenerator & ParentGenerator,const TArray<FBox> & DirtyAreas)
```

AST · строки 1792–1893

```
1794 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRecastTileGenerator_Setup)
1796 Объявляет — const FVector RcNavMeshOrigin = ParentGenerator.GetRcNavMeshOrigin();
1797 Объявляет — const FBox NavTotalBounds = ParentGenerator.GetTotalBounds();
1798 Объявляет — const FVector::FReal TileSizeUU = TileConfig.GetTileSizeUU();
1800 Записывает в NavDataConfig значение ParentGenerator.GetOwner()->GetConfig()
1802 Записывает в TileBB значение CalculateTileBounds(TileX, TileY, RcNavMeshOrigin, NavTotalBounds, TileSizeUU)
1804 Если (UE::NavMesh::Private::bUseTightBoundExpansion)
1806   Записывает в TileBBExpandedForAgent значение ParentGenerator.GrowBoundingBox(TileBB, /*bIncludeAgentHeight*/ false)
1808 Иначе
1811   Записывает в TileBBExpandedForAgent значение TileBB.ExpandBy(NavDataConfig.AgentRadius * 2 + TileConfig.cs)
1814 Объявляет — const FBox RCBox = Unreal2RecastBox(TileBB);
1815 Объявляет — const FVector Min32(RCBox.Min);
1816 Объявляет — const FVector Max32(RCBox.Max);
1817 Вызывает rcVcopy(TileConfig.bmin, &Min32.X)
1818 Вызывает rcVcopy(TileConfig.bmax, &Max32.X)
1821 Записывает в bFullyEncapsulatedByInclusionBounds значение true
1822 Объявляет — const TNavStatArray<FBox>& ParentBounds = ParentGenerator.GetInclusionBounds();
1823 Если (ParentBounds.Num() > 0)
1825   Записывает в bFullyEncapsulatedByInclusionBounds значение false
1826   Вызывает InclusionBounds.Reserve(ParentBounds.Num())
1827   Перебор — for (const FBox& Bounds : ParentBounds)
1829     Если (Bounds.Intersect(TileBB))
1831       Вызывает InclusionBounds.Add(Bounds)
1832       Записывает в bFullyEncapsulatedByInclusionBounds значение DoesBoxContainBox(Bounds, TileBB)
1839 Объявляет — const bool bGeometryChanged = (DirtyAreas.Num() == 0);
1840 Если (!bGeometryChanged)
1843   Записывает в CompressedLayers значение ParentGenerator.GetOwner()->GetTileCacheLayers(TileX, TileY)
1844   Перебор — for (FNavMeshTileData& LayerData : CompressedLayers)
1847     Вызывает LayerData.MakeUnique()
1852 Записывает в bRegenerateCompressedLayers значение (bGeometryChanged || TileConfig.bGenerateLinks || CompressedLayers.Num() == 0)
1856 Если (InclusionBounds.Num())
1858   Если (!bRegenerateCompressedLayers)
1861     Вызывает DirtyLayers.Init(false, CompressedLayers.Num())
1862     Перебор — for (const FNavMeshTileData& LayerData : CompressedLayers)
1864       Перебор — for (FBox DirtyBox : DirtyAreas)
1866         Если (DirtyBox.Intersect(LayerData.LayerBBox))
1868           Записывает в DirtyLayers[LayerData.LayerIndex] значение true
1874   Объявляет — bool bGatherGeometryNow = ParentGenerator.GatherGeometryOnGameThread();
1875   Ветка препроцессора — #if !RECAST_ASYNC_REBUILDING
1876     Если (ParentGenerator.IsTimeSliceRegenActive())
1878       Записывает в bGatherGeometryNow значение false
1882   Если (bGatherGeometryNow)
1884     Вызывает GatherGeometry(ParentGenerator, bRegenerateCompressedLayers)
1886   Иначе
1888     Вызывает PrepareGeometrySources(ParentGenerator, bRegenerateCompressedLayers)
1892 Записывает в UsedMemoryOnStartup значение GetUsedMemCount() + sizeof(FRecastTileGenerator)
```

<a id="sym-1482198"></a>

## FRecastTileGenerator::HasDataToBuild

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1895 · function

```
bool FRecastTileGenerator::HasDataToBuild() const
```

AST · строки 1895–1903

```
1897 Возвращает CompressedLayers.Num() || Modifiers.Num() || OffmeshLinks.Num() || RawGeometry.Num() || (InclusionBounds.Num() && NavigationRelevantData.Num() > 0)
```

<a id="sym-1482199"></a>

## FRecastTileGenerator::CalculateTileBounds

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1905 · function

```
FBox FRecastTileGenerator::CalculateTileBounds(int32 X,int32 Y,const FVector & RcNavMeshOrigin,const FBox & TotalNavBounds,FVector::FReal TileSizeInWorldUnits)
```

AST · строки 1905–1918

```
1907 Объявляет — FBox TileBox( RcNavMeshOrigin + (FVector(X + 0, 0, Y + 0) * TileSizeInWorldUnits), RcNavMeshOrigin + (FVector(X + 1, 0, Y + 1) * TileSizeInWorldUnits) );
1912 Записывает в TileBox значение Recast2UnrealBox(TileBox)
1913 Записывает в TileBox.Min.Z значение TotalNavBounds.Min.Z
1914 Записывает в TileBox.Max.Z значение TotalNavBounds.Max.Z
1917 Возвращает TileBox
```

<a id="sym-1482200"></a>

## FRecastTileGenerator::DoWorkTimeSliced

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1920 · function

```
ETimeSliceWorkResult FRecastTileGenerator::DoWorkTimeSliced()
```

AST · строки 1920–1978

```
1922 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_DoWork)
1924 Объявляет — TSharedPtr<FNavDataGenerator, ESPMode::ThreadSafe> ParentGenerator = ParentGeneratorWeakPtr.Pin();
1925 Объявляет — ETimeSliceWorkResult WorkResult = ETimeSliceWorkResult::Succeeded;
1927 Вызывает check(TimeSliceManager)
1929 Если (ParentGenerator.IsValid())
1931   Выбор ветви — switch (DoWorkTimeSlicedState)
1933     Ветка EDoWorkTimeSlicedState::Invalid
1935       Вызывает ensureMsgf(false, TEXT("Invalid EDoWorkTimeSlicedState, has this function been called when its already finished processing?"))
1936       Возвращает ETimeSliceWorkResult::Failed
1938     Ветка EDoWorkTimeSlicedState::GatherGeometryFromSources
1940       Если (InclusionBounds.Num())
1942         Записывает в WorkResult значение GatherGeometryFromSourcesTimeSliced()
1945         Объявляет — TSharedPtr<FRecastNavMeshGenerator> RecastParentGenerator = StaticCastSharedPtr<FRecastNavMeshGenerator>(ParentGenerator);
1946         Вызывает SetupTileConfigFromHighestResolution(*RecastParentGenerator)
1948         Если (WorkResult == ETimeSliceWorkResult::CallAgainNextTimeSlice)
1950           Выходит из ближайшего цикла или switch — break;
1953       Записывает в DoWorkTimeSlicedState значение EDoWorkTimeSlicedState::GenerateTile
1955     Ветка EDoWorkTimeSlicedState::GenerateTile
1957       Записывает в WorkResult значение GenerateTileTimeSliced()
1959       Если (WorkResult != ETimeSliceWorkResult::CallAgainNextTimeSlice)
1961         Вызывает DumpAsyncData()
1962         Вызывает DumpSyncData()
1964         Записывает в DoWorkTimeSlicedState значение EDoWorkTimeSlicedState::Invalid
1967       Выходит из ближайшего цикла или switch — break;
1969     Ветка default
1971       Вызывает ensureMsgf(false, TEXT("unhandled EDoWorkTimeSlicedState"))
1972       Возвращает ETimeSliceWorkResult::Failed
1977 Возвращает WorkResult
```

<a id="sym-1482201"></a>

## FRecastTileGenerator::DoWork

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 1980 · function

```
bool FRecastTileGenerator::DoWork()
```

AST · строки 1980–2004

```
1982 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_DoWork)
1984 Объявляет — TSharedPtr<FNavDataGenerator, ESPMode::ThreadSafe> ParentGenerator = ParentGeneratorWeakPtr.Pin();
1985 Объявляет — bool bSuccess = true;
1987 Если (ParentGenerator.IsValid())
1989   Если (InclusionBounds.Num())
1991     Вызывает GatherGeometryFromSources()
1994     Объявляет — TSharedPtr<FRecastNavMeshGenerator> RecastParentGenerator = StaticCastSharedPtr<FRecastNavMeshGenerator>(ParentGenerator);
1995     Вызывает SetupTileConfigFromHighestResolution(*RecastParentGenerator)
1998   Записывает в bSuccess значение GenerateTile()
2000   Вызывает DumpAsyncData()
2003 Возвращает bSuccess
```

<a id="sym-1482202"></a>

## FRecastTileGenerator::DumpAsyncData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2006 · function

```
void FRecastTileGenerator::DumpAsyncData()
```

AST · строки 2006–2013

```
2008 Вызывает RawGeometry.Empty()
2009 Вызывает Modifiers.Empty()
2010 Вызывает OffmeshLinks.Empty()
2012 Записывает в NavSystem значение nullptr
```

<a id="sym-1482203"></a>

## FRecastTileGenerator::DumpSyncData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2015 · function

```
void FRecastTileGenerator::DumpSyncData()
```

AST · строки 2015–2019

```
2017 Вызывает ensure(IsInGameThread())
2018 Вызывает NavigationRelevantData.Empty()
```

<a id="sym-1482204"></a>

## FRecastTileGenerator::SetupTileConfigFromHighestResolution

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2021 · function

```
void FRecastTileGenerator::SetupTileConfigFromHighestResolution(const FRecastNavMeshGenerator & ParentGenerator)
```

AST · строки 2021–2041

```
2023 Объявляет — ENavigationDataResolution HighestResolution = ENavigationDataResolution::Low;
2024 Объявляет — bool bNewResolutionFound = false;
2026 Перебор — for (const FRecastAreaNavModifierElement& Element : Modifiers)
2028   Если (Element.NavMeshResolution != ENavigationDataResolution::Invalid)
2030     Записывает в HighestResolution значение FMath::Max(HighestResolution, Element.NavMeshResolution)
2031     Записывает в bNewResolutionFound значение true
2035 Вызывает check(HighestResolution != ENavigationDataResolution::Invalid)
2036 Если (bNewResolutionFound && ParentGenerator.GetOwner()->NavMeshResolutionParams[(uint8)HighestResolution].IsValid())
2039   Вызывает ParentGenerator.SetupTileConfig(HighestResolution, TileConfig)
```

<a id="sym-1482205"></a>

## FRecastTileGenerator::GatherGeometryFromSources

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2043 · function

```
void FRecastTileGenerator::GatherGeometryFromSources()
```

AST · строки 2043–2057

```
2045 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_GatherGeometryFromSources)
2047 Объявляет — UNavigationSystemV1* NavSys = NavSystem.Get();
2048 Если (NavSys == nullptr)
2050   Завершает вызов без значения
2053 Перебор — for (TSharedRef<FNavigationRelevantData, ESPMode::ThreadSafe>& ElementData : NavigationRelevantData)
2055   Вызывает GatherNavigationDataGeometry(ElementData, *NavSys, NavDataConfig, bUpdateGeometry)
```

<a id="sym-1482206"></a>

## FRecastTileGenerator::GatherGeometryFromSourcesTimeSliced

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2059 · function

```
ETimeSliceWorkResult FRecastTileGenerator::GatherGeometryFromSourcesTimeSliced()
```

AST · строки 2059–2082

```
2061 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_GatherGeometryFromSources)
2063 Объявляет — UNavigationSystemV1* NavSys = NavSystem.Get();
2064 Если (NavSys == nullptr)
2066   Возвращает ETimeSliceWorkResult::Failed
2069 Цикл с условием — while(NavigationRelevantData.Num())
2071   Вызывает GatherNavigationDataGeometry(NavigationRelevantData.Pop(EAllowShrinking::No), *NavSys, NavDataConfig, bUpdateGeometry)
2073   Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), GatherGeometryFromSources)
2075   Если (TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished())
2077     Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
2081 Возвращает ETimeSliceWorkResult::Succeeded
```

<a id="sym-1482207"></a>

## FRecastTileGenerator::PrepareGeometrySources

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2084 · function

```
void FRecastTileGenerator::PrepareGeometrySources(const FRecastNavMeshGenerator & ParentGenerator,bool bGeometryChanged)
```

AST · строки 2084–2116

```
2086 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_PrepareGeometrySources)
2088 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(ParentGenerator.GetWorld());
2089 Объявляет — const FNavigationOctree* NavOctreeInstance = NavSys ? NavSys->GetNavOctree() : nullptr;
2090 Вызывает check(NavOctreeInstance)
2091 Вызывает NavigationRelevantData.Reset()
2092 Записывает в NavSystem значение NavSys
2093 Записывает в bUpdateGeometry значение bGeometryChanged
2095 Объявляет — const ARecastNavMesh* const OwnerNav = ParentGenerator.GetOwner();
2096 Объявляет — const bool bUseVirtualGeometryFilteringAndDirtying = OwnerNav->bUseVirtualGeometryFilteringAndDirtying;
2098 Вызывает NavOctreeInstance->FindElementsWithBoundsTest(ParentGenerator.GrowBoundingBox(TileBB, /*bIncludeAgentHeight*/ false), [&ParentGenerator, this, bGeometryChanged, bUseVirtualGeometryFilteringAndDirtying](const FNavigationOctreeElement& Element) { const bool bShouldUse = bUseVirtualGeometryFilteringAndDirtying ? ParentGenerator.ShouldGenerateGeometryForOctreeElement(Element, NavDataConfig) : Element.ShouldUseGeometry(NavDataConfig); if (bShouldUse) { const bool bExportGeometry = bGeometryChanged && (Element.Data->HasGeometry() || Element.Data->IsPendingLazyGeometryGathering()); if (bExportGeometry || Element.Data->NeedAnyPendingLazyModifiersGathering() || Element.Data->Modifiers.HasMetaAreas() == true || Element.Data->Modifiers.IsEmpty() == false) { NavigationRelevantData.Add(Element.Data); } } })
```

<a id="sym-1482208"></a>

## FRecastTileGenerator::PrepareGeometrySources::__anon859edb930402

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2100 · function

```
FRecastTileGenerator::PrepareGeometrySources::__anon859edb930402(const FNavigationOctreeElement& Element)
```

Лямбда AST · строки 2100–2115

```
2099 Захват лямбды — [&ParentGenerator, this, bGeometryChanged, bUseVirtualGeometryFilteringAndDirtying]
2101 Объявляет — const bool bShouldUse = bUseVirtualGeometryFilteringAndDirtying ? ParentGenerator.ShouldGenerateGeometryForOctreeElement(Element, NavDataConfig) : Element.ShouldUseGeometry(NavDataConfig);
2104 Если (bShouldUse)
2106   Объявляет — const bool bExportGeometry = bGeometryChanged && (Element.Data->HasGeometry() || Element.Data->IsPendingLazyGeometryGathering());
2107   Если (bExportGeometry || Element.Data->NeedAnyPendingLazyModifiersGathering() || Element.Data->Modifiers.HasMetaAreas() == true || Element.Data->Modifiers.IsEmpty() == false)
2112     Вызывает NavigationRelevantData.Add(Element.Data)
```

<a id="sym-1482209"></a>

## FRecastTileGenerator::GatherGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2118 · function

```
void FRecastTileGenerator::GatherGeometry(const FRecastNavMeshGenerator & ParentGenerator,bool bGeometryChanged)
```

AST · строки 2118–2172

```
2120 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_GatherGeometry)
2122 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(ParentGenerator.GetWorld());
2123 Объявляет — const FNavigationOctree* NavigationOctree = NavSys ? NavSys->GetNavOctree() : nullptr;
2124 Если (NavigationOctree == nullptr)
2126   Завершает вызов без значения
2128 Объявляет — const ARecastNavMesh* const OwnerNav = ParentGenerator.GetOwner();
2129 Объявляет — const bool bUseVirtualGeometryFilteringAndDirtying = OwnerNav->bUseVirtualGeometryFilteringAndDirtying;
2130 Объявляет — const FNavDataConfig& OwnerNavDataConfig = OwnerNav->GetConfig();
2132 Объявляет — TArray<TSharedRef<FNavigationRelevantData, ESPMode::ThreadSafe>> RelevantDataArray;
2134 Вызывает UE_SUPPRESS(LogNavigation, VeryVerbose, UE_VLOG_BOX(OwnerNav, LogNavigation, VeryVerbose, TileBB, FColor::White, TEXT("Tile (%i, %i)"), TileX, TileY))
2136 Объявляет — const FBox NewBounds = ParentGenerator.GrowBoundingBox(TileBB, /*bIncludeAgentHeight*/ false);
2138 Вызывает NavigationOctree->FindElementsWithBoundsTest(NewBounds, [&RelevantDataArray, &OwnerNavDataConfig, &ParentGenerator, this, bUseVirtualGeometryFilteringAndDirtying](const FNavigationOctreeElement& Element) { const bool bShouldUse = bUseVirtualGeometryFilteringAndDirtying ? ParentGenerator.ShouldGenerateGeometryForOctreeElement(Element, OwnerNavDataConfig) : Element.ShouldUseGeometry(OwnerNavDataConfig); if (bShouldUse) { RelevantDataArray.Add(Element.Data); } })
2150 Объявляет — ENavigationDataResolution HighestResolution = ENavigationDataResolution::Low;
2151 Объявляет — bool bNewResolutionFound = false;
2153 Перебор — for (TSharedRef<FNavigationRelevantData, ESPMode::ThreadSafe>& ElementData : RelevantDataArray)
2155   Вызывает GatherNavigationDataGeometry(ElementData, *NavSys, OwnerNavDataConfig, bGeometryChanged)
2158   Объявляет — const ENavigationDataResolution Resolution = ElementData->Modifiers.GetNavMeshResolution();
2159   Если (Resolution != ENavigationDataResolution::Invalid)
2161     Записывает в HighestResolution значение FMath::Max(HighestResolution, Resolution)
2162     Записывает в bNewResolutionFound значение true
2166 Вызывает check(HighestResolution != ENavigationDataResolution::Invalid)
2167 Если (bNewResolutionFound && ParentGenerator.GetOwner()->NavMeshResolutionParams[(uint8)HighestResolution].IsValid())
2170   Вызывает ParentGenerator.SetupTileConfig(HighestResolution, TileConfig)
```

<a id="sym-1482210"></a>

## FRecastTileGenerator::GatherGeometry::__anon859edb930502

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2140 · function

```
FRecastTileGenerator::GatherGeometry::__anon859edb930502(const FNavigationOctreeElement& Element)
```

Лямбда AST · строки 2140–2148

```
2139 Захват лямбды — [&RelevantDataArray, &OwnerNavDataConfig, &ParentGenerator, this, bUseVirtualGeometryFilteringAndDirtying]
2141 Объявляет — const bool bShouldUse = bUseVirtualGeometryFilteringAndDirtying ? ParentGenerator.ShouldGenerateGeometryForOctreeElement(Element, OwnerNavDataConfig) : Element.ShouldUseGeometry(OwnerNavDataConfig);
2144 Если (bShouldUse)
2146   Вызывает RelevantDataArray.Add(Element.Data)
```

<a id="sym-1482211"></a>

## FRecastTileGenerator::GatherNavigationDataGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2174 · function

```
void FRecastTileGenerator::GatherNavigationDataGeometry(const TSharedRef<FNavigationRelevantData,ESPMode::ThreadSafe> & ElementDataRef,UNavigationSystemV1 & NavSys,const FNavDataConfig & OwnerNavDataConfig,const bool bGeometryChanged)
```

AST · строки 2174–2280

```
2176 Объявляет — bool bDumpGeometryData = false;
2177 Объявляет — FNavigationRelevantData& ElementData = ElementDataRef.Get();
2179 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
2180   Если (!IsTileDebugAllowingGeneration())
2182     Завершает вызов без значения
2185   Если (IsTileDebugActive())
2187     Вызывает UE_LOGF(LogNavigation, Log, "Gathering geometry for tile (%i,%i): %ls.\n" "                       Bounds: %ls\n" "                       Geometry: Has=%ls Pending=%ls Slice=%ls\n" "                       Modifier: Has=%ls Pending=%ls", TileX, TileY, *ElementData.SourceElement.Get().GetFullName(), *ElementData.Bounds.ToString(), *LexToString(ElementData.HasGeometry()), *LexToString(ElementData.IsPendingLazyGeometryGathering()), *LexToString(ElementData.SupportsGatheringGeometrySlices()), *LexToString(ElementData.HasModifiers()), *LexToString(ElementData.NeedAnyPendingLazyModifiersGathering()))
2198 Если (ElementData.IsPendingLazyGeometryGathering() || ElementData.NeedAnyPendingLazyModifiersGathering())
2200   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_LazyGeometryExport)
2201   Вызывает NavSys.DemandLazyDataGathering(ElementData)
2204 Если (ElementData.IsPendingLazyGeometryGathering() && ElementData.SupportsGatheringGeometrySlices())
2206   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_LandscapeSlicesExporting)
2208   Объявляет — FRecastGeometryExport GeomExport(ElementData);
2212   Вызывает ElementData.SourceElement->GeometrySliceExportDelegate.ExecuteIfBound(ElementData.SourceElement.Get(), GeomExport, TileBBExpandedForAgent)
2213   Вызывает RecastGeometryExport::ConvertCoordDataToRecast(GeomExport.VertexBuffer)
2214   Вызывает RecastGeometryExport::StoreCollisionCache(GeomExport)
2215   Записывает в bDumpGeometryData значение true
2220 Объявляет — TOptional<FCompositeNavModifier> Storage;
2221 Объявляет — const FCompositeNavModifier* ModifierInstancePtr;
2222 Если (ElementData.Modifiers.HasMetaAreas())
2224   Записывает в Storage значение ElementData.Modifiers.GetInstantiatedMetaModifier(&OwnerNavDataConfig, ElementData.SourceElement->GetWeakUObject())
2225   Записывает в ModifierInstancePtr значение &Storage.GetValue()
2227 Иначе
2229   Записывает в ModifierInstancePtr значение &ElementData.Modifiers
2231 Объявляет — const FCompositeNavModifier& ModifierInstance = *ModifierInstancePtr;
2233 Объявляет — const bool bExportGeometry = bGeometryChanged && ElementData.HasGeometry();
2234 Если (bExportGeometry)
2236   Если (ARecastNavMesh::IsVoxelCacheEnabled())
2238     Объявляет — TNavStatArray<rcSpanCache> SpanData;
2239     Объявляет — rcSpanCache* CachedVoxels = 0;
2240     Объявляет — int32 NumCachedVoxels = 0;
2242     Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Rasterization: prepare voxel cache"), Stat_RecastRasterCachePrep, STATGROUP_Navigation)
2244     Если (!HasVoxelCache(ElementData.VoxelData, CachedVoxels, NumCachedVoxels))
2248       Вызывает PrepareVoxelCache(ElementData.CollisionData, Unreal2RecastBox(ElementData.Bounds), ModifierInstance, SpanData)
2249       Записывает в CachedVoxels значение SpanData.GetData()
2250       Записывает в NumCachedVoxels значение SpanData.Num()
2254       Вызывает LLM_SCOPE_BYTAG(NavigationOctree)
2256       Объявляет — const SIZE_T PrevElementMemory = ElementData.GetAllocatedSize();
2257       Вызывает AddVoxelCache(ElementData.VoxelData, CachedVoxels, NumCachedVoxels)
2259       Объявляет — const SIZE_T NewElementMemory = ElementData.GetAllocatedSize();
2260       Объявляет — const SIZE_T ElementMemoryDelta = NewElementMemory - PrevElementMemory;
2261       Вызывает INC_MEMORY_STAT_BY(STAT_Navigation_CollisionTreeMemory, ElementMemoryDelta)
2265   Иначе
2267     Вызывает ValidateAndAppendGeometry(ElementData, ModifierInstance)
2270   Если (bDumpGeometryData)
2272     Вызывает ElementData.CollisionData.Empty()
2276 Если (ModifierInstance.IsEmpty() == false)
2278   Вызывает AppendModifier(ModifierInstance, ElementData.NavDataPerInstanceTransformDelegate)
```

<a id="sym-1482212"></a>

## FRecastTileGenerator::ApplyVoxelFilter

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2282 · function

```
void FRecastTileGenerator::ApplyVoxelFilter(rcHeightfield * HF,FVector::FReal WalkableRadius)
```

AST · строки 2282–2389

```
2284 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_TileVoxelFilteringAsync)
2286 Если (HF != NULL)
2288   Объявляет — const int32 Width = HF->width;
2289   Объявляет — const int32 Height = HF->height;
2290   Объявляет — const FVector::FReal CellSize = HF->cs;
2291   Объявляет — const FVector::FReal CellHeight = HF->ch;
2292   Объявляет — const FVector::FReal BottomX = HF->bmin[0];
2293   Объявляет — const FVector::FReal BottomZ = HF->bmin[1];
2294   Объявляет — const FVector::FReal BottomY = HF->bmin[2];
2295   Объявляет — const int32 SpansCount = Width*Height;
2298   Объявляет — const FVector::FReal ExpandBBBy = WalkableRadius*CellSize;
2300   Объявляет — const FBox* BBox = InclusionBounds.GetData();
2302   Если (InclusionBounds.Num() == 1)
2304     Объявляет — const FBox BB = BBox->ExpandBy(ExpandBBBy);
2306     Объявляет — rcSpan** Span = HF->spans;
2308     Цикл — for (int32 y = 0; y < Height; ++y)
2310       Цикл — for (int32 x = 0; x < Width; ++x)
2312         Объявляет — const FVector::FReal SpanX = -(BottomX + x * CellSize);
2313         Объявляет — const FVector::FReal SpanY = -(BottomY + y * CellSize);
2316         Цикл — for (rcSpan* s = *Span; s; s = s->next)
2318           Если (s->data.area == RC_WALKABLE_AREA)
2320             Объявляет — const FVector::FReal SpanMin = CellHeight * s->data.smin + BottomZ;
2321             Объявляет — const FVector::FReal SpanMax = CellHeight * s->data.smax + BottomZ;
2323             Объявляет — const FVector SpanMinV(SpanX-CellSize, SpanY-CellSize, SpanMin);
2324             Объявляет — const FVector SpanMaxV(SpanX, SpanY, SpanMax);
2326             Если (BB.IsInside(SpanMinV) == false && BB.IsInside(SpanMaxV) == false)
2328               Записывает в s->data.area значение RC_NULL_AREA
2332         Операция — ++Span
2336   Иначе
2338     Объявляет — TArray<FBox> Bounds;
2339     Вызывает Bounds.Reserve(InclusionBounds.Num())
2341     Цикл — for (int32 i = 0; i < InclusionBounds.Num(); ++i, ++BBox)
2343       Вызывает Bounds.Add(BBox->ExpandBy(ExpandBBBy))
2345     Объявляет — const int32 BoundsCount = Bounds.Num();
2347     Объявляет — rcSpan** Span = HF->spans;
2349     Цикл — for (int32 y = 0; y < Height; ++y)
2351       Цикл — for (int32 x = 0; x < Width; ++x)
2353         Объявляет — const FVector::FReal SpanX = -(BottomX + x * CellSize);
2354         Объявляет — const FVector::FReal SpanY = -(BottomY + y * CellSize);
2357         Цикл — for (rcSpan* s = *Span; s; s = s->next)
2359           Если (s->data.area == RC_WALKABLE_AREA)
2361             Объявляет — const FVector::FReal SpanMin = CellHeight * s->data.smin + BottomZ;
2362             Объявляет — const FVector::FReal SpanMax = CellHeight * s->data.smax + BottomZ;
2364             Объявляет — const FVector SpanMinV(SpanX-CellSize, SpanY-CellSize, SpanMin);
2365             Объявляет — const FVector SpanMaxV(SpanX, SpanY, SpanMax);
2367             Объявляет — bool bIsInsideAnyBB = false;
2368             Объявляет — const FBox* BB = Bounds.GetData();
2369             Цикл — for (int32 BoundIndex = 0; BoundIndex < BoundsCount; ++BoundIndex, ++BB)
2371               Если (BB->IsInside(SpanMinV) || BB->IsInside(SpanMaxV))
2373                 Записывает в bIsInsideAnyBB значение true
2374                 Выходит из ближайшего цикла или switch — break;
2378             Если (bIsInsideAnyBB == false)
2380               Записывает в s->data.area значение RC_NULL_AREA
2384         Операция — ++Span
```

<a id="sym-1482213"></a>

## FRecastTileGenerator::InitRasterizationMaskArray

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2391 · function

```
void FRecastTileGenerator::InitRasterizationMaskArray(const rcHeightfield * InSolidHF,TInlineMaskArray & OutRasterizationMasks)
```

AST · строки 2391–2397

```
2393 Объявляет — const int CellCount = InSolidHF->width * InSolidHF->height;
2394 Вызывает OutRasterizationMasks.SetNumUninitialized(CellCount)
2395 Объявляет — const uint8 AllowAllFlags = 0xFF;
2396 Вызывает FMemory::Memset(OutRasterizationMasks.GetData(), AllowAllFlags, CellCount*sizeof(TInlineMaskArray::ElementType))
```

<a id="sym-1482214"></a>

## FRecastTileGenerator::MarkDynamicAreas

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2400 · function

```
void FRecastTileGenerator::MarkDynamicAreas(dtTileCacheLayer & Layer)
```

AST · строки 2400–2404

```
2402 Объявляет — FNavMeshBuildContext BuildContext(*this);
2403 Возвращает MarkDynamicAreas(BuildContext, Layer)
```

<a id="sym-1482215"></a>

## FRecastTileGenerator::MarkDynamicArea

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2407 · function

```
void FRecastTileGenerator::MarkDynamicArea(const FAreaNavModifier & Modifier,const FTransform & LocalToWorld,dtTileCacheLayer & Layer)
```

AST · строки 2407–2411

```
2409 Объявляет — FNavMeshBuildContext BuildContext(*this);
2410 Возвращает MarkDynamicArea(BuildContext, Modifier, LocalToWorld, Layer)
```

<a id="sym-1482216"></a>

## FRecastTileGenerator::MarkDynamicArea

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2414 · function

```
void FRecastTileGenerator::MarkDynamicArea(const FAreaNavModifier & Modifier,const FTransform & LocalToWorld,dtTileCacheLayer & Layer,const int32 AreaId,const int32 * ReplaceAreaIdPtr)
```

AST · строки 2414–2418

```
2416 Объявляет — FNavMeshBuildContext BuildContext(*this);
2417 Возвращает MarkDynamicArea(BuildContext, Modifier, LocalToWorld, Layer, AreaId, ReplaceAreaIdPtr)
```

<a id="sym-1482217"></a>

## FRecastTileGenerator::PrepareVoxelCache

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2420 · function

```
void FRecastTileGenerator::PrepareVoxelCache(const TNavStatArray<uint8> & RawCollisionCache,const FBox & RecastBounds,const FCompositeNavModifier & InModifier,TNavStatArray<rcSpanCache> & SpanData)
```

AST · строки 2420–2480

```
2423 Объявляет — const int32 WalkableClimbVX = TileConfig.walkableClimb;
2424 Объявляет — const FVector::FReal WalkableSlopeCos = FMath::Cos(FMath::DegreesToRadians(TileConfig.walkableSlopeAngle));
2425 Объявляет — const FVector::FReal RasterizationLowPadding = TileConfig.borderSize.low * TileConfig.cs;
2426 Объявляет — const FVector::FReal RasterizationHighPadding = TileConfig.borderSize.high * TileConfig.cs;
2428 Объявляет — FRecastGeometryCache CachedCollisions(RawCollisionCache.GetData());
2430 Вызывает VoxelCacheContext.SetupForTile(TileConfig.bmin, TileConfig.bmax, RasterizationLowPadding, RasterizationHighPadding)
2432 Объявляет — float SlopeCosPerActor = UE_REAL_TO_FLOAT(WalkableSlopeCos);
2433 Вызывает CachedCollisions.Header.SlopeOverride.ModifyWalkableFloorZ(SlopeCosPerActor)
2436 Объявляет — TNavStatArray<uint8> TriAreas;
2437 Вызывает TriAreas.AddZeroed(CachedCollisions.Header.NumFaces)
2439 Вызывает rcMarkWalkableTrianglesCos(0, SlopeCosPerActor, CachedCollisions.Verts, CachedCollisions.Header.NumVerts, CachedCollisions.Indices, CachedCollisions.Header.NumFaces, TriAreas.GetData())
2445 Объявляет — const TSubclassOf<UNavAreaBase> AreaClass = FRecastRawGeometryElement::GetCollisionAreaClass(InModifier);
2446 Если (AreaClass)
2448   Объявляет — const int32* AreaIDPtr = AdditionalCachedData.AreaClassToIdMap.Find(AreaClass);
2449   Если (AreaIDPtr)
2451     Вызывает rcApplyAreaToTriangles(TriAreas.GetData(), CachedCollisions.Header.NumFaces, IntCastChecked<uint8>(*AreaIDPtr))
2455 Объявляет — TInlineMaskArray RasterizationMasks;
2456 Если (InModifier.GetMaskFillCollisionUnderneathForNavmesh())
2458   Объявляет — const int32 Mask = ~RC_PROJECT_TO_BOTTOM;
2459   Перебор — for (const FAreaNavModifier& ModifierArea : InModifier.GetAreas())
2461     Вызывает MarkRasterizationMask(0 /*ctx*/, VoxelCacheContext.RasterizeHF, ModifierArea, FTransform::Identity, Mask, RasterizationMasks)
2465 Объявляет — const rcRasterizationFlags Flags = FRecastRawGeometryElement::GetRasterizationFlags(InModifier);
2467 Объявляет — const FVector::FReal* BoundsMin = RecastBounds.IsValid ? &RecastBounds.Min.X : nullptr;
2468 Объявляет — const FVector::FReal* BoundsMax = RecastBounds.IsValid ? &RecastBounds.Max.X : nullptr;
2469 Объявляет — TInlineMaskArray::ElementType* MaskArray = RasterizationMasks.Num() > 0 ? RasterizationMasks.GetData() : nullptr;
2470 Вызывает rcRasterizeTriangles(0, CachedCollisions.Verts, CachedCollisions.Header.NumVerts, CachedCollisions.Indices, TriAreas.GetData(), CachedCollisions.Header.NumFaces, *VoxelCacheContext.RasterizeHF, WalkableClimbVX, Flags, MaskArray, BoundsMin, BoundsMax)
2474 Объявляет — const int32 NumSpans = rcCountSpans(0, *VoxelCacheContext.RasterizeHF);
2475 Если (NumSpans > 0)
2477   Вызывает SpanData.AddZeroed(NumSpans)
2478   Вызывает rcCacheSpans(0, *VoxelCacheContext.RasterizeHF, SpanData.GetData())
```

<a id="sym-1482218"></a>

## FRecastTileGenerator::HasVoxelCache

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2482 · function

```
bool FRecastTileGenerator::HasVoxelCache(const TNavStatArray<uint8> & RawVoxelCache,rcSpanCache * & CachedVoxels,int32 & NumCachedVoxels) const
```

AST · строки 2482–2496

```
2484 Объявляет — FRecastVoxelCache VoxelCache(RawVoxelCache.GetData());
2485 Цикл — for (FRecastVoxelCache::FTileInfo* iTile = VoxelCache.Tiles; iTile; iTile = iTile->NextTile)
2487   Если (iTile->TileX == TileX && iTile->TileY == TileY)
2489     Записывает в CachedVoxels значение iTile->SpanData
2490     Записывает в NumCachedVoxels значение iTile->NumSpans
2491     Возвращает true
2495 Возвращает false
```

<a id="sym-1482219"></a>

## FRecastTileGenerator::AddVoxelCache

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2498 · function

```
void FRecastTileGenerator::AddVoxelCache(TNavStatArray<uint8> & RawVoxelCache,const rcSpanCache * CachedVoxels,const int32 NumCachedVoxels) const
```

AST · строки 2498–2520

```
2500 Если (RawVoxelCache.Num() == 0)
2502   Вызывает RawVoxelCache.AddZeroed(sizeof(int32))
2505 Объявляет — int32* NumTiles = (int32*)RawVoxelCache.GetData();
2506 Записывает в *NumTiles значение *NumTiles + 1
2508 Объявляет — const int32 NewCacheIdx = RawVoxelCache.Num();
2509 Объявляет — const int32 HeaderSize = sizeof(FRecastVoxelCache::FTileInfo);
2510 Объявляет — const int32 VoxelsSize = sizeof(rcSpanCache) * NumCachedVoxels;
2511 Объявляет — const int32 EntrySize = HeaderSize + VoxelsSize;
2512 Вызывает RawVoxelCache.AddZeroed(EntrySize)
2514 Объявляет — FRecastVoxelCache::FTileInfo* TileInfo = (FRecastVoxelCache::FTileInfo*)(RawVoxelCache.GetData() + NewCacheIdx);
2515 Записывает в TileInfo->TileX значение TileX
2516 Записывает в TileInfo->TileY значение TileY
2517 Записывает в TileInfo->NumSpans значение NumCachedVoxels
2519 Вызывает FMemory::Memcpy(RawVoxelCache.GetData() + NewCacheIdx + HeaderSize, CachedVoxels, VoxelsSize)
```

<a id="sym-1482220"></a>

## FRecastTileGenerator::AppendModifier

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2522 · function

```
void FRecastTileGenerator::AppendModifier(const FCompositeNavModifier & Modifier,const FNavDataPerInstanceTransformDelegate & InTransformsDelegate)
```

AST · строки 2522–2588

```
2525 Вызывает OffmeshLinks.Append(Modifier.GetSimpleLinks())
2528 Объявляет — const FCustomLinkNavModifier* LinkModifier = Modifier.GetCustomLinks().GetData();
2529 Цикл — for (int32 i = 0; i < Modifier.GetCustomLinks().Num(); i++, LinkModifier++)
2531   Объявляет — FSimpleLinkNavModifier SimpleLinkCollection(UNavLinkDefinition::GetLinksDefinition(LinkModifier->GetNavLinkClass()), LinkModifier->LocalToWorld);
2532   Вызывает OffmeshLinks.Add(SimpleLinkCollection)
2535 Записывает в bHasGeometryToRasterizeAsFilledConvexVolume значение bHasGeometryToRasterizeAsFilledConvexVolume || Modifier.GetRasterizeAsFilledConvexVolume()
2538 Если (Modifier.GetAreas().Num() == 0 && Modifier.GetNavMeshResolution() == ENavigationDataResolution::Invalid)
2540   Завершает вызов без значения
2543 Записывает в bHasLowAreaModifiers значение bHasLowAreaModifiers || Modifier.HasLowAreaModifiers()
2545 Объявляет — FRecastAreaNavModifierElement ModifierElement;
2548 Если (InTransformsDelegate.IsBound())
2550   Вызывает InTransformsDelegate.Execute(TileBBExpandedForAgent, ModifierElement.PerInstanceTransform)
2552   Если (ModifierElement.PerInstanceTransform.Num() == 0)
2554     Завершает вызов без значения
2558 Записывает в ModifierElement.Areas значение Modifier.GetAreas()
2559 Записывает в ModifierElement.bMaskFillCollisionUnderneathForNavmesh значение Modifier.GetMaskFillCollisionUnderneathForNavmesh()
2560 Записывает в ModifierElement.NavMeshResolution значение Modifier.GetNavMeshResolution()
2562 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
2563   Если (IsTileDebugActive())
2565     Объявляет — TStringBuilder<256> StrBuilder;
2566     Перебор — for (const FTransform& Transform : ModifierElement.PerInstanceTransform)
2568       Вызывает StrBuilder.AppendChar(' ').Append(Transform.ToString())
2570     Вызывает UE_LOGF(LogNavigation, Log, "    Modifier transforms [%d]:%ls", ModifierElement.PerInstanceTransform.Num(), *StrBuilder)
2572     Перебор — for (const FAreaNavModifier& AreaNavModifier : ModifierElement.Areas)
2574       Вызывает UE_LOGF(LogNavigation, Log, "    Adding area modifier:\n" "                           Type: %ls\n" "                           ApplyMode: %ls\n" "                           AreaClass: %ls\n" "                           Bounds: %ls", *LexToString(AreaNavModifier.GetShapeType()), *LexToString(AreaNavModifier.GetApplyMode()), *AreaNavModifier.GetAreaClass()->GetName(), *AreaNavModifier.GetBounds().ToString())
2587 Вызывает Modifiers.Add(MoveTemp(ModifierElement))
```

<a id="sym-1482221"></a>

## FRecastTileGenerator::ValidateAndAppendGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2590 · function

```
void FRecastTileGenerator::ValidateAndAppendGeometry(const FNavigationRelevantData & ElementData,const FCompositeNavModifier & InModifier)
```

AST · строки 2590–2596

```
2592 Если (ElementData.IsCollisionDataValid())
2594   Вызывает AppendGeometry(ElementData, InModifier, ElementData.NavDataPerInstanceTransformDelegate)
```

<a id="sym-1482222"></a>

## FRecastTileGenerator::AppendGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2598 · function

```
void FRecastTileGenerator::AppendGeometry(const FNavigationRelevantData & ElementData,const FCompositeNavModifier & InModifier,const FNavDataPerInstanceTransformDelegate & InTransformsDelegate)
```

AST · строки 2598–2639

```
2600 Объявляет — const TNavStatArray<uint8>& RawCollisionCache = ElementData.CollisionData;
2601 Если (RawCollisionCache.Num() == 0)
2603   Завершает вызов без значения
2606 Объявляет — FRecastRawGeometryElement GeometryElement;
2607 Записывает в GeometryElement.RasterizationFlags значение FRecastRawGeometryElement::GetRasterizationFlags(InModifier)
2608 Записывает в GeometryElement.AreaClass значение FRecastRawGeometryElement::GetCollisionAreaClass(InModifier)
2610 Объявляет — FRecastGeometryCache CollisionCache(RawCollisionCache.GetData());
2613 Если (InTransformsDelegate.IsBound())
2615   Вызывает InTransformsDelegate.Execute(TileBBExpandedForAgent, GeometryElement.PerInstanceTransform)
2616   Если (GeometryElement.PerInstanceTransform.Num() == 0)
2618     Завершает вызов без значения
2622 Объявляет — const int32 NumCoords = CollisionCache.Header.NumVerts * 3;
2623 Объявляет — const int32 NumIndices = CollisionCache.Header.NumFaces * 3;
2624 Если (NumIndices > 0)
2626   Вызывает UE_LOGF(LogNavigationDataBuild, VeryVerbose, "%s adding %i vertices from %ls.", __FUNCTION__, CollisionCache.Header.NumVerts, *ElementData.SourceElement.Get().GetFullName())
2629   Вызывает GeometryElement.GeomCoords.SetNumUninitialized(NumCoords)
2630   Вызывает GeometryElement.GeomIndices.SetNumUninitialized(NumIndices)
2632   Вызывает FMemory::Memcpy(GeometryElement.GeomCoords.GetData(), CollisionCache.Verts, sizeof(FVector::FReal) * NumCoords)
2633   Вызывает FMemory::Memcpy(GeometryElement.GeomIndices.GetData(), CollisionCache.Indices, sizeof(int32) * NumIndices)
2635   Записывает в GeometryElement.GeomCoordsBounds значение Unreal2RecastBox(ElementData.Bounds)
2637   Вызывает RawGeometry.Add(MoveTemp(GeometryElement))
```

<a id="sym-1482223"></a>

## FRecastTileGenerator::GenerateTileTimeSliced

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2641 · function

```
ETimeSliceWorkResult FRecastTileGenerator::GenerateTileTimeSliced()
```

AST · строки 2641–2707

```
2643 Вызывает UE_LOGF(LogNavigation, Verbose, "Building tile (time sliced): (%i,%i)", TileX, TileY)
2645 Объявляет — FNavMeshBuildContext BuildContext(*this);
2646 Объявляет — ETimeSliceWorkResult WorkResult = ETimeSliceWorkResult::Succeeded;
2648 Объявляет — dtLinkBuilderData linkBuiderData;
2649 Записывает в linkBuiderData.generatingLinks значение TileConfig.bGenerateLinks
2651 Вызывает check(TimeSliceManager)
2653 Выбор ветви — switch (GenerateTileTimeSlicedState)
2655   Ветка EGenerateTileTimeSlicedState::Invalid
2657     Вызывает ensureMsgf(false, TEXT("Invalid EGenerateTileTimeSlicedState, has this function been called when its already finished time processong?"))
2658     Возвращает ETimeSliceWorkResult::Failed
2660   Ветка EGenerateTileTimeSlicedState::GenerateCompressedLayers
2662     Если (bRegenerateCompressedLayers)
2664       Объявляет — const ETimeSliceWorkResult WorkResultCompressed = GenerateCompressedLayersTimeSliced(BuildContext);
2666       Если (WorkResultCompressed == ETimeSliceWorkResult::Succeeded)
2668         Записывает в GenerateTileTimeSlicedState значение EGenerateTileTimeSlicedState::GenerateNavigationData
2670         Вызывает DirtyLayers.Init(true, CompressedLayers.Num())
2672       Иначе
2672         Если (WorkResultCompressed == ETimeSliceWorkResult::Failed)
2674           Записывает в GenerateTileTimeSlicedState значение EGenerateTileTimeSlicedState::Invalid
2675           Возвращает ETimeSliceWorkResult::Failed
2678       Если (TimeSliceManager->GetTimeSlicer().IsTimeSliceFinishedCached())
2680         Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
2683     Иначе
2685       Записывает в GenerateTileTimeSlicedState значение EGenerateTileTimeSlicedState::GenerateNavigationData
2688   Ветка EGenerateTileTimeSlicedState::GenerateNavigationData
2690     Записывает в WorkResult значение GenerateNavigationDataTimeSliced(BuildContext, linkBuiderData)
2692     Если (WorkResult != ETimeSliceWorkResult::CallAgainNextTimeSlice)
2694       Записывает в GenerateTileTimeSlicedState значение EGenerateTileTimeSlicedState::Invalid
2697     Выходит из ближайшего цикла или switch — break;
2698   Ветка default
2700     Вызывает ensureMsgf(false, TEXT("unhandled EGenerateTileTimeSlicedState"))
2701     Возвращает ETimeSliceWorkResult::Failed
2703 Операция — ;
2706 Возвращает WorkResult
```

<a id="sym-1482224"></a>

## FRecastTileGenerator::GenerateTile

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2709 · function

```
bool FRecastTileGenerator::GenerateTile()
```

AST · строки 2709–2755

```
2711 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
2712   Объявляет — const double StartStamp = FPlatformTime::Seconds();
2713   Объявляет — double PostCompressLayerStamp = StartStamp;
2716 Вызывает UE_LOGF(LogNavigation, Verbose, "Building tile: (%i,%i)", TileX, TileY)
2718 Объявляет — FNavMeshBuildContext BuildContext(*this);
2719 Объявляет — bool bSuccess = true;
2721 Объявляет — dtLinkBuilderData LinkBuiderData;
2722 Записывает в LinkBuiderData.generatingLinks значение TileConfig.bGenerateLinks
2724 Если (bRegenerateCompressedLayers)
2726   Вызывает CompressedLayers.Reset()
2727   Записывает в bSuccess значение GenerateCompressedLayers(BuildContext, LinkBuiderData)
2729   Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
2730     Записывает в PostCompressLayerStamp значение FPlatformTime::Seconds()
2733   Если (bSuccess)
2736     Вызывает DirtyLayers.Init(true, CompressedLayers.Num())
2740 Если (bSuccess)
2742   Записывает в bSuccess значение GenerateNavigationData(BuildContext, LinkBuiderData)
2745 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
2746   Объявляет — const double EndStamp = FPlatformTime::Seconds();
2747   Записывает в BuildContext.InternalDebugData.BuildTime значение EndStamp - StartStamp
2748   Записывает в BuildContext.InternalDebugData.BuildCompressedLayerTime значение PostCompressLayerStamp - StartStamp
2749   Записывает в BuildContext.InternalDebugData.BuildNavigationDataTime значение EndStamp - PostCompressLayerStamp
2750   Записывает в BuildContext.InternalDebugData.Resolution значение (unsigned char)TileConfig.TileResolution
2754 Возвращает bSuccess
```

<a id="sym-1482225"></a>

## FTileRasterizationContext::FTileRasterizationContext

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2759 · function

```
FTileRasterizationContext::FTileRasterizationContext()
```

AST · строки 2759–2761

```
2759 Инициализирует — : LayerSet(nullptr), RasterizationFlags(rcRasterizationFlags(0))
2760 Пустое тело функции.
```

<a id="sym-1482226"></a>

## FTileRasterizationContext::~FTileRasterizationContext

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2763 · function

```
FTileRasterizationContext::~FTileRasterizationContext()
```

Передаёт управление rcFreeHeightfieldLayerSet с аргументами LayerSet. Сам вызов записан как отдельная инструкция.

AST · строки 2763–2766

```
2765 Вызывает rcFreeHeightfieldLayerSet(LayerSet)
```

<a id="sym-1482227"></a>

## FTileRasterizationContext::GetRasterizationFlags

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2768 · function

```
rcRasterizationFlags FTileRasterizationContext::GetRasterizationFlags() const
```

AST · строки 2768–2768

```
2768 Возвращает RasterizationFlags
```

<a id="sym-1482228"></a>

## FTileRasterizationContext::SetRasterizationFlags

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2769 · function

```
void FTileRasterizationContext::SetRasterizationFlags(rcRasterizationFlags Value)
```

Выполняет присваивание RasterizationFlags из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2769–2769

```
2769 Записывает в RasterizationFlags значение Value
```

<a id="sym-1482229"></a>

## FRecastTileGenerator::CreateHeightField

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2779 · function

```
bool FRecastTileGenerator::CreateHeightField(FNavMeshBuildContext & BuildContext)
```

AST · строки 2779–2833

```
2781 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
2782   Если (!IsTileDebugAllowingGeneration())
2784     Возвращает false
2788 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastCreateHeightField)
2794 Объявляет — const int64 size64 = (int64)TileConfig.tileSize + TileConfig.borderSize.low + TileConfig.borderSize.high;
2795 Если (size64 <= 0 || size64 > UE::NavMesh::Private::MaxHeightfieldSize)
2797   Вызывает BuildContext.log(RC_LOG_ERROR, "CreateHeightField: Heightfield size %lld is out of range [1, %d]. " "Skipping tile.", size64, UE::NavMesh::Private::MaxHeightfieldSize)
2799   Возвращает false
2801 Объявляет — const int size = (int)size64;
2802 Записывает в TileConfig.width значение size
2803 Записывает в TileConfig.height значение size
2805 Объявляет — const FVector::FReal BBoxPaddingLow = TileConfig.borderSize.low * TileConfig.cs;
2806 Объявляет — const FVector::FReal BBoxPaddingHigh = TileConfig.borderSize.high * TileConfig.cs;
2807 Обновляет TileConfig.bmin[0] операцией -= с BBoxPaddingLow
2808 Обновляет TileConfig.bmin[2] операцией -= с BBoxPaddingLow
2809 Обновляет TileConfig.bmax[0] операцией += с BBoxPaddingHigh
2810 Обновляет TileConfig.bmax[2] операцией += с BBoxPaddingHigh
2812 Вызывает BuildContext.log(RC_LOG_PROGRESS, "CreateHeightField:")
2813 Вызывает BuildContext.log(RC_LOG_PROGRESS, " - %d x %d cells", TileConfig.width, TileConfig.height)
2815 Объявляет — const bool bHasGeometry = RawGeometry.Num() > 0;
2818 Если (bHasGeometry)
2820   Записывает в SolidHF значение rcAllocHeightfield()
2821   Если (SolidHF == nullptr)
2823     Вызывает BuildContext.log(RC_LOG_ERROR, "CreateHeightField: Out of memory 'SolidHF'.")
2824     Возвращает false
2826   Если (!rcCreateHeightfield(&BuildContext, *SolidHF, TileConfig.width, TileConfig.height, TileConfig.bmin, TileConfig.bmax, TileConfig.cs, TileConfig.ch, bHasGeometryToRasterizeAsFilledConvexVolume))
2828     Вызывает BuildContext.log(RC_LOG_ERROR, "CreateHeightField: Could not create solid heightfield.")
2829     Возвращает false
2832 Возвращает true
```

<a id="sym-1482230"></a>

## FRecastTileGenerator::RasterizeGeometryRecastTimeSliced

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2835 · function

```
ETimeSliceWorkResult FRecastTileGenerator::RasterizeGeometryRecastTimeSliced(FNavMeshBuildContext & BuildContext,const TArray<FVector::FReal> & Coords,const TArray<int32> & Indices,const FBox & CoordsBounds,const rcRasterizationFlags RasterizationFlags,FTileRasterizationContext & RasterContext,TSubclassOf<UNavAreaBase> AreaClass)
```

AST · строки 2835–2912

```
2839 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_RasterizeGeometryRecast)
2841 Вызывает check(TimeSliceManager)
2843 Объявляет — const int32 NumFaces = Indices.Num() / 3;
2844 Объявляет — const int32 NumVerts = Coords.Num() / 3;
2846 Выбор ветви — switch (RasterizeGeomRecastState)
2848   Ветка ERasterizeGeomRecastTimeSlicedState::MarkWalkableTriangles
2850     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_MarkWalkableTriangles)
2852     Вызывает RasterizeGeomRecastTriAreas.AddZeroed(NumFaces)
2854     Вызывает rcMarkWalkableTriangles(&BuildContext, TileConfig.walkableSlopeAngle, Coords.GetData(), NumVerts, Indices.GetData(), NumFaces, RasterizeGeomRecastTriAreas.GetData())
2859     Если (AreaClass)
2861       Объявляет — const int32* AreaIDPtr = AdditionalCachedData.AreaClassToIdMap.Find(AreaClass);
2862       Если (AreaIDPtr)
2864         Вызывает rcApplyAreaToTriangles(RasterizeGeomRecastTriAreas.GetData(), NumFaces, IntCastChecked<uint8>(*AreaIDPtr))
2868     Записывает в RasterizeGeomRecastState значение ERasterizeGeomRecastTimeSlicedState::RasterizeTriangles
2870     Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), MarkWalkableTriangles)
2872     Если (TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished())
2874       Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
2877   Ветка ERasterizeGeomRecastTimeSlicedState::RasterizeTriangles
2879     Вызывает ComputeRasterizationMasks(BuildContext, RasterContext)
2881     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_RasterizeGeomRecastRasterizeTriangles)
2883     Объявляет — const FVector::FReal* BoundsMin = CoordsBounds.IsValid ? &CoordsBounds.Min.X : nullptr;
2884     Объявляет — const FVector::FReal* BoundsMax = CoordsBounds.IsValid ? &CoordsBounds.Max.X : nullptr;
2885     Объявляет — const TInlineMaskArray::ElementType* MaskArray = RasterContext.RasterizationMasks.Num() > 0 ? RasterContext.RasterizationMasks.GetData() : nullptr;
2886     Вызывает rcRasterizeTriangles(&BuildContext, Coords.GetData(), NumVerts, Indices.GetData(), RasterizeGeomRecastTriAreas.GetData(), NumFaces, *SolidHF, TileConfig.walkableClimb, RasterizationFlags, MaskArray, BoundsMin, BoundsMax)
2891     Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
2892       Обновляет BuildContext.InternalDebugData.TriangleCount операцией += с NumFaces
2895     Вызывает RasterizeGeomRecastTriAreas.Reset()
2898     Записывает в RasterizeGeomRecastState значение ERasterizeGeomRecastTimeSlicedState::MarkWalkableTriangles
2900     Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), RasterizeTriangles)
2902     Вызывает TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished()
2904     Выходит из ближайшего цикла или switch — break;
2905   Ветка default
2907     Вызывает ensureMsgf(false, TEXT("unhandled ERasterizeGeomRecastTimeSlicedState"))
2908     Возвращает ETimeSliceWorkResult::Failed
2911 Возвращает ETimeSliceWorkResult::Succeeded
```

<a id="sym-1482231"></a>

## FRecastTileGenerator::RasterizeGeometryRecast

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2914 · function

```
void FRecastTileGenerator::RasterizeGeometryRecast(FNavMeshBuildContext & BuildContext,const TArray<FVector::FReal> & Coords,const TArray<int32> & Indices,const FBox & CoordsBounds,const rcRasterizationFlags RasterizationFlags,FTileRasterizationContext & RasterContext,TSubclassOf<UNavAreaBase> AreaClass)
```

AST · строки 2914–2973

```
2918 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_RasterizeGeometryRecast)
2920 Объявляет — const int32 NumFaces = Indices.Num() / 3;
2921 Объявляет — const int32 NumVerts = Coords.Num() / 3;
2923 Вызывает RasterizeGeomRecastTriAreas.AddZeroed(NumFaces)
2926 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_MarkWalkableTriangles)
2928 Вызывает rcMarkWalkableTriangles(&BuildContext, TileConfig.walkableSlopeAngle, Coords.GetData(), NumVerts, Indices.GetData(), NumFaces, RasterizeGeomRecastTriAreas.GetData())
2933 Если (AreaClass)
2935   Объявляет — const int32* AreaIDPtr = AdditionalCachedData.AreaClassToIdMap.Find(AreaClass);
2936   Если (AreaIDPtr)
2938     Вызывает rcApplyAreaToTriangles(RasterizeGeomRecastTriAreas.GetData(), NumFaces, IntCastChecked<uint8>(*AreaIDPtr))
2944 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_RasterizeGeomRecastRasterizeTriangles)
2946 Объявляет — const FVector::FReal* BoundsMin = CoordsBounds.IsValid ? &CoordsBounds.Min.X : nullptr;
2947 Объявляет — const FVector::FReal* BoundsMax = CoordsBounds.IsValid ? &CoordsBounds.Max.X : nullptr;
2948 Объявляет — const TInlineMaskArray::ElementType* MaskArray = RasterContext.RasterizationMasks.Num() > 0 ? RasterContext.RasterizationMasks.GetData() : nullptr;
2949 Вызывает rcRasterizeTriangles(&BuildContext, Coords.GetData(), NumVerts, Indices.GetData(), RasterizeGeomRecastTriAreas.GetData(), NumFaces, *SolidHF, TileConfig.walkableClimb, RasterizationFlags, MaskArray, BoundsMin, BoundsMax)
2955 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
2956   Обновляет BuildContext.InternalDebugData.TriangleCount операцией += с NumFaces
2958   Если (IsTileDebugActive() && TileDebugSettings.bCollisionGeometry)
2960     Объявляет — TArray<FVector::FReal> Normals;
2961     Вызывает Normals.AddZeroed(NumFaces*3)
2963     Вызывает rcCalcTriNormals(Coords.GetData(), NumVerts, Indices.GetData(), NumFaces, Normals.GetData())
2965     Объявляет — constexpr FVector::FReal TextureScale = 1.;
2966     Вызывает duDebugDrawTriMesh(&BuildContext.InternalDebugData, Coords.GetData(), NumVerts, Indices.GetData(), Normals.GetData(), NumFaces, RasterizeGeomRecastTriAreas.GetData(), TextureScale)
2969   Обновляет BuildContext.InternalDebugData.TriangleCount операцией += с NumFaces
2972 Вызывает RasterizeGeomRecastTriAreas.Reset()
```

<a id="sym-1482232"></a>

## FRecastTileGenerator::RasterizeGeometryTransformCoordsAndFlipIndices

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 2975 · function

```
void FRecastTileGenerator::RasterizeGeometryTransformCoordsAndFlipIndices(const TArray<FVector::FReal> & Coords,const TArray<int32> & Indices,const FBox & CoordsBounds,const FTransform & LocalToWorld)
```

AST · строки 2975–3014

```
2977 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_RasterizeGeometryTransformCoordsAndFlipIndices)
2979 Вызывает RasterizeGeometryWorldRecastCoords.SetNumUninitialized(Coords.Num(), EAllowShrinking::No)
2980 Записывает в RasterizeGeometryWorldRecastCoordsBounds значение FBox(ForceInit)
2982 Объявляет — FMatrix LocalToRecastWorld = LocalToWorld.ToMatrixWithScale() * Unreal2RecastMatrix();
2985 Цикл — for (int32 i = 0; i < Coords.Num(); i += 3)
2988   Объявляет — FVector WorldRecastCoord = LocalToRecastWorld.TransformPosition(Recast2UnrealPoint(&Coords[i]));
2990   Записывает в RasterizeGeometryWorldRecastCoords[i + 0] значение WorldRecastCoord.X
2991   Записывает в RasterizeGeometryWorldRecastCoords[i + 1] значение WorldRecastCoord.Y
2992   Записывает в RasterizeGeometryWorldRecastCoords[i + 2] значение WorldRecastCoord.Z
2996 Записывает в bRasterizeGeometryUseFlippedIndices значение false
2997 Если (LocalToWorld.GetDeterminant() < 0.f)
2999   Записывает в bRasterizeGeometryUseFlippedIndices значение true
3000   Вызывает RasterizeGeometryFlippedIndices.SetNumUninitialized(Indices.Num(), EAllowShrinking::No)
3002   Цикл — for (int32 i = 0; i < Indices.Num(); i += 3)
3004     Записывает в RasterizeGeometryFlippedIndices[i] значение Indices[i + 2]
3005     Записывает в RasterizeGeometryFlippedIndices[i + 1] значение Indices[i + 1]
3006     Записывает в RasterizeGeometryFlippedIndices[i + 2] значение Indices[i]
3010 Если (CoordsBounds.IsValid)
3012   Записывает в RasterizeGeometryWorldRecastCoordsBounds значение Recast2UnrealBox(CoordsBounds).TransformBy(LocalToRecastWorld)
```

<a id="sym-1482233"></a>

## FRecastTileGenerator::RasterizeGeometryTimeSliced

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3016 · function

```
ETimeSliceWorkResult FRecastTileGenerator::RasterizeGeometryTimeSliced(FNavMeshBuildContext & BuildContext,const TArray<FVector::FReal> & Coords,const TArray<int32> & Indices,const FBox & CoordsBounds,const FTransform & LocalToWorld,const rcRasterizationFlags RasterizationFlags,FTileRasterizationContext & RasterContext,TSubclassOf<UNavAreaBase> AreaClass)
```

AST · строки 3016–3067

```
3026 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_RasterizeGeometry)
3028 Вызывает check(TimeSliceManager)
3030 Объявляет — ETimeSliceWorkResult WorkResult = ETimeSliceWorkResult::Succeeded;
3032 Выбор ветви — switch (RasterizeGeomState)
3034   Ветка ERasterizeGeomTimeSlicedState::RasterizeGeometryTransformCoordsAndFlipIndices
3036     Вызывает RasterizeGeometryTransformCoordsAndFlipIndices(Coords, Indices, CoordsBounds, LocalToWorld)
3038     Записывает в RasterizeGeomState значение ERasterizeGeomTimeSlicedState::RasterizeGeometryRecast
3040     Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), RasterizeGeometryTransformCoordsAndFlipIndices)
3042     Если (TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished())
3044       Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3047   Ветка ERasterizeGeomTimeSlicedState::RasterizeGeometryRecast
3049     Объявляет — const TArray<int32>& RasterizeGeometryIndices = bRasterizeGeometryUseFlippedIndices ? RasterizeGeometryFlippedIndices : Indices;
3050     Записывает в WorkResult значение RasterizeGeometryRecastTimeSliced(BuildContext, RasterizeGeometryWorldRecastCoords, RasterizeGeometryIndices, RasterizeGeometryWorldRecastCoordsBounds, RasterizationFlags, RasterContext, AreaClass)
3053     Если (WorkResult != ETimeSliceWorkResult::CallAgainNextTimeSlice)
3056       Записывает в RasterizeGeomState значение ERasterizeGeomTimeSlicedState::RasterizeGeometryTransformCoordsAndFlipIndices
3059     Выходит из ближайшего цикла или switch — break;
3060   Ветка default
3062     Вызывает ensureMsgf(false, TEXT("unhandled ERasterizeGeomTimeSlicedState"))
3063     Возвращает ETimeSliceWorkResult(ETimeSliceWorkResult::Failed)
3066 Возвращает WorkResult
```

<a id="sym-1482234"></a>

## FRecastTileGenerator::RasterizeGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3069 · function

```
void FRecastTileGenerator::RasterizeGeometry(FNavMeshBuildContext & BuildContext,const TArray<FVector::FReal> & Coords,const TArray<int32> & Indices,const FBox & CoordsBounds,const FTransform & LocalToWorld,const rcRasterizationFlags RasterizationFlags,FTileRasterizationContext & RasterContext,TSubclassOf<UNavAreaBase> AreaClass)
```

AST · строки 3069–3085

```
3079 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_RasterizeGeometry)
3081 Вызывает RasterizeGeometryTransformCoordsAndFlipIndices(Coords, Indices, CoordsBounds, LocalToWorld)
3082 Объявляет — const TArray<int32>& RasterizeGeometryIndices = bRasterizeGeometryUseFlippedIndices ? RasterizeGeometryFlippedIndices : Indices;
3083 Вызывает RasterizeGeometryRecast(BuildContext, RasterizeGeometryWorldRecastCoords, RasterizeGeometryIndices, RasterizeGeometryWorldRecastCoordsBounds, RasterizationFlags, RasterContext, AreaClass)
```

<a id="sym-1482235"></a>

## FRecastTileGenerator::RasterizeTrianglesTimeSliced

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3087 · function

```
ETimeSliceWorkResult FRecastTileGenerator::RasterizeTrianglesTimeSliced(FNavMeshBuildContext & BuildContext,FTileRasterizationContext & RasterContext)
```

AST с фрагментами · строки 3087–3141

```
3090 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastRasterizeTriangles)
3092 Вызывает check(TimeSliceManager)
3094 Цикл с условием — while (RasterizeTrianglesTimeSlicedRawGeomIdx < RawGeometry.Num())
3096   Объявляет — const FRecastRawGeometryElement& Element = RawGeometry[RasterizeTrianglesTimeSlicedRawGeomIdx];
3097   Если (Element.PerInstanceTransform.Num() > 0)
3099     Цикл с условием — while (RasterizeTrianglesTimeSlicedInstTransformIdx < Element.PerInstanceTransform.Num())
3101       Объявляет — const FTransform& InstanceTransform = Element.PerInstanceTransform[RasterizeTrianglesTimeSlicedInstTransformIdx];
3102       Объявляет — const ETimeSliceWorkResult WorkResult = RasterizeGeometryTimeSliced(BuildContext, Element.GeomCoords, Element.GeomIndices, Element.GeomCoordsBounds, InstanceTransform, Element.RasterizationFlags, RasterContext, Element.AreaClass);
3107       Если (TimeSliceManager->GetTimeSlicer().IsTimeSliceFinishedCached())
3109         Если (WorkResult != ETimeSliceWorkResult::CallAgainNextTimeSlice)
3111           Операция — ++RasterizeTrianglesTimeSlicedInstTransformIdx
3114         Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3117       Операция — ++RasterizeTrianglesTimeSlicedInstTransformIdx
3120     Записывает в RasterizeTrianglesTimeSlicedInstTransformIdx значение 0
3122   Иначе
3124     Объявляет — const ETimeSliceWorkResult WorkResult = RasterizeGeometryRecastTimeSliced(BuildContext, Element.GeomCoords, Element.GeomIndices, Element.GeomCoordsBounds, Element.RasterizationFlags, RasterContext, Element.AreaClass);
3127     Если (TimeSliceManager->GetTimeSlicer().IsTimeSliceFinishedCached())
3129       Если (WorkResult != ETimeSliceWorkResult::CallAgainNextTimeSlice)
3131         Операция — ++RasterizeTrianglesTimeSlicedRawGeomIdx
3133       Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3136   Операция — ++RasterizeTrianglesTimeSlicedRawGeomIdx
3140 Возвращает ETimeSliceWorkResult::Succeeded
```

<a id="sym-1482236"></a>

## FRecastTileGenerator::RasterizeTriangles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3143 · function

```
void FRecastTileGenerator::RasterizeTriangles(FNavMeshBuildContext & BuildContext,FTileRasterizationContext & RasterContext)
```

AST с фрагментами · строки 3143–3165

```
3146 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastRasterizeTriangles)
3148 Цикл — for (int32 RawGeomIdx = 0; RawGeomIdx < RawGeometry.Num(); ++RawGeomIdx)
3150   Объявляет — const FRecastRawGeometryElement& Element = RawGeometry[RawGeomIdx];
3151   Если (Element.PerInstanceTransform.Num() > 0)
3153     Перебор — for (const FTransform& InstanceTransform : Element.PerInstanceTransform)
3155       Вызывает RasterizeGeometry(BuildContext, Element.GeomCoords, Element.GeomIndices, Element.GeomCoordsBounds, InstanceTransform, Element.RasterizationFlags, RasterContext, Element.AreaClass)
3159   Иначе
3161     Вызывает RasterizeGeometryRecast(BuildContext, Element.GeomCoords, Element.GeomIndices, Element.GeomCoordsBounds, Element.RasterizationFlags, RasterContext, Element.AreaClass)
```

<a id="sym-1482237"></a>

## FRecastTileGenerator::GenerateRecastFilter

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3167 · function

```
void FRecastTileGenerator::GenerateRecastFilter(FNavMeshBuildContext & BuildContext)
```

AST с фрагментами · строки 3167–3204

```
3169 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastFilter) // TileConfig.walkableHeight is set to 1 when marking low spans, calculate real value for filtering const
3172 Объявляет — int32 FilterWalkableHeight = FMath::CeilToInt(TileConfig.AgentHeight / static_cast<float>(TileConfig.ch));
3178 Вызывает rcFilterLowHangingWalkableObstacles(&BuildContext, TileConfig.walkableClimb, *SolidHF)
3181 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_FilterLedgeSpans)
3183 Вызывает rcFilterLedgeSpans(&BuildContext, TileConfig.walkableHeight, TileConfig.walkableClimb, (rcNeighborSlopeFilterMode)TileConfig.LedgeSlopeFilterMode, TileConfig.maxStepFromWalkableSlope, TileConfig.ch, *SolidHF)
3186 Если (!TileConfig.bMarkLowHeightAreas)
3188   Вызывает rcFilterWalkableLowHeightSpans(&BuildContext, TileConfig.walkableHeight, *SolidHF)
3190 Иначе
3190   Если (TileConfig.bFilterLowSpanFromTileCache)
3195     Если (TileConfig.bFilterLowSpanSequences && bHasLowAreaModifiers)
3197       Вызывает rcFilterWalkableLowHeightSpansSequences(&BuildContext, FilterWalkableHeight, *SolidHF)
3199     Иначе
3201       Вызывает rcFilterWalkableLowHeightSpans(&BuildContext, FilterWalkableHeight, *SolidHF)
```

<a id="sym-1482238"></a>

## FRecastTileGenerator::GenerateRecastFilterTimeSliced

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3206 · function

```
ETimeSliceWorkResult FRecastTileGenerator::GenerateRecastFilterTimeSliced(FNavMeshBuildContext & BuildContext)
```

AST с фрагментами · строки 3206–3287

```
3208 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastFilter)
3210 Вызывает check(TimeSliceManager)
3212 Объявляет — ETimeSliceWorkResult WorkResult = ETimeSliceWorkResult::Succeeded;
3214 Выбор ветви — switch (GenerateRecastFilterState)
3216   Ветка EGenerateRecastFilterTimeSlicedState::FilterLowHangingWalkableObstacles
3221     Вызывает rcFilterLowHangingWalkableObstacles(&BuildContext, TileConfig.walkableClimb, *SolidHF)
3222     Записывает в GenerateRecastFilterState значение EGenerateRecastFilterTimeSlicedState::FilterLedgeSpans
3224   Ветка EGenerateRecastFilterTimeSlicedState::FilterLedgeSpans
3226     Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_FilterLedgeSpans)
3228     Объявляет — bool DoIter = true;
3230     Тело цикла — do
3232       Вызывает rcFilterLedgeSpans(&BuildContext, TileConfig.walkableHeight, TileConfig.walkableClimb, (rcNeighborSlopeFilterMode)TileConfig.LedgeSlopeFilterMode, TileConfig.maxStepFromWalkableSlope, TileConfig.ch, GenRecastFilterLedgeSpansYStart, TileTimeSliceSettings.FilterLedgeSpansMaxYProcess, *SolidHF)
3236       Обновляет GenRecastFilterLedgeSpansYStart операцией += с TileTimeSliceSettings.FilterLedgeSpansMaxYProcess
3238       Если (GenRecastFilterLedgeSpansYStart >= SolidHF->height)
3240         Записывает в GenRecastFilterLedgeSpansYStart значение 0
3241         Записывает в DoIter значение false
3242         Записывает в GenerateRecastFilterState значение EGenerateRecastFilterTimeSlicedState::FilterWalkableLowHeightSpans
3245       Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), FilterLedgeSpans)
3248       Если (TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished())
3250         Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3230     Условие продолжения — (DoIter)
3254   Ветка EGenerateRecastFilterTimeSlicedState::FilterWalkableLowHeightSpans
3257     Объявляет — const int32 FilterWalkableHeight = FMath::CeilToInt(TileConfig.AgentHeight / static_cast<float>(TileConfig.ch));
3259     Если (!TileConfig.bMarkLowHeightAreas)
3261       Вызывает rcFilterWalkableLowHeightSpans(&BuildContext, TileConfig.walkableHeight, *SolidHF)
3263     Иначе
3263       Если (TileConfig.bFilterLowSpanFromTileCache)
3267         Если (TileConfig.bFilterLowSpanSequences && bHasLowAreaModifiers)
3269           Вызывает rcFilterWalkableLowHeightSpansSequences(&BuildContext, FilterWalkableHeight, *SolidHF)
3271         Иначе
3273           Вызывает rcFilterWalkableLowHeightSpans(&BuildContext, FilterWalkableHeight, *SolidHF)
3276     Записывает в GenerateRecastFilterState значение EGenerateRecastFilterTimeSlicedState::FilterLowHangingWalkableObstacles
3278     Выходит из ближайшего цикла или switch — break;
3279   Ветка default
3281     Вызывает ensureMsgf(false, TEXT("unhandled EGenerateRecastFilterTimeSlicedState"))
3282     Возвращает ETimeSliceWorkResult::Failed
3286 Возвращает ETimeSliceWorkResult::Succeeded
```

<a id="sym-1482239"></a>

## FRecastTileGenerator::BuildCompactHeightField

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3289 · function

```
bool FRecastTileGenerator::BuildCompactHeightField(FNavMeshBuildContext & BuildContext)
```

AST · строки 3289–3317

```
3291 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildCompactHeightField)
3296 Записывает в CompactHF значение rcAllocCompactHeightfield()
3297 Если (CompactHF == nullptr)
3299   Вызывает BuildContext.log(RC_LOG_ERROR, "BuildCompactHeightField: Out of memory 'CompactHF'.")
3300   Возвращает false
3302 Если (!rcBuildCompactHeightfield(&BuildContext, TileConfig.walkableHeight, TileConfig.walkableClimb, *SolidHF, *CompactHF))
3304   Объявляет — const int SpanCount = rcGetHeightFieldSpanCount(&BuildContext, *SolidHF);
3305   Если (SpanCount > 0)
3307     Вызывает BuildContext.log(RC_LOG_ERROR, "BuildCompactHeightField: Could not build compact data.")
3310   Иначе
3312     Вызывает BuildContext.log(RC_LOG_WARNING, "BuildCompactHeightField: no walkable spans - aborting")
3314   Возвращает false
3316 Возвращает true
```

<a id="sym-1482240"></a>

## FRecastTileGenerator::RecastErodeWalkable

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3319 · function

```
bool FRecastTileGenerator::RecastErodeWalkable(FNavMeshBuildContext & BuildContext)
```

AST · строки 3319–3351

```
3321 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastErodeWalkable)
3324 Объявляет — const int32 FilterWalkableHeight = FMath::CeilToInt(TileConfig.AgentHeight / static_cast<float>(TileConfig.ch));
3326 Если (static_cast<float>(TileConfig.walkableRadius) > RECAST_VERY_SMALL_AGENT_RADIUS)
3328   Объявляет — uint8 FilterFlags = 0;
3329   Если (TileConfig.bFilterLowSpanSequences)
3331     Записывает в FilterFlags значение RC_LOW_FILTER_POST_PROCESS | (TileConfig.bFilterLowSpanFromTileCache ? 0 : RC_LOW_FILTER_SEED_SPANS)
3334   Объявляет — const bool bEroded = TileConfig.bMarkLowHeightAreas ? rcErodeWalkableAndLowAreas(&BuildContext, TileConfig.walkableRadius, FilterWalkableHeight, RECAST_LOW_AREA, FilterFlags, *CompactHF) : rcErodeWalkableArea(&BuildContext, TileConfig.walkableRadius, *CompactHF);
3338   Если (!bEroded)
3340     Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateCompressedLayers: Could not erode.")
3341     Возвращает false
3345 Иначе
3345   Если (TileConfig.bMarkLowHeightAreas)
3347     Вызывает rcMarkLowAreas(&BuildContext, FilterWalkableHeight, RECAST_LOW_AREA, *CompactHF)
3350 Возвращает true
```

<a id="sym-1482241"></a>

## FRecastTileGenerator::RecastBuildLayers

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3353 · function

```
bool FRecastTileGenerator::RecastBuildLayers(FNavMeshBuildContext & BuildContext,FTileRasterizationContext & RasterContext)
```

AST · строки 3353–3396

```
3355 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildLayers)
3357 Записывает в RasterContext.LayerSet значение rcAllocHeightfieldLayerSet()
3358 Если (RasterContext.LayerSet == nullptr)
3360   Вызывает BuildContext.log(RC_LOG_ERROR, "RecastBuildLayers: Out of memory 'LayerSet'.")
3361   Возвращает false
3364 Если (TileConfig.regionPartitioning == RC_REGION_MONOTONE)
3366   Если (!rcBuildHeightfieldLayersMonotone(&BuildContext, *CompactHF, TileConfig.borderSize, TileConfig.walkableHeight, *RasterContext.LayerSet))
3368     Вызывает BuildContext.log(RC_LOG_ERROR, "RecastBuildLayers: Could not build heightfield layers.")
3369     Возвращает false
3373 Иначе
3373   Если (TileConfig.regionPartitioning == RC_REGION_WATERSHED)
3375     Если (!rcBuildDistanceField(&BuildContext, *CompactHF))
3377       Вызывает BuildContext.log(RC_LOG_ERROR, "RecastBuildLayers: Could not build distance field.")
3378       Возвращает false
3381     Если (!rcBuildHeightfieldLayers(&BuildContext, *CompactHF, TileConfig.borderSize, TileConfig.walkableHeight, *RasterContext.LayerSet))
3383       Вызывает BuildContext.log(RC_LOG_ERROR, "RecastBuildLayers: Could not build heightfield layers.")
3384       Возвращает false
3387   Иначе
3389     Если (!rcBuildHeightfieldLayersChunky(&BuildContext, *CompactHF, TileConfig.borderSize, TileConfig.walkableHeight, TileConfig.regionChunkSize, *RasterContext.LayerSet))
3391       Вызывает BuildContext.log(RC_LOG_ERROR, "RecastBuildLayers: Could not build heightfield layers.")
3392       Возвращает false
3395 Возвращает true
```

<a id="sym-1482242"></a>

## FRecastTileGenerator::RecastBuildTileCache

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3398 · function

```
bool FRecastTileGenerator::RecastBuildTileCache(FNavMeshBuildContext & BuildContext,FTileRasterizationContext & RasterContext)
```

AST с фрагментами · строки 3398–3487

```
3400 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildTileCache)
3402 Объявляет — const int32 NumLayers = RasterContext.LayerSet->nlayers;
3407 Объявляет — const FVector::FReal StepHeights = TileConfig.AgentMaxClimb;
3409 Объявляет — FTileCacheCompressor TileCompressor;
3410 Цикл — for (int32 i = 0; i < NumLayers; i++)
3412   Объявляет — const rcHeightfieldLayer* layer = &RasterContext.LayerSet->layers[i];
3415   Объявляет — dtTileCacheLayerHeader header;
3416   Записывает в header.version значение DT_TILECACHE_VERSION
3419   Записывает в header.tx значение TileX
3420   Записывает в header.ty значение TileY
3421   Записывает в header.tlayer значение i
3422   Вызывает dtVcopy(header.bmin, layer->bmin)
3423   Вызывает dtVcopy(header.bmax, layer->bmax)
3426   Записывает в header.width значение (unsigned short)layer->width
3427   Записывает в header.height значение (unsigned short)layer->height
3428   Записывает в header.minx значение (unsigned short)layer->minx
3429   Записывает в header.maxx значение (unsigned short)layer->maxx
3430   Записывает в header.miny значение (unsigned short)layer->miny
3431   Записывает в header.maxy значение (unsigned short)layer->maxy
3434   Объявляет — FBox LayerBBox = Recast2UnrealBox(header.bmin, header.bmax);
3435   Обновляет LayerBBox.Min.Z операцией -= с StepHeights
3436   Обновляет LayerBBox.Max.Z операцией += с StepHeights
3439   Объявляет — uint8* TileData = nullptr;
3440   Объявляет — int32 TileDataSize = 0;
3441   Объявляет — const dtStatus status = dtBuildTileCacheLayer(&TileCompressor, &header, layer->heights, layer->areas, layer->cons, &TileData, &TileDataSize);
3442   Если (dtStatusFailed(status))
3444     Вызывает dtFree(TileData, DT_ALLOC_PERM_TILE_DATA)
3445     Вызывает BuildContext.log(RC_LOG_ERROR, "RecastBuildTileCache: failed to build layer.")
3446     Возвращает false
3448   Ветка препроцессора — #if !UE_BUILD_SHIPPING && OUTPUT_NAV_TILE_LAYER_COMPRESSION_DATA
3449     Операция — else { const int gridSize = (int)header.width * (int)header.height
3452     Объявляет — const int bufferSize = gridSize * 4;
3454     Вызывает FPlatformMisc::CustomNamedStat("NavTileLayerUncompSize", static_cast<float>(bufferSize), "NavMesh", "Bytes")
3455     Вызывает FPlatformMisc::CustomNamedStat("NavTileLayerCompSize", static_cast<float>(TileDataSize), "NavMesh", "Bytes")
3456     Фрагмент с неоднозначным синтаксисом — }
3462   Объявляет — uint8* CompressedData = (uint8*)dtAlloc(TileDataSize * sizeof(uint8), DT_ALLOC_PERM_TILE_DATA);
3463   Если (CompressedData == nullptr)
3465     Вызывает dtFree(TileData, DT_ALLOC_PERM_TILE_DATA)
3466     Вызывает BuildContext.log(RC_LOG_ERROR, "RecastBuildTileCache: Out of memory 'CompressedData'.")
3467     Возвращает false
3470   Вызывает FMemory::Memcpy(CompressedData, TileData, TileDataSize)
3471   Вызывает RasterContext.Layers.Add(FNavMeshTileData(CompressedData, TileDataSize, i, LayerBBox))
3473   Вызывает dtFree(TileData, DT_ALLOC_PERM_TILE_DATA)
3475   Объявляет — const int32 UncompressedSize = ((sizeof(dtTileCacheLayerHeader) + 3) & ~3) + (3 * header.width * header.height);
3476   Объявляет — const float Inv1kB = 1.0f / 1024.0f;
3477   Вызывает BuildContext.log(RC_LOG_PROGRESS, ">> Cache[%d,%d:%d] = %.2fkB (full:%.2fkB rate:%.2f%%)", TileX, TileY, i, static_cast<float>(TileDataSize) * Inv1kB, static_cast<float>(UncompressedSize) * Inv1kB, static_cast<float>(TileDataSize) / static_cast<float>(UncompressedSize))
3485 Записывает в CompressedLayers значение MoveTemp(RasterContext.Layers)
3486 Возвращает true
```

<a id="sym-1482243"></a>

## FRecastTileGenerator::GenerateCompressedLayersTimeSliced

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3489 · function

```
ETimeSliceWorkResult FRecastTileGenerator::GenerateCompressedLayersTimeSliced(FNavMeshBuildContext & BuildContext)
```

AST · строки 3489–3677

```
3491 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildCompressedLayers)
3493 Вызывает check(TimeSliceManager)
3495 Объявляет — FTileRasterizationContext* RasterContext = GenCompressedlayersTimeSlicedRasterContext.Get();
3497 Выбор ветви — switch (GenCompressedLayersTimeSlicedState)
3499   Ветка EGenerateCompressedLayersTimeSliced::Invalid
3501     Вызывает ensureMsgf(false, TEXT("Invalid EGenerateCompressedLayersTimeSliced, has this function been called when its already finished processing?"))
3502     Возвращает ETimeSliceWorkResult::Failed
3505   Ветка EGenerateCompressedLayersTimeSliced::Init
3507     Вызывает CompressedLayers.Reset()
3508     Записывает в GenCompressedlayersTimeSlicedRasterContext значение MakeUnique<FTileRasterizationContext>()
3509     Записывает в RasterContext значение GenCompressedlayersTimeSlicedRasterContext.Get()
3510     Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::CreateHeightField
3512   Ветка EGenerateCompressedLayersTimeSliced::CreateHeightField
3514     Если (!CreateHeightField(BuildContext))
3516       Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::Invalid
3518       Возвращает ETimeSliceWorkResult::Failed
3521     Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::RasterizeTriangles
3523     Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), CreateHeightField)
3525     Если (TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished())
3527       Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3530   Ветка EGenerateCompressedLayersTimeSliced::RasterizeTriangles
3532     Объявляет — const ETimeSliceWorkResult WorkResult = RasterizeTrianglesTimeSliced(BuildContext, *RasterContext);
3535     Если (WorkResult != ETimeSliceWorkResult::CallAgainNextTimeSlice)
3537       Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::EmptyLayers
3540     Если (TimeSliceManager->GetTimeSlicer().IsTimeSliceFinishedCached())
3542       Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3545   Ветка EGenerateCompressedLayersTimeSliced::EmptyLayers
3547     Если (!SolidHF || SolidHF->pools == 0)
3549       Вызывает BuildContext.log(RC_LOG_WARNING, "GenerateCompressedLayersTimeSliced: empty tile - aborting")
3552       Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::Invalid
3553       Возвращает ETimeSliceWorkResult::Succeeded
3556     Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::VoxelFilter
3559   Ветка EGenerateCompressedLayersTimeSliced::VoxelFilter
3561     Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::RecastFilter
3563     Если (TileConfig.bPerformVoxelFiltering && !bFullyEncapsulatedByInclusionBounds)
3565       Вызывает ApplyVoxelFilter(SolidHF, TileConfig.walkableRadius)
3567       Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), VoxelFilter)
3569       Если (TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished())
3571         Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3575   Ветка EGenerateCompressedLayersTimeSliced::RecastFilter
3577     Объявляет — const ETimeSliceWorkResult WorkResult = GenerateRecastFilterTimeSliced(BuildContext);
3580     Если (WorkResult != ETimeSliceWorkResult::CallAgainNextTimeSlice)
3582       Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::CompactHeightField
3585     Если (TimeSliceManager->GetTimeSlicer().IsTimeSliceFinishedCached())
3587       Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3590   Ветка EGenerateCompressedLayersTimeSliced::CompactHeightField
3592     Если (!BuildCompactHeightField(BuildContext))
3595       Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::Invalid
3597       Возвращает ETimeSliceWorkResult::Failed
3600     Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::ErodeWalkable
3602     Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), CompactHeightField)
3604     Если (TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished())
3606       Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3609   Ветка EGenerateCompressedLayersTimeSliced::ErodeWalkable
3611     Если (!RecastErodeWalkable(BuildContext))
3614       Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::Invalid
3616       Возвращает ETimeSliceWorkResult::Failed
3619     Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::BuildLayers
3621     Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), ErodeWalkable)
3623     Если (TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished())
3625       Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3628   Ветка EGenerateCompressedLayersTimeSliced::BuildLayers
3630     Объявляет — const bool bRecastBuildLayers = RecastBuildLayers(BuildContext, *RasterContext);
3632     Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), BuildLayers)
3635     Вызывает TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished()
3637     Если (!bRecastBuildLayers)
3639       Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::Invalid
3641       Возвращает ETimeSliceWorkResult::Failed
3644     Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::BuildTileCache
3646     Если (TimeSliceManager->GetTimeSlicer().IsTimeSliceFinishedCached())
3648       Возвращает ETimeSliceWorkResult::CallAgainNextTimeSlice
3651   Ветка EGenerateCompressedLayersTimeSliced::BuildTileCache
3653     Записывает в GenCompressedLayersTimeSlicedState значение EGenerateCompressedLayersTimeSliced::Invalid
3655     Объявляет — const bool bRecastBuildTileCache = RecastBuildTileCache(BuildContext, *RasterContext);
3657     Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), BuildTileCache)
3660     Вызывает TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished()
3662     Если (!bRecastBuildTileCache)
3664       Возвращает ETimeSliceWorkResult::Failed
3667     Выходит из ближайшего цикла или switch — break;
3669   Ветка default
3671     Вызывает ensureMsgf(false, TEXT("unknow EGenerateCompressedLayersTimeSliced state"))
3672     Возвращает ETimeSliceWorkResult::Failed
3676 Возвращает ETimeSliceWorkResult::Succeeded
```

<a id="sym-1482244"></a>

## UE::NavMesh::Private::ComputeConfigBorderSizes

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3682 · function

```
void UE::NavMesh::Private::ComputeConfigBorderSizes(const bool bGeneratingLinks,FRecastBuildConfig & InOutConfig)
```

AST · строки 3682–3707

```
3684 Объявляет — int BorderForLinksVx = 0;
3685 Если (bGeneratingLinks)
3687   Записывает в BorderForLinksVx значение (int)FMath::CeilToInt((rcReal)InOutConfig.LinkSpillDistance / InOutConfig.cs) + InOutConfig.walkableRadius
3692   Если (BorderForLinksVx > InOutConfig.tileSize)
3694     Вызывает UE_LOGF(LogNavigationDataBuild, Warning, "ComputeConfigBorderSizes: BorderForLinks (%d vx) exceeds tileSize (%d vx). " "This will increase memory usage during nav build.", BorderForLinksVx, InOutConfig.tileSize)
3702 Объявляет — const int BorderForAgentVx = InOutConfig.walkableRadius + 3;
3705 Записывает в InOutConfig.borderSize.low значение UE::NavMesh::Private::bUseAsymetricBorderSizes ? BorderForAgentVx : FMath::Max(BorderForAgentVx, BorderForLinksVx)
3706 Записывает в InOutConfig.borderSize.high значение FMath::Max(BorderForAgentVx, BorderForLinksVx)
```

<a id="sym-1482245"></a>

## UE::NavMesh::Private::DrawHeightfield

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3710 · function

```
void UE::NavMesh::Private::DrawHeightfield(const EHeightFieldRenderMode RenderMode,duDebugDraw * dd,const rcHeightfield & hf)
```

AST · строки 3710–3720

```
3712 Если (RenderMode == EHeightFieldRenderMode::Solid)
3714   Вызывает duDebugDrawHeightfieldSolid(dd, hf)
3716 Иначе
3718   Вызывает duDebugDrawHeightfieldWalkable(dd, hf)
```

<a id="sym-1482246"></a>

## FRecastTileGenerator::GenerateCompressedLayers

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3724 · function

```
bool FRecastTileGenerator::GenerateCompressedLayers(FNavMeshBuildContext & BuildContext,const dtLinkBuilderData & InLinkBuilderData)
```

AST · строки 3724–3831

```
3726 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildCompressedLayers)
3728 Объявляет — FTileRasterizationContext RasterContext;
3729 Вызывает CompressedLayers.Reset()
3731 Если (!CreateHeightField(BuildContext))
3733   Возвращает false
3736 Вызывает ComputeRasterizationMasks(BuildContext, RasterContext)
3738 Вызывает RasterizeTriangles(BuildContext, RasterContext)
3739 Если (!SolidHF || SolidHF->pools == 0)
3741   Вызывает BuildContext.log(RC_LOG_WARNING, "GenerateCompressedLayers: empty tile - aborting")
3742   Возвращает true
3745 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
3746   Если (IsTileDebugActive())
3748     Если (TileDebugSettings.bHeightfieldFromRasterization)
3750       Вызывает UE::NavMesh::Private::DrawHeightfield(TileDebugSettings.HeightFieldRenderMode, &BuildContext.InternalDebugData, *SolidHF)
3752     Если (TileDebugSettings.bHeightfieldBounds)
3754       Вызывает duDebugDrawHeightfieldBounds(&BuildContext.InternalDebugData, *SolidHF)
3760 Если (TileConfig.bPerformVoxelFiltering && !bFullyEncapsulatedByInclusionBounds)
3762   Вызывает ApplyVoxelFilter(SolidHF, TileConfig.walkableRadius)
3765 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
3766   Если (IsTileDebugActive() && TileDebugSettings.bHeightfieldPostInclusionBoundsFiltering)
3768     Вызывает UE::NavMesh::Private::DrawHeightfield(TileDebugSettings.HeightFieldRenderMode, &BuildContext.InternalDebugData, *SolidHF)
3772 Вызывает GenerateRecastFilter(BuildContext)
3774 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
3775   Если (IsTileDebugActive() && TileDebugSettings.bHeightfieldPostHeightFiltering)
3777     Вызывает UE::NavMesh::Private::DrawHeightfield(TileDebugSettings.HeightFieldRenderMode, &BuildContext.InternalDebugData, *SolidHF)
3781 Если (!BuildCompactHeightField(BuildContext))
3783   Возвращает false
3786 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
3787   Если (IsTileDebugActive() && TileDebugSettings.bCompactHeightfield)
3789     Вызывает duDebugDrawCompactHeightfieldSolid(&BuildContext.InternalDebugData, *CompactHF)
3793 Если (!RecastErodeWalkable(BuildContext))
3795   Возвращает false
3798 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
3799   Если (IsTileDebugActive() && TileDebugSettings.bCompactHeightfieldEroded)
3801     Вызывает duDebugDrawCompactHeightfieldSolid(&BuildContext.InternalDebugData, *CompactHF)
3805 Если (!RecastBuildLayers(BuildContext, RasterContext))
3807   Возвращает false
3810 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
3811   Если (IsTileDebugActive())
3813     Если (TileDebugSettings.bHeightFieldLayers)
3815       Вызывает duDebugDrawHeightfieldLayers(&BuildContext.InternalDebugData, *RasterContext.LayerSet)
3818     Если (TileDebugSettings.bCompactHeightfieldRegions)
3820       Вызывает duDebugDrawCompactHeightfieldRegions(&BuildContext.InternalDebugData, *CompactHF)
3823     Если (TileDebugSettings.bCompactHeightfieldDistances)
3825       Вызывает duDebugDrawCompactHeightfieldDistance(&BuildContext.InternalDebugData, *CompactHF)
3830 Возвращает RecastBuildTileCache(BuildContext, RasterContext)
```

<a id="sym-1482247"></a>

## FTileGenerationContext::FTileGenerationContext

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3835 · function

```
FTileGenerationContext::FTileGenerationContext(dtTileCacheAlloc * MyAllocator)
```

AST · строки 3835–3835

```
3835 Инициализирует — : Allocator(MyAllocator)
3835 Пустое тело функции.
```

<a id="sym-1482248"></a>

## FTileGenerationContext::~FTileGenerationContext

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3837 · function

```
FTileGenerationContext::~FTileGenerationContext()
```

Передаёт управление ResetIntermediateData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3837–3840

```
3839 Вызывает ResetIntermediateData()
```

<a id="sym-1482249"></a>

## FTileGenerationContext::ResetIntermediateData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3842 · function

```
void FTileGenerationContext::ResetIntermediateData()
```

AST · строки 3842–3862

```
3844 Если (Allocator)
3846   Вызывает dtFreeTileCacheLayer(Allocator, Layer)
3847   Записывает в Layer значение nullptr
3848   Вызывает dtFreeTileCacheDistanceField(Allocator, DistanceField)
3849   Записывает в DistanceField значение nullptr
3850   Вызывает dtFreeTileCacheContourSet(Allocator, ContourSet)
3851   Записывает в ContourSet значение nullptr
3852   Ветка препроцессора — #if WITH_NAVMESH_CLUSTER_LINKS
3853     Вызывает dtFreeTileCacheClusterSet(Allocator, ClusterSet)
3854     Записывает в ClusterSet значение nullptr
3856   Вызывает dtFreeTileCachePolyMesh(Allocator, PolyMesh)
3857   Записывает в PolyMesh значение nullptr
3858   Вызывает dtFreeTileCachePolyMeshDetail(Allocator, DetailMesh)
3859   Записывает в DetailMesh значение nullptr
```

<a id="sym-1482250"></a>

## AddGeneratedLinks

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3876 · function

```
void AddGeneratedLinks(TInlineGeneratedNavLinkArray & OutGeneratedLinks,const dtLinkBuilderConfig & linkBuilderConfig,const dtNavLinkBuilder & linkBuilder,const dtReal * TileBoundsMin,const dtReal * TileBoundsMax)
```

AST · строки 3876–4017

```
3884 Объявляет — auto IsInsideTileXZ = [&TileBoundsMin, &TileBoundsMax](const dtReal* pos) -> bool { return pos[0] >= TileBoundsMin[0] && pos[0] <= TileBoundsMax[0] && pos[2] >= TileBoundsMin[2] && pos[2] <= TileBoundsMax[2]; };
3890 Объявляет — auto AddLinkSharedLambda = [&OutGeneratedLinks](const dtNavLinkBuilderJumpConfig& config) -> FGeneratedNavigationLink& { FGeneratedNavigationLink& NewLink = OutGeneratedLinks.Emplace_GetRef(); NewLink.bIsGenerated = true; NewLink.NavLinkId = FNavLinkId(config.linkUserId); return NewLink; };
3899 Объявляет — auto AddBidirectionalLinkLambda = [&IsInsideTileXZ , &AddLinkSharedLambda](const dtNavLinkBuilderJumpConfig& config, const dtReal* posA, const dtReal* posB) { const FVector UnrealPosA = Recast2UnrealPoint(posA); const FVector UnrealPosB = Recast2UnrealPoint(posB); // Check if the endpoints are in the current tile and, if posA isn't inside this one, flip the direction. // Always keep the direction from owner position to far position. const bool bAInside = IsInsideTileXZ(posA); const bool bBInside = IsInsideTileXZ(posB); const bool bSwapForOwnership = !bAInside && bBInside; const FVector OwnerPos = bSwapForOwnership ? UnrealPosB : UnrealPosA; const FVector FarPos = bSwapForOwnership ? UnrealPosA : UnrealPosB; FGeneratedNavigationLink& NewLink = AddLinkSharedLambda(config); NewLink.generatedLinkArea = config.downDirArea; NewLink.generatedLinkPolyFlag = config.downDirPolyFlag; NewLink.Left = OwnerPos; NewLink.Right = FarPos; };
3922 Объявляет — auto AddDirectionalLinksLambda = [&IsInsideTileXZ, &AddLinkSharedLambda](const dtNavLinkBuilderJumpConfig& config, const dtReal* posA, const dtReal* posB) { const FVector UnrealPosA = Recast2UnrealPoint(posA); const FVector UnrealPosB = Recast2UnrealPoint(posB); const bool bAInside = IsInsideTileXZ(posA); const bool bBInside = IsInsideTileXZ(posB); // If posA is not inside the tile but posB is, swap directions for ownership. const bool bSwap = !bAInside && bBInside; const bool bABDown = UnrealPosA.Z > UnrealPosB.Z; // If directions are swapped but posA is above posB, reverse the directionality of the links. This is to preserve the downDirArea going down, and the upDirArea going up. const bool bDownIsRightToLeft = (bSwap == bABDown); const FVector OwnerPos = bSwap ? UnrealPosB : UnrealPosA; const FVector FarPos = bSwap ? UnrealPosA : UnrealPosB; // Both directions of the links share the same Left (owner) and Right (far) positions. // They are distinguished by Direction: the "down" link uses LeftToRight, while the "up" // link uses RightToLeft, which sets DT_OFFMESH_CON_REVERSED to swap traversal semantics. // If ownership was swapped (bSwap), these directions are inverted. if (config.downDirArea != RECAST_NULL_AREA) { FGeneratedNavigationLink& DownLink = AddLinkSharedLambda(config); DownLink.generatedLinkArea = config.downDirArea; DownLink.generatedLinkPolyFlag = config.downDirPolyFlag; DownLink.Left = OwnerPos; DownLink.Right = FarPos; DownLink.Direction = bDownIsRightToLeft ? ENavLinkDirection::RightToLeft : ENavLinkDirection::LeftToRight; } if (config.upDirArea != RECAST_NULL_AREA) { FGeneratedNavigationLink& UpLink = AddLinkSharedLambda(config); UpLink.generatedLinkArea = config.upDirArea; UpLink.generatedLinkPolyFlag = config.upDirPolyFlag; UpLink.Left = OwnerPos; UpLink.Right = FarPos; UpLink.Direction = bDownIsRightToLeft ? ENavLinkDirection::LeftToRight : ENavLinkDirection::RightToLeft; } };
3972 Перебор — for (const dtNavLinkBuilder::JumpLink& link : linkBuilder.m_links)
3974   Если (link.flags == dtNavLinkBuilder::FILTERED)
3975     Переходит к следующей итерации — continue;
3977   Объявляет — const dtNavLinkBuilderJumpConfig& jumpConfig = linkBuilderConfig.jumpConfigs[link.configIndex];
3978   Если (!ensure(jumpConfig.enabled))
3979     Переходит к следующей итерации — continue;
3981   Объявляет — const bool bBidirectionalJumpDownLinks = jumpConfig.downDirArea == jumpConfig.upDirArea;
3982   Объявляет — TFunctionRef<void(const dtNavLinkBuilderJumpConfig&, const dtReal*, const dtReal*)> AddLinkLambda = bBidirectionalJumpDownLinks ? TFunctionRef<void(const dtNavLinkBuilderJumpConfig&, const dtReal*, const dtReal*)>(AddBidirectionalLinkLambda) : TFunctionRef<void(const dtNavLinkBuilderJumpConfig&, const dtReal*, const dtReal*)>(AddDirectionalLinksLambda);
3987   Если (jumpConfig.linkBuilderFlags & DT_NAVLINK_CREATE_CENTER_POINT_LINK)
3990     Объявляет — dtReal midA[3];
3991     Вызывает dtVlerp(midA, &link.spine0[0], &link.spine1[0], 0.5)
3992     Объявляет — dtReal midB[3];
3993     Вызывает dtVlerp(midB, &link.spine0[(link.nspine-1)*3], &link.spine1[(link.nspine-1)*3], 0.5)
3995     Обновляет midA[1] операцией -= с linkBuilderConfig.agentClimb
3996     Обновляет midB[1] операцией -= с linkBuilderConfig.agentClimb
3997     Вызывает AddLinkLambda(jumpConfig, midA, midB)
4000   Если (jumpConfig.linkBuilderFlags & DT_NAVLINK_CREATE_EXTREMITY_LINKS)
4002     Объявляет — dtReal posA[3];
4003     Объявляет — dtReal posB[3];
4004     Вызывает dtVcopy(posA, &link.spine0[0])
4005     Вызывает dtVcopy(posB, &link.spine0[(link.nspine-1)*3])
4006     Обновляет posA[1] операцией -= с linkBuilderConfig.agentClimb
4007     Обновляет posB[1] операцией -= с linkBuilderConfig.agentClimb
4008     Вызывает AddLinkLambda(jumpConfig, posA, posB)
4010     Вызывает dtVcopy(posA, &link.spine1[0])
4011     Вызывает dtVcopy(posB, &link.spine1[(link.nspine-1)*3])
4012     Обновляет posA[1] операцией -= с linkBuilderConfig.agentClimb
4013     Обновляет posB[1] операцией -= с linkBuilderConfig.agentClimb
4014     Вызывает AddLinkLambda(jumpConfig, posA, posB)
```

<a id="sym-1482251"></a>

## AddGeneratedLinks::__anon859edb930602

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3885 · function

```
bool AddGeneratedLinks::__anon859edb930602(const dtReal* pos)
```

Лямбда AST · строки 3885–3888

```
3884 Захват лямбды — [&TileBoundsMin, &TileBoundsMax]
3886 Возвращает pos[0] >= TileBoundsMin[0] && pos[0] <= TileBoundsMax[0] && pos[2] >= TileBoundsMin[2] && pos[2] <= TileBoundsMax[2]
```

<a id="sym-1482252"></a>

## AddGeneratedLinks::__anon859edb930702

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3891 · function

```
FGeneratedNavigationLink & AddGeneratedLinks::__anon859edb930702(const dtNavLinkBuilderJumpConfig& config)
```

Лямбда AST · строки 3891–3896

```
3890 Захват лямбды — [&OutGeneratedLinks]
3892 Объявляет — FGeneratedNavigationLink& NewLink = OutGeneratedLinks.Emplace_GetRef();
3893 Записывает в NewLink.bIsGenerated значение true
3894 Записывает в NewLink.NavLinkId значение FNavLinkId(config.linkUserId)
3895 Возвращает NewLink
```

<a id="sym-1482253"></a>

## AddGeneratedLinks::__anon859edb930802

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3900 · function

```
AddGeneratedLinks::__anon859edb930802(const dtNavLinkBuilderJumpConfig& config, const dtReal* posA, const dtReal* posB)
```

Лямбда AST · строки 3900–3919

```
3899 Захват лямбды — [&IsInsideTileXZ , &AddLinkSharedLambda]
3901 Объявляет — const FVector UnrealPosA = Recast2UnrealPoint(posA);
3902 Объявляет — const FVector UnrealPosB = Recast2UnrealPoint(posB);
3907 Объявляет — const bool bAInside = IsInsideTileXZ(posA);
3908 Объявляет — const bool bBInside = IsInsideTileXZ(posB);
3909 Объявляет — const bool bSwapForOwnership = !bAInside && bBInside;
3911 Объявляет — const FVector OwnerPos = bSwapForOwnership ? UnrealPosB : UnrealPosA;
3912 Объявляет — const FVector FarPos = bSwapForOwnership ? UnrealPosA : UnrealPosB;
3914 Объявляет — FGeneratedNavigationLink& NewLink = AddLinkSharedLambda(config);
3915 Записывает в NewLink.generatedLinkArea значение config.downDirArea
3916 Записывает в NewLink.generatedLinkPolyFlag значение config.downDirPolyFlag
3917 Записывает в NewLink.Left значение OwnerPos
3918 Записывает в NewLink.Right значение FarPos
```

<a id="sym-1482254"></a>

## AddGeneratedLinks::__anon859edb930902

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 3923 · function

```
AddGeneratedLinks::__anon859edb930902(const dtNavLinkBuilderJumpConfig& config, const dtReal* posA, const dtReal* posB)
```

Лямбда AST · строки 3923–3969

```
3922 Захват лямбды — [&IsInsideTileXZ, &AddLinkSharedLambda]
3924 Объявляет — const FVector UnrealPosA = Recast2UnrealPoint(posA);
3925 Объявляет — const FVector UnrealPosB = Recast2UnrealPoint(posB);
3927 Объявляет — const bool bAInside = IsInsideTileXZ(posA);
3928 Объявляет — const bool bBInside = IsInsideTileXZ(posB);
3931 Объявляет — const bool bSwap = !bAInside && bBInside;
3933 Объявляет — const bool bABDown = UnrealPosA.Z > UnrealPosB.Z;
3936 Объявляет — const bool bDownIsRightToLeft = (bSwap == bABDown);
3938 Объявляет — const FVector OwnerPos = bSwap ? UnrealPosB : UnrealPosA;
3939 Объявляет — const FVector FarPos = bSwap ? UnrealPosA : UnrealPosB;
3946 Если (config.downDirArea != RECAST_NULL_AREA)
3948   Объявляет — FGeneratedNavigationLink& DownLink = AddLinkSharedLambda(config);
3949   Записывает в DownLink.generatedLinkArea значение config.downDirArea
3950   Записывает в DownLink.generatedLinkPolyFlag значение config.downDirPolyFlag
3951   Записывает в DownLink.Left значение OwnerPos
3952   Записывает в DownLink.Right значение FarPos
3953   Записывает в DownLink.Direction значение bDownIsRightToLeft ? ENavLinkDirection::RightToLeft : ENavLinkDirection::LeftToRight
3958 Если (config.upDirArea != RECAST_NULL_AREA)
3960   Объявляет — FGeneratedNavigationLink& UpLink = AddLinkSharedLambda(config);
3961   Записывает в UpLink.generatedLinkArea значение config.upDirArea
3962   Записывает в UpLink.generatedLinkPolyFlag значение config.upDirPolyFlag
3963   Записывает в UpLink.Left значение OwnerPos
3964   Записывает в UpLink.Right значение FarPos
3965   Записывает в UpLink.Direction значение bDownIsRightToLeft ? ENavLinkDirection::LeftToRight : ENavLinkDirection::RightToLeft
```

<a id="sym-1482255"></a>

## FRecastTileGenerator::BuildTileCacheLinks

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4019 · function

```
dtStatus FRecastTileGenerator::BuildTileCacheLinks(FNavMeshBuildContext & BuildContext,dtTileCacheAlloc * alloc,const dtTileCacheLayer & layer,const dtTileCacheContourSet & lcset,const float DefaultSnapHeight,TInlineGeneratedNavLinkArray & OutGeneratedLinks) const
```

AST с фрагментами · строки 4019–4142

```
4022 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRecastTileGenerator::BuildTileCacheLinks)
4023 Вызывает BuildContext.log(RC_LOG_PROGRESS, "Building Links:")
4024 Объявляет — const double StartTime = FPlatformTime::Seconds();
4026 Объявляет — duDebugDraw* dd = nullptr;
4027 Объявляет — int32 DebugEdge = -1;
4028 Объявляет — int32 DebugConfig = -1;
4030 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4031   Если (IsTileDebugActive() && (TileDebugSettings.LinkGenerationDebugFlags != 0))
4033     Записывает в DebugEdge значение TileDebugSettings.LinkGenerationSelectedEdge
4034     Записывает в DebugConfig значение TileDebugSettings.LinkGenerationSelectedConfig
4035     Записывает в dd значение &BuildContext.InternalDebugData
4037   Объявляет — const uint16 DebugFlags = TileDebugSettings.LinkGenerationDebugFlags;
4040 Вызывает dtAssert(alloc)
4042 Объявляет — auto LogOnExit = [&]() { const double LinkBuildTime = FPlatformTime::Seconds()-StartTime; #if RECAST_INTERNAL_DEBUG_DATA BuildContext.InternalDebugData.BuildLinkTime += LinkBuildTime; #endif BuildContext.log(RC_LOG_PROGRESS, "   BuildTileCacheLinks time: %0.3fms.", LinkBuildTime*1000 ); };
4051 Если (!SolidHF || !CompactHF)
4053   Вызывает LogOnExit()
4054   Возвращает DT_FAILURE
4057 Объявляет — const dtReal* orig = layer.header->bmin;
4059 Объявляет — dtLinkBuilderConfig linkBuilderConfig;
4061 Записывает в linkBuilderConfig.jumpConfigs значение TileConfig.JumpConfigs
4062 Перебор — for (dtNavLinkBuilderJumpConfig& jumpConfig : linkBuilderConfig.jumpConfigs)
4064   Если (jumpConfig.enabled)
4066     Вызывает jumpConfig.init()
4070 Записывает в linkBuilderConfig.agentRadius значение TileConfig.walkableRadius * TileConfig.cs
4071 Записывает в linkBuilderConfig.agentHeight значение TileConfig.walkableHeight * TileConfig.ch
4072 Записывает в linkBuilderConfig.agentClimb значение TileConfig.walkableClimb * TileConfig.ch
4073 Записывает в linkBuilderConfig.cellSize значение TileConfig.cs
4074 Записывает в linkBuilderConfig.cellHeight значение TileConfig.ch
4076 Объявляет — dtNavLinkBuilder linkBuilder;
4078 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildLinks_FindEdges)
4080 Если (!linkBuilder.findEdges(BuildContext, TileConfig, linkBuilderConfig, lcset, orig, SolidHF, CompactHF))
4082   Вызывает LogOnExit()
4083   Возвращает DT_FAILURE
4086 Вызывает BuildContext.log(RC_LOG_PROGRESS, "   Found %i edges.", linkBuilder.getEdgeCount())
4089 Если (linkBuilder.getEdgeCount() == 0)
4091   Вызывает LogOnExit()
4092   Возвращает DT_SUCCESS
4095 Объявляет — const bool bAllEdges = DebugEdge == -1;
4096 Объявляет — const bool bAllConfigs = DebugConfig == -1;
4098 Если (bAllEdges && bAllConfigs)
4100   Перебор — for (const dtNavLinkBuilderJumpConfig& jumpConfig : linkBuilderConfig.jumpConfigs)
4102     Если (jumpConfig.enabled)
4104       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RecastBuildLinks_JumpConfig)
4105       Вызывает linkBuilder.buildForAllEdges(BuildContext, linkBuilderConfig, jumpConfig)
4109   Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4110     Вызывает duDebugDrawNavLinkBuilder(dd, linkBuilder, DebugFlags, nullptr /*edgeSampler*/)
4112 Иначе
4114   Перебор — for (const dtNavLinkBuilderJumpConfig& jumpConfig : linkBuilderConfig.jumpConfigs)
4116     Если (jumpConfig.enabled && (bAllConfigs || jumpConfig.ConfigIndex == DebugConfig))
4118       Если (bAllEdges)
4120         Вызывает linkBuilder.buildForAllEdges(BuildContext, linkBuilderConfig, jumpConfig)
4121         Вызывает duDebugDrawNavLinkBuilder(dd, linkBuilder, DebugFlags, nullptr /*edgeSampler*/)
4123       Иначе
4125         Объявляет — dtNavLinkBuilder::EdgeSampler sampler;
4126         Вызывает linkBuilder.debugBuildEdge(linkBuilderConfig, DebugEdge, sampler, jumpConfig)
4127         Вызывает duDebugDrawNavLinkBuilder(dd, linkBuilder, DebugFlags, &sampler)
4131   Операция — #endif // RECAST_INTERNAL_DEBUG_DATA
4134 Объявляет — const FBox RcTileBB = Unreal2RecastBox(TileBB);
4135 Объявляет — const FVector RcTileMin(RcTileBB.Min);
4136 Объявляет — const FVector RcTileMax(RcTileBB.Max);
4138 Вызывает AddGeneratedLinks(OutGeneratedLinks, linkBuilderConfig, linkBuilder, &RcTileMin.X, &RcTileMax.X)
4140 Вызывает LogOnExit()
4141 Возвращает DT_SUCCESS
```

<a id="sym-1482256"></a>

## FRecastTileGenerator::BuildTileCacheLinks::__anon859edb930a02

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4043 · function

```
FRecastTileGenerator::BuildTileCacheLinks::__anon859edb930a02()
```

Лямбда AST · строки 4043–4049

```
4042 Захват лямбды — [&]
4044 Объявляет — const double LinkBuildTime = FPlatformTime::Seconds()-StartTime;
4045 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4046   Обновляет BuildContext.InternalDebugData.BuildLinkTime операцией += с LinkBuildTime
4048 Вызывает BuildContext.log(RC_LOG_PROGRESS, "   BuildTileCacheLinks time: %0.3fms.", LinkBuildTime*1000 )
```

<a id="sym-1482257"></a>

## FRecastTileGenerator::GenerateNavigationDataLayer

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4144 · function

```
bool FRecastTileGenerator::GenerateNavigationDataLayer(FNavMeshBuildContext & BuildContext,FTileCacheCompressor & TileCompressor,FTileCacheAllocator & GenNavAllocator,FTileGenerationContext & GenerationContext,const dtLinkBuilderData & InLinkBuilderData,int32 LayerIdx)
```

AST с фрагментами · строки 4144–4467

```
4147 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_GenerateNavigationDataLayer)
4149 Объявляет — dtStatus status = DT_SUCCESS;
4151 Объявляет — FNavMeshTileData& CompressedData = CompressedLayers[LayerIdx];
4152 Вызывает GenerationContext.ResetIntermediateData()
4155 Записывает в status значение dtDecompressTileCacheLayer(&GenNavAllocator, &TileCompressor, (const unsigned char*)CompressedData.GetData(), CompressedData.DataSize, &GenerationContext.Layer)
4156 Если (dtStatusFailed(status))
4158   Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationDataLayer: failed to decompress layer.")
4159   Возвращает false
4163 Вызывает MarkDynamicAreas(BuildContext, *GenerationContext.Layer)
4166 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildRegions)
4169 Если (TileConfig.TileCachePartitionType == RC_REGION_MONOTONE)
4171   Записывает в status значение dtBuildTileCacheRegionsMonotone(&GenNavAllocator, TileConfig.minRegionArea, TileConfig.mergeRegionArea, *GenerationContext.Layer)
4173 Иначе
4173   Если (TileConfig.TileCachePartitionType == RC_REGION_WATERSHED)
4175     Записывает в GenerationContext.DistanceField значение dtAllocTileCacheDistanceField(&GenNavAllocator)
4176     Если (GenerationContext.DistanceField == nullptr)
4178       Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationDataLayer: Out of memory 'DistanceField'.")
4179       Возвращает false
4182     Записывает в status значение dtBuildTileCacheDistanceField(&GenNavAllocator, *GenerationContext.Layer, *GenerationContext.DistanceField)
4183     Если (dtStatusFailed(status))
4185       Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationDataLayer: Failed to build distance field.")
4186       Возвращает false
4189     Записывает в status значение dtBuildTileCacheRegions(&GenNavAllocator, TileConfig.minRegionArea, TileConfig.mergeRegionArea, *GenerationContext.Layer, *GenerationContext.DistanceField)
4191   Иначе
4193     Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4194       Если (IsTileDebugActive() && TileDebugSettings.bTileCacheLayerAreas)
4196         Вызывает duDebugDrawTileCacheLayerAreas(&BuildContext.InternalDebugData, *GenerationContext.Layer, TileConfig.cs, TileConfig.ch)
4200     Записывает в status значение dtBuildTileCacheRegionsChunky(&GenNavAllocator, TileConfig.minRegionArea, TileConfig.mergeRegionArea, *GenerationContext.Layer, TileConfig.TileCacheChunkSize)
4203 Если (dtStatusFailed(status))
4205   Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationDataLayer: Failed to build regions.")
4206   Возвращает false
4210 Если (GenerationContext.Layer->regCount <= 0)
4212   Возвращает true
4216 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4217   Если (IsTileDebugActive() && TileDebugSettings.bTileCacheLayerRegions)
4219     Вызывает duDebugDrawTileCacheLayerRegions(&BuildContext.InternalDebugData, *GenerationContext.Layer, TileConfig.cs, TileConfig.ch)
4224 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildContours)
4226 Записывает в GenerationContext.ContourSet значение dtAllocTileCacheContourSet(&GenNavAllocator)
4227 Если (GenerationContext.ContourSet == nullptr)
4229   Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationDataLayer: Out of memory 'ContourSet'.")
4230   Возвращает false
4233 Объявляет — bool bSkipContourSimplification = false;
4234 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4235   Записывает в bSkipContourSimplification значение IsTileDebugActive() && TileDebugSettings.bSkipContourSimplification
4238 Ветка препроцессора — #if WITH_NAVMESH_CLUSTER_LINKS
4239   Записывает в GenerationContext.ClusterSet значение dtAllocTileCacheClusterSet(&GenNavAllocator)
4240   Если (GenerationContext.ClusterSet == nullptr)
4242     Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationDataLayer: Out of memory 'ClusterSet'.")
4243     Возвращает false
4246   Записывает в status значение dtBuildTileCacheContours(&GenNavAllocator, *GenerationContext.Layer, TileConfig.walkableClimb, TileConfig.maxSimplificationError, TileConfig.simplificationElevationRatio, TileConfig.cs, TileConfig.ch,*GenerationContext.ContourSet, *GenerationContext.ClusterSet, bSkipContourSimplification)
4249   Ветка препроцессора — #else
4250     Записывает в status значение dtBuildTileCacheContours(&GenNavAllocator, *GenerationContext.Layer, TileConfig.walkableClimb, TileConfig.maxSimplificationError, TileConfig.simplificationElevationRatio, TileConfig.cs, TileConfig.ch, *GenerationContext.ContourSet, bSkipContourSimplification)
4255 Если (dtStatusFailed(status))
4257   Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationDataLayer: Failed to generate contour set (0x%08X).", status)
4258   Возвращает false
4262 Если (GenerationContext.ContourSet->nconts <= 0)
4264   Возвращает true
4268 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4269   Если (IsTileDebugActive() && TileDebugSettings.bTileCacheContours)
4271     Вызывает duDebugDrawTileCacheContours(&BuildContext.InternalDebugData, *GenerationContext.ContourSet, LayerIdx, GenerationContext.Layer->header->bmin, TileConfig.cs, TileConfig.ch)
4277 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildPolyMesh)
4279 Записывает в GenerationContext.PolyMesh значение dtAllocTileCachePolyMesh(&GenNavAllocator)
4280 Если (GenerationContext.PolyMesh == nullptr)
4282   Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationData: Out of memory 'PolyMesh'.")
4283   Возвращает false
4286 Записывает в status значение dtBuildTileCachePolyMesh(&GenNavAllocator, &BuildContext, *GenerationContext.ContourSet, *GenerationContext.PolyMesh, TileConfig.walkableClimb)
4287 Если (dtStatusFailed(status))
4289   Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationData: Failed to generate poly mesh.")
4290   Возвращает false
4293 Ветка препроцессора — #if WITH_NAVMESH_CLUSTER_LINKS
4294   Записывает в status значение dtBuildTileCacheClusters(&GenNavAllocator, *GenerationContext.ClusterSet, *GenerationContext.PolyMesh)
4295   Если (dtStatusFailed(status))
4297     Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationData: Failed to update cluster set.")
4298     Возвращает false
4303 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4304   Если (IsTileDebugActive() && TileDebugSettings.bTileCachePolyMesh)
4306     Вызывает duDebugDrawTileCachePolyMesh(&BuildContext.InternalDebugData, *GenerationContext.PolyMesh, GenerationContext.Layer->header->bmin, TileConfig.cs, TileConfig.ch)
4311 Если (TileConfig.bGenerateDetailedMesh)
4313   Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildPolyDetail)
4316   Записывает в GenerationContext.DetailMesh значение dtAllocTileCachePolyMeshDetail(&GenNavAllocator)
4317   Если (GenerationContext.DetailMesh == nullptr)
4319     Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationData: Out of memory 'DetailMesh'.")
4320     Возвращает false
4324   Записывает в status значение dtBuildTileCachePolyMeshDetail(&GenNavAllocator, TileConfig.cs, TileConfig.ch, TileConfig.detailSampleDist, TileConfig.detailSampleMaxError, *GenerationContext.Layer, *GenerationContext.PolyMesh, *GenerationContext.DetailMesh)
4326   Если (dtStatusFailed(status))
4328     Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationData: Failed to generate poly detail mesh.")
4329     Возвращает false
4332   Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4333     Если (IsTileDebugActive() && TileDebugSettings.bTileCacheDetailMesh)
4335       Вызывает duDebugDrawTileCacheDetailMesh(&BuildContext.InternalDebugData, *GenerationContext.DetailMesh)
4340 Объявляет — const float DefaultSnapHeight = static_cast<float>(TileConfig.walkableClimb) * static_cast<float>(TileConfig.ch);
4343 Объявляет — TInlineGeneratedNavLinkArray GeneratedLinks;
4344 Если (InLinkBuilderData.generatingLinks)
4346   Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildLinks)
4348   Если (SolidHF && CompactHF)
4350     Записывает в status значение BuildTileCacheLinks(BuildContext, &GenNavAllocator, *GenerationContext.Layer, *GenerationContext.ContourSet, DefaultSnapHeight, GeneratedLinks)
4352     Если (dtStatusFailed(status))
4354       Вызывает BuildContext.log(RC_LOG_ERROR, "GenerateNavigationDataLayer: Failed to generate links (0x%08X).", status)
4355       Возвращает false
4360 Объявляет — unsigned char* NavData = nullptr;
4361 Объявляет — int32 NavDataSize = 0;
4363 Если (TileConfig.maxVertsPerPoly <= DT_VERTS_PER_POLYGON && GenerationContext.PolyMesh->npolys > 0 && GenerationContext.PolyMesh->nverts > 0)
4366   Вызывает ensureMsgf(GenerationContext.PolyMesh->npolys <= TileConfig.MaxPolysPerTile, TEXT("Polys per Tile limit exceeded!"))
4367   Если (GenerationContext.PolyMesh->nverts >= 0xffff)
4370     Вызывает BuildContext.log(RC_LOG_ERROR, "Too many vertices per tile %d (max: %d).", GenerationContext.PolyMesh->nverts, 0xffff)
4371     Возвращает false
4375   Объявляет — FOffMeshData OffMeshData;
4376   Если (!OffmeshLinks.IsEmpty() || !GeneratedLinks.IsEmpty())
4378     Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastGatherOffMeshData)
4380     Вызывает OffMeshData.Reserve(OffmeshLinks.Num() + GeneratedLinks.Num())
4381     Записывает в OffMeshData.AreaClassToIdMap значение &AdditionalCachedData.AreaClassToIdMap
4382     Записывает в OffMeshData.FlagsPerArea значение AdditionalCachedData.FlagsPerOffMeshLinkArea
4383     Объявляет — const FSimpleLinkNavModifier* LinkModifier = OffmeshLinks.GetData();
4385     Цикл — for (int32 LinkModifierIndex = 0; LinkModifierIndex < OffmeshLinks.Num(); ++LinkModifierIndex, ++LinkModifier)
4387       Вызывает OffMeshData.AddLinks(LinkModifier->Links, LinkModifier->LocalToWorld, TileConfig.AgentIndex, DefaultSnapHeight)
4388       Ветка препроцессора — #if WITH_NAVMESH_SEGMENT_LINKS
4389         Вызывает OffMeshData.AddSegmentLinks(LinkModifier->SegmentLinks, LinkModifier->LocalToWorld, TileConfig.AgentIndex, DefaultSnapHeight)
4393     Вызывает OffMeshData.AddLinks(GeneratedLinks, FTransform::Identity, TileConfig.AgentIndex, DefaultSnapHeight)
4398   Цикл — for (int32 i = 0; i < GenerationContext.PolyMesh->npolys; i++)
4400     Записывает в GenerationContext.PolyMesh->flags[i] значение AdditionalCachedData.FlagsPerArea[GenerationContext.PolyMesh->areas[i]]
4403   Объявляет — dtNavMeshCreateParams Params;
4404   Вызывает memset(&Params, 0, sizeof(Params))
4405   Записывает в Params.verts значение GenerationContext.PolyMesh->verts
4406   Записывает в Params.vertCount значение GenerationContext.PolyMesh->nverts
4407   Записывает в Params.polys значение GenerationContext.PolyMesh->polys
4408   Записывает в Params.polyAreas значение GenerationContext.PolyMesh->areas
4409   Записывает в Params.polyFlags значение GenerationContext.PolyMesh->flags
4410   Записывает в Params.polyCount значение GenerationContext.PolyMesh->npolys
4411   Записывает в Params.nvp значение GenerationContext.PolyMesh->nvp
4412   Если (TileConfig.bGenerateDetailedMesh)
4414     Записывает в Params.detailMeshes значение GenerationContext.DetailMesh->meshes
4415     Записывает в Params.detailVerts значение GenerationContext.DetailMesh->verts
4416     Записывает в Params.detailVertsCount значение GenerationContext.DetailMesh->nverts
4417     Записывает в Params.detailTris значение GenerationContext.DetailMesh->tris
4418     Записывает в Params.detailTriCount значение GenerationContext.DetailMesh->ntris
4420   Записывает в Params.offMeshCons значение OffMeshData.LinkParams.GetData()
4421   Записывает в Params.offMeshConCount значение OffMeshData.LinkParams.Num()
4422   Записывает в Params.walkableHeight значение TileConfig.AgentHeight
4423   Записывает в Params.walkableRadius значение TileConfig.AgentRadius
4424   Записывает в Params.walkableClimb значение TileConfig.AgentMaxClimb
4425   Записывает в Params.tileX значение TileX
4426   Записывает в Params.tileY значение TileY
4427   Записывает в Params.tileLayer значение LayerIdx
4428   Вызывает rcVcopy(Params.bmin, GenerationContext.Layer->header->bmin)
4429   Вызывает rcVcopy(Params.bmax, GenerationContext.Layer->header->bmax)
4430   Записывает в Params.cs значение TileConfig.cs
4431   Записывает в Params.ch значение TileConfig.ch
4432   Записывает в Params.tileResolutionLevel значение (unsigned char)TileConfig.TileResolution
4436   Объявляет — constexpr int32 PolyCountThreshold = 16;
4437   Объявляет — const bool bShouldBuildBvTree = TileConfig.bGenerateBVTree && (Params.polyCount > PolyCountThreshold);
4438   Записывает в Params.buildBvTree значение bShouldBuildBvTree
4440   Записывает в Params.bMinimizeLinkPoolSize значение TileConfig.bMinimizeLinkPoolSize
4442   Ветка препроцессора — #if WITH_NAVMESH_CLUSTER_LINKS
4443     Записывает в Params.clusterCount значение IntCastChecked<unsigned short>(GenerationContext.ClusterSet->nclusters)
4444     Записывает в Params.polyClusters значение GenerationContext.ClusterSet->polyMap
4448   Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastCreateNavMeshData)
4450   Если (!dtCreateNavMeshData(&Params, &NavData, &NavDataSize))
4452     Вызывает BuildContext.log(RC_LOG_ERROR, "Could not build Detour navmesh.")
4453     Возвращает false
4458 Вызывает GenerationContext.NavigationData.Add(FNavMeshTileData(NavData, NavDataSize, LayerIdx, CompressedData.LayerBBox))
4460 Объявляет — const float ModkB = 1.0f / 1024.0f;
4461 Вызывает BuildContext.log(RC_LOG_PROGRESS, ">> Layer[%d] = Verts(%d) Polys(%d) Memory(%.2fkB) Cache(%.2fkB)", LayerIdx, GenerationContext.PolyMesh->nverts, GenerationContext.PolyMesh->npolys, static_cast<float>(GenerationContext.NavigationData.Last().DataSize) * ModkB, static_cast<float>(CompressedLayers[LayerIdx].DataSize) * ModkB)
4466 Возвращает true
```

<a id="sym-1482258"></a>

## FRecastTileGenerator::GenerateNavigationDataTimeSliced

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4469 · function

```
ETimeSliceWorkResult FRecastTileGenerator::GenerateNavigationDataTimeSliced(FNavMeshBuildContext & BuildContext,const dtLinkBuilderData & InLinkBuilderData)
```

AST · строки 4469–4545

```
4471 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildNavigation)
4473 Вызывает check(TimeSliceManager)
4474 Объявляет — ETimeSliceWorkResult WorkResult = ETimeSliceWorkResult::Succeeded;
4476 Выбор ветви — switch (GenerateNavDataTimeSlicedState)
4478   Ветка EGenerateNavDataTimeSlicedState::Invalid
4480     Вызывает ensureMsgf(false, TEXT("Invalid EGenerateNavDataTimeSlicedState, has this function been called when its already finished processing?"))
4481     Возвращает ETimeSliceWorkResult::Failed
4484   Ветка EGenerateNavDataTimeSlicedState::Init
4486     Записывает в GenNavDataTimeSlicedAllocator значение MakeUnique<FTileCacheAllocator>()
4487     Записывает в GenNavDataTimeSlicedGenerationContext значение MakeUnique<FTileGenerationContext>(GenNavDataTimeSlicedAllocator.Get())
4488     Вызывает GenNavDataTimeSlicedGenerationContext->NavigationData.Reserve(CompressedLayers.Num())
4489     Записывает в GenerateNavDataTimeSlicedState значение EGenerateNavDataTimeSlicedState::GenerateLayers
4491   Ветка EGenerateNavDataTimeSlicedState::GenerateLayers
4493     Цикл — for (; GenNavDataLayerTimeSlicedIdx < CompressedLayers.Num() && GenNavDataLayerTimeSlicedIdx < DirtyLayers.Num(); GenNavDataLayerTimeSlicedIdx++)
4495       Если (DirtyLayers[GenNavDataLayerTimeSlicedIdx] == false || !CompressedLayers[GenNavDataLayerTimeSlicedIdx].IsValid())
4498         Переходит к следующей итерации — continue;
4501       Если (TimeSliceManager->GetTimeSlicer().IsTimeSliceFinishedCached())
4503         Записывает в WorkResult значение ETimeSliceWorkResult::CallAgainNextTimeSlice
4504         Выходит из ближайшего цикла или switch — break;
4507       Объявляет — FTileCacheCompressor TileCompressor;
4508       Объявляет — const bool bGenDataLayerSuccess = GenerateNavigationDataLayer(BuildContext, TileCompressor, *GenNavDataTimeSlicedAllocator, *GenNavDataTimeSlicedGenerationContext, InLinkBuilderData, GenNavDataLayerTimeSlicedIdx);
4511       Вызывает MARK_TIMESLICE_SECTION_DEBUG(TimeSliceManager->GetTimeSlicer(), GenerateLayers)
4514       Вызывает TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished()
4516       Если (!bGenDataLayerSuccess)
4518         Записывает в WorkResult значение ETimeSliceWorkResult::Failed
4519         Выходит из ближайшего цикла или switch — break;
4523     Если (WorkResult != ETimeSliceWorkResult::CallAgainNextTimeSlice)
4525       Записывает в GenNavDataLayerTimeSlicedIdx значение 0
4526       Записывает в GenerateNavDataTimeSlicedState значение EGenerateNavDataTimeSlicedState::Invalid
4528       Если (WorkResult == ETimeSliceWorkResult::Succeeded)
4530         Записывает в NavigationData значение MoveTemp(GenNavDataTimeSlicedGenerationContext->NavigationData)
4532       Вызывает GenNavDataTimeSlicedGenerationContext->ResetIntermediateData()
4535     Выходит из ближайшего цикла или switch — break;
4537   Ветка default
4539     Вызывает ensureMsgf(false, TEXT("unhandled EGenerateNavDataTimeSlicedState"))
4540     Возвращает ETimeSliceWorkResult::Failed
4544 Возвращает WorkResult
```

<a id="sym-1482259"></a>

## FRecastTileGenerator::GenerateNavigationData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4547 · function

```
bool FRecastTileGenerator::GenerateNavigationData(FNavMeshBuildContext & BuildContext,const dtLinkBuilderData & InLinkBuilderData)
```

AST · строки 4547–4583

```
4549 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastBuildNavigation)
4551 Объявляет — FTileCacheAllocator GenNavAllocator;
4552 Объявляет — FTileGenerationContext GenerationContext(&GenNavAllocator);
4553 Вызывает GenerationContext.NavigationData.Reserve(CompressedLayers.Num())
4554 Объявляет — FTileCacheCompressor TileCompressor;
4555 Объявляет — bool bGenDataLayerSuccess = true;
4557 Цикл — for (int32 LayerIdx = 0; LayerIdx < CompressedLayers.Num() && LayerIdx < DirtyLayers.Num(); LayerIdx++)
4559   Если (DirtyLayers[LayerIdx] == false || !CompressedLayers[LayerIdx].IsValid())
4562     Переходит к следующей итерации — continue;
4565   Записывает в bGenDataLayerSuccess значение GenerateNavigationDataLayer(BuildContext, TileCompressor, GenNavAllocator, GenerationContext, InLinkBuilderData, LayerIdx)
4566   Если (!bGenDataLayerSuccess)
4568     Выходит из ближайшего цикла или switch — break;
4572 Если (bGenDataLayerSuccess)
4574   Записывает в NavigationData значение MoveTemp(GenerationContext.NavigationData)
4578 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FRecastTileGenerator_GenerateNavigationData_Free)
4579 Вызывает GenerationContext.ResetIntermediateData()
4582 Возвращает bGenDataLayerSuccess
```

<a id="sym-1482260"></a>

## FRecastTileGenerator::ComputeRasterizationMasks

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4585 · function

```
void FRecastTileGenerator::ComputeRasterizationMasks(FNavMeshBuildContext & BuildContext,FTileRasterizationContext & RasterContext)
```

AST · строки 4585–4615

```
4587 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastComputeRasterizationMasks)
4589 Вызывает UE_LOGF(LogNavigationDataBuild, VeryVerbose, "      %ls", ANSI_TO_TCHAR(__FUNCTION__))
4591 Перебор — for (const FRecastAreaNavModifierElement& ModifierElement : Modifiers)
4593   Если (ModifierElement.bMaskFillCollisionUnderneathForNavmesh)
4595     Если (SolidHF == nullptr)
4597       Завершает вызов без значения
4600     Объявляет — const int32 Mask = ~RC_PROJECT_TO_BOTTOM;
4601     Перебор — for (const FAreaNavModifier& ModifierArea : ModifierElement.Areas)
4603       Перебор — for (const FTransform& LocalToWorld : ModifierElement.PerInstanceTransform)
4605         Вызывает MarkRasterizationMask(&BuildContext, SolidHF, ModifierArea, LocalToWorld, Mask, RasterContext.RasterizationMasks)
4608       Если (ModifierElement.PerInstanceTransform.Num() == 0)
4610         Вызывает MarkRasterizationMask(&BuildContext, SolidHF, ModifierArea, FTransform::Identity, Mask, RasterContext.RasterizationMasks)
```

<a id="sym-1482261"></a>

## FRecastTileGenerator::MarkDynamicAreas

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4617 · function

```
void FRecastTileGenerator::MarkDynamicAreas(FNavMeshBuildContext & BuildContext,dtTileCacheLayer & Layer)
```

AST · строки 4617–4705

```
4619 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastMarkAreas)
4621 Если (Modifiers.Num())
4623   Если (AdditionalCachedData.bUseSortFunction && Modifiers.Num() > 1)
4625     Объявляет — FGCScopeGuard GCScopeGuard;
4626     Если (const ARecastNavMesh* ActorOwner = AdditionalCachedData.ActorOwner.Get())
4628       Вызывает ActorOwner->SortAreasForGenerator(Modifiers)
4633   Если (TileConfig.bMarkLowHeightAreas)
4635     Объявляет — const int32 LowAreaId = RECAST_LOW_AREA;
4636     Цикл — for (int32 ModIdx = 0; ModIdx < Modifiers.Num(); ModIdx++)
4638       Объявляет — FRecastAreaNavModifierElement& Element = Modifiers[ModIdx];
4639       Цикл — for (int32 AreaIdx = Element.Areas.Num() - 1; AreaIdx >= 0; AreaIdx--)
4641         Объявляет — const FAreaNavModifier& AreaMod = Element.Areas[AreaIdx];
4642         Если (AreaMod.GetApplyMode() == ENavigationAreaMode::ApplyInLowPass || AreaMod.GetApplyMode() == ENavigationAreaMode::ReplaceInLowPass)
4645           Объявляет — const int32* AreaIDPtr = AdditionalCachedData.AreaClassToIdMap.Find(AreaMod.GetAreaClass());
4647           Объявляет — const int32* ReplaceAreaIDPtr = (AreaMod.GetApplyMode() == ENavigationAreaMode::ReplaceInLowPass) ? &LowAreaId : nullptr;
4649           Если (AreaIDPtr != nullptr)
4651             Перебор — for (const FTransform& LocalToWorld : Element.PerInstanceTransform)
4653               Вызывает MarkDynamicArea(BuildContext, AreaMod, LocalToWorld, Layer, *AreaIDPtr, ReplaceAreaIDPtr)
4656             Если (Element.PerInstanceTransform.Num() == 0)
4658               Вызывает MarkDynamicArea(BuildContext, AreaMod, FTransform::Identity, Layer, *AreaIDPtr, ReplaceAreaIDPtr)
4666     Вызывает dtReplaceArea(Layer, RECAST_NULL_AREA, RECAST_LOW_AREA)
4670   Перебор — for (const FRecastAreaNavModifierElement& Element : Modifiers)
4672     Перебор — for (const FAreaNavModifier& Area : Element.Areas)
4674       Если (Area.GetApplyMode() == ENavigationAreaMode::ApplyInLowPass || Area.GetApplyMode() == ENavigationAreaMode::ReplaceInLowPass)
4676         Переходит к следующей итерации — continue;
4679       Объявляет — const int32* AreaIDPtr = AdditionalCachedData.AreaClassToIdMap.Find(Area.GetAreaClass());
4680       Объявляет — const int32* ReplaceIDPtr = (Area.GetApplyMode() == ENavigationAreaMode::Replace) && Area.GetAreaClassToReplace() ? AdditionalCachedData.AreaClassToIdMap.Find(Area.GetAreaClassToReplace()) : nullptr;
4683       Если (AreaIDPtr)
4685         Перебор — for (const FTransform& LocalToWorld : Element.PerInstanceTransform)
4687           Вызывает MarkDynamicArea(BuildContext, Area, LocalToWorld, Layer, *AreaIDPtr, ReplaceIDPtr)
4690         Если (Element.PerInstanceTransform.Num() == 0)
4692           Вызывает MarkDynamicArea(BuildContext, Area, FTransform::Identity, Layer, *AreaIDPtr, ReplaceIDPtr)
4698 Иначе
4700   Если (TileConfig.bMarkLowHeightAreas)
4702     Вызывает dtReplaceArea(Layer, RECAST_NULL_AREA, RECAST_LOW_AREA)
```

<a id="sym-1482262"></a>

## FRecastTileGenerator::MarkDynamicArea

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4707 · function

```
void FRecastTileGenerator::MarkDynamicArea(FNavMeshBuildContext & BuildContext,const FAreaNavModifier & Modifier,const FTransform & LocalToWorld,dtTileCacheLayer & Layer)
```

AST · строки 4707–4715

```
4709 Объявляет — const int32* AreaIDPtr = AdditionalCachedData.AreaClassToIdMap.Find(Modifier.GetAreaClass());
4710 Объявляет — const int32* ReplaceIDPtr = Modifier.GetAreaClassToReplace() ? AdditionalCachedData.AreaClassToIdMap.Find(Modifier.GetAreaClassToReplace()) : nullptr;
4711 Если (AreaIDPtr)
4713   Вызывает MarkDynamicArea(BuildContext, Modifier, LocalToWorld, Layer, *AreaIDPtr, ReplaceIDPtr)
```

<a id="sym-1482263"></a>

## MarkBoxMask

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4717 · function

```
void MarkBoxMask(const FVector::FReal * pos,const FVector::FReal * extent,const int mask,rcHeightfield & hf,int * rasterizationMasks)
```

AST · строки 4717–4750

```
4719 Объявляет — FVector::FReal* orig = hf.bmin;
4720 Объявляет — FVector::FReal bmin[3], bmax[3];
4721 Вызывает rcVsub(bmin, pos, extent)
4722 Вызывает rcVadd(bmax, pos, extent)
4724 Объявляет — const int w = hf.width;
4725 Объявляет — const int h = hf.height;
4726 Объявляет — const FVector::FReal ics = 1.0f/hf.cs;
4728 Объявляет — int minx = (int)FMath::Floor((bmin[0]-orig[0])*ics);
4729 Объявляет — int minz = (int)FMath::Floor((bmin[2]-orig[2])*ics);
4730 Объявляет — int maxx = (int)FMath::Floor((bmax[0]-orig[0])*ics);
4731 Объявляет — int maxz = (int)FMath::Floor((bmax[2]-orig[2])*ics);
4733 Если (maxx < 0)
4733   Завершает вызов без значения
4734 Если (minx >= w)
4734   Завершает вызов без значения
4735 Если (maxz < 0)
4735   Завершает вызов без значения
4736 Если (minz >= h)
4736   Завершает вызов без значения
4738 Если (minx < 0)
4738   Записывает в minx значение 0
4739 Если (maxx >= w)
4739   Записывает в maxx значение w-1
4740 Если (minz < 0)
4740   Записывает в minz значение 0
4741 Если (maxz >= h)
4741   Записывает в maxz значение h-1
4743 Цикл — for (int z = minz; z <= maxz; ++z)
4745   Цикл — for (int x = minx; x <= maxx; ++x)
4747     Обновляет rasterizationMasks[x+z*w] операцией &= с mask
```

<a id="sym-1482264"></a>

## PointInPoly

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4752 · function

```
int PointInPoly(const FVector::FReal * verts,int nv,const FVector::FReal * p)
```

AST · строки 4752–4764

```
4754 Объявляет — int i, j, c = 0;
4755 Цикл — for (i = 0, j = nv-1; i < nv; j = i++)
4757   Объявляет — const FVector::FReal* vi = &verts[i*3];
4758   Объявляет — const FVector::FReal* vj = &verts[j*3];
4759   Если (((vi[2] > p[2]) != (vj[2] > p[2])) && (p[0] < (vj[0]-vi[0]) * (p[2]-vi[2]) / (vj[2]-vi[2]) + vi[0]))
4761     Записывает в c значение !c
4763 Возвращает c
```

<a id="sym-1482265"></a>

## MarkConvexMask

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4767 · function

```
void MarkConvexMask(const int mask,const FVector::FReal * verts,const int nv,rcHeightfield & hf,int * rasterizationMasks)
```

AST · строки 4767–4812

```
4769 Объявляет — FVector::FReal* orig = hf.bmin;
4770 Объявляет — FVector::FReal bmin[3], bmax[3];
4771 Вызывает rcVcopy(bmin, verts)
4772 Вызывает rcVcopy(bmax, verts)
4773 Цикл — for (int i = 1; i < nv; ++i)
4775   Вызывает rcVmin(bmin, &verts[i*3])
4776   Вызывает rcVmax(bmax, &verts[i*3])
4779 Объявляет — const int w = hf.width;
4780 Объявляет — const int h = hf.height;
4781 Объявляет — const FVector::FReal ics = 1.0f/hf.cs;
4783 Объявляет — int minx = (int)((bmin[0]-orig[0])*ics);
4784 Объявляет — int minz = (int)((bmin[2]-orig[2])*ics);
4785 Объявляет — int maxx = (int)((bmax[0]-orig[0])*ics);
4786 Объявляет — int maxz = (int)((bmax[2]-orig[2])*ics);
4788 Если (maxx < 0)
4788   Завершает вызов без значения
4789 Если (minx >= w)
4789   Завершает вызов без значения
4790 Если (maxz < 0)
4790   Завершает вызов без значения
4791 Если (minz >= h)
4791   Завершает вызов без значения
4793 Если (minx < 0)
4793   Записывает в minx значение 0
4794 Если (maxx >= w)
4794   Записывает в maxx значение w-1
4795 Если (minz < 0)
4795   Записывает в minz значение 0
4796 Если (maxz >= h)
4796   Записывает в maxz значение h-1
4798 Цикл — for (int z = minz; z <= maxz; ++z)
4800   Цикл — for (int x = minx; x <= maxx; ++x)
4802     Объявляет — FVector::FReal p[3];
4803     Записывает в p[0] значение orig[0] + ((FVector::FReal)x+0.5f)*hf.cs
4804     Записывает в p[1] значение 0.0f
4805     Записывает в p[2] значение orig[2] + ((FVector::FReal)z+0.5f)*hf.cs
4806     Если (PointInPoly(verts, nv, p))
4808       Обновляет rasterizationMasks[x+z*w] операцией &= с mask
```

<a id="sym-1482266"></a>

## FRecastTileGenerator::MarkRasterizationMask

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4814 · function

```
void FRecastTileGenerator::MarkRasterizationMask(rcContext *,rcHeightfield * InSolidHF,const FAreaNavModifier & Modifier,const FTransform & LocalToWorld,const int32 Mask,TInlineMaskArray & OutMaskArray)
```

AST · строки 4814–4876

```
4817 Объявляет — FBox ModifierBounds = Modifier.GetBounds().TransformBy(LocalToWorld);
4818 Если (!ModifierBounds.Intersect(TileBB))
4820   Завершает вызов без значения
4824 Если (OutMaskArray.Num() == 0)
4826   Вызывает InitRasterizationMaskArray(InSolidHF, OutMaskArray)
4829 Выбор ветви — switch (Modifier.GetShapeType())
4831   Ветка ENavigationShapeType::Box
4833     Объявляет — FBoxNavAreaData BoxData;
4834     Вызывает Modifier.GetBox(BoxData)
4835     Объявляет — FBox WorldBox = FBox::BuildAABB(BoxData.Origin, BoxData.Extent).TransformBy(LocalToWorld);
4836     Объявляет — FBox RecastBox = Unreal2RecastBox(WorldBox);
4837     Объявляет — FVector RecastPos;
4838     Объявляет — FVector RecastExtent;
4839     Вызывает RecastBox.GetCenterAndExtents(RecastPos, RecastExtent)
4840     Вызывает check(OutMaskArray.Num() == InSolidHF->width*InSolidHF->height)
4841     Вызывает MarkBoxMask(&(RecastPos.X), &(RecastExtent.X), Mask, *InSolidHF, OutMaskArray.GetData())
4843     Выходит из ближайшего цикла или switch — break;
4845   Ветка ENavigationShapeType::Convex
4847     Объявляет — FConvexNavAreaData ConvexData;
4848     Вызывает Modifier.GetConvex(ConvexData)
4849     Объявляет — TArray<FVector> ConvexVerts;
4850     Объявляет — const FVector::FReal Expand = 0.f;
4852     Объявляет — const TArray<FVector> Points = UE::LWC::ConvertArrayType<FVector>(ConvexData.Points);
4853     Вызывает GrowConvexHull(Expand, Points, ConvexVerts)
4855     Если (ConvexVerts.Num())
4857       Объявляет — TArray<FVector::FReal> ConvexCoords;
4858       Вызывает ConvexCoords.AddZeroed(ConvexVerts.Num() * 3)
4859       Объявляет — FVector::FReal* ItCoord = ConvexCoords.GetData();
4860       Цикл — for (int32 i = 0; i < ConvexVerts.Num(); i++)
4862         Объявляет — const FVector RecastV = Unreal2RecastPoint(ConvexVerts[i]);
4863         Записывает в *ItCoord значение RecastV.X
4863         Операция — ItCoord++
4864         Записывает в *ItCoord значение RecastV.Y
4864         Операция — ItCoord++
4865         Записывает в *ItCoord значение RecastV.Z
4865         Операция — ItCoord++
4868       Вызывает MarkConvexMask(Mask, ConvexCoords.GetData(), ConvexVerts.Num(), *InSolidHF, OutMaskArray.GetData())
4871     Выходит из ближайшего цикла или switch — break;
4873   Ветка default
4874     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1482267"></a>

## FRecastTileGenerator::MarkDynamicArea

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 4878 · function

```
void FRecastTileGenerator::MarkDynamicArea(FNavMeshBuildContext & BuildContext,const FAreaNavModifier & Modifier,const FTransform & LocalToWorld,dtTileCacheLayer & Layer,const int32 AreaID,const int32 * ReplaceIDPtr)
```

AST · строки 4878–5051

```
4880 Объявляет — const float ExpandBy = TileConfig.AgentRadius;
4883 Объявляет — const bool bExpandTop = TileConfig.bUseExtraTopCellWhenMarkingAreas || Modifier.ShouldExpandTopByCellHeight();
4884 Объявляет — const FVector::FReal OffsetZMax = (bExpandTop ? TileConfig.ch : 0.f);
4885 Объявляет — const FVector::FReal OffsetZMin = TileConfig.ch + (Modifier.ShouldIncludeAgentHeight() ? TileConfig.AgentHeight : 0.0f);
4888 Объявляет — const FBox LayerUnrealBounds = Recast2UnrealBox(Layer.header->bmin, Layer.header->bmax);
4889 Объявляет — FBox ModifierBounds = Modifier.GetBounds().TransformBy(LocalToWorld);
4890 Обновляет ModifierBounds.Min операцией -= с FVector(ExpandBy, ExpandBy, OffsetZMin)
4891 Обновляет ModifierBounds.Max операцией += с FVector(ExpandBy, ExpandBy, OffsetZMax)
4893 Если (!LayerUnrealBounds.Intersect(ModifierBounds))
4895   Завершает вызов без значения
4898 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4899   Объявляет — const bool bAddShapesToDebugDraw = IsTileDebugActive() && TileDebugSettings.bDynamicAreas;
4900   Объявляет — const ARecastNavMesh* RecastParentNavmesh = nullptr;
4901   Если (bAddShapesToDebugDraw)
4903     Объявляет — TSharedPtr<FNavDataGenerator, ESPMode::ThreadSafe> ParentGenerator = ParentGeneratorWeakPtr.Pin();
4904     Если (ParentGenerator.IsValid())
4906       Объявляет — TSharedPtr<FRecastNavMeshGenerator> RecastParentGenerator = StaticCastSharedPtr<FRecastNavMeshGenerator>(ParentGenerator);
4907       Если (const FRecastNavMeshGenerator* RecastNavMeshGeneratorPtr = RecastParentGenerator.Get())
4909         Записывает в RecastParentNavmesh значение RecastNavMeshGeneratorPtr->GetOwner()
4915 Объявляет — const FVector::FReal* LayerRecastOrig = Layer.header->bmin;
4916 Выбор ветви — switch (Modifier.GetShapeType())
4918   Ветка ENavigationShapeType::Cylinder
4920     Объявляет — FCylinderNavAreaData CylinderData;
4921     Вызывает Modifier.GetCylinder(CylinderData)
4924     Объявляет — FVector Scale3D = LocalToWorld.GetScale3D().GetAbs();
4926     Записывает в CylinderData.Height значение UE_REAL_TO_FLOAT(CylinderData.Height * Scale3D.Z)
4927     Записывает в CylinderData.Radius значение UE_REAL_TO_FLOAT(CylinderData.Radius * FMath::Max(Scale3D.X, Scale3D.Y))
4928     Записывает в CylinderData.Origin значение LocalToWorld.TransformPosition(CylinderData.Origin)
4930     Объявляет — const float OffsetZMid = UE_REAL_TO_FLOAT((OffsetZMax - OffsetZMin) * 0.5f);
4931     Обновляет CylinderData.Origin.Z операцией += с OffsetZMid
4932     Обновляет CylinderData.Height операцией += с FMath::Abs(OffsetZMid) * 2.f
4933     Обновляет CylinderData.Radius операцией += с ExpandBy
4935     Объявляет — const FVector RecastPos = Unreal2RecastPoint(CylinderData.Origin);
4937     Если (ReplaceIDPtr)
4939       Вызывает dtReplaceCylinderArea(Layer, LayerRecastOrig, TileConfig.cs, TileConfig.ch, &(RecastPos.X), CylinderData.Radius, CylinderData.Height, IntCastChecked<unsigned char>(AreaID), IntCastChecked<unsigned char>(*ReplaceIDPtr))
4942     Иначе
4944       Вызывает dtMarkCylinderArea(Layer, LayerRecastOrig, TileConfig.cs, TileConfig.ch, &(RecastPos.X), CylinderData.Radius, CylinderData.Height, IntCastChecked<unsigned char>(AreaID))
4948     Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4949       Если (bAddShapesToDebugDraw)
4951         Объявляет — const FColor AreaColor = RecastParentNavmesh ? RecastParentNavmesh->GetAreaIDColor(IntCastChecked<unsigned char>(AreaID)) : FColor::White;
4952         Вызывает duDrawCylinderArea(&BuildContext.InternalDebugData, &(RecastPos.X), CylinderData.Radius, CylinderData.Height, AreaColor.ToPackedRGBA())
4956     Выходит из ближайшего цикла или switch — break;
4958   Ветка ENavigationShapeType::Box
4960     Объявляет — FBoxNavAreaData BoxData;
4961     Вызывает Modifier.GetBox(BoxData)
4963     Объявляет — FBox WorldBox = FBox::BuildAABB(BoxData.Origin, BoxData.Extent).TransformBy(LocalToWorld);
4964     Записывает в WorldBox значение WorldBox.ExpandBy(FVector(ExpandBy, ExpandBy, 0))
4965     Обновляет WorldBox.Min.Z операцией -= с OffsetZMin
4966     Обновляет WorldBox.Max.Z операцией += с OffsetZMax
4968     Объявляет — const FBox RecastBox = Unreal2RecastBox(WorldBox);
4969     Объявляет — FVector RecastPos, RecastExtent;
4970     Вызывает RecastBox.GetCenterAndExtents(RecastPos, RecastExtent)
4972     Если (ReplaceIDPtr)
4974       Вызывает dtReplaceBoxArea(Layer, LayerRecastOrig, TileConfig.cs, TileConfig.ch, &(RecastPos.X), &(RecastExtent.X), IntCastChecked<unsigned char>(AreaID), IntCastChecked<unsigned char>(*ReplaceIDPtr))
4977     Иначе
4979       Вызывает dtMarkBoxArea(Layer, LayerRecastOrig, TileConfig.cs, TileConfig.ch, &(RecastPos.X), &(RecastExtent.X), IntCastChecked<unsigned char>(AreaID))
4983     Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
4984       Если (bAddShapesToDebugDraw)
4986         Объявляет — const FColor AreaColor = RecastParentNavmesh ? RecastParentNavmesh->GetAreaIDColor(IntCastChecked<unsigned char>(AreaID)) : FColor::White;
4987         Вызывает duDrawBoxArea(&BuildContext.InternalDebugData, &(RecastPos.X), &(RecastExtent.X), AreaColor.ToPackedRGBA())
4991     Выходит из ближайшего цикла или switch — break;
4993   Ветка ENavigationShapeType::Convex
4994   Ветка ENavigationShapeType::InstancedConvex
4996     Объявляет — FConvexNavAreaData ConvexData;
4997     Если (Modifier.GetShapeType() == ENavigationShapeType::InstancedConvex)
4999       Вызывает Modifier.GetPerInstanceConvex(LocalToWorld, ConvexData)
5001     Иначе
5003       Вызывает Modifier.GetConvex(ConvexData)
5006     Объявляет — TArray<FVector> ConvexVerts;
5008     Объявляет — const TArray<FVector> Points = UE::LWC::ConvertArrayType<FVector>(ConvexData.Points);
5009     Вызывает GrowConvexHull(ExpandBy, Points, ConvexVerts)
5010     Обновляет ConvexData.MinZ операцией -= с OffsetZMin
5011     Обновляет ConvexData.MaxZ операцией += с OffsetZMax
5013     Если (ConvexVerts.Num())
5015       Объявляет — TArray<FVector::FReal> ConvexCoords;
5016       Вызывает ConvexCoords.AddZeroed(ConvexVerts.Num() * 3)
5018       Объявляет — FVector::FReal* ItCoord = ConvexCoords.GetData();
5019       Цикл — for (int32 i = 0; i < ConvexVerts.Num(); i++)
5021         Объявляет — const FVector RecastV = Unreal2RecastPoint(ConvexVerts[i]);
5022         Записывает в *ItCoord значение RecastV.X
5022         Операция — ItCoord++
5023         Записывает в *ItCoord значение RecastV.Y
5023         Операция — ItCoord++
5024         Записывает в *ItCoord значение RecastV.Z
5024         Операция — ItCoord++
5027       Если (ReplaceIDPtr)
5029         Вызывает dtReplaceConvexArea(Layer, LayerRecastOrig, TileConfig.cs, TileConfig.ch, ConvexCoords.GetData(), ConvexVerts.Num(), ConvexData.MinZ, ConvexData.MaxZ, IntCastChecked<unsigned char>(AreaID), IntCastChecked<unsigned char>(*ReplaceIDPtr))
5032       Иначе
5034         Вызывает dtMarkConvexArea(Layer, LayerRecastOrig, TileConfig.cs, TileConfig.ch, ConvexCoords.GetData(), ConvexVerts.Num(), ConvexData.MinZ, ConvexData.MaxZ, IntCastChecked<unsigned char>(AreaID))
5038       Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
5039         Если (bAddShapesToDebugDraw)
5041           Объявляет — const FColor AreaColor = RecastParentNavmesh ? RecastParentNavmesh->GetAreaIDColor(IntCastChecked<unsigned char>(AreaID)) : FColor::White;
5042           Вызывает duDrawConvexArea(&BuildContext.InternalDebugData,ConvexCoords.GetData(), ConvexVerts.Num(), ConvexData.MinZ, ConvexData.MaxZ, AreaColor.ToPackedRGBA())
5047     Выходит из ближайшего цикла или switch — break;
5049   Ветка default
5049     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1482268"></a>

## FRecastTileGenerator::GetUsedMemCount

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5053 · function

```
uint32 FRecastTileGenerator::GetUsedMemCount() const
```

AST · строки 5053–5093

```
5055 Объявляет — SIZE_T TotalMemory = 0;
5056 Обновляет TotalMemory операцией += с InclusionBounds.GetAllocatedSize()
5057 Обновляет TotalMemory операцией += с Modifiers.GetAllocatedSize()
5058 Обновляет TotalMemory операцией += с OffmeshLinks.GetAllocatedSize()
5059 Обновляет TotalMemory операцией += с RawGeometry.GetAllocatedSize()
5061 Перебор — for (const FRecastRawGeometryElement& Element : RawGeometry)
5063   Обновляет TotalMemory операцией += с Element.GeomCoords.GetAllocatedSize()
5064   Обновляет TotalMemory операцией += с Element.GeomIndices.GetAllocatedSize()
5065   Обновляет TotalMemory операцией += с Element.PerInstanceTransform.GetAllocatedSize()
5068 Перебор — for (const FRecastAreaNavModifierElement& Element : Modifiers)
5070   Обновляет TotalMemory операцией += с Element.Areas.GetAllocatedSize()
5071   Обновляет TotalMemory операцией += с Element.PerInstanceTransform.GetAllocatedSize()
5074 Объявляет — const FSimpleLinkNavModifier* SimpleLink = OffmeshLinks.GetData();
5075 Цикл — for (int32 Index = 0; Index < OffmeshLinks.Num(); ++Index, ++SimpleLink)
5077   Обновляет TotalMemory операцией += с SimpleLink->Links.GetAllocatedSize()
5080 Обновляет TotalMemory операцией += с CompressedLayers.GetAllocatedSize()
5081 Цикл — for (int32 i = 0; i < CompressedLayers.Num(); i++)
5083   Обновляет TotalMemory операцией += с CompressedLayers[i].DataSize
5086 Обновляет TotalMemory операцией += с NavigationData.GetAllocatedSize()
5087 Цикл — for (int32 i = 0; i < NavigationData.Num(); i++)
5089   Обновляет TotalMemory операцией += с NavigationData[i].DataSize
5092 Возвращает IntCastChecked<uint32>(TotalMemory)
```

<a id="sym-1482269"></a>

## FRecastTileGenerator::AddReferencedObjects

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5095 · function

```
void FRecastTileGenerator::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 5095–5106

```
5097 Перебор — for (const TSharedRef<FNavigationRelevantData>& RelevantData : NavigationRelevantData)
5100   Объявляет — TWeakObjectPtr<const UObject> WeakObject = RelevantData->SourceElement->GetWeakUObject();
5101   Если (WeakObject.IsValid())
5103     Вызывает Collector.AddReferencedObject(WeakObject)
```

<a id="sym-1482270"></a>

## FRecastTileGenerator::GetReferencerName

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5108 · function

```
FString FRecastTileGenerator::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FRecastTileGenerator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5108–5111

```
5110 Возвращает TEXT("FRecastTileGenerator")
```

<a id="sym-1482271"></a>

## UE::NavMesh::Private::CheckTileIndicesInValidRange

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5115 · function

```
void UE::NavMesh::Private::CheckTileIndicesInValidRange(const TNavStatArray<FBox> & NavigableAreas,const ARecastNavMesh & NavMesh)
```

AST · строки 5115–5131

```
5117 Объявляет — auto CheckTileHelper = [&NavMesh](const FVector& Pos) { // If there are no NavigableAreas then there won't be any indices for them so default true. bool bIndiciesFitInInt32 = false; ensure(NavMesh.CheckTileIndicesInValidRange(Pos, bIndiciesFitInInt32)); UE_CLOGF(!bIndiciesFitInInt32, LogNavigation, Error, "Magnitude of Recast tile indicies are too large to fit in an int32 for NavigableAreas extent %ls for %ls",*Pos.ToString(), *GetFullNameSafe(&NavMesh)); };
5126 Перебор — for (const FBox& AreaBounds : NavigableAreas)
5128   Вызывает CheckTileHelper(AreaBounds.Min)
5129   Вызывает CheckTileHelper(AreaBounds.Max)
```

<a id="sym-1482272"></a>

## UE::NavMesh::Private::CheckTileIndicesInValidRange::__anon859edb930b02

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5117 · function

```
UE::NavMesh::Private::CheckTileIndicesInValidRange::__anon859edb930b02(const FVector& Pos)
```

Лямбда AST · строки 5117–5124

```
5117 Захват лямбды — [&NavMesh]
5119 Объявляет — bool bIndiciesFitInInt32 = false;
5121 Вызывает ensure(NavMesh.CheckTileIndicesInValidRange(Pos, bIndiciesFitInInt32))
5123 Вызывает UE_CLOGF(!bIndiciesFitInInt32, LogNavigation, Error, "Magnitude of Recast tile indicies are too large to fit in an int32 for NavigableAreas extent %ls for %ls",*Pos.ToString(), *GetFullNameSafe(&NavMesh))
```

<a id="sym-1482273"></a>

## UE::NavMesh::Private::CalculateMaxTilesCount

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5133 · function

```
int32 UE::NavMesh::Private::CalculateMaxTilesCount(const TNavStatArray<FBox> & NavigableAreas,FVector::FReal TileSizeInWorldUnits,FVector::FReal AvgLayersPerGridCell,const uint32 NavMeshVersion)
```

AST · строки 5133–5212

```
5135 Объявляет — int64 GridCellsCount = 0;
5136 Цикл — for (int32 Index = 0; Index < NavigableAreas.Num(); ++Index)
5138   Объявляет — const FBox& AreaBounds = NavigableAreas[Index];
5139   Если (NavMeshVersion >= NAVMESHVER_MAXTILES_COUNT_SKIP_INCLUSION)
5141     Объявляет — bool bIsInsideAnotherArea = false;
5142     Цикл — for (int32 OtherIndex = 0; OtherIndex < NavigableAreas.Num(); ++OtherIndex)
5144       Если (Index == OtherIndex)
5146         Переходит к следующей итерации — continue;
5149       Объявляет — const FBox& OtherBox = NavigableAreas[OtherIndex];
5150       Если (OtherBox.IsInsideXY(AreaBounds))
5154         Записывает в bIsInsideAnotherArea значение true
5155         Выходит из ближайшего цикла или switch — break;
5159     Если (bIsInsideAnotherArea)
5161       Переходит к следующей итерации — continue;
5165   Вызывает UE_LOGF(LogNavigation, Verbose, "%s AreaBounds: %ls", __FUNCTION__, *AreaBounds.ToCompactString())
5168   Объявляет — const FBox RCBox = Unreal2RecastBox(AreaBounds);
5170   Если (NavMeshVersion >= NAVMESHVER_MAXTILES_COUNT_CHANGE)
5173     Объявляет — const int64 TileSizeUU = (int64)TileSizeInWorldUnits;
5174     Объявляет — const int64 XSize = (FMath::CeilToInt(RCBox.GetSize().X) / TileSizeUU) + 1;
5175     Объявляет — const int64 YSize = (FMath::CeilToInt(RCBox.GetSize().Z) / TileSizeUU) + 1;
5176     Обновляет GridCellsCount операцией += с (XSize*YSize)
5178   Иначе
5181     Объявляет — int64 XSize = FMath::CeilToInt(RCBox.GetSize().X/TileSizeInWorldUnits) + 1;
5182     Объявляет — int64 YSize = FMath::CeilToInt(RCBox.GetSize().Z/TileSizeInWorldUnits) + 1;
5183     Обновляет GridCellsCount операцией += с (XSize*YSize)
5187 Объявляет — const int64 MaxTilesCount = FMath::CeilToInt(static_cast<FVector::FReal>(GridCellsCount) * AvgLayersPerGridCell);
5190 Вызывает UE_SUPPRESS(LogNavigationDataBuild, Warning, { if (!IntFitsIn<int32>(MaxTilesCount)) { TStringBuilder<2048> DebugInformation; DebugInformation.Appendf(TEXT("%hs Computed maximum tile count is over limit. " "Check inputs for a abnormally high values.\n" "  MaxTilesCount: %llu, GridCellsCount: %llu, AvgLayersPerGridCell: %f, TileSizeInWorldUnits: %f \n"), __FUNCTION__, MaxTilesCount, GridCellsCount, AvgLayersPerGridCell, TileSizeInWorldUnits); DebugInformation.Appendf(TEXT("  Navigable areas:\n")); for (const FBox& AreaBounds : NavigableAreas) { DebugInformation.Appendf(TEXT("    AreaBounds: %s"), *AreaBounds.ToString()); } UE_LOGF(LogNavigationDataBuild, Warning, "%ls", DebugInformation.ToString()); } })
5211 Возвращает IntCastChecked<int32>(FMath::Clamp(MaxTilesCount, 0, TNumericLimits<int32>::Max()))
```

<a id="sym-1482274"></a>

## IsGeometryRebuildDisabled

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5218 · function

```
bool IsGeometryRebuildDisabled(ARecastNavMesh * InNavMesh)
```

AST · строки 5218–5223

```
5220 Возвращает InNavMesh->GetWorld()->IsGameWorld() && InNavMesh->GetRuntimeGenerationMode() != ERuntimeGenerationType::Dynamic && !InNavMesh->RequiresInitialRebuild()
```

<a id="sym-1482275"></a>

## FRecastNavMeshGenerator::FRecastNavMeshGenerator

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5229 · function

```
FRecastNavMeshGenerator::FRecastNavMeshGenerator(ARecastNavMesh & InDestNavMesh)
```

AST · строки 5229–5238

```
5230 Инициализирует — : NumActiveTiles(0) , MaxTileGeneratorTasks(1) , DestNavMesh(&InDestNavMesh) , bInitialized(false) , bRestrictBuildingToActiveTiles(false) , Version(0)
5237 Вызывает INC_DWORD_STAT_BY(STAT_NavigationMemory, sizeof(*this))
```

<a id="sym-1482276"></a>

## FRecastNavMeshGenerator::~FRecastNavMeshGenerator

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5241 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRecastNavMeshGenerator::~FRecastNavMeshGenerator()
```

AST · строки 5241–5246

```
5243 Вызывает UE_CLOGF(RunningDirtyTiles.Num() > 0, LogNavigation, Log, "Discarding %d build tasks", RunningDirtyTiles.Num())
5244 Вызывает CancelBuild()
5245 Вызывает DEC_DWORD_STAT_BY( STAT_NavigationMemory, sizeof(*this) )
```

<a id="sym-1482277"></a>

## FRecastNavMeshGenerator::SetupTileConfig

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5249 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FRecastNavMeshGenerator::SetupTileConfig(const ENavigationDataResolution TileResolution,FRecastBuildConfig & OutConfig) const
```

AST · строки 5249–5286

```
5251 Вызывает check(GetOwner())
5252 Вызывает ensure(GetConfig().cs == GetOwner()->GetCellSize(ENavigationDataResolution::Default))
5253 Объявляет — const float CellSize = GetOwner()->GetCellSize(TileResolution);
5254 Объявляет — const float CellHeight = GetOwner()->GetCellHeight(TileResolution);
5255 Объявляет — const float AgentMaxStepHeight = GetOwner()->GetAgentMaxStepHeight(TileResolution);
5258 Записывает в OutConfig.TileResolution значение TileResolution
5259 Записывает в OutConfig.cs значение CellSize
5260 Записывает в OutConfig.walkableRadius значение FMath::CeilToInt(DestNavMesh->AgentRadius / CellSize)
5261 Записывает в OutConfig.maxStepFromWalkableSlope значение OutConfig.cs * FMath::Tan(FMath::DegreesToRadians(OutConfig.walkableSlopeAngle))
5263 Вызывает UE::NavMesh::Private::ComputeConfigBorderSizes(IsGeneratingLinks(), OutConfig)
5265 Записывает в OutConfig.maxEdgeLen значение (int32)(1200.0f / CellSize)
5267 Записывает в OutConfig.minRegionArea значение (int32)rcSqr(DestNavMesh->MinRegionArea / CellSize)
5268 Записывает в OutConfig.mergeRegionArea значение (int32)rcSqr(DestNavMesh->MergeRegionSize / CellSize)
5270 Записывает в OutConfig.tileSize значение FMath::Max(FMath::TruncToInt(DestNavMesh->TileSizeUU / CellSize), 1)
5271 Вызывает UE_CLOGF(OutConfig.tileSize == 1, LogNavigation, Error, "RecastNavMesh TileSize of 1 is highly discouraged. This occurence indicates an issue with RecastNavMesh\'s generation properties (specifically TileSizeUU: %f, CellSize: %f). Please ensure their correctness." , DestNavMesh->TileSizeUU, CellSize)
5274 Записывает в OutConfig.regionChunkSize значение FMath::Max(1, OutConfig.tileSize / FMath::Max(1, DestNavMesh->LayerChunkSplits))
5275 Записывает в OutConfig.TileCacheChunkSize значение FMath::Max(1, OutConfig.tileSize / FMath::Max(1, DestNavMesh->RegionChunkSplits))
5278 Записывает в OutConfig.ch значение CellHeight
5279 Записывает в OutConfig.walkableHeight значение DestNavMesh->bMarkLowHeightAreas ? 1 : FMath::CeilToInt(DestNavMesh->AgentHeight / CellHeight)
5280 Записывает в OutConfig.walkableClimb значение FMath::CeilToInt(AgentMaxStepHeight / CellHeight)
5283 Записывает в OutConfig.AgentMaxClimb значение AgentMaxStepHeight
5285 Записывает в OutConfig.bIsTileSetupConfigCompleted значение true
```

<a id="sym-1482278"></a>

## FRecastNavMeshGenerator::ConfigureBuildProperties

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5288 · function

```
void FRecastNavMeshGenerator::ConfigureBuildProperties(FRecastBuildConfig & OutConfig)
```

AST · строки 5288–5399

```
5291 Объявляет — const float CellSize = DestNavMesh->GetCellSize(ENavigationDataResolution::Default);
5292 Вызывает ensure(CellSize != 0.f)
5293 Объявляет — const float CellHeight = DestNavMesh->GetCellHeight(ENavigationDataResolution::Default);
5294 Объявляет — const float AgentHeight = DestNavMesh->AgentHeight;
5295 Объявляет — const float AgentMaxSlope = DestNavMesh->AgentMaxSlope;
5296 Объявляет — const float AgentMaxClimb = DestNavMesh->GetAgentMaxStepHeight(ENavigationDataResolution::Default);
5297 Объявляет — const float AgentRadius = DestNavMesh->AgentRadius;
5299 Вызывает OutConfig.Reset()
5301 Записывает в OutConfig.cs значение CellSize
5302 Записывает в OutConfig.ch значение CellHeight
5303 Записывает в OutConfig.walkableSlopeAngle значение AgentMaxSlope
5304 Записывает в OutConfig.walkableHeight значение FMath::CeilToInt(AgentHeight / CellHeight)
5305 Записывает в OutConfig.walkableClimb значение FMath::CeilToInt(AgentMaxClimb / CellHeight)
5306 Записывает в OutConfig.walkableRadius значение FMath::CeilToInt(AgentRadius / CellSize)
5307 Записывает в OutConfig.maxStepFromWalkableSlope значение OutConfig.cs * FMath::Tan(FMath::DegreesToRadians(OutConfig.walkableSlopeAngle))
5310 Цикл — for (int32 Index = 0; Index < (uint8)ENavigationDataResolution::MAX; Index++)
5312   Объявляет — const ENavigationDataResolution Resolution = (ENavigationDataResolution)Index;
5314   Объявляет — const float MaxStepHeight = DestNavMesh->GetAgentMaxStepHeight(Resolution);
5315   Объявляет — const float TempCellHeight = DestNavMesh->GetCellHeight(Resolution);
5316   Объявляет — const int WalkableClimbVx = FMath::CeilToInt(MaxStepHeight / TempCellHeight);
5320   Объявляет — const float RequiredClimb = DestNavMesh->GetCellSize(Resolution) * FMath::Tan(FMath::DegreesToRadians(AgentMaxSlope));
5321   Объявляет — const int RequiredClimbVx = FMath::CeilToInt(RequiredClimb / TempCellHeight);
5323   Если (WalkableClimbVx < RequiredClimbVx)
5326     Вызывает UE_LOGF(LogNavigationDataBuild, Log, "%ls: AgentMaxStepHeight (%f) for resolution %ls is not high enough in steep slopes (AgentMaxSlope is %f). " "Use AgentMaxStepHeight bigger than %f or a smaller AgentMaxSlope to avoid undesirable navmesh holes in steep slopes. " "This can also be avoided by using smaller CellSize and CellHeight.", *GetNameSafe(DestNavMesh), MaxStepHeight, *UEnum::GetDisplayValueAsText(Resolution).ToString(), AgentMaxSlope, static_cast<float>(RequiredClimbVx-1)*TempCellHeight)
5334 Если (IsGeneratingLinks())
5337   Вызывает check(OutConfig.JumpConfigs.IsEmpty())
5338   Цикл — for (uint8 Index = 0; Index < DestNavMesh->NavLinkJumpConfigs.Num() && Index < TNumericLimits<uint8>::Max(); Index++)
5340     Объявляет — const FNavLinkGenerationJumpConfig& JumpConfig = DestNavMesh->NavLinkJumpConfigs[Index];
5342     Объявляет — dtNavLinkBuilderJumpConfig& DetourJumpConfig = OutConfig.JumpConfigs.AddDefaulted_GetRef();
5343     Вызывает JumpConfig.CopyToDetourConfig(DetourJumpConfig)
5344     Записывает в DetourJumpConfig.ConfigIndex значение Index
5346     Объявляет — const float JumpSpillDistance = JumpConfig.bEnabled ? JumpConfig.JumpLength - JumpConfig.JumpDistanceFromEdge : 0.f;
5347     Записывает в OutConfig.LinkSpillDistance значение FMath::Max(JumpSpillDistance, OutConfig.LinkSpillDistance)
5352 Записывает в OutConfig.AgentHeight значение AgentHeight
5353 Записывает в OutConfig.AgentMaxClimb значение AgentMaxClimb
5354 Записывает в OutConfig.AgentRadius значение AgentRadius
5356 Записывает в OutConfig.AverageLayersPerTile значение FMath::Max(1.f, DestNavMesh->AverageLayersPerTile)
5358 Вызывает UE::NavMesh::Private::ComputeConfigBorderSizes(IsGeneratingLinks(), OutConfig)
5360 Записывает в OutConfig.maxEdgeLen значение (int32)(1200.0f / CellSize)
5363 Записывает в OutConfig.minRegionArea значение (int32)rcSqr(0)
5364 Записывает в OutConfig.mergeRegionArea значение (int32)rcSqr(20.f)
5366 Записывает в OutConfig.maxVertsPerPoly значение (int32)MAX_VERTS_PER_POLY
5367 Записывает в OutConfig.detailSampleDist значение 600.0f
5368 Записывает в OutConfig.detailSampleMaxError значение 1.0f
5370 Записывает в OutConfig.minRegionArea значение (int32)rcSqr(DestNavMesh->MinRegionArea / CellSize)
5371 Записывает в OutConfig.mergeRegionArea значение (int32)rcSqr(DestNavMesh->MergeRegionSize / CellSize)
5372 Записывает в OutConfig.maxSimplificationError значение DestNavMesh->MaxSimplificationError
5373 Записывает в OutConfig.simplificationElevationRatio значение DestNavMesh->SimplificationElevationRatio
5374 Записывает в OutConfig.bPerformVoxelFiltering значение DestNavMesh->bPerformVoxelFiltering
5375 Записывает в OutConfig.bMarkLowHeightAreas значение DestNavMesh->bMarkLowHeightAreas
5376 Записывает в OutConfig.bUseExtraTopCellWhenMarkingAreas значение DestNavMesh->bUseExtraTopCellWhenMarkingAreas
5377 Записывает в OutConfig.bFilterLowSpanSequences значение DestNavMesh->bFilterLowSpanSequences
5378 Записывает в OutConfig.bFilterLowSpanFromTileCache значение DestNavMesh->bFilterLowSpanFromTileCache
5379 Записывает в OutConfig.bMinimizeLinkPoolSize значение DestNavMesh->bMinimizeLinkPoolSize
5380 Если (DestNavMesh->bMarkLowHeightAreas)
5382   Записывает в OutConfig.walkableHeight значение 1
5385 Записывает в OutConfig.bGenerateLinks значение IsGeneratingLinks()
5387 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
5388 Записывает в OutConfig.AgentIndex значение NavSys ? NavSys->GetSupportedAgentIndex(DestNavMesh) : 0
5390 Записывает в OutConfig.tileSize значение FMath::Max(FMath::TruncToInt(DestNavMesh->TileSizeUU / CellSize), 1)
5391 Вызывает UE_CLOGF(OutConfig.tileSize == 1, LogNavigation, Error, "RecastNavMesh TileSize of 1 is highly discouraged. This occurence indicates an issue with RecastNavMesh\'s generation properties (specifically TileSizeUU: %f, CellSize: %f). Please ensure their correctness." , DestNavMesh->TileSizeUU, CellSize)
5394 Записывает в OutConfig.regionChunkSize значение FMath::Max(1, OutConfig.tileSize / FMath::Max(1, DestNavMesh->LayerChunkSplits))
5395 Записывает в OutConfig.TileCacheChunkSize значение FMath::Max(1, OutConfig.tileSize / FMath::Max(1, DestNavMesh->RegionChunkSplits))
5396 Записывает в OutConfig.LedgeSlopeFilterMode значение DestNavMesh->LedgeSlopeFilterMode
5397 Записывает в OutConfig.regionPartitioning значение DestNavMesh->LayerPartitioning
5398 Записывает в OutConfig.TileCachePartitionType значение DestNavMesh->RegionPartitioning
```

<a id="sym-1482279"></a>

## FRecastNavMeshGenerator::Init

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5401 · function

```
void FRecastNavMeshGenerator::Init()
```

AST с фрагментами · строки 5401–5562

```
5403 Вызывает check(DestNavMesh)
5405 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
5407 Если (NavSys)
5409   Записывает в SyncTimeSlicedData.TimeSliceManager значение &(NavSys->GetMutableNavRegenTimeSliceManager())
5411 Иначе
5414   Записывает в SyncTimeSlicedData.bTimeSliceRegenActive значение false
5417 Вызывает ConfigureBuildProperties(Config)
5419 Если (UE::NavMesh::Private::bUseTightBoundExpansion)
5422   Объявляет — const rcReal HorizontalGrowhtLow = Config.borderSize.high * Config.cs;
5423   Записывает в BBoxGrowthLow значение FVector(HorizontalGrowhtLow, HorizontalGrowhtLow, Config.cs)
5425   Объявляет — const rcReal HorizontalGrowthHigh = Config.borderSize.low * Config.cs;
5426   Записывает в BBoxGrowthHigh значение FVector(HorizontalGrowthHigh, HorizontalGrowthHigh, Config.cs)
5428   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BBoxGrowth = FVector(static_cast<rcReal>(FMath::Max(Config.borderSize.low, Config.borderSize.high)) * Config.cs);
5430   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5432 Иначе
5436   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BBoxGrowth = FVector(2.0 * static_cast<rcReal>(FMath::Max(Config.borderSize.low, Config.borderSize.high)) * Config.cs);
5438   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS BBoxGrowthLow = FVector(2.0 * static_cast<rcReal>(Config.borderSize.high) * Config.cs);
5441   Записывает в BBoxGrowthHigh значение FVector(2.0 * static_cast<rcReal>(Config.borderSize.low) * Config.cs)
5443 Записывает в RcNavMeshOrigin значение Unreal2RecastPoint(DestNavMesh->NavMeshOriginOffset)
5445 Записывает в AdditionalCachedData значение FRecastNavMeshCachedData::Construct(DestNavMesh)
5448 Вызывает ResolveGeneratedLinkAreas(Config)
5450 Если (Config.MaxPolysPerTile <= 0 && DestNavMesh->HasValidNavmesh())
5452   Объявляет — const dtNavMeshParams* SavedNavParams = DestNavMesh->GetRecastNavMeshImpl()->DetourNavMesh->getParams();
5453   Если (SavedNavParams)
5455     Записывает в Config.MaxPolysPerTile значение SavedNavParams->maxPolys
5459 Вызывает ensure(DestNavMesh->GetRecastMesh() == nullptr || DestNavMesh->GetRecastMesh()->getBVQuantFactor((unsigned char)ENavigationDataResolution::Default) != 0)
5461 Вызывает UpdateNavigationBounds()
5464 Объявляет — const int32 NumberOfWorkerThreads = FTaskGraphInterface::Get().GetNumWorkerThreads();
5465 Записывает в MaxTileGeneratorTasks значение FMath::Min(FMath::Max(NumberOfWorkerThreads * 2, 1), GetOwner() ? GetOwner()->GetMaxSimultaneousTileGenerationJobsCount() : INT_MAX)
5466 Вызывает UE_LOGF(LogNavigation, Log, "Using max of %d workers to build navigation.", MaxTileGeneratorTasks)
5467 Записывает в NumActiveTiles значение 0
5470 Если (ARecastNavMesh::IsVoxelCacheEnabled())
5472   Вызывает VoxelCacheContext.Create(Config.tileSize + Config.borderSize.low + Config.borderSize.high, Config.cs, Config.ch)
5475 Записывает в bInitialized значение true
5478 Объявляет — int32 MaxTiles = 0;
5479 Объявляет — int32 MaxPolysPerTile = 0;
5482 Объявляет — bool bRecreateNavmesh = true;
5483 Если (DestNavMesh->HasValidNavmesh())
5485   Объявляет — const bool bGeometryRebuildDisabled = IsGeometryRebuildDisabled(DestNavMesh);
5486   Объявляет — const dtNavMeshParams* SavedNavParams = DestNavMesh->GetRecastNavMeshImpl()->DetourNavMesh->getParams();
5487   Если (SavedNavParams)
5489     Если (bGeometryRebuildDisabled)
5491       Записывает в bRecreateNavmesh значение false
5492       Записывает в MaxTiles значение SavedNavParams->maxTiles
5493       Записывает в MaxPolysPerTile значение SavedNavParams->maxPolys
5495     Иначе
5497       Объявляет — const FVector::FReal TileDim = Config.GetTileSizeUU();
5498       Если (SavedNavParams->tileHeight == TileDim && SavedNavParams->tileWidth == TileDim)
5500         Объявляет — const FVector Orig = Recast2UnrealPoint(SavedNavParams->orig);
5501         Объявляет — const FVector OrigError(FMath::Fmod(Orig.X, TileDim), FMath::Fmod(Orig.Y, TileDim), FMath::Fmod(Orig.Z, TileDim));
5502         Если (OrigError.IsNearlyZero())
5504           Записывает в bRecreateNavmesh значение false
5506         Иначе
5508           Вызывает UE_LOGF(LogNavigation, Warning, "Recreating dtNavMesh instance %ls due to saved navmesh origin (%ls, usually the RecastNavMesh location) not being aligned with tile size (%d uu) " , *GetNameSafe(DestNavMesh), *Orig.ToString(), int(TileDim))
5514       Если (!bRecreateNavmesh)
5516         Вызывает CalcNavMeshProperties(MaxTiles, MaxPolysPerTile)
5520         Если (NavSys && NavSys->IsThereAnywhereToBuildNavigation() && FMath::CeilToInt(FMath::Log2(static_cast<float>(MaxTiles))) != FMath::CeilToInt(FMath::Log2(static_cast<float>(SavedNavParams->maxTiles))))
5523           Записывает в bRecreateNavmesh значение true
5524           Вызывает UE_LOGF(LogNavigation, Warning, "Recreating dtNavMesh instance (%ls) due mismatch in number of bytes required to store serialized maxTiles " "(serialized: %d, %d bits) vs calculated required (%d, %d bits)" , *DestNavMesh->GetName() , SavedNavParams->maxTiles, FMath::CeilToInt(FMath::Log2(static_cast<float>(SavedNavParams->maxTiles))) , MaxTiles, FMath::CeilToInt(FMath::Log2(static_cast<float>(MaxTiles))))
5531         Вызывает UE::NavMesh::Private::CheckTileIndicesInValidRange(InclusionBounds, *DestNavMesh)
5534   Операция — ;
5540 Если (MaxPolysPerTile == 0)
5542   Вызывает CalcNavMeshProperties(MaxTiles, MaxPolysPerTile)
5545 Если (bRecreateNavmesh && NavSys && NavSys->IsThereAnywhereToBuildNavigation())
5548   Вызывает ConstructTiledNavMesh()
5551   Если (NavSys && NavSys->IsActiveTilesGenerationEnabled() == false)
5553     Вызывает MarkNavBoundsDirty()
5556 Иначе
5559   Записывает в Config.MaxPolysPerTile значение MaxPolysPerTile
5560   Записывает в NumActiveTiles значение GetTilesCountHelper(DestNavMesh->GetRecastNavMeshImpl()->DetourNavMesh)
```

<a id="sym-1482280"></a>

## FRecastNavMeshGenerator::UpdateNavigationBounds

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5564 · function

```
void FRecastNavMeshGenerator::UpdateNavigationBounds()
```

AST · строки 5564–5604

```
5566 Вызывает UE_LOGF(LogNavigation, Log, "%s", __FUNCTION__)
5568 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
5569 Если (NavSys)
5571   Если (NavSys->ShouldGenerateNavigationEverywhere() == false)
5573     Объявляет — FBox BoundsSum(ForceInit);
5574     Если (DestNavMesh)
5576       Объявляет — TArray<FBox> SupportedBounds;
5577       Вызывает NavSys->GetNavigationBoundsForNavData(*DestNavMesh, SupportedBounds)
5578       Вызывает InclusionBounds.Reset(SupportedBounds.Num())
5580       Перебор — for (const FBox& Box : SupportedBounds)
5582         Вызывает InclusionBounds.Add(Box)
5583         Обновляет BoundsSum операцией += с Box
5586     Записывает в TotalNavBounds значение BoundsSum
5587     Вызывает UE_LOGF(LogNavigation, Log, "  %s TotalNavBounds: %ls.", __FUNCTION__, *TotalNavBounds.ToCompactString())
5589   Иначе
5591     Вызывает InclusionBounds.Reset(1)
5592     Записывает в TotalNavBounds значение NavSys->GetWorldBounds()
5593     Вызывает UE_LOGF(LogNavigation, Log, "  %s bWholeWorldNavigable==true, TotalNavBounds: %ls.", __FUNCTION__, *TotalNavBounds.ToCompactString())
5594     Если (TotalNavBounds.IsValid)
5596       Вызывает InclusionBounds.Add(TotalNavBounds)
5600 Иначе
5602   Записывает в TotalNavBounds значение FBox(ForceInit)
```

<a id="sym-1482281"></a>

## FRecastNavMeshGenerator::ConstructTiledNavMesh

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5606 · function

```
bool FRecastNavMeshGenerator::ConstructTiledNavMesh()
```

AST · строки 5606–5685

```
5608 Объявляет — bool bSuccess = false;
5611 Вызывает CancelBuild()
5614 Объявляет — dtNavMesh* DetourMesh = dtAllocNavMesh();
5615 Если (DetourMesh)
5617   Вызывает ensureMsgf(DestNavMesh, TEXT("ConstructTiledNavMesh doesn't have a valid DestNavMesh"))
5619   Операция — ++Version
5621   Объявляет — dtNavMeshParams TiledMeshParameters;
5622   Вызывает FMemory::Memzero(TiledMeshParameters)
5624   Объявляет — FVector NMOrigin = RcNavMeshOrigin;
5625   Вызывает rcVcopy(TiledMeshParameters.orig, &NMOrigin.X)
5627   Записывает в TiledMeshParameters.tileWidth значение Config.GetTileSizeUU()
5628   Записывает в TiledMeshParameters.tileHeight значение Config.GetTileSizeUU()
5630   Вызывает CalcNavMeshProperties(TiledMeshParameters.maxTiles, TiledMeshParameters.maxPolys)
5631   Записывает в Config.MaxPolysPerTile значение TiledMeshParameters.maxPolys
5633   Записывает в TiledMeshParameters.walkableClimb значение Config.AgentMaxClimb
5634   Записывает в TiledMeshParameters.walkableHeight значение Config.AgentHeight
5635   Записывает в TiledMeshParameters.walkableRadius значение Config.AgentRadius
5636   Записывает в TiledMeshParameters.resolutionParams[(uint8)ENavigationDataResolution::Low].bvQuantFactor значение 1.f / DestNavMesh->GetCellSize(ENavigationDataResolution::Low)
5637   Записывает в TiledMeshParameters.resolutionParams[(uint8)ENavigationDataResolution::Default].bvQuantFactor значение 1.f / DestNavMesh->GetCellSize(ENavigationDataResolution::Default)
5638   Записывает в TiledMeshParameters.resolutionParams[(uint8)ENavigationDataResolution::High].bvQuantFactor значение 1.f / DestNavMesh->GetCellSize(ENavigationDataResolution::High)
5640   Если (TiledMeshParameters.maxTiles == 0)
5642     Вызывает UE_LOGF(LogNavigation, Warning, "ConstructTiledNavMesh: Failed to create navmesh of size 0.")
5643     Записывает в bSuccess значение false
5645   Иначе
5647     Объявляет — const dtStatus status = DetourMesh->init(&TiledMeshParameters);
5649     Если (dtStatusFailed(status))
5651       Вызывает UE_LOGF(LogNavigation, Warning, "ConstructTiledNavMesh: Could not init navmesh.")
5652       Записывает в bSuccess значение false
5654     Иначе
5656       Записывает в bSuccess значение true
5658       Если (!ensureMsgf(DestNavMesh->GetRecastNavMeshImpl(), TEXT("ConstructTiledNavMesh doesn't have a valid DestNavMesh->GetRecastNavMeshImpl")))
5660         Записывает в bSuccess значение false
5663       Если (bSuccess)
5665         Записывает в NumActiveTiles значение GetTilesCountHelper(DetourMesh)
5666         Вызывает DestNavMesh->GetRecastNavMeshImpl()->SetRecastMesh(DetourMesh)
5668         Вызывает UE::NavMesh::Private::CheckTileIndicesInValidRange(InclusionBounds, *DestNavMesh)
5673   Если (bSuccess == false)
5675     Вызывает dtFreeNavMesh(DetourMesh)
5678 Иначе
5680   Вызывает UE_LOGF(LogNavigation, Warning, "ConstructTiledNavMesh: Could not allocate navmesh." )
5681   Записывает в bSuccess значение false
5684 Возвращает bSuccess
```

<a id="sym-1482282"></a>

## FRecastNavMeshGenerator::CalcPolyRefBits

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5687 · function

```
void FRecastNavMeshGenerator::CalcPolyRefBits(ARecastNavMesh * NavMeshOwner,int32 & MaxTileBits,int32 & MaxPolyBits)
```

AST · строки 5687–5697

```
5689 Объявляет — static const int32 TotalBits = (sizeof(dtPolyRef) * 8);
5690 Ветка препроцессора — #if USE_64BIT_ADDRESS
5691   Записывает в MaxTileBits значение NavMeshOwner ? static_cast<int32>(FMath::CeilToFloat(FMath::Log2(static_cast<float>(NavMeshOwner->GetTileNumberHardLimit())))) : 20
5692   Записывает в MaxPolyBits значение FMath::Min<int32>(32, (TotalBits - DT_MIN_SALT_BITS) - MaxTileBits)
5693   Ветка препроцессора — #else
5694     Записывает в MaxTileBits значение 14
5695     Записывает в MaxPolyBits значение (TotalBits - DT_MIN_SALT_BITS) - MaxTileBits
```

<a id="sym-1482283"></a>

## FRecastNavMeshGenerator::IsGeneratingLinks

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5699 · function

```
bool FRecastNavMeshGenerator::IsGeneratingLinks() const
```

AST · строки 5699–5702

```
5701 Возвращает DestNavMesh && DestNavMesh->IsGeneratingLinks()
```

<a id="sym-1482284"></a>

## FRecastNavMeshGenerator::ResolveGeneratedLinkAreas

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5704 · function

```
void FRecastNavMeshGenerator::ResolveGeneratedLinkAreas(FRecastBuildConfig & OutConfig)
```

AST · строки 5704–5746

```
5706 Если (IsGeneratingLinks())
5708   Объявляет — auto GetAreaIDAndPolyFlags = [this](const TSubclassOf<UNavAreaBase>& AreaClass, unsigned char& OutAreaID, ARecastNavMesh::FNavPolyFlags& OutPolyFlags) { if (AreaClass) { const int32* AreaIDPtr = AdditionalCachedData.AreaClassToIdMap.Find(AreaClass); if (AreaIDPtr != nullptr) { OutAreaID = IntCastChecked<unsigned char>(*AreaIDPtr); // Using FlagsPerOffMeshLinkArea rather than FlagsPerArea because this function, ResolveGeneratedLinkAreas, // is concerned only with navlinks (a.k.a. off-mesh links). OutPolyFlags = AdditionalCachedData.FlagsPerOffMeshLinkArea[*AreaIDPtr]; } else { UE_LOGF(LogNavigation, Warning, "FRecastTileGenerator: Trying to use undefined area class while resolving generated links areas. (%ls)", *GetNameSafe(AreaClass)); } } };
5728   Если (ensureMsgf(DestNavMesh->NavLinkJumpConfigs.Num() == OutConfig.JumpConfigs.Num(), TEXT("Link configuration sizes are expected to match.")))
5730     Цикл — for (int32 Index = 0; Index < DestNavMesh->NavLinkJumpConfigs.Num(); Index++)
5732       Объявляет — const FNavLinkGenerationJumpConfig& JumpConfig = DestNavMesh->NavLinkJumpConfigs[Index];
5733       Объявляет — dtNavLinkBuilderJumpConfig& DetourJumpConfig = OutConfig.JumpConfigs[Index];
5735       Вызывает GetAreaIDAndPolyFlags(JumpConfig.DownDirectionAreaClass, DetourJumpConfig.downDirArea, DetourJumpConfig.downDirPolyFlag)
5736       Вызывает GetAreaIDAndPolyFlags(JumpConfig.UpDirectionAreaClass, DetourJumpConfig.upDirArea, DetourJumpConfig.upDirPolyFlag)
5738       Если (DetourJumpConfig.downDirArea == RECAST_NULL_AREA && DetourJumpConfig.upDirArea == RECAST_NULL_AREA)
5740         Вызывает UE_LOGF(LogNavigation, Warning, "FRecastTileGenerator: no area class has been defined for the jump down links. Disabling them")
5741         Записывает в DetourJumpConfig.enabled значение false
```

<a id="sym-1482285"></a>

## FRecastNavMeshGenerator::ResolveGeneratedLinkAreas::__anon859edb930c02

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5709 · function

```
FRecastNavMeshGenerator::ResolveGeneratedLinkAreas::__anon859edb930c02(const TSubclassOf<UNavAreaBase>& AreaClass, unsigned char& OutAreaID, ARecastNavMesh::FNavPolyFlags& OutPolyFlags)
```

Лямбда AST · строки 5709–5726

```
5708 Захват лямбды — [this]
5710 Если (AreaClass)
5712   Объявляет — const int32* AreaIDPtr = AdditionalCachedData.AreaClassToIdMap.Find(AreaClass);
5713   Если (AreaIDPtr != nullptr)
5715     Записывает в OutAreaID значение IntCastChecked<unsigned char>(*AreaIDPtr)
5719     Записывает в OutPolyFlags значение AdditionalCachedData.FlagsPerOffMeshLinkArea[*AreaIDPtr]
5721   Иначе
5723     Вызывает UE_LOGF(LogNavigation, Warning, "FRecastTileGenerator: Trying to use undefined area class while resolving generated links areas. (%ls)", *GetNameSafe(AreaClass))
```

<a id="sym-1482286"></a>

## FRecastNavMeshGenerator::CalcNavMeshProperties

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5748 · function

```
void FRecastNavMeshGenerator::CalcNavMeshProperties(int32 & MaxTiles,int32 & MaxPolys)
```

AST · строки 5748–5784

```
5750 Объявляет — int32 MaxTileBits = -1;
5751 Объявляет — int32 MaxPolyBits = -1;
5754 Вызывает CalcPolyRefBits(DestNavMesh, MaxTileBits, MaxPolyBits)
5756 Объявляет — const int32 MaxTilesFromMask = (1 << MaxTileBits);
5757 Объявляет — int32 MaxRequestedTiles = 0;
5758 Если (DestNavMesh->IsResizable())
5760   Записывает в MaxRequestedTiles значение UE::NavMesh::Private::CalculateMaxTilesCount( InclusionBounds, Config.GetTileSizeUU(), Config.AverageLayersPerTile, DestNavMesh->NavMeshVersion)
5763 Иначе
5765   Записывает в MaxRequestedTiles значение DestNavMesh->TilePoolSize
5768 Если (MaxRequestedTiles < 0 || MaxRequestedTiles > MaxTilesFromMask)
5770   Вызывает UE_LOGF(LogNavigation, Error, "Navmesh bounds are too large! Limiting requested tiles count (%d) to: (%d) for %ls. To resolve this, try using bigger tiles or increasing the TileNumberHardLimit in the NavMesh properties.", MaxRequestedTiles, MaxTilesFromMask, *GetFullNameSafe(DestNavMesh))
5772   Записывает в MaxRequestedTiles значение MaxTilesFromMask
5778 Ветка препроцессора — #if USE_64BIT_ADDRESS
5779   Записывает в MaxPolys значение (MaxPolyBits >= 32) ? INT_MAX : (1 << MaxPolyBits)
5780   Ветка препроцессора — #else
5781     Записывает в MaxPolys значение 1 << ((sizeof(dtPolyRef) * 8 - DT_MIN_SALT_BITS) - MaxTileBits)
5783 Записывает в MaxTiles значение MaxRequestedTiles
```

<a id="sym-1482287"></a>

## FRecastNavMeshGenerator::RebuildAll

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5786 · function

```
bool FRecastNavMeshGenerator::RebuildAll()
```

AST · строки 5786–5820

```
5788 Вызывает DestNavMesh->UpdateNavVersion()
5790 Объявляет — const UNavigationSystemV1* NavSysForRebuild = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
5794 Если (NavSysForRebuild && NavSysForRebuild->IsThereAnywhereToBuildNavigation())
5797   Вызывает DestNavMesh->GetRecastNavMeshImpl()->ReleaseDetourNavMesh()
5798   Записывает в DestNavMesh->bHasNoTileData значение false
5800   Записывает в RcNavMeshOrigin значение Unreal2RecastPoint(DestNavMesh->NavMeshOriginOffset)
5802   Вызывает ConstructTiledNavMesh()
5803   Вызывает MarkNavBoundsDirty()
5804   Записывает в RebuildAllStartTime значение FPlatformTime::Seconds()
5806 Иначе
5810   Объявляет — TArray<FNavTileRef> UpdatedTiles;
5811   Вызывает RemoveAllTiles(UpdatedTiles)
5812   Если (UpdatedTiles.Num() > 0)
5814     Вызывает DestNavMesh->OnNavMeshTilesUpdated(UpdatedTiles)
5816   Вызывает DestNavMesh->RequestDrawingUpdate()
5819 Возвращает true
```

<a id="sym-1482288"></a>

## FRecastNavMeshGenerator::EnsureBuildCompletion

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5822 · function

```
void FRecastNavMeshGenerator::EnsureBuildCompletion()
```

AST · строки 5822–5854

```
5824 Объявляет — const bool bHadTasks = GetNumRemaningBuildTasks() > 0;
5826 Объявляет — const bool bDoAsyncDataGathering = (GatherGeometryOnGameThread() == false);
5827 Тело цикла — do
5829   Ветка препроцессора — #if !RECAST_ASYNC_REBUILDING
5832     Если (SyncTimeSlicedData.TimeSliceManager && SyncTimeSlicedData.bTimeSliceRegenActive)
5834       Вызывает SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().SetupTimeSlice(TNumericLimits<double>::Max())
5838   Объявляет — const int32 NumTasksToProcess = (bDoAsyncDataGathering ? 1 : MaxTileGeneratorTasks) - RunningDirtyTiles.Num();
5839   Вызывает ProcessTileTasksAndGetUpdatedTiles(NumTasksToProcess)
5842   Перебор — for (TRunningTileElement<FRecastTileGeneratorWrapper>& Element : RunningDirtyTiles)
5844     Вызывает Element.AsyncTask->EnsureCompletion()
5827 Условие продолжения — (GetNumRemaningBuildTasks() > 0)
5850 Если (bHadTasks)
5852   Вызывает DestNavMesh->RequestDrawingUpdate()
```

<a id="sym-1482289"></a>

## FRecastNavMeshGenerator::CancelBuild

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5856 · function

```
void FRecastNavMeshGenerator::CancelBuild()
```

AST · строки 5856–5863

```
5858 Вызывает DiscardCurrentBuildingTasks()
5860 Ветка препроцессора — #if WITH_EDITOR
5861   Вызывает RecentlyBuiltTiles.Empty()
```

<a id="sym-1482290"></a>

## FRecastNavMeshGenerator::TickAsyncBuild

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5865 · function

```
void FRecastNavMeshGenerator::TickAsyncBuild(float DeltaSeconds)
```

AST · строки 5865–5941

```
5867 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_TickAsyncBuild)
5869 Объявляет — bool bRequestDrawingUpdate = false;
5871 Ветка препроцессора — #if WITH_EDITOR
5874   Объявляет — const double Timestamp = FPlatformTime::Seconds();
5875   Объявляет — const int32 NumPreRemove = RecentlyBuiltTiles.Num();
5877   Вызывает RecentlyBuiltTiles.RemoveAllSwap([&](const FTileTimestamp& Tile) { return (Timestamp - Tile.Timestamp) > UE::NavMesh::Private::RecentlyBuildTileDisplayTime; })
5879   Объявляет — const int32 NumPostRemove = RecentlyBuiltTiles.Num();
5880   Записывает в bRequestDrawingUpdate значение (NumPreRemove != NumPostRemove)
5884 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
5885 Если (!ensureMsgf(NavSys != nullptr, TEXT("FRecastNavMeshGenerator can't find valid navigation system: Owner=[%s] World=[%s]"), *GetFullNameSafe(GetOwner()), *GetFullNameSafe(GetWorld())))
5887   Завершает вызов без значения
5891 Объявляет — const int32 NumRunningTasks = NavSys->GetNumRunningBuildTasks();
5894 Объявляет — const bool bDoAsyncDataGathering = GatherGeometryOnGameThread() == false;
5896 Объявляет — const int32 NumTasksToSubmit = (bDoAsyncDataGathering ? 1 : MaxTileGeneratorTasks) - NumRunningTasks;
5897 Объявляет — TArray<FNavTileRef> UpdatedTileRefs = ProcessTileTasksAndGetUpdatedTiles(NumTasksToSubmit);
5899 Если (UpdatedTileRefs.Num() > 0)
5902   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_OnNavMeshTilesUpdated)
5905   Вызывает DestNavMesh->OnNavMeshTilesUpdated(UpdatedTileRefs)
5908   Записывает в bRequestDrawingUpdate значение true
5910   Ветка препроцессора — #if WITH_EDITOR
5912     Объявляет — const double Timestamp = FPlatformTime::Seconds();
5913     Вызывает RecentlyBuiltTiles.Reserve(RecentlyBuiltTiles.Num() + UpdatedTileRefs.Num())
5914     Перебор — for (const FNavTileRef TileRef : UpdatedTileRefs)
5916       Вызывает UE_SUPPRESS(LogNavigation, VeryVerbose, { if (DestNavMesh->GetRecastNavMeshImpl()) { if (const dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh()) { const uint32 TileIndex = DetourMesh->decodePolyIdTile((dtTileRef)TileRef); const uint32 Salt = DetourMesh->decodePolyIdSalt((dtTileRef)TileRef); UE_LOGF(LogNavigation, VeryVerbose, "%ls Adding to RecentlyBuiltTiles TileId: %d Salt: %d TileRef: 0x%llx", ANSI_TO_TCHAR(__FUNCTION__), TileIndex, Salt, (dtTileRef)TileRef); } } })
5929       Объявляет — FTileTimestamp TileTimestamp;
5930       Записывает в TileTimestamp.NavTileRef значение TileRef
5931       Записывает в TileTimestamp.Timestamp значение Timestamp
5932       Вызывает RecentlyBuiltTiles.Add(TileTimestamp)
5937 Если (bRequestDrawingUpdate)
5939   Вызывает DestNavMesh->RequestDrawingUpdate()
```

<a id="sym-1482291"></a>

## FRecastNavMeshGenerator::TickAsyncBuild::__anon859edb930d02

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5877 · function

```
FRecastNavMeshGenerator::TickAsyncBuild::__anon859edb930d02(const FTileTimestamp& Tile)
```

Лямбда AST · строки 5877–5877

```
5877 Захват лямбды — [&]
5877 Возвращает (Timestamp - Tile.Timestamp) > UE::NavMesh::Private::RecentlyBuildTileDisplayTime
```

<a id="sym-1482292"></a>

## FRecastNavMeshGenerator::OnNavigationBoundsChanged

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5943 · function

```
void FRecastNavMeshGenerator::OnNavigationBoundsChanged()
```

AST · строки 5943–5994

```
5945 Вызывает check(DestNavMesh)
5947 Вызывает UpdateNavigationBounds()
5949 Объявляет — dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl() ? DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh() : nullptr;
5950 Если (!IsGeometryRebuildDisabled(DestNavMesh) && DetourMesh)
5952   Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
5953   Если (NavSys && !NavSys->IsThereAnywhereToBuildNavigation())
5957     Вызывает UE_LOGF(LogNavigation, Log, "%ls> No navigation bounds, clearing navmesh tiles.", *DestNavMesh->GetName())
5958     Объявляет — TArray<FNavTileRef> UpdatedTiles;
5959     Вызывает RemoveAllTiles(UpdatedTiles)
5960     Если (UpdatedTiles.Num() > 0)
5962       Вызывает DestNavMesh->OnNavMeshTilesUpdated(UpdatedTiles)
5965   Иначе
5965     Если (DestNavMesh->IsResizable())
5967       Если (NavSys && !NavSys->IsNavigationBuildingLocked())
5970         Объявляет — const int32 MaxRequestedTiles = UE::NavMesh::Private::CalculateMaxTilesCount( InclusionBounds, Config.GetTileSizeUU(), Config.AverageLayersPerTile, DestNavMesh->NavMeshVersion);
5973         Если (DetourMesh->getMaxTiles() != MaxRequestedTiles)
5975           Вызывает UE_LOGF(LogNavigation, Log, "%ls> Navigation bounds changed, rebuilding navmesh", *DestNavMesh->GetName())
5978           Вызывает DestNavMesh->GetRecastNavMeshImpl()->SetRecastMesh(nullptr)
5980           Объявляет — TArray<FNavigationDirtyArea> AsDirtyAreas;
5981           Вызывает AsDirtyAreas.Reserve(InclusionBounds.Num())
5982           Перебор — for (const FBox& BBox : InclusionBounds)
5984             Вызывает AsDirtyAreas.Add(FNavigationDirtyArea(BBox, ENavigationDirtyFlag::NavigationBounds))
5987           Вызывает RebuildDirtyAreas(AsDirtyAreas)
5990         Вызывает UE::NavMesh::Private::CheckTileIndicesInValidRange(InclusionBounds, *DestNavMesh)
```

<a id="sym-1482293"></a>

## FRecastNavMeshGenerator::RebuildDirtyAreas

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 5996 · function

```
void FRecastNavMeshGenerator::RebuildDirtyAreas(const TArray<FNavigationDirtyArea> & InDirtyAreas)
```

AST · строки 5996–6005

```
5998 Объявляет — dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh();
5999 Если (DetourMesh == nullptr)
6001   Вызывает ConstructTiledNavMesh()
6004 Вызывает MarkDirtyTiles(InDirtyAreas)
```

<a id="sym-1482294"></a>

## FRecastNavMeshGenerator::OnAreaAdded

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6007 · function

```
void FRecastNavMeshGenerator::OnAreaAdded(const UClass * AreaClass,int32 AreaID)
```

Передаёт управление AdditionalCachedData.OnAreaAdded с аргументами AreaClass, AreaID. Сам вызов записан как отдельная инструкция.

AST · строки 6007–6010

```
6009 Вызывает AdditionalCachedData.OnAreaAdded(AreaClass, AreaID)
```

<a id="sym-1482295"></a>

## FRecastNavMeshGenerator::OnAreaRemoved

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6012 · function

```
void FRecastNavMeshGenerator::OnAreaRemoved(const UClass * AreaClass)
```

Передаёт управление AdditionalCachedData.OnAreaRemoved с аргументами AreaClass. Сам вызов записан как отдельная инструкция.

AST · строки 6012–6015

```
6014 Вызывает AdditionalCachedData.OnAreaRemoved(AreaClass)
```

<a id="sym-1482296"></a>

## FRecastNavMeshGenerator::FindInclusionBoundEncapsulatingBox

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6017 · function

```
int32 FRecastNavMeshGenerator::FindInclusionBoundEncapsulatingBox(const FBox & Box) const
```

AST · строки 6017–6028

```
6019 Цикл — for (int32 Index = 0; Index < InclusionBounds.Num(); ++Index)
6021   Если (DoesBoxContainBox(InclusionBounds[Index], Box))
6023     Возвращает Index
6027 Возвращает INDEX_NONE
```

<a id="sym-1482297"></a>

## FRecastNavMeshGenerator::RestrictBuildingToActiveTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6030 · function

```
void FRecastNavMeshGenerator::RestrictBuildingToActiveTiles(bool InRestrictBuildingToActiveTiles)
```

AST · строки 6030–6056

```
6032 Если (bRestrictBuildingToActiveTiles != InRestrictBuildingToActiveTiles)
6034   Записывает в bRestrictBuildingToActiveTiles значение InRestrictBuildingToActiveTiles
6035   Если (InRestrictBuildingToActiveTiles)
6039     Объявляет — const dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh();
6041     Если (DetourMesh != nullptr && DetourMesh->isEmpty() == false)
6043       Вызывает ActiveTileSet.Reset()
6044       Объявляет — int32 TileCount = DetourMesh->getMaxTiles();
6045       Цикл — for (int32 TileIndex = 0; TileIndex < TileCount; ++TileIndex)
6047         Объявляет — const dtMeshTile* Tile = DetourMesh->getTile(TileIndex);
6048         Если (Tile != nullptr && Tile->header != nullptr && Tile->header->polyCount > 0)
6050           Вызывает ActiveTileSet.FindOrAdd(FIntPoint(Tile->header->x, Tile->header->y))
```

<a id="sym-1482298"></a>

## FRecastNavMeshGenerator::IsInActiveSet

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6058 · function

```
bool FRecastNavMeshGenerator::IsInActiveSet(const FIntPoint & Tile) const
```

AST · строки 6058–6061

```
6060 Возвращает bRestrictBuildingToActiveTiles == false || ActiveTileSet.Contains(Tile)
```

<a id="sym-1482299"></a>

## FRecastNavMeshGenerator::ResetTimeSlicedTileGeneratorSync

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6063 · function

```
void FRecastNavMeshGenerator::ResetTimeSlicedTileGeneratorSync()
```

AST · строки 6063–6074

```
6065 Вызывает SyncTimeSlicedData.TileGeneratorSync.Reset()
6068 Записывает в SyncTimeSlicedData.ProcessTileTasksSyncState значение EProcessTileTasksSyncTimeSlicedState::Init
6069 Вызывает SyncTimeSlicedData.UpdatedTilesCache.Reset()
6070 Вызывает SyncTimeSlicedData.OldLayerTileIdMapCached.Reset()
6071 Вызывает SyncTimeSlicedData.ResultTileRefsCached.Reset()
6072 Записывает в SyncTimeSlicedData.AddGeneratedTilesState значение EAddGeneratedTilesTimeSlicedState::Init
6073 Записывает в SyncTimeSlicedData.AddGenTilesLayerIndex значение 0
```

<a id="sym-1482300"></a>

## FRecastNavMeshGenerator::RemoveTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6077 · function

```
void FRecastNavMeshGenerator::RemoveTiles(const TArray<FIntPoint> & Tiles)
```

AST · строки 6077–6104

```
6079 Объявляет — dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh();
6080 Объявляет — const bool bIsDetourMeshValid = DetourMesh && !DetourMesh->isEmpty();
6082 Перебор — for (const FIntPoint& TileXY : Tiles)
6084   Если (bIsDetourMeshValid)
6086     Вызывает RemoveTileLayers(DetourMesh, TileXY.X, TileXY.Y)
6089   Если (PendingDirtyTiles.Num() > 0)
6091     Объявляет — FPendingTileElement DirtyTile;
6092     Записывает в DirtyTile.Coord значение TileXY
6093     Вызывает PendingDirtyTiles.RemoveSwap(DirtyTile)
6096   Если (SyncTimeSlicedData.TileGeneratorSync.IsValid())
6098     Если (SyncTimeSlicedData.TileGeneratorSync->GetTileX() == TileXY.X && SyncTimeSlicedData.TileGeneratorSync->GetTileY() == TileXY.Y)
6100       Вызывает ResetTimeSlicedTileGeneratorSync()
```

<a id="sym-1482301"></a>

## FRecastNavMeshGenerator::ReAddTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6106 · function

```
void FRecastNavMeshGenerator::ReAddTiles(const TArray<FNavMeshDirtyTileElement> & Tiles)
```

AST · строки 6106–6187

```
6108 Объявляет — static const FVector Expansion(1, 1, BIG_NUMBER);
6110 Объявляет — dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh();
6111 Объявляет — const dtNavMeshParams* SavedNavParams = DestNavMesh->GetRecastNavMeshImpl()->DetourNavMesh->getParams();
6113 Объявляет — TSet<FPendingTileElement> DirtyTiles;
6115 Объявляет — const double CurrentTimeSeconds = FPlatformTime::Seconds();
6116 Объявляет — const FVector::FReal NearDistanceSquared = FMath::Square(DestNavMesh->InvokerTilePriorityBumpDistanceThresholdInTileUnits*GetConfig().GetTileSizeUU());
6117 Объявляет — const uint8 PriorityIncrease = DestNavMesh->InvokerTilePriorityBumpIncrease;
6120 Перебор — for (const FNavMeshDirtyTileElement& Tile : Tiles)
6122   Объявляет — FPendingTileElement Element;
6123   Записывает в Element.Coord значение Tile.Coordinates
6124   Ветка препроцессора — #if !UE_BUILD_SHIPPING
6125     Записывает в Element.DebugInvokerDistanceSquared значение Tile.InvokerDistanceSquared
6126     Записывает в Element.DebugInvokerPriority значение Tile.InvokerPriority
6130   Если (Tile.InvokerDistanceSquared < NearDistanceSquared)
6132     Записывает в Element.SortingPriority значение (ENavigationInvokerPriority)FMath::Min((int)Tile.InvokerPriority+PriorityIncrease, (int)ENavigationInvokerPriority::MAX-1)
6134   Иначе
6136     Записывает в Element.SortingPriority значение Tile.InvokerPriority
6139   Записывает в Element.bRebuildGeometry значение true
6140   Записывает в Element.CreationTime значение CurrentTimeSeconds
6141   Вызывает DirtyTiles.Add(Element)
6144 Объявляет — const int32 NumTilesMarked = DirtyTiles.Num();
6147 Перебор — for (const FPendingTileElement& Element : PendingDirtyTiles)
6149   Объявляет — FPendingTileElement* ExistingElement = DirtyTiles.Find(Element);
6150   Если (ExistingElement)
6152     Ветка препроцессора — #if !UE_BUILD_SHIPPING
6153       Записывает в ExistingElement->DebugInvokerDistanceSquared значение FMath::Min(ExistingElement->DebugInvokerDistanceSquared, Element.DebugInvokerDistanceSquared)
6154       Записывает в ExistingElement->DebugInvokerPriority значение FMath::Max(ExistingElement->DebugInvokerPriority, Element.DebugInvokerPriority)
6156     Записывает в ExistingElement->SortingPriority значение FMath::Max(ExistingElement->SortingPriority, Element.SortingPriority)
6157     Обновляет ExistingElement->bRebuildGeometry операцией |= с Element.bRebuildGeometry
6158     Записывает в ExistingElement->CreationTime значение FMath::Min(Element.CreationTime, ExistingElement->CreationTime)
6160     Если (ExistingElement->bRebuildGeometry == false)
6162       Вызывает ExistingElement->DirtyAreas.Append(Element.DirtyAreas)
6164     Иначе
6166       Вызывает ExistingElement->DirtyAreas.Empty()
6169   Иначе
6171     Вызывает DirtyTiles.Add(Element)
6176 Вызывает PendingDirtyTiles.Empty(DirtyTiles.Num())
6177 Перебор — for (const FPendingTileElement& Element : DirtyTiles)
6179   Вызывает PendingDirtyTiles.Add(Element)
6183 Если (NumTilesMarked > 0)
6185   Вызывает SortPendingBuildTiles()
```

<a id="sym-1482302"></a>

## RecastTileVersionHelper::GetUpdatedTileId

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6191 · function

```
uint32 RecastTileVersionHelper::GetUpdatedTileId(dtPolyRef & TileRef,dtNavMesh * DetourMesh)
```

AST · строки 6191–6204

```
6193 Объявляет — uint32 DecodedTileId = 0, DecodedPolyId = 0, DecodedSaltId = 0;
6194 Вызывает DetourMesh->decodePolyId(TileRef, DecodedSaltId, DecodedTileId, DecodedPolyId)
6196 Записывает в DecodedSaltId значение (DecodedSaltId + 1) & ((1 << DetourMesh->getSaltBits()) - 1)
6197 Если (DecodedSaltId == 0)
6199   Операция — DecodedSaltId++
6202 Записывает в TileRef значение DetourMesh->encodePolyId(DecodedSaltId, DecodedTileId, DecodedPolyId)
6203 Возвращает DecodedTileId
```

<a id="sym-1482303"></a>

## FRecastNavMeshGenerator::RemoveTileLayersAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6207 · function

```
TArray<FNavTileRef> FRecastNavMeshGenerator::RemoveTileLayersAndGetUpdatedTiles(const int32 TileX,const int32 TileY,TMap<int32,dtPolyRef> * OldLayerTileIdMap)
```

AST · строки 6207–6252

```
6209 Объявляет — dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh();
6210 Объявляет — TArray<FNavTileRef> UpdatedIndices;
6212 Если (DetourMesh != nullptr && DetourMesh->isEmpty() == false)
6214   Объявляет — const int32 NumLayers = DetourMesh->getTileCountAt(TileX, TileY);
6216   Если (NumLayers > 0)
6218     Объявляет — TArray<dtMeshTile*> Tiles;
6219     Вызывает Tiles.AddZeroed(NumLayers)
6220     Вызывает DetourMesh->getTilesAt(TileX, TileY, (const dtMeshTile**)Tiles.GetData(), NumLayers)
6222     Цикл — for (int32 i = 0; i < NumLayers; i++)
6224       Объявляет — const int32 LayerIndex = Tiles[i]->header->layer;
6225       Объявляет — dtPolyRef TileRef = DetourMesh->getTileRef(Tiles[i]);
6227       Операция — NumActiveTiles--
6228       Вызывает DestNavMesh->LogRecastTile(ANSI_TO_TCHAR(__FUNCTION__), FName(), FName("removing"), *DetourMesh, TileX, TileY, LayerIndex, TileRef)
6230       Вызывает DetourMesh->removeTile(TileRef, nullptr, nullptr)
6232       Вызывает UpdatedIndices.AddUnique(FNavTileRef(TileRef))
6234       Вызывает RecastTileVersionHelper::GetUpdatedTileId(TileRef, DetourMesh)
6236       Если (OldLayerTileIdMap)
6238         Вызывает OldLayerTileIdMap->Add(LayerIndex, TileRef)
6244   Вызывает DestNavMesh->RemoveTileCacheLayers(TileX, TileY)
6246   Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
6247     Вызывает DestNavMesh->RemoveTileDebugData(TileX, TileY)
6251 Возвращает UpdatedIndices
```

<a id="sym-1482304"></a>

## FRecastNavMeshGenerator::RemoveTileLayers

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6254 · function

```
void FRecastNavMeshGenerator::RemoveTileLayers(dtNavMesh * DetourMesh,const int32 TileX,const int32 TileY)
```

AST с фрагментами · строки 6254–6287

```
6256 Вызывает check(DetourMesh && !DetourMesh->isEmpty())
6258 Объявляет — const int32 NumLayers = DetourMesh->getTileCountAt(TileX, TileY);
6260 Если (NumLayers > 0)
6262   Объявляет — TArray<dtMeshTile*, TInlineAllocator<16>> Tiles;
6263   Вызывает Tiles.AddZeroed(NumLayers)
6264   Вызывает DetourMesh->getTilesAt(TileX, TileY, (const dtMeshTile**)Tiles.GetData(), NumLayers)
6266   Цикл — for (int32 i = 0; i < NumLayers; i++)
6268     Объявляет — const dtPolyRef TileRef = DetourMesh->getTileRef(Tiles[i]);
6269     Операция — NumActiveTiles--
6271     Вызывает UE_SUPPRESS(LogNavigation, VeryVerbose, { const int32 LayerIndex = Tiles[i]->header->layer; DestNavMesh->LogRecastTile(ANSI_TO_TCHAR(__FUNCTION__), FName(), FName("removing"), *DetourMesh, TileX, TileY, LayerIndex, TileRef); })
6277     Вызывает DetourMesh->removeTile(TileRef, nullptr, nullptr)
6282 Вызывает DestNavMesh->RemoveTileCacheLayers(TileX, TileY)
6284 Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
6285   Вызывает DestNavMesh->RemoveTileDebugData(TileX, TileY)
```

<a id="sym-1482305"></a>

## FRecastNavMeshGenerator::FSyncTimeSlicedData::FSyncTimeSlicedData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6289 · function

```
FRecastNavMeshGenerator::FSyncTimeSlicedData::FSyncTimeSlicedData()
```

Границы Ctags · строки 6289–6303

```
6302 Пустое тело функции.
```

<a id="sym-1482306"></a>

## FRecastNavMeshGenerator::AddGeneratedTileLayer

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6305 · function

```
void FRecastNavMeshGenerator::AddGeneratedTileLayer(int32 LayerIndex,FRecastTileGenerator & TileGenerator,const TMap<int32,dtPolyRef> & OldLayerTileIdMap,TArray<FNavTileRef> & OutResultTileRefs)
```

AST · строки 6305–6394

```
6307 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastAddGeneratedTileLayer)
6309 Операция — struct FLayerIndexFinder { int32 LayerIndex; explicit FLayerIndexFinder(const int32 InLayerIndex) : LayerIndex(InLayerIndex) {} bool operator()(const FNavMeshTileData& LayerData) const { return LayerData.LayerIndex == LayerIndex; } }
6319 Объявляет — const int32 TileX = TileGenerator.GetTileX();
6320 Объявляет — const int32 TileY = TileGenerator.GetTileY();
6321 Объявляет — dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh();
6322 Объявляет — TArray<FNavMeshTileData>& TileLayers = TileGenerator.GetNavigationData();
6323 Объявляет — dtTileRef OldTileRef = DetourMesh->getTileRefAt(TileX, TileY, LayerIndex);
6324 Объявляет — const int32 LayerDataIndex = TileLayers.IndexOfByPredicate(FLayerIndexFinder(LayerIndex));
6326 Если (LayerDataIndex != INDEX_NONE)
6328   Объявляет — FNavMeshTileData& LayerData = TileLayers[LayerDataIndex];
6329   Если (OldTileRef)
6331     Операция — NumActiveTiles--
6332     Вызывает DestNavMesh->LogRecastTile(ANSI_TO_TCHAR(__FUNCTION__), FName(), FName("removing"), *DetourMesh, TileX, TileY, LayerIndex, OldTileRef)
6334     Вызывает DetourMesh->removeTile(OldTileRef, nullptr, nullptr)
6336     Вызывает OutResultTileRefs.AddUnique(FNavTileRef(OldTileRef))
6338     Вызывает RecastTileVersionHelper::GetUpdatedTileId(OldTileRef, DetourMesh)
6340   Иначе
6342     Записывает в OldTileRef значение OldLayerTileIdMap.FindRef(LayerIndex)
6345   Если (LayerData.IsValid())
6347     Объявляет — bool bRejectNavmesh = false;
6348     Объявляет — dtTileRef ResultTileRef = 0;
6350     Объявляет — dtStatus status = 0;
6354     Записывает в status значение DetourMesh->addTile(LayerData.GetData(), LayerData.DataSize, DT_TILE_FREE_DATA, OldTileRef, &ResultTileRef)
6357     Если (dtStatusFailed(status) && dtStatusDetail(status, DT_OUT_OF_MEMORY) && OldTileRef)
6359       Записывает в OldTileRef значение 0
6360       Записывает в status значение DetourMesh->addTile(LayerData.GetData(), LayerData.DataSize, DT_TILE_FREE_DATA, OldTileRef, &ResultTileRef)
6364     Если (dtStatusFailed(status))
6366       Если (dtStatusDetail(status, DT_OUT_OF_MEMORY))
6368         Вызывает UE_LOGF(LogNavigation, Warning, "%ls> Failed to add tile (%d,%d:%d), %d tile limit reached! (from %s). Increase AverageLayersPerTile or, if using FixedTilePoolSize, increase the TilePoolSize or use bigger tiles.", *DestNavMesh->GetName(), TileX, TileY, LayerIndex, DetourMesh->getMaxTiles(), __FUNCTION__)
6373     Иначе
6375       Вызывает OutResultTileRefs.AddUnique(FNavTileRef(ResultTileRef))
6376       Операция — NumActiveTiles++
6378       Вызывает DestNavMesh->LogRecastTile(ANSI_TO_TCHAR(__FUNCTION__), FName(), FName("added generated"), *DetourMesh, TileX, TileY, LayerIndex, ResultTileRef)
6382       Объявляет — uint8* ReleasedData = LayerData.Release();
6387 Иначе
6390   Вызывает DetourMesh->removeTile(OldTileRef, nullptr, nullptr)
6392   Вызывает OutResultTileRefs.AddUnique(FNavTileRef(OldTileRef))
```

<a id="sym-1482307"></a>

## FRecastNavMeshGenerator::AddGeneratedTileLayer::FLayerIndexFinder::FLayerIndexFinder

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6312 · function

```
FRecastNavMeshGenerator::AddGeneratedTileLayer::FLayerIndexFinder::FLayerIndexFinder(const int32 InLayerIndex)
```

AST · строки 6312–6312

```
6312 Инициализирует — : LayerIndex(InLayerIndex)
6312 Пустое тело функции.
```

<a id="sym-1482308"></a>

## FRecastNavMeshGenerator::AddGeneratedTileLayer::FLayerIndexFinder::operator ()

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6313 · function

```
bool FRecastNavMeshGenerator::AddGeneratedTileLayer::FLayerIndexFinder::operator ()(const FNavMeshTileData & LayerData) const
```

Результат определяет оператор == для левого операнда LayerData.LayerIndex и правого операнда LayerIndex.

AST · строки 6313–6316

```
6315 Возвращает LayerData.LayerIndex == LayerIndex
```

<a id="sym-1482309"></a>

## FRecastNavMeshGenerator::IsAllowedToAddTileLayers

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6396 · function

```
bool FRecastNavMeshGenerator::IsAllowedToAddTileLayers(const FIntPoint Tile) const
```

AST · строки 6396–6400

```
6398 Вызывает check(DestNavMesh)
6399 Возвращает !DestNavMesh->IsWorldPartitionedDynamicNavmesh() || IsInActiveSet(Tile) || (GetWorld() && !GetWorld()->IsGameWorld())
```

<a id="sym-1482310"></a>

## FRecastNavMeshGenerator::LogDirtyAreas

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6403 · function

```
void FRecastNavMeshGenerator::LogDirtyAreas(const UObject & OwnerNav,const TMap<FPendingTileElement,TArray<FNavigationDirtyAreaPerTileDebugInformation>> & DirtyAreasDebuggingInformation) const
```

AST · строки 6403–6449

```
6407 Операция — struct FNavigationDirtyAreaDebugInformation { FNavigationDirtyArea DirtyArea; int32 NewlyAddedDirtyTiles = 0; int32 TotalDirtyTiles = 0; }
6415 Объявляет — TArray<FNavigationDirtyAreaDebugInformation> DirtyAreaToDirtyTilesCount;
6416 Перебор — for (const TPair<FPendingTileElement, TArray<FNavigationDirtyAreaPerTileDebugInformation>>& DirtyAreasDebuggingInformationPair : DirtyAreasDebuggingInformation)
6418   Перебор — for (const FNavigationDirtyAreaPerTileDebugInformation& DirtyAreaPerTileDebugInformation : DirtyAreasDebuggingInformationPair.Value)
6420     Объявляет — FNavigationDirtyAreaDebugInformation* DirtyResultsTuple = DirtyAreaToDirtyTilesCount.FindByPredicate([&DirtyAreaPerTileDebugInformation](const FNavigationDirtyAreaDebugInformation& OtherDirtyResultsTuple) { return OtherDirtyResultsTuple.DirtyArea == DirtyAreaPerTileDebugInformation.DirtyArea; });
6425     Если (!DirtyResultsTuple)
6427       Записывает в DirtyResultsTuple значение &DirtyAreaToDirtyTilesCount.Add_GetRef({DirtyAreaPerTileDebugInformation.DirtyArea, 0, 0})
6430     Если (!DirtyAreaPerTileDebugInformation.bTileWasAlreadyAdded)
6432       Операция — DirtyResultsTuple->NewlyAddedDirtyTiles++
6434     Операция — DirtyResultsTuple->TotalDirtyTiles++
6438 Перебор — for (const auto& [DirtyArea, NewlyAddedDirtyTiles, TotalDirtyTiles] : DirtyAreaToDirtyTilesCount)
6440   Объявляет — const FVector2D BoundsSize(DirtyArea.Bounds.GetSize());
6442   Вызывает UE_LOGF(LogNavigationDirtyArea, VeryVerbose, "(navmesh: %-30ls) Dirty area trying to dirty %2d tiles (out of which %2d are newly added/not pending) | Source = %ls | Bounds size = %ls)", *GetNameSafe(GetOwner()), TotalDirtyTiles, NewlyAddedDirtyTiles, *DirtyArea.GetSourceDescription(), *BoundsSize.ToString())
6446   Вызывает UE_VLOG_BOX(&OwnerNav, LogNavigationDirtyArea, VeryVerbose, DirtyArea.Bounds, FColor::Purple, TEXT("Tiles %d (new: %d), Source: %s"), TotalDirtyTiles, NewlyAddedDirtyTiles, *DirtyArea.GetSourceDescription())
```

<a id="sym-1482311"></a>

## FRecastNavMeshGenerator::LogDirtyAreas::__anon859edb930e02

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6421 · function

```
FRecastNavMeshGenerator::LogDirtyAreas::__anon859edb930e02(const FNavigationDirtyAreaDebugInformation& OtherDirtyResultsTuple)
```

Лямбда AST · строки 6421–6423

```
6420 Захват лямбды — [&DirtyAreaPerTileDebugInformation]
6422 Возвращает OtherDirtyResultsTuple.DirtyArea == DirtyAreaPerTileDebugInformation.DirtyArea
```

<a id="sym-1482312"></a>

## FRecastNavMeshGenerator::AddGeneratedTilesTimeSliced

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6452 · function

```
ETimeSliceWorkResult FRecastNavMeshGenerator::AddGeneratedTilesTimeSliced(FRecastTileGenerator & TileGenerator,TArray<FNavTileRef> & OutResultTileRefs)
```

AST · строки 6452–6530

```
6454 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastAddGeneratedTiles)
6456 Вызывает check(SyncTimeSlicedData.TimeSliceManager)
6458 Объявляет — const int32 TileX = TileGenerator.GetTileX();
6459 Объявляет — const int32 TileY = TileGenerator.GetTileY();
6460 Объявляет — dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh();
6461 Объявляет — TArray<FNavMeshTileData>& TileLayers = TileGenerator.GetNavigationData();
6462 Объявляет — ETimeSliceWorkResult WorkResult = ETimeSliceWorkResult::Succeeded;
6463 Объявляет — bool bIteratedThroughDirtyLayers = true;
6465 Выбор ветви — switch (SyncTimeSlicedData.AddGeneratedTilesState)
6467   Ветка EAddGeneratedTilesTimeSlicedState::Init
6469     Вызывает SyncTimeSlicedData.ResultTileRefsCached.Reset()
6470     Вызывает SyncTimeSlicedData.ResultTileRefsCached.Reserve(TileLayers.Num())
6471     Вызывает SyncTimeSlicedData.OldLayerTileIdMapCached.Reset()
6472     Вызывает SyncTimeSlicedData.OldLayerTileIdMapCached.Reserve(TileLayers.Num())
6473     Записывает в SyncTimeSlicedData.AddGenTilesLayerIndex значение TileGenerator.GetDirtyLayersMask().Find(true)
6474     Если (TileGenerator.IsFullyRegenerated())
6477       Записывает в SyncTimeSlicedData.ResultTileRefsCached значение RemoveTileLayersAndGetUpdatedTiles(TileX, TileY, &SyncTimeSlicedData.OldLayerTileIdMapCached)
6480     Записывает в SyncTimeSlicedData.AddGeneratedTilesState значение EAddGeneratedTilesTimeSlicedState::AddTiles
6482   Ветка EAddGeneratedTilesTimeSlicedState::AddTiles
6484     Если (DetourMesh != nullptr && IsAllowedToAddTileLayers(FIntPoint(TileX, TileY)) && SyncTimeSlicedData.AddGenTilesLayerIndex != INDEX_NONE)
6488       Цикл — for (; SyncTimeSlicedData.AddGenTilesLayerIndex < TileGenerator.GetDirtyLayersMask().Num(); ++SyncTimeSlicedData.AddGenTilesLayerIndex)
6490         Если (TileGenerator.IsLayerChanged(SyncTimeSlicedData.AddGenTilesLayerIndex))
6492           Если (SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().IsTimeSliceFinishedCached())
6494             Записывает в WorkResult значение ETimeSliceWorkResult::CallAgainNextTimeSlice
6495             Выходит из ближайшего цикла или switch — break;
6498           Вызывает AddGeneratedTileLayer(SyncTimeSlicedData.AddGenTilesLayerIndex, TileGenerator, SyncTimeSlicedData.OldLayerTileIdMapCached, SyncTimeSlicedData.ResultTileRefsCached)
6500           Вызывает MARK_TIMESLICE_SECTION_DEBUG(SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer(), AddTiles)
6502           Вызывает SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished()
6506     Иначе
6508       Записывает в WorkResult значение ETimeSliceWorkResult::Failed
6509       Записывает в bIteratedThroughDirtyLayers значение false
6512     Выходит из ближайшего цикла или switch — break;
6514   Ветка default
6516     Вызывает ensureMsgf(false, TEXT("unhandled EAddGeneratedTilesTimeSlicedState"))
6517     Записывает в WorkResult значение ETimeSliceWorkResult::Failed
6521 Если (SyncTimeSlicedData.AddGenTilesLayerIndex == TileGenerator.GetDirtyLayersMask().Num() || !bIteratedThroughDirtyLayers)
6523   Записывает в SyncTimeSlicedData.AddGenTilesLayerIndex значение 0
6524   Записывает в SyncTimeSlicedData.AddGeneratedTilesState значение EAddGeneratedTilesTimeSlicedState::Init
6526   Записывает в OutResultTileRefs значение MoveTemp(SyncTimeSlicedData.ResultTileRefsCached)
6529 Возвращает WorkResult
```

<a id="sym-1482313"></a>

## FRecastNavMeshGenerator::AddGeneratedTilesAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6532 · function

```
TArray<FNavTileRef> FRecastNavMeshGenerator::AddGeneratedTilesAndGetUpdatedTiles(FRecastTileGenerator & TileGenerator)
```

AST · строки 6532–6567

```
6534 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RecastAddGeneratedTiles)
6536 Объявляет — TMap<int32, dtPolyRef> OldLayerTileIdMap;
6537 Объявляет — TArray<FNavTileRef> ResultTileRefs;
6538 Объявляет — const int32 TileX = TileGenerator.GetTileX();
6539 Объявляет — const int32 TileY = TileGenerator.GetTileY();
6541 Если (TileGenerator.IsFullyRegenerated())
6544   Записывает в ResultTileRefs значение RemoveTileLayersAndGetUpdatedTiles(TileX, TileY, &OldLayerTileIdMap)
6547 Объявляет — dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh();
6548 Объявляет — const int32 FirstDirtyTileIndex = TileGenerator.GetDirtyLayersMask().Find(true);
6550 Если (DetourMesh != nullptr && IsAllowedToAddTileLayers(FIntPoint(TileX, TileY)) && FirstDirtyTileIndex != INDEX_NONE)
6554   Объявляет — TArray<FNavMeshTileData> TileLayers = TileGenerator.GetNavigationData();
6555   Вызывает ResultTileRefs.Reserve(TileLayers.Num())
6557   Цикл — for (int32 LayerIndex = FirstDirtyTileIndex; LayerIndex < TileGenerator.GetDirtyLayersMask().Num(); ++LayerIndex)
6559     Если (TileGenerator.IsLayerChanged(LayerIndex))
6561       Вызывает AddGeneratedTileLayer(LayerIndex, TileGenerator, OldLayerTileIdMap, ResultTileRefs)
6566 Возвращает ResultTileRefs
```

<a id="sym-1482314"></a>

## FRecastNavMeshGenerator::DiscardCurrentBuildingTasks

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6569 · function

```
void FRecastNavMeshGenerator::DiscardCurrentBuildingTasks()
```

AST · строки 6569–6586

```
6571 Вызывает PendingDirtyTiles.Empty()
6573 Перебор — for (TRunningTileElement<FRecastTileGeneratorWrapper>& Element : RunningDirtyTiles)
6575   Если (Element.AsyncTask)
6577     Вызывает Element.AsyncTask->EnsureCompletion()
6578     Операция — delete Element.AsyncTask
6579     Записывает в Element.AsyncTask значение nullptr
6583 Вызывает ResetTimeSlicedTileGeneratorSync()
6585 Вызывает RunningDirtyTiles.Empty()
```

<a id="sym-1482315"></a>

## FRecastNavMeshGenerator::HasDirtyTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6588 · function

```
bool FRecastNavMeshGenerator::HasDirtyTiles() const
```

AST · строки 6588–6594

```
6590 Возвращает (PendingDirtyTiles.Num() > 0 || RunningDirtyTiles.Num() > 0 || SyncTimeSlicedData.TileGeneratorSync.IsValid() )
```

<a id="sym-1482316"></a>

## FRecastNavMeshGenerator::GrowBoundingBox

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6596 · function

```
FBox FRecastNavMeshGenerator::GrowBoundingBox(const FBox & BBox,bool bIncludeAgentHeight) const
```

AST · строки 6596–6601

```
6598 Объявляет — const FVector BBoxGrowOffsetMin = FVector(0, 0, bIncludeAgentHeight ? Config.AgentHeight : 0.0f);
6600 Возвращает FBox(BBox.Min - BBoxGrowthLow - BBoxGrowOffsetMin, BBox.Max + BBoxGrowthHigh)
```

<a id="sym-1482317"></a>

## FRecastNavMeshGenerator::GrowDirtyBounds

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6603 · function

```
FBox FRecastNavMeshGenerator::GrowDirtyBounds(const FBox & BBox,bool bIncludeAgentHeight) const
```

AST · строки 6603–6608

```
6605 Объявляет — const FVector BBoxGrowOffsetMin = FVector(0, 0, bIncludeAgentHeight ? Config.AgentHeight : 0.0f);
6607 Возвращает FBox(BBox.Min - BBoxGrowthHigh - BBoxGrowOffsetMin, BBox.Max + BBoxGrowthLow)
```

<a id="sym-1482318"></a>

## FRecastNavMeshGenerator::ShouldGenerateGeometryForOctreeElement

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6610 · function

```
bool FRecastNavMeshGenerator::ShouldGenerateGeometryForOctreeElement(const FNavigationOctreeElement & Element,const FNavDataConfig & NavDataConfig) const
```

Возвращает результат Element.ShouldUseGeometry с аргументами NavDataConfig. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6610–6613

```
6612 Возвращает Element.ShouldUseGeometry(NavDataConfig)
```

<a id="sym-1482319"></a>

## IntersectBounds

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6615 · function

```
bool IntersectBounds(const FBox & TestBox,const TNavStatArray<FBox> & Bounds)
```

AST · строки 6615–6626

```
6617 Перебор — for (const FBox& Box : Bounds)
6619   Если (Box.Intersect(TestBox))
6621     Возвращает true
6625 Возвращает false
```

<a id="sym-1482320"></a>

## __anon859edb930f11::CalculateBoxIntersection

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6630 · function

```
FBox __anon859edb930f11::CalculateBoxIntersection(const FBox & BoxA,const FBox & BoxB)
```

AST · строки 6630–6641

```
6633 Вызывает ensure(BoxA.Intersect(BoxB))
6634 Возвращает FBox(FVector(FMath::Max(BoxA.Min.X, BoxB.Min.X) , FMath::Max(BoxA.Min.Y, BoxB.Min.Y) , FMath::Max(BoxA.Min.Z, BoxB.Min.Z)) , FVector(FMath::Min(BoxA.Max.X, BoxB.Max.X) , FMath::Min(BoxA.Max.Y, BoxB.Max.Y) , FMath::Min(BoxA.Max.Z, BoxB.Max.Z)) )
```

<a id="sym-1482321"></a>

## FRecastNavMeshGenerator::HasDirtyTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6644 · function

```
bool FRecastNavMeshGenerator::HasDirtyTiles(const FBox & AreaBounds) const
```

AST · строки 6644–6670

```
6646 Если (!ensureMsgf(AreaBounds.IsValid, TEXT("%hs AreaBounds is not valid"), __FUNCTION__))
6648   Возвращает false
6651 Если (HasDirtyTiles() == false)
6653   Возвращает false
6656 Объявляет — bool bRetDirty = false;
6657 Объявляет — const FVector::FReal TileSizeInWorldUnits = Config.GetTileSizeUU();
6658 Объявляет — const FRcTileBox TileBox(AreaBounds, RcNavMeshOrigin, TileSizeInWorldUnits);
6660 Цикл — for (int32 Index = 0; bRetDirty == false && Index < PendingDirtyTiles.Num(); ++Index)
6662   Записывает в bRetDirty значение TileBox.Contains(PendingDirtyTiles[Index].Coord)
6664 Цикл — for (int32 Index = 0; bRetDirty == false && Index < RunningDirtyTiles.Num(); ++Index)
6666   Записывает в bRetDirty значение TileBox.Contains(RunningDirtyTiles[Index].Coord)
6669 Возвращает bRetDirty
```

<a id="sym-1482322"></a>

## FRecastNavMeshGenerator::GetDirtyTilesCount

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6672 · function

```
int32 FRecastNavMeshGenerator::GetDirtyTilesCount(const FBox & AreaBounds) const
```

AST · строки 6672–6695

```
6674 Если (!ensureMsgf(AreaBounds.IsValid, TEXT("%hs AreaBounds is not valid"), __FUNCTION__))
6676   Возвращает 0
6679 Объявляет — const FVector::FReal TileSizeInWorldUnits = Config.GetTileSizeUU();
6680 Объявляет — const FRcTileBox TileBox(AreaBounds, RcNavMeshOrigin, TileSizeInWorldUnits);
6682 Объявляет — int32 DirtyPendingCount = 0;
6683 Перебор — for (const FPendingTileElement& PendingElement : PendingDirtyTiles)
6685   Обновляет DirtyPendingCount операцией += с TileBox.Contains(PendingElement.Coord) ? 1 : 0
6688 Объявляет — int32 RunningCount = 0;
6689 Перебор — for (const TRunningTileElement<FRecastTileGeneratorWrapper>& RunningElement : RunningDirtyTiles)
6691   Обновляет RunningCount операцией += с TileBox.Contains(RunningElement.Coord) ? 1 : 0
6694 Возвращает DirtyPendingCount + RunningCount
```

<a id="sym-1482323"></a>

## FRecastNavMeshGenerator::MarkNavBoundsDirty

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6697 · function

```
bool FRecastNavMeshGenerator::MarkNavBoundsDirty()
```

AST · строки 6697–6713

```
6700 Объявляет — TArray<FNavigationDirtyArea> DirtyAreas;
6701 Перебор — for (FBox AreaBounds : InclusionBounds)
6703   Объявляет — FNavigationDirtyArea DirtyArea(AreaBounds, ENavigationDirtyFlag::All | ENavigationDirtyFlag::NavigationBounds);
6704   Вызывает DirtyAreas.Add(DirtyArea)
6707 Если (DirtyAreas.Num())
6709   Вызывает MarkDirtyTiles(DirtyAreas)
6710   Возвращает true
6712 Возвращает false
```

<a id="sym-1482324"></a>

## FRecastNavMeshGenerator::MarkDirtyTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6715 · function

```
void FRecastNavMeshGenerator::MarkDirtyTiles(const TArray<FNavigationDirtyArea> & DirtyAreas)
```

AST · строки 6715–6968

```
6717 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_MarkDirtyTiles)
6719 Вызывает check(bInitialized)
6720 Объявляет — const FVector::FReal TileSizeInWorldUnits = Config.GetTileSizeUU();
6721 Вызывает check(TileSizeInWorldUnits > 0)
6723 Объявляет — const bool bGeometryRebuildDisabled = IsGeometryRebuildDisabled(DestNavMesh);
6725 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
6726 Объявляет — const ARecastNavMesh* const OwnerNav = GetOwner();
6727 Объявляет — const bool bUseVirtualGeometryFilteringAndDirtying = OwnerNav != nullptr && OwnerNav->bUseVirtualGeometryFilteringAndDirtying;
6729 Объявляет — const FNavigationOctree* const NavOctreeInstance = (bUseVirtualGeometryFilteringAndDirtying && NavSys) ? NavSys->GetNavOctree() : nullptr;
6730 Объявляет — const FNavDataConfig* const NavDataConfig = bUseVirtualGeometryFilteringAndDirtying ? &DestNavMesh->GetConfig() : nullptr;
6733 Объявляет — const double CurrentTimeSeconds = FPlatformTime::Seconds();
6736 Объявляет — TSet<FPendingTileElement> DirtyTiles;
6737 Ветка препроцессора — #if !UE_BUILD_SHIPPING
6739   Объявляет — TMap<FPendingTileElement, TArray<FNavigationDirtyAreaPerTileDebugInformation>> DirtyAreasDebugging;
6742 Если (!bRestrictBuildingToActiveTiles || !ActiveTileSet.IsEmpty())
6744   Перебор — for (const FNavigationDirtyArea& DirtyArea : DirtyAreas)
6746     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_DirtyArea)
6748     Если (!ensureMsgf(DirtyArea.Bounds.IsValid && !DirtyArea.Bounds.ContainsNaN(), TEXT("%hs Attempting to use DirtyArea.Bounds which are not valid%s. Bounds: %s, Source: %s"), __FUNCTION__, DirtyArea.Bounds.ContainsNaN() ? TEXT(" (contains NaN)") : TEXT(""), *DirtyArea.Bounds.ToString(), *DirtyArea.GetSourceDescription()))
6751       Переходит к следующей итерации — continue;
6755     Если (bGeometryRebuildDisabled && (!DirtyArea.HasFlag(ENavigationDirtyFlag::DynamicModifier) || DirtyArea.HasFlag(ENavigationDirtyFlag::NavigationBounds)))
6757       Переходит к следующей итерации — continue;
6760     Вызывает UE_VLOG_BOX(OwnerNav, LogNavigation, VeryVerbose, DirtyArea.Bounds, FColor::Blue, TEXT("DirtyArea %s"), *DirtyArea.GetSourceDescription())
6763     Если (bUseVirtualGeometryFilteringAndDirtying && NavSys && NavOctreeInstance && NavDataConfig)
6765       Объявляет — const FNavigationElement* SourceElement = DirtyArea.OptionalSourceElement.Get();
6766       Если (SourceElement && !ShouldDirtyTilesRequestedByElement(*NavSys, *NavOctreeInstance, SourceElement->GetHandle(), *NavDataConfig))
6769         Переходит к следующей итерации — continue;
6773     Объявляет — bool bDoTileInclusionTest = false;
6774     Объявляет — FBox AdjustedAreaBounds = DirtyArea.Bounds;
6777     Если (DirtyArea.HasFlag(ENavigationDirtyFlag::NavigationBounds) == false)
6780       Если (GetTotalBounds().Intersect(DirtyArea.Bounds) == false)
6783         Переходит к следующей итерации — continue;
6786       Объявляет — const FBox CutDownArea = CalculateBoxIntersection(GetTotalBounds(), DirtyArea.Bounds);
6787       Записывает в AdjustedAreaBounds значение GrowDirtyBounds(CutDownArea, DirtyArea.HasFlag(ENavigationDirtyFlag::UseAgentHeight))
6790       Если (IntersectBounds(AdjustedAreaBounds, InclusionBounds) == false)
6792         Переходит к следующей итерации — continue;
6798       Записывает в bDoTileInclusionTest значение (FindInclusionBoundEncapsulatingBox(CutDownArea) == INDEX_NONE)
6802     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_CheckTilesInBounds)
6804     Объявляет — uint32 PendingTilesMarked = 0;
6806     Объявляет — const FRcTileBox TileBox(AdjustedAreaBounds, RcNavMeshOrigin, TileSizeInWorldUnits);
6808     Цикл — for (int32 TileY = TileBox.YMin; TileY <= TileBox.YMax; ++TileY)
6810       Цикл — for (int32 TileX = TileBox.XMin; TileX <= TileBox.XMax; ++TileX)
6812         Если (IsInActiveSet(FIntPoint(TileX, TileY)) == false)
6814           Вызывает UE_SUPPRESS(LogNavigation, VeryVerbose, { const FBox TileBounds = FRecastTileGenerator::CalculateTileBounds(TileX, TileY, RcNavMeshOrigin, TotalNavBounds, TileSizeInWorldUnits); UE_VLOG_BOX(OwnerNav, LogNavigation, VeryVerbose, TileBounds, FColor::Red, TEXT("Not in active set")); })
6819           Переходит к следующей итерации — continue;
6822         Если (bDoTileInclusionTest == true && DirtyArea.HasFlag(ENavigationDirtyFlag::NavigationBounds) == false)
6824           Объявляет — const FBox TileBounds = FRecastTileGenerator::CalculateTileBounds(TileX, TileY, RcNavMeshOrigin, TotalNavBounds, TileSizeInWorldUnits);
6827           Если (IntersectBounds(TileBounds, InclusionBounds) == false)
6830             Переходит к следующей итерации — continue;
6834         Объявляет — FPendingTileElement Element;
6835         Записывает в Element.Coord значение FIntPoint(TileX, TileY)
6838         Записывает в Element.bRebuildGeometry значение !bGeometryRebuildDisabled && (DirtyArea.HasFlag(ENavigationDirtyFlag::Geometry) || DirtyArea.HasFlag(ENavigationDirtyFlag::NavigationBounds))
6839         Записывает в Element.CreationTime значение CurrentTimeSeconds
6840         Если (Element.bRebuildGeometry == false)
6842           Вызывает Element.DirtyAreas.Add(AdjustedAreaBounds)
6844         Операция — PendingTilesMarked++
6846         Объявляет — FPendingTileElement* ExistingElement = DirtyTiles.Find(Element);
6847         Если (ExistingElement)
6849           Обновляет ExistingElement->bRebuildGeometry операцией |= с Element.bRebuildGeometry
6851           Если (ExistingElement->bRebuildGeometry == false)
6853             Вызывает ExistingElement->DirtyAreas.Append(Element.DirtyAreas)
6855           Иначе
6857             Вызывает ExistingElement->DirtyAreas.Empty()
6860         Иначе
6862           Вызывает DirtyTiles.Add(Element)
6865         Ветка препроцессора — #if !UE_BUILD_SHIPPING
6866           Вызывает UE_SUPPRESS(LogNavigationDirtyArea, VeryVerbose, { const bool bAlreadyAdded = ExistingElement != nullptr; DirtyAreasDebugging.FindOrAdd(Element).Add({DirtyArea, bAlreadyAdded}); })
6875     Ветка препроцессора — #if !UE_BUILD_SHIPPING
6877       Вызывает UE_SUPPRESS(LogNavigationDirtyArea, Warning, { if (PendingTilesMarked > 0) { if (NavSys == nullptr) { // NavSys might not have been initialized yet if not using bUseVirtualGeometryFilteringAndDirtying NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld()); } // If not using active tile generation, those are reported earlier in FNavigationDirtyAreasController::AddArea if (NavSys && NavSys->GetOperationMode() == FNavigationSystemRunMode::GameMode && NavSys->IsActiveTilesGenerationEnabled() && NavSys->GetDirtyAreaWarningSizeThreshold() > 0.f && AdjustedAreaBounds.GetSize().GetMax() > NavSys->GetDirtyAreaWarningSizeThreshold()) { const FVector2D AdjustedAreaBoundsSize(AdjustedAreaBounds.GetSize()); UE_LOGF(LogNavigationDirtyArea, Warning, "(navmesh: %-30ls) Added an oversized dirty area | Tiles marked: %2u | Source Element = %ls | Bounds size = %ls | Threshold: %.0f", *GetNameSafe(GetOwner()), PendingTilesMarked, *DirtyArea.GetSourceDescription(), *AdjustedAreaBoundsSize.ToString(), NavSys->GetDirtyAreaWarningSizeThreshold()); } } })
6906 Объявляет — int32 NumTilesMarked = DirtyTiles.Num();
6909 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_Merging)
6912 Перебор — for (FPendingTileElement& ExistingElement : PendingDirtyTiles)
6914   Объявляет — FSetElementId Id = DirtyTiles.FindId(ExistingElement);
6915   Если (Id.IsValidId())
6917     Объявляет — const FPendingTileElement& DirtyElement = DirtyTiles[Id];
6919     Обновляет ExistingElement.bRebuildGeometry операцией |= с DirtyElement.bRebuildGeometry
6920     Записывает в ExistingElement.CreationTime значение FMath::Min(DirtyElement.CreationTime, ExistingElement.CreationTime)
6922     Если (ExistingElement.bRebuildGeometry == false)
6924       Вызывает ExistingElement.DirtyAreas.Append(DirtyElement.DirtyAreas)
6926     Иначе
6928       Вызывает ExistingElement.DirtyAreas.Empty()
6930     Вызывает DirtyTiles.Remove(Id)
6932     Ветка препроцессора — #if !UE_BUILD_SHIPPING
6933       Вызывает UE_SUPPRESS(LogNavigationDirtyArea, VeryVerbose, { // Flag everything in the map to set a true boolean (since it was already inserted) for (FNavigationDirtyAreaPerTileDebugInformation& Pair : DirtyAreasDebugging.FindChecked(ExistingElement)) { Pair.bTileWasAlreadyAdded = true; } })
6946 Ветка препроцессора — #if !UE_BUILD_SHIPPING
6947   Вызывает UE_SUPPRESS(LogNavigationDirtyArea, VeryVerbose, { if (OwnerNav) { LogDirtyAreas(*OwnerNav, DirtyAreasDebugging); } })
6957 Вызывает PendingDirtyTiles.Reserve(PendingDirtyTiles.Num() + DirtyTiles.Num())
6958 Перебор — for(const FPendingTileElement& Element : DirtyTiles)
6960   Вызывает PendingDirtyTiles.Add(Element)
6964 Если (NumTilesMarked > 0)
6966   Вызывает SortPendingBuildTiles()
```

<a id="sym-1482325"></a>

## FRecastNavMeshGenerator::ShouldDirtyTilesRequestedByObject

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6971 · function

```
bool FRecastNavMeshGenerator::ShouldDirtyTilesRequestedByObject(const UNavigationSystemV1 & NavSys,const FNavigationOctree & NavOctreeInstance,const UObject & SourceObject,const FNavDataConfig & NavDataConfig) const
```

AST · строки 6971–6975

```
6974 Возвращает ShouldDirtyTilesRequestedByElement(NavSys, NavOctreeInstance, FNavigationElementHandle(&SourceObject), NavDataConfig)
```

<a id="sym-1482326"></a>

## FRecastNavMeshGenerator::ShouldDirtyTilesRequestedByElement

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6977 · function

```
bool FRecastNavMeshGenerator::ShouldDirtyTilesRequestedByElement(const UNavigationSystemV1 & NavSys,const FNavigationOctree & NavOctreeInstance,const FNavigationElementHandle SourceElement,const FNavDataConfig & NavDataConfig) const
```

AST · строки 6977–6986

```
6983 Объявляет — const FOctreeElementId2* const OctreeElementId = NavSys.GetNavOctreeIdForElement(SourceElement);
6985 Возвращает (OctreeElementId == nullptr) || ShouldGenerateGeometryForOctreeElement(NavOctreeInstance.GetElementById(*OctreeElementId), NavDataConfig)
```

<a id="sym-1482327"></a>

## FRecastNavMeshGenerator::SortPendingBuildTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 6988 · function

```
void FRecastNavMeshGenerator::SortPendingBuildTiles()
```

AST · строки 6988–7045

```
6990 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_SortPendingBuildTiles)
6992 Если (SortPendingTilesMethod == ENavigationSortPendingTilesMethod::SortWithSeedLocations)
6994   Объявляет — UWorld* CurWorld = GetWorld();
6995   Если (CurWorld == nullptr)
6997     Завершает вызов без значения
7000   Объявляет — TArray<FVector2D> SeedLocations;
7001   Вызывает GetSeedLocations(*CurWorld, SeedLocations)
7003   Если (SeedLocations.Num() == 0)
7006     Вызывает SeedLocations.Add(FVector2D(TotalNavBounds.GetCenter()))
7009   Если (SeedLocations.Num() > 0)
7011     Объявляет — const FVector::FReal TileSizeInWorldUnits = Config.GetTileSizeUU();
7014     Перебор — for (FPendingTileElement& Element : PendingDirtyTiles)
7016       Объявляет — const FBox TileBox = FRecastTileGenerator::CalculateTileBounds(Element.Coord.X, Element.Coord.Y, FVector::ZeroVector, TotalNavBounds, TileSizeInWorldUnits);
7017       Объявляет — FVector2D TileCenter2D = FVector2D(TileBox.GetCenter());
7018       Перебор — for (FVector2D SeedLocation : SeedLocations)
7020         Записывает в Element.SeedDistance значение FMath::Min(Element.SeedDistance, FVector2D::DistSquared(TileCenter2D, SeedLocation))
7025     Вызывает PendingDirtyTiles.Sort()
7028 Иначе
7028   Если (SortPendingTilesMethod == ENavigationSortPendingTilesMethod::SortByPriority)
7031     Вызывает PendingDirtyTiles.Sort([](const FPendingTileElement& A, const FPendingTileElement& B){ return A.SortingPriority < B.SortingPriority; })
7033     Вызывает UE_SUPPRESS(LogNavigation, VeryVerbose, { for (int32 Index = 0; Index < PendingDirtyTiles.Num(); Index++) { const FPendingTileElement& Element = PendingDirtyTiles[Index]; const FVector::FReal TileSizeInWorldUnits = Config.GetTileSizeUU(); const FBox TileBox = FRecastTileGenerator::CalculateTileBounds(Element.Coord.X, Element.Coord.Y, FVector::ZeroVector, TotalNavBounds, TileSizeInWorldUnits); const ARecastNavMesh* const OwnerNav = GetOwner(); UE_VLOG_BOX(OwnerNav, LogNavigation, VeryVerbose, TileBox, FColor::Silver, TEXT("Index: %i, Priority %u"), Index, uint32{EnumToUnderlyingType(Element.SortingPriority)}); } })
```

<a id="sym-1482328"></a>

## FRecastNavMeshGenerator::SortPendingBuildTiles::__anon859edb931002

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7031 · function

```
FRecastNavMeshGenerator::SortPendingBuildTiles::__anon859edb931002(const FPendingTileElement& A, const FPendingTileElement& B)
```

Лямбда AST · строки 7031–7031

```
7031 Захват лямбды — []
7031 Возвращает A.SortingPriority < B.SortingPriority
```

<a id="sym-1482329"></a>

## FRecastNavMeshGenerator::GetSeedLocations

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7047 · function

```
void FRecastNavMeshGenerator::GetSeedLocations(UWorld & World,TArray<FVector2D> & OutSeedLocations) const
```

AST · строки 7047–7059

```
7050 Цикл — for (FConstPlayerControllerIterator PlayerIt = World.GetPlayerControllerIterator(); PlayerIt; ++PlayerIt)
7052   Объявляет — APlayerController* PC = PlayerIt->Get();
7053   Если (PC && PC->GetPawn() != NULL)
7055     Объявляет — const FVector2D SeedLoc(PC->GetPawn()->GetActorLocation());
7056     Вызывает OutSeedLocations.Add(SeedLoc)
```

<a id="sym-1482330"></a>

## FRecastNavMeshGenerator::CreateTileGenerator

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7061 · function

```
TSharedRef<FRecastTileGenerator> FRecastNavMeshGenerator::CreateTileGenerator(const FIntPoint & Coord,const TArray<FBox> & DirtyAreas,const double PendingTileCreationTime)
```

AST · строки 7061–7066

```
7063 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_CreateTileGenerator)
7065 Возвращает ConstructTileGeneratorImpl<FRecastTileGenerator>(Coord, DirtyAreas, PendingTileCreationTime)
```

<a id="sym-1482331"></a>

## FRecastNavMeshGenerator::RemoveAllTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7068 · function

```
void FRecastNavMeshGenerator::RemoveAllTiles(TArray<FNavTileRef> & UpdatedTiles)
```

AST · строки 7068–7087

```
7070 Объявляет — const dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl() ? DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh() : nullptr;
7071 Если (!DetourMesh)
7073   Завершает вызов без значения
7079 Цикл — for (int32 i = 0; i < DetourMesh->getMaxTiles(); ++i)
7081   Объявляет — const dtMeshTile* Tile = DetourMesh->getTile(i);
7082   Если (Tile && Tile->header && Tile->dataSize > 0)
7084     Вызывает RemoveLayers(FIntPoint(Tile->header->x, Tile->header->y), UpdatedTiles)
```

<a id="sym-1482332"></a>

## FRecastNavMeshGenerator::RemoveLayers

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7089 · function

```
void FRecastNavMeshGenerator::RemoveLayers(const FIntPoint & Tile,TArray<FNavTileRef> & UpdatedTiles)
```

AST · строки 7089–7098

```
7091 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RemoveLayers)
7094 Вызывает UpdatedTiles.Append( RemoveTileLayersAndGetUpdatedTiles(Tile.X, Tile.Y) )
7097 Вызывает DestNavMesh->MarkEmptyTileCacheLayers(Tile.X, Tile.Y)
```

<a id="sym-1482333"></a>

## FRecastNavMeshGenerator::StoreCompressedTileCacheLayers

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7100 · function

```
void FRecastNavMeshGenerator::StoreCompressedTileCacheLayers(const FRecastTileGenerator & TileGenerator,int32 TileX,int32 TileY)
```

AST · строки 7100–7113

```
7102 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_StoringCompressedLayers)
7105 Если (TileGenerator.GetCompressedLayers().Num())
7107   Вызывает DestNavMesh->AddTileCacheLayers(TileX, TileY, TileGenerator.GetCompressedLayers())
7109 Иначе
7111   Вызывает DestNavMesh->MarkEmptyTileCacheLayers(TileX, TileY)
```

<a id="sym-1482334"></a>

## FRecastNavMeshGenerator::StoreDebugData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7116 · function

```
void FRecastNavMeshGenerator::StoreDebugData(const FRecastTileGenerator & TileGenerator,int32 TileX,int32 TileY)
```

AST · строки 7116–7119

```
7118 Вызывает DestNavMesh->AddTileDebugData(TileX, TileY, TileGenerator.GetDebugData())
```

<a id="sym-1482335"></a>

## FRecastNavMeshGenerator::ProcessTileTasksAsyncAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7123 · function

```
TArray<FNavTileRef> FRecastNavMeshGenerator::ProcessTileTasksAsyncAndGetUpdatedTiles(const int32 NumTasksToProcess)
```

AST · строки 7123–7223

```
7125 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_ProcessTileTasksAsync)
7126 Вызывает LLM_SCOPE(ELLMTag::NavigationRecast)
7128 Объявляет — TArray<FNavTileRef> UpdatedTiles;
7129 Объявляет — const bool bGeometryRebuildDisabled = IsGeometryRebuildDisabled(DestNavMesh);
7131 Объявляет — int32 NumProcessedTasks = 0;
7133 Цикл — for (int32 ElementIdx = PendingDirtyTiles.Num()-1; ElementIdx >= 0 && NumProcessedTasks < NumTasksToProcess; ElementIdx--)
7135   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_ProcessTileTasks_NewTasks)
7137   Объявляет — FPendingTileElement& PendingElement = PendingDirtyTiles[ElementIdx];
7138   Объявляет — TRunningTileElement<FRecastTileGeneratorWrapper> RunningElement(PendingElement.Coord);
7141   Если (!RunningDirtyTiles.Contains(RunningElement))
7144     Объявляет — TUniquePtr<FAsyncTask<FRecastTileGeneratorWrapper>> TileTask = MakeUnique<FAsyncTask<FRecastTileGeneratorWrapper>>(CreateTileGenerator(PendingElement.Coord, PendingElement.DirtyAreas, PendingElement.CreationTime));
7147     Если (TileTask->GetTask().TileGenerator->HasDataToBuild())
7149       Записывает в RunningElement.AsyncTask значение TileTask.Release()
7151       Если (!GNavmeshSynchronousTileGeneration)
7153         Вызывает RunningElement.AsyncTask->StartBackgroundTask()
7155       Иначе
7157         Вызывает RunningElement.AsyncTask->StartSynchronousTask()
7160       Объявляет — static int32 Count = 1;
7161       Вызывает UE_LOGF(LogNavigationDataBuild, VeryVerbose, "   Tile generation task #%i)", Count)
7162       Операция — Count++
7164       Вызывает RunningDirtyTiles.Add(RunningElement)
7166     Иначе
7166       Если (!bGeometryRebuildDisabled)
7168         Вызывает RemoveLayers(PendingElement.Coord, UpdatedTiles)
7172     Вызывает PendingDirtyTiles.RemoveAt(ElementIdx, EAllowShrinking::No)
7173     Операция — NumProcessedTasks++
7178 Если (NumProcessedTasks > 0 && PendingDirtyTiles.Num() == 0)
7180   Вызывает PendingDirtyTiles.Empty(64)
7184 Цикл — for (int32 Idx = RunningDirtyTiles.Num() - 1; Idx >=0; --Idx)
7186   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_ProcessTileTasks_FinishedTasks)
7188   Объявляет — TRunningTileElement<FRecastTileGeneratorWrapper>& Element = RunningDirtyTiles[Idx];
7189   Вызывает check(Element.AsyncTask)
7191   Если (Element.AsyncTask->IsDone())
7193     Объявляет — FRecastTileGenerator& TileGenerator = *(Element.AsyncTask->GetTask().TileGenerator);
7196     Если (!Element.bShouldDiscard)
7198       Объявляет — TArray<FNavTileRef> UpdatedTileRefs = AddGeneratedTilesAndGetUpdatedTiles(TileGenerator);
7199       Вызывает UpdatedTiles.Append(UpdatedTileRefs)
7201       Вызывает StoreCompressedTileCacheLayers(TileGenerator, Element.Coord.X, Element.Coord.Y)
7203       Ветка препроцессора — #if RECAST_INTERNAL_DEBUG_DATA
7204         Вызывает StoreDebugData(TileGenerator, Element.Coord.X, Element.Coord.Y)
7208     Вызывает TileGenerator.DumpSyncData()
7211     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_TileGeneratorRemoval)
7214     Операция — delete Element.AsyncTask
7215     Записывает в Element.AsyncTask значение nullptr
7217     Вызывает RunningDirtyTiles.RemoveAtSwap(Idx, EAllowShrinking::No)
7222 Возвращает UpdatedTiles
```

<a id="sym-1482336"></a>

## FRecastNavMeshGenerator::CreateTileGeneratorFromPendingElement

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7227 · function

```
TSharedRef<FRecastTileGenerator> FRecastNavMeshGenerator::CreateTileGeneratorFromPendingElement(FIntPoint & OutTileLocation,const int32 ForcedPendingTileIdx)
```

AST · строки 7227–7243

```
7229 Вызывает ensureMsgf(PendingDirtyTiles.Num() > 0, TEXT("Its an assumption of this function that PendingDirtyTiles.Num() > 0"))
7230 Вызывает ensureMsgf(ForcedPendingTileIdx == INDEX_NONE || PendingDirtyTiles.IsValidIndex(ForcedPendingTileIdx), TEXT("The pending tile index provided (%d) is invalid. There are %d pending dirty tiles"), ForcedPendingTileIdx, PendingDirtyTiles.Num())
7232 Объявляет — const int32 PendingItemIdx = ForcedPendingTileIdx == INDEX_NONE ? PendingDirtyTiles.Num() - 1 : ForcedPendingTileIdx;
7233 Объявляет — FPendingTileElement& PendingElement = PendingDirtyTiles[PendingItemIdx];
7235 Записывает в OutTileLocation.X значение PendingElement.Coord.X
7236 Записывает в OutTileLocation.Y значение PendingElement.Coord.Y
7238 Объявляет — TSharedRef<FRecastTileGenerator> TileGenerator = CreateTileGenerator(PendingElement.Coord, PendingElement.DirtyAreas, PendingElement.CreationTime);
7240 Вызывает PendingDirtyTiles.RemoveAt(PendingItemIdx, EAllowShrinking::No)
7242 Возвращает TileGenerator
```

<a id="sym-1482337"></a>

## FRecastNavMeshGenerator::ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7245 · function

```
TArray<FNavTileRef> FRecastNavMeshGenerator::ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles()
```

AST · строки 7245–7508

```
7247 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_ProcessTileTasksSyncTimeSliced)
7248 Вызывает CSV_SCOPED_TIMING_STAT(NAVREGEN, ProcessTileTasksSyncTimeSliced)
7249 Вызывает LLM_SCOPE(ELLMTag::NavigationRecast)
7251 Вызывает check(SyncTimeSlicedData.TimeSliceManager)
7253 Объявляет — TArray<FNavTileRef> UpdatedTiles;
7254 Объявляет — double TimeStartProcessingTileThisFrame = 0.;
7256 Объявляет — auto HasWorkToDo = [this](int32& OutNextPendingDirtyTileIndex) { OutNextPendingDirtyTileIndex = INDEX_NONE; if (SyncTimeSlicedData.TileGeneratorSync.IsValid()) { return true; } OutNextPendingDirtyTileIndex = GetNextPendingDirtyTileToBuild(); return OutNextPendingDirtyTileIndex != INDEX_NONE; };
7268 Объявляет — auto EndFunction = [&, this](bool bCalcTileRegenDuration, bool bStartedTimeSlice) { // Release memory, list could be quite big after map load if (PendingDirtyTiles.Num() == 0) { PendingDirtyTiles.Empty(64); } //this will only be true when we haven't finished generating this tile but are ending
		//the function and need to record the TileRegenDuration so far for the tile
		//being currently processed
		if (bCalcTileRegenDuration)
		{
			SyncTimeSlicedData.CurrentTileRegenDuration += (FPlatformTime::Seconds() - TimeStartProcessingTileThisFrame);
		}

		if (bStartedTimeSlice)
		{
			SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().EndTimeSliceAndAdjustDuration();
		}

#if ALLOW_TIME_SLICE_DEBUG
		// Reset the debug function to make sure the captured variables can't be used when invalid. // This is just bombproofing the code as TestTimeSliceFinished() should not be called until // ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles() is next called. SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().DebugResetLongTimeSliceFunction(); #endif // ALLOW_TIME_SLICE_DEBUG return UpdatedTiles; };
7299 Ветка препроцессора — #if ALLOW_TIME_SLICE_DEBUG
7300   Объявляет — auto DebugLongTileRegenFunction = [this](FName DebugSectionName, double Duration) { const FRecastTileGenerator* const TileGenerator = SyncTimeSlicedData.TileGeneratorSync.Get(); // This shouldn't trigger but its fairly easy during development to accidentaly call TestTimeSliceFinished() when TileGenerator == nullptr.
		if (ensure(TileGenerator))
		{
			const FVector Pos = SyncTimeSlicedData.TileGeneratorSync->GetTileBB().GetCenter();

			check(DestNavMesh);

			// I'd quite like to make this a Warning, but it would be too frequently logged as things stand. UE_LOGF(LogNavigation, Verbose, "Nav mesh data: %ls, tile at %d, %d, coordinate %f, %f, %f, section %ls is taking %f secs to partially regenerate!", *DestNavMesh->GetName(), TileGenerator->GetTileX(), TileGenerator->GetTileY(), Pos.X, Pos.Y, Pos.Z, *DebugSectionName.ToString(), Duration); UE_VLOG_BOX(DestNavMesh, LogNavigation, Verbose, TileGenerator->GetTileBB(), FColor::Red, TEXT("Nav mesh data : %s,  tile at %d, %d, section %s is taking %f secs to partially regenerate!"), *DestNavMesh->GetName(), TileGenerator->GetTileX(), TileGenerator->GetTileY(), *DebugSectionName.ToString(), Duration); } };
7317   Вызывает SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().DebugSetLongTimeSliceData(DebugLongTileRegenFunction, DestNavMesh->TimeSliceLongDurationDebug)
7320 Объявляет — int32 NextPendingDirtyTileIndex = INDEX_NONE;
7321 Объявляет — const bool bHadWorkToDo = HasWorkToDo(NextPendingDirtyTileIndex);
7324 Если (bHadWorkToDo)
7326   Вызывает SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().StartTimeSlice()
7328   Объявляет — const bool bGeometryRebuildDisabled = IsGeometryRebuildDisabled(DestNavMesh);
7331   Тело цикла — do
7333     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_ProcessTileTasks_NewTasks)
7335     Объявляет — FIntPoint TileLocation;
7336     Записывает в TimeStartProcessingTileThisFrame значение FPlatformTime::Seconds()
7338     Если (SyncTimeSlicedData.ProcessTileTasksSyncState == EProcessTileTasksSyncTimeSlicedState::Init)
7342       Если (!SyncTimeSlicedData.bNextTimeSliceRegenActive)
7344         Возвращает EndFunction(false /* bCalcTileRegenDuration */, bHadWorkToDo)
7347       Записывает в SyncTimeSlicedData.TileGeneratorSync значение CreateTileGeneratorFromPendingElement(TileLocation, NextPendingDirtyTileIndex)
7349       Вызывает check(SyncTimeSlicedData.TileGeneratorSync)
7351       Записывает в SyncTimeSlicedData.CurrentTileRegenDuration значение 0.
7353       Ветка препроцессора — #if !UE_BUILD_SHIPPING
7354         Записывает в SyncTimeSlicedData.TileRegenStartFrame значение GFrameCounter
7357       Если (SyncTimeSlicedData.TileGeneratorSync->HasDataToBuild())
7359         Записывает в SyncTimeSlicedData.ProcessTileTasksSyncState значение EProcessTileTasksSyncTimeSlicedState::DoWork
7361       Иначе
7363         Записывает в SyncTimeSlicedData.ProcessTileTasksSyncState значение EProcessTileTasksSyncTimeSlicedState::Finish
7365         Если (!bGeometryRebuildDisabled)
7367           Вызывает RemoveLayers(TileLocation, UpdatedTiles)
7371       Вызывает MARK_TIMESLICE_SECTION_DEBUG(SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer(), CreateTileGenerator)
7373       Если (SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished())
7375         Возвращает EndFunction(true /* bCalcTileRegenDuration */, bHadWorkToDo)
7378     Иначе
7380       Вызывает check(SyncTimeSlicedData.TileGeneratorSync)
7382       Записывает в TileLocation.X значение SyncTimeSlicedData.TileGeneratorSync->GetTileX()
7383       Записывает в TileLocation.Y значение SyncTimeSlicedData.TileGeneratorSync->GetTileY()
7386     Объявляет — FRecastTileGenerator& TileGeneratorRef = *SyncTimeSlicedData.TileGeneratorSync;
7388     Выбор ветви — switch (SyncTimeSlicedData.ProcessTileTasksSyncState)
7390       Ветка EProcessTileTasksSyncTimeSlicedState::Init
7393         Вызывает ensureMsgf(false, TEXT("This State should not be used here!"))
7395         Выходит из ближайшего цикла или switch — break;
7397       Ветка EProcessTileTasksSyncTimeSlicedState::DoWork
7399         Объявляет — const ETimeSliceWorkResult WorkResult = TileGeneratorRef.DoWorkTimeSliced();
7401         Если (WorkResult != ETimeSliceWorkResult::CallAgainNextTimeSlice)
7403           Записывает в SyncTimeSlicedData.ProcessTileTasksSyncState значение EProcessTileTasksSyncTimeSlicedState::AddGeneratedTiles
7406         Если (SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().IsTimeSliceFinishedCached())
7408           Возвращает EndFunction(true /* bCalcTileRegenDuration */, bHadWorkToDo)
7411       Ветка EProcessTileTasksSyncTimeSlicedState::AddGeneratedTiles
7413         Объявляет — const ETimeSliceWorkResult WorkResult = AddGeneratedTilesTimeSliced(TileGeneratorRef, SyncTimeSlicedData.UpdatedTilesCache);
7415         Если (WorkResult != ETimeSliceWorkResult::CallAgainNextTimeSlice)
7417           Записывает в SyncTimeSlicedData.ProcessTileTasksSyncState значение EProcessTileTasksSyncTimeSlicedState::StoreCompessedTileCacheLayers
7420         Если (SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().IsTimeSliceFinishedCached())
7422           Возвращает EndFunction(true /* bCalcTileRegenDuration */, bHadWorkToDo)
7425       Ветка EProcessTileTasksSyncTimeSlicedState::StoreCompessedTileCacheLayers
7427         Вызывает StoreCompressedTileCacheLayers(TileGeneratorRef, TileLocation.X, TileLocation.Y)
7430         Записывает в SyncTimeSlicedData.ProcessTileTasksSyncState значение EProcessTileTasksSyncTimeSlicedState::AppendUpdateTiles
7432       Ветка EProcessTileTasksSyncTimeSlicedState::AppendUpdateTiles
7434         Вызывает UpdatedTiles.Append(SyncTimeSlicedData.UpdatedTilesCache)
7435         Вызывает SyncTimeSlicedData.UpdatedTilesCache.Empty()
7438         Записывает в SyncTimeSlicedData.ProcessTileTasksSyncState значение EProcessTileTasksSyncTimeSlicedState::Finish
7440       Ветка EProcessTileTasksSyncTimeSlicedState::Finish
7443         Записывает в SyncTimeSlicedData.ProcessTileTasksSyncState значение EProcessTileTasksSyncTimeSlicedState::Init
7445         Обновляет SyncTimeSlicedData.CurrentTileRegenDuration операцией += с (FPlatformTime::Seconds() - TimeStartProcessingTileThisFrame)
7446         Ветка препроцессора — #if !UE_BUILD_SHIPPING
7447           Объявляет — const double TempRegenDuration = SyncTimeSlicedData.CurrentTileRegenDuration;
7450         Вызывает SyncTimeSlicedData.TimeSliceManager->PushTileRegenTime(SyncTimeSlicedData.CurrentTileRegenDuration)
7452         Записывает в SyncTimeSlicedData.CurrentTileRegenDuration значение 0.
7454         Ветка препроцессора — #if !UE_BUILD_SHIPPING
7455           Записывает в SyncTimeSlicedData.TileRegenEndFrame значение GFrameCounter
7457           Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
7458           Если (NavSys)
7460             Объявляет — const TSharedPtr<FRecastTileGenerator>& TileGenerator = SyncTimeSlicedData.TileGeneratorSync;
7461             Объявляет — const double WaitTime = (FPlatformTime::Seconds() - TileGenerator->TileCreationTime);
7462             Объявляет — const int32 NavDataIndex = NavSys->NavDataSet.Find(DestNavMesh);
7463             Вызывает SyncTimeSlicedData.TimeSliceManager->PushTileWaitTime(NavDataIndex, WaitTime)
7465             Вызывает UE_SUPPRESS(LogNavigationHistory, Log, { FTileHistoryData HistoryData; HistoryData.TileX = TileGenerator->TileX; HistoryData.TileY = TileGenerator->TileY; HistoryData.TileRegenTime = (float)TempRegenDuration; HistoryData.TileWaitTime = (float)WaitTime; HistoryData.StartRegenFrame = SyncTimeSlicedData.TileRegenStartFrame; HistoryData.EndRegenFrame = SyncTimeSlicedData.TileRegenEndFrame; SyncTimeSlicedData.TimeSliceManager->PushTileHistoryData(NavDataIndex, HistoryData); })
7479         Вызывает MARK_TIMESLICE_SECTION_DEBUG(SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer(), FinishTile)
7482         Объявляет — const bool bTimeSliceFinished = SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().TestTimeSliceFinished();
7486         Вызывает SyncTimeSlicedData.TileGeneratorSync.Reset()
7488         Если (bTimeSliceFinished)
7491           Возвращает EndFunction(false /* bCalcTileRegenDuration */, bHadWorkToDo)
7494         Выходит из ближайшего цикла или switch — break;
7495       Ветка default
7497         Вызывает ensureMsgf(false, TEXT("unhandled EProcessTileTasksSyncTimeSlicedState"))
7331   Условие продолжения — (HasWorkToDo(NextPendingDirtyTileIndex))
7507 Возвращает EndFunction(false /* bCalcTileRegenDuration */, bHadWorkToDo)
```

<a id="sym-1482338"></a>

## FRecastNavMeshGenerator::ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles::__anon859edb931102

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7257 · function

```
FRecastNavMeshGenerator::ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles::__anon859edb931102(int32& OutNextPendingDirtyTileIndex)
```

Лямбда AST · строки 7257–7266

```
7256 Захват лямбды — [this]
7258 Записывает в OutNextPendingDirtyTileIndex значение INDEX_NONE
7259 Если (SyncTimeSlicedData.TileGeneratorSync.IsValid())
7261   Возвращает true
7264 Записывает в OutNextPendingDirtyTileIndex значение GetNextPendingDirtyTileToBuild()
7265 Возвращает OutNextPendingDirtyTileIndex != INDEX_NONE
```

<a id="sym-1482339"></a>

## FRecastNavMeshGenerator::ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles::__anon859edb931202

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7269 · function

```
FRecastNavMeshGenerator::ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles::__anon859edb931202(bool bCalcTileRegenDuration, bool bStartedTimeSlice)
```

Лямбда AST · строки 7269–7297

```
7268 Захват лямбды — [&, this]
7271 Если (PendingDirtyTiles.Num() == 0)
7273   Вызывает PendingDirtyTiles.Empty(64)
7279 Если (bCalcTileRegenDuration)
7281   Обновляет SyncTimeSlicedData.CurrentTileRegenDuration операцией += с (FPlatformTime::Seconds() - TimeStartProcessingTileThisFrame)
7284 Если (bStartedTimeSlice)
7286   Вызывает SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().EndTimeSliceAndAdjustDuration()
7289 Ветка препроцессора — #if ALLOW_TIME_SLICE_DEBUG
7293   Вызывает SyncTimeSlicedData.TimeSliceManager->GetTimeSlicer().DebugResetLongTimeSliceFunction()
7296 Возвращает UpdatedTiles
```

<a id="sym-1482340"></a>

## FRecastNavMeshGenerator::ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles::__anon859edb931302

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7301 · function

```
FRecastNavMeshGenerator::ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles::__anon859edb931302(FName DebugSectionName, double Duration)
```

Лямбда AST · строки 7301–7315

```
7300 Захват лямбды — [this]
7302 Объявляет — const FRecastTileGenerator* const TileGenerator = SyncTimeSlicedData.TileGeneratorSync.Get();
7305 Если (ensure(TileGenerator))
7307   Объявляет — const FVector Pos = SyncTimeSlicedData.TileGeneratorSync->GetTileBB().GetCenter();
7309   Вызывает check(DestNavMesh)
7312   Вызывает UE_LOGF(LogNavigation, Verbose, "Nav mesh data: %ls, tile at %d, %d, coordinate %f, %f, %f, section %ls is taking %f secs to partially regenerate!", *DestNavMesh->GetName(), TileGenerator->GetTileX(), TileGenerator->GetTileY(), Pos.X, Pos.Y, Pos.Z, *DebugSectionName.ToString(), Duration)
7313   Вызывает UE_VLOG_BOX(DestNavMesh, LogNavigation, Verbose, TileGenerator->GetTileBB(), FColor::Red, TEXT("Nav mesh data : %s,  tile at %d, %d, section %s is taking %f secs to partially regenerate!"), *DestNavMesh->GetName(), TileGenerator->GetTileX(), TileGenerator->GetTileY(), *DebugSectionName.ToString(), Duration)
```

<a id="sym-1482341"></a>

## FRecastNavMeshGenerator::GetNextPendingDirtyTileToBuild

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7510 · function

```
int32 FRecastNavMeshGenerator::GetNextPendingDirtyTileToBuild() const
```

AST · строки 7510–7513

```
7512 Возвращает PendingDirtyTiles.IsEmpty() ? INDEX_NONE : PendingDirtyTiles.Num() - 1
```

<a id="sym-1482342"></a>

## FRecastNavMeshGenerator::ProcessTileTasksSyncAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7516 · function

```
TArray<FNavTileRef> FRecastNavMeshGenerator::ProcessTileTasksSyncAndGetUpdatedTiles(const int32 NumTasksToProcess)
```

AST · строки 7516–7558

```
7518 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_ProcessTileTasksSync)
7520 Объявляет — const bool bGeometryRebuildDisabled = IsGeometryRebuildDisabled(DestNavMesh);
7521 Объявляет — int32 NumProcessedTasks = 0;
7522 Объявляет — TArray<FNavTileRef> UpdatedTiles;
7523 Объявляет — FIntPoint TileLocation;
7526 Цикл с условием — while ((PendingDirtyTiles.Num() > 0 && NumProcessedTasks < NumTasksToProcess))
7528   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_ProcessTileTasks_NewTasks)
7530   Объявляет — TSharedRef<FRecastTileGenerator> TileGenerator = CreateTileGeneratorFromPendingElement(TileLocation);
7532   Объявляет — FRecastTileGenerator& TileGeneratorRef = *TileGenerator;
7535   Если (TileGeneratorRef.HasDataToBuild())
7537     Вызывает TileGeneratorRef.DoWork()
7539     Записывает в UpdatedTiles значение AddGeneratedTilesAndGetUpdatedTiles(TileGeneratorRef)
7541     Вызывает StoreCompressedTileCacheLayers(TileGeneratorRef, TileLocation.X, TileLocation.Y)
7543   Иначе
7543     Если (!bGeometryRebuildDisabled)
7545       Вызывает RemoveLayers(TileLocation, UpdatedTiles)
7548   Операция — NumProcessedTasks++
7552 Если (PendingDirtyTiles.Num() == 0)
7554   Вызывает PendingDirtyTiles.Empty(64)
7557 Возвращает UpdatedTiles
```

<a id="sym-1482343"></a>

## FRecastNavMeshGenerator::ProcessTileTasksAndGetUpdatedTiles

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7561 · function

```
TArray<FNavTileRef> FRecastNavMeshGenerator::ProcessTileTasksAndGetUpdatedTiles(const int32 NumTasksToProcess)
```

AST · строки 7561–7646

```
7563 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_ProcessTileTasks)
7565 Объявляет — const bool bHasTasksAtStart = GetNumRemaningBuildTasks() > 0;
7566 Объявляет — TArray<FNavTileRef> UpdatedTiles;
7568 Ветка препроцессора — #if RECAST_ASYNC_REBUILDING
7569   Записывает в UpdatedTiles значение ProcessTileTasksAsyncAndGetUpdatedTiles(NumTasksToProcess)
7570   Ветка препроцессора — #else
7571     Если (SyncTimeSlicedData.TimeSliceManager)
7574       Если (SyncTimeSlicedData.bTimeSliceRegenActive != SyncTimeSlicedData.bNextTimeSliceRegenActive)
7576         Если (!SyncTimeSlicedData.bTimeSliceRegenActive)
7578           Записывает в SyncTimeSlicedData.bTimeSliceRegenActive значение SyncTimeSlicedData.bNextTimeSliceRegenActive
7580         Иначе
7580           Если (!SyncTimeSlicedData.TileGeneratorSync.IsValid())
7582             Записывает в SyncTimeSlicedData.bTimeSliceRegenActive значение SyncTimeSlicedData.bNextTimeSliceRegenActive
7586     Иначе
7589       Записывает в SyncTimeSlicedData.bTimeSliceRegenActive значение false
7592     Если (SyncTimeSlicedData.bTimeSliceRegenActive)
7594       Записывает в UpdatedTiles значение ProcessTileTasksSyncTimeSlicedAndGetUpdatedTiles()
7596     Иначе
7598       Записывает в UpdatedTiles значение ProcessTileTasksSyncAndGetUpdatedTiles(NumTasksToProcess)
7602 Ветка препроцессора — #if WITH_NAVMESH_SEGMENT_LINKS
7603   Объявляет — const dtNavMesh* DetourMesh = DestNavMesh->GetRecastNavMeshImpl()->GetRecastMesh();
7604   Если (DetourMesh)
7606     Вызывает TilesPendingSegmentLinkConnections.Reserve(TilesPendingSegmentLinkConnections.Num() + UpdatedTiles.Num())
7607     Перебор — for (FNavTileRef TileRef : UpdatedTiles)
7609       Вызывает TilesPendingSegmentLinkConnections.Add(TileRef)
7615 Объявляет — const bool bHasTasksAtEnd = GetNumRemaningBuildTasks() > 0;
7616 Если (bHasTasksAtStart && !bHasTasksAtEnd)
7618   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_OnNavMeshGenerationFinished)
7620   Если (RebuildAllStartTime != 0)
7622     Вызывает UE_LOGF(LogNavigationDataBuild, Display, "   %s build time: %.2fs", __FUNCTION__, (FPlatformTime::Seconds() - RebuildAllStartTime))
7623     Записывает в RebuildAllStartTime значение 0
7626   Ветка препроцессора — #if WITH_NAVMESH_SEGMENT_LINKS
7627     Вызывает DestNavMesh->CreateSegmentLinkConnections(TilesPendingSegmentLinkConnections)
7628     Вызывает TilesPendingSegmentLinkConnections.Empty()
7631   Вызывает DestNavMesh->OnNavMeshGenerationFinished()
7634 Ветка препроцессора — #if !UE_BUILD_SHIPPING && OUTPUT_NAV_TILE_LAYER_COMPRESSION_DATA && FRAMEPRO_ENABLED
7636   Если (FFrameProProfiler::IsFrameProRecording())
7638     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_GetCompressedTileCacheSize)
7640     Объявляет — int32 TileCacheSize = DestNavMesh->GetCompressedTileCacheSize();
7642     Вызывает FPlatformMisc::CustomNamedStat("TotalTileCacheSize", static_cast<float>(TileCacheSize), "NavMesh", "Bytes")
7645 Возвращает UpdatedTiles
```

<a id="sym-1482344"></a>

## FRecastNavMeshGenerator::GetDebugGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7649 · function

```
void FRecastNavMeshGenerator::GetDebugGeometry(const FNavigationRelevantData & EncodedData,FNavDebugMeshData & DebugMeshData)
```

AST · строки 7649–7678

```
7651 Объявляет — const uint8* RawMemory = EncodedData.CollisionData.GetData();
7652 Если (RawMemory == nullptr)
7654   Завершает вызов без значения
7656 Объявляет — const FRecastGeometryCache::FHeader* HeaderInfo = reinterpret_cast<const FRecastGeometryCache::FHeader*>(RawMemory);
7657 Если (HeaderInfo->NumVerts == 0 || HeaderInfo->NumFaces == 0)
7659   Завершает вызов без значения
7662 Объявляет — const int32 HeaderSize = sizeof(FRecastGeometryCache);
7663 Объявляет — const int32 IndicesCount = HeaderInfo->NumFaces * 3;
7665 Вызывает DebugMeshData.Vertices.AddZeroed(HeaderInfo->NumVerts)
7666 Объявляет — FDynamicMeshVertex* DebugVert = DebugMeshData.Vertices.GetData();
7670 Объявляет — const FVector::FReal* VertCoord = reinterpret_cast<const FVector::FReal*>(RawMemory + HeaderSize);
7671 Цикл — for (int VertIndex = 0; VertIndex < HeaderInfo->NumVerts; ++VertIndex, ++DebugVert, VertCoord += 3)
7673   Операция — new (DebugVert) FDynamicMeshVertex((FVector3f)Recast2UnrealPoint(VertCoord))
7676 Вызывает DebugMeshData.Indices.AddZeroed(IndicesCount)
7677 Вызывает FMemory::Memcpy(DebugMeshData.Indices.GetData(), RawMemory + HeaderSize + HeaderInfo->NumVerts * 3 * sizeof(FVector::FReal), IndicesCount * sizeof(int32))
```

<a id="sym-1482345"></a>

## FRecastGeometryExport::ExportElementGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7681 · function

```
void FRecastGeometryExport::ExportElementGeometry(const FNavigationElement & InElement,FNavigationRelevantData & OutData)
```

AST · строки 7681–7692

```
7683 Объявляет — FRecastGeometryExport GeomExport(OutData);
7684 Вызывает RecastGeometryExport::ExportObject(InElement, GeomExport)
7686 Ветка препроцессора — #if !UE_BUILD_SHIPPING
7687   Вызывает RecastGeometryExport::ValidateGeometryExport(GeomExport)
7690 Вызывает RecastGeometryExport::ConvertCoordDataToRecast(GeomExport.VertexBuffer)
7691 Вызывает RecastGeometryExport::StoreCollisionCache(GeomExport)
```

<a id="sym-1482346"></a>

## FRecastGeometryExport::ExportVertexSoupGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7694 · function

```
void FRecastGeometryExport::ExportVertexSoupGeometry(const TArray<FVector> & InVerts,FNavigationRelevantData & OutData)
```

AST · строки 7694–7704

```
7696 Объявляет — FRecastGeometryExport GeomExport(OutData);
7697 Вызывает RecastGeometryExport::ExportVertexSoup(InVerts, GeomExport.VertexBuffer, GeomExport.IndexBuffer, GeomExport.Data->Bounds)
7699 Ветка препроцессора — #if !UE_BUILD_SHIPPING
7700   Вызывает RecastGeometryExport::ValidateGeometryExport(GeomExport)
7703 Вызывает RecastGeometryExport::StoreCollisionCache(GeomExport)
```

<a id="sym-1482347"></a>

## FRecastGeometryExport::ExportRigidBodyGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7706 · function

```
void FRecastGeometryExport::ExportRigidBodyGeometry(UBodySetup & InOutBodySetup,TNavStatArray<FVector> & OutVertexBuffer,TNavStatArray<int32> & OutIndexBuffer,FBox & OutBounds,const FTransform & LocalToWorld)
```

AST · строки 7706–7716

```
7708 Объявляет — TNavStatArray<FVector::FReal> VertCoords;
7709 Вызывает RecastGeometryExport::ExportRigidBodySetup(InOutBodySetup, VertCoords, OutIndexBuffer, OutBounds, LocalToWorld)
7711 Вызывает OutVertexBuffer.Reserve(OutVertexBuffer.Num() + (VertCoords.Num() / 3))
7712 Цикл — for (int32 i = 0; i < VertCoords.Num(); i += 3)
7714   Вызывает OutVertexBuffer.Add(FVector(VertCoords[i + 0], VertCoords[i + 1], VertCoords[i + 2]))
```

<a id="sym-1482348"></a>

## FRecastGeometryExport::ExportRigidBodyGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7718 · function

```
void FRecastGeometryExport::ExportRigidBodyGeometry(UBodySetup & InOutBodySetup,TNavStatArray<FVector> & OutTriMeshVertexBuffer,TNavStatArray<int32> & OutTriMeshIndexBuffer,TNavStatArray<FVector> & OutConvexVertexBuffer,TNavStatArray<int32> & OutConvexIndexBuffer,TNavStatArray<int32> & OutShapeBuffer,FBox & OutBounds,const FTransform & LocalToWorld)
```

AST · строки 7718–7743

```
7720 Вызывает InOutBodySetup.CreatePhysicsMeshes()
7722 Объявляет — TNavStatArray<FVector::FReal> VertCoords;
7723 Вызывает RecastGeometryExport::ExportRigidBodyTriMesh(InOutBodySetup, VertCoords, OutTriMeshIndexBuffer, OutBounds, LocalToWorld)
7725 Вызывает OutTriMeshVertexBuffer.Reserve(OutTriMeshVertexBuffer.Num() + (VertCoords.Num() / 3))
7726 Цикл — for (int32 i = 0; i < VertCoords.Num(); i += 3)
7728   Вызывает OutTriMeshVertexBuffer.Add(FVector(VertCoords[i + 0], VertCoords[i + 1], VertCoords[i + 2]))
7731 Объявляет — const int32 NumExistingVerts = OutConvexVertexBuffer.Num();
7732 Вызывает VertCoords.Reset()
7733 Вызывает RecastGeometryExport::ExportRigidBodyConvexElements(InOutBodySetup, VertCoords, OutConvexIndexBuffer, OutShapeBuffer, OutBounds, LocalToWorld)
7734 Вызывает RecastGeometryExport::ExportRigidBodyBoxElements(InOutBodySetup.AggGeom, VertCoords, OutConvexIndexBuffer, OutShapeBuffer, OutBounds, LocalToWorld, NumExistingVerts)
7735 Вызывает RecastGeometryExport::ExportRigidBodySphylElements(InOutBodySetup.AggGeom, VertCoords, OutConvexIndexBuffer, OutShapeBuffer, OutBounds, LocalToWorld, NumExistingVerts)
7736 Вызывает RecastGeometryExport::ExportRigidBodySphereElements(InOutBodySetup.AggGeom, VertCoords, OutConvexIndexBuffer, OutShapeBuffer, OutBounds, LocalToWorld, NumExistingVerts)
7738 Вызывает OutConvexVertexBuffer.Reserve(OutConvexVertexBuffer.Num() + (VertCoords.Num() / 3))
7739 Цикл — for (int32 i = 0; i < VertCoords.Num(); i += 3)
7741   Вызывает OutConvexVertexBuffer.Add(FVector(VertCoords[i + 0], VertCoords[i + 1], VertCoords[i + 2]))
```

<a id="sym-1482349"></a>

## FRecastGeometryExport::ExportAggregatedGeometry

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7745 · function

```
void FRecastGeometryExport::ExportAggregatedGeometry(const FKAggregateGeom & AggGeom,TNavStatArray<FVector> & OutConvexVertexBuffer,TNavStatArray<int32> & OutConvexIndexBuffer,TNavStatArray<int32> & OutShapeBuffer,FBox & OutBounds,const FTransform & LocalToWorld)
```

AST · строки 7745–7762

```
7747 Объявляет — TNavStatArray<FVector::FReal> VertCoords;
7748 Объявляет — const int32 NumExistingVerts = OutConvexVertexBuffer.Num();
7753 Вызывает RecastGeometryExport::ExportRigidBodyBoxElements(AggGeom, VertCoords, OutConvexIndexBuffer, OutShapeBuffer, OutBounds, LocalToWorld, NumExistingVerts)
7754 Вызывает RecastGeometryExport::ExportRigidBodySphylElements(AggGeom, VertCoords, OutConvexIndexBuffer, OutShapeBuffer, OutBounds, LocalToWorld, NumExistingVerts)
7755 Вызывает RecastGeometryExport::ExportRigidBodySphereElements(AggGeom, VertCoords, OutConvexIndexBuffer, OutShapeBuffer, OutBounds, LocalToWorld, NumExistingVerts)
7757 Вызывает OutConvexVertexBuffer.Reserve(OutConvexVertexBuffer.Num() + (VertCoords.Num() / 3))
7758 Цикл — for (int32 i = 0; i < VertCoords.Num(); i += 3)
7760   Вызывает OutConvexVertexBuffer.Add(FVector(VertCoords[i + 0], VertCoords[i + 1], VertCoords[i + 2]))
```

<a id="sym-1482350"></a>

## FRecastNavMeshGenerator::IsBuildInProgressCheckDirty

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7764 · function

```
bool FRecastNavMeshGenerator::IsBuildInProgressCheckDirty() const
```

AST · строки 7764–7769

```
7766 Возвращает RunningDirtyTiles.Num() || PendingDirtyTiles.Num() || SyncTimeSlicedData.TileGeneratorSync.IsValid()
```

<a id="sym-1482351"></a>

## FRecastNavMeshGenerator::GetTimeSliceData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7772 · function

```
bool FRecastNavMeshGenerator::GetTimeSliceData(int32 & OutNumRemainingBuildTasks,double & OutCurrentBuildTaskDuration) const
```

AST · строки 7772–7778

```
7775 Записывает в OutNumRemainingBuildTasks значение GetNumRemaningBuildTasksHelper()
7776 Записывает в OutCurrentBuildTaskDuration значение SyncTimeSlicedData.CurrentTileRegenDuration
7777 Возвращает SyncTimeSlicedData.bTimeSliceRegenActive
```

<a id="sym-1482352"></a>

## FRecastNavMeshGenerator::GetNumRemaningBuildTasks

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7781 · function

```
int32 FRecastNavMeshGenerator::GetNumRemaningBuildTasks() const
```

Возвращает результат GetNumRemaningBuildTasksHelper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7781–7784

```
7783 Возвращает GetNumRemaningBuildTasksHelper()
```

<a id="sym-1482353"></a>

## FRecastNavMeshGenerator::GetNumRunningBuildTasks

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7786 · function

```
int32 FRecastNavMeshGenerator::GetNumRunningBuildTasks() const
```

AST · строки 7786–7790

```
7788 Возвращает RunningDirtyTiles.Num() + (SyncTimeSlicedData.TileGeneratorSync.Get() ? 1 : 0)
```

<a id="sym-1482354"></a>

## FRecastNavMeshGenerator::GatherGeometryOnGameThread

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7792 · function

```
bool FRecastNavMeshGenerator::GatherGeometryOnGameThread() const
```

AST · строки 7792–7795

```
7794 Возвращает DestNavMesh == nullptr || DestNavMesh->ShouldGatherDataOnGameThread() == true
```

<a id="sym-1482355"></a>

## FRecastNavMeshGenerator::IsTimeSliceRegenActive

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7797 · function

```
bool FRecastNavMeshGenerator::IsTimeSliceRegenActive() const
```

AST · строки 7797–7800

```
7799 Возвращает SyncTimeSlicedData.bTimeSliceRegenActive
```

<a id="sym-1482356"></a>

## FRecastNavMeshGenerator::IsTileChanged

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7802 · function

```
bool FRecastNavMeshGenerator::IsTileChanged(const FNavTileRef InTileRef) const
```

AST · строки 7802–7818

```
7804 Ветка препроцессора — #if WITH_EDITOR
7806   Если (InTileRef.IsValid())
7808     Объявляет — FTileTimestamp TileTimestamp;
7809     Записывает в TileTimestamp.NavTileRef значение InTileRef
7810     Если (RecentlyBuiltTiles.Contains(TileTimestamp))
7812       Возвращает true
7817 Возвращает false
```

<a id="sym-1482357"></a>

## FRecastNavMeshGenerator::LogMemUsed

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7820 · function

```
uint32 FRecastNavMeshGenerator::LogMemUsed() const
```

AST · строки 7820–7837

```
7822 Вызывает UE_LOGF(LogNavigation, Display, "    FRecastNavMeshGenerator: self %llu", sizeof(FRecastNavMeshGenerator))
7824 Объявляет — uint32 GeneratorsMem = 0;
7825 Перебор — for (const TRunningTileElement<FRecastTileGeneratorWrapper>& Element : RunningDirtyTiles)
7827   Обновляет GeneratorsMem операцией += с Element.AsyncTask->GetTask().TileGenerator->UsedMemoryOnStartup
7828   Если (SyncTimeSlicedData.TileGeneratorSync.IsValid())
7830     Обновляет GeneratorsMem операцией += с SyncTimeSlicedData.TileGeneratorSync->UsedMemoryOnStartup
7834 Вызывает UE_LOGF(LogNavigation, Display, "    FRecastNavMeshGenerator: Total Generator\'s size %u, count %d", GeneratorsMem, RunningDirtyTiles.Num())
7836 Возвращает GeneratorsMem + sizeof(FRecastNavMeshGenerator) + PendingDirtyTiles.GetAllocatedSize() + RunningDirtyTiles.GetAllocatedSize()
```

<a id="sym-1482358"></a>

## FRecastNavMeshGenerator::GrabDebugSnapshot

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7840 · function

```
void FRecastNavMeshGenerator::GrabDebugSnapshot(struct FVisualLogEntry * Snapshot,const FBox & BoundingBox,const FName & CategoryName,ELogVerbosity::Type LogVerbosity) const
```

AST · строки 7840–7983

```
7842 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
7843 Объявляет — const FNavigationOctree* NavOctree = NavSys ? NavSys->GetNavOctree() : NULL;
7844 Если (Snapshot == nullptr)
7846   Завершает вызов без значения
7849 Если (NavOctree == NULL)
7851   Вызывает UE_LOGF(LogNavigation, Error, "Failed to vlog navigation data due to %ls being NULL", NavSys == NULL ? TEXT("NavigationSystem") : TEXT("NavOctree"))
7852   Завершает вызов без значения
7855 Объявляет — ELogVerbosity::Type NavAreaVerbosity = FMath::Clamp(ELogVerbosity::Type(LogVerbosity + 1), ELogVerbosity::NoLogging, ELogVerbosity::VeryVerbose);
7857 Цикл — for (int32 Index = 0; Index < NavSys->NavDataSet.Num(); ++Index)
7859   Объявляет — TArray<FVector> CoordBuffer;
7860   Объявляет — TArray<int32> Indices;
7861   Объявляет — TNavStatArray<FVector> Faces;
7862   Объявляет — const ARecastNavMesh* NavData = Cast<const ARecastNavMesh>(NavSys->NavDataSet[Index]);
7863   Если (NavData)
7865     Объявляет — const bool bUseVirtualGeometryFilteringAndDirtying = NavData->bUseVirtualGeometryFilteringAndDirtying;
7867     Вызывает NavOctree->FindElementsWithBoundsTest(BoundingBox, [this, NavData, &Indices, &CoordBuffer, Snapshot, &CategoryName, LogVerbosity, NavAreaVerbosity, bUseVirtualGeometryFilteringAndDirtying](const FNavigationOctreeElement& Element) { const bool bExportGeometry = Element.Data->HasGeometry() && ( bUseVirtualGeometryFilteringAndDirtying ? ShouldGenerateGeometryForOctreeElement(Element, NavData->GetConfig()) : Element.ShouldUseGeometry(NavData->GetConfig()) ); TArray<FTransform> InstanceTransforms; Element.Data->NavDataPerInstanceTransformDelegate.ExecuteIfBound(Element.Bounds.GetBox(), InstanceTransforms); if (bExportGeometry && Element.Data->CollisionData.Num()) { FRecastGeometryCache CachedGeometry(Element.Data->CollisionData.GetData()); const uint32 NumIndices = CachedGeometry.Header.NumFaces * 3; Indices.SetNum(NumIndices, EAllowShrinking::No); for (uint32 IndicesIdx = 0; IndicesIdx < NumIndices; ++IndicesIdx) { Indices[IndicesIdx] = CachedGeometry.Indices[IndicesIdx]; } auto AddElementFunc = [&](const FTransform& Transform) { const uint32 NumVerts = CachedGeometry.Header.NumVerts; CoordBuffer.Reset(NumVerts); for (uint32 VertIdx = 0; VertIdx < NumVerts * 3; VertIdx += 3) { CoordBuffer.Add(Transform.TransformPosition(Recast2UnrealPoint(&CachedGeometry.Verts[VertIdx]))); } Snapshot->AddMesh(CoordBuffer, Indices, CategoryName, LogVerbosity, FColorList::LightGrey.WithAlpha(255)); }; if (InstanceTransforms.Num() == 0) { AddElementFunc(FTransform::Identity); } for (const FTransform& InstanceTransform : InstanceTransforms) { AddElementFunc(InstanceTransform); } } else { TArray<FVector> Verts; for (const FAreaNavModifier& AreaMod : Element.Data->Modifiers.GetAreas()) { ENavigationShapeType::Type ShapeType = AreaMod.GetShapeType(); if (ShapeType == ENavigationShapeType::Unknown) { continue; } const int32 AreaId = NavData->GetAreaID(AreaMod.GetAreaClass()); const UClass* AreaClass = NavData->GetAreaClass(AreaId); const UNavArea* DefArea = AreaClass ? ((UClass*)AreaClass)->GetDefaultObject<UNavArea>() : nullptr; const FColor PolygonColor = AreaClass != FNavigationSystem::GetDefaultWalkableArea() ? (DefArea ? DefArea->DrawColor : NavData->GetConfig().Color) : FColorList::Cyan; if (ShapeType == ENavigationShapeType::Box) { FBoxNavAreaData Box; AreaMod.GetBox(Box); Snapshot->AddBox(FBox::BuildAABB(Box.Origin, Box.Extent), FMatrix::Identity, CategoryName, NavAreaVerbosity, PolygonColor.WithAlpha(255)); } else if (ShapeType == ENavigationShapeType::Cylinder) { FCylinderNavAreaData Cylinder; AreaMod.GetCylinder(Cylinder); Snapshot->AddCylinder(Cylinder.Origin, Cylinder.Origin + FVector(0, 0, Cylinder.Height), Cylinder.Radius, CategoryName, NavAreaVerbosity, PolygonColor.WithAlpha(255)); } else if (ShapeType == ENavigationShapeType::Convex || ShapeType == ENavigationShapeType::InstancedConvex) { auto AddElementFunc = [&](const FConvexNavAreaData& InConvexNavAreaData) { Verts.Reset(); const TArray<FVector> Points = UE::LWC::ConvertArrayType<FVector>(InConvexNavAreaData.Points); GrowConvexHull(NavData->AgentRadius, Points, Verts); if (Verts.Num()) { const float CellHeight = NavData->GetCellHeight(ENavigationDataResolution::Default); Snapshot->AddPulledConvex( Verts, InConvexNavAreaData.MinZ - CellHeight, InConvexNavAreaData.MaxZ + CellHeight, CategoryName, NavAreaVerbosity, PolygonColor.WithAlpha(255)); } }; if (ShapeType == ENavigationShapeType::Convex) { FConvexNavAreaData Convex; AreaMod.GetConvex(Convex); AddElementFunc(Convex); } else // ShapeType == ENavigationShapeType::InstancedConvex { for (const FTransform& InstanceTransform : InstanceTransforms) { FConvexNavAreaData Convex; AreaMod.GetPerInstanceConvex(InstanceTransform, Convex); AddElementFunc(Convex); } } } } } })
```

<a id="sym-1482359"></a>

## FRecastNavMeshGenerator::GrabDebugSnapshot::__anon859edb931402

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7869 · function

```
FRecastNavMeshGenerator::GrabDebugSnapshot::__anon859edb931402(const FNavigationOctreeElement& Element)
```

Лямбда AST · строки 7869–7979

```
7868 Захват лямбды — [this, NavData, &Indices, &CoordBuffer, Snapshot, &CategoryName, LogVerbosity, NavAreaVerbosity, bUseVirtualGeometryFilteringAndDirtying]
7870 Объявляет — const bool bExportGeometry = Element.Data->HasGeometry() && ( bUseVirtualGeometryFilteringAndDirtying ? ShouldGenerateGeometryForOctreeElement(Element, NavData->GetConfig()) : Element.ShouldUseGeometry(NavData->GetConfig()) );
7876 Объявляет — TArray<FTransform> InstanceTransforms;
7877 Вызывает Element.Data->NavDataPerInstanceTransformDelegate.ExecuteIfBound(Element.Bounds.GetBox(), InstanceTransforms)
7879 Если (bExportGeometry && Element.Data->CollisionData.Num())
7881   Объявляет — FRecastGeometryCache CachedGeometry(Element.Data->CollisionData.GetData());
7883   Объявляет — const uint32 NumIndices = CachedGeometry.Header.NumFaces * 3;
7884   Вызывает Indices.SetNum(NumIndices, EAllowShrinking::No)
7885   Цикл — for (uint32 IndicesIdx = 0; IndicesIdx < NumIndices; ++IndicesIdx)
7887     Записывает в Indices[IndicesIdx] значение CachedGeometry.Indices[IndicesIdx]
7890   Объявляет — auto AddElementFunc = [&](const FTransform& Transform) { const uint32 NumVerts = CachedGeometry.Header.NumVerts; CoordBuffer.Reset(NumVerts); for (uint32 VertIdx = 0; VertIdx < NumVerts * 3; VertIdx += 3) { CoordBuffer.Add(Transform.TransformPosition(Recast2UnrealPoint(&CachedGeometry.Verts[VertIdx]))); } Snapshot->AddMesh(CoordBuffer, Indices, CategoryName, LogVerbosity, FColorList::LightGrey.WithAlpha(255)); };
7902   Если (InstanceTransforms.Num() == 0)
7904     Вызывает AddElementFunc(FTransform::Identity)
7906   Перебор — for (const FTransform& InstanceTransform : InstanceTransforms)
7908     Вызывает AddElementFunc(InstanceTransform)
7911 Иначе
7913   Объявляет — TArray<FVector> Verts;
7914   Перебор — for (const FAreaNavModifier& AreaMod : Element.Data->Modifiers.GetAreas())
7916     Объявляет — ENavigationShapeType::Type ShapeType = AreaMod.GetShapeType();
7917     Если (ShapeType == ENavigationShapeType::Unknown)
7919       Переходит к следующей итерации — continue;
7922     Объявляет — const int32 AreaId = NavData->GetAreaID(AreaMod.GetAreaClass());
7923     Объявляет — const UClass* AreaClass = NavData->GetAreaClass(AreaId);
7924     Объявляет — const UNavArea* DefArea = AreaClass ? ((UClass*)AreaClass)->GetDefaultObject<UNavArea>() : nullptr;
7925     Объявляет — const FColor PolygonColor = AreaClass != FNavigationSystem::GetDefaultWalkableArea() ? (DefArea ? DefArea->DrawColor : NavData->GetConfig().Color) : FColorList::Cyan;
7927     Если (ShapeType == ENavigationShapeType::Box)
7929       Объявляет — FBoxNavAreaData Box;
7930       Вызывает AreaMod.GetBox(Box)
7932       Вызывает Snapshot->AddBox(FBox::BuildAABB(Box.Origin, Box.Extent), FMatrix::Identity, CategoryName, NavAreaVerbosity, PolygonColor.WithAlpha(255))
7934     Иначе
7934       Если (ShapeType == ENavigationShapeType::Cylinder)
7936         Объявляет — FCylinderNavAreaData Cylinder;
7937         Вызывает AreaMod.GetCylinder(Cylinder)
7939         Вызывает Snapshot->AddCylinder(Cylinder.Origin, Cylinder.Origin + FVector(0, 0, Cylinder.Height), Cylinder.Radius, CategoryName, NavAreaVerbosity, PolygonColor.WithAlpha(255))
7941       Иначе
7941         Если (ShapeType == ENavigationShapeType::Convex || ShapeType == ENavigationShapeType::InstancedConvex)
7943           Объявляет — auto AddElementFunc = [&](const FConvexNavAreaData& InConvexNavAreaData) { Verts.Reset(); const TArray<FVector> Points = UE::LWC::ConvertArrayType<FVector>(InConvexNavAreaData.Points); GrowConvexHull(NavData->AgentRadius, Points, Verts); if (Verts.Num()) { const float CellHeight = NavData->GetCellHeight(ENavigationDataResolution::Default); Snapshot->AddPulledConvex( Verts, InConvexNavAreaData.MinZ - CellHeight, InConvexNavAreaData.MaxZ + CellHeight, CategoryName, NavAreaVerbosity, PolygonColor.WithAlpha(255)); } };
7961           Если (ShapeType == ENavigationShapeType::Convex)
7963             Объявляет — FConvexNavAreaData Convex;
7964             Вызывает AreaMod.GetConvex(Convex)
7965             Вызывает AddElementFunc(Convex)
7967           Иначе
7969             Перебор — for (const FTransform& InstanceTransform : InstanceTransforms)
7971               Объявляет — FConvexNavAreaData Convex;
7972               Вызывает AreaMod.GetPerInstanceConvex(InstanceTransform, Convex)
7973               Вызывает AddElementFunc(Convex)
```

<a id="sym-1482360"></a>

## FRecastNavMeshGenerator::GrabDebugSnapshot::__anon859edb931402::__anon859edb931502

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7891 · function

```
FRecastNavMeshGenerator::GrabDebugSnapshot::__anon859edb931402::__anon859edb931502(const FTransform& Transform)
```

Лямбда AST · строки 7891–7900

```
7890 Захват лямбды — [&]
7892 Объявляет — const uint32 NumVerts = CachedGeometry.Header.NumVerts;
7893 Вызывает CoordBuffer.Reset(NumVerts)
7894 Цикл — for (uint32 VertIdx = 0; VertIdx < NumVerts * 3; VertIdx += 3)
7896   Вызывает CoordBuffer.Add(Transform.TransformPosition(Recast2UnrealPoint(&CachedGeometry.Verts[VertIdx])))
7899 Вызывает Snapshot->AddMesh(CoordBuffer, Indices, CategoryName, LogVerbosity, FColorList::LightGrey.WithAlpha(255))
```

<a id="sym-1482361"></a>

## FRecastNavMeshGenerator::GrabDebugSnapshot::__anon859edb931402::__anon859edb931602

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7944 · function

```
FRecastNavMeshGenerator::GrabDebugSnapshot::__anon859edb931402::__anon859edb931602(const FConvexNavAreaData& InConvexNavAreaData)
```

Лямбда AST · строки 7944–7959

```
7943 Захват лямбды — [&]
7945 Вызывает Verts.Reset()
7947 Объявляет — const TArray<FVector> Points = UE::LWC::ConvertArrayType<FVector>(InConvexNavAreaData.Points);
7948 Вызывает GrowConvexHull(NavData->AgentRadius, Points, Verts)
7950 Если (Verts.Num())
7952   Объявляет — const float CellHeight = NavData->GetCellHeight(ENavigationDataResolution::Default);
7953   Вызывает Snapshot->AddPulledConvex( Verts, InConvexNavAreaData.MinZ - CellHeight, InConvexNavAreaData.MaxZ + CellHeight, CategoryName, NavAreaVerbosity, PolygonColor.WithAlpha(255))
```

<a id="sym-1482362"></a>

## FRecastNavMeshGenerator::ExportNavigationData

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 7987 · function

```
void FRecastNavMeshGenerator::ExportNavigationData(const FString & FileName) const
```

AST · строки 7987–8233

```
7989 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
7990 Объявляет — const FNavigationOctree* NavOctree = NavSys ? NavSys->GetNavOctree() : NULL;
7991 Если (NavOctree == NULL)
7993   Вызывает UE_LOGF(LogNavigation, Error, "Failed to export navigation data due to %ls being NULL", NavSys == NULL ? TEXT("NavigationSystem") : TEXT("NavOctree"))
7994   Завершает вызов без значения
7997 Объявляет — const double StartExportTime = FPlatformTime::Seconds();
7999 Объявляет — FString CurrentTimeStr = FDateTime::Now().ToString();
8000 Цикл — for (int32 Index = 0; Index < NavSys->NavDataSet.Num(); ++Index)
8003   Объявляет — TNavStatArray<FVector::FReal> CoordBuffer;
8004   Объявляет — TNavStatArray<int32> IndexBuffer;
8005   Объявляет — const ARecastNavMesh* NavData = Cast<const ARecastNavMesh>(NavSys->NavDataSet[Index]);
8006   Если (NavData)
8008     Объявляет — const bool bUseVirtualGeometryFilteringAndDirtying = NavData->bUseVirtualGeometryFilteringAndDirtying;
8010     Операция — struct FAreaExportData { FConvexNavAreaData Convex; uint8 AreaId; }
8015     Объявляет — TArray<FAreaExportData> AreaExport;
8017     Вызывает NavOctree->FindElementsWithBoundsTest(TotalNavBounds, [this, NavData, &IndexBuffer, &CoordBuffer, &AreaExport, bUseVirtualGeometryFilteringAndDirtying](const FNavigationOctreeElement& Element) { const bool bExportGeometry = Element.Data->HasGeometry() && ( bUseVirtualGeometryFilteringAndDirtying ? ShouldGenerateGeometryForOctreeElement(Element, NavData->GetConfig()) : Element.ShouldUseGeometry(NavData->GetConfig()) ); TArray<FTransform> InstanceTransforms; Element.Data->NavDataPerInstanceTransformDelegate.ExecuteIfBound(Element.Bounds.GetBox(), InstanceTransforms); if (bExportGeometry && Element.Data->CollisionData.Num()) { const int32 NumInstances = FMath::Max(InstanceTransforms.Num(), 1); FRecastGeometryCache CachedGeometry(Element.Data->CollisionData.GetData()); IndexBuffer.Reserve( IndexBuffer.Num() + (CachedGeometry.Header.NumFaces * 3 ) * NumInstances ); CoordBuffer.Reserve( CoordBuffer.Num() + (CachedGeometry.Header.NumVerts * 3 ) * NumInstances ); if (InstanceTransforms.Num() == 0) { for (int32 i = 0; i < CachedGeometry.Header.NumFaces * 3; i++) { IndexBuffer.Add(CachedGeometry.Indices[i] + CoordBuffer.Num() / 3); } for (int32 i = 0; i < CachedGeometry.Header.NumVerts * 3; i++) { CoordBuffer.Add(CachedGeometry.Verts[i]); } } for (const FTransform& InstanceTransform : InstanceTransforms) { for (int32 i = 0; i < CachedGeometry.Header.NumFaces * 3; i++) { IndexBuffer.Add(CachedGeometry.Indices[i] + CoordBuffer.Num() / 3); } FMatrix LocalToRecastWorld = InstanceTransform.ToMatrixWithScale()*Unreal2RecastMatrix(); for (int32 i = 0; i < CachedGeometry.Header.NumVerts * 3; i += 3) { // collision cache stores coordinates in recast space, convert them to unreal and transform to recast world space FVector WorldRecastCoord = LocalToRecastWorld.TransformPosition(Recast2UnrealPoint(&CachedGeometry.Verts[i])); CoordBuffer.Add(WorldRecastCoord.X); CoordBuffer.Add(WorldRecastCoord.Y); CoordBuffer.Add(WorldRecastCoord.Z); } } } else { for (const FAreaNavModifier& AreaMod : Element.Data->Modifiers.GetAreas()) { ENavigationShapeType::Type ShapeType = AreaMod.GetShapeType(); if (ShapeType == ENavigationShapeType::Convex || ShapeType == ENavigationShapeType::InstancedConvex) { FAreaExportData ExportInfo; const int32 AreaId = NavData->GetAreaID(AreaMod.GetAreaClass()); ExportInfo.AreaId = AreaId != INDEX_NONE ? IntCastChecked<uint8>(AreaId) : INDEX_NONE; auto AddAreaExportDataFunc = [&](const FConvexNavAreaData& InConvexNavAreaData) { TArray<FVector> ConvexVerts; const TArray<FVector> Points = UE::LWC::ConvertArrayType<FVector>(ExportInfo.Convex.Points); GrowConvexHull(NavData->AgentRadius, Points, ConvexVerts); if (ConvexVerts.Num()) { const float CellHeight = NavData->GetCellHeight(ENavigationDataResolution::Default); ExportInfo.Convex.MinZ -= CellHeight; ExportInfo.Convex.MaxZ += CellHeight; ExportInfo.Convex.Points = UE::LWC::ConvertArrayType<FVector>(ConvexVerts); AreaExport.Add(ExportInfo); } }; if (ShapeType == ENavigationShapeType::Convex) { AreaMod.GetConvex(ExportInfo.Convex); AddAreaExportDataFunc(ExportInfo.Convex); } else // ShapeType == ENavigationShapeType::InstancedConvex { for (const FTransform& InstanceTransform : InstanceTransforms) { AreaMod.GetPerInstanceConvex(InstanceTransform, ExportInfo.Convex); AddAreaExportDataFunc(ExportInfo.Convex); } } } } } })
8115     Объявляет — UWorld* NavigationWorld = GetWorld();
8116     Цикл — for (int32 LevelIndex = 0; LevelIndex < NavigationWorld->GetNumLevels(); ++LevelIndex)
8118       Объявляет — const ULevel* const Level = NavigationWorld->GetLevel(LevelIndex);
8119       Если (Level == NULL)
8121         Переходит к следующей итерации — continue;
8124       Объявляет — const TArray<FVector>* LevelGeom = Level->GetStaticNavigableGeometry();
8125       Если (LevelGeom != NULL && LevelGeom->Num() > 0)
8127         Объявляет — TNavStatArray<FVector> Verts;
8128         Объявляет — TNavStatArray<int32> Faces;
8130         Вызывает RecastGeometryExport::TransformVertexSoupToRecast(*LevelGeom, Verts, Faces)
8132         Вызывает IndexBuffer.Reserve( IndexBuffer.Num() + Faces.Num() )
8133         Вызывает CoordBuffer.Reserve( CoordBuffer.Num() + Verts.Num() * 3)
8134         Цикл — for (int32 i = 0; i < Faces.Num(); i++)
8136           Вызывает IndexBuffer.Add(Faces[i] + CoordBuffer.Num() / 3)
8138         Цикл — for (int32 i = 0; i < Verts.Num(); i++)
8140           Вызывает CoordBuffer.Add(Verts[i].X)
8141           Вызывает CoordBuffer.Add(Verts[i].Y)
8142           Вызывает CoordBuffer.Add(Verts[i].Z)
8148     Объявляет — FString AreaExportStr;
8149     Цикл — for (int32 i = 0; i < AreaExport.Num(); i++)
8151       Объявляет — const FAreaExportData& ExportInfo = AreaExport[i];
8152       Обновляет AreaExportStr операцией += с FString::Printf(TEXT("\nAE %d %d %f %f\n"), ExportInfo.AreaId, ExportInfo.Convex.Points.Num(), ExportInfo.Convex.MinZ, ExportInfo.Convex.MaxZ)
8155       Цикл — for (int32 iv = 0; iv < ExportInfo.Convex.Points.Num(); iv++)
8157         Объявляет — FVector Pt = Unreal2RecastPoint(ExportInfo.Convex.Points[iv]);
8158         Обновляет AreaExportStr операцией += с FString::Printf(TEXT("Av %f %f %f\n"), Pt.X, Pt.Y, Pt.Z)
8162     Объявляет — FString AdditionalData;
8164     Если (AreaExport.Num())
8166       Обновляет AdditionalData операцией += с "# Area export\n"
8167       Обновляет AdditionalData операцией += с AreaExportStr
8168       Обновляет AdditionalData операцией += с "\n"
8171     Обновляет AdditionalData операцией += с "# RecastDemo specific data\n"
8172     Ветка препроцессора — #if 0
8174       Объявляет — const FVector Center = Unreal2RecastPoint(NavData->GetBounds().GetCenter());
8175       Объявляет — FVector Extent = FVector(NavData->GetBounds().GetExtent());
8176       Записывает в Extent значение FVector(Extent.X, Extent.Z, Extent.Y)
8177       Ветка препроцессора — #else
8179         Объявляет — FBox RCNavBounds = Unreal2RecastBox(TotalNavBounds);
8180         Объявляет — const FVector Center = RCNavBounds.GetCenter();
8181         Объявляет — const FVector Extent = RCNavBounds.GetExtent();
8183     Объявляет — const FBox Box = FBox::BuildAABB(Center, Extent);
8184     Обновляет AdditionalData операцией += с FString::Printf( TEXT("rd_bbox %7.7f %7.7f %7.7f %7.7f %7.7f %7.7f\n"), Box.Min.X, Box.Min.Y, Box.Min.Z, Box.Max.X, Box.Max.Y, Box.Max.Z )
8190     Объявляет — const FRecastNavMeshGenerator* CurrentGen = static_cast<const FRecastNavMeshGenerator*>(NavData->GetGenerator());
8191     Вызывает check(CurrentGen)
8192     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# AgentHeight\n"))
8193     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_agh %5.5f\n"), CurrentGen->Config.AgentHeight)
8194     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# AgentRadius\n"))
8195     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_agr %5.5f\n"), CurrentGen->Config.AgentRadius)
8197     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# Cell Size\n"))
8198     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_cs %5.5f\n"), CurrentGen->Config.cs)
8199     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# Cell Height\n"))
8200     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_ch %5.5f\n"), CurrentGen->Config.ch)
8202     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# Agent max climb\n"))
8203     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_amc %d\n"), (int)CurrentGen->Config.AgentMaxClimb)
8204     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# Agent max slope\n"))
8205     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_ams %5.5f\n"), CurrentGen->Config.walkableSlopeAngle)
8207     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# Region min size\n"))
8208     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_rmis %d\n"), (uint32)FMath::Sqrt(static_cast<float>(CurrentGen->Config.minRegionArea)))
8209     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# Region merge size\n"))
8210     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_rmas %d\n"), (uint32)FMath::Sqrt(static_cast<float>(CurrentGen->Config.mergeRegionArea)))
8212     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# Max edge len\n"))
8213     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_mel %d\n"), CurrentGen->Config.maxEdgeLen)
8215     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# Perform Voxel Filtering\n"))
8216     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_pvf %d\n"), CurrentGen->Config.bPerformVoxelFiltering)
8217     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# Generate Detailed Mesh\n"))
8218     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_gdm %d\n"), CurrentGen->Config.bGenerateDetailedMesh)
8219     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# MaxPolysPerTile\n"))
8220     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_mppt %d\n"), CurrentGen->Config.MaxPolysPerTile)
8221     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# maxVertsPerPoly\n"))
8222     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_mvpp %d\n"), CurrentGen->Config.maxVertsPerPoly)
8223     Обновляет AdditionalData операцией += с FString::Printf(TEXT("# Tile size\n"))
8224     Обновляет AdditionalData операцией += с FString::Printf(TEXT("rd_ts %d\n"), CurrentGen->Config.tileSize)
8226     Обновляет AdditionalData операцией += с FString::Printf(TEXT("\n"))
8228     Объявляет — const FString FilePathName = FileName + FString::Printf(TEXT("_NavDataSet%d_%s.obj"), Index, *CurrentTimeStr) ;
8229     Вызывает ExportGeomToOBJFile(FilePathName, CoordBuffer, IndexBuffer, AdditionalData)
8232 Вызывает UE_LOGF(LogNavigation, Log, "ExportNavigation time: %.3f sec .", FPlatformTime::Seconds() - StartExportTime)
```

<a id="sym-1482363"></a>

## FRecastNavMeshGenerator::ExportNavigationData::__anon859edb931702

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 8019 · function

```
FRecastNavMeshGenerator::ExportNavigationData::__anon859edb931702(const FNavigationOctreeElement& Element)
```

Лямбда AST · строки 8019–8113

```
8018 Захват лямбды — [this, NavData, &IndexBuffer, &CoordBuffer, &AreaExport, bUseVirtualGeometryFilteringAndDirtying]
8020 Объявляет — const bool bExportGeometry = Element.Data->HasGeometry() && ( bUseVirtualGeometryFilteringAndDirtying ? ShouldGenerateGeometryForOctreeElement(Element, NavData->GetConfig()) : Element.ShouldUseGeometry(NavData->GetConfig()) );
8026 Объявляет — TArray<FTransform> InstanceTransforms;
8027 Вызывает Element.Data->NavDataPerInstanceTransformDelegate.ExecuteIfBound(Element.Bounds.GetBox(), InstanceTransforms)
8029 Если (bExportGeometry && Element.Data->CollisionData.Num())
8031   Объявляет — const int32 NumInstances = FMath::Max(InstanceTransforms.Num(), 1);
8032   Объявляет — FRecastGeometryCache CachedGeometry(Element.Data->CollisionData.GetData());
8033   Вызывает IndexBuffer.Reserve( IndexBuffer.Num() + (CachedGeometry.Header.NumFaces * 3 ) * NumInstances )
8034   Вызывает CoordBuffer.Reserve( CoordBuffer.Num() + (CachedGeometry.Header.NumVerts * 3 ) * NumInstances )
8036   Если (InstanceTransforms.Num() == 0)
8038     Цикл — for (int32 i = 0; i < CachedGeometry.Header.NumFaces * 3; i++)
8040       Вызывает IndexBuffer.Add(CachedGeometry.Indices[i] + CoordBuffer.Num() / 3)
8042     Цикл — for (int32 i = 0; i < CachedGeometry.Header.NumVerts * 3; i++)
8044       Вызывает CoordBuffer.Add(CachedGeometry.Verts[i])
8047   Перебор — for (const FTransform& InstanceTransform : InstanceTransforms)
8049     Цикл — for (int32 i = 0; i < CachedGeometry.Header.NumFaces * 3; i++)
8051       Вызывает IndexBuffer.Add(CachedGeometry.Indices[i] + CoordBuffer.Num() / 3)
8054     Объявляет — FMatrix LocalToRecastWorld = InstanceTransform.ToMatrixWithScale()*Unreal2RecastMatrix();
8056     Цикл — for (int32 i = 0; i < CachedGeometry.Header.NumVerts * 3; i += 3)
8059       Объявляет — FVector WorldRecastCoord = LocalToRecastWorld.TransformPosition(Recast2UnrealPoint(&CachedGeometry.Verts[i]));
8061       Вызывает CoordBuffer.Add(WorldRecastCoord.X)
8062       Вызывает CoordBuffer.Add(WorldRecastCoord.Y)
8063       Вызывает CoordBuffer.Add(WorldRecastCoord.Z)
8067 Иначе
8069   Перебор — for (const FAreaNavModifier& AreaMod : Element.Data->Modifiers.GetAreas())
8071     Объявляет — ENavigationShapeType::Type ShapeType = AreaMod.GetShapeType();
8073     Если (ShapeType == ENavigationShapeType::Convex || ShapeType == ENavigationShapeType::InstancedConvex)
8075       Объявляет — FAreaExportData ExportInfo;
8076       Объявляет — const int32 AreaId = NavData->GetAreaID(AreaMod.GetAreaClass());
8077       Записывает в ExportInfo.AreaId значение AreaId != INDEX_NONE ? IntCastChecked<uint8>(AreaId) : INDEX_NONE
8079       Объявляет — auto AddAreaExportDataFunc = [&](const FConvexNavAreaData& InConvexNavAreaData) { TArray<FVector> ConvexVerts; const TArray<FVector> Points = UE::LWC::ConvertArrayType<FVector>(ExportInfo.Convex.Points); GrowConvexHull(NavData->AgentRadius, Points, ConvexVerts); if (ConvexVerts.Num()) { const float CellHeight = NavData->GetCellHeight(ENavigationDataResolution::Default); ExportInfo.Convex.MinZ -= CellHeight; ExportInfo.Convex.MaxZ += CellHeight; ExportInfo.Convex.Points = UE::LWC::ConvertArrayType<FVector>(ConvexVerts); AreaExport.Add(ExportInfo); } };
8097       Если (ShapeType == ENavigationShapeType::Convex)
8099         Вызывает AreaMod.GetConvex(ExportInfo.Convex)
8100         Вызывает AddAreaExportDataFunc(ExportInfo.Convex)
8102       Иначе
8104         Перебор — for (const FTransform& InstanceTransform : InstanceTransforms)
8106           Вызывает AreaMod.GetPerInstanceConvex(InstanceTransform, ExportInfo.Convex)
8107           Вызывает AddAreaExportDataFunc(ExportInfo.Convex)
```

<a id="sym-1482364"></a>

## FRecastNavMeshGenerator::ExportNavigationData::__anon859edb931702::__anon859edb931802

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 8080 · function

```
FRecastNavMeshGenerator::ExportNavigationData::__anon859edb931702::__anon859edb931802(const FConvexNavAreaData& InConvexNavAreaData)
```

Лямбда AST · строки 8080–8095

```
8079 Захват лямбды — [&]
8081 Объявляет — TArray<FVector> ConvexVerts;
8083 Объявляет — const TArray<FVector> Points = UE::LWC::ConvertArrayType<FVector>(ExportInfo.Convex.Points);
8084 Вызывает GrowConvexHull(NavData->AgentRadius, Points, ConvexVerts)
8085 Если (ConvexVerts.Num())
8087   Объявляет — const float CellHeight = NavData->GetCellHeight(ENavigationDataResolution::Default);
8088   Обновляет ExportInfo.Convex.MinZ операцией -= с CellHeight
8089   Обновляет ExportInfo.Convex.MaxZ операцией += с CellHeight
8091   Записывает в ExportInfo.Convex.Points значение UE::LWC::ConvertArrayType<FVector>(ConvexVerts)
8093   Вызывает AreaExport.Add(ExportInfo)
```

<a id="sym-1482365"></a>

## FNavigationGeomExec::Exec_Dev

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 8240 · function

```
bool FNavigationGeomExec::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 8240–8276

```
8242 Объявляет — bool bExported = false;
8243 Ветка препроцессора — #if ALLOW_DEBUG_FILES && ENABLE_VISUAL_LOG
8244   Если (FParse::Command(&Cmd, TEXT("ExportNavigation")))
8246     Если (InWorld == nullptr)
8248       Вызывает UE_LOGF(LogNavigation, Error, "Failed to export navigation data due to missing UWorld")
8250     Иначе
8252       Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(InWorld);
8253       Если (NavSys)
8255         Перебор — for (ANavigationData* NavData : NavSys->NavDataSet)
8257           Если (const FNavDataGenerator* Generator = NavData->GetGenerator())
8259             Вызывает Generator->ExportNavigationData(FString::Printf(TEXT("%s/%s"), *FPaths::ProjectSavedDir(), *NavData->GetName()))
8260             Записывает в bExported значение true
8262           Иначе
8264             Вызывает UE_LOGF(LogNavigation, Error, "Failed to export navigation data %ls due to missing generator", *NavData->GetName())
8268       Иначе
8270         Вызывает UE_LOGF(LogNavigation, Error, "Failed to export navigation data due to missing navigation system")
8275 Возвращает bExported
```

<a id="sym-1482366"></a>

## FRecastTileGenerator::IsTileDebugActive

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 8280 · function

```
bool FRecastTileGenerator::IsTileDebugActive() const
```

AST · строки 8280–8284

```
8282 Возвращает (TileDebugSettings.bEnabled && TileDebugSettings.IsWithinTileCoordinates(TileX, TileY)) || (TileX == GNavmeshDebugTileX && TileY == GNavmeshDebugTileY)
```

<a id="sym-1482367"></a>

## FRecastTileGenerator::IsTileDebugAllowingGeneration

Source/Runtime/NavigationSystem/Private/NavMesh/RecastNavMeshGenerator.cpp, строка 8286 · function

```
bool FRecastTileGenerator::IsTileDebugAllowingGeneration() const
```

AST · строки 8286–8300

```
8288 Если (TileDebugSettings.bEnabled && TileDebugSettings.bGenerateDebugTileOnly)
8290   Возвращает TileDebugSettings.IsWithinTileCoordinates(TileX, TileY)
8292 Иначе
8292   Если (GNavmeshGenerateDebugTileOnly)
8294     Возвращает TileX == GNavmeshDebugTileX && TileY == GNavmeshDebugTileY
8296   Иначе
8298     Возвращает true
```

<a id="sym-1482368"></a>

## UE::Navigation::ModComponent::Private::OnNavAreaRegistrationChanged

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 20 · function

```
void UE::Navigation::ModComponent::Private::OnNavAreaRegistrationChanged(UNavModifierComponent & ModifierComponent,const UWorld & World,const UClass * NavAreaClass)
```

AST · строки 20–26

```
22 Если (NavAreaClass && (NavAreaClass == ModifierComponent.AreaClass || NavAreaClass == ModifierComponent.AreaClassToReplace) && &World == ModifierComponent.GetWorld())
24   Вызывает ModifierComponent.RefreshNavigationModifiers()
```

<a id="sym-1482369"></a>

## UE::Navigation::ModComponent::Private::CreateAreaModifier

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 29 · function

```
FAreaNavModifier UE::Navigation::ModComponent::Private::CreateAreaModifier(const FBox & Box,const FQuat & Quat,const TSubclassOf<UNavArea> & AreaClass,const TSubclassOf<UNavArea> & AreaClassToReplace,const bool bIncludeAgentHeight)
```

AST · строки 29–38

```
31 Объявляет — FAreaNavModifier AreaNavModifier(Box, FTransform(Quat), AreaClass);
32 Вызывает AreaNavModifier.SetIncludeAgentHeight(bIncludeAgentHeight)
33 Если (AreaClassToReplace)
35   Вызывает AreaNavModifier.SetAreaClassToReplace(AreaClassToReplace)
37 Возвращает AreaNavModifier
```

<a id="sym-1482370"></a>

## UNavModifierComponent::UNavModifierComponent

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 41 · function

```
UNavModifierComponent::UNavModifierComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 41–48

```
41 Инициализирует — : Super(ObjectInitializer)
43 Записывает в AreaClass значение UNavArea_Null::StaticClass()
44 Записывает в AreaClassToReplace значение nullptr
45 Записывает в FailsafeExtent значение FVector(100, 100, 100)
46 Записывает в bIncludeAgentHeight значение true
47 Записывает в NavMeshResolution значение ENavigationDataResolution::Invalid
```

<a id="sym-1482371"></a>

## UNavModifierComponent::OnRegister

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 50 · function

```
void UNavModifierComponent::OnRegister()
```

AST · строки 50–61

```
52 Вызывает Super::OnRegister()
54 Ветка препроцессора — #if WITH_EDITOR
55   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
57     Записывает в OnNavAreaRegisteredDelegateHandle значение UNavigationSystemBase::OnNavAreaRegisteredDelegate().AddUObject(this, &UNavModifierComponent::OnNavAreaRegistered)
58     Записывает в OnNavAreaUnregisteredDelegateHandle значение UNavigationSystemBase::OnNavAreaUnregisteredDelegate().AddUObject(this, &UNavModifierComponent::OnNavAreaUnregistered)
```

<a id="sym-1482372"></a>

## UNavModifierComponent::OnUnregister

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 63 · function

```
void UNavModifierComponent::OnUnregister()
```

AST · строки 63–74

```
65 Ветка препроцессора — #if WITH_EDITOR
66   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
68     Вызывает UNavigationSystemBase::OnNavAreaRegisteredDelegate().Remove(OnNavAreaRegisteredDelegateHandle)
69     Вызывает UNavigationSystemBase::OnNavAreaUnregisteredDelegate().Remove(OnNavAreaUnregisteredDelegateHandle)
73 Вызывает Super::OnUnregister()
```

<a id="sym-1482373"></a>

## UNavModifierComponent::OnNavAreaRegistered

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 78 · function

```
void UNavModifierComponent::OnNavAreaRegistered(const UWorld & World,const UClass * NavAreaClass)
```

Передаёт управление UE::Navigation::ModComponent::Private::OnNavAreaRegistrationChanged с аргументами *this, World, NavAreaClass. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает UE::Navigation::ModComponent::Private::OnNavAreaRegistrationChanged(*this, World, NavAreaClass)
```

<a id="sym-1482374"></a>

## UNavModifierComponent::OnNavAreaUnregistered

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 84 · function

```
void UNavModifierComponent::OnNavAreaUnregistered(const UWorld & World,const UClass * NavAreaClass)
```

Передаёт управление UE::Navigation::ModComponent::Private::OnNavAreaRegistrationChanged с аргументами *this, World, NavAreaClass. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает UE::Navigation::ModComponent::Private::OnNavAreaRegistrationChanged(*this, World, NavAreaClass)
```

<a id="sym-1482375"></a>

## UNavModifierComponent::PopulateComponentBounds

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 90 · function

```
void UNavModifierComponent::PopulateComponentBounds(FTransform InParentTransform,const UBodySetup & InBodySetup) const
```

AST · строки 90–136

```
92 Объявляет — const FVector Scale3D = InParentTransform.GetScale3D();
93 Вызывает InParentTransform.RemoveScaling()
95 Цикл — for (int32 SphereIdx = 0; SphereIdx < InBodySetup.AggGeom.SphereElems.Num(); SphereIdx++)
97   Объявляет — const FKSphereElem& ElemInfo = InBodySetup.AggGeom.SphereElems[SphereIdx];
98   Объявляет — FTransform ElemTM = ElemInfo.GetTransform();
99   Вызывает ElemTM.ScaleTranslation(Scale3D)
100   Обновляет ElemTM операцией *= с InParentTransform
102   Объявляет — const FBox SphereBounds = FBox::BuildAABB(ElemTM.GetLocation(), ElemInfo.Radius * Scale3D);
103   Вызывает ComponentBounds.Add(FRotatedBox(SphereBounds, ElemTM.GetRotation()))
106 Цикл — for (int32 BoxIdx = 0; BoxIdx < InBodySetup.AggGeom.BoxElems.Num(); BoxIdx++)
108   Объявляет — const FKBoxElem& ElemInfo = InBodySetup.AggGeom.BoxElems[BoxIdx];
109   Объявляет — FTransform ElemTM = ElemInfo.GetTransform();
110   Вызывает ElemTM.ScaleTranslation(Scale3D)
111   Обновляет ElemTM операцией *= с InParentTransform
113   Объявляет — const FBox BoxBounds = FBox::BuildAABB(ElemTM.GetLocation(), FVector(ElemInfo.X, ElemInfo.Y, ElemInfo.Z) * Scale3D * 0.5f);
114   Вызывает ComponentBounds.Add(FRotatedBox(BoxBounds, ElemTM.GetRotation()))
117 Цикл — for (int32 SphylIdx = 0; SphylIdx < InBodySetup.AggGeom.SphylElems.Num(); SphylIdx++)
119   Объявляет — const FKSphylElem& ElemInfo = InBodySetup.AggGeom.SphylElems[SphylIdx];
120   Объявляет — FTransform ElemTM = ElemInfo.GetTransform();
121   Вызывает ElemTM.ScaleTranslation(Scale3D)
122   Обновляет ElemTM операцией *= с InParentTransform
124   Объявляет — const FBox SphylBounds = FBox::BuildAABB(ElemTM.GetLocation(), FVector(ElemInfo.Radius, ElemInfo.Radius, ElemInfo.Length) * Scale3D);
125   Вызывает ComponentBounds.Add(FRotatedBox(SphylBounds, ElemTM.GetRotation()))
128 Цикл — for (int32 ConvexIdx = 0; ConvexIdx < InBodySetup.AggGeom.ConvexElems.Num(); ConvexIdx++)
130   Объявляет — const FKConvexElem& ElemInfo = InBodySetup.AggGeom.ConvexElems[ConvexIdx];
131   Объявляет — FTransform ElemTM = ElemInfo.GetTransform();
133   Объявляет — const FBox ConvexBounds = FBox::BuildAABB(InParentTransform.TransformPosition(ElemInfo.ElemBox.GetCenter() * Scale3D), ElemInfo.ElemBox.GetExtent() * Scale3D);
134   Вызывает ComponentBounds.Add(FRotatedBox(ConvexBounds, ElemTM.GetRotation() * InParentTransform.GetRotation()))
```

<a id="sym-1482376"></a>

## UNavModifierComponent::CalculateBounds

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 138 · function

```
void UNavModifierComponent::CalculateBounds() const
```

AST · строки 138–202

```
140 Объявляет — const AActor* MyOwner = GetOwner();
141 Если (!MyOwner)
143   Завершает вызов без значения
146 Записывает в Bounds значение FBox(ForceInit)
147 Вызывает ComponentBounds.Reset()
148 Перебор — for (UActorComponent* Component : MyOwner->GetComponents())
150   Объявляет — UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component);
151   Если (PrimComp && PrimComp->IsRegistered() && PrimComp->IsCollisionEnabled() && PrimComp->CanEverAffectNavigation())
153     Объявляет — UBodySetup* BodySetup = PrimComp->GetBodySetup();
154     Если (BodySetup)
156       Обновляет Bounds операцией += с PrimComp->Bounds.GetBox()
158       Объявляет — const FTransform& ParentTM = PrimComp->GetComponentTransform();
159       Вызывает PopulateComponentBounds(ParentTM, *BodySetup)
161     Иначе
161       Если (const UGeometryCollectionComponent* GeometryCollection = Cast<UGeometryCollectionComponent>(PrimComp))
164         Если (const TObjectPtr<const UGeometryCollection> RestCollection = GeometryCollection->RestCollection)
166           Обновляет Bounds операцией += с GeometryCollection->Bounds.GetBox()
168           Объявляет — const FGeometryCollectionProxyMeshData& ProxyMeshData = RestCollection->RootProxyData;
169           Цикл — for (int32 MeshIdx = 0; MeshIdx < ProxyMeshData.ProxyMeshes.Num(); ++MeshIdx)
171             Объявляет — const TObjectPtr<UStaticMesh>& ProxyMesh = ProxyMeshData.ProxyMeshes[MeshIdx];
172             Если (ProxyMesh != nullptr)
174               Объявляет — const UBodySetup* Body = ProxyMesh->GetBodySetup();
175               Если (Body)
177                 Объявляет — const FTransform& ParentTM = PrimComp->GetComponentTransform();
178                 Объявляет — const FTransform LocalMeshTransform(ProxyMeshData.GetMeshTransform(MeshIdx));
179                 Вызывает PopulateComponentBounds(LocalMeshTransform* ParentTM, *Body)
188 Если (ComponentBounds.Num() == 0)
190   Записывает в Bounds значение FBox::BuildAABB(MyOwner->GetActorLocation(), FailsafeExtent)
191   Вызывает ComponentBounds.Add(FRotatedBox(Bounds, MyOwner->GetActorQuat()))
194 Цикл — for (int32 Idx = 0; Idx < ComponentBounds.Num(); Idx++)
196   Объявляет — const FVector BoxOrigin = ComponentBounds[Idx].Box.GetCenter();
197   Объявляет — const FVector BoxExtent = ComponentBounds[Idx].Box.GetExtent();
199   Объявляет — const FVector NavModBoxOrigin = FTransform(ComponentBounds[Idx].Quat).InverseTransformPosition(BoxOrigin);
200   Записывает в ComponentBounds[Idx].Box значение FBox::BuildAABB(NavModBoxOrigin, BoxExtent)
```

<a id="sym-1482377"></a>

## UNavModifierComponent::CalcAndCacheBounds

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 204 · function

```
void UNavModifierComponent::CalcAndCacheBounds() const
```

AST · строки 204–237

```
206 Объявляет — const AActor* MyOwner = GetOwner();
207 Если (MyOwner)
209   Записывает в CachedTransform значение MyOwner->GetActorTransform()
211   Если (TransformUpdateHandle.IsValid() == false && MyOwner->GetRootComponent())
218     Записывает в TransformUpdateHandle значение MyOwner->GetRootComponent()->TransformUpdated.AddUObject(const_cast<UNavModifierComponent*>(this), &UNavModifierComponent::OnTransformUpdated)
222 Вызывает CalculateBounds()
224 Вызывает UE_SUPPRESS(LogNavigation, VeryVerbose, { TArray<FAreaNavModifier> Areas; for (int32 Idx = 0; Idx < ComponentBounds.Num(); Idx++) { Areas.Add(UE::Navigation::ModComponent::Private::CreateAreaModifier(ComponentBounds[Idx].Box, ComponentBounds[Idx].Quat, AreaClass, AreaClassToReplace, bIncludeAgentHeight)); } for(const FAreaNavModifier& Modifier : Areas) { UE_VLOG_BOX(this, LogNavigation, VeryVerbose, Modifier.GetBounds(), FColor::Yellow, TEXT("")); } })
```

<a id="sym-1482378"></a>

## UNavModifierComponent::GetNavigationData

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 239 · function

```
void UNavModifierComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

AST · строки 239–247

```
241 Цикл — for (int32 Idx = 0; Idx < ComponentBounds.Num(); Idx++)
243   Вызывает Data.Modifiers.Add(UE::Navigation::ModComponent::Private::CreateAreaModifier(ComponentBounds[Idx].Box, ComponentBounds[Idx].Quat, AreaClass, AreaClassToReplace, bIncludeAgentHeight))
246 Вызывает Data.Modifiers.SetNavMeshResolution(NavMeshResolution)
```

<a id="sym-1482379"></a>

## UNavModifierComponent::SetAreaClass

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 249 · function

```
void UNavModifierComponent::SetAreaClass(TSubclassOf<UNavArea> NewAreaClass)
```

AST · строки 249–256

```
251 Если (AreaClass != NewAreaClass)
253   Записывает в AreaClass значение NewAreaClass
254   Вызывает RefreshNavigationModifiers()
```

<a id="sym-1482380"></a>

## UNavModifierComponent::SetAreaClassToReplace

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 258 · function

```
void UNavModifierComponent::SetAreaClassToReplace(TSubclassOf<UNavArea> NewAreaClassToReplace)
```

AST · строки 258–265

```
260 Если (AreaClassToReplace != NewAreaClassToReplace)
262   Записывает в AreaClassToReplace значение NewAreaClassToReplace
263   Вызывает RefreshNavigationModifiers()
```

<a id="sym-1482381"></a>

## UNavModifierComponent::OnTransformUpdated

Source/Runtime/NavigationSystem/Private/NavModifierComponent.cpp, строка 267 · function

```
void UNavModifierComponent::OnTransformUpdated(USceneComponent * RootComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 267–278

```
270 Записывает в bBoundsInitialized значение false
273 Если (RootComponent && RootComponent->CanEverAffectNavigation() == false)
276   Вызывает RefreshNavigationModifiers()
```

<a id="sym-1482382"></a>

## UE::Navigation::ModVolume::Private::OnNavAreaRegistrationChanged

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 19 · function

```
void UE::Navigation::ModVolume::Private::OnNavAreaRegistrationChanged(ANavModifierVolume & ModifierVolume,const UWorld & World,const UClass * NavAreaClass)
```

AST · строки 19–28

```
21 Если (NavAreaClass && (NavAreaClass == ModifierVolume.GetAreaClass() || NavAreaClass == ModifierVolume.GetAreaClassToReplace()) && &World == ModifierVolume.GetWorld() && ModifierVolume.HasActorRegisteredAllComponents())
26   Вызывает FNavigationSystem::UpdateActorData(ModifierVolume)
```

<a id="sym-1482383"></a>

## ANavModifierVolume::ANavModifierVolume

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 35 · function

```
ANavModifierVolume::ANavModifierVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–46

```
36 Инициализирует — : Super(ObjectInitializer) , AreaClass(UNavArea_Null::StaticClass()) , AreaClassToReplace(nullptr) , NavMeshResolution(ENavigationDataResolution::Invalid)
41 Если (GetBrushComponent())
43   Вызывает GetBrushComponent()->SetGenerateOverlapEvents(false)
44   Вызывает GetBrushComponent()->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-1482384"></a>

## ANavModifierVolume::PostInitProperties

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 48 · function

```
void ANavModifierVolume::PostInitProperties()
```

AST · строки 48–59

```
50 Вызывает Super::PostInitProperties()
52 Ветка препроцессора — #if WITH_EDITOR
53   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject) && !IsInAsyncLoadingThread())
55     Записывает в OnNavAreaRegisteredDelegateHandle значение UNavigationSystemBase::OnNavAreaRegisteredDelegate().AddUObject(this, &ANavModifierVolume::OnNavAreaRegistered)
56     Записывает в OnNavAreaUnregisteredDelegateHandle значение UNavigationSystemBase::OnNavAreaUnregisteredDelegate().AddUObject(this, &ANavModifierVolume::OnNavAreaUnregistered)
```

<a id="sym-1482385"></a>

## ANavModifierVolume::PostLoad

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 61 · function

```
void ANavModifierVolume::PostLoad()
```

AST · строки 61–72

```
63 Вызывает Super::PostLoad()
65 Ветка препроцессора — #if WITH_EDITOR
66   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
68     Записывает в OnNavAreaRegisteredDelegateHandle значение UNavigationSystemBase::OnNavAreaRegisteredDelegate().AddUObject(this, &ANavModifierVolume::OnNavAreaRegistered)
69     Записывает в OnNavAreaUnregisteredDelegateHandle значение UNavigationSystemBase::OnNavAreaUnregisteredDelegate().AddUObject(this, &ANavModifierVolume::OnNavAreaUnregistered)
```

<a id="sym-1482386"></a>

## ANavModifierVolume::BeginDestroy

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 74 · function

```
void ANavModifierVolume::BeginDestroy()
```

AST · строки 74–85

```
76 Вызывает Super::BeginDestroy()
78 Ветка препроцессора — #if WITH_EDITOR
79   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
81     Вызывает UNavigationSystemBase::OnNavAreaRegisteredDelegate().Remove(OnNavAreaRegisteredDelegateHandle)
82     Вызывает UNavigationSystemBase::OnNavAreaUnregisteredDelegate().Remove(OnNavAreaUnregisteredDelegateHandle)
```

<a id="sym-1482387"></a>

## ANavModifierVolume::PostRegisterAllComponents

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 89 · function

```
void ANavModifierVolume::PostRegisterAllComponents()
```

AST · строки 89–100

```
91 Вызывает Super::PostRegisterAllComponents()
93 Если (RootComponent)
95   Вызывает RootComponent->TransformUpdated.AddLambda([this](USceneComponent*, EUpdateTransformFlags, ETeleportType) { FNavigationSystem::UpdateActorData(*this); })
```

<a id="sym-1482388"></a>

## ANavModifierVolume::PostRegisterAllComponents::__anon168416c30102

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 96 · function

```
ANavModifierVolume::PostRegisterAllComponents::__anon168416c30102(USceneComponent*, EUpdateTransformFlags, ETeleportType)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [this]
97 Вызывает FNavigationSystem::UpdateActorData(*this)
```

<a id="sym-1482389"></a>

## ANavModifierVolume::PostUnregisterAllComponents

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 102 · function

```
void ANavModifierVolume::PostUnregisterAllComponents()
```

AST · строки 102–110

```
104 Если (RootComponent)
106   Вызывает RootComponent->TransformUpdated.RemoveAll(this)
109 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-1482390"></a>

## ANavModifierVolume::OnNavAreaRegistered

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 113 · function

```
void ANavModifierVolume::OnNavAreaRegistered(const UWorld & World,const UClass * NavAreaClass)
```

Передаёт управление UE::Navigation::ModVolume::Private::OnNavAreaRegistrationChanged с аргументами *this, World, NavAreaClass. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает UE::Navigation::ModVolume::Private::OnNavAreaRegistrationChanged(*this, World, NavAreaClass)
```

<a id="sym-1482391"></a>

## ANavModifierVolume::OnNavAreaUnregistered

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 119 · function

```
void ANavModifierVolume::OnNavAreaUnregistered(const UWorld & World,const UClass * NavAreaClass)
```

Передаёт управление UE::Navigation::ModVolume::Private::OnNavAreaRegistrationChanged с аргументами *this, World, NavAreaClass. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает UE::Navigation::ModVolume::Private::OnNavAreaRegistrationChanged(*this, World, NavAreaClass)
```

<a id="sym-1482392"></a>

## ANavModifierVolume::GetNavigationData

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 125 · function

```
void ANavModifierVolume::GetNavigationData(FNavigationRelevantData & Data) const
```

AST · строки 125–155

```
127 Если (Brush && AreaClass)
130   Если (AreaClass != FNavigationSystem::GetDefaultWalkableArea() || AreaClassToReplace)
132     Вызывает Data.Modifiers.CreateAreaModifiers(GetBrushComponent(), AreaClass, AreaClassToReplace)
136 Если (GetBrushComponent()->Brush != nullptr)
138   Если (bMaskFillCollisionUnderneathForNavmesh)
140     Объявляет — const FBox& Box = GetBrushComponent()->Brush->Bounds.GetBox();
141     Объявляет — FAreaNavModifier AreaMod(Box, GetBrushComponent()->GetComponentTransform(), AreaClass);
142     Если (AreaClassToReplace)
144       Вызывает AreaMod.SetAreaClassToReplace(AreaClassToReplace)
146     Вызывает Data.Modifiers.SetMaskFillCollisionUnderneathForNavmesh(true)
147     Вызывает Data.Modifiers.Add(AreaMod)
150   Если (NavMeshResolution != ENavigationDataResolution::Invalid)
152     Вызывает Data.Modifiers.SetNavMeshResolution(NavMeshResolution)
```

<a id="sym-1482393"></a>

## ANavModifierVolume::GetNavigationBounds

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 157 · function

```
FBox ANavModifierVolume::GetNavigationBounds() const
```

Возвращает результат GetComponentsBoundingBox с аргументами /*bNonColliding=*/ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает GetComponentsBoundingBox(/*bNonColliding=*/ true)
```

<a id="sym-1482394"></a>

## ANavModifierVolume::SetAreaClass

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 162 · function

```
void ANavModifierVolume::SetAreaClass(TSubclassOf<UNavArea> NewAreaClass)
```

AST · строки 162–170

```
164 Если (NewAreaClass != AreaClass)
166   Записывает в AreaClass значение NewAreaClass
168   Вызывает FNavigationSystem::UpdateActorData(*this)
```

<a id="sym-1482395"></a>

## ANavModifierVolume::SetAreaClassToReplace

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 172 · function

```
void ANavModifierVolume::SetAreaClassToReplace(TSubclassOf<UNavArea> NewAreaClassToReplace)
```

AST · строки 172–180

```
174 Если (NewAreaClassToReplace != AreaClassToReplace)
176   Записывает в AreaClassToReplace значение NewAreaClassToReplace
178   Вызывает FNavigationSystem::UpdateActorData(*this)
```

<a id="sym-1482396"></a>

## ANavModifierVolume::RebuildNavigationData

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 182 · function

```
void ANavModifierVolume::RebuildNavigationData()
```

Передаёт управление FNavigationSystem::UpdateActorData с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает FNavigationSystem::UpdateActorData(*this)
```

<a id="sym-1482397"></a>

## ANavModifierVolume::PostEditUndo

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 189 · function

```
void ANavModifierVolume::PostEditUndo()
```

AST · строки 189–198

```
191 Вызывает Super::PostEditUndo()
193 Если (GetBrushComponent())
195   Вызывает GetBrushComponent()->BuildSimpleBrushCollision()
197 Вызывает FNavigationSystem::UpdateActorData(*this)
```

<a id="sym-1482398"></a>

## ANavModifierVolume::PostEditChangeProperty

Source/Runtime/NavigationSystem/Private/NavModifierVolume.cpp, строка 200 · function

```
void ANavModifierVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 200–228

```
202 Объявляет — static const FName NAME_AreaClass = GET_MEMBER_NAME_CHECKED(ANavModifierVolume, AreaClass);
203 Объявляет — static const FName NAME_AreaClassToReplace = GET_MEMBER_NAME_CHECKED(ANavModifierVolume, AreaClassToReplace);
204 Объявляет — static const FName NAME_BrushComponent = "BrushComponent";
206 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
208 Объявляет — const FName PropName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
210 Если (PropName == NAME_AreaClass || PropName == NAME_AreaClassToReplace)
212   Вызывает FNavigationSystem::UpdateActorData(*this)
214 Иначе
214   Если (PropName == NAME_BrushComponent)
216     Если (GetBrushComponent())
218       Если (GetBrushComponent()->GetBodySetup() && NavigationHelper::IsBodyNavigationRelevant(*GetBrushComponent()->GetBodySetup()))
220         Вызывает FNavigationSystem::UpdateActorData(*this)
222       Иначе
224         Вызывает FNavigationSystem::OnActorUnregistered(*this)
```

<a id="sym-1482399"></a>

## UNavRelevantComponent::UNavRelevantComponent

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 8 · function

```
UNavRelevantComponent::UNavRelevantComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–15

```
8 Инициализирует — : Super(ObjectInitializer) , bAttachToOwnersRoot(true) , bBoundsInitialized(false) , bNavParentCacheInitialized(false)
13 Записывает в bCanEverAffectNavigation значение true
14 Записывает в bNavigationRelevant значение true
```

<a id="sym-1482400"></a>

## UNavRelevantComponent::OnRegister

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 17 · function

```
void UNavRelevantComponent::OnRegister()
```

AST · строки 17–60

```
19 Вызывает Super::OnRegister()
21 Если (bAttachToOwnersRoot)
23   Объявляет — bool bUpdateCachedParent = true;
24   Ветка препроцессора — #if WITH_EDITOR
25     Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
26     Если (NavSys && NavSys->IsNavigationRegisterLocked())
28       Записывает в bUpdateCachedParent значение false
32   Объявляет — AActor* OwnerActor = GetOwner();
33   Если (OwnerActor && bUpdateCachedParent)
36     Объявляет — UActorComponent* ActorComp = OwnerActor->GetRootComponent();
37     Объявляет — INavRelevantInterface* NavInterface = ActorComp ? Cast<INavRelevantInterface>(ActorComp) : nullptr;
38     Если (NavInterface && NavInterface->IsNavigationRelevant() && OwnerActor->IsComponentRelevantForNavigation(ActorComp))
41       Записывает в CachedNavParent значение ActorComp
45     Если (CachedNavParent == nullptr)
47       Записывает в NavInterface значение Cast<INavRelevantInterface>(OwnerActor)
48       Если (NavInterface && NavInterface->IsNavigationRelevant())
50         Записывает в CachedNavParent значение OwnerActor
57 Записывает в bNavParentCacheInitialized значение true
59 Вызывает FNavigationSystem::OnComponentRegistered(*this)
```

<a id="sym-1482401"></a>

## UNavRelevantComponent::OnUnregister

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 62 · function

```
void UNavRelevantComponent::OnUnregister()
```

AST · строки 62–67

```
64 Вызывает Super::OnUnregister()
66 Вызывает FNavigationSystem::OnComponentUnregistered(*this)
```

<a id="sym-1482402"></a>

## UNavRelevantComponent::GetNavigationBounds

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 69 · function

```
FBox UNavRelevantComponent::GetNavigationBounds() const
```

AST · строки 69–85

```
71 Если (!bBoundsInitialized)
73   Вызывает CalcAndCacheBounds()
78   Если (GetOwner() && GetOwner()->HasActorRegisteredAllComponents())
80     Записывает в bBoundsInitialized значение true
84 Возвращает Bounds
```

<a id="sym-1482403"></a>

## UNavRelevantComponent::IsNavigationRelevant

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 87 · function

```
bool UNavRelevantComponent::IsNavigationRelevant() const
```

AST · строки 87–90

```
89 Возвращает bNavigationRelevant
```

<a id="sym-1482404"></a>

## UNavRelevantComponent::UpdateNavigationBounds

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 92 · function

```
void UNavRelevantComponent::UpdateNavigationBounds()
```

AST · строки 92–96

```
94 Вызывает CalcAndCacheBounds()
95 Записывает в bBoundsInitialized значение true
```

<a id="sym-1482405"></a>

## UNavRelevantComponent::GetNavigationParent

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 98 · function

```
UObject * UNavRelevantComponent::GetNavigationParent() const
```

AST · строки 98–106

```
100 Вызывает UE_CLOGF(!bNavParentCacheInitialized, LogNavigation, Error, "%ls called before initialization of the navigation parent cache for [%ls]. This might cause improper registration in the NavOctree and must be fixed.", ANSI_TO_TCHAR(__FUNCTION__), *GetFullName())
105 Возвращает CachedNavParent
```

<a id="sym-1482406"></a>

## UNavRelevantComponent::CalcAndCacheBounds

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 108 · function

```
void UNavRelevantComponent::CalcAndCacheBounds() const
```

AST · строки 108–114

```
110 Объявляет — const AActor* OwnerActor = GetOwner();
111 Объявляет — const FVector MyLocation = OwnerActor ? OwnerActor->GetActorLocation() : FVector::ZeroVector;
113 Записывает в Bounds значение FBox::BuildAABB(MyLocation, FVector(100.0f, 100.0f, 100.0f))
```

<a id="sym-1482407"></a>

## UNavRelevantComponent::ForceNavigationRelevancy

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 116 · function

```
void UNavRelevantComponent::ForceNavigationRelevancy(bool bForce)
```

AST · строки 116–125

```
118 Записывает в bAttachToOwnersRoot значение !bForce
119 Если (bForce)
121   Записывает в bNavigationRelevant значение true
124 Вызывает RefreshNavigationModifiers()
```

<a id="sym-1482408"></a>

## UNavRelevantComponent::SetNavigationRelevancy

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 127 · function

```
void UNavRelevantComponent::SetNavigationRelevancy(bool bRelevant)
```

AST · строки 127–134

```
129 Если (bNavigationRelevant != bRelevant)
131   Записывает в bNavigationRelevant значение bRelevant
132   Вызывает RefreshNavigationModifiers()
```

<a id="sym-1482409"></a>

## UNavRelevantComponent::RefreshNavigationModifiers

Source/Runtime/NavigationSystem/Private/NavRelevantComponent.cpp, строка 136 · function

```
void UNavRelevantComponent::RefreshNavigationModifiers()
```

AST · строки 136–143

```
139 Если (bRegistered)
141   Вызывает FNavigationSystem::UpdateComponentData(*this)
```

<a id="sym-1482410"></a>

## ANavSystemConfigOverride::ANavSystemConfigOverride

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 20 · function

```
ANavSystemConfigOverride::ANavSystemConfigOverride(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–65

```
21 Инициализирует — : Super(ObjectInitializer)
23 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
24 Записывает в RootComponent значение SceneComponent
25 Записывает в RootComponent->Mobility значение EComponentMobility::Static
27 Ветка препроцессора — #if WITH_EDITORONLY_DATA
28   Записывает в bIsSpatiallyLoaded значение false
30   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
32   Если (!IsRunningCommandlet())
35     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> NoteTextureObject; FName ID_Notes; FText NAME_Notes; FConstructorStatics() : NoteTextureObject(TEXT("/Engine/EditorResources/S_Note")) , ID_Notes(TEXT("Notes")) , NAME_Notes(NSLOCTEXT("SpriteCategory", "Notes", "Notes")) { } }
47     Объявляет — static FConstructorStatics ConstructorStatics;
49     Если (SpriteComponent)
51       Записывает в SpriteComponent->Sprite значение ConstructorStatics.NoteTextureObject.Get()
52       Вызывает SpriteComponent->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
53       Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Notes
54       Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Notes
55       Вызывает SpriteComponent->SetupAttachment(RootComponent)
56       Записывает в SpriteComponent->Mobility значение EComponentMobility::Static
61 Вызывает SetHidden(true)
62 Вызывает SetCanBeDamaged(false)
64 Записывает в bNetLoadOnClient значение false
```

<a id="sym-1482411"></a>

## ANavSystemConfigOverride::ANavSystemConfigOverride::FConstructorStatics::FConstructorStatics

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 40 · function

```
ANavSystemConfigOverride::ANavSystemConfigOverride::FConstructorStatics::FConstructorStatics()
```

AST · строки 40–45

```
41 Инициализирует — : NoteTextureObject(TEXT("/Engine/EditorResources/S_Note")) , ID_Notes(TEXT("Notes")) , NAME_Notes(NSLOCTEXT("SpriteCategory", "Notes", "Notes"))
44 Пустое тело функции.
```

<a id="sym-1482412"></a>

## ANavSystemConfigOverride::BeginPlay

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 67 · function

```
void ANavSystemConfigOverride::BeginPlay()
```

AST · строки 67–71

```
69 Вызывает Super::BeginPlay()
70 Вызывает ApplyConfig()
```

<a id="sym-1482413"></a>

## ANavSystemConfigOverride::ApplyConfig

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 73 · function

```
void ANavSystemConfigOverride::ApplyConfig()
```

AST · строки 73–92

```
75 Объявляет — UWorld* World = GetWorld();
76 Если (World)
78   Объявляет — UNavigationSystemBase* PrevNavSys = World->GetNavigationSystem();
80   Если (PrevNavSys == nullptr || OverridePolicy == ENavSystemOverridePolicy::Override)
82     Вызывает OverrideNavSystem()
85   Иначе
85     Если (OverridePolicy == ENavSystemOverridePolicy::Append)
88       Вызывает AppendToNavSystem(*PrevNavSys)
```

<a id="sym-1482414"></a>

## ANavSystemConfigOverride::PostInitProperties

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 94 · function

```
void ANavSystemConfigOverride::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Super::PostInitProperties()
```

<a id="sym-1482415"></a>

## ANavSystemConfigOverride::AppendToNavSystem

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 99 · function

```
void ANavSystemConfigOverride::AppendToNavSystem(UNavigationSystemBase & PrevNavSys)
```

AST · строки 99–105

```
101 Если (NavigationSystemConfig)
103   Вызывает PrevNavSys.AppendConfig(*NavigationSystemConfig)
```

<a id="sym-1482416"></a>

## ANavSystemConfigOverride::OverrideNavSystem

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 107 · function

```
void ANavSystemConfigOverride::OverrideNavSystem()
```

AST · строки 107–148

```
109 Объявляет — UWorld* World = GetWorld();
110 Если (World == nullptr)
112   Завершает вызов без значения
115 Объявляет — AWorldSettings* WorldSetting = World->GetWorldSettings();
116 Если (WorldSetting)
118   Вызывает WorldSetting->SetNavigationSystemConfigOverride(NavigationSystemConfig)
121 Если (World->bIsWorldInitialized && NavigationSystemConfig)
124   Объявляет — const FNavigationSystemRunMode RunMode = World->WorldType == EWorldType::Editor ? FNavigationSystemRunMode::EditorMode : (World->WorldType == EWorldType::PIE ? FNavigationSystemRunMode::PIEMode : FNavigationSystemRunMode::GameMode) ;
131   Если (FNavigationSystem::IsEditorRunMode(RunMode))
133     Вызывает FNavigationSystem::AddNavigationSystemToWorld(*World, RunMode, NavigationSystemConfig, /*bInitializeForWorld=*/false, /*bOverridePreviousNavSys=*/true)
134     Ветка препроцессора — #if WITH_EDITOR
135       Объявляет — UNavigationSystemBase* NewNavSys = World->GetNavigationSystem();
136       Если (NewNavSys)
138         Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateUObject(this , &ANavSystemConfigOverride::InitializeForWorld, NewNavSys, World, RunMode))
143   Иначе
145     Вызывает FNavigationSystem::AddNavigationSystemToWorld(*World, RunMode, NavigationSystemConfig, /*bInitializeForWorld=*/true, /*bOverridePreviousNavSys=*/true)
```

<a id="sym-1482417"></a>

## ANavSystemConfigOverride::PostRegisterAllComponents

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 151 · function

```
void ANavSystemConfigOverride::PostRegisterAllComponents()
```

AST · строки 151–176

```
153 Вызывает Super::PostRegisterAllComponents()
156 Объявляет — UWorld* World = GetWorld();
157 Если (World == nullptr || World->IsGameWorld() || World->WorldType == EWorldType::Inactive)
159   Завершает вызов без значения
164 Если (World->IsRefreshingStreamingLevels())
166   Завершает вызов без значения
170 Если (GIsCookerLoadingPackage)
172   Завершает вызов без значения
175 Вызывает ApplyConfig()
```

<a id="sym-1482418"></a>

## ANavSystemConfigOverride::PostUnregisterAllComponents

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 178 · function

```
void ANavSystemConfigOverride::PostUnregisterAllComponents()
```

AST · строки 178–215

```
180 Вызывает Super::PostUnregisterAllComponents()
182 Если (NavigationSystemConfig == nullptr)
184   Завершает вызов без значения
188 Объявляет — UWorld* World = GetWorld();
189 Если (World == nullptr || World->IsGameWorld() || World->WorldType == EWorldType::Inactive || !World->IsInitialized() || World->IsBeingCleanedUp())
191   Завершает вызов без значения
196 Если (World->IsRefreshingStreamingLevels())
198   Завершает вызов без значения
202 Если (GIsCookerLoadingPackage)
204   Завершает вызов без значения
209 Объявляет — AWorldSettings* WorldSetting = World->GetWorldSettings();
210 Если (WorldSetting && WorldSetting->GetNavigationSystemConfigOverride() == NavigationSystemConfig)
212   Вызывает WorldSetting->SetNavigationSystemConfigOverride(nullptr)
213   Вызывает FNavigationSystem::AddNavigationSystemToWorld(*World, FNavigationSystemRunMode::EditorMode, nullptr, /*bInitializeForWorld=*/true, /*bOverridePreviousNavSys=*/true)
```

<a id="sym-1482419"></a>

## ANavSystemConfigOverride::InitializeForWorld

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 217 · function

```
void ANavSystemConfigOverride::InitializeForWorld(UNavigationSystemBase * NewNavSys,UWorld * World,const FNavigationSystemRunMode RunMode)
```

AST · строки 217–223

```
219 Если (NewNavSys && World)
221   Вызывает NewNavSys->InitializeForWorld(*World, RunMode)
```

<a id="sym-1482420"></a>

## ANavSystemConfigOverride::ApplyChanges

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 225 · function

```
void ANavSystemConfigOverride::ApplyChanges()
```

AST · строки 225–240

```
227 Объявляет — UWorld* World = GetWorld();
228 Если (World)
230   Объявляет — AWorldSettings* WorldSetting = World->GetWorldSettings();
231   Если (WorldSetting)
233     Вызывает WorldSetting->SetNavigationSystemConfigOverride(NavigationSystemConfig)
237   Вызывает World->SetNavigationSystem(nullptr)
238   Вызывает FNavigationSystem::AddNavigationSystemToWorld(*World, FNavigationSystemRunMode::EditorMode, NavigationSystemConfig, /*bInitializeForWorld=*/true)
```

<a id="sym-1482421"></a>

## ANavSystemConfigOverride::PostEditChangeProperty

Source/Runtime/NavigationSystem/Private/NavSystemConfigOverride.cpp, строка 242 · function

```
void ANavSystemConfigOverride::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 242–247

```
244 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
246 Записывает в bNetLoadOnClient значение bLoadOnClient
```

<a id="sym-1482422"></a>

## FPathFindingQuery::FPathFindingQuery

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 49 · function

```
FPathFindingQuery::FPathFindingQuery(const UObject * InOwner,const ANavigationData & InNavData,const FVector & Start,const FVector & End,FSharedConstNavQueryFilter SourceQueryFilter,FNavPathSharedPtr InPathInstanceToFill,const FVector::FReal CostLimit,const bool bInRequireNavigableEndLocation)
```

AST · строки 49–57

```
49 Инициализирует — : FPathFindingQueryData(InOwner, Start, End, SourceQueryFilter, 0 /*InNavDataFlags*/, true /*bInAllowPartialPaths*/, CostLimit, bInRequireNavigableEndLocation), NavData(&InNavData), PathInstanceToFill(InPathInstanceToFill), NavAgentProperties(InNavData.GetConfig())
53 Если (!QueryFilter.IsValid() && NavData.IsValid())
55   Записывает в QueryFilter значение NavData->GetDefaultQueryFilter()
```

<a id="sym-1482423"></a>

## FPathFindingQuery::FPathFindingQuery

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 59 · function

```
FPathFindingQuery::FPathFindingQuery(const INavAgentInterface & InNavAgent,const ANavigationData & InNavData,const FVector & Start,const FVector & End,FSharedConstNavQueryFilter SourceQueryFilter,FNavPathSharedPtr InPathInstanceToFill,const FVector::FReal CostLimit,const bool bInRequireNavigableEndLocation)
```

AST · строки 59–67

```
59 Инициализирует — : FPathFindingQueryData(Cast<UObject>(&InNavAgent), Start, End, SourceQueryFilter, 0 /*InNavDataFlags*/, true /*bInAllowPartialPaths*/, CostLimit, bInRequireNavigableEndLocation), NavData(&InNavData), PathInstanceToFill(InPathInstanceToFill), NavAgentProperties(InNavAgent.GetNavAgentPropertiesRef())
63 Если (!QueryFilter.IsValid() && NavData.IsValid())
65   Записывает в QueryFilter значение NavData->GetDefaultQueryFilter()
```

<a id="sym-1482424"></a>

## FPathFindingQuery::FPathFindingQuery

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 69 · function

```
FPathFindingQuery::FPathFindingQuery(FNavPathSharedRef PathToRecalculate,const ANavigationData * NavDataOverride)
```

AST · строки 69–100

```
69 Инициализирует — : FPathFindingQueryData(PathToRecalculate->GetQueryData()), NavData(NavDataOverride ? NavDataOverride : PathToRecalculate->GetNavigationDataUsed()), PathInstanceToFill(PathToRecalculate), NavAgentProperties(FNavAgentProperties::DefaultProperties)
73 Если (PathToRecalculate->ShouldUpdateStartPointOnRepath() && (PathToRecalculate->GetSourceActor() != nullptr))
75   Объявляет — const FVector NewStartLocation = PathToRecalculate->GetPathFindingStartLocation();
76   Если (FNavigationSystem::IsValidLocation(NewStartLocation))
78     Записывает в StartLocation значение NewStartLocation
82 Если (PathToRecalculate->ShouldUpdateEndPointOnRepath() && (PathToRecalculate->GetGoalActor() != nullptr))
84   Объявляет — const FVector NewEndLocation = PathToRecalculate->GetGoalLocation();
85   Если (FNavigationSystem::IsValidLocation(NewEndLocation))
87     Записывает в EndLocation значение NewEndLocation
91 Если (NavData.IsValid())
93   Если (!QueryFilter.IsValid())
95     Записывает в QueryFilter значение NavData->GetDefaultQueryFilter()
98   Записывает в NavAgentProperties значение NavData->GetConfig()
```

<a id="sym-1482425"></a>

## FPathFindingQuery::ComputeCostLimitFromHeuristic

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 102 · function

```
FVector::FReal FPathFindingQuery::ComputeCostLimitFromHeuristic(const FVector & StartPos,const FVector & EndPos,const FVector::FReal HeuristicScale,const FVector::FReal CostLimitFactor,const FVector::FReal MinimumCostLimit)
```

AST · строки 102–113

```
104 Если (CostLimitFactor == FLT_MAX)
106   Возвращает FLT_MAX
108 Иначе
110   Объявляет — const FVector::FReal OriginalHeuristicEstimate = HeuristicScale * FVector::Dist(StartPos, EndPos);
111   Возвращает FMath::Clamp(CostLimitFactor * OriginalHeuristicEstimate, MinimumCostLimit, TNumericLimits<FVector::FReal>::Max())
```

<a id="sym-1482426"></a>

## FAsyncPathFindingQuery::FAsyncPathFindingQuery

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 120 · function

```
FAsyncPathFindingQuery::FAsyncPathFindingQuery(const UObject * InOwner,const ANavigationData & InNavData,const FVector & Start,const FVector & End,const FNavPathQueryDelegate & Delegate,FSharedConstNavQueryFilter SourceQueryFilter,const FVector::FReal CostLimit)
```

AST · строки 120–127

```
121 Инициализирует — : FPathFindingQuery(InOwner, InNavData, Start, End, SourceQueryFilter) , QueryID(GetUniqueID()) , OnDoneDelegate(Delegate) , Mode(EPathFindingMode::Regular)
125 Пустое тело функции.
```

<a id="sym-1482427"></a>

## FAsyncPathFindingQuery::FAsyncPathFindingQuery

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 129 · function

```
FAsyncPathFindingQuery::FAsyncPathFindingQuery(const FPathFindingQuery & Query,const FNavPathQueryDelegate & Delegate,const EPathFindingMode::Type QueryMode)
```

AST · строки 129–136

```
130 Инициализирует — : FPathFindingQuery(Query) , QueryID(GetUniqueID()) , OnDoneDelegate(Delegate) , Mode(QueryMode)
134 Пустое тело функции.
```

<a id="sym-1482428"></a>

## FSupportedAreaData::FSupportedAreaData

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 141 · function

```
FSupportedAreaData::FSupportedAreaData(TSubclassOf<UNavArea> NavAreaClass,int32 InAreaID)
```

AST · строки 141–152

```
142 Инициализирует — : AreaID(InAreaID), AreaClass(NavAreaClass)
144 Если (AreaClass != NULL)
146   Записывает в AreaClassName значение AreaClass->GetName()
148 Иначе
150   Записывает в AreaClassName значение TEXT("Invalid")
```

<a id="sym-1482429"></a>

## FNavigationPath::RemoveOverlappingPoints

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 157 · function

```
void FNavigationPath::RemoveOverlappingPoints(const FVector & Tolerance)
```

AST · строки 157–173

```
160 Цикл — for (int32 Index = 0; Index+1 < PathPoints.Num();)
162   Объявляет — const FVector Delta = PathPoints[Index+1].Location - PathPoints[Index].Location;
163   Объявляет — const bool bSameLocation = FMath::Abs(Delta.X) <= Tolerance.X && FMath::Abs(Delta.Y) <= Tolerance.Y && FMath::Abs(Delta.Z) <= Tolerance.Z;
164   Если (bSameLocation)
166     Вызывает PathPoints.RemoveAt(Index)
168   Иначе
170     Операция — ++Index
```

<a id="sym-1482430"></a>

## ANavigationData::ANavigationData

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 178 · function

```
ANavigationData::ANavigationData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 178–212

```
179 Инициализирует — : Super(ObjectInitializer) , bEnableDrawing(false) , bForceRebuildOnLoad(false) , bAutoDestroyWhenNoNavigation(false) , bCanBeMainNavData(true) , bCanSpawnOnRebuild(true) , RuntimeGeneration(ERuntimeGenerationType::LegacyGeneration) //TODO: set to a valid value once bRebuildAtRuntime_DEPRECATED is removed , bRequiresInitialRebuild(false) , DataVersion(NAVDATAVER_LATEST) , FindPathImplementation(NULL) , FindHierarchicalPathImplementation(NULL) , bRegistered(false) , bRebuildingSuspended(false) #if WITH_EDITORONLY_DATA , bIsBuildingOnLoad(false) #endif , NavDataUniqueID(GetNextUniqueID())
197 Записывает в PrimaryActorTick.bCanEverTick значение true
198 Записывает в bNetLoadOnClient значение false
199 Вызывает SetCanBeDamaged(false)
200 Записывает в DefaultQueryFilter значение MakeShareable(new FNavigationQueryFilter())
201 Записывает в ObservedPathsTickInterval значение 0.5
205 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
206 Записывает в RootComponent значение SceneComponent
207 Записывает в RootComponent->Mobility значение EComponentMobility::Static
209 Ветка препроцессора — #if WITH_EDITORONLY_DATA
210   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-1482431"></a>

## ANavigationData::GetNextUniqueID

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 214 · function

```
uint16 ANavigationData::GetNextUniqueID()
```

AST · строки 214–218

```
216 Объявляет — static FThreadSafeCounter StaticID(INVALID_NAVDATA);
217 Возвращает IntCastChecked<uint16>(StaticID.Increment())
```

<a id="sym-1482432"></a>

## ANavigationData::PostInitProperties

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 220 · function

```
void ANavigationData::PostInitProperties()
```

AST · строки 220–244

```
222 Вызывает Super::PostInitProperties()
224 Если (!IsValidChecked(this))
226   Завершает вызов без значения
229 Если (HasAnyFlags(RF_ClassDefaultObject))
231   Если (RuntimeGeneration == ERuntimeGenerationType::LegacyGeneration)
233     Записывает в RuntimeGeneration значение bRebuildAtRuntime_DEPRECATED ? ERuntimeGenerationType::Dynamic : ERuntimeGenerationType::Static
236 Иначе
238   Записывает в bNetLoadOnClient значение FNavigationSystem::ShouldLoadNavigationOnClient(*this)
239   Вызывает RequestRegistration()
240   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
241     Записывает в RenderingComp значение ConstructRenderingComponent()
```

<a id="sym-1482433"></a>

## ANavigationData::PostInitializeComponents

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 246 · function

```
void ANavigationData::PostInitializeComponents()
```

AST · строки 246–261

```
248 Вызывает Super::PostInitializeComponents()
250 Объявляет — UWorld* MyWorld = GetWorld();
251 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(MyWorld);
253 Если (bAutoDestroyWhenNoNavigation && (MyWorld == nullptr || (MyWorld->GetNetMode() != NM_Client && NavSys == nullptr) || (MyWorld->GetNetMode() == NM_Client && !bNetLoadOnClient)))
257   Вызывает UE_VLOG_UELOG(this, LogNavigation, Log, TEXT("Marking %s as PendingKill due to %s"), *GetName() , !MyWorld ? TEXT("No World") : (MyWorld->GetNetMode() == NM_Client ? TEXT("not creating navigation on clients") : TEXT("missing navigation system")))
259   Вызывает CleanUpAndMarkPendingKill()
```

<a id="sym-1482434"></a>

## ANavigationData::PostLoad

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 263 · function

```
void ANavigationData::PostLoad()
```

AST · строки 263–271

```
265 Вызывает Super::PostLoad()
267 Вызывает InstantiateAndRegisterRenderingComponent()
269 Записывает в bNetLoadOnClient значение FNavigationSystem::ShouldLoadNavigationOnClient(*this)
270 Вызывает RequestRegistration()
```

<a id="sym-1482435"></a>

## ANavigationData::RequestRegistration

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 273 · function

```
void ANavigationData::RequestRegistration()
```

AST · строки 273–284

```
275 Если (IsRegistered() == false && HasAnyFlags(RF_ClassDefaultObject) == false)
278   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
279   Если (NavSys)
281     Вызывает NavSys->RequestRegistrationDeferred(*this)
```

<a id="sym-1482436"></a>

## ANavigationData::TickActor

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 286 · function

```
void ANavigationData::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

AST · строки 286–406

```
288 Вызывает Super::TickActor(DeltaTime, TickType, ThisTickFunction)
290 Вызывает PurgeUnusedPaths()
292 Вызывает INC_DWORD_STAT_BY(STAT_Navigation_ObservedPathsCount, ObservedPaths.Num())
294 Если (NextObservedPathsTickInSeconds >= 0.f)
296   Обновляет NextObservedPathsTickInSeconds операцией -= с DeltaTime
297   Если (NextObservedPathsTickInSeconds <= 0.f)
299     Вызывает RepathRequests.Reserve(ObservedPaths.Num())
301     Цикл — for (int32 PathIndex = ObservedPaths.Num() - 1; PathIndex >= 0; --PathIndex)
303       Если (ObservedPaths[PathIndex].IsValid())
305         Объявляет — FNavPathSharedPtr SharedPath = ObservedPaths[PathIndex].Pin();
306         Объявляет — FNavigationPath* Path = SharedPath.Get();
307         Объявляет — EPathObservationResult::Type Result = Path->TickPathObservation();
308         Выбор ветви — switch (Result)
310           Ветка EPathObservationResult::NoLongerObserving
311             Вызывает ObservedPaths.RemoveAtSwap(PathIndex, EAllowShrinking::No)
312             Выходит из ближайшего цикла или switch — break;
314           Ветка EPathObservationResult::NoChange
316             Выходит из ближайшего цикла или switch — break;
318           Ветка EPathObservationResult::RequestRepath
319             Вызывает RepathRequests.Add(FNavPathRecalculationRequest(SharedPath, ENavPathUpdateType::GoalMoved))
320             Выходит из ближайшего цикла или switch — break;
322           Ветка default
323             Вызывает check(false && "unhandled EPathObservationResult::Type in ANavigationData::TickActor")
324             Выходит из ближайшего цикла или switch — break;
327       Иначе
329         Вызывает ObservedPaths.RemoveAtSwap(PathIndex, EAllowShrinking::No)
333     Если (ObservedPaths.Num() > 0)
335       Записывает в NextObservedPathsTickInSeconds значение ObservedPathsTickInterval
340 Если (RepathRequests.Num() > 0)
342   Объявляет — double TimeStamp = GetWorldTimeStamp();
343   Объявляет — const UWorld* World = GetWorld();
347   Объявляет — const int32 MaxProcessedRequests = 1000;
352   Объявляет — TArray<FNavPathRecalculationRequest> WorkQueue(RepathRequests);
353   Если (WorkQueue.Num() > MaxProcessedRequests)
355     Вызывает UE_VLOG(this, LogNavigation, Error, TEXT("Too many repath requests! (%d/%d)"), WorkQueue.Num(), MaxProcessedRequests)
357     Вызывает WorkQueue.RemoveAt(MaxProcessedRequests, WorkQueue.Num() - MaxProcessedRequests)
358     Вызывает RepathRequests.RemoveAt(0, MaxProcessedRequests)
360   Иначе
362     Вызывает RepathRequests.Reset()
365   Цикл — for (int32 Idx = 0; Idx < WorkQueue.Num(); Idx++)
367     Объявляет — FNavPathRecalculationRequest& RecalcRequest = WorkQueue[Idx];
370     Объявляет — FNavPathSharedPtr PinnedPath = RecalcRequest.Path.Pin();
371     Если (PinnedPath.IsValid() == false)
373       Переходит к следующей итерации — continue;
376     Объявляет — const UObject* PathQuerier = PinnedPath->GetQuerier();
377     Объявляет — const INavAgentInterface* PathNavAgent = Cast<const INavAgentInterface>(PathQuerier);
378     Если (PathNavAgent && PathNavAgent->ShouldPostponePathUpdates())
380       Вызывает RepathRequests.Add(RecalcRequest)
381       Переходит к следующей итерации — continue;
384     Объявляет — FPathFindingQuery Query(PinnedPath.ToSharedRef());
385     Объявляет — const FPathFindingResult Result = FindPath(Query.NavAgentProperties, Query.SetPathInstanceToUpdate(PinnedPath));
388     Вызывает PinnedPath->SetTimeStamp(TimeStamp)
391     Если (Result.IsSuccessful() || Result.IsPartial())
393       Вызывает PinnedPath->UpdateLastRepathGoalLocation()
394       Вызывает PinnedPath->DoneUpdating(RecalcRequest.Reason)
395       Если (RecalcRequest.Reason == ENavPathUpdateType::NavigationChanged)
397         Вызывает RegisterActivePath(PinnedPath)
400     Иначе
402       Вызывает PinnedPath->RePathFailed()
```

<a id="sym-1482437"></a>

## ANavigationData::RerunConstructionScripts

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 409 · function

```
void ANavigationData::RerunConstructionScripts()
```

AST · строки 409–414

```
411 Вызывает Super::RerunConstructionScripts()
413 Вызывает InstantiateAndRegisterRenderingComponent()
```

<a id="sym-1482438"></a>

## ANavigationData::OnRegistered

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 417 · function

```
void ANavigationData::OnRegistered()
```

AST · строки 417–423

```
419 Вызывает InstantiateAndRegisterRenderingComponent()
421 Записывает в bRegistered значение true
422 Вызывает ConditionalConstructGenerator()
```

<a id="sym-1482439"></a>

## ANavigationData::OnUnregistered

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 425 · function

```
void ANavigationData::OnUnregistered()
```

Выполняет присваивание bRegistered из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–428

```
427 Записывает в bRegistered значение false
```

<a id="sym-1482440"></a>

## ANavigationData::InstantiateAndRegisterRenderingComponent

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 430 · function

```
void ANavigationData::InstantiateAndRegisterRenderingComponent()
```

AST с фрагментами · строки 430–458

```
432 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
433   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1482441"></a>

## ANavigationData::PurgeUnusedPaths

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 460 · function

```
void ANavigationData::PurgeUnusedPaths()
```

AST · строки 460–477

```
462 Вызывает check(IsInGameThread())
466 Объявляет — UE::TScopeLock PathLock(ActivePathsLock);
468 Объявляет — const int32 Count = ActivePaths.Num();
469 Цикл — for (int32 PathIndex = Count - 1; PathIndex >= 0; --PathIndex)
471   Объявляет — FNavPathWeakPtr* WeakPathPtr = &ActivePaths[PathIndex];
472   Если (WeakPathPtr->IsValid() == false)
474     Вызывает ActivePaths.RemoveAtSwap(PathIndex, EAllowShrinking::No)
```

<a id="sym-1482442"></a>

## ANavigationData::RegisterActivePath

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 479 · function

```
void ANavigationData::RegisterActivePath(FNavPathSharedPtr SharedPath)
```

AST · строки 479–484

```
482 Объявляет — UE::TScopeLock PathLock(ActivePathsLock);
483 Вызывает ActivePaths.Add(SharedPath)
```

<a id="sym-1482443"></a>

## ANavigationData::PostEditUndo

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 487 · function

```
void ANavigationData::PostEditUndo()
```

AST · строки 487–506

```
490 Вызывает InstantiateAndRegisterRenderingComponent()
492 Вызывает Super::PostEditUndo()
494 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
495 Если (NavSys)
497   Если (IsPendingKillPending())
499     Вызывает NavSys->UnregisterNavData(this)
501   Иначе
503     Вызывает NavSys->RequestRegistrationDeferred(*this)
```

<a id="sym-1482444"></a>

## ANavigationData::DoesSupportAgent

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 509 · function

```
bool ANavigationData::DoesSupportAgent(const FNavAgentProperties & AgentProps) const
```

Возвращает результат NavDataConfig.IsEquivalent с аргументами AgentProps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает NavDataConfig.IsEquivalent(AgentProps)
```

<a id="sym-1482445"></a>

## ANavigationData::EndPlay

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 514 · function

```
void ANavigationData::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 514–518

```
516 Вызывает UnregisterAndCleanUp()
517 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1482446"></a>

## ANavigationData::Destroyed

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 520 · function

```
void ANavigationData::Destroyed()
```

AST · строки 520–524

```
522 Вызывает UnregisterAndCleanUp()
523 Вызывает Super::Destroyed()
```

<a id="sym-1482447"></a>

## ANavigationData::UnregisterAndCleanUp

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 525 · function

```
void ANavigationData::UnregisterAndCleanUp()
```

AST · строки 525–539

```
527 Если (bRegistered)
529   Записывает в bRegistered значение false
530   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
531   Если (NavSys)
533     Вызывает NavSys->UnregisterNavData(this)
538 Вызывает CleanUp()
```

<a id="sym-1482448"></a>

## ANavigationData::CleanUp

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 541 · function

```
void ANavigationData::CleanUp()
```

Выполняет присваивание bRegistered из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 541–544

```
543 Записывает в bRegistered значение false
```

<a id="sym-1482449"></a>

## ANavigationData::ApplyWorldOffset

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 546 · function

```
void ANavigationData::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 546–549

```
547 Пустое тело функции.
```

<a id="sym-1482450"></a>

## ANavigationData::DestroyActor

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 551 · function

```
void ANavigationData::DestroyActor()
```

AST · строки 551–564

```
553 Объявляет — UWorld* World = GetWorld();
554 Если (World && World->IsEditorWorld() && !World->IsPlayInEditor())
557   Вызывает World->EditorDestroyActor(this, /*bShouldModifyLevel*/true)
559 Иначе
559   Если (World)
562     Вызывает Destroy(/*bNetForce*/false, /*bShouldModifyLevel*/false)
```

<a id="sym-1482451"></a>

## ANavigationData::CleanUpAndMarkPendingKill

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 566 · function

```
void ANavigationData::CleanUpAndMarkPendingKill()
```

AST · строки 566–589

```
568 Вызывает CleanUp()
572 Если (UE::Navigation::Private::bDestroyNavDataInCleanUpAndMarkPendingKill && IsValid(GetWorld()))
574   Вызывает Destroy()
576 Иначе
578   Вызывает SetActorHiddenInGame(true)
580   Если (UWorld* World = GetWorld())
583     Вызывает check(IsInGameThread())
584     Вызывает World->RemoveNetworkActor(this)
586   Вызывает MarkAsGarbage()
587   Вызывает MarkComponentsAsGarbage()
```

<a id="sym-1482452"></a>

## ANavigationData::SupportsRuntimeGeneration

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 591 · function

```
bool ANavigationData::SupportsRuntimeGeneration() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 591–594

```
593 Возвращает false
```

<a id="sym-1482453"></a>

## ANavigationData::SupportsStreaming

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 596 · function

```
bool ANavigationData::SupportsStreaming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 596–599

```
598 Возвращает false
```

<a id="sym-1482454"></a>

## ANavigationData::ConditionalConstructGenerator

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 601 · function

```
void ANavigationData::ConditionalConstructGenerator()
```

AST · строки 601–603

```
602 Пустое тело функции.
```

<a id="sym-1482455"></a>

## ANavigationData::RebuildAll

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 605 · function

```
void ANavigationData::RebuildAll()
```

AST · строки 605–639

```
607 Объявляет — const double LoadTime = FPlatformTime::Seconds();
609 Вызывает LoadBeforeGeneratorRebuild()
610 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
612 Если (UWorld* World = GetWorld())
614   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
615   Если (NavSys)
618     Вызывает NavSys->FlushPendingOperations()
622 Вызывает UE_LOGF(LogNavigationDataBuild, Display, "   %ls load time: %.2fs", ANSI_TO_TCHAR(__FUNCTION__), (FPlatformTime::Seconds() - LoadTime))
624 Вызывает PostLoadPreRebuild()
626 Вызывает ConditionalConstructGenerator()
628 Если (NavDataGenerator.IsValid())
630   Ветка препроцессора — #if WITH_EDITOR
631     Если (!IsBuildingOnLoad())
633       Вызывает MarkPackageDirty()
637   Вызывает NavDataGenerator->RebuildAll()
```

<a id="sym-1482456"></a>

## ANavigationData::EnsureBuildCompletion

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 641 · function

```
void ANavigationData::EnsureBuildCompletion()
```

AST · строки 641–647

```
643 Если (NavDataGenerator.IsValid())
645   Вызывает NavDataGenerator->EnsureBuildCompletion()
```

<a id="sym-1482457"></a>

## ANavigationData::CancelBuild

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 649 · function

```
void ANavigationData::CancelBuild()
```

AST · строки 649–655

```
651 Если (NavDataGenerator.IsValid())
653   Вызывает NavDataGenerator->CancelBuild()
```

<a id="sym-1482458"></a>

## ANavigationData::OnNavigationBoundsChanged

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 657 · function

```
void ANavigationData::OnNavigationBoundsChanged()
```

AST · строки 657–671

```
659 Вызывает UE_LOGF(LogNavigation, Log, "%s %ls", __FUNCTION__, *GetNameSafe(this))
662 Если (NavDataGenerator.Get() == nullptr)
664   Вызывает ConditionalConstructGenerator()
667 Если (NavDataGenerator.IsValid())
669   Вызывает NavDataGenerator->OnNavigationBoundsChanged()
```

<a id="sym-1482459"></a>

## ANavigationData::TickAsyncBuild

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 673 · function

```
void ANavigationData::TickAsyncBuild(float DeltaSeconds)
```

AST · строки 673–679

```
675 Если (NavDataGenerator.IsValid())
677   Вызывает NavDataGenerator->TickAsyncBuild(DeltaSeconds)
```

<a id="sym-1482460"></a>

## ANavigationData::RebuildDirtyAreas

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 681 · function

```
void ANavigationData::RebuildDirtyAreas(const TArray<FNavigationDirtyArea> & DirtyAreas)
```

AST · строки 681–714

```
683 Если (bRebuildingSuspended)
685   Если (bReachedSuspendedAreasMaxCount)
687     Завершает вызов без значения
690   Объявляет — const int32 TotalDirtyAreasCount = SuspendedDirtyAreas.Num() + DirtyAreas.Num();
691   Если (TotalDirtyAreasCount > UE::Navigation::Private::MaxDirtyAreasCountWhileSuspended)
695     Вызывает UE_VLOG_UELOG(this, LogNavigation, Display, TEXT("%s reached ai.navigation.MaxDirtyAreasCountWhileSuspended (%d). Ignoring dirty areas until rebuilding is unsuspended."), *GetName(), UE::Navigation::Private::MaxDirtyAreasCountWhileSuspended)
699     Записывает в bReachedSuspendedAreasMaxCount значение true
700     Вызывает SuspendedDirtyAreas.Empty()
702   Иначе
704     Вызывает SuspendedDirtyAreas.Append(DirtyAreas)
707 Иначе
709   Если (NavDataGenerator.IsValid())
711     Вызывает NavDataGenerator->RebuildDirtyAreas(DirtyAreas)
```

<a id="sym-1482461"></a>

## ANavigationData::SetRebuildingSuspended

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 716 · function

```
void ANavigationData::SetRebuildingSuspended(const bool bNewSuspend)
```

AST · строки 716–745

```
718 Если (bRebuildingSuspended != bNewSuspend)
720   Записывает в bRebuildingSuspended значение bNewSuspend
721   Вызывает UE_VLOG_UELOG(this, LogNavigation, Verbose, TEXT("%s nav generation %s") , *GetName(), bNewSuspend ? TEXT("SUSPENDED") : TEXT("ACTIVE"))
724   Если (bNewSuspend == false)
726     Если (bReachedSuspendedAreasMaxCount)
728       Вызывает UE_VLOG_UELOG(this, LogNavigation, Warning, TEXT("%s resuming nav generation after MaxDirtyAreasCountWhileSuspended was reached. This will rebuild the entire navigation data."), *GetName())
731       Записывает в bReachedSuspendedAreasMaxCount значение false
732       Вызывает RebuildAll()
734     Иначе
734       Если (SuspendedDirtyAreas.Num() > 0)
736         Вызывает UE_VLOG_UELOG(this, LogNavigation, Verbose, TEXT("%s resuming nav generation with %d dirty areas") , *GetName(), SuspendedDirtyAreas.Num())
740         Вызывает RebuildDirtyAreas(SuspendedDirtyAreas)
741         Вызывает SuspendedDirtyAreas.Empty()
```

<a id="sym-1482462"></a>

## ANavigationData::GetNavigableBounds

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 747 · function

```
TArray<FBox> ANavigationData::GetNavigableBounds() const
```

AST · строки 747–761

```
749 Объявляет — TArray<FBox> Result;
750 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<const UNavigationSystemV1>(GetWorld());
752 Если (NavSys)
757   Вызывает NavSys->GetNavigationBoundsForNavData(*this, Result)
760 Возвращает Result
```

<a id="sym-1482463"></a>

## ANavigationData::GetNavigableBoundsInLevel

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 763 · function

```
TArray<FBox> ANavigationData::GetNavigableBoundsInLevel(ULevel * InLevel) const
```

AST · строки 763–774

```
765 Объявляет — TArray<FBox> Result;
766 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<const UNavigationSystemV1>(GetWorld());
768 Если (NavSys)
770   Вызывает NavSys->GetNavigationBoundsForNavData(*this, Result, InLevel)
773 Возвращает Result
```

<a id="sym-1482464"></a>

## ANavigationData::DrawDebugPath

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 776 · function

```
void ANavigationData::DrawDebugPath(FNavigationPath * Path,const FColor PathColor,UCanvas * Canvas,const bool bPersistent,const float LifeTime,const uint32 NextPathPointIndex) const
```

Передаёт управление Path->DebugDraw с аргументами this, PathColor, Canvas, bPersistent, LifeTime, NextPathPointIndex. Сам вызов записан как отдельная инструкция.

AST · строки 776–779

```
778 Вызывает Path->DebugDraw(this, PathColor, Canvas, bPersistent, LifeTime, NextPathPointIndex)
```

<a id="sym-1482465"></a>

## ANavigationData::GetWorldTimeStamp

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 781 · function

```
double ANavigationData::GetWorldTimeStamp() const
```

AST · строки 781–785

```
783 Объявляет — const UWorld* World = GetWorld();
784 Возвращает World ? World->GetTimeSeconds() : 0.f
```

<a id="sym-1482466"></a>

## ANavigationData::OnNavAreaAdded

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 787 · function

```
void ANavigationData::OnNavAreaAdded(const UClass * NavAreaClass,int32 AgentIndex)
```

AST · строки 787–831

```
790 Объявляет — const UNavArea* DefArea = GetDefault<UNavArea>(const_cast<UClass*>(NavAreaClass));
791 Объявляет — const bool bIsMetaArea = DefArea != nullptr && DefArea->IsMetaArea();
792 Если (!DefArea || bIsMetaArea || !DefArea->IsSupportingAgent(AgentIndex))
794   Вызывает UE_VLOG_UELOG(this, LogNavigation, Verbose, TEXT("%s discarded area %s (valid:%s meta:%s validAgent[%d]:%s)"), *GetName(), *GetNameSafe(NavAreaClass), DefArea ? TEXT("yes") : TEXT("NO"), bIsMetaArea ? TEXT("YES") : TEXT("no"), AgentIndex, (DefArea && DefArea->IsSupportingAgent(AgentIndex)) ? TEXT("yes") : TEXT("NO"))
799   Завершает вызов без значения
803 Объявляет — FString AreaClassName = NavAreaClass->GetName();
804 Цикл — for (int32 i = 0; i < SupportedAreas.Num(); i++)
806   Если (SupportedAreas[i].AreaClassName == AreaClassName)
808     Записывает в SupportedAreas[i].AreaClass значение NavAreaClass
809     Вызывает AreaClassToIdMap.Add(NavAreaClass, SupportedAreas[i].AreaID)
810     Вызывает UE_VLOG_UELOG(this, LogNavigation, VeryVerbose, TEXT("%s: updated area %s with ID %d"), *GetFullName(), *AreaClassName, SupportedAreas[i].AreaID)
811     Завершает вызов без значения
816 Объявляет — const int32 MaxSupported = GetMaxSupportedAreas();
817 Если (SupportedAreas.Num() >= MaxSupported)
819   Вызывает UE_VLOG_UELOG(this, LogNavigation, Error, TEXT("%s can't support area %s - limit reached! (%d)"), *GetName(), *AreaClassName, MaxSupported)
820   Завершает вызов без значения
823 Объявляет — FSupportedAreaData NewAgentData;
824 Записывает в NewAgentData.AreaClass значение NavAreaClass
825 Записывает в NewAgentData.AreaClassName значение AreaClassName
826 Записывает в NewAgentData.AreaID значение GetNewAreaID(NavAreaClass)
827 Вызывает SupportedAreas.Add(NewAgentData)
828 Вызывает AreaClassToIdMap.Add(NavAreaClass, NewAgentData.AreaID)
830 Вызывает UE_VLOG_UELOG(this, LogNavigation, VeryVerbose, TEXT("  %s registered area %s with ID %d"), *GetPathName(), *AreaClassName, NewAgentData.AreaID)
```

<a id="sym-1482467"></a>

## ANavigationData::OnNavAreaEvent

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 833 · function

```
void ANavigationData::OnNavAreaEvent(const UClass * NavAreaClass,ENavAreaEvent::Type Event)
```

AST · строки 833–848

```
835 Если (Event == ENavAreaEvent::Registered)
837   Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<const UNavigationSystemV1>(GetWorld());
838   Объявляет — const int32 AgentIndex = NavSys->GetSupportedAgentIndex(this);
840   Вызывает OnNavAreaAdded(NavAreaClass, AgentIndex)
842 Иначе
844   Вызывает OnNavAreaRemoved(NavAreaClass)
847 Вызывает OnNavAreaChanged()
```

<a id="sym-1482468"></a>

## ANavigationData::OnNavAreaRemoved

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 850 · function

```
void ANavigationData::OnNavAreaRemoved(const UClass * NavAreaClass)
```

AST · строки 850–861

```
852 Цикл — for (int32 i = 0; i < SupportedAreas.Num(); i++)
854   Если (SupportedAreas[i].AreaClass == NavAreaClass)
856     Вызывает AreaClassToIdMap.Remove(NavAreaClass)
857     Вызывает SupportedAreas.RemoveAt(i)
858     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1482469"></a>

## ANavigationData::OnNavAreaChanged

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 863 · function

```
void ANavigationData::OnNavAreaChanged()
```

AST · строки 863–866

```
864 Пустое тело функции.
```

<a id="sym-1482470"></a>

## ANavigationData::ProcessNavAreas

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 868 · function

```
void ANavigationData::ProcessNavAreas(const TSet<const UClass * > & AreaClasses,int32 AgentIndex)
```

AST · строки 868–876

```
870 Перебор — for (const UClass* AreaClass : AreaClasses)
872   Вызывает OnNavAreaAdded(AreaClass, AgentIndex)
875 Вызывает OnNavAreaChanged()
```

<a id="sym-1482471"></a>

## ANavigationData::GetNewAreaID

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 878 · function

```
int32 ANavigationData::GetNewAreaID(const UClass * AreaClass) const
```

AST · строки 878–895

```
880 Объявляет — int TestId = 0;
881 Цикл с условием — while (TestId < SupportedAreas.Num())
883   Объявляет — const bool bIsTaken = IsAreaAssigned(TestId);
884   Если (bIsTaken)
886     Операция — TestId++
888   Иначе
890     Выходит из ближайшего цикла или switch — break;
894 Возвращает TestId
```

<a id="sym-1482472"></a>

## ANavigationData::GetAreaClass

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 897 · function

```
const UClass * ANavigationData::GetAreaClass(int32 AreaID) const
```

AST · строки 897–908

```
899 Цикл — for (int32 i = 0; i < SupportedAreas.Num(); i++)
901   Если (SupportedAreas[i].AreaID == AreaID)
903     Возвращает SupportedAreas[i].AreaClass
907 Возвращает NULL
```

<a id="sym-1482473"></a>

## ANavigationData::IsAreaAssigned

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 910 · function

```
bool ANavigationData::IsAreaAssigned(int32 AreaID) const
```

AST · строки 910–921

```
912 Цикл — for (int32 i = 0; i < SupportedAreas.Num(); i++)
914   Если (SupportedAreas[i].AreaID == AreaID)
916     Возвращает true
920 Возвращает false
```

<a id="sym-1482474"></a>

## ANavigationData::GetAreaID

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 923 · function

```
int32 ANavigationData::GetAreaID(const UClass * AreaClass) const
```

AST · строки 923–927

```
925 Объявляет — const int32* PtrId = AreaClassToIdMap.Find(AreaClass);
926 Возвращает PtrId ? *PtrId : INDEX_NONE
```

<a id="sym-1482475"></a>

## ANavigationData::SetNavRenderingEnabled

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 929 · function

```
void ANavigationData::SetNavRenderingEnabled(bool bEnable)
```

AST · строки 929–936

```
931 Если (bEnableDrawing != bEnable)
933   Записывает в bEnableDrawing значение bEnable
934   Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-1482476"></a>

## ANavigationData::UpdateCustomLink

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 938 · function

```
void ANavigationData::UpdateCustomLink(const INavLinkCustomInterface * CustomLink)
```

AST · строки 938–941

```
939 Пустое тело функции.
```

<a id="sym-1482477"></a>

## ANavigationData::GetQueryFilter

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 943 · function

```
FSharedConstNavQueryFilter ANavigationData::GetQueryFilter(TSubclassOf<UNavigationQueryFilter> FilterClass) const
```

Возвращает результат QueryFilters.FindRef с аргументами FilterClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 943–946

```
945 Возвращает QueryFilters.FindRef(FilterClass)
```

<a id="sym-1482478"></a>

## ANavigationData::StoreQueryFilter

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 948 · function

```
void ANavigationData::StoreQueryFilter(TSubclassOf<UNavigationQueryFilter> FilterClass,FSharedConstNavQueryFilter NavFilter)
```

Передаёт управление QueryFilters.Add с аргументами FilterClass, NavFilter. Сам вызов записан как отдельная инструкция.

AST · строки 948–951

```
950 Вызывает QueryFilters.Add(FilterClass, NavFilter)
```

<a id="sym-1482479"></a>

## ANavigationData::RemoveQueryFilter

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 953 · function

```
void ANavigationData::RemoveQueryFilter(TSubclassOf<UNavigationQueryFilter> FilterClass)
```

Передаёт управление QueryFilters.Remove с аргументами FilterClass. Сам вызов записан как отдельная инструкция.

AST · строки 953–956

```
955 Вызывает QueryFilters.Remove(FilterClass)
```

<a id="sym-1482480"></a>

## ANavigationData::LogMemUsed

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 958 · function

```
uint32 ANavigationData::LogMemUsed() const
```

AST · строки 958–979

```
960 Объявляет — SIZE_T ActivePathsMemSize = 0;
964 Объявляет — UE::TScopeLock PathLock(ActivePathsLock);
965 Записывает в ActivePathsMemSize значение ActivePaths.GetAllocatedSize()
968 Объявляет — const uint32 MemUsed = IntCastChecked<uint32>(ActivePathsMemSize + SupportedAreas.GetAllocatedSize() + QueryFilters.GetAllocatedSize() + AreaClassToIdMap.GetAllocatedSize());
971 Вызывает UE_VLOG_UELOG(this, LogNavigation, Display, TEXT("%s: ANavigationData: %u\n    self: %zu"), *GetName(), MemUsed, sizeof(ANavigationData))
973 Если (NavDataGenerator.IsValid())
975   Вызывает NavDataGenerator->LogMemUsed()
978 Возвращает MemUsed
```

<a id="sym-1482481"></a>

## ANavigationData::SetConfig

Source/Runtime/NavigationSystem/Private/NavigationData.cpp, строка 981 · function

```
void ANavigationData::SetConfig(const FNavDataConfig & Src)
```

AST · строки 981–985

```
983 Вызывает SetNavAgentProperties(Src)
984 Записывает в NavDataConfig значение Src
```

<a id="sym-1482482"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNavOctree,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1482483"></a>

## UE::NavigationHelper::Private::GetDirtyFlag

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 20 · function

```
ENavigationDirtyFlag UE::NavigationHelper::Private::GetDirtyFlag(const int32 UpdateFlags,const ENavigationDirtyFlag DefaultValue)
```

AST · строки 20–25

```
22 Возвращает ((UpdateFlags & FNavigationOctreeController::OctreeUpdate_Geometry) != 0) ? ENavigationDirtyFlag::All : ((UpdateFlags & FNavigationOctreeController::OctreeUpdate_Modifiers) != 0) ? ENavigationDirtyFlag::DynamicModifier : DefaultValue
```

<a id="sym-1482484"></a>

## FNavigationDataHandler::FNavigationDataHandler

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 28 · function

```
FNavigationDataHandler::FNavigationDataHandler(FNavigationOctreeController & InOctreeController,FNavigationDirtyAreasController & InDirtyAreasController)
```

AST · строки 28–30

```
29 Инициализирует — : OctreeController(InOctreeController), DirtyAreasController(InDirtyAreasController)
30 Пустое тело функции.
```

<a id="sym-1482485"></a>

## FNavigationDataHandler::ConstructNavOctree

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 32 · function

```
void FNavigationDataHandler::ConstructNavOctree(const FVector & Origin,const double Radius,const ENavDataGatheringModeConfig DataGatheringMode,const float GatheringNavModifiersWarningLimitTime)
```

AST · строки 32–42

```
34 Вызывает UE_LOGF(LogNavOctree, Log, "CREATE (Origin:%ls Radius:%.2f)", *Origin.ToString(), Radius)
36 Вызывает OctreeController.Reset()
37 Записывает в OctreeController.NavOctree значение MakeShareable(new FNavigationOctree(Origin, Radius))
38 Вызывает OctreeController.NavOctree->SetDataGatheringMode(DataGatheringMode)
39 Ветка препроцессора — #if !UE_BUILD_SHIPPING
40   Вызывает OctreeController.NavOctree->SetGatheringNavModifiersTimeLimitWarning(GatheringNavModifiersWarningLimitTime)
```

<a id="sym-1482486"></a>

## FNavigationDataHandler::RemoveFromNavOctree

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 44 · function

```
void FNavigationDataHandler::RemoveFromNavOctree(const FOctreeElementId2 & ElementId,const int32 UpdateFlags)
```

AST · строки 44–66

```
46 Если (ensure(OctreeController.IsValidElement(ElementId)))
48   Объявляет — const FNavigationOctreeElement& ElementData = OctreeController.NavOctree->GetElementById(ElementId);
50   Если (!ElementData.Data->bShouldSkipDirtyAreaOnAddOrRemove)
52     Объявляет — const ENavigationDirtyFlag DirtyFlag = UE::NavigationHelper::Private::GetDirtyFlag(UpdateFlags, ElementData.Data->GetDirtyFlag());
53     Вызывает DirtyAreasController.AddArea( ElementData.Bounds.GetBox(), DirtyFlag, [&ElementData] { return ElementData.Data->SourceElement; }, /*DirtyElement*/nullptr, "Remove from navoctree")
64   Вызывает OctreeController.RemoveNode(ElementId, ElementData.Data.Get().SourceElement.Get().GetHandle())
```

<a id="sym-1482487"></a>

## FNavigationDataHandler::RemoveFromNavOctree::__anonc42e9d3f0102

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 57 · function

```
FNavigationDataHandler::RemoveFromNavOctree::__anonc42e9d3f0102
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [&ElementData]
58 Возвращает ElementData.Data->SourceElement
```

<a id="sym-1482488"></a>

## FNavigationDataHandler::RegisterElementWithNavOctree

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 68 · function

```
FSetElementId FNavigationDataHandler::RegisterElementWithNavOctree(const TSharedRef<const FNavigationElement> & ElementRef,const int32 UpdateFlags)
```

AST · строки 68–120

```
70 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RegisterNavOctreeElement)
72 Объявляет — FSetElementId SetId;
73 Объявляет — const FNavigationElement& NavigationElement = ElementRef.Get();
75 Если (OctreeController.IsValid() == false)
77   Вызывает UE_LOGF(LogNavOctree, VeryVerbose, "IGNORE(%s) %ls: octree not created yet", __FUNCTION__, *NavigationElement.GetPathName())
79   Возвращает SetId
82 Если (OctreeController.IsNavigationOctreeLocked())
84   Вызывает UE_LOGF(LogNavOctree, Log, "IGNORE(%s) %ls: navigation octree locked", __FUNCTION__, *NavigationElement.GetPathName())
86   Возвращает SetId
89 Вызывает UE_LOGF(LogNavOctree, Log, "REG %ls", *NavigationElement.GetPathName())
91 Объявляет — bool bCanAdd = false;
92 Если (const TWeakObjectPtr<const UObject>& NavigationParent = NavigationElement.GetNavigationParent(); !NavigationParent.IsExplicitlyNull())
94   Вызывает OctreeController.AddChild(FNavigationElementHandle(NavigationParent), ElementRef)
95   Записывает в bCanAdd значение true
97 Иначе
99   Записывает в bCanAdd значение (OctreeController.HasElementNavOctreeId(NavigationElement.GetHandle()) == false)
102 Если (bCanAdd)
104   Объявляет — FNavigationDirtyElement UpdateInfo(ElementRef, UE::NavigationHelper::Private::GetDirtyFlag(UpdateFlags, ENavigationDirtyFlag::None), DirtyAreasController.bUseWorldPartitionedDynamicMode);
106   Записывает в SetId значение OctreeController.PendingUpdates.FindId(NavigationElement.GetHandle())
107   Если (SetId.IsValidId())
110     Записывает в UpdateInfo.ExplicitAreasToDirty значение OctreeController.PendingUpdates[SetId].ExplicitAreasToDirty
111     Записывает в OctreeController.PendingUpdates[SetId] значение UpdateInfo
113   Иначе
115     Записывает в SetId значение OctreeController.PendingUpdates.Add(UpdateInfo)
119 Возвращает SetId
```

<a id="sym-1482489"></a>

## FNavigationDataHandler::AddElementToNavOctree

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 122 · function

```
void FNavigationDataHandler::AddElementToNavOctree(const FNavigationDirtyElement & DirtyElement)
```

AST · строки 122–233

```
124 Вызывает check(OctreeController.IsValid())
125 Вызывает LLM_SCOPE_BYTAG(NavigationOctree)
128 Если (DirtyElement.bInvalidRequest)
130   Если (DirtyElement.bHasPrevData)
132     Вызывает DirtyAreasController.AddArea(DirtyElement.PrevBounds, DirtyElement.PrevFlags, [&DirtyElement] { return DirtyElement.NavigationElement; }, &DirtyElement, "Addition to navoctree (invalid request)")
142   Завершает вызов без значения
145 Объявляет — FNavigationOctreeElement OctreeElement(DirtyElement.NavigationElement);
146 Объявляет — const FNavigationElement& NavigationElement = DirtyElement.NavigationElement.Get();
148 Объявляет — const TWeakObjectPtr<const UObject> ElementWeakUObject = NavigationElement.GetWeakUObject();
149 Если (!ElementWeakUObject.IsExplicitlyNull())
151   Вызывает UE_VLOG_UELOG(ElementWeakUObject.Get(), LogNavOctree, Verbose, TEXT("Create FNavigationOctreeElement for %s"), *NavigationElement.GetPathName())
156 Если (DirtyAreasController.bUseWorldPartitionedDynamicMode)
158   Записывает в OctreeElement.Data->bLoadedData значение DirtyElement.bIsFromVisibilityChange || NavigationElement.IsFromLevelVisibilityChange()
161 Объявляет — const FBox ElementBounds = NavigationElement.GetBounds();
163 Если (const TWeakObjectPtr<const UObject>& NavigationParent = NavigationElement.GetNavigationParent(); !NavigationParent.IsExplicitlyNull())
165   Объявляет — const FNavigationElementHandle ParentKey(NavigationParent);
168   Объявляет — const FSetElementId ParentRequestId = OctreeController.PendingUpdates.FindId(ParentKey);
169   Объявляет — const FOctreeElementId2* ParentId = OctreeController.GetNavOctreeIdForElement(ParentKey);
170   Если (ParentRequestId.IsValidId() && ParentId == nullptr)
172     Объявляет — FNavigationDirtyElement& ParentDirtyElement = OctreeController.PendingUpdates[ParentRequestId];
173     Вызывает AddElementToNavOctree(ParentDirtyElement)
176     Записывает в ParentDirtyElement.bInvalidRequest значение true
179   Объявляет — const FOctreeElementId2* ElementId = ParentId ? ParentId : OctreeController.GetNavOctreeIdForElement(ParentKey);
180   Если (ElementId && ensure(OctreeController.IsValidElement(*ElementId)))
182     Вызывает UE_LOGF(LogNavOctree, Log, "ADD %ls to %ls", *NavigationElement.GetPathName(), *GetNameSafe(NavigationParent.Get()))
183     Вызывает OctreeController.NavOctree->AppendToNode(*ElementId, DirtyElement.NavigationElement, ElementBounds, OctreeElement)
185   Иначе
187     Вызывает UE_LOGF(LogNavOctree, Warning, "Can't add node [%ls] - parent [%ls] not found in octree!", *NavigationElement.GetPathName(), *GetNameSafe(NavigationParent.Get()))
192 Иначе
194   Вызывает OctreeController.NavOctree->AddNode(ElementBounds, OctreeElement)
195   Вызывает UE_SUPPRESS(LogNavOctree, Verbose, { const FOctreeElementId2* ElementId = OctreeController.GetNavOctreeIdForElement(DirtyElement.NavigationElement->GetHandle()); UE_VLOG_UELOG(NavigationElement.GetWeakUObject().Get(), LogNavOctree, Log, TEXT("ADD %s - %s"), *NavigationElement.GetPathName(), ElementId ? *LexToString(*ElementId) : TEXT("No element")); })
205 Объявляет — const ENavigationDirtyFlag DirtyFlag = DirtyElement.FlagsOverride != ENavigationDirtyFlag::None ? DirtyElement.FlagsOverride : OctreeElement.Data->GetDirtyFlag();
206 Если (OctreeElement.Data->bShouldSkipDirtyAreaOnAddOrRemove)
208   Если (DirtyElement.ExplicitAreasToDirty.Num() > 0)
210     Вызывает DirtyAreasController.AddAreas( DirtyElement.ExplicitAreasToDirty, DirtyFlag, [ElementOwner = DirtyElement.NavigationElement] { return ElementOwner; }, &DirtyElement, "Addition to navoctree")
221 Иначе
221   Если (!OctreeElement.IsEmpty())
223     Вызывает DirtyAreasController.AddArea( OctreeElement.Bounds.GetBox(), DirtyFlag, [ElementOwner = DirtyElement.NavigationElement] { return ElementOwner; }, &DirtyElement, "Addition to navoctree")
```

<a id="sym-1482490"></a>

## FNavigationDataHandler::AddElementToNavOctree::__anonc42e9d3f0202

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 135 · function

```
FNavigationDataHandler::AddElementToNavOctree::__anonc42e9d3f0202
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&DirtyElement]
136 Возвращает DirtyElement.NavigationElement
```

<a id="sym-1482491"></a>

## FNavigationDataHandler::AddElementToNavOctree::__anonc42e9d3f0302

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 214 · function

```
FNavigationDataHandler::AddElementToNavOctree::__anonc42e9d3f0302
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [ElementOwner = DirtyElement.NavigationElement]
215 Возвращает ElementOwner
```

<a id="sym-1482492"></a>

## FNavigationDataHandler::AddElementToNavOctree::__anonc42e9d3f0402

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 227 · function

```
FNavigationDataHandler::AddElementToNavOctree::__anonc42e9d3f0402
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [ElementOwner = DirtyElement.NavigationElement]
228 Возвращает ElementOwner
```

<a id="sym-1482493"></a>

## FNavigationDataHandler::UnregisterElementWithNavOctree

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 235 · function

```
bool FNavigationDataHandler::UnregisterElementWithNavOctree(const TSharedRef<const FNavigationElement> & ElementRef,const int32 UpdateFlags)
```

AST · строки 235–302

```
237 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_UnregisterNavOctreeElement)
239 Объявляет — const FNavigationElement& NavRelevantElement = ElementRef.Get();
240 Если (OctreeController.IsValid() == false)
242   Вызывает UE_LOGF(LogNavOctree, VeryVerbose, "IGNORE(%s) %ls: octree not created yet", __FUNCTION__, *NavRelevantElement.GetPathName())
244   Возвращает false
247 Если (OctreeController.IsNavigationOctreeLocked())
249   Вызывает UE_LOGF(LogNavOctree, Log, "IGNORE(%s) %ls: octree locked", __FUNCTION__, *ElementRef.Get().GetPathName())
251   Возвращает false
254 Объявляет — const FNavigationElementHandle NavRelevantElementHandle = NavRelevantElement.GetHandle();
256 Объявляет — const FOctreeElementId2* OctreeElementId = OctreeController.GetNavOctreeIdForElement(NavRelevantElementHandle);
257 Вызывает UE_VLOG_UELOG(NavRelevantElement.GetWeakUObject().Get(), LogNavOctree, Log, TEXT("UNREG %s %s"), *NavRelevantElement.GetPathName(), OctreeElementId ? *FString::Printf(TEXT("[exists %s]"), *LexToString(*OctreeElementId)) : TEXT("[doesn\'t exist]"))
261 Объявляет — bool bUnregistered = false;
263 Если (OctreeElementId != nullptr)
265   Вызывает RemoveFromNavOctree(*OctreeElementId, UpdateFlags)
266   Записывает в bUnregistered значение true
268 Иначе
268   Если (const bool bCanRemoveChildNode = (UpdateFlags & FNavigationOctreeController::OctreeUpdate_ParentChain) == 0)
270     Если (const TWeakObjectPtr<const UObject>& NavigationParent = NavRelevantElement.GetNavigationParent(); !NavigationParent.IsExplicitlyNull())
275       Объявляет — const FNavigationElementHandle ParentKey(NavigationParent);
276       Вызывает OctreeController.RemoveChild(ParentKey, ElementRef)
278       Если (const FNavigationRelevantData* NavigationData = OctreeController.GetDataForElement(ParentKey))
280         Вызывает UpdateNavOctreeParentChain(NavigationData->SourceElement)
286 Если (const bool bCanInvalidateQueue = (UpdateFlags & FNavigationOctreeController::OctreeUpdate_Refresh) == 0)
288   Объявляет — const FSetElementId RequestId = OctreeController.PendingUpdates.FindId(NavRelevantElementHandle);
289   Если (RequestId.IsValidId())
291     Объявляет — FNavigationDirtyElement& DirtyElement = OctreeController.PendingUpdates[RequestId];
295     Обновляет bUnregistered операцией |= с (DirtyElement.bInvalidRequest == false)
297     Записывает в DirtyElement.bInvalidRequest значение true
301 Возвращает bUnregistered
```

<a id="sym-1482494"></a>

## FNavigationDataHandler::UpdateNavOctreeElement

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 304 · function

```
void FNavigationDataHandler::UpdateNavOctreeElement(FNavigationElementHandle ElementHandle,const TSharedRef<const FNavigationElement> & UpdatedElement,int32 UpdateFlags)
```

AST · строки 304–361

```
306 Вызывает INC_DWORD_STAT(STAT_Navigation_UpdateNavOctree)
308 Если (OctreeController.IsValid() == false)
310   Вызывает UE_LOGF(LogNavOctree, VeryVerbose, "IGNORE(%s) %ls: octree not created yet", __FUNCTION__, *UpdatedElement.Get().GetPathName())
312   Завершает вызов без значения
315 Если (OctreeController.IsNavigationOctreeLocked())
317   Вызывает UE_LOGF(LogNavOctree, Log, "IGNORE(%s) %ls: octree locked", __FUNCTION__, *UpdatedElement.Get().GetPathName())
319   Завершает вызов без значения
323 Объявляет — FBox CurrentBounds;
324 Объявляет — ENavigationDirtyFlag CurrentFlags;
325 Объявляет — const bool bAlreadyExists = OctreeController.GetNavOctreeElementData(ElementHandle, CurrentFlags, CurrentBounds);
328 Обновляет UpdateFlags операцией |= с FNavigationOctreeController::OctreeUpdate_Refresh
332 Объявляет — TSharedRef<const FNavigationElement> LocalElementRef = UpdatedElement;
336 Вызывает UnregisterElementWithNavOctree(LocalElementRef, UpdateFlags)
338 Объявляет — const FSetElementId RequestId = RegisterElementWithNavOctree(LocalElementRef, UpdateFlags);
342 Если (RequestId.IsValidId())
344   Объявляет — FNavigationDirtyElement& UpdateInfo = OctreeController.PendingUpdates[RequestId];
345   Записывает в UpdateInfo.PrevFlags значение CurrentFlags
346   Если (UpdateInfo.PrevBounds.IsValid)
351     Обновляет UpdateInfo.PrevBounds операцией += с CurrentBounds
353   Иначе
355     Записывает в UpdateInfo.PrevBounds значение CurrentBounds
357   Записывает в UpdateInfo.bHasPrevData значение bAlreadyExists
360 Вызывает UpdateNavOctreeParentChain(UpdatedElement, /*bSkipElementOwnerUpdate=*/ true)
```

<a id="sym-1482495"></a>

## FNavigationDataHandler::UpdateNavOctreeParentChain

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 363 · function

```
void FNavigationDataHandler::UpdateNavOctreeParentChain(const TSharedRef<const FNavigationElement> & Element,const bool bSkipElementOwnerUpdate)
```

AST · строки 363–413

```
365 Объявляет — constexpr int32 UpdateFlags = FNavigationOctreeController::OctreeUpdate_ParentChain | FNavigationOctreeController::OctreeUpdate_Refresh;
367 Объявляет — TArray<const TSharedRef<const FNavigationElement>> ChildNodes;
368 Вызывает OctreeController.GetChildren(Element->GetHandle(), ChildNodes)
370 Объявляет — auto ElementOwnerUpdateFunc = [&]()->bool { bool bShouldRegisterChildren = true; if (bSkipElementOwnerUpdate == false) { // Use local shared reference to make sure to keep element alive to register back // since unregistering might remove the only reference. TSharedRef<const FNavigationElement> LocalElementRef = Element; // We don't want to register NavOctreeElement if owner was not already registered or queued // so we use Unregister/Register combo instead of UpdateNavOctreeElement if (UnregisterElementWithNavOctree(LocalElementRef, UpdateFlags)) { const FSetElementId NewId = RegisterElementWithNavOctree(LocalElementRef, UpdateFlags); bShouldRegisterChildren = NewId.IsValidId(); } else { bShouldRegisterChildren = false; } } return bShouldRegisterChildren; };
394 Если (ChildNodes.Num() == 0)
397   Вызывает ElementOwnerUpdateFunc()
398   Завершает вызов без значения
401 Перебор — for (const TSharedRef<const FNavigationElement>& ChildNode : ChildNodes)
403   Вызывает UnregisterElementWithNavOctree(ChildNode, UpdateFlags)
406 Если (const bool bShouldRegisterChildren = ElementOwnerUpdateFunc())
408   Перебор — for (const TSharedRef<const FNavigationElement>& ChildNode : ChildNodes)
410     Вызывает RegisterElementWithNavOctree(ChildNode, UpdateFlags)
```

<a id="sym-1482496"></a>

## FNavigationDataHandler::UpdateNavOctreeParentChain::__anonc42e9d3f0502

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 371 · function

```
bool FNavigationDataHandler::UpdateNavOctreeParentChain::__anonc42e9d3f0502()
```

Лямбда AST · строки 371–392

```
370 Захват лямбды — [&]
372 Объявляет — bool bShouldRegisterChildren = true;
373 Если (bSkipElementOwnerUpdate == false)
377   Объявляет — TSharedRef<const FNavigationElement> LocalElementRef = Element;
381   Если (UnregisterElementWithNavOctree(LocalElementRef, UpdateFlags))
383     Объявляет — const FSetElementId NewId = RegisterElementWithNavOctree(LocalElementRef, UpdateFlags);
384     Записывает в bShouldRegisterChildren значение NewId.IsValidId()
386   Иначе
388     Записывает в bShouldRegisterChildren значение false
391 Возвращает bShouldRegisterChildren
```

<a id="sym-1482497"></a>

## FNavigationDataHandler::UpdateNavOctreeElementBounds

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 415 · function

```
bool FNavigationDataHandler::UpdateNavOctreeElementBounds(const FNavigationElementHandle ElementHandle,const FBox & NewBounds,const TConstArrayView<FBox> DirtyAreas)
```

AST · строки 415–459

```
417 Объявляет — const FOctreeElementId2* ElementId = OctreeController.GetNavOctreeIdForElement(ElementHandle);
418 Если (ElementId != nullptr && ensure(OctreeController.IsValidElement(*ElementId)))
420   Вызывает OctreeController.NavOctree->UpdateNode(*ElementId, NewBounds)
423   Если (DirtyAreas.Num() > 0)
426     Записывает в ElementId значение OctreeController.GetNavOctreeIdForElement(ElementHandle)
427     Если (ElementId != nullptr && ensure(OctreeController.IsValidElement(*ElementId)))
429       Объявляет — const FNavigationOctreeElement& ElementData = OctreeController.NavOctree->GetElementById(*ElementId);
430       Вызывает DirtyAreasController.AddAreas( DirtyAreas, ElementData.Data->GetDirtyFlag(), [SourceElement = ElementData.Data->SourceElement] { return SourceElement; }, /*DirtyElement*/ nullptr, "Bounds change")
442   Возвращает true
446 Если (const FSetElementId PendingElementId = OctreeController.PendingUpdates.FindId(ElementHandle); PendingElementId.IsValidId())
448   Если (FNavigationDirtyElement& DirtyElement = OctreeController.PendingUpdates[PendingElementId]; !DirtyElement.bInvalidRequest)
450     Объявляет — const TSharedRef<FNavigationElement> Updated = MakeShared<FNavigationElement>(DirtyElement.NavigationElement.Get());
451     Вызывает Updated->SetBounds(NewBounds)
452     Записывает в DirtyElement.NavigationElement значение Updated
453     Вызывает DirtyElement.ExplicitAreasToDirty.Append(DirtyAreas)
454     Возвращает true
458 Возвращает false
```

<a id="sym-1482498"></a>

## FNavigationDataHandler::UpdateNavOctreeElementBounds::__anonc42e9d3f0602

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 434 · function

```
FNavigationDataHandler::UpdateNavOctreeElementBounds::__anonc42e9d3f0602
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [SourceElement = ElementData.Data->SourceElement]
435 Возвращает SourceElement
```

<a id="sym-1482499"></a>

## FNavigationDataHandler::FindElementsInNavOctree

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 461 · function

```
void FNavigationDataHandler::FindElementsInNavOctree(const FBox & QueryBox,const FNavigationOctreeFilter & Filter,TArray<FNavigationOctreeElement> & Elements)
```

AST · строки 461–476

```
463 Если (OctreeController.IsValid() == false)
465   Вызывает UE_LOGF(LogNavOctree, Warning, "FNavigationDataHandler::FindElementsInNavOctree gets called while NavOctree is null")
466   Завершает вызов без значения
469 Вызывает OctreeController.NavOctree->FindElementsWithBoundsTest(QueryBox, [&Elements, &Filter](const FNavigationOctreeElement& Element) { if (Element.IsMatchingFilter(Filter)) { Elements.Add(Element); } })
```

<a id="sym-1482500"></a>

## FNavigationDataHandler::FindElementsInNavOctree::__anonc42e9d3f0702

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 470 · function

```
FNavigationDataHandler::FindElementsInNavOctree::__anonc42e9d3f0702(const FNavigationOctreeElement& Element)
```

Лямбда AST · строки 470–475

```
469 Захват лямбды — [&Elements, &Filter]
471 Если (Element.IsMatchingFilter(Filter))
473   Вызывает Elements.Add(Element)
```

<a id="sym-1482501"></a>

## FNavigationDataHandler::ReplaceAreaInOctreeData

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 478 · function

```
bool FNavigationDataHandler::ReplaceAreaInOctreeData(const FNavigationElementHandle Element,const TSubclassOf<UNavArea> OldArea,const TSubclassOf<UNavArea> NewArea,const bool bReplaceChildClasses) const
```

AST · строки 478–522

```
484 Объявляет — FNavigationRelevantData* Data = OctreeController.GetMutableDataForElement(Element);
486 Если (Data == nullptr || Data->HasModifiers() == false)
488   Возвращает false
491 Перебор — for (FAreaNavModifier& AreaModifier : Data->Modifiers.GetMutableAreas())
493   Если (AreaModifier.GetAreaClass() == OldArea || (bReplaceChildClasses && AreaModifier.GetAreaClass()->IsChildOf(OldArea)))
496     Вызывает AreaModifier.SetAreaClass(NewArea)
499 Перебор — for (FSimpleLinkNavModifier& SimpleLink : Data->Modifiers.GetSimpleLinks())
501   Перебор — for (FNavigationLink& Link : SimpleLink.Links)
503     Если (Link.GetAreaClass() == OldArea || (bReplaceChildClasses && Link.GetAreaClass()->IsChildOf(OldArea)))
506       Вызывает Link.SetAreaClass(NewArea)
509   Перебор — for (FNavigationSegmentLink& Link : SimpleLink.SegmentLinks)
511     Если (Link.GetAreaClass() == OldArea || (bReplaceChildClasses && Link.GetAreaClass()->IsChildOf(OldArea)))
514       Вызывает Link.SetAreaClass(NewArea)
519 Вызывает ensureMsgf(Data->Modifiers.GetCustomLinks().IsEmpty(), TEXT("Not implemented yet"))
521 Возвращает true
```

<a id="sym-1482502"></a>

## FNavigationDataHandler::AddLevelCollisionToOctree

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 524 · function

```
void FNavigationDataHandler::AddLevelCollisionToOctree(ULevel & Level)
```

AST · строки 524–566

```
526 Ветка препроцессора — #if WITH_RECAST
527   Если (OctreeController.IsValid() && OctreeController.NavOctree->GetNavGeometryStoringMode() == FNavigationOctree::StoreNavGeometry)
530     Объявляет — const FNavigationElementHandle ElementKey(&Level);
531     Объявляет — const TArray<FVector>* LevelGeom = Level.GetStaticNavigableGeometry();
532     Объявляет — const FOctreeElementId2* ElementId = OctreeController.GetNavOctreeIdForElement(ElementKey);
534     Если (!ElementId && LevelGeom && LevelGeom->Num() > 0)
536       Объявляет — TSharedRef<const FNavigationElement> NavigationElement = MakeShared<const FNavigationElement>(Level, INDEX_NONE);
537       Объявляет — FNavigationOctreeElement BSPElem(NavigationElement);
540       Если (DirtyAreasController.bUseWorldPartitionedDynamicMode)
542         Записывает в BSPElem.Data->bLoadedData значение Level.HasVisibilityChangeRequestPending()
545       Вызывает FRecastGeometryExport::ExportVertexSoupGeometry(*LevelGeom, *BSPElem.Data)
547       Объявляет — const FBox& Bounds = BSPElem.Data->Bounds;
548       Если (!Bounds.GetExtent().IsNearlyZero())
550         Вызывает OctreeController.NavOctree->AddNode(Bounds, BSPElem)
551         Вызывает DirtyAreasController.AddArea( Bounds, ENavigationDirtyFlag::All, [SourceElement = NavigationElement] { return SourceElement; }, /*DirtyElement*/ nullptr, "Add level")
561         Вызывает UE_LOGF(LogNavOctree, Log, "ADD %ls", *NavigationElement.Get().GetPathName())
```

<a id="sym-1482503"></a>

## FNavigationDataHandler::AddLevelCollisionToOctree::__anonc42e9d3f0802

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 555 · function

```
FNavigationDataHandler::AddLevelCollisionToOctree::__anonc42e9d3f0802
```

Лямбда AST · строки 555–557

```
554 Захват лямбды — [SourceElement = NavigationElement]
556 Возвращает SourceElement
```

<a id="sym-1482504"></a>

## FNavigationDataHandler::RemoveLevelCollisionFromOctree

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 568 · function

```
void FNavigationDataHandler::RemoveLevelCollisionFromOctree(ULevel & Level)
```

AST · строки 568–579

```
570 Если (OctreeController.IsValid())
572   Объявляет — const FNavigationElementHandle NavigationElementHandle(&Level);
573   Если (const FOctreeElementId2* OctreeElementId = OctreeController.GetNavOctreeIdForElement(NavigationElementHandle))
575     Вызывает UE_LOGF(LogNavOctree, Log, "UNREG %ls %ls", *Level.GetPathName(), OctreeElementId ? TEXT("[exists]") : TEXT(""))
576     Вызывает RemoveFromNavOctree(*OctreeElementId, FNavigationOctreeController::OctreeUpdate_Geometry)
```

<a id="sym-1482505"></a>

## FNavigationDataHandler::ProcessPendingOctreeUpdates

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 581 · function

```
void FNavigationDataHandler::ProcessPendingOctreeUpdates()
```

AST · строки 581–599

```
583 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Navigation_ProcessPendingOctreeUpdates)
585 Если (OctreeController.NavOctree)
591   Цикл с условием — while (TSet<FNavigationDirtyElement, FNavigationDirtyElementKeyFunctions>::TIterator It = OctreeController.PendingUpdates.CreateIterator())
593     Объявляет — FNavigationDirtyElement DirtyElement = *It;
594     Вызывает It.RemoveCurrent()
595     Вызывает AddElementToNavOctree(DirtyElement)
598 Вызывает OctreeController.PendingUpdates.Empty(32)
```

<a id="sym-1482506"></a>

## FNavigationDataHandler::DemandLazyDataGathering

Source/Runtime/NavigationSystem/Private/NavigationDataHandler.cpp, строка 601 · function

```
void FNavigationDataHandler::DemandLazyDataGathering(FNavigationRelevantData & ElementData)
```

AST · строки 601–618

```
604 Вызывает OctreeController.NavOctree->DemandLazyDataGathering(ElementData)
607 Если (ElementData.IsPendingChildLazyModifiersGathering())
609   Объявляет — TArray<const TSharedRef<const FNavigationElement>> ChildNodes;
610   Вызывает OctreeController.GetChildren(ElementData.SourceElement->GetHandle(), ChildNodes)
612   Перебор — for (const TSharedRef<const FNavigationElement>& ChildNode : ChildNodes)
614     Вызывает OctreeController.NavOctree->DemandChildLazyDataGathering(ElementData, ChildNode.Get())
616   Записывает в ElementData.bPendingChildLazyModifiersGathering значение false
```

<a id="sym-1482507"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogNavigationDirtyArea)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1482508"></a>

## FNavigationDirtyAreasController::FNavigationDirtyAreasController

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 15 · function

```
FNavigationDirtyAreasController::FNavigationDirtyAreasController()
```

AST · строки 15–25

```
16 Инициализирует — : bCanAccumulateDirtyAreas(true) , bUseWorldPartitionedDynamicMode(false) #if !UE_BUILD_SHIPPING , bDirtyAreasReportedWhileAccumulationLocked(false) , bCanReportOversizedDirtyArea(false) , bNavigationBuildLocked(false)
23 Пустое тело функции.
```

<a id="sym-1482509"></a>

## FNavigationDirtyAreasController::ForceRebuildOnNextTick

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 27 · function

```
void FNavigationDirtyAreasController::ForceRebuildOnNextTick()
```

AST · строки 27–31

```
29 Объявляет — float MinTimeForUpdate = (DirtyAreasUpdateFreq != 0.f ? (1.0f / DirtyAreasUpdateFreq) : 0.f);
30 Записывает в DirtyAreasUpdateTime значение FMath::Max(DirtyAreasUpdateTime, MinTimeForUpdate)
```

<a id="sym-1482510"></a>

## UE::Navigation::Private::FindNavigationSystem

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 35 · function

```
const UNavigationSystemV1 * UE::Navigation::Private::FindNavigationSystem(const TArray<ANavigationData * > & NavDataSet)
```

AST · строки 35–51

```
37 Объявляет — const UNavigationSystemV1* NavSys = nullptr;
38 Перебор — for (const ANavigationData* NavData : NavDataSet)
40   Если (NavData)
42     Записывает в NavSys значение FNavigationSystem::GetCurrent<UNavigationSystemV1>(NavData->GetWorld())
43     Если (NavSys)
45       Возвращает NavSys
50 Возвращает NavSys
```

<a id="sym-1482511"></a>

## FNavigationDirtyAreasController::Tick

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 54 · function

```
void FNavigationDirtyAreasController::Tick(const float DeltaSeconds,const TArray<ANavigationData * > & NavDataSet,bool bForceRebuilding)
```

AST · строки 54–117

```
56 Обновляет DirtyAreasUpdateTime операцией += с DeltaSeconds
57 Объявляет — const bool bCanRebuildNow = bForceRebuilding || (DirtyAreasUpdateFreq != 0.f && DirtyAreasUpdateTime >= (1.0f / DirtyAreasUpdateFreq));
59 Если (DirtyAreas.Num() > 0 && bCanRebuildNow)
61   Объявляет — bool bIsUsingActiveTileGeneration = false;
62   Объявляет — TArray<FNavigationDirtyArea> SubAreaArray;
63   Вызывает SubAreaArray.Reserve(DirtyAreas.Num())
66   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_MakingSubAreas)
69   Объявляет — const UNavigationSystemV1* NavSys = UE::Navigation::Private::FindNavigationSystem(NavDataSet);
71   Объявляет — const TArray<FBox>* SeedsBoundsArrayPtr = nullptr;
72   Записывает в bIsUsingActiveTileGeneration значение NavSys && NavSys->IsActiveTilesGenerationEnabled()
73   Если (bIsUsingActiveTileGeneration)
75     Записывает в SeedsBoundsArrayPtr значение &NavSys->GetInvokersSeedBounds()
78   Перебор — for (const FNavigationDirtyArea& DirtyArea : DirtyAreas)
80     Объявляет — const FBox& AreaBound = DirtyArea.Bounds;
81     Если (!ensureMsgf(AreaBound.IsValid, TEXT("%hs Attempting to use DirtyArea.Bounds which are not valid. SourceObject: %s"), __FUNCTION__, *DirtyArea.GetSourceDescription()))
84       Переходит к следующей итерации — continue;
87     Если (SeedsBoundsArrayPtr != nullptr && SeedsBoundsArrayPtr->Num() > 0)
89       Перебор — for (const FBox& SeedBounds : *SeedsBoundsArrayPtr)
92         Объявляет — const FBox OverlapBox = AreaBound.Overlap(SeedBounds);
93         Если (OverlapBox.IsValid)
95           Вызывает SubAreaArray.Emplace(OverlapBox, DirtyArea.Flags, DirtyArea.OptionalSourceElement)
99     Иначе
101       Вызывает SubAreaArray.Emplace(DirtyArea)
106   Перебор — for (ANavigationData* NavData : NavDataSet)
108     Если (NavData)
110       Вызывает NavData->RebuildDirtyAreas(bIsUsingActiveTileGeneration ? SubAreaArray : DirtyAreas)
114   Записывает в DirtyAreasUpdateTime значение 0.f
115   Вызывает DirtyAreas.Reset()
```

<a id="sym-1482512"></a>

## FNavigationDirtyAreasController::AddArea

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 119 · function

```
void FNavigationDirtyAreasController::AddArea(const FBox & NewArea,const ENavigationDirtyFlag Flags,const TFunction<const TSharedPtr<const FNavigationElement> ()> & ElementProviderFunc,const FNavigationDirtyElement * DirtyElement,const FName & DebugReason)
```

Передаёт управление AddAreas с аргументами {NewArea}, Flags, ElementProviderFunc, DirtyElement, DebugReason. Сам вызов записан как отдельная инструкция.

AST · строки 119–123

```
122 Вызывает AddAreas({NewArea}, Flags, ElementProviderFunc, DirtyElement, DebugReason)
```

<a id="sym-1482513"></a>

## FNavigationDirtyAreasController::AddAreas

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 125 · function

```
void FNavigationDirtyAreasController::AddAreas(const TConstArrayView<FBox> NewAreas,const ENavigationDirtyFlag Flags,const TFunction<const TSharedPtr<const FNavigationElement> ()> & ElementProviderFunc,const FNavigationDirtyElement * DirtyElement,const FName & DebugReason)
```

AST · строки 125–235

```
127 Ветка препроцессора — #if !UE_BUILD_SHIPPING
129   Обновляет bDirtyAreasReportedWhileAccumulationLocked операцией |= с (Flags != ENavigationDirtyFlag::None) && !bCanAccumulateDirtyAreas
131   Вызывает checkf(NewAreas.Num() > 0, TEXT("All callers of this method are expected to provide at least one area."))
134 Объявляет — const TSharedPtr<const FNavigationElement> SourceElement = ElementProviderFunc ? ElementProviderFunc() : nullptr;
135 Если (bUseWorldPartitionedDynamicMode)
142   Если (const bool bIsFromVisibilityChange = (DirtyElement && DirtyElement->bIsFromVisibilityChange) || (SourceElement && SourceElement->IsFromLevelVisibilityChange()))
145     Если (const bool bIsIncludedInBaseNavmesh = (DirtyElement && DirtyElement->bIsInBaseNavmesh) || (SourceElement && SourceElement->IsInBaseNavigationData()))
147       Вызывает UE_LOGF(LogNavigationDirtyArea, VeryVerbose, "Ignoring dirtyness (visibility changed and in base navmesh). (element: %ls from: %ls)", *GetFullNameSafe(SourceElement.Get()), *DebugReason.ToString())
149       Завершает вызов без значения
154 Если (ShouldSkipObjectPredicate.IsBound())
156   Объявляет — const UObject* SourceObject = SourceElement ? SourceElement->GetWeakUObject().Get() : nullptr;
157   Если (SourceObject && ShouldSkipObjectPredicate.Execute(*SourceObject))
159     Завершает вызов без значения
163 Объявляет — int32 NumInvalidBounds = 0;
164 Объявляет — int32 NumEmptyBounds = 0;
165 Перебор — for (const FBox& NewArea : NewAreas)
167   Если (!NewArea.IsValid)
169     Операция — NumInvalidBounds++
170     Переходит к следующей итерации — continue;
173   Объявляет — const FVector2D BoundsSize(NewArea.GetSize());
174   Если (BoundsSize.IsNearlyZero())
176     Операция — NumEmptyBounds++
177     Переходит к следующей итерации — continue;
180   Ветка препроцессора — #if !UE_BUILD_SHIPPING
181     Объявляет — auto DumpExtraInfo = [SourceElement, DebugReason, BoundsSize, NewArea]() { const UObject* SourceObject = SourceElement ? SourceElement->GetWeakUObject().Get() : nullptr; FString ObjectInfo; if (const UObject* ObjectOwner = (SourceObject != nullptr ? SourceObject->GetOuter() : nullptr)) { UE_VLOG_BOX(ObjectOwner, LogNavigationDirtyArea, Log, NewArea, FColor::Red, TEXT("")); ObjectInfo = FString::Printf(TEXT(" | Element's owner: %s"), *GetFullNameSafe(ObjectOwner)); } // attempt to find the actor which is/contains SourceObject const AActor* Actor = Cast<AActor>(SourceObject); { const UObject* CurrentObject = SourceObject; while (!Actor && CurrentObject) { CurrentObject = CurrentObject->GetOuter(); Actor = Cast<AActor>(CurrentObject); } } FString ActorInfo; if (Actor) { // useful to have actor label for those placed in editor ActorInfo = FString::Printf(TEXT("| Actor: %s | Actor label: %s"), *GetFullNameSafe(Actor), *Actor->GetActorNameOrLabel()); } return FString::Printf(TEXT("From: %s | Object: %s %s | Bounds: %s %s"), *DebugReason.ToString(), *GetFullNameSafe(SourceObject), *ObjectInfo, *BoundsSize.ToString(), *ActorInfo); };
216     Если (ShouldReportOversizedDirtyArea() && BoundsSize.GetMax() > DirtyAreaWarningSizeThreshold)
218       Вызывает UE_LOGF(LogNavigationDirtyArea, Warning, "Adding an oversized dirty area: %ls | Threshold: %.2f", *DumpExtraInfo(), DirtyAreaWarningSizeThreshold)
220     Иначе
222       Вызывает UE_LOGF(LogNavigationDirtyArea, VeryVerbose, "Adding dirty area object: %ls", *DumpExtraInfo())
226   Если (Flags != ENavigationDirtyFlag::None && bCanAccumulateDirtyAreas)
228     Вызывает DirtyAreas.Add(FNavigationDirtyArea(NewArea, Flags, SourceElement))
232 Вызывает UE_CLOGF(NumInvalidBounds > 0 || NumEmptyBounds > 0, LogNavigationDirtyArea, Warning, "Skipped some dirty area creation due to: %d invalid bounds, %d empty bounds (element: %ls, from: %ls)", NumInvalidBounds, NumEmptyBounds, *GetFullNameSafe(SourceElement.Get()), *DebugReason.ToString())
```

<a id="sym-1482514"></a>

## FNavigationDirtyAreasController::AddAreas::__anonf63bed230102

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 182 · function

```
FNavigationDirtyAreasController::AddAreas::__anonf63bed230102()
```

Лямбда AST · строки 182–214

```
181 Захват лямбды — [SourceElement, DebugReason, BoundsSize, NewArea]
183 Объявляет — const UObject* SourceObject = SourceElement ? SourceElement->GetWeakUObject().Get() : nullptr;
184 Объявляет — FString ObjectInfo;
185 Если (const UObject* ObjectOwner = (SourceObject != nullptr ? SourceObject->GetOuter() : nullptr))
187   Вызывает UE_VLOG_BOX(ObjectOwner, LogNavigationDirtyArea, Log, NewArea, FColor::Red, TEXT(""))
188   Записывает в ObjectInfo значение FString::Printf(TEXT(" | Element's owner: %s"), *GetFullNameSafe(ObjectOwner))
192 Объявляет — const AActor* Actor = Cast<AActor>(SourceObject);
194 Объявляет — const UObject* CurrentObject = SourceObject;
195 Цикл с условием — while (!Actor && CurrentObject)
197   Записывает в CurrentObject значение CurrentObject->GetOuter()
198   Записывает в Actor значение Cast<AActor>(CurrentObject)
201 Объявляет — FString ActorInfo;
202 Если (Actor)
205   Записывает в ActorInfo значение FString::Printf(TEXT("| Actor: %s | Actor label: %s"), *GetFullNameSafe(Actor), *Actor->GetActorNameOrLabel())
208 Возвращает FString::Printf(TEXT("From: %s | Object: %s %s | Bounds: %s %s"), *DebugReason.ToString(), *GetFullNameSafe(SourceObject), *ObjectInfo, *BoundsSize.ToString(), *ActorInfo)
```

<a id="sym-1482515"></a>

## FNavigationDirtyAreasController::OnNavigationBuildLocked

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 237 · function

```
void FNavigationDirtyAreasController::OnNavigationBuildLocked()
```

AST · строки 237–242

```
239 Ветка препроцессора — #if !UE_BUILD_SHIPPING
240   Записывает в bNavigationBuildLocked значение true
```

<a id="sym-1482516"></a>

## FNavigationDirtyAreasController::OnNavigationBuildUnlocked

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 244 · function

```
void FNavigationDirtyAreasController::OnNavigationBuildUnlocked()
```

AST · строки 244–249

```
246 Ветка препроцессора — #if !UE_BUILD_SHIPPING
247   Записывает в bNavigationBuildLocked значение false
```

<a id="sym-1482517"></a>

## FNavigationDirtyAreasController::SetDirtyAreaWarningSizeThreshold

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 251 · function

```
void FNavigationDirtyAreasController::SetDirtyAreaWarningSizeThreshold(const float Threshold)
```

AST · строки 251–256

```
253 Ветка препроцессора — #if !UE_BUILD_SHIPPING
254   Записывает в DirtyAreaWarningSizeThreshold значение Threshold
```

<a id="sym-1482518"></a>

## FNavigationDirtyAreasController::SetUseWorldPartitionedDynamicMode

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 258 · function

```
void FNavigationDirtyAreasController::SetUseWorldPartitionedDynamicMode(bool bIsWPDynamic)
```

Выполняет присваивание bUseWorldPartitionedDynamicMode из bIsWPDynamic. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–261

```
260 Записывает в bUseWorldPartitionedDynamicMode значение bIsWPDynamic
```

<a id="sym-1482519"></a>

## FNavigationDirtyAreasController::SetCanReportOversizedDirtyArea

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 263 · function

```
void FNavigationDirtyAreasController::SetCanReportOversizedDirtyArea(bool bCanReport)
```

AST · строки 263–268

```
265 Ветка препроцессора — #if !UE_BUILD_SHIPPING
266   Записывает в bCanReportOversizedDirtyArea значение bCanReport
```

<a id="sym-1482520"></a>

## FNavigationDirtyAreasController::ShouldReportOversizedDirtyArea

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 271 · function

```
bool FNavigationDirtyAreasController::ShouldReportOversizedDirtyArea() const
```

AST · строки 271–274

```
273 Возвращает bNavigationBuildLocked == false && bCanReportOversizedDirtyArea && DirtyAreaWarningSizeThreshold >= 0.0f
```

<a id="sym-1482521"></a>

## FNavigationDirtyAreasController::Reset

Source/Runtime/NavigationSystem/Private/NavigationDirtyAreasController.cpp, строка 278 · function

```
void FNavigationDirtyAreasController::Reset()
```

AST · строки 278–287

```
281 Вызывает UE_LOGF(LogNavigationDirtyArea, VeryVerbose, "%s: Reseting All Dirty Areas. DirtyAreas.Num = [%d]",__FUNCTION__, DirtyAreas.Num())
283 Вызывает DirtyAreas.Reset()
284 Ветка препроцессора — #if !UE_BUILD_SHIPPING
285   Записывает в bDirtyAreasReportedWhileAccumulationLocked значение false
```

<a id="sym-1482522"></a>

## UNavNodeInterface::UNavNodeInterface

Source/Runtime/NavigationSystem/Private/NavigationInterfaces.cpp, строка 6 · function

```
UNavNodeInterface::UNavNodeInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–9

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-1482523"></a>

## UNavigationInvokerComponent::UNavigationInvokerComponent

Source/Runtime/NavigationSystem/Private/NavigationInvokerComponent.cpp, строка 9 · function

```
UNavigationInvokerComponent::UNavigationInvokerComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–17

```
10 Инициализирует — : Super(ObjectInitializer) , TileGenerationRadius(3000) , TileRemovalRadius(5000) , Priority(ENavigationInvokerPriority::Default)
15 Записывает в bAutoActivate значение true
16 Вызывает SupportedAgents.MarkInitialized()
```

<a id="sym-1482524"></a>

## UNavigationInvokerComponent::Activate

Source/Runtime/NavigationSystem/Private/NavigationInvokerComponent.cpp, строка 19 · function

```
void UNavigationInvokerComponent::Activate(bool bReset)
```

AST · строки 19–30

```
21 Вызывает Super::Activate(bReset)
23 Вызывает UNavigationSystemBase::OnNavigationInitStartStaticDelegate().AddUObject(this, &UNavigationInvokerComponent::OnNavigationInitStart)
25 Объявляет — AActor* Owner = GetOwner();
26 Если (Owner)
28   Вызывает UNavigationSystemV1::RegisterNavigationInvoker(*Owner, TileGenerationRadius, TileRemovalRadius, SupportedAgents, Priority)
```

<a id="sym-1482525"></a>

## UNavigationInvokerComponent::Deactivate

Source/Runtime/NavigationSystem/Private/NavigationInvokerComponent.cpp, строка 32 · function

```
void UNavigationInvokerComponent::Deactivate()
```

AST · строки 32–43

```
34 Вызывает Super::Deactivate()
36 Объявляет — AActor* Owner = GetOwner();
37 Если (Owner)
39   Вызывает UNavigationSystemV1::UnregisterNavigationInvoker(*Owner)
42 Вызывает UNavigationSystemBase::OnNavigationInitStartStaticDelegate().RemoveAll(this)
```

<a id="sym-1482526"></a>

## UNavigationInvokerComponent::PostInitProperties

Source/Runtime/NavigationSystem/Private/NavigationInvokerComponent.cpp, строка 45 · function

```
void UNavigationInvokerComponent::PostInitProperties()
```

AST · строки 45–49

```
47 Вызывает Super::PostInitProperties()
48 Вызывает SupportedAgents.MarkInitialized()
```

<a id="sym-1482527"></a>

## UNavigationInvokerComponent::RegisterWithNavigationSystem

Source/Runtime/NavigationSystem/Private/NavigationInvokerComponent.cpp, строка 51 · function

```
void UNavigationInvokerComponent::RegisterWithNavigationSystem(UNavigationSystemV1 & NavSys)
```

AST · строки 51–61

```
53 Если (IsActive())
55   Объявляет — AActor* Owner = GetOwner();
56   Если (Owner)
58     Вызывает NavSys.RegisterInvoker(*Owner, TileGenerationRadius, TileRemovalRadius, SupportedAgents, Priority)
```

<a id="sym-1482528"></a>

## UNavigationInvokerComponent::SetGenerationRadii

Source/Runtime/NavigationSystem/Private/NavigationInvokerComponent.cpp, строка 63 · function

```
void UNavigationInvokerComponent::SetGenerationRadii(const float GenerationRadius,const float RemovalRadius)
```

AST · строки 63–67

```
65 Записывает в TileGenerationRadius значение GenerationRadius
66 Записывает в TileRemovalRadius значение RemovalRadius
```

<a id="sym-1482529"></a>

## UNavigationInvokerComponent::OnNavigationInitStart

Source/Runtime/NavigationSystem/Private/NavigationInvokerComponent.cpp, строка 69 · function

```
void UNavigationInvokerComponent::OnNavigationInitStart(const UNavigationSystemBase & NavSys)
```

AST · строки 69–82

```
71 Если (NavSys.GetWorld() != GetWorld())
73   Завершает вызов без значения
76 Объявляет — AActor* Owner = GetOwner();
77 Если (Owner)
79   Вызывает UNavigationSystemV1::UnregisterNavigationInvoker(*Owner)
80   Вызывает UNavigationSystemV1::RegisterNavigationInvoker(*Owner, TileGenerationRadius, TileRemovalRadius, SupportedAgents, Priority)
```

<a id="sym-1482530"></a>

## UE::Navigation::Private::__anon55ff13fe0102

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 20 · function

```
UE::Navigation::Private::__anon55ff13fe0102(const TArray<FString>& Args, const UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 20–40

```
19 Захват лямбды — []
21 Если (const UNavigationObjectRepository* Repository = World->GetSubsystem<UNavigationObjectRepository>())
23   Объявляет — int32 NumElements = 0;
25   Вызывает Repository->ForEachNavigationElement([&OutputDevice, &NumElements](const TSharedRef<const FNavigationElement>& Element) { NumElements++; OutputDevice.Logf(ELogVerbosity::Log, TEXT("%s bounds: [%s] parent:'%s'"), *Element->GetPathName(), *Element->GetBounds().ToString(), *GetNameSafe(Element->GetNavigationParent().Get())); })
34   Вызывает OutputDevice.Logf(ELogVerbosity::Log, TEXT("Total: %d elements"), NumElements)
36 Иначе
38   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed since it was unable to find the navigation repository"))
```

<a id="sym-1482531"></a>

## UE::Navigation::Private::__anon55ff13fe0102::__anon55ff13fe0202

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 26 · function

```
UE::Navigation::Private::__anon55ff13fe0102::__anon55ff13fe0202(const TSharedRef<const FNavigationElement>& Element)
```

Лямбда AST · строки 26–32

```
25 Захват лямбды — [&OutputDevice, &NumElements]
27 Операция — NumElements++
28 Вызывает OutputDevice.Logf(ELogVerbosity::Log, TEXT("%s bounds: [%s] parent:'%s'"), *Element->GetPathName(), *Element->GetBounds().ToString(), *GetNameSafe(Element->GetNavigationParent().Get()))
```

<a id="sym-1482532"></a>

## UNavigationObjectRepository::AddNavigationElement

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 44 · function

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::AddNavigationElement(FNavigationElement && Element,const ENotifyOnSuccess NotifyOnSuccess)
```

AST · строки 44–69

```
46 Ветка препроцессора — #if DO_ENSURE // We don't want to execute the Find at all for targets where ensures are disabled
48   Вызывает UE_MT_SCOPED_READ_ACCESS(NavElementAccessDetector)
50   Если (!ensureMsgf(NavRelevantElements.Find(Element.GetHandle()) == nullptr, TEXT("Same element can't be registered twice.")))
52     Возвращает nullptr
57 Объявляет — const TSharedRef SharedElement(MakeShared<FNavigationElement>(MoveTemp(Element)));
59 Вызывает UE_MT_SCOPED_WRITE_ACCESS(NavElementAccessDetector)
60 Вызывает NavRelevantElements.Emplace(Element.GetHandle(), SharedElement)
63 Если (NotifyOnSuccess == ENotifyOnSuccess::Yes)
65   Операция — (void)OnNavigationElementAddedDelegate.ExecuteIfBound(SharedElement)
68 Возвращает SharedElement.ToSharedPtr()
```

<a id="sym-1482533"></a>

## UNavigationObjectRepository::RemoveNavigationElement

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 71 · function

```
void UNavigationObjectRepository::RemoveNavigationElement(const FNavigationElementHandle Handle)
```

AST · строки 71–81

```
73 Вызывает UE_MT_SCOPED_WRITE_ACCESS(NavElementAccessDetector)
75 Объявляет — TSharedPtr<FNavigationElement> Element;
76 Если (ensureMsgf(NavRelevantElements.RemoveAndCopyValue(Handle, Element), TEXT("Navigation element can't be removed since it was not registered or already unregistered)")))
79   Операция — (void)OnNavigationElementRemovedDelegate.ExecuteIfBound(Element.ToSharedRef())
```

<a id="sym-1482534"></a>

## UNavigationObjectRepository::ForEachNavigationElement

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 83 · function

```
void UNavigationObjectRepository::ForEachNavigationElement(TFunctionRef<void (const TSharedRef<const FNavigationElement> &)> PerElementCallback) const
```

AST · строки 83–94

```
85 Вызывает UE_MT_SCOPED_READ_ACCESS(NavElementAccessDetector)
87 Цикл — for (auto It = NavRelevantElements.CreateConstIterator(); It; ++It)
89   Если (const TSharedPtr<const FNavigationElement>& Element = It.Value())
91     Вызывает PerElementCallback(Element.ToSharedRef())
```

<a id="sym-1482535"></a>

## UNavigationObjectRepository::RegisterNavRelevantObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 96 · function

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::RegisterNavRelevantObject(const INavRelevantInterface & NavRelevantObject)
```

AST · строки 96–99

```
98 Возвращает RegisterNavRelevantObjectInternal(NavRelevantObject, *Cast<UObject>(&NavRelevantObject), ENotifyOnSuccess::Yes)
```

<a id="sym-1482536"></a>

## UNavigationObjectRepository::ShouldCreateSubsystem

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 101 · function

```
bool UNavigationObjectRepository::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 101–105

```
103 Возвращает (Super::ShouldCreateSubsystem(Outer)) && GetDefault<UNavigationSystemV1>()->ShouldCreateNavigationSystemInstance(Cast<UWorld>(Outer))
```

<a id="sym-1482537"></a>

## UNavigationObjectRepository::RegisterNavRelevantObjectInternal

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 107 · function

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::RegisterNavRelevantObjectInternal(const INavRelevantInterface & NavRelevantInterface,const UObject & NavRelevantObject,const ENotifyOnSuccess NotifyOnSuccess)
```

AST · строки 107–161

```
115 Если (const TSharedPtr<FNavigationElement> ExistingElement = GetMutableNavigationElementForUObject(&NavRelevantObject))
117   Объявляет — const FBox PreviousBounds = ExistingElement->GetBounds();
118   Объявляет — const FNavigationElementHandle Handle = ExistingElement->GetHandle();
123   Объявляет — const TSharedRef<FNavigationElement> NewElement = MakeShared<FNavigationElement>(NavRelevantInterface);
125   Вызывает UE_MT_SCOPED_WRITE_ACCESS(NavElementAccessDetector)
126   Вызывает NavRelevantElements.Emplace(Handle, NewElement)
129   Если (NotifyOnSuccess == ENotifyOnSuccess::Yes)
131     Операция — (void)OnNavigationElementAddedDelegate.ExecuteIfBound(NewElement)
134   Вызывает UE_LOGF(LogNavigation, VeryVerbose, "%s [already registered - updating] (%ls:%ls) Bounds: [%ls]->[%ls]", __FUNCTION__, *GetNameSafe(NavRelevantObject.GetOuter()), *GetNameSafe(&NavRelevantObject), *PreviousBounds.ToString(), *NewElement->GetBounds().ToString())
138   Возвращает NewElement
141 Если (NavRelevantInterface.IsNavigationRelevant())
143   Если (const TSharedPtr<const FNavigationElement> SharedElement = AddNavigationElement(FNavigationElement(NavRelevantInterface), NotifyOnSuccess))
145     Вызывает UE_MT_SCOPED_WRITE_ACCESS(NavElementAccessDetector)
146     Вызывает ObjectsToHandleMap.Emplace(FObjectKey(&NavRelevantObject), SharedElement->GetHandle())
148     Вызывает UE_LOGF(LogNavigation, VeryVerbose, "%s [registered] (%ls:%ls) Bounds: [%ls]", __FUNCTION__, *GetNameSafe(NavRelevantObject.GetOuter()), *GetNameSafe(&NavRelevantObject), *NavRelevantInterface.GetNavigationBounds().ToString())
152     Возвращает SharedElement
155   Возвращает nullptr
158 Вызывает UE_LOGF(LogNavigation, VeryVerbose, "%s [skipped: not relevant] (%ls:%ls)", __FUNCTION__, *GetNameSafe(NavRelevantObject.GetOuter()), *GetNameSafe(&NavRelevantObject))
160 Возвращает nullptr
```

<a id="sym-1482538"></a>

## UNavigationObjectRepository::UnregisterNavRelevantObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 163 · function

```
void UNavigationObjectRepository::UnregisterNavRelevantObject(const INavRelevantInterface & NavRelevantObject)
```

AST · строки 163–166

```
165 Вызывает UnregisterNavRelevantObject(Cast<UObject>(&NavRelevantObject))
```

<a id="sym-1482539"></a>

## UNavigationObjectRepository::UnregisterNavRelevantObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 168 · function

```
void UNavigationObjectRepository::UnregisterNavRelevantObject(const UObject * NavRelevantObject)
```

AST · строки 168–184

```
170 Вызывает UE_LOGF(LogNavigation, VeryVerbose, "%s (%ls:%ls)", __FUNCTION__, NavRelevantObject ? *GetNameSafe(NavRelevantObject->GetOuter()) : TEXT("null outer"), *GetNameSafe(NavRelevantObject))
174 Объявляет — FNavigationElementHandle Handle;
176 Вызывает UE_MT_SCOPED_WRITE_ACCESS(NavElementAccessDetector)
177 Вызывает ObjectsToHandleMap.RemoveAndCopyValue(FObjectKey(NavRelevantObject), Handle)
180 Если (Handle)
182   Вызывает RemoveNavigationElement(Handle)
```

<a id="sym-1482540"></a>

## UNavigationObjectRepository::GetNavigationElementForHandle

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 186 · function

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::GetNavigationElementForHandle(const FNavigationElementHandle Handle) const
```

Возвращает результат GetMutableNavigationElementForHandle с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает GetMutableNavigationElementForHandle(Handle)
```

<a id="sym-1482541"></a>

## UNavigationObjectRepository::GetMutableNavigationElementForHandle

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 191 · function

```
TSharedPtr<FNavigationElement> UNavigationObjectRepository::GetMutableNavigationElementForHandle(const FNavigationElementHandle Handle) const
```

AST · строки 191–201

```
193 Вызывает UE_MT_SCOPED_READ_ACCESS(NavElementAccessDetector)
195 Если (const TSharedPtr<FNavigationElement>* Element = NavRelevantElements.Find(Handle))
197   Возвращает *Element
200 Возвращает nullptr
```

<a id="sym-1482542"></a>

## UNavigationObjectRepository::GetNavigationElementHandleForUObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 203 · function

```
FNavigationElementHandle UNavigationObjectRepository::GetNavigationElementHandleForUObject(const UObject * NavRelevantObject) const
```

AST · строки 203–213

```
205 Вызывает UE_MT_SCOPED_READ_ACCESS(NavElementAccessDetector)
207 Если (const FNavigationElementHandle* Handle = ObjectsToHandleMap.Find(FObjectKey(Cast<UObject>(NavRelevantObject))))
209   Возвращает *Handle
212 Возвращает FNavigationElementHandle::Invalid
```

<a id="sym-1482543"></a>

## UNavigationObjectRepository::GetNavigationElementForUObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 215 · function

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::GetNavigationElementForUObject(const UObject * NavRelevantObject) const
```

Возвращает результат GetMutableNavigationElementForUObject с аргументами NavRelevantObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает GetMutableNavigationElementForUObject(NavRelevantObject)
```

<a id="sym-1482544"></a>

## UNavigationObjectRepository::GetMutableNavigationElementForUObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 220 · function

```
TSharedPtr<FNavigationElement> UNavigationObjectRepository::GetMutableNavigationElementForUObject(const UObject * NavRelevantObject) const
```

AST · строки 220–233

```
222 Вызывает UE_MT_SCOPED_READ_ACCESS(NavElementAccessDetector)
224 Если (const FNavigationElementHandle* Handle = ObjectsToHandleMap.Find(FObjectKey(NavRelevantObject)))
226   Если (const TSharedPtr<FNavigationElement>* Element = NavRelevantElements.Find(*Handle))
228     Возвращает *Element
232 Возвращает nullptr
```

<a id="sym-1482545"></a>

## UNavigationObjectRepository::UpdateNavigationElementForUObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 235 · function

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::UpdateNavigationElementForUObject(const INavRelevantInterface & NavRelevantInterface,const UObject & NavRelevantObject)
```

Возвращает результат RegisterNavRelevantObjectInternal с аргументами NavRelevantInterface, NavRelevantObject, ENotifyOnSuccess::No. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–244

```
243 Возвращает RegisterNavRelevantObjectInternal(NavRelevantInterface, NavRelevantObject, ENotifyOnSuccess::No)
```

<a id="sym-1482546"></a>

## UNavigationObjectRepository::RegisterCustomNavLinkObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 246 · function

```
void UNavigationObjectRepository::RegisterCustomNavLinkObject(INavLinkCustomInterface & CustomNavLinkObject)
```

AST · строки 246–262

```
249 Вызывает UE_MT_SCOPED_WRITE_ACCESS(NavElementAccessDetector)
251 Ветка препроцессора — #if DO_ENSURE // We don't want to execute the Find at all for targets where ensures are disabled
252   Если (!ensureMsgf(CustomLinkObjects.Find(&CustomNavLinkObject) == INDEX_NONE, TEXT("Same interface pointer can't be registered twice.")))
254     Завершает вызов без значения
258 Вызывает CustomLinkObjects.Emplace(&CustomNavLinkObject)
261 Вызывает OnCustomNavLinkObjectRegistered.ExecuteIfBound(CustomNavLinkObject)
```

<a id="sym-1482547"></a>

## UNavigationObjectRepository::UnregisterCustomNavLinkObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.cpp, строка 264 · function

```
void UNavigationObjectRepository::UnregisterCustomNavLinkObject(INavLinkCustomInterface & CustomNavLinkObject)
```

AST · строки 264–272

```
267 Вызывает UE_MT_SCOPED_WRITE_ACCESS(NavElementAccessDetector)
268 Вызывает ensureMsgf(CustomLinkObjects.Remove(&CustomNavLinkObject) > 0, TEXT("Interface can't be removed since it was not registered or already unregistered)"))
271 Вызывает OnCustomNavLinkObjectUnregistered.ExecuteIfBound(CustomNavLinkObject)
```

<a id="sym-1482548"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FOnNavRelevantObjectRegistrationEvent,INavRelevantInterface &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNavRelevantObjectRegistrationEvent,INavRelevantInterface &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1482549"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FOnNavigationElementRegistrationEvent,const TSharedRef<const FNavigationElement> &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNavigationElementRegistrationEvent,const TSharedRef<const FNavigationElement> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1482550"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCustomNavLinkObjectRegistrationEvent,INavLinkCustomInterface &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCustomNavLinkObjectRegistrationEvent,INavLinkCustomInterface &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1482551"></a>

## UNavigationObjectRepository::AddNavigationElement

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 46 · prototype

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::AddNavigationElement(FNavigationElement && Element,ENotifyOnSuccess NotifyOnSuccess=ENotifyOnSuccess::Yes)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482532)

Комментарий исходника

```
Adds the provided navigation element to the list of registered elements.
@param Element Reference to the navigation element to register.
@param NotifyOnSuccess Indicates if OnNavigationElementRegisteredDelegate must be broadcast on successful registration.
@return Handle to the registered element.
@note Method will assert if the same element is registered twice.
```

<a id="sym-1482552"></a>

## UNavigationObjectRepository::RemoveNavigationElement

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 53 · prototype

```
void UNavigationObjectRepository::RemoveNavigationElement(FNavigationElementHandle Handle)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482533)

Комментарий исходника

```
Removes the navigation element associated with the provided handle from the list of registered elements.
@param Handle Handle to the element to unregister.
@note Method will assert if the element can't be removed (i.e., not registered or already unregistered).
```

<a id="sym-1482553"></a>

## UNavigationObjectRepository::ForEachNavigationElement

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 58 · prototype

```
void UNavigationObjectRepository::ForEachNavigationElement(TFunctionRef<void (const TSharedRef<const FNavigationElement> &)>) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482534)

Комментарий исходника

```
Iterates through all registered navigation elements and call provided function with the element as parameter.
```

<a id="sym-1482554"></a>

## UNavigationObjectRepository::RegisterNavRelevantObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 65 · prototype

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::RegisterNavRelevantObject(const INavRelevantInterface & NavRelevantObject)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482535)

Комментарий исходника

```
Adds the provided object implementing INavRelevantInterface to the list of registered navigation relevant objects.
@param NavRelevantObject INavRelevantInterface of the object to register.
@note Method will also assert if same interface pointers is registered twice.
```

<a id="sym-1482555"></a>

## UNavigationObjectRepository::UnregisterNavRelevantObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 72 · prototype

```
void UNavigationObjectRepository::UnregisterNavRelevantObject(const INavRelevantInterface & NavRelevantObject)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482538)

Комментарий исходника

```
Removes the provided interface from the list of registered navigation relevant objects.
@param NavRelevantObject INavRelevantInterface of the object to unregister.
@note Method will also assert if interface can't be removed (i.e. not registered or already unregistered).
```

<a id="sym-1482556"></a>

## UNavigationObjectRepository::UnregisterNavRelevantObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 79 · prototype

```
void UNavigationObjectRepository::UnregisterNavRelevantObject(const UObject * NavRelevantObject)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482539)

Комментарий исходника

```
Removes the provided object from the list of registered navigation relevant objects.
@param NavRelevantObject INavRelevantInterface of the object to unregister.
@note Method will also assert if interface can't be removed (i.e. not registered or already unregistered).
```

<a id="sym-1482557"></a>

## UNavigationObjectRepository::GetNavigationElementHandleForUObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 86 · prototype

```
FNavigationElementHandle UNavigationObjectRepository::GetNavigationElementHandleForUObject(const UObject * NavRelevantObject) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482542)

Комментарий исходника

```
Returns the handle associated with the specific UObject if it is registered in the repository.
@param NavRelevantObject The UObject for which the handle must be retrieved.
@return The handle associated with the specified UObject if already registered, an invalid handle otherwise.
```

<a id="sym-1482558"></a>

## UNavigationObjectRepository::GetNavigationElementForUObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 94 · prototype

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::GetNavigationElementForUObject(const UObject * NavRelevantObject) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482543)

Комментарий исходника

```
Returns a shared pointer to the FNavigationElement created for a registered UObject.
@param NavRelevantObject The UObject for which the FNavigationElement must be retrieved.
@return A valid shared pointer if the specified UObject is registered and an associated FNavigationElement was created,
null pointer otherwise.
```

<a id="sym-1482559"></a>

## UNavigationObjectRepository::GetMutableNavigationElementForUObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 102 · prototype

```
TSharedPtr<FNavigationElement> UNavigationObjectRepository::GetMutableNavigationElementForUObject(const UObject * NavRelevantObject) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482544)

Комментарий исходника

```
Returns a shared pointer to the mutable FNavigationElement created for a registered UObject.
@param NavRelevantObject The UObject for which the FNavigationElement must be retrieved.
@return A valid shared pointer if the specified UObject is registered and an associated FNavigationElement was created,
null pointer otherwise.
```

<a id="sym-1482560"></a>

## UNavigationObjectRepository::UpdateNavigationElementForUObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 113 · prototype

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::UpdateNavigationElementForUObject(const INavRelevantInterface & NavRelevantInterface,const UObject & NavRelevantObject)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482545)

Комментарий исходника

```
Returns a shared pointer to the FNavigationElement created for a registered UObject.
This method will not handle other navigation structure updates (e.g., NavigationOctree)
and should only be used by the NavigationSystem.
@param NavRelevantInterface The interface to use to update an existing element
@param NavRelevantObject The UObject for which the FNavigationElement must be retrieved.
@return A valid shared pointer if the specified UObject is registered and an associated FNavigationElement was created,
null pointer otherwise.
```

<a id="sym-1482561"></a>

## UNavigationObjectRepository::GetNavigationElementForHandle

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 120 · prototype

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::GetNavigationElementForHandle(FNavigationElementHandle Handle) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482540)

Комментарий исходника

```
Returns a shared pointer to the FNavigationElement associated with the provided handle.
@param Handle The handle for which the FNavigationElement must be retrieved.
@return A valid shared pointer if a FNavigationElement associated with the provided handle was registered, null pointer otherwise.
```

<a id="sym-1482562"></a>

## UNavigationObjectRepository::GetMutableNavigationElementForHandle

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 127 · prototype

```
TSharedPtr<FNavigationElement> UNavigationObjectRepository::GetMutableNavigationElementForHandle(FNavigationElementHandle Handle) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482541)

Комментарий исходника

```
Returns a shared pointer to the mutable FNavigationElement associated with the provided handle.
@param Handle The handle for which the FNavigationElement must be retrieved.
@return A valid shared pointer if a FNavigationElement associated with the provided handle was registered, null pointer otherwise.
```

<a id="sym-1482563"></a>

## UNavigationObjectRepository::RegisterCustomNavLinkObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 134 · prototype

```
void UNavigationObjectRepository::RegisterCustomNavLinkObject(INavLinkCustomInterface & CustomNavLinkObject)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482546)

Комментарий исходника

```
Adds the provided interface to the list of registered custom navigation links.
@param CustomNavLinkObject INavLinkCustomInterface of the object to register.
@note Method will also assert if same interface pointers is registered twice.
```

<a id="sym-1482564"></a>

## UNavigationObjectRepository::UnregisterCustomNavLinkObject

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 141 · prototype

```
void UNavigationObjectRepository::UnregisterCustomNavLinkObject(INavLinkCustomInterface & CustomNavLinkObject)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482547)

Комментарий исходника

```
Removes the provided interface from the list of registered custom navigation links.
@param CustomNavLinkObject INavLinkCustomInterface of the object to unregister.
@note Method will also assert if interface can't be removed (i.e. not registered or already unregistered).
```

<a id="sym-1482565"></a>

## UNavigationObjectRepository::GetCustomLinks

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 147 · function

```
TConstArrayView<TWeakInterfacePtr<INavLinkCustomInterface>> UNavigationObjectRepository::GetCustomLinks() const
```

AST · строки 147–150

```
149 Возвращает CustomLinkObjects
```

<a id="sym-1482566"></a>

## UNavigationObjectRepository::GetNumRegisteredElements

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 153 · function

```
int32 UNavigationObjectRepository::GetNumRegisteredElements() const
```

Возвращает результат NavRelevantElements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает NavRelevantElements.Num()
```

<a id="sym-1482567"></a>

## UNavigationObjectRepository::GetNumRegisteredUObjects

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 159 · function

```
int32 UNavigationObjectRepository::GetNumRegisteredUObjects() const
```

Возвращает результат ObjectsToHandleMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает ObjectsToHandleMap.Num()
```

<a id="sym-1482568"></a>

## UNavigationObjectRepository::GetNumRegisteredCustomLinks

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 165 · function

```
int32 UNavigationObjectRepository::GetNumRegisteredCustomLinks() const
```

Возвращает результат CustomLinkObjects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает CustomLinkObjects.Num()
```

<a id="sym-1482569"></a>

## UNavigationObjectRepository::ShouldCreateSubsystem

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 183 · prototype

```
bool UNavigationObjectRepository::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1483.md#sym-1482536)

<a id="sym-1482570"></a>

## UNavigationObjectRepository::RegisterNavRelevantObjectInternal

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 187 · prototype

```
TSharedPtr<const FNavigationElement> UNavigationObjectRepository::RegisterNavRelevantObjectInternal(const INavRelevantInterface & NavRelevantInterface,const UObject & NavRelevantObject,ENotifyOnSuccess NotifyOnSuccess)
```

[Разбор связанной реализации](symbols-1483.md#sym-1482537)

<a id="sym-1482571"></a>

## UNavigationObjectRepository::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Source/Runtime/NavigationSystem/Private/NavigationObjectRepository.h, строка 199 · prototype

```
UNavigationObjectRepository::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(NavElementAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1951)

Комментарий исходника

```
Multi thread access detector used to validate accesses to the maps of registered UObjects and FNavigationElement
```

<a id="sym-1482572"></a>

## LLM_DEFINE_TAG

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 10 · prototype

```
LLM_DEFINE_TAG(NavigationOctree)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1482573"></a>

## FNavigationOctree::FNavigationOctree

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 32 · function

```
FNavigationOctree::FNavigationOctree(const FVector & Origin,FVector::FReal Radius)
```

AST · строки 32–42

```
33 Инициализирует — : TOctree2<FNavigationOctreeElement, FNavigationOctreeSemantics>(Origin, Radius) , DefaultGeometryGatheringMode(ENavDataGatheringMode::Instant) , bGatherGeometry(false) , NodesMemory(0) #if !UE_BUILD_SHIPPING , GatheringNavModifiersTimeLimitWarning(-1.0f)
41 Вызывает INC_DWORD_STAT_BY( STAT_NavigationMemory, sizeof(*this) )
```

<a id="sym-1482574"></a>

## FNavigationOctree::~FNavigationOctree

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 45 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FNavigationOctree::~FNavigationOctree()
```

AST · строки 45–51

```
47 Вызывает DEC_DWORD_STAT_BY( STAT_NavigationMemory, sizeof(*this) )
48 Вызывает DEC_MEMORY_STAT_BY(STAT_Navigation_CollisionTreeMemory, NodesMemory)
50 Вызывает ElementToOctreeId.Empty()
```

<a id="sym-1482575"></a>

## FNavigationOctree::SetDataGatheringMode

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 54 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FNavigationOctree::SetDataGatheringMode(ENavDataGatheringModeConfig Mode)
```

AST · строки 54–58

```
56 Вызывает check(Mode != ENavDataGatheringModeConfig::Invalid)
57 Записывает в DefaultGeometryGatheringMode значение ENavDataGatheringMode(Mode)
```

<a id="sym-1482576"></a>

## FNavigationOctree::SetNavigableGeometryStoringMode

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 60 · function

```
void FNavigationOctree::SetNavigableGeometryStoringMode(ENavGeometryStoringMode NavGeometryMode)
```

AST · строки 60–63

```
62 Записывает в bGatherGeometry значение (NavGeometryMode == FNavigationOctree::StoreNavGeometry)
```

<a id="sym-1482577"></a>

## FNavigationOctree::DemandLazyDataGathering

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 65 · function

```
void FNavigationOctree::DemandLazyDataGathering(FNavigationRelevantData & ElementData)
```

AST · строки 65–123

```
67 Вызывает LLM_SCOPE_BYTAG(NavigationOctree)
69 Объявляет — bool bShrink = false;
70 Объявляет — const int32 OrgElementMemory = IntCastChecked<int32>(ElementData.GetGeometryAllocatedSize());
72 Если (ElementData.IsPendingLazyGeometryGathering() == true && ElementData.SupportsGatheringGeometrySlices() == false)
74   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_LazyGeometryExport)
76   Вызывает GeometryExportDelegate.ExecuteIfBound(ElementData.SourceElement.Get(), ElementData)
77   Записывает в bShrink значение true
80   Записывает в ElementData.bPendingLazyGeometryGathering значение false
83 Если (ElementData.IsPendingLazyModifiersGathering())
85   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RecastNavMeshGenerator_LazyModifiersExport)
87   Ветка препроцессора — #if !UE_BUILD_SHIPPING
88     Объявляет — const bool bCanOutputDurationWarning = GatheringNavModifiersTimeLimitWarning >= 0.0f;
89     Объявляет — const double StartTime = bCanOutputDurationWarning ? FPlatformTime::Seconds() : 0.0f;
92   Вызывает ElementData.SourceElement->NavigationDataExportDelegate.ExecuteIfBound(ElementData.SourceElement.Get(), ElementData)
93   Записывает в ElementData.bPendingLazyModifiersGathering значение false
94   Записывает в bShrink значение true
96   Ветка препроцессора — #if !UE_BUILD_SHIPPING
98     Если (bCanOutputDurationWarning)
100       Объявляет — const double DeltaTime = FPlatformTime::Seconds() - StartTime;
101       Если (DeltaTime > GatheringNavModifiersTimeLimitWarning)
103         Вызывает UE_LOGF(LogNavigation, Warning, "The time (%f sec) for gathering navigation data on a navigation element exceeded the time limit (%f sec) | Element = %ls", DeltaTime, GatheringNavModifiersTimeLimitWarning, *ElementData.SourceElement->GetName())
112 Если (bShrink)
117   Вызывает ElementData.ValidateAndShrink()
120 Объявляет — const int32 ElementMemoryChange = IntCastChecked<int32>(ElementData.GetGeometryAllocatedSize()) - OrgElementMemory;
121 Обновляет NodesMemory операцией += с ElementMemoryChange
122 Вызывает INC_MEMORY_STAT_BY(STAT_Navigation_CollisionTreeMemory, ElementMemoryChange)
```

<a id="sym-1482578"></a>

## FNavigationOctree::DemandChildLazyDataGathering

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 125 · function

```
void FNavigationOctree::DemandChildLazyDataGathering(FNavigationRelevantData & ElementData,const FNavigationElement & ChildElement) const
```

AST · строки 125–136

```
127 Вызывает LLM_SCOPE_BYTAG(NavigationOctree)
129 Если (IsLazyGathering(ChildElement))
131   Если (ChildElement.NavigationDataExportDelegate.ExecuteIfBound(ChildElement, ElementData))
133     Вызывает ElementData.ValidateAndShrink()
```

<a id="sym-1482579"></a>

## FNavigationOctree::SetGatheringNavModifiersTimeLimitWarning

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 139 · function

```
void FNavigationOctree::SetGatheringNavModifiersTimeLimitWarning(const float Threshold)
```

Выполняет присваивание GatheringNavModifiersTimeLimitWarning из Threshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в GatheringNavModifiersTimeLimitWarning значение Threshold
```

<a id="sym-1482580"></a>

## FNavigationOctree::IsLazyGathering

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 145 · function

```
bool FNavigationOctree::IsLazyGathering(const FNavigationElement & NavigationElement) const
```

AST · строки 145–152

```
147 Объявляет — const ENavDataGatheringMode GatheringMode = NavigationElement.GetGeometryGatheringMode();
148 Объявляет — const bool bDoInstantGathering = ((GatheringMode == ENavDataGatheringMode::Default && DefaultGeometryGatheringMode == ENavDataGatheringMode::Instant) || GatheringMode == ENavDataGatheringMode::Instant);
151 Возвращает !bDoInstantGathering
```

<a id="sym-1482581"></a>

## FNavigationOctree::AddNode

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 154 · function

```
void FNavigationOctree::AddNode(const FBox & Bounds,FNavigationOctreeElement & OctreeElement)
```

AST · строки 154–256

```
156 Вызывает LLM_SCOPE_BYTAG(NavigationOctree)
158 Объявляет — const TSharedRef<const FNavigationElement>& ElementRef = OctreeElement.Data->SourceElement;
159 Объявляет — const FNavigationElement& SourceElement = ElementRef.Get();
161 Вызывает UE_LOGF(LogNavigation, VeryVerbose, "%s: '%ls' bounds: [%ls]", __FUNCTION__, *SourceElement.GetName(), *Bounds.ToString())
163 Ветка препроцессора — #if !UE_BUILD_SHIPPING
164   Если (UE::NavigationOctree::Private::bValidateConsistencyWhenAddingNode)
166     Если (const INavRelevantInterface* NavRelevantInterface = Cast<INavRelevantInterface>(SourceElement.GetWeakUObject().Get()))
173       Если (const FBox NewBounds = NavRelevantInterface->GetNavigationBounds(); !Bounds.Equals(NewBounds))
175         Вызывает UE_LOGF(LogNavigation, Warning, "%s: '%ls' bounds changed between element's creation and its addition to the octree: [%ls] --> [%ls]", __FUNCTION__, *SourceElement.GetName(), *Bounds.ToString(), *NewBounds.ToString())
179       Если (const UObject* NewParent = NavRelevantInterface->GetNavigationParent(); NewParent != SourceElement.GetNavigationParent())
181         Вызывает UE_LOGF(LogNavigation, Warning, "%s: '%ls' parent changed between element's creation and its addition to the octree: [%ls] --> [%ls]", __FUNCTION__, *SourceElement.GetName(), *GetNameSafe(SourceElement.GetNavigationParent().Get()), *GetNameSafe(NewParent))
188 Если (UNLIKELY(!Bounds.IsValid || Bounds.GetSize().IsNearlyZero()))
190   Вызывает UE_LOGF(LogNavigation, Warning, "%s: %ls bounds, ignoring %ls.", __FUNCTION__, !Bounds.IsValid ? TEXT("Invalid") : TEXT("Empty"), *SourceElement.GetFullName())
191   Завершает вызов без значения
194 Записывает в OctreeElement.Bounds значение Bounds
195 Записывает в OctreeElement.Data->bShouldSkipDirtyAreaOnAddOrRemove значение !SourceElement.GetDirtyAreaOnRegistration()
199 Если (OctreeElement.Data->IsEmpty())
201   Объявляет — const bool bDoInstantGathering = !IsLazyGathering(SourceElement);
203   Если (bGatherGeometry)
205     Если (bDoInstantGathering)
207       Вызывает GeometryExportDelegate.ExecuteIfBound(SourceElement, *OctreeElement.Data)
209     Иначе
211       Записывает в OctreeElement.Data->bPendingLazyGeometryGathering значение true
212       Записывает в OctreeElement.Data->bSupportsGatheringGeometrySlices значение SourceElement.GeometrySliceExportDelegate.IsBound()
216   Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_GatheringNavigationModifiersSync)
217   Если (bDoInstantGathering)
219     Ветка препроцессора — #if !UE_BUILD_SHIPPING
220       Объявляет — const bool bCanOutputDurationWarning = GatheringNavModifiersTimeLimitWarning >= 0.0f;
221       Объявляет — const double StartTime = bCanOutputDurationWarning ? FPlatformTime::Seconds() : 0.0f;
224     Вызывает SourceElement.NavigationDataExportDelegate.ExecuteIfBound(SourceElement, *OctreeElement.Data)
226     Ветка препроцессора — #if !UE_BUILD_SHIPPING
228       Если (bCanOutputDurationWarning)
230         Если (const double DeltaTime = FPlatformTime::Seconds() - StartTime; DeltaTime > GatheringNavModifiersTimeLimitWarning)
232           Вызывает UE_LOGF(LogNavigation, Warning, "The time (%f sec) for gathering navigation data on a navigation element exceeded the time limit (%f sec) | Element = %ls", DeltaTime, GatheringNavModifiersTimeLimitWarning, *SourceElement.GetName())
240   Иначе
242     Записывает в OctreeElement.Data->bPendingLazyModifiersGathering значение true
248   Вызывает OctreeElement.ValidateAndShrink()
251 Объявляет — const int32 ElementMemory = OctreeElement.GetAllocatedSize();
252 Обновляет NodesMemory операцией += с ElementMemory
253 Вызывает INC_MEMORY_STAT_BY(STAT_Navigation_CollisionTreeMemory, ElementMemory)
255 Вызывает AddElement(OctreeElement)
```

<a id="sym-1482582"></a>

## FNavigationOctree::AppendToNode

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 258 · function

```
void FNavigationOctree::AppendToNode(const FOctreeElementId2 & Id,const TSharedRef<const FNavigationElement> & ElementRef,const FBox & Bounds,FNavigationOctreeElement & Element)
```

AST · строки 258–291

```
260 Вызывает LLM_SCOPE_BYTAG(NavigationOctree)
262 Объявляет — const FNavigationOctreeElement OrgData = GetElementById(Id);
264 Записывает в Element значение OrgData
265 Записывает в Element.Bounds значение Bounds + OrgData.Bounds.GetBox()
267 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_GatheringNavigationModifiersSync)
268 Если (IsLazyGathering(ElementRef.Get()))
270   Записывает в Element.Data->bPendingChildLazyModifiersGathering значение true
272 Иначе
274   Вызывает ElementRef->NavigationDataExportDelegate.ExecuteIfBound(ElementRef.Get(), *Element.Data)
280 Вызывает Element.ValidateAndShrink()
282 Объявляет — const int32 OrgElementMemory = OrgData.GetAllocatedSize();
283 Объявляет — const int32 NewElementMemory = Element.GetAllocatedSize();
284 Объявляет — const int32 MemoryDelta = NewElementMemory - OrgElementMemory;
286 Обновляет NodesMemory операцией += с MemoryDelta
287 Вызывает INC_MEMORY_STAT_BY(STAT_Navigation_CollisionTreeMemory, MemoryDelta)
289 Вызывает RemoveElement(Id)
290 Вызывает AddElement(Element)
```

<a id="sym-1482583"></a>

## FNavigationOctree::UpdateNode

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 293 · function

```
void FNavigationOctree::UpdateNode(const FOctreeElementId2 & Id,const FBox & NewBounds)
```

AST · строки 293–299

```
295 Объявляет — FNavigationOctreeElement ElementCopy = GetElementById(Id);
296 Вызывает RemoveElement(Id)
297 Записывает в ElementCopy.Bounds значение NewBounds
298 Вызывает AddElement(ElementCopy)
```

<a id="sym-1482584"></a>

## FNavigationOctree::RemoveNode

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 301 · function

```
void FNavigationOctree::RemoveNode(const FOctreeElementId2 & Id)
```

AST · строки 301–309

```
303 Объявляет — const FNavigationOctreeElement& Element = GetElementById(Id);
304 Объявляет — const int32 ElementMemory = Element.GetAllocatedSize();
305 Обновляет NodesMemory операцией -= с ElementMemory
306 Вызывает DEC_MEMORY_STAT_BY(STAT_Navigation_CollisionTreeMemory, ElementMemory)
308 Вызывает RemoveElement(Id)
```

<a id="sym-1482585"></a>

## FNavigationOctree::GetDataForID

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 311 · function

```
const FNavigationRelevantData * FNavigationOctree::GetDataForID(const FOctreeElementId2 & Id) const
```

AST · строки 311–314

```
313 Возвращает Id.IsValidId() ? &*GetElementById(Id).Data : nullptr
```

<a id="sym-1482586"></a>

## FNavigationOctree::GetMutableDataForID

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 316 · function

```
FNavigationRelevantData * FNavigationOctree::GetMutableDataForID(const FOctreeElementId2 & Id)
```

AST · строки 316–319

```
318 Возвращает Id.IsValidId() ? &*GetElementById(Id).Data : nullptr
```

<a id="sym-1482587"></a>

## FNavigationOctree::SetElementIdImpl

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 321 · function

```
void FNavigationOctree::SetElementIdImpl(const FNavigationElementHandle ElementHandle,const FOctreeElementId2 Id)
```

Передаёт управление ElementToOctreeId.Add с аргументами ElementHandle, Id. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает ElementToOctreeId.Add(ElementHandle, Id)
```

<a id="sym-1482588"></a>

## FNavigationOctreeSemantics::SetElementId

Source/Runtime/NavigationSystem/Private/NavigationOctree.cpp, строка 332 · function

```
FORCENOINLINE void FNavigationOctreeSemantics::SetElementId(FOctree & OctreeOwner,const FNavigationOctreeElement & Element,const FOctreeElementId2 Id)
```

AST · строки 332–335

```
334 Вызывает static_cast<FNavigationOctree&>(OctreeOwner).SetElementIdImpl(Element.Data.Get().SourceElement.Get().GetHandle(), Id)
```

<a id="sym-1482589"></a>

## FNavigationOctreeController::Reset

Source/Runtime/NavigationSystem/Private/NavigationOctreeController.cpp, строка 10 · function

```
void FNavigationOctreeController::Reset()
```

AST · строки 10–18

```
12 Если (NavOctree.IsValid())
14   Вызывает NavOctree->Destroy()
15   Записывает в NavOctree значение nullptr
17 Вызывает PendingUpdates.Empty(32)
```

<a id="sym-1482590"></a>

## FNavigationOctreeController::HasPendingUpdateForElement

Source/Runtime/NavigationSystem/Private/NavigationOctreeController.cpp, строка 20 · function

```
bool FNavigationOctreeController::HasPendingUpdateForElement(const FNavigationElementHandle Element) const
```

Возвращает результат PendingUpdates.Contains с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает PendingUpdates.Contains(Element)
```

<a id="sym-1482591"></a>

## FNavigationOctreeController::SetNavigableGeometryStoringMode

Source/Runtime/NavigationSystem/Private/NavigationOctreeController.cpp, строка 25 · function

```
void FNavigationOctreeController::SetNavigableGeometryStoringMode(FNavigationOctree::ENavGeometryStoringMode NavGeometryMode)
```

AST · строки 25–29

```
27 Вызывает check(NavOctree.IsValid())
28 Вызывает NavOctree->SetNavigableGeometryStoringMode(NavGeometryMode)
```

<a id="sym-1482592"></a>

## FNavigationOctreeController::GetNavOctreeElementData

Source/Runtime/NavigationSystem/Private/NavigationOctreeController.cpp, строка 31 · function

```
bool FNavigationOctreeController::GetNavOctreeElementData(const FNavigationElementHandle Element,ENavigationDirtyFlag & OutDirtyFlags,FBox & OutDirtyBounds)
```

AST · строки 31–44

```
33 Объявляет — const FOctreeElementId2* ElementId = GetNavOctreeIdForElement(Element);
34 Если (ElementId != nullptr && IsValidElement(*ElementId))
37   Объявляет — const FNavigationOctreeElement& ElementData = NavOctree->GetElementById(*ElementId);
38   Записывает в OutDirtyFlags значение ElementData.Data->GetDirtyFlag()
39   Записывает в OutDirtyBounds значение ElementData.Bounds.GetBox()
40   Возвращает true
43 Возвращает false
```

<a id="sym-1482593"></a>

## FNavigationOctreeController::GetDataForElement

Source/Runtime/NavigationSystem/Private/NavigationOctreeController.cpp, строка 46 · function

```
const FNavigationRelevantData * FNavigationOctreeController::GetDataForElement(const FNavigationElementHandle Element) const
```

AST · строки 46–54

```
48 Если (const FOctreeElementId2* ElementId = GetNavOctreeIdForElement(Element); IsValidElement(ElementId))
50   Возвращает NavOctree->GetDataForID(*ElementId)
53 Возвращает nullptr
```

<a id="sym-1482594"></a>

## FNavigationOctreeController::GetMutableDataForElement

Source/Runtime/NavigationSystem/Private/NavigationOctreeController.cpp, строка 56 · function

```
FNavigationRelevantData * FNavigationOctreeController::GetMutableDataForElement(const FNavigationElementHandle Element)
```

AST · строки 56–64

```
58 Если (const FOctreeElementId2* ElementId = GetNavOctreeIdForElement(Element); IsValidElement(ElementId))
60   Возвращает NavOctree->GetMutableDataForID(*ElementId)
63 Возвращает nullptr
```

<a id="sym-1482595"></a>

## FNavigationPath::FNavigationPath

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 26 · function

```
FNavigationPath::FNavigationPath()
```

AST · строки 26–41

```
27 Инициализирует — : GoalActorAsNavAgent(nullptr) , SourceActorAsNavAgent(nullptr) , PathType(FNavigationPath::Type) , bDoAutoUpdateOnInvalidation(true) , bIgnoreInvalidation(false) , bUpdateStartPointOnRepath(true) , bUpdateEndPointOnRepath(true) , bWaitingForRepath(false) , bUseOnPathUpdatedNotify(false) , LastUpdateTimeStamp(-1.f) // indicates that it has not been set , GoalActorLocationTetherDistanceSq(-1.f) , GoalActorLastLocation(FVector::ZeroVector)
40 Вызывает InternalResetNavigationPath()
```

<a id="sym-1482596"></a>

## FNavigationPath::FNavigationPath

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 43 · function

```
FNavigationPath::FNavigationPath(const TArray<FVector> & Points,AActor * InBase)
```

AST · строки 43–68

```
44 Инициализирует — : GoalActorAsNavAgent(nullptr) , SourceActorAsNavAgent(nullptr) , PathType(FNavigationPath::Type) , bDoAutoUpdateOnInvalidation(true) , bIgnoreInvalidation(false) , bUpdateStartPointOnRepath(true) , bUpdateEndPointOnRepath(true) , bWaitingForRepath(false) , bUseOnPathUpdatedNotify(false) , LastUpdateTimeStamp(-1.f) // indicates that it has not been set , GoalActorLocationTetherDistanceSq(-1.f) , GoalActorLastLocation(FVector::ZeroVector)
57 Вызывает InternalResetNavigationPath()
58 Вызывает MarkReady()
60 Записывает в Base значение InBase
62 Вызывает PathPoints.AddZeroed(Points.Num())
63 Цикл — for (int32 i = 0; i < Points.Num(); i++)
65   Объявляет — FBasedPosition BasedPoint(InBase, Points[i]);
66   Записывает в PathPoints[i] значение FNavPathPoint(*BasedPoint)
```

<a id="sym-1482597"></a>

## FNavigationPath::~FNavigationPath

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 70 · prototype

```
FNavigationPath::~FNavigationPath()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1482598"></a>

## FNavigationPath::InternalResetNavigationPath

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 72 · function

```
void FNavigationPath::InternalResetNavigationPath()
```

AST · строки 72–102

```
74 Вызывает ShortcutNodeRefs.Reset()
75 Вызывает PathPoints.Reset()
76 Вызывает Base.Reset()
78 Записывает в bUpToDate значение true
79 Записывает в bIsReady значение false
80 Записывает в bIsPartial значение false
81 Записывает в bReachedSearchLimit значение false
82 Записывает в bObservingGoalActor значение GoalActor.IsValid()
```

<a id="sym-1482599"></a>

## FNavigationPath::GetGoalLocation

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 104 · function

```
FVector FNavigationPath::GetGoalLocation() const
```

AST · строки 104–107

```
106 Возвращает GoalActor != NULL ? (GoalActorAsNavAgent != NULL ? GoalActorAsNavAgent->GetNavAgentLocation() : GoalActor->GetActorLocation()) : GetEndLocation()
```

<a id="sym-1482600"></a>

## FNavigationPath::GetPathFindingStartLocation

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 109 · function

```
FVector FNavigationPath::GetPathFindingStartLocation() const
```

AST · строки 109–112

```
111 Возвращает SourceActor != NULL ? (SourceActorAsNavAgent != NULL ? SourceActorAsNavAgent->GetNavAgentLocation() : SourceActor->GetActorLocation()) : GetStartLocation()
```

<a id="sym-1482601"></a>

## FNavigationPath::SetGoalActorObservation

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 114 · function

```
void FNavigationPath::SetGoalActorObservation(const AActor & ActorToObserve,float TetherDistance)
```

AST · строки 114–137

```
116 Если (NavigationDataUsed.IsValid() == false)
119   Вызывает UE_LOGF(LogNavigation, Warning, "Updating navigation path on goal actor's location change is available only for navigation-generated paths. Called for %ls" , *GetNameSafe(&ActorToObserve))
121   Завершает вызов без значения
125 Объявляет — const bool RegisterForPathUpdates = (GoalActor.IsValid() == false);
126 Записывает в GoalActor значение &ActorToObserve
127 Вызывает checkSlow(GoalActor.IsValid())
128 Записывает в GoalActorAsNavAgent значение Cast<INavAgentInterface>(&ActorToObserve)
129 Записывает в GoalActorLocationTetherDistanceSq значение FMath::Square(TetherDistance)
130 Записывает в bObservingGoalActor значение true
131 Вызывает UpdateLastRepathGoalLocation()
133 Если (RegisterForPathUpdates)
135   Вызывает NavigationDataUsed->RegisterObservedPath(AsShared())
```

<a id="sym-1482602"></a>

## FNavigationPath::SetSourceActor

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 139 · function

```
void FNavigationPath::SetSourceActor(const AActor & InSourceActor)
```

AST · строки 139–143

```
141 Записывает в SourceActor значение &InSourceActor
142 Записывает в SourceActorAsNavAgent значение Cast<INavAgentInterface>(&InSourceActor)
```

<a id="sym-1482603"></a>

## FNavigationPath::UpdateLastRepathGoalLocation

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 145 · function

```
void FNavigationPath::UpdateLastRepathGoalLocation()
```

AST · строки 145–151

```
147 Если (GoalActor.IsValid())
149   Записывает в GoalActorLastLocation значение GoalActorAsNavAgent ? GoalActorAsNavAgent->GetNavAgentLocation() : GoalActor->GetActorLocation()
```

<a id="sym-1482604"></a>

## FNavigationPath::TickPathObservation

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 153 · function

```
EPathObservationResult::Type FNavigationPath::TickPathObservation()
```

AST · строки 153–162

```
155 Если (bObservingGoalActor == false || GoalActor.IsValid() == false)
157   Возвращает EPathObservationResult::NoLongerObserving
160 Объявляет — const FVector GoalLocation = GoalActorAsNavAgent != NULL ? GoalActorAsNavAgent->GetNavAgentLocation() : GoalActor->GetActorLocation();
161 Возвращает FVector::DistSquared(GoalLocation, GoalActorLastLocation) <= GoalActorLocationTetherDistanceSq ? EPathObservationResult::NoChange : EPathObservationResult::RequestRepath
```

<a id="sym-1482605"></a>

## FNavigationPath::DisableGoalActorObservation

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 164 · function

```
void FNavigationPath::DisableGoalActorObservation()
```

AST · строки 164–170

```
166 Записывает в GoalActor значение NULL
167 Записывает в GoalActorAsNavAgent значение NULL
168 Записывает в GoalActorLocationTetherDistanceSq значение -1.f
169 Записывает в bObservingGoalActor значение false
```

<a id="sym-1482606"></a>

## FNavigationPath::Invalidate

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 172 · function

```
void FNavigationPath::Invalidate()
```

AST · строки 172–184

```
174 Если (!bIgnoreInvalidation)
176   Записывает в bUpToDate значение false
177   Вызывает ObserverDelegate.Broadcast(this, ENavPathEvent::Invalidated)
178   Если (bDoAutoUpdateOnInvalidation && NavigationDataUsed.IsValid())
180     Записывает в bWaitingForRepath значение true
181     Вызывает NavigationDataUsed->RequestRePath(AsShared(), ENavPathUpdateType::NavigationChanged)
```

<a id="sym-1482607"></a>

## FNavigationPath::RePathFailed

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 186 · function

```
void FNavigationPath::RePathFailed()
```

AST · строки 186–190

```
188 Вызывает ObserverDelegate.Broadcast(this, ENavPathEvent::RePathFailed)
189 Записывает в bWaitingForRepath значение false
```

<a id="sym-1482608"></a>

## FNavigationPath::ResetForRepath

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 192 · function

```
void FNavigationPath::ResetForRepath()
```

Передаёт управление InternalResetNavigationPath без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает InternalResetNavigationPath()
```

<a id="sym-1482609"></a>

## FNavigationPath::DebugDraw

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 197 · function

```
void FNavigationPath::DebugDraw(const ANavigationData * NavData,FColor PathColor,UCanvas * Canvas,bool bPersistent,float LifeTime,const uint32 NextPathPointIndex) const
```

AST · строки 197–236

```
199 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
201   Объявляет — static const FColor Grey(100,100,100);
202   Объявляет — const int32 NumPathVerts = PathPoints.Num();
204   Объявляет — UWorld* World = NavData->GetWorld();
206   Цикл — for (int32 VertIdx = 0; VertIdx < NumPathVerts-1; ++VertIdx)
209     Объявляет — FVector const VertLoc = PathPoints[VertIdx].Location + NavigationDebugDrawing::PathOffset;
210     Вызывает DrawDebugSolidBox(World, VertLoc, NavigationDebugDrawing::PathNodeBoxExtent, VertIdx < int32(NextPathPointIndex) ? Grey : PathColor, bPersistent, LifeTime)
213     Объявляет — FVector const NextVertLoc = PathPoints[VertIdx+1].Location + NavigationDebugDrawing::PathOffset;
214     Вызывает DrawDebugLine(World, VertLoc, NextVertLoc, VertIdx < int32(NextPathPointIndex)-1 ? Grey : PathColor, bPersistent , LifeTime, /*DepthPriority*/0 , /*Thickness*/NavigationDebugDrawing::PathLineThickness)
220   Если (NumPathVerts > 0)
222     Вызывает DrawDebugBox(World, PathPoints[NumPathVerts-1].Location + NavigationDebugDrawing::PathOffset, FVector(15.), PathColor, bPersistent, LifeTime)
226   Если (GoalActor.IsValid())
228     Объявляет — const FVector GoalLocation = GetGoalLocation() + NavigationDebugDrawing::PathOffset;
229     Объявляет — const FVector EndLocation = GetEndLocation() + NavigationDebugDrawing::PathOffset;
230     Объявляет — static const FVector CylinderHalfHeight = FVector::UpVector * 10.;
231     Вызывает DrawDebugCylinder(World, EndLocation - CylinderHalfHeight, EndLocation + CylinderHalfHeight, FMath::Sqrt(GoalActorLocationTetherDistanceSq), 16, PathColor, bPersistent, LifeTime)
232     Вызывает DrawDebugLine(World, EndLocation, GoalLocation, Grey, bPersistent, LifeTime)
```

<a id="sym-1482610"></a>

## FNavigationPath::ContainsNode

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 238 · function

```
bool FNavigationPath::ContainsNode(NavNodeRef NodeRef) const
```

AST · строки 238–249

```
240 Цикл — for (int32 Index = 0; Index < PathPoints.Num(); Index++)
242   Если (PathPoints[Index].NodeRef == NodeRef)
244     Возвращает true
248 Возвращает ShortcutNodeRefs.Find(NodeRef) != INDEX_NONE
```

<a id="sym-1482611"></a>

## FNavigationPath::GetLengthFromPosition

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 251 · function

```
FVector::FReal FNavigationPath::GetLengthFromPosition(FVector SegmentStart,uint32 NextPathPointIndex) const
```

AST · строки 251–269

```
253 Если (NextPathPointIndex >= (uint32)PathPoints.Num())
255   Возвращает 0
258 Объявляет — const uint32 PathPointsCount = PathPoints.Num();
259 Объявляет — FVector::FReal PathDistance = 0.;
261 Цикл — for (uint32 PathIndex = NextPathPointIndex; PathIndex < PathPointsCount; ++PathIndex)
263   Объявляет — const FVector SegmentEnd = PathPoints[PathIndex].Location;
264   Обновляет PathDistance операцией += с FVector::Dist(SegmentStart, SegmentEnd)
265   Записывает в SegmentStart значение SegmentEnd
268 Возвращает PathDistance
```

<a id="sym-1482612"></a>

## FNavigationPath::ContainsCustomLink

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 271 · function

```
bool FNavigationPath::ContainsCustomLink(FNavLinkId LinkUniqueId) const
```

AST · строки 271–287

```
273 Если (LinkUniqueId == FNavLinkId::Invalid)
275   Возвращает false
278 Цикл — for (int32 i = 0; i < PathPoints.Num(); i++)
280   Если (PathPoints[i].CustomNavLinkId == LinkUniqueId)
282     Возвращает true
286 Возвращает false
```

<a id="sym-1482613"></a>

## FNavigationPath::ContainsAnyCustomLink

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 289 · function

```
bool FNavigationPath::ContainsAnyCustomLink() const
```

AST · строки 289–300

```
291 Цикл — for (int32 i = 0; i < PathPoints.Num(); i++)
293   Если (PathPoints[i].CustomNavLinkId != FNavLinkId::Invalid)
295     Возвращает true
299 Возвращает false
```

<a id="sym-1482614"></a>

## FNavigationPath::DoesPathIntersectBoxImplementation

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 302 · function

```
bool FNavigationPath::DoesPathIntersectBoxImplementation(const FBox & Box,const FVector & StartLocation,uint32 StartingIndex,int32 * IntersectingSegmentIndex,FVector * AgentExtent) const
```

AST · строки 302–335

```
304 Объявляет — bool bIntersects = false;
306 Объявляет — FVector Start = StartLocation;
307 Цикл — for (int32 PathPointIndex = int32(StartingIndex); PathPointIndex < PathPoints.Num(); ++PathPointIndex)
309   Объявляет — const FVector End = PathPoints[PathPointIndex].Location;
310   Если (FVector::DistSquared(Start, End) > SMALL_NUMBER)
312     Объявляет — const FVector Direction = (End - Start);
314     Объявляет — FVector HitLocation, HitNormal;
315     Объявляет — float HitTime;
319     Если ((AgentExtent && FMath::LineExtentBoxIntersection(Box, Start, End, *AgentExtent, HitLocation, HitNormal, HitTime)) || (!AgentExtent && FMath::LineBoxIntersection(Box, Start, End, Direction)))
322       Записывает в bIntersects значение true
323       Если (IntersectingSegmentIndex != NULL)
325         Записывает в *IntersectingSegmentIndex значение PathPointIndex
327       Выходит из ближайшего цикла или switch — break;
331   Записывает в Start значение End
334 Возвращает bIntersects
```

<a id="sym-1482615"></a>

## FNavigationPath::DoesIntersectBox

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 337 · function

```
bool FNavigationPath::DoesIntersectBox(const FBox & Box,uint32 StartingIndex,int32 * IntersectingSegmentIndex,FVector * AgentExtent) const
```

AST · строки 337–349

```
340 Объявляет — bool bIntersects = false;
341 Объявляет — int32 PathPointIndex = INDEX_NONE;
343 Если (PathPoints.Num() > 1 && PathPoints.IsValidIndex(int32(StartingIndex)))
345   Записывает в bIntersects значение DoesPathIntersectBoxImplementation(Box, PathPoints[StartingIndex].Location, StartingIndex + 1, IntersectingSegmentIndex, AgentExtent)
348 Возвращает bIntersects
```

<a id="sym-1482616"></a>

## FNavigationPath::DoesIntersectBox

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 351 · function

```
bool FNavigationPath::DoesIntersectBox(const FBox & Box,const FVector & AgentLocation,uint32 StartingIndex,int32 * IntersectingSegmentIndex,FVector * AgentExtent) const
```

AST · строки 351–363

```
354 Объявляет — bool bIntersects = false;
355 Объявляет — int32 PathPointIndex = INDEX_NONE;
357 Если (PathPoints.Num() > 1 && PathPoints.IsValidIndex(int32(StartingIndex)))
359   Записывает в bIntersects значение DoesPathIntersectBoxImplementation(Box, AgentLocation, StartingIndex, IntersectingSegmentIndex, AgentExtent)
362 Возвращает bIntersects
```

<a id="sym-1482617"></a>

## FNavigationPath::GetSegmentDirection

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 365 · function

```
FVector FNavigationPath::GetSegmentDirection(uint32 SegmentEndIndex) const
```

AST · строки 365–392

```
367 Объявляет — FVector Result = FNavigationSystem::InvalidLocation;
370 Если (PathPoints.Num() > 1)
372   Если (PathPoints.IsValidIndex(SegmentEndIndex))
374     Если (SegmentEndIndex > 0)
376       Записывает в Result значение (PathPoints[SegmentEndIndex].Location - PathPoints[SegmentEndIndex - 1].Location).GetSafeNormal()
378     Иначе
381       Записывает в Result значение (PathPoints[1].Location - PathPoints[0].Location).GetSafeNormal()
384   Иначе
384     Если (SegmentEndIndex >= uint32(GetPathPoints().Num()))
387       Записывает в Result значение (PathPoints[PathPoints.Num() - 1].Location - PathPoints[PathPoints.Num() - 2].Location).GetSafeNormal()
391 Возвращает Result
```

<a id="sym-1482618"></a>

## FNavigationPath::GetPathPointLocation

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 394 · function

```
FBasedPosition FNavigationPath::GetPathPointLocation(uint32 Index) const
```

AST · строки 394–404

```
396 Объявляет — FBasedPosition BasedPt;
397 Если (PathPoints.IsValidIndex(Index))
399   Записывает в BasedPt.Base значение Base.Get()
400   Записывает в BasedPt.Position значение PathPoints[Index].Location
403 Возвращает BasedPt
```

<a id="sym-1482619"></a>

## FNavigationPath::DescribeSelfToVisLog

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 408 · function

```
void FNavigationPath::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

AST · строки 408–428

```
410 Если (Snapshot == nullptr)
412   Завершает вызов без значения
415 Объявляет — const int32 NumPathVerts = PathPoints.Num();
416 Объявляет — FVisualLogShapeElement Element(EVisualLoggerShapeElement::Path);
417 Записывает в Element.Category значение LogNavigation.GetCategoryName()
418 Вызывает Element.SetColor(FColorList::Green)
419 Вызывает Element.Points.Reserve(NumPathVerts)
420 Записывает в Element.Thickness значение 3
422 Цикл — for (int32 VertIdx = 0; VertIdx < NumPathVerts; ++VertIdx)
424   Вызывает Element.Points.Add(PathPoints[VertIdx].Location + NavigationDebugDrawing::PathOffset)
427 Вызывает Snapshot->ElementsToDraw.Add(Element)
```

<a id="sym-1482620"></a>

## FNavigationPath::GetDescription

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 430 · function

```
FString FNavigationPath::GetDescription() const
```

AST · строки 430–435

```
432 Возвращает FString::Printf(TEXT("NotifyPathUpdate points:%d valid:%s") , PathPoints.Num() , IsValid() ? TEXT("yes") : TEXT("no"))
```

<a id="sym-1482621"></a>

## UNavigationPath::UNavigationPath

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 443 · function

```
UNavigationPath::UNavigationPath(const FObjectInitializer & ObjectInitializer)
```

AST · строки 443–454

```
444 Инициализирует — : Super(ObjectInitializer) , bIsValid(false) , bDebugDrawingEnabled(false) , DebugDrawingColor(FColor::White) , SharedPath(NULL)
450 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
452   Записывает в PathObserver значение FNavigationPath::FPathObserverDelegate::FDelegate::CreateUObject(this, &UNavigationPath::OnPathEvent)
```

<a id="sym-1482622"></a>

## UNavigationPath::BeginDestroy

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 456 · function

```
void UNavigationPath::BeginDestroy()
```

AST · строки 456–463

```
458 Если (SharedPath.IsValid())
460   Вызывает SharedPath->RemoveObserver(PathObserverDelegateHandle)
462 Вызывает Super::BeginDestroy()
```

<a id="sym-1482623"></a>

## UNavigationPath::OnPathEvent

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 465 · function

```
void UNavigationPath::OnPathEvent(FNavigationPath * UpdatedPath,ENavPathEvent::Type PathEvent)
```

AST · строки 465–480

```
467 Если (UpdatedPath == SharedPath.Get())
469   Вызывает PathUpdatedNotifier.Broadcast(this, PathEvent)
470   Если (SharedPath.IsValid() && SharedPath->IsValid())
472     Записывает в bIsValid значение true
473     Вызывает SetPathPointsFromPath(*UpdatedPath)
475   Иначе
477     Записывает в bIsValid значение false
```

<a id="sym-1482624"></a>

## UNavigationPath::GetDebugString

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 482 · function

```
FString UNavigationPath::GetDebugString() const
```

AST · строки 482–494

```
484 Вызывает check((SharedPath.IsValid() && SharedPath->IsValid()) == !!bIsValid)
485 Если (!bIsValid)
487   Возвращает TEXT("Invalid path")
490 Возвращает FString::Printf(TEXT("Path: points %d%s%s"), SharedPath->GetPathPoints().Num() , SharedPath->IsPartial() ? TEXT(", partial") : TEXT("") , SharedPath->IsUpToDate() ? TEXT("") : TEXT(", OUT OF DATE!") )
```

<a id="sym-1482625"></a>

## UNavigationPath::DrawDebug

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 496 · function

```
void UNavigationPath::DrawDebug(UCanvas * Canvas,APlayerController *)
```

AST · строки 496–502

```
498 Если (SharedPath.IsValid())
500   Вызывает SharedPath->DebugDraw(SharedPath->GetNavigationDataUsed(), DebugDrawingColor, Canvas, /*bPersistent=*/false, -1.f)
```

<a id="sym-1482626"></a>

## UNavigationPath::EnableDebugDrawing

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 504 · function

```
void UNavigationPath::EnableDebugDrawing(bool bShouldDrawDebugData,FLinearColor PathColor)
```

AST · строки 504–522

```
506 Записывает в DebugDrawingColor значение PathColor.ToFColor(true)
508 Если (bDebugDrawingEnabled == bShouldDrawDebugData)
510   Завершает вызов без значения
513 Записывает в bDebugDrawingEnabled значение bShouldDrawDebugData
514 Если (bShouldDrawDebugData)
516   Записывает в DrawDebugDelegateHandle значение UDebugDrawService::Register(TEXT("Navigation"), FDebugDrawDelegate::CreateUObject(this, &UNavigationPath::DrawDebug))
518 Иначе
520   Вызывает UDebugDrawService::Unregister(DrawDebugDelegateHandle)
```

<a id="sym-1482627"></a>

## UNavigationPath::EnableRecalculationOnInvalidation

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 524 · function

```
void UNavigationPath::EnableRecalculationOnInvalidation(const ENavigationOptionFlag DoRecalculation)
```

AST · строки 524–534

```
526 Если (DoRecalculation != RecalculateOnInvalidation)
528   Записывает в RecalculateOnInvalidation значение DoRecalculation
529   Если (!!bIsValid && RecalculateOnInvalidation != ENavigationOptionFlag::Default)
531     Вызывает SharedPath->EnableRecalculationOnInvalidation(RecalculateOnInvalidation == ENavigationOptionFlag::Enable)
```

<a id="sym-1482628"></a>

## UNavigationPath::GetPathLength

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 536 · function

```
double UNavigationPath::GetPathLength() const
```

AST · строки 536–540

```
538 Вызывает check((SharedPath.IsValid() && SharedPath->IsValid()) == !!bIsValid)
539 Возвращает !!bIsValid ? SharedPath->GetLength() : -1.
```

<a id="sym-1482629"></a>

## UNavigationPath::GetLengthFromPosition

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 542 · function

```
double UNavigationPath::GetLengthFromPosition(FVector Position,int32 NextPathPointIndex) const
```

AST · строки 542–558

```
544 Вызывает check((SharedPath.IsValid() && SharedPath->IsValid()) == !!bIsValid)
546 Если (!bIsValid)
548   Возвращает -1.
551 Если (NextPathPointIndex < 0)
553   Вызывает UE_LOGF(LogNavigation, Warning, "Negative PathPointIndex passed in (%d).", NextPathPointIndex)
554   Возвращает 0.
557 Возвращает SharedPath->GetLengthFromPosition(Position, NextPathPointIndex)
```

<a id="sym-1482630"></a>

## UNavigationPath::GetPathCost

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 560 · function

```
double UNavigationPath::GetPathCost() const
```

AST · строки 560–564

```
562 Вызывает check((SharedPath.IsValid() && SharedPath->IsValid()) == !!bIsValid)
563 Возвращает !!bIsValid ? SharedPath->GetCost() : -1.
```

<a id="sym-1482631"></a>

## UNavigationPath::IsPartial

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 566 · function

```
bool UNavigationPath::IsPartial() const
```

AST · строки 566–570

```
568 Вызывает check((SharedPath.IsValid() && SharedPath->IsValid()) == !!bIsValid)
569 Возвращает !!bIsValid && SharedPath->IsPartial()
```

<a id="sym-1482632"></a>

## UNavigationPath::IsValid

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 572 · function

```
bool UNavigationPath::IsValid() const
```

AST · строки 572–576

```
574 Вызывает check((SharedPath.IsValid() && SharedPath->IsValid()) == !!bIsValid)
575 Возвращает !!bIsValid
```

<a id="sym-1482633"></a>

## UNavigationPath::IsStringPulled

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 578 · function

```
bool UNavigationPath::IsStringPulled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 578–581

```
580 Возвращает false
```

<a id="sym-1482634"></a>

## UNavigationPath::SetPath

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 583 · function

```
void UNavigationPath::SetPath(FNavPathSharedPtr NewSharedPath)
```

AST · строки 583–611

```
585 Объявляет — FNavigationPath* NewPath = NewSharedPath.Get();
586 Если (SharedPath.Get() != NewPath)
588   Если (SharedPath.IsValid())
590     Вызывает SharedPath->RemoveObserver(PathObserverDelegateHandle)
592   Записывает в SharedPath значение NewSharedPath
593   Если (NewPath != NULL)
595     Записывает в PathObserverDelegateHandle значение NewPath->AddObserver(PathObserver)
597     Если (RecalculateOnInvalidation != ENavigationOptionFlag::Default)
599       Вызывает NewPath->EnableRecalculationOnInvalidation(RecalculateOnInvalidation == ENavigationOptionFlag::Enable)
602     Вызывает SetPathPointsFromPath(*NewPath)
604   Иначе
606     Вызывает PathPoints.Reset()
609   Вызывает OnPathEvent(NewPath, NewPath != NULL ? ENavPathEvent::NewPath : ENavPathEvent::Cleared)
```

<a id="sym-1482635"></a>

## UNavigationPath::SetPathPointsFromPath

Source/Runtime/NavigationSystem/Private/NavigationPath.cpp, строка 613 · function

```
void UNavigationPath::SetPathPointsFromPath(FNavigationPath & NativePath)
```

AST · строки 613–620

```
615 Вызывает PathPoints.Reset(NativePath.GetPathPoints().Num())
616 Перебор — for (const auto& PathPoint : NativePath.GetPathPoints())
618   Вызывает PathPoints.Add(PathPoint.Location)
```

<a id="sym-1482636"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 82 · prototype

```
DEFINE_STAT(STAT_Navigation_QueriesTimeSync)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482637"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 83 · prototype

```
DEFINE_STAT(STAT_Navigation_RequestingAsyncPathfinding)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482638"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 84 · prototype

```
DEFINE_STAT(STAT_Navigation_PathfindingSync)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482639"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 85 · prototype

```
DEFINE_STAT(STAT_Navigation_PathfindingAsync)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482640"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 86 · prototype

```
DEFINE_STAT(STAT_Navigation_TileNavAreaSorting)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482641"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 87 · prototype

```
DEFINE_STAT(STAT_Navigation_TileGeometryExportToObjAsync)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482642"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 88 · prototype

```
DEFINE_STAT(STAT_Navigation_TileVoxelFilteringAsync)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482643"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 89 · prototype

```
DEFINE_STAT(STAT_Navigation_TileBuildAsync)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482644"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 90 · prototype

```
DEFINE_STAT(STAT_Navigation_TileBuildPreparationSync)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482645"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 91 · prototype

```
DEFINE_STAT(STAT_Navigation_BSPExportSync)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482646"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 92 · prototype

```
DEFINE_STAT(STAT_Navigation_GatheringNavigationModifiersSync)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482647"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 93 · prototype

```
DEFINE_STAT(STAT_Navigation_ActorsGeometryExportSync)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482648"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 94 · prototype

```
DEFINE_STAT(STAT_Navigation_ProcessingActorsForNavMeshBuilding)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482649"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 95 · prototype

```
DEFINE_STAT(STAT_Navigation_AdjustingNavLinks)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482650"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 96 · prototype

```
DEFINE_STAT(STAT_Navigation_RegisterNavOctreeElement)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482651"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 97 · prototype

```
DEFINE_STAT(STAT_Navigation_UnregisterNavOctreeElement)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482652"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 98 · prototype

```
DEFINE_STAT(STAT_Navigation_AddingActorsToNavOctree)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482653"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 99 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastAddGeneratedTiles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482654"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 100 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastAddGeneratedTileLayer)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482655"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 101 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastTick)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482656"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 102 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastPathfinding)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482657"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 103 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastTestPath)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482658"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 104 · prototype

```
DEFINE_STAT(STAT_Navigation_StoringCompressedLayers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482659"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 105 · prototype

```
DEFINE_STAT(STAT_Navigation_CreateTileGenerator)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482660"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 106 · prototype

```
DEFINE_STAT(STAT_Navigation_DoWork)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482661"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 107 · prototype

```
DEFINE_STAT(STAT_Navigation_RemoveLayers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482662"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 108 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildCompressedLayers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482663"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 109 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastCreateHeightField)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482664"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 110 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastComputeRasterizationMasks)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482665"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 111 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastRasterizeTriangles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482666"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 112 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastVoxelFilter)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482667"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 113 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastFilter)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482668"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 114 · prototype

```
DEFINE_STAT(STAT_Navigation_FilterLedgeSpans)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482669"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 115 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildCompactHeightField)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482670"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 116 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastErodeWalkable)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482671"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 117 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildLayers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482672"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 118 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildTileCache)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482673"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 119 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildPolyMesh)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482674"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 120 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildPolyDetail)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482675"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 121 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastGatherOffMeshData)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482676"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 122 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastCreateNavMeshData)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482677"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 123 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastMarkAreas)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482678"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 124 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildContours)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482679"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 125 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildNavigation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482680"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 126 · prototype

```
DEFINE_STAT(STAT_Navigation_GenerateNavigationDataLayer)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482681"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 127 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildLinks)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482682"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 128 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildLinks_FindEdges)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482683"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 129 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildLinks_Sample)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482684"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 130 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastBuildRegions)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482685"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 131 · prototype

```
DEFINE_STAT(STAT_Navigation_UpdateNavOctree)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482686"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 132 · prototype

```
DEFINE_STAT(STAT_Navigation_CollisionTreeMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482687"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 133 · prototype

```
DEFINE_STAT(STAT_Navigation_NavDataMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482688"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 134 · prototype

```
DEFINE_STAT(STAT_Navigation_TileCacheMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482689"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 135 · prototype

```
DEFINE_STAT(STAT_Navigation_OutOfNodesPath)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482690"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 136 · prototype

```
DEFINE_STAT(STAT_Navigation_PartialPath)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482691"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 137 · prototype

```
DEFINE_STAT(STAT_Navigation_CumulativeBuildTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482692"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 138 · prototype

```
DEFINE_STAT(STAT_Navigation_BuildTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482693"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 139 · prototype

```
DEFINE_STAT(STAT_Navigation_OffsetFromCorners)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482694"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 140 · prototype

```
DEFINE_STAT(STAT_Navigation_PathVisibilityOptimisation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482695"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 141 · prototype

```
DEFINE_STAT(STAT_Navigation_ObservedPathsCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482696"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 142 · prototype

```
DEFINE_STAT(STAT_Navigation_RecastMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482697"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 144 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourTEMP)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482698"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 145 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482699"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 146 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_AVOIDANCE)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482700"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 147 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_CROWD)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482701"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 148 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_LOOKUP)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482702"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 149 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_NAVQUERY)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482703"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 150 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_NAVMESH)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482704"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 151 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_NODE_POOL)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482705"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 152 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_PATH_CORRIDOR)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482706"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 153 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_PATH_QUEUE)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482707"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 154 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_PROXY_GRID)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482708"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 155 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_TILE_DATA)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482709"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 156 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_TILE_DYNLINK)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482710"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 157 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_TILE_DYNLINK_CLUSTER)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482711"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 158 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_TILES)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482712"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 159 · prototype

```
DEFINE_STAT(STAT_Navigation_DetourPERM_TILE_LINK_BUILDER)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482713"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 161 · prototype

```
DEFINE_STAT(STAT_DetourTileMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482714"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 162 · prototype

```
DEFINE_STAT(STAT_DetourTileMeshHeaderMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482715"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 163 · prototype

```
DEFINE_STAT(STAT_DetourTileNavVertsMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482716"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 164 · prototype

```
DEFINE_STAT(STAT_DetourTileNavPolysMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482717"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 165 · prototype

```
DEFINE_STAT(STAT_DetourTileLinksMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482718"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 166 · prototype

```
DEFINE_STAT(STAT_DetourTileDetailMeshesMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482719"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 167 · prototype

```
DEFINE_STAT(STAT_DetourTileDetailVertsMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482720"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 168 · prototype

```
DEFINE_STAT(STAT_DetourTileDetailTrisMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482721"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 169 · prototype

```
DEFINE_STAT(STAT_DetourTileBVTreeMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482722"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 170 · prototype

```
DEFINE_STAT(STAT_DetourTileOffMeshConsMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482723"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 171 · prototype

```
DEFINE_STAT(STAT_DetourTileOffMeshSegsMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482724"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 172 · prototype

```
DEFINE_STAT(STAT_DetourTileClustersMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482725"></a>

## DEFINE_STAT

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 173 · prototype

```
DEFINE_STAT(STAT_DetourTilePolyClustersMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1482726"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 175 · prototype

```
CSV_DEFINE_CATEGORY(NavigationSystem,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1482727"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 176 · prototype

```
CSV_DEFINE_CATEGORY(NavigationBuildDetailed,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1482728"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 177 · prototype

```
CSV_DEFINE_CATEGORY(NavTasksDelays,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1482729"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 178 · prototype

```
CSV_DEFINE_CATEGORY(NavTasks,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1482730"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 179 · prototype

```
CSV_DEFINE_CATEGORY(NavInvokers,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1482731"></a>

## UE::Navigation::Private::__anon41b1c7ac0102

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 195 · function

```
UE::Navigation::Private::__anon41b1c7ac0102(const TArray<FString>& Args, const UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 195–226

```
194 Захват лямбды — []
196 Если (const APlayerController* Player = World->GetFirstPlayerController())
198   Объявляет — APawn* Pawn = Player->GetPawn();
199   Если (!Pawn)
201     Завершает вызов без значения
204   Объявляет — const FVector Center = Pawn->GetActorLocation();
206   Объявляет — FVector::FReal Extent = 1000;
207   Если (Args.Num() > 0)
209     Если (FCString::IsNumeric(*Args[0]))
211       Записывает в Extent значение FCString::Atod(*Args[0])
213     Иначе
215       Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed since first parameter is not a valid numerical value"))
216       Завершает вызов без значения
220   Вызывает UNavigationSystemV1::NavigationDirtyEvent.Broadcast(FBox(Center - FVector(Extent), Center + FVector(Extent)))
222 Иначе
224   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed since it was unable to find a local player"))
```

<a id="sym-1482732"></a>

## UE::Navigation::Private::__anon41b1c7ac0202

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 234 · function

```
UE::Navigation::Private::__anon41b1c7ac0202(const TArray<FString>& Args, const UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 234–265

```
233 Захват лямбды — []
235 Если (const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World))
237   Если (const FNavigationOctree* Octree = NavSys->GetNavOctree())
239     Объявляет — int32 NumElements = 0;
240     Вызывает Octree->FindNodesWithPredicate( [&NumElements](FNavigationOctree::FNodeIndex /*ParentNodeIndex*/, FNavigationOctree::FNodeIndex /*NodeIndex*/, const FBoxCenterAndExtent&) { return true; }, [&NumElements, &OutputDevice, &Octree](FNavigationOctree::FNodeIndex /*ParentNodeIndex*/, const FNavigationOctree::FNodeIndex NodeIndex, const FBoxCenterAndExtent&) { for (const FNavigationOctreeElement& OctreeElement : Octree->GetElementsForNode(NodeIndex)) { NumElements++; OutputDevice.Logf(ELogVerbosity::Type::Log, TEXT("%s bounds: [%s] parent:'%s'"), *OctreeElement.GetSourceElement()->GetPathName(), *OctreeElement.Bounds.ToString(), *GetNameSafe(OctreeElement.GetSourceElement().Get().GetNavigationParent().Get())); }; })
254     Вызывает OutputDevice.Logf(ELogVerbosity::Type::Log, TEXT("Total: %d elements"), NumElements)
256   Иначе
258     Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Octree not used in the current configuration"))
261 Иначе
263   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed since it was unable to find the navigation system"))
```

<a id="sym-1482733"></a>

## UE::Navigation::Private::__anon41b1c7ac0202::__anon41b1c7ac0302

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 241 · function

```
UE::Navigation::Private::__anon41b1c7ac0202::__anon41b1c7ac0302(FNavigationOctree::FNodeIndex , FNavigationOctree::FNodeIndex , const FBoxCenterAndExtent&)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [&NumElements]
241 Возвращает true
```

<a id="sym-1482734"></a>

## UE::Navigation::Private::__anon41b1c7ac0202::__anon41b1c7ac0402

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 243 · function

```
UE::Navigation::Private::__anon41b1c7ac0202::__anon41b1c7ac0402(FNavigationOctree::FNodeIndex , const FNavigationOctree::FNodeIndex NodeIndex, const FBoxCenterAndExtent&)
```

Лямбда AST · строки 243–252

```
242 Захват лямбды — [&NumElements, &OutputDevice, &Octree]
244 Перебор — for (const FNavigationOctreeElement& OctreeElement : Octree->GetElementsForNode(NodeIndex))
246   Операция — NumElements++
247   Вызывает OutputDevice.Logf(ELogVerbosity::Type::Log, TEXT("%s bounds: [%s] parent:'%s'"), *OctreeElement.GetSourceElement()->GetPathName(), *OctreeElement.Bounds.ToString(), *GetNameSafe(OctreeElement.GetSourceElement().Get().GetNavigationParent().Get()))
251 Операция — ;
```

<a id="sym-1482735"></a>

## UE::Navigation::Private::__anon41b1c7ac0502

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 272 · function

```
UE::Navigation::Private::__anon41b1c7ac0502(const TArray<FString>& Args, const UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 272–279

```
271 Захват лямбды — []
273 Ветка препроцессора — #if !UE_BUILD_SHIPPING
274   Если (const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World))
276     Вызывает NavSys->DebugLogInvokers(OutputDevice)
```

<a id="sym-1482736"></a>

## UE::Navigation::Private::GetFallbackNavDataConfig

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 282 · function

```
const FNavDataConfig & UE::Navigation::Private::GetFallbackNavDataConfig()
```

Границы Ctags · строки 282–286

```
284 Объявляет — static FNavDataConfig FallbackNavDataConfig(FNavigationSystem::FallbackAgentRadius, FNavigationSystem::FallbackAgentHeight);
285 Возвращает FallbackNavDataConfig
```

<a id="sym-1482737"></a>

## UE::Navigation::Private::IsValidExtent

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 288 · function

```
bool UE::Navigation::Private::IsValidExtent(const FVector & Extent)
```

Результат определяет оператор != для левого операнда Extent и правого операнда INVALID_NAVEXTENT.

AST · строки 288–291

```
290 Возвращает Extent != INVALID_NAVEXTENT
```

<a id="sym-1482738"></a>

## UE::Navigation::Private::ShouldComponentWaitForActorToRegister

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 300 · function

```
bool UE::Navigation::Private::ShouldComponentWaitForActorToRegister(const UActorComponent * Comp)
```

AST · строки 300–316

```
302 Если (bComponentShouldWaitForActorToRegister)
306   Если (const AActor* Owner = Comp->GetOwner())
308     Если (!Owner->HasActorRegisteredAllComponents())
310       Возвращает true
315 Возвращает false
```

<a id="sym-1482739"></a>

## FNavigationSystem::FCustomLinkOwnerInfo::FCustomLinkOwnerInfo

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 325 · function

```
FNavigationSystem::FCustomLinkOwnerInfo::FCustomLinkOwnerInfo(INavLinkCustomInterface * Link)
```

AST · строки 325–329

```
327 Записывает в LinkInterface значение Link
328 Записывает в LinkOwner значение Link->GetLinkOwner()
```

<a id="sym-1482740"></a>

## FNavigationSystem::ShouldLoadNavigationOnClient

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 331 · function

```
bool FNavigationSystem::ShouldLoadNavigationOnClient(ANavigationData & NavData)
```

AST · строки 331–346

```
333 Объявляет — const UWorld* World = NavData.GetWorld();
335 Если (World && World->GetNavigationSystem())
337   Объявляет — const UNavigationSystemV1* NavSys = Cast<UNavigationSystemV1>(World->GetNavigationSystem());
338   Возвращает NavSys && NavSys->ShouldLoadNavigationOnClient(&NavData)
340 Иначе
340   Если (GEngine->NavigationSystemClass && GEngine->NavigationSystemClass->IsChildOf<UNavigationSystemV1>())
342     Объявляет — const UNavigationSystemV1* NavSysCDO = GEngine->NavigationSystemClass->GetDefaultObject<const UNavigationSystemV1>();
343     Возвращает NavSysCDO && NavSysCDO->ShouldLoadNavigationOnClient(&NavData)
345 Возвращает false
```

<a id="sym-1482741"></a>

## FNavigationSystem::MakeAllComponentsNeverAffectNav

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 348 · function

```
void FNavigationSystem::MakeAllComponentsNeverAffectNav(AActor & Actor)
```

AST · строки 348–355

```
350 Объявляет — const TSet<UActorComponent*> Components = Actor.GetComponents();
351 Перебор — for (UActorComponent* ActorComp : Components)
353   Вызывает ActorComp->SetCanEverAffectNavigation(false)
```

<a id="sym-1482742"></a>

## FNavigationInvokerRaw::FNavigationInvokerRaw

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 372 · function

```
FNavigationInvokerRaw::FNavigationInvokerRaw(const FVector & InLocation,float Min,float Max,const FNavAgentSelector & InSupportedAgents,ENavigationInvokerPriority InPriority)
```

AST · строки 372–379

```
373 Инициализирует — : Location(InLocation) , RadiusMin(Min) , RadiusMax(Max) , SupportedAgents(InSupportedAgents) , Priority(InPriority)
378 Пустое тело функции.
```

<a id="sym-1482743"></a>

## FNavigationInvoker::FNavigationInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 384 · function

```
FNavigationInvoker::FNavigationInvoker()
```

AST · строки 384–392

```
385 Инициализирует — : Actor(nullptr) , Object(nullptr) , GenerationRadius(0) , RemovalRadius(0) , Priority(ENavigationInvokerPriority::Default)
391 Вызывает SupportedAgents.MarkInitialized()
```

<a id="sym-1482744"></a>

## FNavigationInvoker::FNavigationInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 394 · function

```
FNavigationInvoker::FNavigationInvoker(AActor & InActor,float InGenerationRadius,float InRemovalRadius,const FNavAgentSelector & InSupportedAgents,ENavigationInvokerPriority InPriority)
```

AST · строки 394–403

```
395 Инициализирует — : Actor(&InActor) , Object(nullptr) , GenerationRadius(InGenerationRadius) , RemovalRadius(InRemovalRadius) , SupportedAgents(InSupportedAgents) , Priority(InPriority)
402 Вызывает SupportedAgents.MarkInitialized()
```

<a id="sym-1482745"></a>

## FNavigationInvoker::FNavigationInvoker

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 405 · function

```
FNavigationInvoker::FNavigationInvoker(INavigationInvokerInterface & InObject,float InGenerationRadius,float InRemovalRadius,const FNavAgentSelector & InSupportedAgents,ENavigationInvokerPriority InPriority)
```

AST · строки 405–413

```
406 Инициализирует — : Actor(nullptr) , Object(&InObject) , GenerationRadius(InGenerationRadius) , RemovalRadius(InRemovalRadius) , SupportedAgents(InSupportedAgents) , Priority(InPriority)
412 Пустое тело функции.
```

<a id="sym-1482746"></a>

## FNavigationInvoker::GetName

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 415 · function

```
FString FNavigationInvoker::GetName() const
```

AST · строки 415–426

```
418 Если (!Actor.IsExplicitlyNull())
420   Возвращает GetNameSafe(Actor.Get())
422 Иначе
424   Возвращает GetNameSafe(Object.GetObject())
```

<a id="sym-1482747"></a>

## FNavigationInvoker::GetLocation

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 428 · function

```
bool FNavigationInvoker::GetLocation(FVector & OutLocation) const
```

AST · строки 428–449

```
431 Если (!Actor.IsExplicitlyNull())
433   Если (const AActor* ActorPtr = Actor.Get())
435     Записывает в OutLocation значение ActorPtr->GetActorLocation()
436     Возвращает true
439 Иначе
441   Если (const INavigationInvokerInterface* InvokerInterface = Object.Get())
443     Записывает в OutLocation значение InvokerInterface->GetNavigationInvokerLocation()
444     Возвращает true
448 Возвращает false
```

<a id="sym-1482748"></a>

## __anon41b1c7ac0611::NavigationDataDump

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 457 · function

```
void __anon41b1c7ac0611::NavigationDataDump(const UObject * Object,const FName & CategoryName,const ELogVerbosity::Type Verbosity,const FBox & Box,const UWorld & World,FVisualLogEntry & CurrentEntry)
```

AST · строки 457–465

```
459 Объявляет — const ANavigationData* MainNavData = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World)->GetDefaultNavDataInstance();
460 Объявляет — const FNavDataGenerator* Generator = MainNavData ? MainNavData->GetGenerator() : nullptr;
461 Если (Generator)
463   Вызывает Generator->GrabDebugSnapshot(&CurrentEntry, (!Box.IsValid || FMath::IsNearlyZero(Box.GetVolume())) ? MainNavData->GetBounds().ExpandBy(FVector(20, 20, 20)) : Box, CategoryName, Verbosity)
```

<a id="sym-1482749"></a>

## FNavRegenTimeSlicer::SetupTimeSlice

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 469 · function

```
void FNavRegenTimeSlicer::SetupTimeSlice(double SliceDuration)
```

AST · строки 469–474

```
471 Записывает в RemainingDuration значение OriginalDuration = SliceDuration
472 Записывает в StartTime значение TimeLastTested = 0.
473 Записывает в bTimeSliceFinishedCached значение false
```

<a id="sym-1482750"></a>

## FNavRegenTimeSlicer::StartTimeSlice

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 476 · function

```
void FNavRegenTimeSlicer::StartTimeSlice()
```

AST · строки 476–482

```
478 Вызывает ensureMsgf(!bTimeSliceFinishedCached, TEXT("Starting a time slice that has already been tested as finished! Call SetupTimeSlice() before calling StartTimeSlice() again!"))
479 Вызывает ensureMsgf(RemainingDuration > 0., TEXT("Attempting to start a time slice that has zero duration!"))
481 Записывает в TimeLastTested значение StartTime = FPlatformTime::Seconds()
```

<a id="sym-1482751"></a>

## FNavRegenTimeSlicer::EndTimeSliceAndAdjustDuration

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 484 · function

```
void FNavRegenTimeSlicer::EndTimeSliceAndAdjustDuration()
```

AST · строки 484–487

```
486 Записывает в RemainingDuration значение FMath::Max(RemainingDuration - (TimeLastTested - StartTime), 0.)
```

<a id="sym-1482752"></a>

## FNavRegenTimeSlicer::DebugSetLongTimeSliceData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 490 · function

```
void FNavRegenTimeSlicer::DebugSetLongTimeSliceData(TFunction<void (FName,double)> LongTimeSliceFunction,double LongTimeSliceDuration) const
```

AST · строки 490–494

```
492 Записывает в DebugLongTimeSliceFunction значение LongTimeSliceFunction
493 Записывает в DebugLongTimeSliceDuration значение LongTimeSliceDuration
```

<a id="sym-1482753"></a>

## FNavRegenTimeSlicer::DebugResetLongTimeSliceFunction

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 496 · function

```
void FNavRegenTimeSlicer::DebugResetLongTimeSliceFunction() const
```

Передаёт управление DebugLongTimeSliceFunction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает DebugLongTimeSliceFunction.Reset()
```

<a id="sym-1482754"></a>

## FNavRegenTimeSlicer::TestTimeSliceFinished

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 503 · function

```
bool FNavRegenTimeSlicer::TestTimeSliceFinished() const
```

AST · строки 503–527

```
505 Вызывает ensureMsgf(!bTimeSliceFinishedCached, TEXT("Testing time slice is finished when we have already confirmed that!"))
507 Объявляет — const double Time = FPlatformTime::Seconds();
509 Ветка препроцессора — #if ALLOW_TIME_SLICE_DEBUG
510   Объявляет — const double TimeSinceLastTested = Time - TimeLastTested;
511   Если (TimeSinceLastTested >= DebugLongTimeSliceDuration)
513     Если (ensureMsgf(DebugLongTimeSliceFunction, TEXT("DebugLongTimeSliceFunction should be setup! Call DebugSetLongTimeSliceData() prior to TestTimeSliceFinished()!")))
515       Вызывает DebugLongTimeSliceFunction(DebugSectionName, TimeSinceLastTested)
520   Записывает в DebugSectionName значение FNavigationSystem::DebugTimeSliceDefaultSectionName
523 Записывает в TimeLastTested значение Time
525 Записывает в bTimeSliceFinishedCached значение (TimeLastTested - StartTime) >= RemainingDuration
526 Возвращает bTimeSliceFinishedCached
```

<a id="sym-1482755"></a>

## FNavRegenTimeSliceManager::ResetTileWaitTimeArrays

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 529 · function

```
void FNavRegenTimeSliceManager::ResetTileWaitTimeArrays(const TArray<TObjectPtr<ANavigationData>> & NavDataSet)
```

AST · строки 529–536

```
531 Вызывает TileWaitTimes.SetNum(NavDataSet.Num())
532 Перебор — for (TArray<double>& Array : TileWaitTimes)
534   Вызывает Array.Empty()
```

<a id="sym-1482756"></a>

## FNavRegenTimeSliceManager::PushTileWaitTime

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 538 · function

```
void FNavRegenTimeSliceManager::PushTileWaitTime(const int32 NavDataIndex,const double NewTime)
```

AST · строки 538–544

```
540 Если (TileWaitTimes.IsValidIndex(NavDataIndex))
542   Вызывает TileWaitTimes[NavDataIndex].Add(NewTime)
```

<a id="sym-1482757"></a>

## FNavRegenTimeSliceManager::ResetTileHistoryData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 547 · function

```
void FNavRegenTimeSliceManager::ResetTileHistoryData(const TArray<TObjectPtr<ANavigationData>> & NavDataSet)
```

AST · строки 547–555

```
549 Вызывает TileHistoryData.SetNum(NavDataSet.Num())
550 Перебор — for (TArray<FTileHistoryData>& HistoryData : TileHistoryData)
552   Вызывает HistoryData.Empty()
554 Записывает в TileHistoryStartTime значение FPlatformTime::Seconds()
```

<a id="sym-1482758"></a>

## FNavRegenTimeSliceManager::PushTileHistoryData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 557 · function

```
void FNavRegenTimeSliceManager::PushTileHistoryData(const int32 NavDataIndex,const FTileHistoryData & TileData)
```

AST · строки 557–563

```
559 Если (TileHistoryData.IsValidIndex(NavDataIndex))
561   Вызывает TileHistoryData[NavDataIndex].Add(TileData)
```

<a id="sym-1482759"></a>

## FNavRegenTimeSliceManager::GetAverageTileWaitTime

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 566 · function

```
double FNavRegenTimeSliceManager::GetAverageTileWaitTime(const int32 NavDataIndex) const
```

AST · строки 566–585

```
568 Если (!TileWaitTimes.IsValidIndex(NavDataIndex))
570   Возвращает 0.
573 Объявляет — double Total = 0.;
574 Объявляет — const TArray<double>& TimeArray = TileWaitTimes[NavDataIndex];
575 Если (TimeArray.Num() == 0)
577   Возвращает 0.
580 Перебор — for (const double Time : TimeArray)
582   Обновляет Total операцией += с Time
584 Возвращает Total / TimeArray.Num()
```

<a id="sym-1482760"></a>

## FNavRegenTimeSliceManager::ResetTileWaitTime

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 587 · function

```
void FNavRegenTimeSliceManager::ResetTileWaitTime(const int32 NavDataIndex)
```

AST · строки 587–593

```
589 Если (TileWaitTimes.IsValidIndex(NavDataIndex))
591   Вызывает TileWaitTimes[NavDataIndex].Reset()
```

<a id="sym-1482761"></a>

## FNavRegenTimeSliceManager::FNavRegenTimeSliceManager

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 595 · function

```
FNavRegenTimeSliceManager::FNavRegenTimeSliceManager()
```

AST · строки 595–608

```
596 Инициализирует — : MinTimeSliceDuration(0.00075) , MaxTimeSliceDuration(0.004) , FrameNumOld(TNumericLimits<int64>::Max() - 1) , MaxDesiredTileRegenDuration(0.7f) , TimeLastCall(-1.f) , NavDataIdx(0) #if WITH_RECAST && TIME_SLICE_NAV_REGEN , bDoTimeSlicedUpdate(true) #else , bDoTimeSlicedUpdate(false)
607 Пустое тело функции.
```

<a id="sym-1482762"></a>

## FNavRegenTimeSliceManager::CalcAverageDeltaTime

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 610 · function

```
void FNavRegenTimeSliceManager::CalcAverageDeltaTime(uint64 FrameNum)
```

AST · строки 610–621

```
612 Объявляет — const double CurTime = FPlatformTime::Seconds();
614 Если ((FrameNumOld + 1) == FrameNum)
616   Объявляет — const double DeltaTime = CurTime - TimeLastCall;
617   Вызывает MovingWindowDeltaTime.PushValue(DeltaTime)
619 Записывает в TimeLastCall значение CurTime
620 Записывает в FrameNumOld значение FrameNum
```

<a id="sym-1482763"></a>

## FNavRegenTimeSliceManager::CalcTimeSliceDuration

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 623 · function

```
void FNavRegenTimeSliceManager::CalcTimeSliceDuration(const TArray<TObjectPtr<ANavigationData>> & NavDataSet,int32 NumTilesToRegen,const TArray<double> & CurrentTileRegenDurations)
```

AST · строки 623–671

```
625 Объявляет — const float RawDeltaTimesAverage = FloatCastChecked<float>(MovingWindowDeltaTime.GetAverage(), UE::LWC::DefaultFloatPrecision);
626 Объявляет — const float DeltaTimesAverage = (RawDeltaTimesAverage > 0.f) ? RawDeltaTimesAverage : (1.f / 30.f);
628 Объявляет — const double TileRegenTimesAverage = (MovingWindowTileRegenTime.GetAverage() > 0.) ? MovingWindowTileRegenTime.GetAverage() : 0.0025;
631 Объявляет — const float MaxDesiredFramesToRegen = FMath::FloorToFloat(MaxDesiredTileRegenDuration / DeltaTimesAverage);
635 Объявляет — int32 TilesToAddForLongCurrentTileRegen = 0;
636 Перебор — for (const double RegenDuration : CurrentTileRegenDurations)
638   Обновляет TilesToAddForLongCurrentTileRegen операцией += с (RegenDuration > 0.) ? (static_cast<int32>(RegenDuration / TileRegenTimesAverage)) : 0
642 Объявляет — const double TotalRegenTime = TileRegenTimesAverage * static_cast<double>(NumTilesToRegen + TilesToAddForLongCurrentTileRegen);
645 Объявляет — const double NextRegenTimeSliceTime = FMath::Clamp(TotalRegenTime / static_cast<double>(MaxDesiredFramesToRegen), MinTimeSliceDuration, MaxTimeSliceDuration);
647 Вызывает TimeSlicer.SetupTimeSlice(NextRegenTimeSliceTime)
649 Ветка препроцессора — #if !UE_BUILD_SHIPPING
650   Вызывает CSV_CUSTOM_STAT(NavigationSystem, NavTileRegenTimeSliceTimeMs, static_cast<float>(NextRegenTimeSliceTime * 1000.), ECsvCustomStatOp::Set)
651   Вызывает CSV_CUSTOM_STAT(NavigationSystem, NavTileNumTilesToRegen, NumTilesToRegen, ECsvCustomStatOp::Set)
652   Вызывает CSV_CUSTOM_STAT(NavigationSystem, NavTilesToAddForLongCurrentTileRegen, TilesToAddForLongCurrentTileRegen, ECsvCustomStatOp::Set)
653   Вызывает CSV_CUSTOM_STAT(NavigationSystem, NavTileAvRegenTimeMs, static_cast<float>(MovingWindowTileRegenTime.GetAverage() * 1000.), ECsvCustomStatOp::Set)
654   Вызывает CSV_CUSTOM_STAT(NavigationSystem, NavTileAvRegenDeltaTimeMs, static_cast<float>(MovingWindowDeltaTime.GetAverage() * 1000.), ECsvCustomStatOp::Set)
656   Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); ++NavDataIndex)
658     Если (TileWaitTimes.IsValidIndex(NavDataIndex))
660       Ветка препроцессора — #if CSV_PROFILER_STATS
661         Объявляет — const float WaitTime = static_cast<float>(GetAverageTileWaitTime(NavDataIndex) * 1000.);
663         Объявляет — const FString StatName = FString::Printf(TEXT("NavTileAvTileWaitTimeMs_%s"), *GetNameSafe(NavDataSet[NavDataIndex]));
664         Вызывает FCsvProfiler::RecordCustomStat(*StatName, CSV_CATEGORY_INDEX(NavTasksDelays), WaitTime, ECsvCustomStatOp::Set)
667       Вызывает ResetTileWaitTime(NavDataIndex)
```

<a id="sym-1482764"></a>

## FNavRegenTimeSliceManager::SetMinTimeSliceDuration

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 673 · function

```
void FNavRegenTimeSliceManager::SetMinTimeSliceDuration(double NewMinTimeSliceDuration)
```

AST · строки 673–678

```
675 Записывает в MinTimeSliceDuration значение NewMinTimeSliceDuration
677 Вызывает UE_LOGF(LogNavigationDataBuild, Verbose, "Navigation System: MinTimeSliceDuration = %f", MinTimeSliceDuration)
```

<a id="sym-1482765"></a>

## FNavRegenTimeSliceManager::SetMaxTimeSliceDuration

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 680 · function

```
void FNavRegenTimeSliceManager::SetMaxTimeSliceDuration(double NewMaxTimeSliceDuration)
```

AST · строки 680–685

```
682 Записывает в MaxTimeSliceDuration значение NewMaxTimeSliceDuration
684 Вызывает UE_LOGF(LogNavigationDataBuild, Verbose, "Navigation System: MaxTimeSliceDuration = %f", MaxTimeSliceDuration)
```

<a id="sym-1482766"></a>

## FNavRegenTimeSliceManager::SetMaxDesiredTileRegenDuration

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 687 · function

```
void FNavRegenTimeSliceManager::SetMaxDesiredTileRegenDuration(float NewMaxDesiredTileRegenDuration)
```

AST · строки 687–692

```
689 Записывает в MaxDesiredTileRegenDuration значение NewMaxDesiredTileRegenDuration
691 Вызывает UE_LOGF(LogNavigationDataBuild, Verbose, "Navigation System: MaxDesiredTileRegenDuration = %f", MaxDesiredTileRegenDuration)
```

<a id="sym-1482767"></a>

## FNavRegenTimeSliceManager::LogTileStatistics

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 695 · function

```
void FNavRegenTimeSliceManager::LogTileStatistics(const TArray<TObjectPtr<ANavigationData>> & NavDataSet) const
```

AST · строки 695–728

```
697 Вызывает UE_SUPPRESS(LogNavigationHistory, Log, { // Log median tile processing time every 60 frames. const bool bLog = GFrameCounter % 60 == 0; const double HistoryDuration = FPlatformTime::Seconds() - TileHistoryStartTime; for (int32 NavDataIndex = 0; bLog && NavDataIndex < NavDataSet.Num(); ++NavDataIndex) { if (TileHistoryData.IsValidIndex(NavDataIndex)) { TArray<FTileHistoryData> HistoryData = TileHistoryData[NavDataIndex]; if (HistoryData.Num() > 0) { const int32 MedianIndex = HistoryData.Num()/2; const int32 HighIndex = int(HistoryData.Num()*0.9); HistoryData.Sort([](const FTileHistoryData& A, const FTileHistoryData& B){ return A.TileRegenTime < B.TileRegenTime; }); const double MedianRegenTimeMs = HistoryData[MedianIndex].TileRegenTime * 1000.f; const double HighRegenTimeMs = HistoryData[HighIndex].TileRegenTime * 1000.f; const int64 MedianRegenFrames = HistoryData[MedianIndex].EndRegenFrame - HistoryData[MedianIndex].StartRegenFrame; HistoryData.Sort([](const FTileHistoryData& A, const FTileHistoryData& B){ return A.TileWaitTime < B.TileWaitTime; }); const double MedianWaitTimeMs = HistoryData[MedianIndex].TileWaitTime * 1000.f; const double HighWaitTimeMs = HistoryData[HighIndex].TileWaitTime * 1000.f; UE_LOGF(LogNavigationHistory, Log, "%-35ls Median tile stats: regen time: %2.2f ms, regen frames %lld, wait time: %4.f ms (high regen time: %2.2f ms, high wait time: %4.f ms) regen count: %i, regen/s: %0.2f", *GetNameSafe(NavDataSet[NavDataIndex]), MedianRegenTimeMs, MedianRegenFrames, MedianWaitTimeMs, HighRegenTimeMs, HighWaitTimeMs, HistoryData.Num(), HistoryData.Num()/HistoryDuration); } } } })
```

<a id="sym-1482768"></a>

## FNavRegenTimeSliceManager::LogTileStatistics::__anon41b1c7ac0702

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 712 · function

```
FNavRegenTimeSliceManager::LogTileStatistics::__anon41b1c7ac0702(const FTileHistoryData& A, const FTileHistoryData& B)
```

Лямбда AST · строки 712–712

```
712 Захват лямбды — []
712 Возвращает A.TileRegenTime < B.TileRegenTime
```

<a id="sym-1482769"></a>

## FNavRegenTimeSliceManager::LogTileStatistics::__anon41b1c7ac0802

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 717 · function

```
FNavRegenTimeSliceManager::LogTileStatistics::__anon41b1c7ac0802(const FTileHistoryData& A, const FTileHistoryData& B)
```

Лямбда AST · строки 717–717

```
717 Захват лямбды — []
717 Возвращает A.TileWaitTime < B.TileWaitTime
```

<a id="sym-1482770"></a>

## UNavigationSystemV1::UNavigationSystemV1

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 750 · function

```
UNavigationSystemV1::UNavigationSystemV1(const FObjectInitializer & ObjectInitializer)
```

AST · строки 750–974

```
751 Инициализирует — : Super(ObjectInitializer) , bTickWhilePaused(false) , bDirtyNavDataPackageOnNavigationGenerationFinished(false) , bWholeWorldNavigable(false) , bSkipAgentHeightCheckWhenPickingNavData(false) , DirtyAreaWarningSizeThreshold(-1.0f) , GatheringNavModifiersWarningLimitTime(-1.0f) , BuildBounds(EForceInit::ForceInit) , OperationMode(FNavigationSystemRunMode::InvalidMode) , bAbortAsyncQueriesRequested(false) , NavBuildingLockFlags(0) , InitialNavBuildingLockFlags(0) , bInitialSetupHasBeenPerformed(false) , bInitialLevelsAdded(false) , bWorldInitDone(false) , bCleanUpDone(false) , CurrentlyDrawnNavDataIndex(0)
769 Ветка препроцессора — #if WITH_EDITOR
770   Записывает в NavUpdateLockFlags значение 0
772 Операция — struct FDelegatesInitializer { FDelegatesInitializer() { UNavigationSystemBase::GetSupportsDynamicChangesDelegate().BindStatic(&UNavigationSystemV1::SupportsDynamicChanges); UNavigationSystemBase::GetAddNavigationElementDelegate().BindStatic(&UNavigationSystemV1::AddNavigationElement); UNavigationSystemBase::GetRemoveNavigationElementDelegate().BindStatic(&UNavigationSystemV1::RemoveNavigationElement); UNavigationSystemBase::GetUpdateNavigationElementDelegate().BindStatic(&UNavigationSystemV1::OnNavigationElementUpdated); UNavigationSystemBase::GetUpdateNavigationElementBoundsDelegate().BindLambda( [](UWorld* World, FNavigationElementHandle Handle, const FBox& NewBounds, const TConstArrayView<FBox> DirtyAreas) { if (UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World)) { NavSys->UpdateNavOctreeElementBounds(Handle, NewBounds, DirtyAreas); } }); UNavigationSystemBase::RegisterNavRelevantObjectDelegate().BindLambda([](UObject& Object) { UNavigationSystemV1::OnNavRelevantObjectRegistered(Object); }); UNavigationSystemBase::UpdateNavRelevantObjectDelegate().BindStatic(&UNavigationSystemV1::UpdateNavRelevantObjectInNavOctree); UNavigationSystemBase::UnregisterNavRelevantObjectDelegate().BindLambda([](UObject& Object) { UNavigationSystemV1::OnNavRelevantObjectUnregistered(Object); }); UNavigationSystemBase::OnObjectBoundsChangedDelegate().BindLambda([](UObject& Object, const FBox& NewBounds, const TConstArrayView<FBox> DirtyAreas) { if (UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Object.GetWorld())) { NavSys->UpdateNavOctreeElementBounds(FNavigationElementHandle(&Object), NewBounds, DirtyAreas); } }); UNavigationSystemBase::UpdateActorDataDelegate().BindStatic(&UNavigationSystemV1::UpdateActorInNavOctree); UNavigationSystemBase::UpdateComponentDataDelegate().BindStatic(&UNavigationSystemV1::UpdateComponentInNavOctree); UNavigationSystemBase::UpdateComponentDataAfterMoveDelegate().BindLambda([](USceneComponent& Comp) { UNavigationSystemV1::UpdateNavOctreeAfterMove(&Comp); }); UNavigationSystemBase::OnActorBoundsChangedDelegate().BindLambda([](AActor& Actor) { UNavigationSystemV1::UpdateNavOctreeBounds(&Actor); }); UNavigationSystemBase::OnPostEditActorMoveDelegate().BindLambda([](AActor& Actor) { // update actor and all its components in navigation system after finishing move // USceneComponent::UpdateNavigationData works only in game world UNavigationSystemV1::UpdateNavOctreeBounds(&Actor); TArray<AActor*> ParentedActors; Actor.GetAttachedActors(ParentedActors); for (int32 Idx = 0; Idx < ParentedActors.Num(); Idx++) { UNavigationSystemV1::UpdateNavOctreeBounds(ParentedActors[Idx]); } // We need to check this actor has registered all their components post spawn / load // before attempting to update the components in the nav octree. // Without this check we were getting an issue with UNavRelevantComponent::GetNavigationParent(). if (Actor.HasActorRegisteredAllComponents()) { // not doing manual update of all attached actors since UpdateActorAndComponentsInNavOctree should take care of it UNavigationSystemV1::UpdateActorAndComponentsInNavOctree(Actor); } }); UNavigationSystemBase::OnComponentTransformChangedDelegate().BindLambda([](USceneComponent& Comp) { if (ShouldUpdateNavOctreeOnComponentChange()) { UpdateNavOctreeAfterMove(&Comp); } }); UNavigationSystemBase::OnActorRegisteredDelegate().BindLambda([](AActor& Actor) { UNavigationSystemV1::OnActorRegistered(&Actor); }); UNavigationSystemBase::OnActorUnregisteredDelegate().BindLambda([](AActor& Actor) { UNavigationSystemV1::OnActorUnregistered(&Actor); }); UNavigationSystemBase::OnComponentRegisteredDelegate().BindLambda([](UActorComponent& Comp) { UNavigationSystemV1::OnComponentRegistered(&Comp); }); UNavigationSystemBase::OnComponentUnregisteredDelegate().BindLambda([](UActorComponent& Comp) { UNavigationSystemV1::OnComponentUnregistered(&Comp); }); UNavigationSystemBase::RegisterComponentDelegate().BindLambda([](UActorComponent& Comp) { UNavigationSystemV1::RegisterComponent(&Comp); }); UNavigationSystemBase::UnregisterComponentDelegate().BindLambda([](UActorComponent& Comp) { UNavigationSystemV1::UnregisterComponent(&Comp); }); UNavigationSystemBase::RemoveActorDataDelegate().BindLambda([](AActor& Actor) { UNavigationSystemV1::ClearNavOctreeAll(&Actor); }); UNavigationSystemBase::HasComponentDataDelegate().BindLambda([](UActorComponent& Comp) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Comp.GetWorld()); const FNavigationElementHandle Element(&Comp); return (NavSys && (NavSys->GetNavOctreeIdForElement(Element) || NavSys->HasPendingUpdateForElement(Element))); }); UNavigationSystemBase::GetDefaultSupportedAgentDelegate().BindStatic(&UNavigationSystemV1::GetDefaultSupportedAgent); UNavigationSystemBase::GetBiggestSupportedAgentDelegate().BindStatic(&UNavigationSystemV1::GetBiggestSupportedAgent); UNavigationSystemBase::UpdateActorAndComponentDataDelegate().BindStatic(&UNavigationSystemV1::UpdateActorAndComponentsInNavOctree); UNavigationSystemBase::OnComponentBoundsChangedDelegate().BindLambda([](UActorComponent& Comp, const FBox& NewBounds, const FBox& DirtyArea) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Comp.GetWorld()); if (NavSys) { NavSys->UpdateNavOctreeElementBounds(FNavigationElementHandle(&Comp), NewBounds, {DirtyArea}); } }); //UNavigationSystemBase::GetNavDataForPropsDelegate(); UNavigationSystemBase::GetNavDataForActorDelegate().BindStatic(&UNavigationSystemV1::GetNavDataForActor); #if WITH_RECAST UNavigationSystemBase::GetDefaultNavDataClassDelegate().BindLambda([]() { return ARecastNavMesh::StaticClass(); }); #endif // WITH_RECAST UNavigationSystemBase::VerifyNavigationRenderingComponentsDelegate().BindLambda([](UWorld& World, const bool bShow) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->VerifyNavigationRenderingComponents(bShow); } }); UNavigationSystemBase::BuildDelegate().BindLambda([](UWorld& World) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->Build(); } }); #if WITH_EDITOR UNavigationSystemBase::OnPIEStartDelegate().BindLambda([](UWorld& World) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->OnPIEStart(); } }); UNavigationSystemBase::OnPIEEndDelegate().BindLambda([](UWorld& World) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->OnPIEEnd(); } }); UNavigationSystemBase::UpdateLevelCollisionDelegate().BindLambda([](ULevel& Level) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&Level); if (NavSys) { NavSys->UpdateLevelCollision(&Level); } }); UNavigationSystemBase::SetNavigationAutoUpdateEnableDelegate().BindStatic(&UNavigationSystemV1::SetNavigationAutoUpdateEnabled); /*.BindLambda([](const bool bNewEnable, UNavigationSystemBase* InNavigationSystem) { })*/ UNavigationSystemBase::AddNavigationUpdateLockDelegate().BindLambda([](UWorld& World, uint8 Flags) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->AddNavigationUpdateLock(Flags); } }); UNavigationSystemBase::RemoveNavigationUpdateLockDelegate().BindLambda([](UWorld& World, uint8 Flags) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->RemoveNavigationUpdateLock(Flags); } }); UNavigationSystemBase::GetWorldPartitionNavigationDataBuilderOverlapDelegate().BindStatic(&UNavigationSystemV1::GetWorldPartitionNavigationDataBuilderOverlap); #endif // WITH_EDITOR #if ENABLE_VISUAL_LOG FVisualLogger::NavigationDataDumpDelegate.AddStatic(&NavigationDataDump); #endif // ENABLE_VISUAL_LOG } }
925 Объявляет — static FDelegatesInitializer DelegatesInitializer;
928 Операция — (void)DelegatesInitializer
931 Записывает в CrowdManagerClass значение FSoftObjectPath(TEXT("/Script/AIModule.CrowdManager"))
934 Записывает в NextInvokersUpdateTime значение 0.
935 Записывает в ActiveTilesUpdateInterval значение 1.f
936 Записывает в bGenerateNavigationOnlyAroundNavigationInvokers значение false
937 Записывает в DataGatheringMode значение ENavDataGatheringModeConfig::Instant
938 Записывает в bShouldDiscardSubLevelNavData значение true
940 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
943   Вызывает AsyncPathFindingQueries.Reserve( INITIAL_ASYNC_QUERIES_SIZE )
944   Вызывает NavDataRegistrationQueue.Reserve( REGISTRATION_QUEUE_SIZE )
946   Вызывает FWorldDelegates::OnWorldPostActorTick.AddUObject(this, &UNavigationSystemV1::OnWorldPostActorTick)
947   Вызывает FWorldDelegates::LevelAddedToWorld.AddUObject(this, &UNavigationSystemV1::OnLevelAddedToWorld)
948   Вызывает FWorldDelegates::LevelRemovedFromWorld.AddUObject(this, &UNavigationSystemV1::OnLevelRemovedFromWorld)
949   Вызывает FWorldDelegates::OnWorldBeginTearDown.AddUObject(this, &UNavigationSystemV1::OnBeginTearingDown)
950   Ветка препроцессора — #if !UE_BUILD_SHIPPING
951     Вызывает FCoreDelegates::OnGetOnScreenMessages.AddUObject(this, &UNavigationSystemV1::GetOnScreenMessages)
954   Если (const UWorld* World = UNavigationSystemV1::GetWorld())
956     Записывает в Repository значение World->GetSubsystem<UNavigationObjectRepository>()
959   Если (Repository == nullptr)
961     Вызывает UE_LOGF(LogNavigation, Warning, "UNavigationObjectRepository is required for navigation system operations.")
964 Иначе
964   Если (GetClass() == UNavigationSystemV1::StaticClass())
966     Вызывает SetDefaultWalkableArea(UNavArea_Default::StaticClass())
967     Вызывает SetDefaultObstacleArea(UNavArea_Obstacle::StaticClass())
969     Ветка препроцессора — #if WITH_RECAST
970       Объявляет — const FTransform RecastToUnrealTransform(Recast2UnrealMatrix());
971       Вызывает SetCoordTransform(ENavigationCoordSystem::Navigation, ENavigationCoordSystem::Unreal, RecastToUnrealTransform)
```

<a id="sym-1482771"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 774 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer()
```

AST · строки 774–923

```
776 Вызывает UNavigationSystemBase::GetSupportsDynamicChangesDelegate().BindStatic(&UNavigationSystemV1::SupportsDynamicChanges)
777 Вызывает UNavigationSystemBase::GetAddNavigationElementDelegate().BindStatic(&UNavigationSystemV1::AddNavigationElement)
778 Вызывает UNavigationSystemBase::GetRemoveNavigationElementDelegate().BindStatic(&UNavigationSystemV1::RemoveNavigationElement)
779 Вызывает UNavigationSystemBase::GetUpdateNavigationElementDelegate().BindStatic(&UNavigationSystemV1::OnNavigationElementUpdated)
781 Вызывает UNavigationSystemBase::GetUpdateNavigationElementBoundsDelegate().BindLambda( [](UWorld* World, FNavigationElementHandle Handle, const FBox& NewBounds, const TConstArrayView<FBox> DirtyAreas) { if (UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World)) { NavSys->UpdateNavOctreeElementBounds(Handle, NewBounds, DirtyAreas); } })
790 Вызывает UNavigationSystemBase::RegisterNavRelevantObjectDelegate().BindLambda([](UObject& Object) { UNavigationSystemV1::OnNavRelevantObjectRegistered(Object); })
791 Вызывает UNavigationSystemBase::UpdateNavRelevantObjectDelegate().BindStatic(&UNavigationSystemV1::UpdateNavRelevantObjectInNavOctree)
792 Вызывает UNavigationSystemBase::UnregisterNavRelevantObjectDelegate().BindLambda([](UObject& Object) { UNavigationSystemV1::OnNavRelevantObjectUnregistered(Object); })
793 Вызывает UNavigationSystemBase::OnObjectBoundsChangedDelegate().BindLambda([](UObject& Object, const FBox& NewBounds, const TConstArrayView<FBox> DirtyAreas) { if (UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Object.GetWorld())) { NavSys->UpdateNavOctreeElementBounds(FNavigationElementHandle(&Object), NewBounds, DirtyAreas); } })
801 Вызывает UNavigationSystemBase::UpdateActorDataDelegate().BindStatic(&UNavigationSystemV1::UpdateActorInNavOctree)
802 Вызывает UNavigationSystemBase::UpdateComponentDataDelegate().BindStatic(&UNavigationSystemV1::UpdateComponentInNavOctree)
803 Вызывает UNavigationSystemBase::UpdateComponentDataAfterMoveDelegate().BindLambda([](USceneComponent& Comp) { UNavigationSystemV1::UpdateNavOctreeAfterMove(&Comp); })
804 Вызывает UNavigationSystemBase::OnActorBoundsChangedDelegate().BindLambda([](AActor& Actor) { UNavigationSystemV1::UpdateNavOctreeBounds(&Actor); })
805 Вызывает UNavigationSystemBase::OnPostEditActorMoveDelegate().BindLambda([](AActor& Actor) { // update actor and all its components in navigation system after finishing move // USceneComponent::UpdateNavigationData works only in game world UNavigationSystemV1::UpdateNavOctreeBounds(&Actor); TArray<AActor*> ParentedActors; Actor.GetAttachedActors(ParentedActors); for (int32 Idx = 0; Idx < ParentedActors.Num(); Idx++) { UNavigationSystemV1::UpdateNavOctreeBounds(ParentedActors[Idx]); } // We need to check this actor has registered all their components post spawn / load // before attempting to update the components in the nav octree. // Without this check we were getting an issue with UNavRelevantComponent::GetNavigationParent(). if (Actor.HasActorRegisteredAllComponents()) { // not doing manual update of all attached actors since UpdateActorAndComponentsInNavOctree should take care of it UNavigationSystemV1::UpdateActorAndComponentsInNavOctree(Actor); } })
826 Вызывает UNavigationSystemBase::OnComponentTransformChangedDelegate().BindLambda([](USceneComponent& Comp) { if (ShouldUpdateNavOctreeOnComponentChange()) { UpdateNavOctreeAfterMove(&Comp); } })
833 Вызывает UNavigationSystemBase::OnActorRegisteredDelegate().BindLambda([](AActor& Actor) { UNavigationSystemV1::OnActorRegistered(&Actor); })
834 Вызывает UNavigationSystemBase::OnActorUnregisteredDelegate().BindLambda([](AActor& Actor) { UNavigationSystemV1::OnActorUnregistered(&Actor); })
835 Вызывает UNavigationSystemBase::OnComponentRegisteredDelegate().BindLambda([](UActorComponent& Comp) { UNavigationSystemV1::OnComponentRegistered(&Comp); })
836 Вызывает UNavigationSystemBase::OnComponentUnregisteredDelegate().BindLambda([](UActorComponent& Comp) { UNavigationSystemV1::OnComponentUnregistered(&Comp); })
837 Вызывает UNavigationSystemBase::RegisterComponentDelegate().BindLambda([](UActorComponent& Comp) { UNavigationSystemV1::RegisterComponent(&Comp); })
838 Вызывает UNavigationSystemBase::UnregisterComponentDelegate().BindLambda([](UActorComponent& Comp) { UNavigationSystemV1::UnregisterComponent(&Comp); })
839 Вызывает UNavigationSystemBase::RemoveActorDataDelegate().BindLambda([](AActor& Actor) { UNavigationSystemV1::ClearNavOctreeAll(&Actor); })
840 Вызывает UNavigationSystemBase::HasComponentDataDelegate().BindLambda([](UActorComponent& Comp) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Comp.GetWorld()); const FNavigationElementHandle Element(&Comp); return (NavSys && (NavSys->GetNavOctreeIdForElement(Element) || NavSys->HasPendingUpdateForElement(Element))); })
846 Вызывает UNavigationSystemBase::GetDefaultSupportedAgentDelegate().BindStatic(&UNavigationSystemV1::GetDefaultSupportedAgent)
847 Вызывает UNavigationSystemBase::GetBiggestSupportedAgentDelegate().BindStatic(&UNavigationSystemV1::GetBiggestSupportedAgent)
848 Вызывает UNavigationSystemBase::UpdateActorAndComponentDataDelegate().BindStatic(&UNavigationSystemV1::UpdateActorAndComponentsInNavOctree)
849 Вызывает UNavigationSystemBase::OnComponentBoundsChangedDelegate().BindLambda([](UActorComponent& Comp, const FBox& NewBounds, const FBox& DirtyArea) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Comp.GetWorld()); if (NavSys) { NavSys->UpdateNavOctreeElementBounds(FNavigationElementHandle(&Comp), NewBounds, {DirtyArea}); } })
858 Вызывает UNavigationSystemBase::GetNavDataForActorDelegate().BindStatic(&UNavigationSystemV1::GetNavDataForActor)
860 Ветка препроцессора — #if WITH_RECAST
861   Вызывает UNavigationSystemBase::GetDefaultNavDataClassDelegate().BindLambda([]() { return ARecastNavMesh::StaticClass(); })
863 Вызывает UNavigationSystemBase::VerifyNavigationRenderingComponentsDelegate().BindLambda([](UWorld& World, const bool bShow) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->VerifyNavigationRenderingComponents(bShow); } })
870 Вызывает UNavigationSystemBase::BuildDelegate().BindLambda([](UWorld& World) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->Build(); } })
877 Ветка препроцессора — #if WITH_EDITOR
878   Вызывает UNavigationSystemBase::OnPIEStartDelegate().BindLambda([](UWorld& World) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->OnPIEStart(); } })
885   Вызывает UNavigationSystemBase::OnPIEEndDelegate().BindLambda([](UWorld& World) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->OnPIEEnd(); } })
892   Вызывает UNavigationSystemBase::UpdateLevelCollisionDelegate().BindLambda([](ULevel& Level) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&Level); if (NavSys) { NavSys->UpdateLevelCollision(&Level); } })
899   Вызывает UNavigationSystemBase::SetNavigationAutoUpdateEnableDelegate().BindStatic(&UNavigationSystemV1::SetNavigationAutoUpdateEnabled)
903   Вызывает UNavigationSystemBase::AddNavigationUpdateLockDelegate().BindLambda([](UWorld& World, uint8 Flags) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->AddNavigationUpdateLock(Flags); } })
910   Вызывает UNavigationSystemBase::RemoveNavigationUpdateLockDelegate().BindLambda([](UWorld& World, uint8 Flags) { UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World); if (NavSys) { NavSys->RemoveNavigationUpdateLock(Flags); } })
917   Вызывает UNavigationSystemBase::GetWorldPartitionNavigationDataBuilderOverlapDelegate().BindStatic(&UNavigationSystemV1::GetWorldPartitionNavigationDataBuilderOverlap)
920 Ветка препроцессора — #if ENABLE_VISUAL_LOG
921   Вызывает FVisualLogger::NavigationDataDumpDelegate.AddStatic(&NavigationDataDump)
```

<a id="sym-1482772"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0902

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 783 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0902(UWorld* World, FNavigationElementHandle Handle, const FBox& NewBounds, const TConstArrayView<FBox> DirtyAreas)
```

Лямбда AST · строки 783–788

```
782 Захват лямбды — []
784 Если (UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World))
786   Вызывает NavSys->UpdateNavOctreeElementBounds(Handle, NewBounds, DirtyAreas)
```

<a id="sym-1482773"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0a02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 790 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0a02(UObject& Object)
```

Лямбда AST · строки 790–790

```
790 Захват лямбды — []
790 Вызывает UNavigationSystemV1::OnNavRelevantObjectRegistered(Object)
```

<a id="sym-1482774"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0b02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 792 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0b02(UObject& Object)
```

Лямбда AST · строки 792–792

```
792 Захват лямбды — []
792 Вызывает UNavigationSystemV1::OnNavRelevantObjectUnregistered(Object)
```

<a id="sym-1482775"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0c02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 794 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0c02(UObject& Object, const FBox& NewBounds, const TConstArrayView<FBox> DirtyAreas)
```

Лямбда AST · строки 794–799

```
793 Захват лямбды — []
795 Если (UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Object.GetWorld()))
797   Вызывает NavSys->UpdateNavOctreeElementBounds(FNavigationElementHandle(&Object), NewBounds, DirtyAreas)
```

<a id="sym-1482776"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0d02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 803 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0d02(USceneComponent& Comp)
```

Лямбда AST · строки 803–803

```
803 Захват лямбды — []
803 Вызывает UNavigationSystemV1::UpdateNavOctreeAfterMove(&Comp)
```

<a id="sym-1482777"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0e02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 804 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0e02(AActor& Actor)
```

Лямбда AST · строки 804–804

```
804 Захват лямбды — []
804 Вызывает UNavigationSystemV1::UpdateNavOctreeBounds(&Actor)
```

<a id="sym-1482778"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0f02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 805 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac0f02(AActor& Actor)
```

Лямбда AST · строки 805–825

```
805 Захват лямбды — []
808 Вызывает UNavigationSystemV1::UpdateNavOctreeBounds(&Actor)
810 Объявляет — TArray<AActor*> ParentedActors;
811 Вызывает Actor.GetAttachedActors(ParentedActors)
812 Цикл — for (int32 Idx = 0; Idx < ParentedActors.Num(); Idx++)
814   Вызывает UNavigationSystemV1::UpdateNavOctreeBounds(ParentedActors[Idx])
820 Если (Actor.HasActorRegisteredAllComponents())
823   Вызывает UNavigationSystemV1::UpdateActorAndComponentsInNavOctree(Actor)
```

<a id="sym-1482779"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1002

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 827 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1002(USceneComponent& Comp)
```

Лямбда AST · строки 827–832

```
826 Захват лямбды — []
828 Если (ShouldUpdateNavOctreeOnComponentChange())
830   Вызывает UpdateNavOctreeAfterMove(&Comp)
```

<a id="sym-1482780"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1102

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 833 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1102(AActor& Actor)
```

Лямбда AST · строки 833–833

```
833 Захват лямбды — []
833 Вызывает UNavigationSystemV1::OnActorRegistered(&Actor)
```

<a id="sym-1482781"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1202

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 834 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1202(AActor& Actor)
```

Лямбда AST · строки 834–834

```
834 Захват лямбды — []
834 Вызывает UNavigationSystemV1::OnActorUnregistered(&Actor)
```

<a id="sym-1482782"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1302

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 835 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1302(UActorComponent& Comp)
```

Лямбда AST · строки 835–835

```
835 Захват лямбды — []
835 Вызывает UNavigationSystemV1::OnComponentRegistered(&Comp)
```

<a id="sym-1482783"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1402

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 836 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1402(UActorComponent& Comp)
```

Лямбда AST · строки 836–836

```
836 Захват лямбды — []
836 Вызывает UNavigationSystemV1::OnComponentUnregistered(&Comp)
```

<a id="sym-1482784"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1502

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 837 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1502(UActorComponent& Comp)
```

Лямбда AST · строки 837–837

```
837 Захват лямбды — []
837 Вызывает UNavigationSystemV1::RegisterComponent(&Comp)
```

<a id="sym-1482785"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1602

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 838 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1602(UActorComponent& Comp)
```

Лямбда AST · строки 838–838

```
838 Захват лямбды — []
838 Вызывает UNavigationSystemV1::UnregisterComponent(&Comp)
```

<a id="sym-1482786"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1702

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 839 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1702(AActor& Actor)
```

Лямбда AST · строки 839–839

```
839 Захват лямбды — []
839 Вызывает UNavigationSystemV1::ClearNavOctreeAll(&Actor)
```

<a id="sym-1482787"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1802

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 841 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1802(UActorComponent& Comp)
```

Лямбда AST · строки 841–845

```
840 Захват лямбды — []
842 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Comp.GetWorld());
843 Объявляет — const FNavigationElementHandle Element(&Comp);
844 Возвращает (NavSys && (NavSys->GetNavOctreeIdForElement(Element) || NavSys->HasPendingUpdateForElement(Element)))
```

<a id="sym-1482788"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1902

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 850 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1902(UActorComponent& Comp, const FBox& NewBounds, const FBox& DirtyArea)
```

Лямбда AST · строки 850–856

```
849 Захват лямбды — []
851 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Comp.GetWorld());
852 Если (NavSys)
854   Вызывает NavSys->UpdateNavOctreeElementBounds(FNavigationElementHandle(&Comp), NewBounds, {DirtyArea})
```

<a id="sym-1482789"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1a02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 861 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1a02()
```

Лямбда AST · строки 861–861

```
861 Захват лямбды — []
861 Возвращает ARecastNavMesh::StaticClass()
```

<a id="sym-1482790"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1b02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 863 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1b02(UWorld& World, const bool bShow)
```

Лямбда AST · строки 863–869

```
863 Захват лямбды — []
864 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World);
865 Если (NavSys)
867   Вызывает NavSys->VerifyNavigationRenderingComponents(bShow)
```

<a id="sym-1482791"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1c02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 870 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1c02(UWorld& World)
```

Лямбда AST · строки 870–876

```
870 Захват лямбды — []
871 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World);
872 Если (NavSys)
874   Вызывает NavSys->Build()
```

<a id="sym-1482792"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1d02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 878 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1d02(UWorld& World)
```

Лямбда AST · строки 878–884

```
878 Захват лямбды — []
879 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World);
880 Если (NavSys)
882   Вызывает NavSys->OnPIEStart()
```

<a id="sym-1482793"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1e02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 885 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1e02(UWorld& World)
```

Лямбда AST · строки 885–891

```
885 Захват лямбды — []
886 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World);
887 Если (NavSys)
889   Вызывает NavSys->OnPIEEnd()
```

<a id="sym-1482794"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1f02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 892 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac1f02(ULevel& Level)
```

Лямбда AST · строки 892–898

```
892 Захват лямбды — []
893 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&Level);
894 Если (NavSys)
896   Вызывает NavSys->UpdateLevelCollision(&Level)
```

<a id="sym-1482795"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac2002

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 903 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac2002(UWorld& World, uint8 Flags)
```

Лямбда AST · строки 903–909

```
903 Захват лямбды — []
904 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World);
905 Если (NavSys)
907   Вызывает NavSys->AddNavigationUpdateLock(Flags)
```

<a id="sym-1482796"></a>

## UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac2102

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 910 · function

```
UNavigationSystemV1::UNavigationSystemV1::FDelegatesInitializer::FDelegatesInitializer::__anon41b1c7ac2102(UWorld& World, uint8 Flags)
```

Лямбда AST · строки 910–916

```
910 Захват лямбды — []
911 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(&World);
912 Если (NavSys)
914   Вызывает NavSys->RemoveNavigationUpdateLock(Flags)
```

<a id="sym-1482797"></a>

## UNavigationSystemV1::FinishDestroy

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 976 · function

```
void UNavigationSystemV1::FinishDestroy()
```

AST · строки 976–983

```
978 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
980   Вызывает CleanUp(FNavigationSystem::ECleanupMode::CleanupUnsafe)
982 Вызывает Super::FinishDestroy()
```

<a id="sym-1482798"></a>

## UNavigationSystemV1::GatherDebugLabels

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 985 · function

```
void UNavigationSystemV1::GatherDebugLabels(TArray<FString> & InOutDebugLabels) const
```

AST · строки 985–1032

```
987 Если (Repository)
989   Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("Repository Navigation Elements count: %i"), Repository->GetNumRegisteredElements()))
990   Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("Repository UObjects count: %i"), Repository->GetNumRegisteredUObjects()))
991   Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("Repository Custom NavLinks count: %i"), Repository->GetNumRegisteredCustomLinks()))
994 Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("NavData count: %i"), NavDataSet.Num()))
995 Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("MainNavData: %s"), MainNavData ? *MainNavData->GetName() : TEXT("none")))
996 Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("Custom NavLinks count: %i"), GetNumCustomLinks()))
998 Если (GetNavOctree())
1000   Объявляет — int32 NumNodes = 0;
1001   Объявляет — int32 NumElements = 0;
1003   Вызывает GetNavOctree()->FindNodesWithPredicate( [](FNavigationOctree::FNodeIndex /*ParentNodeIndex*/, FNavigationOctree::FNodeIndex /*NodeIndex*/, const FBoxCenterAndExtent&) { return true; }, [&, Octree = GetNavOctree()](FNavigationOctree::FNodeIndex /*ParentNodeIndex*/, const FNavigationOctree::FNodeIndex NodeIndex, const FBoxCenterAndExtent&) { NumNodes++; NumElements += Octree->GetElementsForNode(NodeIndex).Num(); })
1011   Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("Octree node count: %i"), NumNodes))
1012   Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("Octree element count: %i"), NumElements))
1015 Ветка препроцессора — #if WITH_NAVMESH_CLUSTER_LINKS
1016   Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("Using cluster links")))
1019 Если (IsActiveTilesGenerationEnabled())
1021   Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("Invoker Locations: %i"), GetInvokerLocations().Num()))
1024 Объявляет — const int32 Running = GetNumRunningBuildTasks();
1025 Объявляет — const int32 Remaining = GetNumRemainingBuildTasks();
1026 Если (Running || Remaining)
1028   Вызывает InOutDebugLabels.Add(FString::Printf(TEXT("Tile jobs running/remaining: %6d / %6d"), Running, Remaining))
1031 Вызывает InOutDebugLabels.Add(TEXT(""))
```

<a id="sym-1482799"></a>

## UNavigationSystemV1::GatherDebugLabels::__anon41b1c7ac2202

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1004 · function

```
UNavigationSystemV1::GatherDebugLabels::__anon41b1c7ac2202(FNavigationOctree::FNodeIndex , FNavigationOctree::FNodeIndex , const FBoxCenterAndExtent&)
```

Лямбда AST · строки 1004–1004

```
1004 Захват лямбды — []
1004 Возвращает true
```

<a id="sym-1482800"></a>

## UNavigationSystemV1::GatherDebugLabels::__anon41b1c7ac2302

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1006 · function

```
UNavigationSystemV1::GatherDebugLabels::__anon41b1c7ac2302(FNavigationOctree::FNodeIndex , const FNavigationOctree::FNodeIndex NodeIndex, const FBoxCenterAndExtent&)
```

Лямбда AST · строки 1006–1009

```
1005 Захват лямбды — [&, Octree = GetNavOctree()]
1007 Операция — NumNodes++
1008 Обновляет NumElements операцией += с Octree->GetElementsForNode(NodeIndex).Num()
```

<a id="sym-1482801"></a>

## UNavigationSystemV1::ConfigureAsStatic

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1034 · function

```
void UNavigationSystemV1::ConfigureAsStatic(bool bEnableStatic)
```

AST · строки 1034–1038

```
1036 Записывает в bStaticRuntimeNavigation значение bEnableStatic
1037 Вызывает SetWantsComponentChangeNotifies(!bEnableStatic)
```

<a id="sym-1482802"></a>

## UNavigationSystemV1::SetUpdateNavOctreeOnComponentChange

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1040 · function

```
void UNavigationSystemV1::SetUpdateNavOctreeOnComponentChange(bool bNewUpdateOnComponentChange)
```

Выполняет присваивание bUpdateNavOctreeOnComponentChange из bNewUpdateOnComponentChange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1040–1043

```
1042 Записывает в bUpdateNavOctreeOnComponentChange значение bNewUpdateOnComponentChange
```

<a id="sym-1482803"></a>

## UNavigationSystemV1::DoInitialSetup

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1045 · function

```
void UNavigationSystemV1::DoInitialSetup()
```

AST · строки 1045–1073

```
1047 Если (bInitialSetupHasBeenPerformed)
1049   Завершает вызов без значения
1052 Вызывает UE_LOGF(LogNavigation, Verbose, "%s", __FUNCTION__)
1054 Вызывает UpdateAbstractNavData()
1055 Вызывает CreateCrowdManager()
1057 Вызывает RegisterToRepositoryDelegates()
1059 Ветка препроцессора — #if WITH_EDITOR
1060   Если (bWaitForAsyncLoadingBeforeBuildingNavigationAutomatically && GetIsAutoUpdateEnabled() && OperationMode == FNavigationSystemRunMode::EditorMode)
1062     Вызывает UE_LOGF(LogNavigation, Verbose, "%s    Adding ENavigationBuildLock::AsyncLoadLock.", __FUNCTION__)
1063     Вызывает AddNavigationBuildLock(ENavigationBuildLock::AsyncLoadLock)
1065     Записывает в OnAssetPostCompileEventHandle значение FAssetCompilingManager::Get().OnAssetPostCompileEvent().AddUObject(this, &UNavigationSystemV1::UpdateDelayedUnlockeRegistration)
1068     Вызывает UpdateDelayedUnlockeRegistration({})
1072 Записывает в bInitialSetupHasBeenPerformed значение true
```

<a id="sym-1482804"></a>

## UNavigationSystemV1::UpdateAbstractNavData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1075 · function

```
void UNavigationSystemV1::UpdateAbstractNavData()
```

AST · строки 1075–1105

```
1077 Если (IsValid(AbstractNavData))
1079   Завершает вызов без значения
1084 Объявляет — UWorld* NavWorld = GetWorld();
1085 Цикл — for (TActorIterator<AAbstractNavData> It(NavWorld); It; ++It)
1087   Объявляет — AAbstractNavData* Nav = (*It);
1088   Если (IsValid(Nav))
1090     Записывает в AbstractNavData значение Nav
1091     Выходит из ближайшего цикла или switch — break;
1095 Если (AbstractNavData == NULL)
1097   Объявляет — FNavDataConfig DummyConfig;
1098   Вызывает DummyConfig.SetNavDataClass(AAbstractNavData::StaticClass())
1099   Записывает в AbstractNavData значение CreateNavigationDataInstanceInLevel(DummyConfig, nullptr)
1100   Если (AbstractNavData)
1102     Вызывает AbstractNavData->SetFlags(RF_Transient)
```

<a id="sym-1482805"></a>

## UNavigationSystemV1::SetSupportedAgentsNavigationClass

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1107 · function

```
void UNavigationSystemV1::SetSupportedAgentsNavigationClass(int32 AgentIndex,TSubclassOf<ANavigationData> NavigationDataClass)
```

AST с фрагментами · строки 1107–1145

```
1109 Объявляет — const bool bCDOInEditor = #if WITH_EDITOR // the CDO will have 0 supported agents if none are defined which is fine in the editor (GIsEditor && HasAnyFlags(RF_ClassDefaultObject)) #else false #endif // WITH_EDITOR ;
1118 Вызывает check(SupportedAgents.IsValidIndex(AgentIndex) || bCDOInEditor)
1120 Если (SupportedAgents.IsValidIndex(AgentIndex))
1122   Вызывает SupportedAgents[AgentIndex].SetNavDataClass(NavigationDataClass)
1129   Вызывает SupportedAgents[AgentIndex].SetPreferredNavData(NavigationDataClass)
1132 Ветка препроцессора — #if WITH_EDITOR
1133   Если (GIsEditor)
1135     Если (HasAnyFlags(RF_ClassDefaultObject) == false)
1140       Объявляет — UNavigationSystemV1* NavigationSystemCDO = GetMutableDefault<UNavigationSystemV1>(GetClass());
1141       Вызывает NavigationSystemCDO->SetSupportedAgentsNavigationClass(AgentIndex, NavigationDataClass)
```

<a id="sym-1482806"></a>

## UNavigationSystemV1::PostInitProperties

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1147 · function

```
void UNavigationSystemV1::PostInitProperties()
```

AST · строки 1147–1195

```
1149 Вызывает Super::PostInitProperties()
1151 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
1155   Объявляет — TArray<UClass*> CurrentNavAreaClasses;
1156   Вызывает GetDerivedClasses(UNavArea::StaticClass(), CurrentNavAreaClasses)
1157   Перебор — for (UClass* NavAreaClass : CurrentNavAreaClasses)
1159     Вызывает RegisterNavAreaClass(NavAreaClass)
1162   Вызывает ApplySupportedAgentsFilter()
1163   Цикл — for (int32 AgentIndex = 0; AgentIndex < SupportedAgents.Num(); ++AgentIndex)
1165     Объявляет — FNavDataConfig& SupportedAgentConfig = SupportedAgents[AgentIndex];
1166     Вызывает SetSupportedAgentsNavigationClass(AgentIndex, SupportedAgentConfig.GetNavDataClass<ANavigationData>())
1169   Вызывает DefaultDirtyAreasController.SetDirtyAreaWarningSizeThreshold(DirtyAreaWarningSizeThreshold)
1171   Если (bInitialBuildingLocked)
1173     Обновляет InitialNavBuildingLockFlags операцией |= с ENavigationBuildLock::InitialLock
1176   Объявляет — uint8 UseLockFlags = InitialNavBuildingLockFlags;
1178   Вызывает AddNavigationBuildLock(UseLockFlags)
1180   Ветка препроцессора — #if WITH_EDITOR
1181     Если (GIsEditor && GEngine)
1184       Вызывает GEngine->OnActorMoved().AddUObject(this, &UNavigationSystemV1::OnActorMoved)
1186       Вызывает FEditorDelegates::OnMapOpened.AddUObject(this, &UNavigationSystemV1::OnMapOpened)
1190   Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddUObject(this, &UNavigationSystemV1::OnPostLoadMap)
1191   Вызывает UNavigationSystemV1::NavigationDirtyEvent.AddUObject(this, &UNavigationSystemV1::OnNavigationDirtied)
1193   Записывает в ReloadCompleteDelegateHandle значение FCoreUObjectDelegates::ReloadCompleteDelegate.AddUObject(this, &UNavigationSystemV1::OnReloadComplete)
```

<a id="sym-1482807"></a>

## UNavigationSystemV1::ConstructNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1197 · function

```
void UNavigationSystemV1::ConstructNavOctree()
```

AST · строки 1197–1212

```
1200 Объявляет — FVector NavOctreeCenter = FVector::ZeroVector;
1201 Объявляет — double NavOctreeRadius = 64000;
1203 Объявляет — const FBox Bounds = GetNavigableWorldBounds();
1204 Если (Bounds.IsValid)
1206   Записывает в NavOctreeCenter значение Bounds.GetCenter()
1207   Записывает в NavOctreeRadius значение Bounds.GetExtent().GetAbsMax()
1210 Объявляет — FNavigationDataHandler NavHandler(DefaultOctreeController, DefaultDirtyAreasController);
1211 Вызывает NavHandler.ConstructNavOctree(NavOctreeCenter, NavOctreeRadius, DataGatheringMode, GatheringNavModifiersWarningLimitTime)
```

<a id="sym-1482808"></a>

## UNavigationSystemV1::ConditionalPopulateNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1214 · function

```
bool UNavigationSystemV1::ConditionalPopulateNavOctree()
```

AST · строки 1214–1274

```
1217 Вызывает UE_LOGF(LogNavigationDirtyArea, VeryVerbose, "%s: Reseting Dirty Areas added during octree construction. DirtyAreas.Num = [%d].", __FUNCTION__, DefaultDirtyAreasController.DirtyAreas.Num())
1218 Объявляет — TGuardValue<TArray<FNavigationDirtyArea>> DirtyGuard(DefaultDirtyAreasController.DirtyAreas, TArray<FNavigationDirtyArea>());
1221 Записывает в bSupportRebuilding значение RequiresNavOctree()
1223 Если (bSupportRebuilding)
1225   Вызывает ConstructNavOctree()
1226   Если (DefaultOctreeController.IsValid())
1228     Объявляет — const bool bStoreNavGeometry = DoesAnyNavDataRequireGeometryStorage();
1229     Вызывает DefaultOctreeController.SetNavigableGeometryStoringMode(bStoreNavGeometry ? FNavigationOctree::StoreNavGeometry : FNavigationOctree::SkipNavGeometry)
1230     Если (bStoreNavGeometry)
1232       Ветка препроцессора — #if WITH_RECAST
1233         Записывает в DefaultOctreeController.NavOctree->GeometryExportDelegate значение FNavigationOctree::FGeometryExportDelegate::CreateStatic(&FRecastGeometryExport::ExportElementGeometry)
1238     Если (!DefaultOctreeController.IsNavigationOctreeLocked())
1240       Объявляет — UWorld* World = GetWorld();
1241       Вызывает check(World)
1244       Цикл — for (int32 LevelIndex = 0; LevelIndex < World->GetNumLevels(); ++LevelIndex)
1246         Объявляет — ULevel* Level = World->GetLevel(LevelIndex);
1247         Если (ensure(Level) && Level->bIsVisible)
1249           Вызывает AddLevelToOctree(*Level)
1253       Если (Repository != nullptr)
1256         Вызывает Repository->ForEachNavigationElement([this](const TSharedRef<const FNavigationElement>& Element) { RegisterNavigationElementWithNavOctree(Element, FNavigationOctreeController::OctreeUpdate_Default); })
1264 Иначе
1267   Вызывает DestroyNavOctree()
1271 Вызывает ProcessPendingOctreeUpdates()
1273 Возвращает bSupportRebuilding
```

<a id="sym-1482809"></a>

## UNavigationSystemV1::ConditionalPopulateNavOctree::__anon41b1c7ac2402

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1257 · function

```
UNavigationSystemV1::ConditionalPopulateNavOctree::__anon41b1c7ac2402(const TSharedRef<const FNavigationElement>& Element)
```

Лямбда AST · строки 1257–1259

```
1256 Захват лямбды — [this]
1258 Вызывает RegisterNavigationElementWithNavOctree(Element, FNavigationOctreeController::OctreeUpdate_Default)
```

<a id="sym-1482810"></a>

## UNavigationSystemV1::PostEditChangeChainProperty

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1277 · function

```
void UNavigationSystemV1::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 1277–1307

```
1279 Объявляет — static const FName NAME_NavDataClass = FNavDataConfig::GetNavigationDataClassPropertyName();
1280 Объявляет — static const FName NAME_SupportedAgents = GET_MEMBER_NAME_CHECKED(UNavigationSystemV1, SupportedAgents);
1281 Объявляет — static const FName NAME_AllowClientSideNavigation = GET_MEMBER_NAME_CHECKED(UNavigationSystemV1, bAllowClientSideNavigation);
1283 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
1285 Если (PropertyChangedEvent.Property)
1287   Объявляет — FName PropName = PropertyChangedEvent.Property->GetFName();
1288   Если (PropName == NAME_NavDataClass)
1290     Объявляет — int32 SupportedAgentIndex = PropertyChangedEvent.GetArrayIndex(NAME_SupportedAgents.ToString());
1291     Если (SupportedAgents.IsValidIndex(SupportedAgentIndex))
1294       Объявляет — TSubclassOf<ANavigationData> NavClass = SupportedAgents[SupportedAgentIndex].GetNavDataClass<ANavigationData>();
1295       Вызывает SetSupportedAgentsNavigationClass(SupportedAgentIndex, NavClass)
1296       Вызывает SaveConfig()
1299   Иначе
1299     Если (PropName == NAME_AllowClientSideNavigation && HasAnyFlags(RF_ClassDefaultObject))
1301       Цикл — for (FThreadSafeObjectIterator It(UNavigationSystemModuleConfig::StaticClass()); It; ++It)
1303         Вызывает ((UNavigationSystemModuleConfig*)*It)->UpdateWithNavSysCDO(*this)
```

<a id="sym-1482811"></a>

## UNavigationSystemV1::PostEditChangeProperty

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1309 · function

```
void UNavigationSystemV1::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1309–1338

```
1311 Объявляет — static const FName NAME_GenerateNavigationOnlyAroundNavigationInvokers = GET_MEMBER_NAME_CHECKED(UNavigationSystemV1, bGenerateNavigationOnlyAroundNavigationInvokers);
1313 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1315 Если (PropertyChangedEvent.Property)
1317   Объявляет — FName PropName = PropertyChangedEvent.Property->GetFName();
1318   Если (PropName == NAME_GenerateNavigationOnlyAroundNavigationInvokers)
1320     Вызывает OnGenerateNavigationOnlyAroundNavigationInvokersChanged()
1322   Иначе
1322     Если (PropName == GET_MEMBER_NAME_CHECKED(FNavDataConfig, AgentRadius))
1324       Объявляет — const bool bIsCDO = HasAnyFlags(RF_ClassDefaultObject);
1325       Если (!bIsCDO)
1327         Объявляет — const UWorld* World = GetWorld();
1328         Если (World && World->IsPartitionedWorld())
1330           Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NeedToRunPartitionResaveActorsBuilder", "In a world partitioned map, changing this property changes the partitioning of actors.\n" "For the change to take effect on partitioning, actors needs to be resaved.\n" "Run the WorldPartitionResaveActorsBuilder to update the whole map."))
```

<a id="sym-1482812"></a>

## UNavigationSystemV1::OnInitializeActors

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1341 · function

```
void UNavigationSystemV1::OnInitializeActors()
```

AST · строки 1341–1344

```
1342 Пустое тело функции.
```

<a id="sym-1482813"></a>

## UNavigationSystemV1::OnBeginTearingDown

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1346 · function

```
void UNavigationSystemV1::OnBeginTearingDown(UWorld * World)
```

AST · строки 1346–1353

```
1349 Если (World == GetWorld())
1351   Вызывает CleanUp(FNavigationSystem::ECleanupMode::CleanupWithWorld)
```

<a id="sym-1482814"></a>

## UNavigationSystemV1::OnWorldInitDone

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1355 · function

```
void UNavigationSystemV1::OnWorldInitDone(FNavigationSystemRunMode Mode)
```

AST · строки 1355–1546

```
1357 Вызывает UE_LOGF(LogNavigation, Verbose, "%s, Mode: %ls", __FUNCTION__, *UEnum::GetValueAsString(Mode))
1359 Вызывает UNavigationSystemBase::OnNavigationInitStartStaticDelegate().Broadcast(*this)
1361 Записывает в OperationMode значение Mode
1362 Вызывает DoInitialSetup()
1364 Объявляет — UWorld* World = GetWorld();
1365 Вызывает check(World)
1370 Если (!bWorldInitDone)
1372   Вызывает ProcessCustomLinkPendingRegistration()
1375 Если (IsThereAnywhereToBuildNavigation() == false)
1378   Цикл — for (TActorIterator<ANavigationData> It(World); It; ++It)
1380     Объявляет — ANavigationData* Nav = (*It);
1381     Если (IsValid(Nav) && Nav != GetAbstractNavData())
1383       Вызывает UnregisterNavData(Nav)
1384       Вызывает Nav->CleanUpAndMarkPendingKill()
1385       Записывает в bNavDataRemovedDueToMissingNavBounds значение true
1389   Если (FNavigationSystem::IsEditorRunMode(OperationMode))
1391     Вызывает RemoveNavigationBuildLock(InitialNavBuildingLockFlags, ELockRemovalRebuildAction::NoRebuild)
1394 Иначе
1398   Вызывает PendingNavBoundsUpdates.Empty()
1401   Вызывает GatherNavigationBounds()
1406   Вызывает RegisterNavigationDataInstances()
1408   Если (bAutoCreateNavigationData == true)
1410     Вызывает SpawnMissingNavigationData()
1412     Вызывает ProcessRegistrationCandidates()
1414   Иначе
1416     Объявляет — const bool bIsBuildLocked = IsNavigationBuildingLocked();
1417     Объявляет — const bool bCanRebuild = !bIsBuildLocked && GetIsAutoUpdateEnabled();
1419     Если (GetDefaultNavDataInstance(FNavigationSystem::DontCreate) != nullptr)
1422       Цикл — for (TActorIterator<ANavigationData> It(World); It; ++It)
1424         Объявляет — ANavigationData* NavData = (*It);
1425         Если (NavData != nullptr)
1427           Объявляет — const ERegistrationResult Result = RegisterNavData(NavData);
1428           Вызывает LogNavDataRegistrationResult(Result, NavData)
1430           Если (Result == RegistrationSuccessful)
1434             Если (bCanRebuild && IsAllowedToRebuild())
1436               Вызывает NavData->RebuildAll()
1439           Иначе
1439             Если (Result != RegistrationFailed_DataPendingKill && Result != RegistrationFailed_AgentNotValid )
1443               Вызывает NavData->CleanUpAndMarkPendingKill()
1450   Если (FNavigationSystem::IsEditorRunMode(OperationMode))
1453     Вызывает RemoveNavigationBuildLock(InitialNavBuildingLockFlags, ELockRemovalRebuildAction::NoRebuild)
1457   Вызывает ConditionalPopulateNavOctree()
1461   Объявляет — const auto& Levels = World->GetLevels();
1462   Перебор — for (ULevel* Level : Levels)
1464     Если (!Level->IsPersistentLevel() && Level->bIsVisible)
1466       Перебор — for (ANavigationData* NavData : NavDataSet)
1468         Если (NavData)
1470           Вызывает NavData->OnStreamingLevelAdded(Level, World)
1479 Если (GetWorld()->IsGameWorld())
1481   Объявляет — const bool bRequiresInitialRebuild = NavDataSet.ContainsByPredicate( [](const ANavigationData* NavData) { return NavData && NavData->RequiresInitialRebuild(); });
1483   Если (bRequiresInitialRebuild)
1485     Объявляет — const bool bIsLoadTime = true;
1486     Вызывает RebuildAll(bIsLoadTime)
1491 Ветка препроцессора — #if WITH_EDITOR
1492   Если (FNavigationSystem::IsEditorRunMode(Mode))
1495     Записывает в bNavigationAutoUpdateEnabled значение !bNavigationAutoUpdateEnabled
1496     Вызывает SetNavigationAutoUpdateEnabled(!bNavigationAutoUpdateEnabled, this)
1499     Если (bGenerateNavigationOnlyAroundNavigationInvokers)
1501       Цикл — for (TObjectIterator<UNavigationInvokerComponent> It; It; ++It)
1503         Если (World == It->GetWorld())
1505           Вызывает It->RegisterWithNavigationSystem(*this)
1511     Если (GetIsAutoUpdateEnabled())
1513       Объявляет — const bool bIsLoadTime = true;
1514       Вызывает RebuildAll(bIsLoadTime)
1519 Если (!DefaultDirtyAreasController.bCanAccumulateDirtyAreas)
1521   Вызывает DefaultDirtyAreasController.DirtyAreas.Empty()
1526 Вызывает DefaultDirtyAreasController.SetCanReportOversizedDirtyArea(Mode == FNavigationSystemRunMode::GameMode && !IsActiveTilesGenerationEnabled())
1528 Перебор — for (const ANavigationData* NavData : NavDataSet)
1530   Если (NavData)
1532     Ветка препроцессора — #if WITH_RECAST
1533       Объявляет — const ARecastNavMesh* RecastNavMesh = Cast<ARecastNavMesh>(NavData);
1534       Если (RecastNavMesh && RecastNavMesh->bIsWorldPartitioned && NavData->GetRuntimeGenerationMode() > ERuntimeGenerationType::Static)
1536         Вызывает DefaultDirtyAreasController.SetUseWorldPartitionedDynamicMode(true)
1537         Выходит из ближайшего цикла или switch — break;
1543 Записывает в bWorldInitDone значение true
1544 Вызывает OnNavigationInitDone.Broadcast()
1545 Вызывает UNavigationSystemBase::OnNavigationInitDoneStaticDelegate().Broadcast(*this)
```

<a id="sym-1482815"></a>

## UNavigationSystemV1::OnWorldInitDone::__anon41b1c7ac2502

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1482 · function

```
UNavigationSystemV1::OnWorldInitDone::__anon41b1c7ac2502(const ANavigationData* NavData)
```

Лямбда AST · строки 1482–1482

```
1482 Захват лямбды — []
1482 Возвращает NavData && NavData->RequiresInitialRebuild()
```

<a id="sym-1482816"></a>

## UNavigationSystemV1::RegisterNavigationDataInstances

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1548 · function

```
void UNavigationSystemV1::RegisterNavigationDataInstances()
```

AST · строки 1548–1568

```
1550 Объявляет — UWorld* World = GetWorld();
1552 Вызывает UE_LOGF(LogNavigation, Verbose, "%s World: %ls", __FUNCTION__, *GetNameSafe(World))
1554 Объявляет — bool bProcessRegistration = false;
1555 Цикл — for (TActorIterator<ANavigationData> It(World); It; ++It)
1557   Объявляет — ANavigationData* Nav = (*It);
1558   Если (IsValid(Nav) && Nav->IsRegistered() == false)
1560     Вызывает RequestRegistrationDeferred(*Nav)
1561     Записывает в bProcessRegistration значение true
1564 Если (bProcessRegistration == true)
1566   Вызывает ProcessRegistrationCandidates()
```

<a id="sym-1482817"></a>

## UNavigationSystemV1::CreateCrowdManager

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1570 · function

```
void UNavigationSystemV1::CreateCrowdManager()
```

AST · строки 1570–1580

```
1572 Объявляет — UClass* CrowdManagerClassInstance = CrowdManagerClass.Get();
1573 Если (CrowdManagerClassInstance)
1575   Объявляет — UCrowdManagerBase* ManagerInstance = NewObject<UCrowdManagerBase>(this, CrowdManagerClassInstance);
1577   Вызывает check(ManagerInstance)
1578   Вызывает SetCrowdManager(ManagerInstance)
```

<a id="sym-1482818"></a>

## UNavigationSystemV1::SetCrowdManager

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1582 · function

```
void UNavigationSystemV1::SetCrowdManager(UCrowdManagerBase * NewCrowdManager)
```

AST · строки 1582–1598

```
1584 Если (NewCrowdManager == CrowdManager.Get())
1586   Завершает вызов без значения
1589 Если (CrowdManager.IsValid())
1591   Вызывает CrowdManager->RemoveFromRoot()
1593 Записывает в CrowdManager значение NewCrowdManager
1594 Если (NewCrowdManager != nullptr)
1596   Вызывает CrowdManager->AddToRoot()
```

<a id="sym-1482819"></a>

## UNavigationSystemV1::CalcTimeSlicedUpdateData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1600 · function

```
void UNavigationSystemV1::CalcTimeSlicedUpdateData(TArray<double> & OutCurrentTimeSlicedBuildTaskDurations,TArray<bool> & OutIsTimeSlicingArray,bool & bOutAnyNonTimeSlicedGenerators,TArray<int32,TInlineAllocator<8>> & OutNumTimeSlicedRemainingBuildTasksArray)
```

AST · строки 1600–1631

```
1602 Вызывает OutNumTimeSlicedRemainingBuildTasksArray.SetNumZeroed(NavDataSet.Num())
1603 Вызывает OutIsTimeSlicingArray.SetNumZeroed(NavDataSet.Num())
1604 Записывает в bOutAnyNonTimeSlicedGenerators значение false
1605 Вызывает OutCurrentTimeSlicedBuildTaskDurations.Reset(NavDataSet.Num())
1607 Цикл — for (int32 NavDataIdx = 0; NavDataIdx < NavDataSet.Num(); ++NavDataIdx)
1609   Объявляет — const ANavigationData* NavData = NavDataSet[NavDataIdx];
1610   Объявляет — const FNavDataGenerator* Generator = NavData ? NavData->GetGenerator() : nullptr;
1611   Если (Generator)
1613     Объявляет — double TimeSlicedBuildTaskDuration = 0.;
1614     Объявляет — int32 NumRemainingBuildTasksTemp = 0;
1616     Если (Generator->GetTimeSliceData(NumRemainingBuildTasksTemp, TimeSlicedBuildTaskDuration))
1618       Записывает в OutIsTimeSlicingArray[NavDataIdx] значение true
1619       Обновляет OutNumTimeSlicedRemainingBuildTasksArray[NavDataIdx] операцией += с NumRemainingBuildTasksTemp
1620       Если (TimeSlicedBuildTaskDuration > 0.)
1622         Вызывает OutCurrentTimeSlicedBuildTaskDurations.Push(TimeSlicedBuildTaskDuration)
1625     Иначе
1627       Записывает в bOutAnyNonTimeSlicedGenerators значение true
```

<a id="sym-1482820"></a>

## UNavigationSystemV1::Tick

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1633 · function

```
void UNavigationSystemV1::Tick(float DeltaSeconds)
```

AST с фрагментами · строки 1633–1836

```
1635 Вызывает SET_DWORD_STAT(STAT_Navigation_ObservedPathsCount, 0)
1637 Объявляет — UWorld* World = GetWorld();
1639 Если (World == nullptr || (bTickWhilePaused == false && World->IsPaused()) #if WITH_EDITOR || (bIsPIEActive && !World->IsGameWorld()) #endif // WITH_EDITOR )
1646   Завершает вызов без значения
1649 Если (PendingNavBoundsUpdates.Num() > 0)
1651   Вызывает PerformNavigationBoundsUpdate(PendingNavBoundsUpdates)
1652   Вызывает PendingNavBoundsUpdates.Reset()
1655 Если (NavDataRegistrationQueue.Num() > 0)
1657   Вызывает CSV_SCOPED_TIMING_STAT(NavigationBuildDetailed, Navigation_ProcessRegistrationCandidates)
1658   Вызывает ProcessRegistrationCandidates()
1661 Если (DefaultOctreeController.PendingUpdates.Num() > 0)
1663   Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_AddingActorsToNavOctree)
1664   Вызывает CSV_SCOPED_TIMING_STAT(NavigationBuildDetailed, Navigation_ProcessPendingOctreeUpdates)
1666   Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_BuildTime)
1667   Вложенное определение — STAT(double ThisTime = 0);
1673   Вызывает INC_FLOAT_STAT_BY(STAT_Navigation_CumulativeBuildTime,(float)ThisTime*1000)
1676 Если (IsNavigationBuildingLocked() == false)
1678   Если (bGenerateNavigationOnlyAroundNavigationInvokers)
1680     Вызывает CSV_SCOPED_TIMING_STAT(NavigationBuildDetailed, Navigation_UpdateInvokers)
1681     Вызывает UpdateInvokers()
1685   Вызывает CSV_SCOPED_TIMING_STAT(NavigationBuildDetailed, Navigation_RebuildDirtyAreas)
1686   Вызывает RebuildDirtyAreas(DeltaSeconds)
1690   Если (bAsyncBuildPaused == false)
1692     Вызывает CSV_SCOPED_TIMING_STAT(NavigationBuildDetailed, Navigation_TickAsyncBuild)
1693     Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_TickAsyncBuild)
1695     Объявляет — bool bDoStandardTickAsync = true;
1697     Если (NavRegenTimeSliceManager.DoTimeSlicedUpdate())
1699       Объявляет — TArray<int32, TInlineAllocator<8>> NumTimeSlicedRemainingBuildTasksArray;
1700       Вызывает NumTimeSlicedRemainingBuildTasksArray.SetNumZeroed(NavDataSet.Num())
1702       Объявляет — TArray<double> CurrentTimeSlicedBuildTaskDurations;
1703       Объявляет — TArray<bool> IsTimeSlicingArray;
1704       Объявляет — bool bAnyNonTimeSlicedGenerators = false;
1706       Вызывает NavRegenTimeSliceManager.CalcAverageDeltaTime(GFrameCounter)
1708       Вызывает CalcTimeSlicedUpdateData(CurrentTimeSlicedBuildTaskDurations, IsTimeSlicingArray, bAnyNonTimeSlicedGenerators, NumTimeSlicedRemainingBuildTasksArray)
1710       Объявляет — int32 NumTimeSlicedRemainingBuildTasks = 0;
1711       Перебор — for (const int32 NumTasks : NumTimeSlicedRemainingBuildTasksArray)
1713         Обновляет NumTimeSlicedRemainingBuildTasks операцией += с NumTasks
1716       Ветка препроцессора — #if !UE_BUILD_SHIPPING
1717         Вызывает NavRegenTimeSliceManager.LogTileStatistics(NavDataSet)
1720       Если (NumTimeSlicedRemainingBuildTasks > 0)
1722         Вызывает NavRegenTimeSliceManager.CalcTimeSliceDuration(NavDataSet, NumTimeSlicedRemainingBuildTasks, CurrentTimeSlicedBuildTaskDurations)
1727         Объявляет — bool bNavDataIdxSet = false;
1728         Объявляет — int32 NavDataIdxTemp = NavRegenTimeSliceManager.GetNavDataIdx();
1729         Объявляет — constexpr double RemainingFractionConsideredWholeTick = 0.8;
1730         Объявляет — const int32 FirstNavDataIdx = NavDataIdxTemp = NavDataIdxTemp % NavDataSet.Num();
1732         Цикл — for (int32 NavDataIter = 0; NavDataIter < NavDataSet.Num(); ++NavDataIter)
1734           Если (ANavigationData* NavData = NavDataSet[NavDataIdxTemp])
1736             Если (IsTimeSlicingArray[NavDataIdxTemp])
1738               Если (NavRegenTimeSliceManager.GetTimeSlicer().IsTimeSliceFinishedCached())
1741                 Если (!bNavDataIdxSet)
1743                   Вызывает NavRegenTimeSliceManager.SetNavDataIdx(NavDataIdxTemp)
1744                   Записывает в bNavDataIdxSet значение true
1748                 Если (!bAnyNonTimeSlicedGenerators)
1750                   Выходит из ближайшего цикла или switch — break;
1752                 Переходит к следующей итерации — continue;
1754               Иначе
1754                 Если (NavRegenTimeSliceManager.GetTimeSlicer().GetRemainingDurationFraction() < RemainingFractionConsideredWholeTick)
1759                   Вызывает NavRegenTimeSliceManager.SetNavDataIdx(NavDataIdxTemp)
1760                   Записывает в bNavDataIdxSet значение true
1763             Вызывает NavData->TickAsyncBuild(DeltaSeconds)
1766           Операция — ++NavDataIdxTemp
1767           Обновляет NavDataIdxTemp операцией %= с NavDataSet.Num()
1772         Если (!NavRegenTimeSliceManager.GetTimeSlicer().IsTimeSliceFinishedCached() || !bNavDataIdxSet)
1774           Вызывает NavRegenTimeSliceManager.SetNavDataIdx(FirstNavDataIdx)
1775           Записывает в bNavDataIdxSet значение true
1778         Записывает в bDoStandardTickAsync значение false
1783     Если (bDoStandardTickAsync)
1785       Перебор — for (ANavigationData* NavData : NavDataSet)
1787         Если (NavData)
1789           Вызывает NavData->TickAsyncBuild(DeltaSeconds)
1796 Ветка препроцессора — #if !UE_BUILD_SHIPPING && CSV_PROFILER_STATS
1797   Перебор — for (const TObjectPtr<ANavigationData>& NavigationData : NavDataSet)
1799     Если (NavigationData)
1801       Если (const FNavDataGenerator* Generator = NavigationData->GetGenerator())
1803         Объявляет — const int32 BuildTaskNum = Generator->GetNumRemaningBuildTasks();
1804         Объявляет — const FString StatName = FString::Printf(TEXT("NumRemainingTasks_%s"), *GetNameSafe(NavigationData));
1805         Вызывает FCsvProfiler::RecordCustomStat(*StatName, CSV_CATEGORY_INDEX(NavTasks), BuildTaskNum, ECsvCustomStatOp::Set)
1810   Вызывает CSV_CUSTOM_STAT(NavigationSystem, NumRunningTasks, GetNumRunningBuildTasks(), ECsvCustomStatOp::Set)
1817 Объявляет — TArray<FAsyncPathFindingQuery> AsyncPathFindingCompletedQueriesToDispatch;
1818 Вызывает Swap(AsyncPathFindingCompletedQueriesToDispatch, AsyncPathFindingCompletedQueries)
1821 Если (AsyncPathFindingQueries.Num() > 0)
1823   Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_TickAsyncPathfinding)
1824   Вызывает TriggerAsyncQueries(AsyncPathFindingQueries)
1825   Вызывает AsyncPathFindingQueries.Reset()
1829 Вызывает DispatchAsyncQueriesResults(AsyncPathFindingCompletedQueriesToDispatch)
1831 Если (CrowdManager.IsValid())
1833   Вызывает CSV_SCOPED_TIMING_STAT(NavigationBuildDetailed, Navigation_CrowdManager)
1834   Вызывает CrowdManager->Tick(DeltaSeconds)
```

<a id="sym-1482821"></a>

## UNavigationSystemV1::AddReferencedObjects

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1838 · function

```
void UNavigationSystemV1::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1838–1850

```
1840 Вызывает Super::AddReferencedObjects(InThis, Collector)
1842 Объявляет — UNavigationSystemV1* This = CastChecked<UNavigationSystemV1>(InThis);
1843 Вызывает Collector.AddReferencedObject(This->CrowdManager, InThis)
1846 Если (!FNavigationSystem::IsEditorRunMode(This->OperationMode))
1848   Вызывает Collector.AddReferencedObjects(This->NavAreaClasses, InThis)
```

<a id="sym-1482822"></a>

## UNavigationSystemV1::SetNavigationAutoUpdateEnabled

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1853 · function

```
void UNavigationSystemV1::SetNavigationAutoUpdateEnabled(bool bNewEnable,UNavigationSystemBase * InNavigationSystemBase)
```

AST · строки 1853–1881

```
1855 Вызывает UE_LOGF(LogNavigation, Verbose, "%s bNewEnable: %i", __FUNCTION__, bNewEnable)
1857 Если (bNewEnable != bNavigationAutoUpdateEnabled)
1859   Записывает в bNavigationAutoUpdateEnabled значение bNewEnable
1861   Объявляет — UNavigationSystemV1* NavSystem = Cast<UNavigationSystemV1>(InNavigationSystemBase);
1862   Если (NavSystem)
1864     Объявляет — const bool bCurrentIsEnabled = NavSystem->GetIsAutoUpdateEnabled();
1865     Записывает в NavSystem->DefaultDirtyAreasController.bCanAccumulateDirtyAreas значение bCurrentIsEnabled || (!FNavigationSystem::IsEditorRunMode(NavSystem->OperationMode) && NavSystem->OperationMode != FNavigationSystemRunMode::InvalidMode)
1868     Если (bCurrentIsEnabled)
1870       Вызывает NavSystem->RemoveNavigationBuildLock(ENavigationBuildLock::NoUpdateInEditor)
1872     Иначе
1874       Ветка препроцессора — #if !UE_BUILD_SHIPPING
1875         Записывает в NavSystem->DefaultDirtyAreasController.bDirtyAreasReportedWhileAccumulationLocked значение false
1877       Вызывает NavSystem->AddNavigationBuildLock(ENavigationBuildLock::NoUpdateInEditor)
```

<a id="sym-1482823"></a>

## UNavigationSystemV1::FindPathSync

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1887 · function

```
FPathFindingResult UNavigationSystemV1::FindPathSync(const FNavAgentProperties & AgentProperties,FPathFindingQuery Query,EPathFindingMode::Type Mode)
```

AST · строки 1887–1911

```
1889 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_PathfindingSync)
1890 Вызывает CSV_SCOPED_TIMING_STAT(NavigationSystem, PathfindingSync)
1892 Если (Query.NavData.IsValid() == false)
1894   Записывает в Query.NavData значение GetNavDataForProps(AgentProperties, Query.StartLocation)
1897 Объявляет — FPathFindingResult Result(ENavigationQueryResult::Error);
1898 Если (Query.NavData.IsValid())
1900   Если (Mode == EPathFindingMode::Hierarchical)
1902     Записывает в Result значение Query.NavData->FindHierarchicalPath(AgentProperties, Query)
1904   Иначе
1906     Записывает в Result значение Query.NavData->FindPath(AgentProperties, Query)
1910 Возвращает Result
```

<a id="sym-1482824"></a>

## UNavigationSystemV1::FindPathSync

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1913 · function

```
FPathFindingResult UNavigationSystemV1::FindPathSync(FPathFindingQuery Query,EPathFindingMode::Type Mode)
```

AST · строки 1913–1937

```
1915 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_PathfindingSync)
1916 Вызывает CSV_SCOPED_TIMING_STAT(NavigationSystem, PathfindingSync)
1918 Если (Query.NavData.IsValid() == false)
1920   Записывает в Query.NavData значение GetDefaultNavDataInstance(FNavigationSystem::DontCreate)
1923 Объявляет — FPathFindingResult Result(ENavigationQueryResult::Error);
1924 Если (Query.NavData.IsValid())
1926   Если (Mode == EPathFindingMode::Regular)
1928     Записывает в Result значение Query.NavData->FindPath(Query.NavAgentProperties, Query)
1930   Иначе
1932     Записывает в Result значение Query.NavData->FindHierarchicalPath(Query.NavAgentProperties, Query)
1936 Возвращает Result
```

<a id="sym-1482825"></a>

## UNavigationSystemV1::TestPathSync

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1939 · function

```
bool UNavigationSystemV1::TestPathSync(FPathFindingQuery Query,EPathFindingMode::Type Mode,int32 * NumVisitedNodes) const
```

AST · строки 1939–1963

```
1941 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_PathfindingSync)
1942 Вызывает CSV_SCOPED_TIMING_STAT(NavigationSystem, PathfindingSync)
1944 Если (Query.NavData.IsValid() == false)
1946   Записывает в Query.NavData значение GetDefaultNavDataInstance()
1949 Объявляет — bool bExists = false;
1950 Если (Query.NavData.IsValid())
1952   Если (Mode == EPathFindingMode::Hierarchical)
1954     Записывает в bExists значение Query.NavData->TestHierarchicalPath(Query.NavAgentProperties, Query, NumVisitedNodes)
1956   Иначе
1958     Записывает в bExists значение Query.NavData->TestPath(Query.NavAgentProperties, Query, NumVisitedNodes)
1962 Возвращает bExists
```

<a id="sym-1482826"></a>

## UNavigationSystemV1::AddAsyncQuery

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1965 · function

```
void UNavigationSystemV1::AddAsyncQuery(const FAsyncPathFindingQuery & Query)
```

AST · строки 1965–1969

```
1967 Вызывает check(IsInGameThread())
1968 Вызывает AsyncPathFindingQueries.Add(Query)
```

<a id="sym-1482827"></a>

## UNavigationSystemV1::FindPathAsync

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1971 · function

```
uint32 UNavigationSystemV1::FindPathAsync(const FNavAgentProperties & AgentProperties,FPathFindingQuery Query,const FNavPathQueryDelegate & ResultDelegate,EPathFindingMode::Type Mode)
```

AST · строки 1971–1993

```
1973 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_RequestingAsyncPathfinding)
1975 Если (Query.NavData.IsValid() == false)
1977   Записывает в Query.NavData значение GetNavDataForProps(AgentProperties, Query.StartLocation)
1980 Если (Query.NavData.IsValid())
1982   Объявляет — FAsyncPathFindingQuery AsyncQuery(Query, ResultDelegate, Mode);
1984   Если (AsyncQuery.QueryID != INVALID_NAVQUERYID)
1986     Вызывает AddAsyncQuery(AsyncQuery)
1989   Возвращает AsyncQuery.QueryID
1992 Возвращает INVALID_NAVQUERYID
```

<a id="sym-1482828"></a>

## UNavigationSystemV1::AbortAsyncFindPathRequest

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 1995 · function

```
void UNavigationSystemV1::AbortAsyncFindPathRequest(uint32 AsynPathQueryID)
```

AST · строки 1995–2007

```
1997 Вызывает check(IsInGameThread())
1998 Объявляет — FAsyncPathFindingQuery* Query = AsyncPathFindingQueries.GetData();
1999 Цикл — for (int32 Index = 0; Index < AsyncPathFindingQueries.Num(); ++Index, ++Query)
2001   Если (Query->QueryID == AsynPathQueryID)
2003     Вызывает AsyncPathFindingQueries.RemoveAtSwap(Index)
2004     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1482829"></a>

## UNavigationSystemV1::TriggerAsyncQueries

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2018 · function

```
void UNavigationSystemV1::TriggerAsyncQueries(TArray<FAsyncPathFindingQuery> & PathFindingQueries)
```

AST · строки 2018–2027

```
2020 Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.NavigationSystem batched async queries"), STAT_FSimpleDelegateGraphTask_NavigationSystemBatchedAsyncQueries, STATGROUP_TaskGraphTasks)
2024 Записывает в AsyncPathFindingTask значение FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateUObject(this, &UNavigationSystemV1::PerformAsyncQueries, PathFindingQueries), GET_STATID(STAT_FSimpleDelegateGraphTask_NavigationSystemBatchedAsyncQueries), nullptr, CPrio_TriggerAsyncQueries.Get())
```

<a id="sym-1482830"></a>

## UNavigationSystemV1::PostponeAsyncQueries

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2029 · function

```
void UNavigationSystemV1::PostponeAsyncQueries()
```

AST · строки 2029–2037

```
2031 Если (AsyncPathFindingTask.GetReference() && !AsyncPathFindingTask->IsComplete())
2033   Записывает в bAbortAsyncQueriesRequested значение true
2034   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(AsyncPathFindingTask, ENamedThreads::GameThread)
2035   Записывает в bAbortAsyncQueriesRequested значение false
```

<a id="sym-1482831"></a>

## UNavigationSystemV1::DispatchAsyncQueriesResults

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2039 · function

```
void UNavigationSystemV1::DispatchAsyncQueriesResults(const TArray<FAsyncPathFindingQuery> & PathFindingQueries) const
```

AST · строки 2039–2051

```
2041 Если (PathFindingQueries.Num() > 0)
2043   Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_DispatchAsyncPathfindingResults)
2044   Вызывает CSV_SCOPED_TIMING_STAT(NavigationSystem, AsyncNavQueryFinished)
2046   Перебор — for (const FAsyncPathFindingQuery& Query : PathFindingQueries)
2048     Вызывает Query.OnDoneDelegate.ExecuteIfBound(Query.QueryID, Query.Result.Result, Query.Result.Path)
```

<a id="sym-1482832"></a>

## UNavigationSystemV1::PerformAsyncQueries

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2053 · function

```
void UNavigationSystemV1::PerformAsyncQueries(TArray<FAsyncPathFindingQuery> PathFindingQueries)
```

AST · строки 2053–2104

```
2055 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_PathfindingAsync)
2056 Вызывает CSV_SCOPED_TIMING_STAT(NavigationSystem, PathfindingAsync)
2058 Если (PathFindingQueries.Num() == 0)
2060   Завершает вызов без значения
2063 Объявляет — int32 NumProcessed = 0;
2064 Перебор — for (FAsyncPathFindingQuery& Query : PathFindingQueries)
2067   Если (const TStrongObjectPtr<const ANavigationData> NavData = Query.NavData.Pin())
2069     Если (Query.Mode == EPathFindingMode::Hierarchical)
2071       Записывает в Query.Result значение NavData->FindHierarchicalPath(Query.NavAgentProperties, Query)
2073     Иначе
2075       Записывает в Query.Result значение NavData->FindPath(Query.NavAgentProperties, Query)
2078   Иначе
2080     Записывает в Query.Result значение ENavigationQueryResult::Error
2082   Операция — ++NumProcessed
2085   Если (bAbortAsyncQueriesRequested)
2087     Выходит из ближайшего цикла или switch — break;
2091 Объявляет — const int32 NumQueries = PathFindingQueries.Num();
2092 Объявляет — const int32 NumPostponed = NumQueries - NumProcessed;
2095 Если (bAbortAsyncQueriesRequested)
2097   Вызывает AsyncPathFindingQueries.Append(PathFindingQueries.GetData() + NumProcessed, NumPostponed)
2101 Вызывает AsyncPathFindingCompletedQueries.Append(PathFindingQueries.GetData(), NumProcessed)
2103 Вызывает UE_LOGF(LogNavigation, Log, "Async pathfinding queries: %d completed, %d postponed to next frame", NumProcessed, NumPostponed)
```

<a id="sym-1482833"></a>

## UNavigationSystemV1::GetRandomPoint

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2106 · function

```
bool UNavigationSystemV1::GetRandomPoint(FNavLocation & ResultLocation,ANavigationData * NavData,FSharedConstNavQueryFilter QueryFilter)
```

AST · строки 2106–2122

```
2108 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_QueriesTimeSync)
2110 Если (NavData == nullptr)
2112   Записывает в NavData значение MainNavData
2115 Если (NavData != nullptr)
2117   Записывает в ResultLocation значение NavData->GetRandomPoint(QueryFilter)
2118   Возвращает true
2121 Возвращает false
```

<a id="sym-1482834"></a>

## UNavigationSystemV1::GetRandomReachablePointInRadius

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2124 · function

```
bool UNavigationSystemV1::GetRandomReachablePointInRadius(const FVector & Origin,float Radius,FNavLocation & ResultLocation,ANavigationData * NavData,FSharedConstNavQueryFilter QueryFilter) const
```

AST · строки 2124–2134

```
2126 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_QueriesTimeSync)
2128 Если (NavData == nullptr)
2130   Записывает в NavData значение MainNavData
2133 Возвращает NavData != nullptr && NavData->GetRandomReachablePointInRadius(Origin, Radius, ResultLocation, QueryFilter)
```

<a id="sym-1482835"></a>

## UNavigationSystemV1::GetRandomPointInNavigableRadius

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2136 · function

```
bool UNavigationSystemV1::GetRandomPointInNavigableRadius(const FVector & Origin,float Radius,FNavLocation & ResultLocation,ANavigationData * NavData,FSharedConstNavQueryFilter QueryFilter) const
```

AST · строки 2136–2146

```
2138 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_QueriesTimeSync)
2140 Если (NavData == nullptr)
2142   Записывает в NavData значение MainNavData
2145 Возвращает NavData != nullptr && NavData->GetRandomPointInNavigableRadius(Origin, Radius, ResultLocation, QueryFilter)
```

<a id="sym-1482836"></a>

## UNavigationSystemV1::GetPathCost

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2148 · function

```
ENavigationQueryResult::Type UNavigationSystemV1::GetPathCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathCost,const ANavigationData * NavData,FSharedConstNavQueryFilter QueryFilter) const
```

AST · строки 2148–2158

```
2150 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_QueriesTimeSync)
2152 Если (NavData == nullptr)
2154   Записывает в NavData значение GetDefaultNavDataInstance()
2157 Возвращает NavData != nullptr ? NavData->CalcPathCost(PathStart, PathEnd, OutPathCost, QueryFilter) : ENavigationQueryResult::Error
```

<a id="sym-1482837"></a>

## UNavigationSystemV1::GetPathLength

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2160 · function

```
ENavigationQueryResult::Type UNavigationSystemV1::GetPathLength(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathLength,const ANavigationData * NavData,FSharedConstNavQueryFilter QueryFilter) const
```

AST · строки 2160–2170

```
2162 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_QueriesTimeSync)
2164 Если (NavData == nullptr)
2166   Записывает в NavData значение GetDefaultNavDataInstance()
2169 Возвращает NavData != nullptr ? NavData->CalcPathLength(PathStart, PathEnd, OutPathLength, QueryFilter) : ENavigationQueryResult::Error
```

<a id="sym-1482838"></a>

## UNavigationSystemV1::GetPathLengthAndCost

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2172 · function

```
ENavigationQueryResult::Type UNavigationSystemV1::GetPathLengthAndCost(const FVector & PathStart,const FVector & PathEnd,FVector::FReal & OutPathLength,FVector::FReal & OutPathCost,const ANavigationData * NavData,FSharedConstNavQueryFilter QueryFilter) const
```

AST · строки 2172–2182

```
2174 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_QueriesTimeSync)
2176 Если (NavData == nullptr)
2178   Записывает в NavData значение GetDefaultNavDataInstance()
2181 Возвращает NavData != nullptr ? NavData->CalcPathLengthAndCost(PathStart, PathEnd, OutPathLength, OutPathCost, QueryFilter) : ENavigationQueryResult::Error
```

<a id="sym-1482839"></a>

## UNavigationSystemV1::ProjectPointToNavigation

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2184 · function

```
bool UNavigationSystemV1::ProjectPointToNavigation(const FVector & Point,FNavLocation & OutLocation,const FVector & Extent,const ANavigationData * NavData,FSharedConstNavQueryFilter QueryFilter) const
```

AST · строки 2184–2196

```
2186 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_QueriesTimeSync)
2188 Если (NavData == nullptr)
2190   Записывает в NavData значение GetDefaultNavDataInstance()
2193 Возвращает NavData != nullptr && NavData->ProjectPoint(Point, OutLocation , UE::Navigation::Private::IsValidExtent(Extent) ? Extent : NavData->GetConfig().DefaultQueryExtent , QueryFilter)
```

<a id="sym-1482840"></a>

## UNavigationSystemV1::FindPathToActorSynchronously

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2198 · function

```
UNavigationPath * UNavigationSystemV1::FindPathToActorSynchronously(UObject * WorldContextObject,const FVector & PathStart,AActor * GoalActor,float TetherDistance,AActor * PathfindingContext,TSubclassOf<UNavigationQueryFilter> FilterClass)
```

AST · строки 2198–2213

```
2200 Если (GoalActor == nullptr)
2202   Возвращает nullptr
2205 Объявляет — INavAgentInterface* NavAgent = Cast<INavAgentInterface>(GoalActor);
2206 Объявляет — UNavigationPath* GeneratedPath = FindPathToLocationSynchronously(WorldContextObject, PathStart, NavAgent ? NavAgent->GetNavAgentLocation() : GoalActor->GetActorLocation(), PathfindingContext, FilterClass);
2207 Если (GeneratedPath != nullptr && GeneratedPath->GetPath().IsValid() == true)
2209   Вызывает GeneratedPath->GetPath()->SetGoalActorObservation(*GoalActor, TetherDistance)
2212 Возвращает GeneratedPath
```

<a id="sym-1482841"></a>

## UNavigationSystemV1::FindPathToLocationSynchronously

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2215 · function

```
UNavigationPath * UNavigationSystemV1::FindPathToLocationSynchronously(UObject * WorldContextObject,const FVector & PathStart,const FVector & PathEnd,AActor * PathfindingContext,TSubclassOf<UNavigationQueryFilter> FilterClass)
```

AST · строки 2215–2271

```
2217 Объявляет — UWorld* World = nullptr;
2219 Если (WorldContextObject != nullptr)
2221   Записывает в World значение GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull)
2223 Если (World == nullptr && PathfindingContext != nullptr)
2225   Записывает в World значение GEngine->GetWorldFromContextObject(PathfindingContext, EGetWorldErrorMode::LogAndReturnNull)
2228 Объявляет — UNavigationPath* ResultPath = nullptr;
2230 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
2232 Если (NavSys != nullptr && NavSys->GetDefaultNavDataInstance() != nullptr)
2234   Записывает в ResultPath значение NewObject<UNavigationPath>(NavSys)
2235   Объявляет — bool bValidPathContext = false;
2236   Объявляет — const ANavigationData* NavigationData = nullptr;
2238   Если (PathfindingContext != nullptr)
2240     Объявляет — INavAgentInterface* NavAgent = Cast<INavAgentInterface>(PathfindingContext);
2242     Если (NavAgent != nullptr)
2244       Объявляет — const FNavAgentProperties& AgentProps = NavAgent->GetNavAgentPropertiesRef();
2245       Записывает в NavigationData значение NavSys->GetNavDataForProps(AgentProps, PathStart)
2246       Записывает в bValidPathContext значение true
2248     Иначе
2248       Если (Cast<ANavigationData>(PathfindingContext))
2250         Записывает в NavigationData значение (ANavigationData*)PathfindingContext
2251         Записывает в bValidPathContext значение true
2254   Если (bValidPathContext == false)
2257     Записывает в NavigationData значение NavSys->GetDefaultNavDataInstance()
2260   Вызывает check(NavigationData)
2262   Объявляет — const FPathFindingQuery Query(PathfindingContext, *NavigationData, PathStart, PathEnd, UNavigationQueryFilter::GetQueryFilter(*NavigationData, PathfindingContext, FilterClass));
2263   Объявляет — const FPathFindingResult Result = NavSys->FindPathSync(Query, EPathFindingMode::Regular);
2264   Если (Result.IsSuccessful())
2266     Вызывает ResultPath->SetPath(Result.Path)
2270 Возвращает ResultPath
```

<a id="sym-1482842"></a>

## UNavigationSystemV1::NavigationRaycast

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2273 · function

```
bool UNavigationSystemV1::NavigationRaycast(UObject * WorldContextObject,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,TSubclassOf<UNavigationQueryFilter> FilterClass,AController * Querier)
```

Возвращает результат NavigationRaycastWithAdditionalResults с аргументами WorldContextObject, RayStart, RayEnd, HitLocation, nullptr, FilterClass, Querier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2273–2276

```
2275 Возвращает NavigationRaycastWithAdditionalResults(WorldContextObject, RayStart, RayEnd, HitLocation, nullptr, FilterClass, Querier)
```

<a id="sym-1482843"></a>

## UNavigationSystemV1::NavigationRaycastWithAdditionalResults

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2278 · function

```
bool UNavigationSystemV1::NavigationRaycastWithAdditionalResults(UObject * WorldContextObject,const FVector & RayStart,const FVector & RayEnd,FVector & HitLocation,FNavigationRaycastAdditionalResults * AdditionalResults,TSubclassOf<UNavigationQueryFilter> FilterClass,AController * Querier)
```

AST · строки 2278–2323

```
2280 Объявляет — UWorld* World = nullptr;
2282 Если (WorldContextObject != nullptr)
2284   Записывает в World значение GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull)
2286 Если (World == nullptr && Querier != nullptr)
2288   Записывает в World значение GEngine->GetWorldFromContextObject(Querier, EGetWorldErrorMode::LogAndReturnNull)
2292 Объявляет — bool bRaycastBlocked = true;
2293 Записывает в HitLocation значение RayStart
2294 Если (AdditionalResults)
2296   Записывает в AdditionalResults->bIsRayEndInCorridor значение false
2299 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
2301 Если (NavSys)
2304   Объявляет — const ANavigationData* NavData = nullptr;
2305   Объявляет — INavAgentInterface* MyNavAgent = Cast<INavAgentInterface>(Querier);
2306   Если (MyNavAgent)
2308     Объявляет — const FNavAgentProperties& AgentProps = MyNavAgent->GetNavAgentPropertiesRef();
2309     Записывает в NavData значение NavSys->GetNavDataForProps(AgentProps, RayStart)
2311   Если (NavData == nullptr)
2313     Записывает в NavData значение NavSys->GetDefaultNavDataInstance()
2316   Если (NavData != nullptr)
2318     Записывает в bRaycastBlocked значение NavData->Raycast(RayStart, RayEnd, HitLocation, AdditionalResults, UNavigationQueryFilter::GetQueryFilter(*NavData, Querier, FilterClass))
2322 Возвращает bRaycastBlocked
```

<a id="sym-1482844"></a>

## UNavigationSystemV1::GetNavAgentPropertiesArray

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2325 · function

```
void UNavigationSystemV1::GetNavAgentPropertiesArray(TArray<FNavAgentProperties> & OutNavAgentProperties) const
```

Передаёт управление AgentToNavDataMap.GetKeys с аргументами OutNavAgentProperties. Сам вызов записан как отдельная инструкция.

AST · строки 2325–2328

```
2327 Вызывает AgentToNavDataMap.GetKeys(OutNavAgentProperties)
```

<a id="sym-1482845"></a>

## UNavigationSystemV1::GetNavDataForProps

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2330 · function

```
ANavigationData * UNavigationSystemV1::GetNavDataForProps(const FNavAgentProperties & AgentProperties,const FVector & AgentLocation,const FVector & Extent) const
```

AST · строки 2330–2333

```
2332 Возвращает const_cast<ANavigationData*>(GetNavDataForProps(AgentProperties))
```

<a id="sym-1482846"></a>

## UNavigationSystemV1::GetNavDataForProps

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2335 · function

```
ANavigationData * UNavigationSystemV1::GetNavDataForProps(const FNavAgentProperties & AgentProperties)
```

AST · строки 2335–2338

```
2337 Возвращает const_cast<ANavigationData*>(AsConst(*this).GetNavDataForProps(AgentProperties))
```

<a id="sym-1482847"></a>

## UNavigationSystemV1::GetNavDataForProps

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2341 · function

```
const ANavigationData * UNavigationSystemV1::GetNavDataForProps(const FNavAgentProperties & AgentProperties) const
```

AST · строки 2341–2420

```
2343 Если (SupportedAgents.Num() <= 1)
2345   Возвращает MainNavData
2349 Вызывает UE_CLOGF(!(AgentProperties.IsValid() || AgentProperties.PreferredNavData.IsValid()), LogNavigation, Warning, "Looking for NavData using invalid FNavAgentProperties.")
2351 Объявляет — const TWeakObjectPtr<ANavigationData>* NavDataForAgent = AgentToNavDataMap.Find(AgentProperties);
2352 Объявляет — const ANavigationData* NavDataInstance = NavDataForAgent ? NavDataForAgent->Get() : nullptr;
2354 Если (NavDataInstance == nullptr)
2356   Объявляет — TArray<FNavAgentProperties> AgentPropertiesList;
2357   Вызывает AgentToNavDataMap.GenerateKeyArray(AgentPropertiesList)
2359   Объявляет — FNavAgentProperties BestFitNavAgent;
2360   Объявляет — float BestExcessHeight = -FLT_MAX;
2361   Объявляет — float BestExcessRadius = -FLT_MAX;
2362   Объявляет — float ExcessRadius = -FLT_MAX;
2363   Объявляет — float ExcessHeight = -FLT_MAX;
2364   Объявляет — const float AgentHeight = bSkipAgentHeightCheckWhenPickingNavData ? 0.f : AgentProperties.AgentHeight;
2366   Цикл — for (TArray<FNavAgentProperties>::TConstIterator It(AgentPropertiesList); It; ++It)
2368     Объявляет — const FNavAgentProperties& NavIt = *It;
2369     Объявляет — const bool bNavClassMatch = NavIt.IsNavDataMatching(AgentProperties);
2370     Если (!bNavClassMatch)
2372       Переходит к следующей итерации — continue;
2378     Если (NavIt.bCanFly != AgentProperties.bCanFly)
2380       Переходит к следующей итерации — continue;
2383     Записывает в ExcessRadius значение NavIt.AgentRadius - AgentProperties.AgentRadius
2384     Записывает в ExcessHeight значение bSkipAgentHeightCheckWhenPickingNavData ? 0.f : (NavIt.AgentHeight - AgentHeight)
2386     Объявляет — const bool bExcessRadiusIsBetter = ((ExcessRadius == 0) && (BestExcessRadius != 0)) || ((ExcessRadius > 0) && (BestExcessRadius < 0)) || ((ExcessRadius > 0) && (BestExcessRadius > 0) && (ExcessRadius < BestExcessRadius)) || ((ExcessRadius < 0) && (BestExcessRadius < 0) && (ExcessRadius > BestExcessRadius));
2390     Объявляет — const bool bExcessHeightIsBetter = ((ExcessHeight == 0) && (BestExcessHeight != 0)) || ((ExcessHeight > 0) && (BestExcessHeight < 0)) || ((ExcessHeight > 0) && (BestExcessHeight > 0) && (ExcessHeight < BestExcessHeight)) || ((ExcessHeight < 0) && (BestExcessHeight < 0) && (ExcessHeight > BestExcessHeight));
2394     Объявляет — const bool bBestIsValid = (BestExcessRadius >= 0) && (BestExcessHeight >= 0);
2395     Объявляет — const bool bRadiusEquals = (ExcessRadius == BestExcessRadius);
2396     Объявляет — const bool bHeightEquals = (ExcessHeight == BestExcessHeight);
2398     Объявляет — bool bValuesAreBest = ((bExcessRadiusIsBetter || bRadiusEquals) && (bExcessHeightIsBetter || bHeightEquals));
2399     Если (!bValuesAreBest && !bBestIsValid)
2401       Записывает в bValuesAreBest значение bExcessRadiusIsBetter || (bRadiusEquals && bExcessHeightIsBetter)
2404     Если (bValuesAreBest)
2406       Записывает в BestFitNavAgent значение NavIt
2407       Записывает в BestExcessHeight значение ExcessHeight
2408       Записывает в BestExcessRadius значение ExcessRadius
2412   Если (BestFitNavAgent.IsValid())
2414     Записывает в NavDataForAgent значение AgentToNavDataMap.Find(BestFitNavAgent)
2415     Записывает в NavDataInstance значение NavDataForAgent ? NavDataForAgent->Get() : nullptr
2419 Возвращает NavDataInstance ? NavDataInstance : MainNavData
```

<a id="sym-1482848"></a>

## UNavigationSystemV1::GetNavDataForAgentName

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2422 · function

```
ANavigationData * UNavigationSystemV1::GetNavDataForAgentName(const FName AgentName) const
```

AST · строки 2422–2436

```
2424 Объявляет — ANavigationData* Result = nullptr;
2426 Перебор — for (ANavigationData* NavData : NavDataSet)
2428   Если (IsValid(NavData) && NavData->GetConfig().Name == AgentName)
2430     Записывает в Result значение NavData
2431     Выходит из ближайшего цикла или switch — break;
2435 Возвращает Result
```

<a id="sym-1482849"></a>

## UNavigationSystemV1::GetNavigableWorldBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2438 · function

```
FBox UNavigationSystemV1::GetNavigableWorldBounds() const
```

Возвращает результат GetWorldBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2438–2441

```
2440 Возвращает GetWorldBounds()
```

<a id="sym-1482850"></a>

## UNavigationSystemV1::SetBuildBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2443 · function

```
void UNavigationSystemV1::SetBuildBounds(const FBox & Bounds)
```

Выполняет присваивание BuildBounds из Bounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2443–2446

```
2445 Записывает в BuildBounds значение Bounds
```

<a id="sym-1482851"></a>

## UNavigationSystemV1::ContainsNavData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2448 · function

```
bool UNavigationSystemV1::ContainsNavData(const FBox & Bounds) const
```

AST · строки 2448–2458

```
2450 Перебор — for (const ANavigationData* NavData : NavDataSet)
2452   Если (NavData && Bounds.Intersect(NavData->GetBounds()))
2454     Возвращает true
2457 Возвращает false
```

<a id="sym-1482852"></a>

## UNavigationSystemV1::ComputeNavDataBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2460 · function

```
FBox UNavigationSystemV1::ComputeNavDataBounds() const
```

AST · строки 2460–2473

```
2462 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNavigationSystemV1::ComputeNavDataBounds)
2464 Объявляет — FBox Bounds(ForceInit);
2465 Перебор — for (const ANavigationData* NavData : NavDataSet)
2467   Если (NavData)
2469     Обновляет Bounds операцией += с NavData->GetBounds()
2472 Возвращает Bounds
```

<a id="sym-1482853"></a>

## UNavigationSystemV1::AddNavigationDataChunk

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2475 · function

```
void UNavigationSystemV1::AddNavigationDataChunk(ANavigationDataChunkActor & DataChunkActor)
```

AST · строки 2475–2484

```
2477 Перебор — for (ANavigationData* NavData : NavDataSet)
2479   Если (NavData)
2481     Вызывает NavData->OnStreamingNavDataAdded(DataChunkActor)
```

<a id="sym-1482854"></a>

## UNavigationSystemV1::RemoveNavigationDataChunk

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2486 · function

```
void UNavigationSystemV1::RemoveNavigationDataChunk(ANavigationDataChunkActor & DataChunkActor)
```

AST · строки 2486–2495

```
2488 Перебор — for (ANavigationData* NavData : NavDataSet)
2490   Если (NavData)
2492     Вызывает NavData->OnStreamingNavDataRemoved(DataChunkActor)
```

<a id="sym-1482855"></a>

## UNavigationSystemV1::FillNavigationDataChunkActor

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2497 · function

```
void UNavigationSystemV1::FillNavigationDataChunkActor(const FBox & QueryBounds,ANavigationDataChunkActor & DataChunkActor,FBox & OutTilesBounds)
```

AST · строки 2497–2506

```
2499 Перебор — for (const ANavigationData* NavData : NavDataSet)
2501   Если (NavData)
2503     Вызывает NavData->FillNavigationDataChunkActor(QueryBounds, DataChunkActor, OutTilesBounds)
```

<a id="sym-1482856"></a>

## UNavigationSystemV1::GetDefaultNavDataInstance

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2508 · function

```
ANavigationData * UNavigationSystemV1::GetDefaultNavDataInstance(FNavigationSystem::ECreateIfMissing CreateNewIfNoneFound)
```

AST · строки 2508–2546

```
2510 Вызывает checkSlow(IsInGameThread() == true)
2512 Если (!IsValid(MainNavData))
2514   Записывает в MainNavData значение nullptr
2517   Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); ++NavDataIndex)
2519     Объявляет — ANavigationData* NavData = NavDataSet[NavDataIndex];
2520     Если (IsValid(NavData) && NavData->CanBeMainNavData() && (DefaultAgentName == NAME_None || NavData->GetConfig().Name == DefaultAgentName))
2523       Записывает в MainNavData значение NavData
2524       Выходит из ближайшего цикла или switch — break;
2528   Ветка препроцессора — #if WITH_RECAST
2529     Если (/*GIsEditor && */(MainNavData == nullptr) && CreateNewIfNoneFound == FNavigationSystem::Create)
2532       Записывает в MainNavData значение GetWorld()->SpawnActor<ANavigationData>(ARecastNavMesh::StaticClass())
2538   Если (MainNavData != nullptr && !MainNavData->IsRegistered())
2540     Объявляет — const ERegistrationResult Result = RegisterNavData(MainNavData);
2541     Вызывает LogNavDataRegistrationResult(Result, MainNavData)
2545 Возвращает MainNavData
```

<a id="sym-1482857"></a>

## UNavigationSystemV1::CreateDefaultQueryFilterCopy

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2548 · function

```
FSharedNavQueryFilter UNavigationSystemV1::CreateDefaultQueryFilterCopy() const
```

AST · строки 2548–2551

```
2550 Возвращает MainNavData ? MainNavData->GetDefaultQueryFilter()->GetCopy() : nullptr
```

<a id="sym-1482858"></a>

## UNavigationSystemV1::IsNavigationBuilt

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2553 · function

```
bool UNavigationSystemV1::IsNavigationBuilt(const AWorldSettings * Settings) const
```

AST с фрагментами · строки 2553–2581

```
2555 Если (Settings == nullptr || Settings->IsNavigationSystemEnabled() == false || IsThereAnywhereToBuildNavigation() == false)
2557   Возвращает true
2560 Объявляет — bool bIsBuilt = true;
2562 Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); ++NavDataIndex)
2564   Объявляет — ANavigationData* NavData = NavDataSet[NavDataIndex];
2565   Если (NavData != nullptr && NavData->GetWorldSettings() == Settings)
2567     Объявляет — FNavDataGenerator* Generator = NavData->GetGenerator();
2568     Если ((NavData->GetRuntimeGenerationMode() != ERuntimeGenerationType::Static #if WITH_EDITOR || GEditor != nullptr #endif // WITH_EDITOR ) && (Generator == nullptr || Generator->IsBuildInProgressCheckDirty() == true))
2574       Записывает в bIsBuilt значение false
2575       Выходит из ближайшего цикла или switch — break;
2580 Возвращает bIsBuilt
```

<a id="sym-1482859"></a>

## UNavigationSystemV1::IsThereAnywhereToBuildNavigation

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2583 · function

```
bool UNavigationSystemV1::IsThereAnywhereToBuildNavigation() const
```

AST · строки 2583–2614

```
2586 Если (bWholeWorldNavigable == true)
2588   Возвращает true
2591 Перебор — for (const FNavigationBounds& Bounds : RegisteredNavBounds)
2593   Если (Bounds.AreaBox.IsValid)
2595     Возвращает true
2601 Объявляет — bool bCreateNavigation = false;
2603 Цикл — for (TActorIterator<ANavMeshBoundsVolume> It(GetWorld()); It; ++It)
2605   Объявляет — ANavMeshBoundsVolume const* const V = (*It);
2606   Если (IsValid(V))
2608     Записывает в bCreateNavigation значение true
2609     Выходит из ближайшего цикла или switch — break;
2613 Возвращает bCreateNavigation
```

<a id="sym-1482860"></a>

## UNavigationSystemV1::IsNavigationRelevant

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2616 · function

```
bool UNavigationSystemV1::IsNavigationRelevant(const AActor * TestActor) const
```

AST · строки 2616–2639

```
2618 Объявляет — const INavRelevantInterface* NavInterface = Cast<const INavRelevantInterface>(TestActor);
2619 Если (NavInterface && NavInterface->IsNavigationRelevant())
2621   Возвращает true
2624 Если (TestActor)
2626   Объявляет — TInlineComponentArray<UActorComponent*> Components;
2627   Вызывает TestActor->GetComponents(Components)
2628   Цикл — for (int32 Idx = 0; Idx < Components.Num(); Idx++)
2630     Записывает в NavInterface значение Cast<const INavRelevantInterface>(Components[Idx])
2631     Если (NavInterface && NavInterface->IsNavigationRelevant())
2633       Возвращает true
2638 Возвращает false
```

<a id="sym-1482861"></a>

## UNavigationSystemV1::GetWorldBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2641 · function

```
FBox UNavigationSystemV1::GetWorldBounds() const
```

AST · строки 2641–2673

```
2643 Вызывает checkSlow(IsInGameThread() == true)
2645 Записывает в NavigableWorldBounds значение FBox(ForceInit)
2647 Если (GetWorld() != nullptr)
2649   Если (bWholeWorldNavigable == false)
2651     Перебор — for (const FNavigationBounds& Bounds : RegisteredNavBounds)
2653       Обновляет NavigableWorldBounds операцией += с Bounds.AreaBox
2656   Иначе
2659     Цикл — for (FActorIterator It(GetWorld()); It; ++It)
2661       Если (IsNavigationRelevant(*It))
2663         Вызывает UE_LOGF(LogNavigation, VeryVerbose, "%s %ls is NavRelevant with bounds %ls (%ls).", __FUNCTION__, *It->GetName(), *(*It)->GetComponentsBoundingBox().ToCompactString(), *It->GetFullName())
2665         Обновляет NavigableWorldBounds операцией += с (*It)->GetComponentsBoundingBox()
2671 Вызывает UE_LOGF(LogNavigation, Log, "%s NavigableWorldBounds: %ls.", __FUNCTION__, *NavigableWorldBounds.ToCompactString())
2672 Возвращает NavigableWorldBounds
```

<a id="sym-1482862"></a>

## UNavigationSystemV1::GetLevelBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2675 · function

```
FBox UNavigationSystemV1::GetLevelBounds(ULevel * InLevel) const
```

AST · строки 2675–2693

```
2677 Объявляет — FBox NavigableLevelBounds(ForceInit);
2679 Если (InLevel)
2681   Объявляет — auto Actor = InLevel->Actors.CreateConstIterator();
2682   Объявляет — const int32 ActorCount = InLevel->Actors.Num();
2683   Цикл — for (int32 ActorIndex = 0; ActorIndex < ActorCount; ++ActorIndex, ++Actor)
2685     Если (IsNavigationRelevant(*Actor))
2687       Обновляет NavigableLevelBounds операцией += с (*Actor)->GetComponentsBoundingBox()
2692 Возвращает NavigableLevelBounds
```

<a id="sym-1482863"></a>

## UNavigationSystemV1::GetNavigationBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2695 · function

```
const TSet<FNavigationBounds> & UNavigationSystemV1::GetNavigationBounds() const
```

Границы Ctags · строки 2695–2698

```
2697 Возвращает RegisteredNavBounds
```

<a id="sym-1482864"></a>

## UNavigationSystemV1::ApplyWorldOffset

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2700 · function

```
void UNavigationSystemV1::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 2700–2744

```
2703 Перебор — for (FNavigationBounds& Bounds : RegisteredNavBounds)
2705   Записывает в Bounds.AreaBox значение Bounds.AreaBox.ShiftBy(InOffset)
2710 Если (GetRuntimeGenerationType() == ERuntimeGenerationType::Dynamic)
2713   Вызывает CancelBuild()
2715   Вызывает ConditionalPopulateNavOctree()
2716   Вызывает Build()
2718   Перебор — for (ANavigationData* NavData : NavDataSet)
2720     Если (NavData)
2722       Вызывает NavData->ConditionalConstructGenerator()
2723       Ветка препроцессора — #if WITH_RECAST
2724         Объявляет — ARecastNavMesh* RecastNavMesh = Cast<ARecastNavMesh>(NavData);
2725         Если (RecastNavMesh)
2727           Вызывает RecastNavMesh->RequestDrawingUpdate()
2733 Иначе
2736   Перебор — for (ANavigationData* NavData : NavDataSet)
2738     Если (NavData)
2740       Вызывает NavData->ApplyWorldOffset(InOffset, bWorldShift)
```

<a id="sym-1482865"></a>

## UNavigationSystemV1::RequestRegistrationDeferred

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2749 · function

```
void UNavigationSystemV1::RequestRegistrationDeferred(ANavigationData & NavData)
```

AST · строки 2749–2762

```
2751 Объявляет — FScopeLock RegistrationLock(&NavDataRegistrationSection);
2753 Если (NavDataRegistrationQueue.Num() < REGISTRATION_QUEUE_SIZE)
2755   Вызывает UE_LOGF(LogNavigation, Verbose, "%s Adding to registration queue: %ls.", __FUNCTION__, *GetFullNameSafe(&NavData))
2756   Вызывает NavDataRegistrationQueue.AddUnique(&NavData)
2758 Иначе
2760   Вызывает UE_LOGF(LogNavigation, Warning, "%s Navigation System: registration queue full! System: %ls NavData: %ls.", __FUNCTION__, *GetPathNameSafe(this), *GetPathNameSafe(&NavData))
```

<a id="sym-1482866"></a>

## UNavigationSystemV1::ProcessRegistrationCandidates

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2764 · function

```
void UNavigationSystemV1::ProcessRegistrationCandidates()
```

AST с фрагментами · строки 2764–2825

```
2766 Объявляет — FScopeLock RegistrationLock(&NavDataRegistrationSection);
2768 Если (NavDataRegistrationQueue.Num() == 0)
2770   Завершает вызов без значения
2773 Объявляет — const int CandidatesCount = NavDataRegistrationQueue.Num();
2774 Объявляет — int32 NumNavDataProcessed = 0;
2775 Цикл — for (int32 CandidateIndex = CandidatesCount - 1; CandidateIndex >= 0; --CandidateIndex)
2777   Объявляет — ANavigationData* NavDataPtr = NavDataRegistrationQueue[CandidateIndex];
2778   Объявляет — ULevel* OwningLevel = NavDataPtr != nullptr ? NavDataPtr->GetLevel() : nullptr;
2779   Если (OwningLevel && OwningLevel->bIsVisible)
2781     Объявляет — const ERegistrationResult Result = RegisterNavData(NavDataPtr);
2782     Вызывает LogNavDataRegistrationResult(Result, NavDataPtr)
2784     Если (Result != RegistrationSuccessful && Result != RegistrationFailed_DataPendingKill)
2786       Вызывает UE_LOGF(LogNavigation, Warning, "%s %ls will be removed. This warning will disapear once the map is saved.", __FUNCTION__, *GetNameSafe(NavDataPtr))
2789       Ветка препроцессора — #if WITH_EDITOR
2790         Если (GEditor)
2792           Вызывает NavigationDataToRemove.Add(NavDataPtr)
2794         Фрагмент с неоднозначным синтаксисом — else
2797       Вызывает NavDataPtr->Destroy()
2800       Если (NavDataPtr == MainNavData)
2802         Записывает в MainNavData значение nullptr
2806     Операция — NumNavDataProcessed++
2807     Вызывает NavDataRegistrationQueue.RemoveAtSwap(CandidateIndex)
2809   Иначе
2811     Вызывает UE_LOGF(LogNavigation, Verbose, "%s   Skipped %ls because owning level not visible.", __FUNCTION__, *GetFullNameSafe(NavDataPtr))
2815 Если (NumNavDataProcessed)
2817   Записывает в MainNavData значение GetDefaultNavDataInstance(FNavigationSystem::DontCreate)
2820   Если (DefaultOctreeController.IsValid() == false && RequiresNavOctree() == true)
2822     Вызывает ConditionalPopulateNavOctree()
```

<a id="sym-1482867"></a>

## UNavigationSystemV1::ProcessCustomLinkPendingRegistration

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2827 · function

```
void UNavigationSystemV1::ProcessCustomLinkPendingRegistration()
```

AST · строки 2827–2841

```
2829 Если (Repository == nullptr)
2831   Завершает вызов без значения
2834 Перебор — for (TWeakInterfacePtr<INavLinkCustomInterface> It : Repository->GetCustomLinks())
2836   Если (INavLinkCustomInterface* Interface = It.Get())
2838     Вызывает RegisterCustomLink(*Interface)
```

<a id="sym-1482868"></a>

## UNavigationSystemV1::RegisterNavData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2843 · function

```
UNavigationSystemV1::ERegistrationResult UNavigationSystemV1::RegisterNavData(ANavigationData * NavData)
```

AST · строки 2843–2969

```
2845 Вызывает UE_LOGF(LogNavigation, Verbose, "%s %ls", __FUNCTION__, *GetFullNameSafe(NavData))
2847 Если (NavData == nullptr)
2849   Возвращает RegistrationError
2852 Если (!IsValid(NavData))
2854   Возвращает RegistrationFailed_DataPendingKill
2857 Если (NavData->IsRegistered() == true)
2859   Возвращает RegistrationSuccessful
2862 Объявляет — FScopeLock Lock(&NavDataRegistration);
2864 Объявляет — UNavigationSystemV1::ERegistrationResult Result = RegistrationError;
2868 Объявляет — FNavDataConfig NavConfig = NavData->GetConfig();
2871 Если (NavConfig.IsValid() == false && SupportedAgents.Num() == 1)
2874   Записывает в NavConfig значение SupportedAgents[0]
2875   Вызывает NavData->SetConfig(SupportedAgents[0])
2876   Вызывает NavData->SetSupportsDefaultAgent(true)
2877   Вызывает NavData->ProcessNavAreas(ObjectPtrDecay(NavAreaClasses), 0)
2880 Если (NavConfig.IsValid() == true)
2882   Если (NavData->IsA(AAbstractNavData::StaticClass()))
2884     Если (AbstractNavData == nullptr || AbstractNavData == NavData)
2890       Вызывает NavData->OnRegistered()
2892       Записывает в Result значение RegistrationSuccessful
2894     Иначе
2897       Записывает в Result значение RegistrationFailed_AgentAlreadySupported
2900   Иначе
2903     Объявляет — TWeakObjectPtr<ANavigationData>* NavDataForAgent = AgentToNavDataMap.Find(NavConfig);
2904     Объявляет — ANavigationData* NavDataInstanceForAgent = NavDataForAgent ? NavDataForAgent->Get() : nullptr;
2906     Если (NavDataInstanceForAgent == nullptr)
2909       Объявляет — bool bAgentSupported = false;
2911       Цикл — for (int32 AgentIndex = 0; AgentIndex < SupportedAgents.Num(); ++AgentIndex)
2913         Если (NavData->GetClass() == SupportedAgents[AgentIndex].GetNavDataClass<ANavigationData>() && SupportedAgents[AgentIndex].IsEquivalent(NavConfig) == true)
2918           Записывает в bAgentSupported значение true
2920           Вызывает NavData->SetConfig(SupportedAgents[AgentIndex])
2921           Вызывает AgentToNavDataMap.Add(SupportedAgents[AgentIndex], NavData)
2922           Вызывает NavData->SetSupportsDefaultAgent(SupportedAgents[AgentIndex].Name == DefaultAgentName)
2923           Вызывает NavData->ProcessNavAreas(ObjectPtrDecay(NavAreaClasses), AgentIndex)
2925           Вызывает OnNavDataRegisteredEvent.Broadcast(NavData)
2927           Вызывает NavDataSet.AddUnique(NavData)
2928           Вызывает NavData->OnRegistered()
2930           Выходит из ближайшего цикла или switch — break;
2933       Записывает в Result значение bAgentSupported == true ? RegistrationSuccessful : RegistrationFailed_AgentNotValid
2935     Иначе
2935       Если (NavDataInstanceForAgent == NavData)
2937         Вызывает ensure(NavDataSet.Find(NavData) != INDEX_NONE)
2939         Записывает в Result значение RegistrationSuccessful
2941       Иначе
2944         Записывает в Result значение RegistrationFailed_AgentAlreadySupported
2948 Иначе
2950   Записывает в Result значение RegistrationFailed_AgentNotValid
2953 Вызывает NavRegenTimeSliceManager.ResetTileWaitTimeArrays(NavDataSet)
2955 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2956   Вызывает NavRegenTimeSliceManager.ResetTileHistoryData(NavDataSet)
2963 Если (Result == RegistrationSuccessful && CrowdManager != nullptr)
2965   Вызывает CrowdManager->OnNavDataRegistered(*NavData)
2968 Возвращает Result
```

<a id="sym-1482869"></a>

## UNavigationSystemV1::UnregisterNavData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 2971 · function

```
void UNavigationSystemV1::UnregisterNavData(ANavigationData * NavData)
```

AST · строки 2971–2998

```
2973 Вызывает UE_LOGF(LogNavigation, Verbose, "%s %ls", __FUNCTION__, *GetFullNameSafe(NavData))
2975 Вызывает NavDataSet.RemoveSingle(NavData)
2977 Если (NavData == nullptr)
2979   Завершает вызов без значения
2982 Вызывает AgentToNavDataMap.Remove(NavData->GetNavAgentProperties())
2984 Объявляет — FScopeLock Lock(&NavDataRegistration);
2985 Вызывает NavDataRegistrationQueue.Remove(NavData)
2986 Вызывает NavData->OnUnregistered()
2988 Вызывает NavRegenTimeSliceManager.ResetTileWaitTimeArrays(NavDataSet)
2990 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2991   Вызывает NavRegenTimeSliceManager.ResetTileHistoryData(NavDataSet)
2994 Если (CrowdManager != nullptr)
2996   Вызывает CrowdManager->OnNavDataUnregistered(*NavData)
```

<a id="sym-1482870"></a>

## UNavigationSystemV1::RegisterCustomLink

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3000 · function

```
void UNavigationSystemV1::RegisterCustomLink(INavLinkCustomInterface & CustomLink)
```

AST с фрагментами · строки 3000–3063

```
3002 Вызывает ensureMsgf(CustomLink.GetLinkOwner() == nullptr || GetWorld() == CustomLink.GetLinkOwner()->GetWorld(), TEXT("Registering a link from a world different than the navigation system world should not happen."))
3005 Объявляет — const FNavLinkId OldId = CustomLink.GetId();
3006 Объявляет — FNavLinkId NewId = OldId;
3007 Объявляет — bool bGenerateNewId = false;
3010 Если (CustomNavLinksMap.Contains(OldId))
3012   Если (OldId.IsLegacyId() == false)
3014     Объявляет — UWorld* World = GetWorld();
3015     Вызывает check(World)
3021     Записывает в bGenerateNewId значение World->WorldType == EWorldType::PIE || World->WorldType == EWorldType::Game
3022     Если (ensureMsgf(bGenerateNewId, TEXT("Id clash in non Game and non PIE world. This should be incredibly rare!")))
3027       Записывает в NewId значение FNavLinkId::GenerateUniqueId(CustomLink.GetAuxiliaryId(), FGuid::NewGuid())
3031     Вызывает UE_CLOGF(!bGenerateNewId, LogNavLink, Warning, "%s navlink ID %llu is clashing with existing ID (Owner: %ls). " "This will not be regenerated automatically in editor although for dynamic navmesh this will be handled at run time in game. " "For static mesh in the editor world the INavLinkCustomInterface implementor should regenerate the ID, " "deleting the owning actor and or component and placing again should fix this.", __FUNCTION__, CustomLink.GetId().GetId(), *GetFullNameSafe(CustomLink.GetLinkOwner()))
3036   Иначе
3038     Записывает в bGenerateNewId значение true
3039     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NewId = FNavLinkId(INavLinkCustomInterface::GetUniqueId());
3041     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3045   Если (NewId != OldId)
3047     Вызывает CustomLink.UpdateLinkId(NewId)
3048     Вызывает UE_LOGF(LogNavLink, VeryVerbose, "%s new navlink ID %llu.", __FUNCTION__, CustomLink.GetId().GetId())
3050     Объявляет — const FBox LinkBounds = ComputeCustomLinkBounds(CustomLink);
3051     Если (LinkBounds.IsValid)
3053       Вызывает AddDirtyArea(LinkBounds, ENavigationDirtyFlag::DynamicModifier)
3058 Вызывает ensureMsgf(CustomLink.GetId().IsValid(), TEXT("%hs, registering a CustomLink with an invalid id."), __FUNCTION__)
3060 Вызывает UE_CLOGF(bGenerateNewId && CustomNavLinksMap.Contains(CustomLink.GetId()), LogNavLink, Warning, "%s New navlink ID %llu is clashing with existing ID (Owner: %ls).", __FUNCTION__, CustomLink.GetId().GetId(), *GetFullNameSafe(CustomLink.GetLinkOwner()))
3062 Вызывает CustomNavLinksMap.Add(CustomLink.GetId(), FNavigationSystem::FCustomLinkOwnerInfo(&CustomLink))
```

<a id="sym-1482871"></a>

## UNavigationSystemV1::UnregisterCustomLink

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3065 · function

```
void UNavigationSystemV1::UnregisterCustomLink(INavLinkCustomInterface & CustomLink)
```

AST · строки 3065–3068

```
3067 Вызывает CustomNavLinksMap.Remove(CustomLink.GetId())
```

<a id="sym-1482872"></a>

## UNavigationSystemV1::GetCustomLink

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3070 · function

```
INavLinkCustomInterface * UNavigationSystemV1::GetCustomLink(FNavLinkId UniqueLinkId) const
```

AST · строки 3070–3074

```
3072 Объявляет — const FNavigationSystem::FCustomLinkOwnerInfo* LinkInfo = CustomNavLinksMap.Find(UniqueLinkId);
3073 Возвращает (LinkInfo && LinkInfo->IsValid()) ? LinkInfo->LinkInterface : nullptr
```

<a id="sym-1482873"></a>

## UNavigationSystemV1::UpdateCustomLink

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3076 · function

```
void UNavigationSystemV1::UpdateCustomLink(const INavLinkCustomInterface * CustomLink)
```

AST · строки 3076–3086

```
3078 Цикл — for (TMap<FNavAgentProperties, TWeakObjectPtr<ANavigationData> >::TIterator It(AgentToNavDataMap); It; ++It)
3080   Объявляет — ANavigationData* NavData = It.Value().Get();
3081   Если (NavData)
3083     Вызывает NavData->UpdateCustomLink(CustomLink)
```

<a id="sym-1482874"></a>

## UNavigationSystemV1::RequestCustomLinkRegistering

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3088 · function

```
void UNavigationSystemV1::RequestCustomLinkRegistering(INavLinkCustomInterface & CustomLink,UObject * Owner)
```

AST · строки 3088–3100

```
3090 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3092 Если (Owner != nullptr)
3094   Если (UNavigationObjectRepository* Repository = UWorld::GetSubsystem<UNavigationObjectRepository>(Owner->GetWorld()))
3096     Вызывает UE_LOGF(LogNavLink, Log, "%s 0x%p", __FUNCTION__, &CustomLink)
3097     Вызывает Repository->RegisterCustomNavLinkObject(CustomLink)
```

<a id="sym-1482875"></a>

## UNavigationSystemV1::RequestCustomLinkUnregistering

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3102 · function

```
void UNavigationSystemV1::RequestCustomLinkUnregistering(INavLinkCustomInterface & CustomLink,UObject * Owner)
```

AST · строки 3102–3114

```
3104 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3106 Если (Owner != nullptr)
3108   Если (UNavigationObjectRepository* Repository = UWorld::GetSubsystem<UNavigationObjectRepository>(Owner->GetWorld()))
3110     Вызывает UE_LOGF(LogNavLink, Log, "%s 0x%p", __FUNCTION__, &CustomLink)
3111     Вызывает Repository->UnregisterCustomNavLinkObject(CustomLink)
```

<a id="sym-1482876"></a>

## UNavigationSystemV1::ComputeCustomLinkBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3116 · function

```
FBox UNavigationSystemV1::ComputeCustomLinkBounds(const INavLinkCustomInterface & CustomLink)
```

AST · строки 3116–3140

```
3118 Объявляет — const UObject* CustomLinkOb = CustomLink.GetLinkOwner();
3119 Объявляет — const UActorComponent* OwnerComp = Cast<UActorComponent>(CustomLinkOb);
3120 Объявляет — const AActor* OwnerActor = OwnerComp ? OwnerComp->GetOwner() : Cast<AActor>(CustomLinkOb);
3122 Объявляет — FBox LinkBounds(ForceInitToZero);
3126 Если (OwnerActor && !OwnerActor->IsA(ANavigationData::StaticClass()))
3128   Объявляет — ENavLinkDirection::Type DummyDir = ENavLinkDirection::BothWays;
3129   Объявляет — FVector RelativePtA, RelativePtB;
3130   Вызывает CustomLink.GetLinkData(RelativePtA, RelativePtB, DummyDir)
3132   Объявляет — const FTransform OwnerActorTM = OwnerActor->GetTransform();
3133   Объявляет — const FVector WorldPtA = OwnerActorTM.TransformPosition(RelativePtA);
3134   Объявляет — const FVector WorldPtB = OwnerActorTM.TransformPosition(RelativePtB);
3136   Обновляет LinkBounds операцией += с WorldPtA
3137   Обновляет LinkBounds операцией += с WorldPtB
3139 Возвращает LinkBounds
```

<a id="sym-1482877"></a>

## UNavigationSystemV1::RequestAreaUnregistering

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3142 · function

```
void UNavigationSystemV1::RequestAreaUnregistering(UClass * NavAreaClass)
```

AST · строки 3142–3148

```
3144 Цикл — for (TObjectIterator<UNavigationSystemV1> NavSysIt; NavSysIt; ++NavSysIt)
3146   Вызывает NavSysIt->UnregisterNavAreaClass(NavAreaClass)
```

<a id="sym-1482878"></a>

## UNavigationSystemV1::UnregisterNavAreaClass

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3150 · function

```
void UNavigationSystemV1::UnregisterNavAreaClass(UClass * NavAreaClass)
```

AST · строки 3150–3165

```
3153 Если (NavAreaClasses.Remove(NavAreaClass) > 0)
3157   Вызывает OnNavigationAreaEvent(NavAreaClass, ENavAreaEvent::Unregistered)
3159   Объявляет — const UWorld* const World = GetWorld();
3160   Если (ensure(World))
3162     Вызывает UNavigationSystemBase::OnNavAreaUnregisteredDelegate().Broadcast(*World, NavAreaClass)
```

<a id="sym-1482879"></a>

## UNavigationSystemV1::RequestAreaRegistering

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3167 · function

```
void UNavigationSystemV1::RequestAreaRegistering(UClass * NavAreaClass)
```

AST · строки 3167–3173

```
3169 Цикл — for (TObjectIterator<UNavigationSystemV1> NavSysIt; NavSysIt; ++NavSysIt)
3171   Вызывает NavSysIt->RegisterNavAreaClass(NavAreaClass)
```

<a id="sym-1482880"></a>

## UNavigationSystemV1::RegisterNavAreaClass

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3175 · function

```
void UNavigationSystemV1::RegisterNavAreaClass(UClass * AreaClass)
```

AST · строки 3175–3238

```
3178 Если (AreaClass == nullptr)
3180   Завершает вызов без значения
3184 Если (AreaClass->HasAnyClassFlags(CLASS_Abstract))
3186   Завершает вызов без значения
3190 Если (AreaClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
3193   Если (AreaClass->GetName().Contains(TEXT("SKEL_")))
3195     Завершает вызов без значения
3199   Объявляет — const UPackage* Package = AreaClass->GetOutermost();
3200   Если (Package && Package->GetName().Contains(TEXT("/Developers/")))
3202     Завершает вызов без значения
3206 Если (NavAreaClasses.Contains(AreaClass))
3209   Завершает вызов без значения
3212 Объявляет — UNavArea* AreaClassCDO = GetMutableDefault<UNavArea>(AreaClass);
3213 Вызывает check(AreaClassCDO)
3216 Вызывает AreaClassCDO->InitializeArea()
3219 Вызывает NavAreaClasses.Add(AreaClass)
3222 Вызывает OnNavigationAreaEvent(AreaClass, ENavAreaEvent::Registered)
3224 Ветка препроцессора — #if WITH_EDITOR
3225   Объявляет — UNavAreaMeta_SwitchByAgent* SwitchByAgentCDO = Cast<UNavAreaMeta_SwitchByAgent>(AreaClassCDO);
3227   Если (SwitchByAgentCDO)
3229     Вызывает SwitchByAgentCDO->UpdateAgentConfig()
3233 Объявляет — const UWorld* const World = GetWorld();
3234 Если (ensure(World))
3236   Вызывает UNavigationSystemBase::OnNavAreaRegisteredDelegate().Broadcast(*World, AreaClass)
```

<a id="sym-1482881"></a>

## UNavigationSystemV1::OnNavigationAreaEvent

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3240 · function

```
void UNavigationSystemV1::OnNavigationAreaEvent(UClass * AreaClass,ENavAreaEvent::Type Event)
```

AST · строки 3240–3250

```
3243 Перебор — for (auto NavigationData : NavDataSet)
3245   Если (NavigationData != NULL && NavigationData->IsPendingKillPending() == false)
3247     Вызывает NavigationData->OnNavAreaEvent(AreaClass, Event)
```

<a id="sym-1482882"></a>

## UNavigationSystemV1::GetSupportedAgentIndex

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3252 · function

```
int32 UNavigationSystemV1::GetSupportedAgentIndex(const ANavigationData * NavData) const
```

AST · строки 3252–3269

```
3254 Если (SupportedAgents.Num() == 1)
3256   Возвращает 0
3259 Объявляет — const FNavDataConfig& TestConfig = NavData->GetConfig();
3260 Цикл — for (int32 AgentIndex = 0; AgentIndex < SupportedAgents.Num(); AgentIndex++)
3262   Если (SupportedAgents[AgentIndex].IsValid() && SupportedAgents[AgentIndex].IsEquivalent(TestConfig))
3264     Возвращает AgentIndex
3268 Возвращает INDEX_NONE
```

<a id="sym-1482883"></a>

## UNavigationSystemV1::GetSupportedAgentIndex

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3271 · function

```
int32 UNavigationSystemV1::GetSupportedAgentIndex(const FNavAgentProperties & NavAgent) const
```

AST · строки 3271–3287

```
3273 Если (SupportedAgents.Num() == 1)
3275   Возвращает 0
3278 Цикл — for (int32 AgentIndex = 0; AgentIndex < SupportedAgents.Num(); AgentIndex++)
3280   Если (SupportedAgents[AgentIndex].IsValid() && SupportedAgents[AgentIndex].IsEquivalent(NavAgent))
3282     Возвращает AgentIndex
3286 Возвращает INDEX_NONE
```

<a id="sym-1482884"></a>

## UNavigationSystemV1::DescribeFilterFlags

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3289 · function

```
void UNavigationSystemV1::DescribeFilterFlags(UEnum * FlagsEnum) const
```

AST · строки 3289–3304

```
3291 Ветка препроцессора — #if WITH_EDITOR
3292   Объявляет — TArray<FString> FlagDesc;
3293   Объявляет — FString EmptyStr;
3294   Вызывает FlagDesc.Init(EmptyStr, 16)
3296   Объявляет — const int32 NumEnums = FMath::Min(16, FlagsEnum->NumEnums() - 1);
3297   Цикл — for (int32 FlagIndex = 0; FlagIndex < NumEnums; FlagIndex++)
3299     Записывает в FlagDesc[FlagIndex] значение FlagsEnum->GetDisplayNameTextByIndex(FlagIndex).ToString()
3302   Вызывает DescribeFilterFlags(FlagDesc)
```

<a id="sym-1482885"></a>

## UNavigationSystemV1::DescribeFilterFlags

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3306 · function

```
void UNavigationSystemV1::DescribeFilterFlags(const TArray<FString> & FlagsDesc) const
```

AST · строки 3306–3361

```
3308 Ветка препроцессора — #if WITH_EDITOR
3309   Объявляет — const int32 MaxFlags = 16;
3310   Объявляет — TArray<FString> UseDesc = FlagsDesc;
3312   Объявляет — FString EmptyStr;
3313   Цикл с условием — while (UseDesc.Num() < MaxFlags)
3315     Вызывает UseDesc.Add(EmptyStr)
3319   Ветка препроцессора — #if WITH_RECAST
3320     Объявляет — uint16 NavLinkFlag = ARecastNavMesh::GetNavLinkFlag();
3321     Цикл — for (int32 FlagIndex = 0; FlagIndex < MaxFlags; FlagIndex++)
3323       Если ((NavLinkFlag >> FlagIndex) & 1)
3325         Записывает в UseDesc[FlagIndex] значение TEXT("Navigation link")
3326         Выходит из ближайшего цикла или switch — break;
3332   Объявляет — FStructProperty* StructProp1 = FindFProperty<FStructProperty>(UNavigationQueryFilter::StaticClass(), TEXT("IncludeFlags"));
3333   Объявляет — FStructProperty* StructProp2 = FindFProperty<FStructProperty>(UNavigationQueryFilter::StaticClass(), TEXT("ExcludeFlags"));
3334   Вызывает check(StructProp1)
3335   Вызывает check(StructProp2)
3337   Объявляет — UStruct* Structs[] = { StructProp1->Struct, StructProp2->Struct };
3338   Объявляет — const FString CustomNameMeta = "DisplayName";
3340   Цикл — for (int32 StructIndex = 0; StructIndex < UE_ARRAY_COUNT(Structs); StructIndex++)
3342     Цикл — for (int32 FlagIndex = 0; FlagIndex < MaxFlags; FlagIndex++)
3344       Объявляет — FString PropName = FString::Printf(TEXT("bNavFlag%d"), FlagIndex);
3345       Объявляет — FProperty* Prop = FindFProperty<FProperty>(Structs[StructIndex], *PropName);
3346       Вызывает check(Prop)
3348       Если (UseDesc[FlagIndex].Len())
3350         Вызывает Prop->SetPropertyFlags(CPF_Edit)
3351         Вызывает Prop->SetMetaData(*CustomNameMeta, *UseDesc[FlagIndex])
3353       Иначе
3355         Вызывает Prop->ClearPropertyFlags(CPF_Edit)
```

<a id="sym-1482886"></a>

## UNavigationSystemV1::ResetCachedFilter

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3363 · function

```
void UNavigationSystemV1::ResetCachedFilter(TSubclassOf<UNavigationQueryFilter> FilterClass)
```

AST · строки 3363–3372

```
3365 Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); NavDataIndex++)
3367   Если (NavDataSet[NavDataIndex])
3369     Вызывает NavDataSet[NavDataIndex]->RemoveQueryFilter(FilterClass)
```

<a id="sym-1482887"></a>

## UNavigationSystemV1::ShouldCreateNavigationSystemInstance

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3374 · function

```
bool UNavigationSystemV1::ShouldCreateNavigationSystemInstance(const UWorld * World) const
```

AST · строки 3374–3381

```
3376 Вызывает ensureMsgf(IsTemplate(), TEXT("This method is expected to only be called on Template objects" " to determine if an instance of this type should be created."))
3379 Возвращает (World != nullptr) && (ShouldAllowClientSideNavigation() || (World->GetNetMode() != NM_Client))
```

<a id="sym-1482888"></a>

## UNavigationSystemV1::InitializeForWorld

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3383 · function

```
void UNavigationSystemV1::InitializeForWorld(UWorld & World,FNavigationSystemRunMode Mode)
```

Передаёт управление OnWorldInitDone с аргументами Mode. Сам вызов записан как отдельная инструкция.

AST · строки 3383–3386

```
3385 Вызывает OnWorldInitDone(Mode)
```

<a id="sym-1482889"></a>

## UNavigationSystemV1::GetCurrent

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3388 · function

```
UNavigationSystemV1 * UNavigationSystemV1::GetCurrent(UWorld * World)
```

AST · строки 3388–3391

```
3390 Возвращает FNavigationSystem::GetCurrent<UNavigationSystemV1>(World)
```

<a id="sym-1482890"></a>

## UNavigationSystemV1::GetCurrent

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3393 · function

```
UNavigationSystemV1 * UNavigationSystemV1::GetCurrent(UObject * WorldContextObject)
```

AST · строки 3393–3396

```
3395 Возвращает FNavigationSystem::GetCurrent<UNavigationSystemV1>(WorldContextObject)
```

<a id="sym-1482891"></a>

## UNavigationSystemV1::GetNavDataWithID

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3398 · function

```
ANavigationData * UNavigationSystemV1::GetNavDataWithID(const uint16 NavDataID) const
```

AST · строки 3398–3410

```
3400 Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); ++NavDataIndex)
3402   Объявляет — const ANavigationData* NavData = NavDataSet[NavDataIndex];
3403   Если (NavData != nullptr && NavData->GetNavDataUniqueID() == NavDataID)
3405     Возвращает const_cast<ANavigationData*>(NavData)
3409 Возвращает nullptr
```

<a id="sym-1482892"></a>

## UNavigationSystemV1::GetNavigationElementHandleForUObject

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3412 · function

```
FNavigationElementHandle UNavigationSystemV1::GetNavigationElementHandleForUObject(const UObject * Object) const
```

AST · строки 3412–3416

```
3414 Вызывает checkf(Repository, TEXT("%hs is expected to be called after the repository gets cached."), __FUNCTION__)
3415 Возвращает Repository->GetNavigationElementHandleForUObject(Object)
```

<a id="sym-1482893"></a>

## UNavigationSystemV1::GetNavigationElementForUObject

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3418 · function

```
TSharedPtr<const FNavigationElement> UNavigationSystemV1::GetNavigationElementForUObject(const UObject * Object) const
```

AST · строки 3418–3422

```
3420 Вызывает checkf(Repository, TEXT("%hs is expected to be called after the repository gets cached."), __FUNCTION__)
3421 Возвращает Repository->GetNavigationElementForUObject(Object)
```

<a id="sym-1482894"></a>

## UNavigationSystemV1::OnNavRelevantObjectRegistered

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3424 · function

```
void UNavigationSystemV1::OnNavRelevantObjectRegistered(UObject & Object)
```

AST · строки 3424–3435

```
3426 Если (IsNavigationSystemStatic())
3428   Завершает вызов без значения
3431 Если (const INavRelevantInterface* NavInterface = Cast<INavRelevantInterface>(&Object))
3433   Вызывает RegisterNavRelevantObjectStatic(*NavInterface, Object)
```

<a id="sym-1482895"></a>

## UNavigationSystemV1::RegisterComponentToNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3437 · function

```
void UNavigationSystemV1::RegisterComponentToNavOctree(UActorComponent * Comp)
```

AST · строки 3437–3461

```
3439 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3441 Если ((Comp == nullptr) || IsNavigationSystemStatic())
3443   Завершает вызов без значения
3446 Если (UE::Navigation::Private::ShouldComponentWaitForActorToRegister(Comp))
3448   Вызывает UE_LOGF(LogNavigation, VeryVerbose , "%s: %ls registration skipped (waiting for actor to register)", __FUNCTION__, *GetNameSafe(Comp))
3450   Завершает вызов без значения
3453 Если (INavRelevantInterface* NavInterface = Cast<INavRelevantInterface>(Comp))
3455   Объявляет — const AActor* OwnerActor = Comp->GetOwner();
3456   Если (OwnerActor && OwnerActor->IsComponentRelevantForNavigation(Comp))
3458     Вызывает RegisterNavRelevantObjectStatic(*NavInterface, *Comp)
```

<a id="sym-1482896"></a>

## UNavigationSystemV1::SupportsDynamicChanges

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3463 · function

```
bool UNavigationSystemV1::SupportsDynamicChanges(UWorld * World)
```

AST · строки 3463–3472

```
3465 Если (IsNavigationSystemStatic())
3467   Возвращает false
3470 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
3471 Возвращает NavSys && NavSys->RequiresNavOctree()
```

<a id="sym-1482897"></a>

## UNavigationSystemV1::AddNavigationElement

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3474 · function

```
FNavigationElementHandle UNavigationSystemV1::AddNavigationElement(UWorld * World,FNavigationElement && Element)
```

AST · строки 3474–3492

```
3476 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3478 Если (IsNavigationSystemStatic())
3480   Возвращает FNavigationElementHandle::Invalid
3483 Если (UNavigationObjectRepository* Repository = UWorld::GetSubsystem<UNavigationObjectRepository>(World))
3485   Если (const TSharedPtr<const FNavigationElement> SharedElement = Repository->AddNavigationElement(MoveTemp(Element)))
3487     Возвращает SharedElement->GetHandle()
3491 Возвращает FNavigationElementHandle::Invalid
```

<a id="sym-1482898"></a>

## UNavigationSystemV1::RemoveNavigationElement

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3494 · function

```
void UNavigationSystemV1::RemoveNavigationElement(UWorld * World,const FNavigationElementHandle ElementHandle)
```

AST · строки 3494–3507

```
3496 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3498 Если (IsNavigationSystemStatic())
3500   Завершает вызов без значения
3503 Если (UNavigationObjectRepository* Repository = UWorld::GetSubsystem<UNavigationObjectRepository>(World))
3505   Вызывает Repository->RemoveNavigationElement(ElementHandle)
```

<a id="sym-1482899"></a>

## UNavigationSystemV1::OnNavRelevantObjectUnregistered

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3509 · function

```
void UNavigationSystemV1::OnNavRelevantObjectUnregistered(UObject & Object)
```

Передаёт управление UnregisterNavRelevantObjectStatic с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 3509–3512

```
3511 Вызывает UnregisterNavRelevantObjectStatic(Object)
```

<a id="sym-1482900"></a>

## UNavigationSystemV1::UnregisterComponentToNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3514 · function

```
void UNavigationSystemV1::UnregisterComponentToNavOctree(UActorComponent * Comp)
```

AST · строки 3514–3526

```
3517 Если (Comp)
3519   Если (UE::Navigation::Private::ShouldComponentWaitForActorToRegister(Comp))
3521     Завершает вызов без значения
3524   Вызывает UnregisterNavRelevantObjectStatic(*Comp)
```

<a id="sym-1482901"></a>

## UNavigationSystemV1::AddDirtyArea

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3528 · function

```
void UNavigationSystemV1::AddDirtyArea(const FBox & NewArea,const ENavigationDirtyFlag Flags,const FName & DebugReason)
```

Передаёт управление DefaultDirtyAreasController.AddArea с аргументами NewArea, Flags, nullptr, nullptr, DebugReason. Сам вызов записан как отдельная инструкция.

AST · строки 3528–3531

```
3530 Вызывает DefaultDirtyAreasController.AddArea(NewArea, Flags, nullptr, nullptr, DebugReason)
```

<a id="sym-1482902"></a>

## UNavigationSystemV1::AddDirtyArea

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3533 · function

```
void UNavigationSystemV1::AddDirtyArea(const FBox & NewArea,const ENavigationDirtyFlag Flags,const TFunction<const TSharedPtr<const FNavigationElement> ()> & ElementProviderFunc,const FName & DebugReason)
```

Передаёт управление DefaultDirtyAreasController.AddArea с аргументами NewArea, Flags, ElementProviderFunc, /*DirtyElement*/ nullptr, DebugReason. Сам вызов записан как отдельная инструкция.

AST · строки 3533–3536

```
3535 Вызывает DefaultDirtyAreasController.AddArea(NewArea, Flags, ElementProviderFunc, /*DirtyElement*/ nullptr, DebugReason)
```

<a id="sym-1482903"></a>

## UNavigationSystemV1::AddDirtyAreas

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3538 · function

```
void UNavigationSystemV1::AddDirtyAreas(const TArray<FBox> & NewAreas,const ENavigationDirtyFlag Flags,const FName & DebugReason)
```

AST · строки 3538–3549

```
3540 Если (Flags == ENavigationDirtyFlag::None)
3542   Завершает вызов без значения
3545 Цикл — for (int32 NewAreaIndex = 0; NewAreaIndex < NewAreas.Num(); NewAreaIndex++)
3547   Вызывает AddDirtyArea(NewAreas[NewAreaIndex], Flags, DebugReason)
```

<a id="sym-1482904"></a>

## UNavigationSystemV1::GetNumDirtyAreas

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3551 · function

```
int32 UNavigationSystemV1::GetNumDirtyAreas() const
```

Возвращает результат DefaultDirtyAreasController.GetNumDirtyAreas без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3551–3554

```
3553 Возвращает DefaultDirtyAreasController.GetNumDirtyAreas()
```

<a id="sym-1482905"></a>

## UNavigationSystemV1::ResetDefaultDirtyAreasController

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3556 · function

```
void UNavigationSystemV1::ResetDefaultDirtyAreasController()
```

Передаёт управление DefaultDirtyAreasController.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3556–3559

```
3558 Вызывает DefaultDirtyAreasController.Reset()
```

<a id="sym-1482906"></a>

## UNavigationSystemV1::HasDirtyAreasQueued

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3561 · function

```
bool UNavigationSystemV1::HasDirtyAreasQueued() const
```

Возвращает результат DefaultDirtyAreasController.IsDirty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3561–3564

```
3563 Возвращает DefaultDirtyAreasController.IsDirty()
```

<a id="sym-1482907"></a>

## UNavigationSystemV1::RegisterNavigationElementWithNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3566 · function

```
FSetElementId UNavigationSystemV1::RegisterNavigationElementWithNavOctree(const TSharedRef<const FNavigationElement> & Element,const int32 UpdateFlags)
```

AST · строки 3566–3569

```
3568 Возвращает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).RegisterElementWithNavOctree(Element, UpdateFlags)
```

<a id="sym-1482908"></a>

## UNavigationSystemV1::AddElementToNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3571 · function

```
void UNavigationSystemV1::AddElementToNavOctree(const FNavigationDirtyElement & DirtyElement)
```

AST · строки 3571–3574

```
3573 Вызывает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).AddElementToNavOctree(DirtyElement)
```

<a id="sym-1482909"></a>

## UNavigationSystemV1::GetNavOctreeElementData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3576 · function

```
bool UNavigationSystemV1::GetNavOctreeElementData(const FNavigationElementHandle Element,ENavigationDirtyFlag & OutDirtyFlags,FBox & OutDirtyBounds)
```

Возвращает результат DefaultOctreeController.GetNavOctreeElementData с аргументами Element, OutDirtyFlags, OutDirtyBounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3576–3579

```
3578 Возвращает DefaultOctreeController.GetNavOctreeElementData(Element, OutDirtyFlags, OutDirtyBounds)
```

<a id="sym-1482910"></a>

## UNavigationSystemV1::UnregisterNavigationElementWithOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3581 · function

```
void UNavigationSystemV1::UnregisterNavigationElementWithOctree(const TSharedRef<const FNavigationElement> & Element,const int32 UpdateFlags)
```

AST · строки 3581–3584

```
3583 Вызывает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).UnregisterElementWithNavOctree(Element, UpdateFlags)
```

<a id="sym-1482911"></a>

## UNavigationSystemV1::RemoveFromNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3586 · function

```
void UNavigationSystemV1::RemoveFromNavOctree(const FOctreeElementId2 & ElementId,const int32 UpdateFlags)
```

AST · строки 3586–3589

```
3588 Вызывает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).RemoveFromNavOctree(ElementId, UpdateFlags)
```

<a id="sym-1482912"></a>

## UNavigationSystemV1::ProcessPendingOctreeUpdates

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3591 · function

```
void UNavigationSystemV1::ProcessPendingOctreeUpdates()
```

AST · строки 3591–3595

```
3593 Объявляет — FNavigationDataHandler NavHandler(DefaultOctreeController, DefaultDirtyAreasController);
3594 Вызывает NavHandler.ProcessPendingOctreeUpdates()
```

<a id="sym-1482913"></a>

## UNavigationSystemV1::FlushPendingOperations

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3597 · function

```
void UNavigationSystemV1::FlushPendingOperations()
```

AST · строки 3597–3605

```
3600 Вызывает ProcessPendingOctreeUpdates()
3602 Вызывает PendingNavBoundsUpdates.Reset()
3604 Вызывает ResetDefaultDirtyAreasController()
```

<a id="sym-1482914"></a>

## UNavigationSystemV1::DemandLazyDataGathering

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3607 · function

```
void UNavigationSystemV1::DemandLazyDataGathering(FNavigationRelevantData & ElementData)
```

AST · строки 3607–3610

```
3609 Вызывает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).DemandLazyDataGathering(ElementData)
```

<a id="sym-1482915"></a>

## UNavigationSystemV1::GetDataForElement

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3612 · function

```
const FNavigationRelevantData * UNavigationSystemV1::GetDataForElement(const FNavigationElementHandle Element) const
```

Возвращает результат DefaultOctreeController.GetDataForElement с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3612–3615

```
3614 Возвращает DefaultOctreeController.GetDataForElement(Element)
```

<a id="sym-1482916"></a>

## UNavigationSystemV1::GetMutableDataForElement

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3617 · function

```
FNavigationRelevantData * UNavigationSystemV1::GetMutableDataForElement(const FNavigationElementHandle Element)
```

Возвращает результат DefaultOctreeController.GetMutableDataForElement с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3617–3620

```
3619 Возвращает DefaultOctreeController.GetMutableDataForElement(Element)
```

<a id="sym-1482917"></a>

## UNavigationSystemV1::RegisterNavRelevantObjectStatic

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3622 · function

```
void UNavigationSystemV1::RegisterNavRelevantObjectStatic(const INavRelevantInterface & NavRelevantObject,const UObject & Object)
```

AST · строки 3622–3635

```
3624 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3626 Если (IsNavigationSystemStatic())
3628   Завершает вызов без значения
3631 Если (UNavigationObjectRepository* Repository = UWorld::GetSubsystem<UNavigationObjectRepository>(Object.GetWorld()))
3633   Вызывает Repository->RegisterNavRelevantObject(NavRelevantObject)
```

<a id="sym-1482918"></a>

## UNavigationSystemV1::RegisterNavRelevantObjectInternal

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3637 · function

```
void UNavigationSystemV1::RegisterNavRelevantObjectInternal(const INavRelevantInterface & NavRelevantObject,const UObject & Object)
```

AST · строки 3637–3652

```
3639 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3641 Если (IsNavigationSystemStatic())
3643   Завершает вызов без значения
3646 Если (Repository == nullptr)
3648   Завершает вызов без значения
3651 Вызывает Repository->RegisterNavRelevantObject(NavRelevantObject)
```

<a id="sym-1482919"></a>

## UNavigationSystemV1::UnregisterNavRelevantObjectStatic

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3654 · function

```
void UNavigationSystemV1::UnregisterNavRelevantObjectStatic(const UObject & Object)
```

AST · строки 3654–3667

```
3656 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3658 Если (IsNavigationSystemStatic())
3660   Завершает вызов без значения
3663 Если (UNavigationObjectRepository* Repository = UWorld::GetSubsystem<UNavigationObjectRepository>(Object.GetWorld()))
3665   Вызывает Repository->UnregisterNavRelevantObject(&Object)
```

<a id="sym-1482920"></a>

## UNavigationSystemV1::UnregisterNavRelevantObjectInternal

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3669 · function

```
void UNavigationSystemV1::UnregisterNavRelevantObjectInternal(const UObject & Object)
```

AST · строки 3669–3684

```
3671 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3673 Если (IsNavigationSystemStatic())
3675   Завершает вызов без значения
3678 Если (Repository == nullptr)
3680   Завершает вызов без значения
3683 Вызывает Repository->UnregisterNavRelevantObject(&Object)
```

<a id="sym-1482921"></a>

## UNavigationSystemV1::UpdateNavRelevantObjectInNavOctreeStatic

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3686 · function

```
void UNavigationSystemV1::UpdateNavRelevantObjectInNavOctreeStatic(const INavRelevantInterface & InNavRelevantObject,const UObject & InObject,UNavigationSystemV1 * InNavigationSystem,TFunctionRef<void (UNavigationSystemV1 &,const TSharedRef<const FNavigationElement> &)> InCallback)
```

AST · строки 3686–3723

```
3692 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3694 Если (IsNavigationSystemStatic())
3696   Завершает вызов без значения
3699 Если (!ensureMsgf(InNavRelevantObject.IsNavigationRelevant(), TEXT("%hs: %s is not navigation relevant"), __FUNCTION__, *InObject.GetName()))
3701   Завершает вызов без значения
3704 Если (UNavigationSystemV1* NavSys = InNavigationSystem ? InNavigationSystem : FNavigationSystem::GetCurrent<UNavigationSystemV1>(InObject.GetWorld()))
3706   Если (NavSys->Repository)
3708     Если (const TSharedPtr<const FNavigationElement> SharedElement = NavSys->Repository->UpdateNavigationElementForUObject(InNavRelevantObject, InObject))
3710       Вызывает InCallback(*NavSys, SharedElement.ToSharedRef())
3714 Иначе
3718   Вызывает UE_LOGF(LogNavigation, VeryVerbose, "%s: %ls Registering to the repository (NavigationSystem not available)", __FUNCTION__, *InObject.GetName())
3721   Вызывает RegisterNavRelevantObjectStatic(InNavRelevantObject, InObject)
```

<a id="sym-1482922"></a>

## UNavigationSystemV1::UpdateNavRelevantObjectInNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3725 · function

```
void UNavigationSystemV1::UpdateNavRelevantObjectInNavOctree(UObject & Object)
```

AST · строки 3725–3743

```
3727 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3729 Если (IsNavigationSystemStatic())
3731   Завершает вызов без значения
3734 Объявляет — const INavRelevantInterface* NavRelevantInterface = Cast<INavRelevantInterface>(&Object);
3735 Если (NavRelevantInterface && NavRelevantInterface->IsNavigationRelevant())
3737   Вызывает UpdateNavRelevantObjectInNavOctreeStatic(*NavRelevantInterface, Object, /*NavigationSystem*/nullptr, [](UNavigationSystemV1& NavSys, const TSharedRef<const FNavigationElement>& SharedElement) { NavSys.UpdateNavOctreeElement(SharedElement->GetHandle(), SharedElement, FNavigationOctreeController::OctreeUpdate_Default); })
```

<a id="sym-1482923"></a>

## UNavigationSystemV1::UpdateNavRelevantObjectInNavOctree::__anon41b1c7ac2602

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3739 · function

```
UNavigationSystemV1::UpdateNavRelevantObjectInNavOctree::__anon41b1c7ac2602(UNavigationSystemV1& NavSys, const TSharedRef<const FNavigationElement>& SharedElement)
```

Лямбда AST · строки 3739–3741

```
3738 Захват лямбды — []
3740 Вызывает NavSys.UpdateNavOctreeElement(SharedElement->GetHandle(), SharedElement, FNavigationOctreeController::OctreeUpdate_Default)
```

<a id="sym-1482924"></a>

## UNavigationSystemV1::OnNavigationElementUpdated

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3745 · function

```
void UNavigationSystemV1::OnNavigationElementUpdated(UWorld * World,const FNavigationElementHandle ElementHandle,FNavigationElement && Element)
```

AST · строки 3745–3758

```
3747 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3749 Если (IsNavigationSystemStatic())
3751   Завершает вызов без значения
3754 Если (UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World))
3756   Вызывает NavSys->UpdateNavOctreeElement(ElementHandle, MakeShared<FNavigationElement>(MoveTemp(Element)) , FNavigationOctreeController::OctreeUpdate_Default)
```

<a id="sym-1482925"></a>

## UNavigationSystemV1::UpdateActorInNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3760 · function

```
void UNavigationSystemV1::UpdateActorInNavOctree(AActor & Actor)
```

Передаёт управление UpdateNavRelevantObjectInNavOctree с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 3760–3763

```
3762 Вызывает UpdateNavRelevantObjectInNavOctree(Actor)
```

<a id="sym-1482926"></a>

## UNavigationSystemV1::UpdateComponentInNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3765 · function

```
void UNavigationSystemV1::UpdateComponentInNavOctree(UActorComponent & Comp)
```

AST с фрагментами · строки 3765–3835

```
3767 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3769 Если (ShouldUpdateNavOctreeOnComponentChange() == false)
3771   Завершает вызов без значения
3777 Если (!IsValid(&Comp))
3779   Завершает вызов без значения
3782 Если (UE::Navigation::Private::ShouldComponentWaitForActorToRegister(&Comp))
3784   Завершает вызов без значения
3788 Если (Comp.bNavigationRelevant)
3790   Если (const AActor* OwnerActor = Comp.GetOwner())
3792     Объявляет — const INavRelevantInterface* NavRelevantInterface = Cast<INavRelevantInterface>(&Comp);
3793     Если (ensureMsgf(NavRelevantInterface != nullptr, TEXT("Components reaching this point are expected to implement INavRelevantInterface.")))
3795       Если (OwnerActor->IsComponentRelevantForNavigation(&Comp) && Comp.IsNavigationRelevant())
3798         Вызывает UpdateNavRelevantObjectInNavOctreeStatic(*NavRelevantInterface, Comp, /*NavigationSystem*/nullptr, [](UNavigationSystemV1& NavSys, const TSharedRef<const FNavigationElement>& SharedElement) { NavSys.UpdateNavOctreeElement(SharedElement->GetHandle(), SharedElement, FNavigationOctreeController::OctreeUpdate_Default); })
3804       Иначе
3806         Если (UNavigationObjectRepository* Repository = UWorld::GetSubsystem<UNavigationObjectRepository>(Comp.GetWorld()))
3808           Вызывает Repository->UnregisterNavRelevantObject(&Comp)
3814 Иначе
3814   Если (Comp.CanEverAffectNavigation() #if WITH_EDITOR || GIsReconstructingBlueprintInstances // This condition handles a crappy edge case with component registration in Editor // Problem occurs when a component in an instance has 'bCanEverAffectNavigation = false' and AActor::RerunConstructionScripts() is called // 1. Current component values are serialized to FActorComponentInstanceData // 2. Component gets unregistered then destroyed (nothing to do here since it is not affecting navigation) // 3. New component gets created and registered using default values from the template (default is affecting navigation so we register to the octree) // 4. FActorComponentInstanceData is applied to the component (changing `bCanEverAffectNavigation` from `true` to `false` directly in memory) // 5. Component will re-register itself since it was registered at Step 3 // Problem is that we normally don't need to do anything for components never affecting navigation // so we never unregister that component from the octree! #endif // WITH_EDITOR )
3830     Если (UNavigationObjectRepository* Repository = UWorld::GetSubsystem<UNavigationObjectRepository>(Comp.GetWorld()))
3832       Вызывает Repository->UnregisterNavRelevantObject(&Comp)
```

<a id="sym-1482927"></a>

## UNavigationSystemV1::UpdateComponentInNavOctree::__anon41b1c7ac2702

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3800 · function

```
UNavigationSystemV1::UpdateComponentInNavOctree::__anon41b1c7ac2702(UNavigationSystemV1& NavSys, const TSharedRef<const FNavigationElement>& SharedElement)
```

Лямбда AST · строки 3800–3802

```
3799 Захват лямбды — []
3801 Вызывает NavSys.UpdateNavOctreeElement(SharedElement->GetHandle(), SharedElement, FNavigationOctreeController::OctreeUpdate_Default)
```

<a id="sym-1482928"></a>

## UNavigationSystemV1::UpdateActorAndComponentsInNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3837 · function

```
void UNavigationSystemV1::UpdateActorAndComponentsInNavOctree(AActor & Actor,const bool bUpdateAttachedActors)
```

AST · строки 3837–3916

```
3839 Вызывает SCOPE_CYCLE_COUNTER(STAT_NavOctreeBookkeeping)
3841 Если (IsNavigationSystemStatic())
3843   Завершает вызов без значения
3846 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Actor.GetWorld());
3849 Объявляет — auto UpdateActorAndComponentFunc = [NavSys](AActor& ActorToUpdate) { const INavRelevantInterface* ActorNavRelevantInterface = Cast<INavRelevantInterface>(&ActorToUpdate); if (ActorNavRelevantInterface && ActorNavRelevantInterface->IsNavigationRelevant()) { UpdateNavRelevantObjectInNavOctreeStatic(*ActorNavRelevantInterface, ActorToUpdate, NavSys, [](UNavigationSystemV1& InNavSys, const TSharedRef<const FNavigationElement>& SharedElement) { InNavSys.UpdateNavOctreeElement(SharedElement->GetHandle(), SharedElement, FNavigationOctreeController::OctreeUpdate_Default); }); } for (UActorComponent* Component : ActorToUpdate.GetComponents()) { if (Component != nullptr && Component->CanEverAffectNavigation() && Component->IsRegistered() && ActorToUpdate.IsComponentRelevantForNavigation(Component)) { const INavRelevantInterface* ComponentNavRelevantInterface = Cast<INavRelevantInterface>(Component); if (ComponentNavRelevantInterface && ComponentNavRelevantInterface->IsNavigationRelevant()) { UpdateNavRelevantObjectInNavOctreeStatic(*ComponentNavRelevantInterface, *Component, NavSys, [](UNavigationSystemV1& InNavSys, const TSharedRef<const FNavigationElement>& InElement) { InNavSys.UpdateNavOctreeElement(InElement->GetHandle(), InElement, FNavigationOctreeController::OctreeUpdate_Default); }); continue; } } if (NavSys) { NavSys->UnregisterNavRelevantObjectInternal(*Component); } } };
3887 Если (ShouldUpdateNavOctreeOnComponentChange())
3889   Вызывает UpdateActorAndComponentFunc(Actor)
3891 Иначе
3893   Объявляет — const INavRelevantInterface* ActorNavRelevantInterface = Cast<INavRelevantInterface>(&Actor);
3894   Если (ActorNavRelevantInterface && ActorNavRelevantInterface->IsNavigationRelevant())
3896     Вызывает UpdateNavRelevantObjectInNavOctreeStatic(*ActorNavRelevantInterface, Actor, NavSys, [](UNavigationSystemV1& InNavSys, const TSharedRef<const FNavigationElement>& SharedElement) { InNavSys.UpdateNavOctreeElement(SharedElement->GetHandle(), SharedElement, FNavigationOctreeController::OctreeUpdate_Default); })
3904 Если (bUpdateAttachedActors)
3906   Объявляет — TArray<AActor*> UniqueAttachedActors;
3907   Если (GetAllAttachedActors(Actor, UniqueAttachedActors) > 0)
3909     Перебор — for (AActor* AttachedActor : UniqueAttachedActors)
3911       Вызывает checkf(AttachedActor, TEXT("GetAllAttachedActors should only return unique, non-null ptrs."))
3912       Вызывает UpdateActorAndComponentFunc(*AttachedActor)
```

<a id="sym-1482929"></a>

## UNavigationSystemV1::UpdateActorAndComponentsInNavOctree::__anon41b1c7ac2802

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3850 · function

```
UNavigationSystemV1::UpdateActorAndComponentsInNavOctree::__anon41b1c7ac2802(AActor& ActorToUpdate)
```

Лямбда AST · строки 3850–3885

```
3849 Захват лямбды — [NavSys]
3851 Объявляет — const INavRelevantInterface* ActorNavRelevantInterface = Cast<INavRelevantInterface>(&ActorToUpdate);
3852 Если (ActorNavRelevantInterface && ActorNavRelevantInterface->IsNavigationRelevant())
3854   Вызывает UpdateNavRelevantObjectInNavOctreeStatic(*ActorNavRelevantInterface, ActorToUpdate, NavSys, [](UNavigationSystemV1& InNavSys, const TSharedRef<const FNavigationElement>& SharedElement) { InNavSys.UpdateNavOctreeElement(SharedElement->GetHandle(), SharedElement, FNavigationOctreeController::OctreeUpdate_Default); })
3861 Перебор — for (UActorComponent* Component : ActorToUpdate.GetComponents())
3863   Если (Component != nullptr && Component->CanEverAffectNavigation() && Component->IsRegistered() && ActorToUpdate.IsComponentRelevantForNavigation(Component))
3868     Объявляет — const INavRelevantInterface* ComponentNavRelevantInterface = Cast<INavRelevantInterface>(Component);
3869     Если (ComponentNavRelevantInterface && ComponentNavRelevantInterface->IsNavigationRelevant())
3871       Вызывает UpdateNavRelevantObjectInNavOctreeStatic(*ComponentNavRelevantInterface, *Component, NavSys, [](UNavigationSystemV1& InNavSys, const TSharedRef<const FNavigationElement>& InElement) { InNavSys.UpdateNavOctreeElement(InElement->GetHandle(), InElement, FNavigationOctreeController::OctreeUpdate_Default); })
3876       Переходит к следующей итерации — continue;
3880   Если (NavSys)
3882     Вызывает NavSys->UnregisterNavRelevantObjectInternal(*Component)
```

<a id="sym-1482930"></a>

## UNavigationSystemV1::UpdateActorAndComponentsInNavOctree::__anon41b1c7ac2802::__anon41b1c7ac2902

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3856 · function

```
UNavigationSystemV1::UpdateActorAndComponentsInNavOctree::__anon41b1c7ac2802::__anon41b1c7ac2902(UNavigationSystemV1& InNavSys, const TSharedRef<const FNavigationElement>& SharedElement)
```

Лямбда AST · строки 3856–3858

```
3855 Захват лямбды — []
3857 Вызывает InNavSys.UpdateNavOctreeElement(SharedElement->GetHandle(), SharedElement, FNavigationOctreeController::OctreeUpdate_Default)
```

<a id="sym-1482931"></a>

## UNavigationSystemV1::UpdateActorAndComponentsInNavOctree::__anon41b1c7ac2802::__anon41b1c7ac2a02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3873 · function

```
UNavigationSystemV1::UpdateActorAndComponentsInNavOctree::__anon41b1c7ac2802::__anon41b1c7ac2a02(UNavigationSystemV1& InNavSys, const TSharedRef<const FNavigationElement>& InElement)
```

Лямбда AST · строки 3873–3875

```
3872 Захват лямбды — []
3874 Вызывает InNavSys.UpdateNavOctreeElement(InElement->GetHandle(), InElement, FNavigationOctreeController::OctreeUpdate_Default)
```

<a id="sym-1482932"></a>

## UNavigationSystemV1::UpdateActorAndComponentsInNavOctree::__anon41b1c7ac2b02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3898 · function

```
UNavigationSystemV1::UpdateActorAndComponentsInNavOctree::__anon41b1c7ac2b02(UNavigationSystemV1& InNavSys, const TSharedRef<const FNavigationElement>& SharedElement)
```

Лямбда AST · строки 3898–3900

```
3897 Захват лямбды — []
3899 Вызывает InNavSys.UpdateNavOctreeElement(SharedElement->GetHandle(), SharedElement, FNavigationOctreeController::OctreeUpdate_Default)
```

<a id="sym-1482933"></a>

## UNavigationSystemV1::UpdateNavOctreeAfterMove

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3918 · function

```
void UNavigationSystemV1::UpdateNavOctreeAfterMove(USceneComponent * Comp)
```

AST · строки 3918–3925

```
3920 Объявляет — AActor* OwnerActor = Comp->GetOwner();
3921 Если (OwnerActor && OwnerActor->GetRootComponent() == Comp)
3923   Вызывает UpdateActorAndComponentsInNavOctree(*OwnerActor, true)
```

<a id="sym-1482934"></a>

## UNavigationSystemV1::GetAllAttachedActors

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3927 · function

```
int32 UNavigationSystemV1::GetAllAttachedActors(const AActor & RootActor,TArray<AActor * > & OutAttachedActors)
```

AST · строки 3927–3947

```
3929 Вызывает OutAttachedActors.Reset()
3930 Вызывает RootActor.GetAttachedActors(OutAttachedActors)
3932 Объявляет — TArray<AActor*> TempAttachedActors;
3933 Цикл — for (int32 ActorIndex = 0; ActorIndex < OutAttachedActors.Num(); ++ActorIndex)
3935   Вызывает check(OutAttachedActors[ActorIndex])
3937   Вызывает OutAttachedActors[ActorIndex]->GetAttachedActors(TempAttachedActors)
3939   Цикл — for (int32 AttachmentIndex = 0; AttachmentIndex < TempAttachedActors.Num(); ++AttachmentIndex)
3942     Вызывает OutAttachedActors.AddUnique(TempAttachedActors[AttachmentIndex])
3946 Возвращает OutAttachedActors.Num()
```

<a id="sym-1482935"></a>

## UNavigationSystemV1::UpdateAttachedActorsInNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3949 · function

```
void UNavigationSystemV1::UpdateAttachedActorsInNavOctree(AActor & RootActor)
```

AST · строки 3949–3959

```
3951 Объявляет — TArray<AActor*> UniqueAttachedActors;
3952 Если (GetAllAttachedActors(RootActor, UniqueAttachedActors) > 0)
3954   Перебор — for (AActor* AttachedActor : UniqueAttachedActors)
3956     Вызывает UpdateActorAndComponentsInNavOctree(*AttachedActor, /*bUpdateAttachedActors=*/false)
```

<a id="sym-1482936"></a>

## UNavigationSystemV1::UpdateNavOctreeBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3961 · function

```
void UNavigationSystemV1::UpdateNavOctreeBounds(AActor * Actor)
```

AST · строки 3961–3971

```
3963 Перебор — for (UActorComponent* Component : Actor->GetComponents())
3965   Объявляет — INavRelevantInterface* NavElement = Cast<INavRelevantInterface>(Component);
3966   Если (NavElement)
3968     Вызывает NavElement->UpdateNavigationBounds()
```

<a id="sym-1482937"></a>

## UNavigationSystemV1::ClearNavOctreeAll

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3973 · function

```
void UNavigationSystemV1::ClearNavOctreeAll(AActor * Actor)
```

AST · строки 3973–3987

```
3975 Если (Actor)
3977   Вызывает OnActorUnregistered(Actor)
3979   Объявляет — TInlineComponentArray<UActorComponent*> Components;
3980   Вызывает Actor->GetComponents(Components)
3982   Цикл — for (int32 Idx = 0; Idx < Components.Num(); Idx++)
3984     Вызывает OnComponentUnregistered(Components[Idx])
```

<a id="sym-1482938"></a>

## UNavigationSystemV1::UpdateNavOctreeElement

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3989 · function

```
void UNavigationSystemV1::UpdateNavOctreeElement(const FNavigationElementHandle Handle,const TSharedRef<const FNavigationElement> & Element,const int32 UpdateFlags)
```

AST · строки 3989–3997

```
3991 Если (IsNavigationSystemStatic())
3993   Завершает вызов без значения
3996 Вызывает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).UpdateNavOctreeElement(Handle, Element, UpdateFlags)
```

<a id="sym-1482939"></a>

## UNavigationSystemV1::UpdateNavOctreeElementBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 3999 · function

```
bool UNavigationSystemV1::UpdateNavOctreeElementBounds(const FNavigationElementHandle Handle,const FBox & NewBounds,const TConstArrayView<FBox> DirtyAreas)
```

AST · строки 3999–4012

```
4001 Если (IsNavigationSystemStatic())
4003   Возвращает false
4006 Если (const TSharedPtr<FNavigationElement> NavigationElement = Repository ? Repository->GetMutableNavigationElementForHandle(Handle) : nullptr)
4008   Вызывает NavigationElement->SetBounds(NewBounds)
4011 Возвращает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).UpdateNavOctreeElementBounds(Handle, NewBounds, DirtyAreas)
```

<a id="sym-1482940"></a>

## UNavigationSystemV1::ReplaceAreaInOctreeData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4014 · function

```
bool UNavigationSystemV1::ReplaceAreaInOctreeData(const FNavigationElementHandle Handle,const TSubclassOf<UNavArea> OldArea,const TSubclassOf<UNavArea> NewArea,const bool bReplaceChildClasses)
```

AST · строки 4014–4022

```
4016 Если (IsNavigationSystemStatic())
4018   Возвращает false
4021 Возвращает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).ReplaceAreaInOctreeData(Handle, OldArea, NewArea, bReplaceChildClasses)
```

<a id="sym-1482941"></a>

## UNavigationSystemV1::OnComponentRegistered

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4024 · function

```
void UNavigationSystemV1::OnComponentRegistered(UActorComponent * Comp)
```

Передаёт управление RegisterComponentToNavOctree с аргументами Comp. Сам вызов записан как отдельная инструкция.

AST · строки 4024–4027

```
4026 Вызывает RegisterComponentToNavOctree(Comp)
```

<a id="sym-1482942"></a>

## UNavigationSystemV1::OnComponentUnregistered

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4029 · function

```
void UNavigationSystemV1::OnComponentUnregistered(UActorComponent * Comp)
```

Передаёт управление UnregisterComponentToNavOctree с аргументами Comp. Сам вызов записан как отдельная инструкция.

AST · строки 4029–4032

```
4031 Вызывает UnregisterComponentToNavOctree(Comp)
```

<a id="sym-1482943"></a>

## UNavigationSystemV1::RegisterComponent

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4034 · function

```
void UNavigationSystemV1::RegisterComponent(UActorComponent * Comp)
```

Передаёт управление RegisterComponentToNavOctree с аргументами Comp. Сам вызов записан как отдельная инструкция.

AST · строки 4034–4037

```
4036 Вызывает RegisterComponentToNavOctree(Comp)
```

<a id="sym-1482944"></a>

## UNavigationSystemV1::UnregisterComponent

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4039 · function

```
void UNavigationSystemV1::UnregisterComponent(UActorComponent * Comp)
```

Передаёт управление UnregisterComponentToNavOctree с аргументами Comp. Сам вызов записан как отдельная инструкция.

AST · строки 4039–4042

```
4041 Вызывает UnregisterComponentToNavOctree(Comp)
```

<a id="sym-1482945"></a>

## UNavigationSystemV1::OnActorRegistered

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4044 · function

```
void UNavigationSystemV1::OnActorRegistered(AActor * Actor)
```

AST · строки 4044–4074

```
4046 Если (IsNavigationSystemStatic())
4048   Завершает вызов без значения
4051 Если (const INavRelevantInterface* NavInterface = Cast<INavRelevantInterface>(Actor))
4053   Вызывает RegisterNavRelevantObjectStatic(*NavInterface, *Actor)
4056 Если (UE::Navigation::Private::bComponentShouldWaitForActorToRegister)
4058   Вызывает checkf(Actor && Actor->HasActorRegisteredAllComponents() , TEXT("Actor is expected to be valid and all its components registered."))
4062   Вызывает UpdateNavOctreeBounds(Actor)
4066   Перебор — for (UActorComponent* Component : Actor->GetComponents())
4068     Если (Component && Component->IsRegistered())
4070       Вызывает FNavigationSystem::OnComponentRegistered(*Component)
```

<a id="sym-1482946"></a>

## UNavigationSystemV1::OnActorUnregistered

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4076 · function

```
void UNavigationSystemV1::OnActorUnregistered(AActor * Actor)
```

AST · строки 4076–4087

```
4078 Если (IsNavigationSystemStatic())
4080   Завершает вызов без значения
4083 Если (Actor)
4085   Вызывает UnregisterNavRelevantObjectStatic(*Actor)
```

<a id="sym-1482947"></a>

## UNavigationSystemV1::FindElementsInNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4089 · function

```
void UNavigationSystemV1::FindElementsInNavOctree(const FBox & QueryBox,const FNavigationOctreeFilter & Filter,TArray<FNavigationOctreeElement> & Elements)
```

AST · строки 4089–4092

```
4091 Вызывает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).FindElementsInNavOctree(QueryBox, Filter, Elements)
```

<a id="sym-1482948"></a>

## UNavigationSystemV1::ReleaseInitialBuildingLock

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4094 · function

```
void UNavigationSystemV1::ReleaseInitialBuildingLock()
```

Передаёт управление RemoveNavigationBuildLock с аргументами ENavigationBuildLock::InitialLock. Сам вызов записан как отдельная инструкция.

AST · строки 4094–4097

```
4096 Вызывает RemoveNavigationBuildLock(ENavigationBuildLock::InitialLock)
```

<a id="sym-1482949"></a>

## UNavigationSystemV1::InitializeLevelCollisions

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4099 · function

```
void UNavigationSystemV1::InitializeLevelCollisions()
```

AST · строки 4099–4122

```
4101 Если (IsNavigationSystemStatic())
4103   Записывает в bInitialLevelsAdded значение true
4104   Завершает вызов без значения
4107 Объявляет — UWorld* World = GetWorld();
4108 Если (!bInitialLevelsAdded && FNavigationSystem::GetCurrent<UNavigationSystemV1>(World) == this)
4111   Объявляет — const auto& Levels = World->GetLevels();
4112   Перебор — for (ULevel* Level : Levels)
4114     Если (Level->bIsVisible)
4116       Вызывает AddLevelCollisionToOctree(Level)
4120   Записывает в bInitialLevelsAdded значение true
```

<a id="sym-1482950"></a>

## UNavigationSystemV1::UpdateLevelCollision

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4125 · function

```
void UNavigationSystemV1::UpdateLevelCollision(ULevel * InLevel)
```

AST · строки 4125–4133

```
4127 Если (InLevel != nullptr)
4129   Объявляет — UWorld* World = GetWorld();
4130   Вызывает OnLevelRemovedFromWorld(InLevel, World)
4131   Вызывает OnLevelAddedToWorld(InLevel, World)
```

<a id="sym-1482951"></a>

## UNavigationSystemV1::OnNavigationBoundsUpdated

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4136 · function

```
void UNavigationSystemV1::OnNavigationBoundsUpdated(ANavMeshBoundsVolume * NavVolume)
```

AST · строки 4136–4161

```
4138 Если (NavVolume == nullptr || IsNavigationSystemStatic())
4140   Завершает вызов без значения
4143 Объявляет — FNavigationBoundsUpdateRequest UpdateRequest;
4144 Записывает в UpdateRequest.NavBounds.UniqueID значение NavVolume->GetUniqueID()
4145 Записывает в UpdateRequest.NavBounds.AreaBox значение NavVolume->GetComponentsBoundingBox(true)
4146 Записывает в UpdateRequest.NavBounds.Level значение NavVolume->GetLevel()
4147 Записывает в UpdateRequest.NavBounds.SupportedAgents значение NavVolume->SupportedAgents
4149 Если (UpdateRequest.NavBounds.AreaBox.IsValid)
4151   Записывает в UpdateRequest.UpdateRequest значение FNavigationBoundsUpdateRequest::Updated
4153 Иначе
4156   Записывает в UpdateRequest.UpdateRequest значение FNavigationBoundsUpdateRequest::Removed
4159 Вызывает CheckToLimitNavigationBoundsToLoadedRegions(UpdateRequest.NavBounds)
4160 Вызывает AddNavigationBoundsUpdateRequest(UpdateRequest)
```

<a id="sym-1482952"></a>

## UNavigationSystemV1::OnNavigationBoundsAdded

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4163 · function

```
void UNavigationSystemV1::OnNavigationBoundsAdded(ANavMeshBoundsVolume * NavVolume)
```

AST · строки 4163–4180

```
4165 Если (NavVolume == nullptr || IsNavigationSystemStatic())
4167   Завершает вызов без значения
4170 Объявляет — FNavigationBoundsUpdateRequest UpdateRequest;
4171 Записывает в UpdateRequest.NavBounds.UniqueID значение NavVolume->GetUniqueID()
4172 Записывает в UpdateRequest.NavBounds.AreaBox значение NavVolume->GetComponentsBoundingBox(true)
4173 Записывает в UpdateRequest.NavBounds.Level значение NavVolume->GetLevel()
4174 Записывает в UpdateRequest.NavBounds.SupportedAgents значение NavVolume->SupportedAgents
4176 Записывает в UpdateRequest.UpdateRequest значение FNavigationBoundsUpdateRequest::Added
4178 Вызывает CheckToLimitNavigationBoundsToLoadedRegions(UpdateRequest.NavBounds)
4179 Вызывает AddNavigationBoundsUpdateRequest(UpdateRequest)
```

<a id="sym-1482953"></a>

## UNavigationSystemV1::OnNavigationBoundsRemoved

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4182 · function

```
void UNavigationSystemV1::OnNavigationBoundsRemoved(ANavMeshBoundsVolume * NavVolume)
```

AST · строки 4182–4199

```
4184 Если (NavVolume == nullptr || IsNavigationSystemStatic())
4186   Завершает вызов без значения
4189 Объявляет — FNavigationBoundsUpdateRequest UpdateRequest;
4190 Записывает в UpdateRequest.NavBounds.UniqueID значение NavVolume->GetUniqueID()
4191 Записывает в UpdateRequest.NavBounds.AreaBox значение NavVolume->GetComponentsBoundingBox(true)
4192 Записывает в UpdateRequest.NavBounds.Level значение NavVolume->GetLevel()
4193 Записывает в UpdateRequest.NavBounds.SupportedAgents значение NavVolume->SupportedAgents
4195 Записывает в UpdateRequest.UpdateRequest значение FNavigationBoundsUpdateRequest::Removed
4197 Вызывает CheckToLimitNavigationBoundsToLoadedRegions(UpdateRequest.NavBounds)
4198 Вызывает AddNavigationBoundsUpdateRequest(UpdateRequest)
```

<a id="sym-1482954"></a>

## UNavigationSystemV1::CheckToLimitNavigationBoundsToLoadedRegions

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4201 · function

```
void UNavigationSystemV1::CheckToLimitNavigationBoundsToLoadedRegions(FNavigationBounds & OutBounds) const
```

AST · строки 4201–4259

```
4203 Ветка препроцессора — #if WITH_EDITOR && WITH_RECAST
4205   Объявляет — bool bAnyWorldPartitionedNavMeshes = false;
4206   Перебор — for (const TObjectPtr<ANavigationData>& NavData : NavDataSet)
4208     Объявляет — const ARecastNavMesh* RecastNavMesh = Cast<ARecastNavMesh>(NavData);
4209     Если (RecastNavMesh && RecastNavMesh->bIsWorldPartitioned)
4211       Записывает в bAnyWorldPartitionedNavMeshes значение true
4212       Выходит из ближайшего цикла или switch — break;
4217   Если (!bAnyWorldPartitionedNavMeshes)
4219     Завершает вызов без значения
4223   Объявляет — const UWorld* World = MainNavData->GetWorld();
4224   Если (!World || World->WorldType != EWorldType::Editor)
4226     Завершает вызов без значения
4230   Объявляет — const UWorldPartition* WorldPartition = World->GetWorldPartition();
4231   Если (!WorldPartition)
4233     Завершает вызов без значения
4237   Объявляет — const TArray<FBox> LoadedWorldPartitionRegions = WorldPartition->GetUserLoadedEditorRegions();
4240   Объявляет — TArray<FBox> OverlapRegions;
4241   Перебор — for (const FBox& LoadedWorldPartitionRegion : LoadedWorldPartitionRegions)
4243     Если (OutBounds.AreaBox.Intersect(LoadedWorldPartitionRegion))
4245       Вызывает OverlapRegions.Add(OutBounds.AreaBox.Overlap(LoadedWorldPartitionRegion))
4250   Если (!OverlapRegions.IsEmpty())
4252     Записывает в OutBounds.AreaBox значение FBox(ForceInitToZero)
4253     Перебор — for (const FBox& OverlapRegion : OverlapRegions)
4255       Обновляет OutBounds.AreaBox операцией += с OverlapRegion
```

<a id="sym-1482955"></a>

## UNavigationSystemV1::AddNavigationBoundsUpdateRequest

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4261 · function

```
void UNavigationSystemV1::AddNavigationBoundsUpdateRequest(const FNavigationBoundsUpdateRequest & UpdateRequest)
```

AST · строки 4261–4299

```
4263 Вызывает UE_LOGF(LogNavigation, Verbose, "%s Update request: %i", __FUNCTION__, UpdateRequest.UpdateRequest)
4265 Объявляет — const int32 ExistingIdx = PendingNavBoundsUpdates.IndexOfByPredicate([&](const FNavigationBoundsUpdateRequest& Element) { return UpdateRequest.NavBounds.UniqueID == Element.NavBounds.UniqueID; });
4269 Если (ExistingIdx != INDEX_NONE)
4273   Объявляет — bool bCanCancelUpdate = false;
4274   Если (PendingNavBoundsUpdates[ExistingIdx].UpdateRequest == FNavigationBoundsUpdateRequest::Removed && UpdateRequest.UpdateRequest == FNavigationBoundsUpdateRequest::Added)
4276     Цикл — for (TSet<FNavigationBounds>::TConstIterator It(RegisteredNavBounds); It; ++It)
4278       Если (*It == UpdateRequest.NavBounds)
4280         Записывает в bCanCancelUpdate значение true
4281         Выходит из ближайшего цикла или switch — break;
4285   Если (bCanCancelUpdate)
4287     Вызывает PendingNavBoundsUpdates.RemoveAt(ExistingIdx)
4289   Иначе
4292     Записывает в PendingNavBoundsUpdates[ExistingIdx] значение UpdateRequest
4295 Иначе
4297   Вызывает PendingNavBoundsUpdates.Add(UpdateRequest)
```

<a id="sym-1482956"></a>

## UNavigationSystemV1::AddNavigationBoundsUpdateRequest::__anon41b1c7ac2c02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4265 · function

```
UNavigationSystemV1::AddNavigationBoundsUpdateRequest::__anon41b1c7ac2c02(const FNavigationBoundsUpdateRequest& Element)
```

Лямбда AST · строки 4265–4267

```
4265 Захват лямбды — [&]
4266 Возвращает UpdateRequest.NavBounds.UniqueID == Element.NavBounds.UniqueID
```

<a id="sym-1482957"></a>

## UNavigationSystemV1::PerformNavigationBoundsUpdate

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4301 · function

```
void UNavigationSystemV1::PerformNavigationBoundsUpdate(const TArray<FNavigationBoundsUpdateRequest> & UpdateRequests)
```

AST · строки 4301–4393

```
4309 Объявляет — TArray<FBox> UpdatedAreas;
4310 Перебор — for (const FNavigationBoundsUpdateRequest& Request : UpdateRequests)
4312   Объявляет — FSetElementId ExistingElementId = RegisteredNavBounds.FindId(Request.NavBounds);
4314   Выбор ветви — switch (Request.UpdateRequest)
4316     Ветка FNavigationBoundsUpdateRequest::Removed
4318       Если (ExistingElementId.IsValidId())
4320         Вызывает UE_LOGF(LogNavigation, Log, "%s Remove bounds %ls", __FUNCTION__, *RegisteredNavBounds[ExistingElementId].AreaBox.ToCompactString())
4321         Вызывает UpdatedAreas.Add(RegisteredNavBounds[ExistingElementId].AreaBox)
4322         Вызывает RegisteredNavBounds.Remove(ExistingElementId)
4325       Выходит из ближайшего цикла или switch — break;
4327     Ветка FNavigationBoundsUpdateRequest::Added
4328     Ветка FNavigationBoundsUpdateRequest::Updated
4330       Если (ExistingElementId.IsValidId())
4332         Вызывает UE_LOGF(LogNavigation, Log, "%s Update bounds %ls", __FUNCTION__, *RegisteredNavBounds[ExistingElementId].AreaBox.ToCompactString())
4333         Объявляет — const FBox ExistingBox = RegisteredNavBounds[ExistingElementId].AreaBox;
4334         Объявляет — const bool bSameArea = (Request.NavBounds.AreaBox == ExistingBox);
4335         Если (!bSameArea)
4337           Вызывает UpdatedAreas.Add(ExistingBox)
4341         Записывает в RegisteredNavBounds[ExistingElementId] значение Request.NavBounds
4343       Иначе
4345         Вызывает UE_LOGF(LogNavigation, Log, "%s Add bounds %ls", __FUNCTION__, *Request.NavBounds.AreaBox.ToCompactString())
4346         Вызывает AddNavigationBounds(Request.NavBounds)
4349       Вызывает UpdatedAreas.Add(Request.NavBounds.AreaBox)
4352       Выходит из ближайшего цикла или switch — break;
4356 Если (UpdatedAreas.Num())
4358   Перебор — for (ANavigationData* NavData : NavDataSet)
4360     Если (NavData)
4362       Вызывает NavData->OnNavigationBoundsChanged()
4367 Если (!IsNavigationBuildingLocked())
4370   Вызывает AddDirtyAreas(UpdatedAreas, ENavigationDirtyFlag::All | ENavigationDirtyFlag::NavigationBounds, "Navigation bounds update")
4376 Если (NavDataSet.Num() == 0)
4380   Если (NavDataRegistrationQueue.Num() > 0)
4382     Вызывает ProcessRegistrationCandidates()
4385   Если (NavDataSet.Num() == 0 && bAutoCreateNavigationData == true)
4387     Вызывает SpawnMissingNavigationData()
4388     Вызывает ProcessRegistrationCandidates()
4391   Вызывает ConditionalPopulateNavOctree()
```

<a id="sym-1482958"></a>

## UNavigationSystemV1::AddNavigationBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4395 · function

```
void UNavigationSystemV1::AddNavigationBounds(const FNavigationBounds & NewBounds)
```

Передаёт управление RegisteredNavBounds.Add с аргументами NewBounds. Сам вызов записан как отдельная инструкция.

AST · строки 4395–4398

```
4397 Вызывает RegisteredNavBounds.Add(NewBounds)
```

<a id="sym-1482959"></a>

## UNavigationSystemV1::GatherNavigationBounds

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4400 · function

```
void UNavigationSystemV1::GatherNavigationBounds()
```

AST · строки 4400–4420

```
4403 Вызывает RegisteredNavBounds.Empty()
4404 Цикл — for (TActorIterator<ANavMeshBoundsVolume> It(GetWorld()); It; ++It)
4408   Объявляет — const ANavMeshBoundsVolume* V = (*It);
4409   Если (IsValid(V) && V->HasActorRegisteredAllComponents())
4411     Объявляет — FNavigationBounds NavBounds;
4412     Записывает в NavBounds.UniqueID значение V->GetUniqueID()
4413     Записывает в NavBounds.AreaBox значение V->GetComponentsBoundingBox(true)
4414     Записывает в NavBounds.Level значение V->GetLevel()
4415     Записывает в NavBounds.SupportedAgents значение V->SupportedAgents
4417     Вызывает AddNavigationBounds(NavBounds)
```

<a id="sym-1482960"></a>

## UNavigationSystemV1::GetInvokerSeedLocations

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4422 · function

```
void UNavigationSystemV1::GetInvokerSeedLocations(const UWorld & InWorld,TArray<FVector,TInlineAllocator<32>> & OutSeedLocations)
```

AST · строки 4422–4439

```
4424 Цикл — for (FConstPlayerControllerIterator PlayerIt = InWorld.GetPlayerControllerIterator(); PlayerIt; ++PlayerIt)
4426   Объявляет — const APlayerController* PlayerController = PlayerIt->Get();
4427   Если (PlayerController)
4429     Если (PlayerController->GetPawn())
4431       Вызывает OutSeedLocations.Add(PlayerController->GetPawn()->GetActorLocation())
4433     Иначе
4433       Если (PlayerController->PlayerCameraManager)
4435         Вызывает OutSeedLocations.Add(PlayerController->PlayerCameraManager->GetCameraLocation())
```

<a id="sym-1482961"></a>

## UNavigationSystemV1::Build

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4441 · function

```
void UNavigationSystemV1::Build()
```

AST с фрагментами · строки 4441–4510

```
4443 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UNavigationSystemV1::Build)
4445 Вызывает UE_LOGF(LogNavigationDataBuild, Display, "UNavigationSystemV1::Build started...")
4447 Объявляет — UWorld* World = GetWorld();
4448 Если (!World)
4450   Вызывает UE_LOGF(LogNavigation, Error, "Unable to build navigation due to missing World pointer")
4451   Завершает вызов без значения
4454 Вызывает FNavigationSystem::DiscardNavigationDataChunks(*World)
4456 Объявляет — const bool bHasWork = IsThereAnywhereToBuildNavigation();
4457 Объявляет — const bool bLockedIgnoreEditor = (NavBuildingLockFlags & ~ENavigationBuildLock::NoUpdateInEditor) != 0;
4458 Если (!bHasWork || bLockedIgnoreEditor)
4460   Вызывает UE_LOGF(LogNavigation, Warning, "%s Navigation NOT building because navigation build is locked (flags: 0x%x).", __FUNCTION__, NavBuildingLockFlags)
4461   Завершает вызов без значения
4464 Объявляет — const double BuildStartTime = FPlatformTime::Seconds();
4466 Если (bAutoCreateNavigationData == true #if WITH_EDITOR || FNavigationSystem::IsEditorRunMode(OperationMode) #endif // WITH_EDITOR )
4472   Вызывает SpawnMissingNavigationData()
4476 Вызывает ProcessRegistrationCandidates()
4480 Если (bGenerateNavigationOnlyAroundNavigationInvokers)
4482   Вызывает UpdateInvokers()
4485 Если (BuildBounds.IsValid)
4488   Вызывает DirtyTilesInBuildBounds()
4492 Вызывает RebuildAll()
4495 Перебор — for (ANavigationData* NavData : NavDataSet)
4497   Если (NavData)
4499     Вызывает NavData->EnsureBuildCompletion()
4503 Ветка препроцессора — #if !UE_BUILD_SHIPPING
4505   Записывает в DefaultDirtyAreasController.bDirtyAreasReportedWhileAccumulationLocked значение false
4508 Вызывает UE_LOGF(LogNavigationDataBuild, Display, "UNavigationSystemV1::Build total execution time: %.2fs", float(FPlatformTime::Seconds() - BuildStartTime))
4509 Вызывает UE_LOGF(LogNavigation, Display, "UNavigationSystemV1::Build total execution time: %.5fs", float(FPlatformTime::Seconds() - BuildStartTime))
```

<a id="sym-1482962"></a>

## UNavigationSystemV1::CancelBuild

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4512 · function

```
void UNavigationSystemV1::CancelBuild()
```

AST · строки 4512–4524

```
4514 Перебор — for (ANavigationData* NavData : NavDataSet)
4516   Если (NavData)
4518     Если (NavData->GetGenerator())
4520       Вызывает NavData->GetGenerator()->CancelBuild()
```

<a id="sym-1482963"></a>

## UNavigationSystemV1::SpawnMissingNavigationData

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4526 · function

```
void UNavigationSystemV1::SpawnMissingNavigationData()
```

AST · строки 4526–4556

```
4528 Объявляет — const int32 AllSupportedAgentsCount = SupportedAgents.Num();
4529 Вызывает check(AllSupportedAgentsCount >= 0)
4530 Объявляет — int32 ValidSupportedAgentsCount = 0;
4531 Цикл — for (int32 AgentIndex = 0; AgentIndex < AllSupportedAgentsCount; ++AgentIndex)
4533   Если (SupportedAgentsMask.Contains(AgentIndex))
4535     Операция — ++ValidSupportedAgentsCount
4540 Объявляет — TBitArray<> AlreadyInstantiated;
4541 Объявляет — uint8 NumberFound = 0;
4544 Записывает в NumberFound значение FillInstantiatedDataMask(AlreadyInstantiated)
4547 Если (NumberFound < ValidSupportedAgentsCount)
4549   Вызывает SpawnMissingNavigationDataInLevel(AlreadyInstantiated)
4552 Если (MainNavData == nullptr || MainNavData->IsPendingKillPending())
4554   Записывает в MainNavData значение GetDefaultNavDataInstance(FNavigationSystem::DontCreate)
```

<a id="sym-1482964"></a>

## UNavigationSystemV1::FillInstantiatedDataMask

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4558 · function

```
uint8 UNavigationSystemV1::FillInstantiatedDataMask(TBitArray<> & OutInstantiatedMask,ULevel * InLevel)
```

AST · строки 4558–4609

```
4560 Объявляет — int32 AllSupportedAgentsCount = SupportedAgents.Num();
4561 Вызывает OutInstantiatedMask.Init(false, AllSupportedAgentsCount)
4562 Объявляет — uint8 NumberFound = 0;
4564 Объявляет — auto SetMatchingAgentIndexFunc = [&](ANavigationData* Nav) { for (int32 AgentIndex = 0; AgentIndex < AllSupportedAgentsCount; ++AgentIndex) { if (OutInstantiatedMask[AgentIndex] == false && Nav->GetClass() == SupportedAgents[AgentIndex].GetNavDataClass<ANavigationData>() && Nav->DoesSupportAgent(SupportedAgents[AgentIndex]) == true) { OutInstantiatedMask[AgentIndex] = true; ++NumberFound; break; } } };
4578 Если (InLevel != nullptr)
4580   Перебор — for (AActor* Actor: InLevel->Actors)
4582     Если (ANavigationData* NavData = Cast<ANavigationData>(Actor))
4584       Вызывает SetMatchingAgentIndexFunc(NavData)
4585       Если (NumberFound >= AllSupportedAgentsCount)
4587         Выходит из ближайшего цикла или switch — break;
4592 Иначе
4594   Объявляет — UWorld* NavWorld = GetWorld();
4595   Цикл — for (TActorIterator<ANavigationData> It(NavWorld); It && NumberFound < AllSupportedAgentsCount; ++It)
4597     Объявляет — ANavigationData* Nav = (*It);
4598     Если (IsValid(Nav) // mz@todo the 'is level in' condition is temporary && (Nav->GetTypedOuter<UWorld>() == NavWorld || NavWorld->GetLevels().Contains(Nav->GetLevel())))
4603       Вызывает SetMatchingAgentIndexFunc(Nav)
4608 Возвращает NumberFound
```

<a id="sym-1482965"></a>

## UNavigationSystemV1::FillInstantiatedDataMask::__anon41b1c7ac2d02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4564 · function

```
UNavigationSystemV1::FillInstantiatedDataMask::__anon41b1c7ac2d02(ANavigationData* Nav)
```

Лямбда AST · строки 4564–4576

```
4564 Захват лямбды — [&]
4565 Цикл — for (int32 AgentIndex = 0; AgentIndex < AllSupportedAgentsCount; ++AgentIndex)
4567   Если (OutInstantiatedMask[AgentIndex] == false && Nav->GetClass() == SupportedAgents[AgentIndex].GetNavDataClass<ANavigationData>() && Nav->DoesSupportAgent(SupportedAgents[AgentIndex]) == true)
4571     Записывает в OutInstantiatedMask[AgentIndex] значение true
4572     Операция — ++NumberFound
4573     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1482966"></a>

## UNavigationSystemV1::SpawnMissingNavigationDataInLevel

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4611 · function

```
void UNavigationSystemV1::SpawnMissingNavigationDataInLevel(const TBitArray<> & InInstantiatedMask,ULevel * InLevel)
```

AST · строки 4611–4687

```
4613 Объявляет — UWorld* NavWorld = GetWorld();
4615 Вызывает UE_LOGF(LogNavigation, Verbose, "%s Level: %ls, OuterWorld: %ls", __FUNCTION__, *GetNameSafe(InLevel), *GetNameSafe(NavWorld))
4617 Вызывает ensure(SupportedAgents.Num() == InInstantiatedMask.Num())
4618 Объявляет — int32 AllSupportedAgentsCount = InInstantiatedMask.Num();
4620 Цикл — for (int32 AgentIndex = 0; AgentIndex < AllSupportedAgentsCount; ++AgentIndex)
4622   Объявляет — const FNavDataConfig& NavConfig = SupportedAgents[AgentIndex];
4624   Если (InInstantiatedMask[AgentIndex] == false && SupportedAgentsMask.Contains(AgentIndex) && NavConfig.GetNavDataClass<ANavigationData>() != nullptr)
4628     Вызывает UE_LOGF(LogNavigation, Verbose, "%s   AgentIndex: %i is supported. NavConfig name: %ls.", __FUNCTION__, AgentIndex, *NavConfig.Name.ToString())
4630     Объявляет — const ANavigationData* NavDataCDO = NavConfig.GetNavDataClass<ANavigationData>()->GetDefaultObject<ANavigationData>();
4631     Если (NavDataCDO == nullptr || !NavDataCDO->CanSpawnOnRebuild())
4633       Переходит к следующей итерации — continue;
4636     Если (NavWorld->WorldType != EWorldType::Editor && NavDataCDO->GetRuntimeGenerationMode() == ERuntimeGenerationType::Static)
4640       Если (!IsThereAnywhereToBuildNavigation())
4642         Вызывает UE_LOGF(LogNavigation, Log, "Not spawning navigation data for %ls since indicated NavigationData type is not configured for dynamic generation", *NavConfig.Name.ToString())
4644         Переходит к следующей итерации — continue;
4649     Объявляет — const bool bIsWaitingForRegistration = NavDataRegistrationQueue.ContainsByPredicate([&NavConfig](const TObjectPtr<ANavigationData>& NavData) { return NavData->GetConfig().Name == NavConfig.Name; });
4654     Если (bIsWaitingForRegistration)
4656       Вызывает UE_LOGF(LogNavigation, Verbose, "%s   Skipping %ls already waiting for registration.", __FUNCTION__, *NavConfig.Name.ToString())
4657       Переходит к следующей итерации — continue;
4663     Если (NavWorld->IsGameWorld() && NavDataCDO->GetRuntimeGenerationMode() == ERuntimeGenerationType::Static)
4665       Вызывает UE_LOGF(LogNavigation, Warning, "SpawnMissingNavigationData: No saved navigation data found for '%ls' in level '%ls'. " "Spawning and rebuilding at runtime to recover - this has a performance cost. " "Rebuild navigation and resave the level to fix this.", *NavConfig.Name.ToString(), *GetNameSafe(InLevel ? InLevel : NavWorld->PersistentLevel.Get()))
4670     Объявляет — ANavigationData* Instance = CreateNavigationDataInstanceInLevel(NavConfig, InLevel);
4671     Если (Instance)
4675       Если (NavWorld->IsGameWorld() && Instance->GetRuntimeGenerationMode() == ERuntimeGenerationType::Static)
4677         Вызывает Instance->MarkRequiresInitialRebuild()
4679       Вызывает RequestRegistrationDeferred(*Instance)
4681     Иначе
4683       Вызывает UE_LOGF(LogNavigation, Warning, "%s   Was not able to create navigation data for SupportedAgent[%d]: %ls", __FUNCTION__, AgentIndex, *NavConfig.Name.ToString())
```

<a id="sym-1482967"></a>

## UNavigationSystemV1::SpawnMissingNavigationDataInLevel::__anon41b1c7ac2e02

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4650 · function

```
UNavigationSystemV1::SpawnMissingNavigationDataInLevel::__anon41b1c7ac2e02(const TObjectPtr<ANavigationData>& NavData)
```

Лямбда AST · строки 4650–4652

```
4649 Захват лямбды — [&NavConfig]
4651 Возвращает NavData->GetConfig().Name == NavConfig.Name
```

<a id="sym-1482968"></a>

## UNavigationSystemV1::CreateNavigationDataInstanceInLevel

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4689 · function

```
ANavigationData * UNavigationSystemV1::CreateNavigationDataInstanceInLevel(const FNavDataConfig & NavConfig,ULevel * SpawnLevel)
```

AST · строки 4689–4771

```
4691 Объявляет — UWorld* World = GetWorld();
4692 Вызывает check(World)
4694 Объявляет — const int32 NavSupportedAgents = GetSupportedAgentIndex(NavConfig);
4698 Если (NavSupportedAgents == INDEX_NONE && NavConfig.GetNavDataClass<AAbstractNavData>() == nullptr)
4701   Вызывает UE_LOGF(LogNavigation, Warning, "Unable to create NavigationData instance for config \'%ls\' as this agent is not supported by current NavigationSystem instance" , *NavConfig.GetDescription())
4703   Возвращает nullptr
4706 Объявляет — FActorSpawnParameters SpawnInfo;
4707 Записывает в SpawnInfo.OverrideLevel значение SpawnLevel
4708 Если (bSpawnNavDataInNavBoundsLevel && SpawnLevel == nullptr && RegisteredNavBounds.Num() > 0)
4711   Перебор — for (const FNavigationBounds& Bounds : RegisteredNavBounds)
4713     Если (Bounds.SupportedAgents.Contains(NavSupportedAgents) && Bounds.Level.IsValid())
4715       Записывает в SpawnInfo.OverrideLevel значение Bounds.Level.Get()
4716       Выходит из ближайшего цикла или switch — break;
4720 Если (SpawnInfo.OverrideLevel == nullptr)
4722   Записывает в SpawnInfo.OverrideLevel значение World->PersistentLevel
4725 Объявляет — ANavigationData* Instance = World->SpawnActor<ANavigationData>(*NavConfig.GetNavDataClass<ANavigationData>(), SpawnInfo);
4727 Если (Instance != nullptr)
4729   Вызывает Instance->SetConfig(NavConfig)
4730   Если (NavConfig.Name != NAME_None)
4732     Объявляет — FString StrName = FString::Printf(TEXT("%s-%s"), *(Instance->GetFName().GetPlainNameString()), *(NavConfig.Name.ToString()));
4735     Объявляет — UObject* ExistingObject = StaticFindObject(/*Class=*/ nullptr, Instance->GetOuter(), *StrName, EFindObjectFlags::ExactClass);
4736     Цикл с условием — while (ExistingObject != nullptr)
4738       Объявляет — ANavigationData* ExistingNavigationData = Cast<ANavigationData>(ExistingObject);
4739       Если (ExistingNavigationData)
4741         Вызывает UnregisterNavData(ExistingNavigationData)
4745       Вызывает ExistingObject->Rename(nullptr, nullptr, REN_DontCreateRedirectors | REN_ForceGlobalUnique | REN_DoNotDirty | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
4748       Записывает в ExistingObject значение StaticFindObject(/*Class=*/ nullptr, Instance->GetOuter(), *StrName, EFindObjectFlags::ExactClass)
4752     Вызывает Instance->Rename(*StrName, nullptr, REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
4753     Ветка препроцессора — #if WITH_EDITOR
4754       Если (World->WorldType == EWorldType::Editor)
4756         Объявляет — FString ActorLabel = StrName;
4757         Если (Instance->IsPackageExternal())
4760           Записывает в ActorLabel значение FString::Printf(TEXT("%s-%s"), *(Instance->GetClass()->GetFName().GetPlainNameString()), *(NavConfig.Name.ToString()))
4763         Объявляет — constexpr bool bMarkDirty = false;
4764         Вызывает Instance->SetActorLabel(ActorLabel, bMarkDirty)
4770 Возвращает Instance
```

<a id="sym-1482969"></a>

## UNavigationSystemV1::OnPIEStart

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4773 · function

```
void UNavigationSystemV1::OnPIEStart()
```

AST · строки 4773–4783

```
4775 Записывает в bIsPIEActive значение true
4777 Объявляет — const UWorld* MyWorld = GetWorld();
4778 Если (MyWorld && !MyWorld->IsGameWorld())
4780   Записывает в bAsyncBuildPaused значение true
4781   Вызывает AddNavigationBuildLock(ENavigationBuildLock::NoUpdateInPIE)
```

<a id="sym-1482970"></a>

## UNavigationSystemV1::OnPIEEnd

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4785 · function

```
void UNavigationSystemV1::OnPIEEnd()
```

AST · строки 4785–4796

```
4787 Записывает в bIsPIEActive значение false
4788 Объявляет — const UWorld* MyWorld = GetWorld();
4789 Если (MyWorld && !MyWorld->IsGameWorld())
4791   Записывает в bAsyncBuildPaused значение false
4794   Вызывает RemoveNavigationBuildLock(ENavigationBuildLock::NoUpdateInPIE, ELockRemovalRebuildAction::NoRebuild)
```

<a id="sym-1482971"></a>

## UNavigationSystemV1::AddNavigationBuildLock

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4798 · function

```
void UNavigationSystemV1::AddNavigationBuildLock(uint8 Flags)
```

AST · строки 4798–4812

```
4800 Объявляет — const bool bWasLocked = IsNavigationBuildingLocked();
4802 Обновляет NavBuildingLockFlags операцией |= с Flags
4804 Объявляет — const bool bIsLocked = IsNavigationBuildingLocked();
4805 Вызывает UE_LOGF(LogNavigation, Verbose, "UNavigationSystemV1::AddNavigationBuildLock WasLocked=%ls IsLocked=%ls (flags: 0x%x)", *LexToString(bWasLocked), *LexToString(bIsLocked), NavBuildingLockFlags)
4808 Если (!bWasLocked && bIsLocked)
4810   Вызывает DefaultDirtyAreasController.OnNavigationBuildLocked()
```

<a id="sym-1482972"></a>

## UNavigationSystemV1::RemoveNavigationBuildLock

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4814 · function

```
void UNavigationSystemV1::RemoveNavigationBuildLock(uint8 Flags,const ELockRemovalRebuildAction RebuildAction)
```

AST · строки 4814–4836

```
4816 Объявляет — const bool bWasLocked = IsNavigationBuildingLocked();
4818 Обновляет NavBuildingLockFlags операцией &= с ~Flags
4820 Объявляет — const bool bIsLocked = IsNavigationBuildingLocked();
4821 Вызывает UE_LOGF(LogNavigation, Verbose, "UNavigationSystemV1::RemoveNavigationBuildLock WasLocked=%ls IsLocked=%ls (flags: 0x%x)", *LexToString(bWasLocked), *LexToString(bIsLocked), NavBuildingLockFlags)
4823 Если (bWasLocked && !bIsLocked)
4825   Вызывает DefaultDirtyAreasController.OnNavigationBuildUnlocked()
4827   Объявляет — const bool bRebuild = (RebuildAction == ELockRemovalRebuildAction::RebuildIfNotInEditor && !FNavigationSystem::IsEditorRunMode(OperationMode)) || (RebuildAction == ELockRemovalRebuildAction::Rebuild);
4831   Если (bRebuild)
4833     Вызывает RebuildAll()
```

<a id="sym-1482973"></a>

## UNavigationSystemV1::SetNavigationOctreeLock

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4838 · function

```
void UNavigationSystemV1::SetNavigationOctreeLock(bool bLock)
```

AST · строки 4838–4843

```
4840 Вызывает UE_LOGF(LogNavigation, Verbose, "UNavigationSystemV1::SetNavigationOctreeLock IsLocked=%ls", *LexToString(bLock))
4842 Вызывает DefaultOctreeController.SetNavigationOctreeLock(bLock)
```

<a id="sym-1482974"></a>

## UNavigationSystemV1::RebuildAll

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4846 · function

```
void UNavigationSystemV1::RebuildAll(bool bIsLoadTime)
```

AST · строки 4846–4879

```
4848 Вызывает UE_LOGF(LogNavigation, Verbose, "UNavigationSystemV1::RebuildAll")
4850 Объявляет — const bool bIsInGame = GetWorld()->IsGameWorld();
4852 Вызывает GatherNavigationBounds()
4854 Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); ++NavDataIndex)
4856   Объявляет — ANavigationData* NavData = NavDataSet[NavDataIndex];
4858   Если (NavData)
4860     Объявляет — const bool bShouldRebuildAll = (!bIsLoadTime || NavData->NeedsRebuildOnLoad()) && (!bIsInGame || NavData->SupportsRuntimeGeneration()) && (BuildBounds.IsValid == 0);
4861     Если (bShouldRebuildAll)
4863       Вызывает UE_LOGF(LogNavigationDataBuild, Display, "   RebuildAll building NavData:  %ls.", *NavData->GetConfig().GetDescription())
4864       Вызывает UE_LOGF(LogNavigationDataBuild, Verbose, "   RebuildAll bIsLoadTime=%ls, NavData->NeedsRebuildOnLoad()=%ls, bIsInGame=%ls, NavData->SupportsRuntimeGeneration()=%ls, BuildBounds.IsValid=%ls", *LexToString(bIsLoadTime), *LexToString(NavData->NeedsRebuildOnLoad()), *LexToString(bIsInGame), *LexToString(NavData->SupportsRuntimeGeneration()), *LexToString(BuildBounds.IsValid))
4867       Ветка препроцессора — #if WITH_EDITOR
4868         Вызывает NavData->SetIsBuildingOnLoad(bIsLoadTime)
4870       Вызывает NavData->RebuildAll()
4872     Иначе
4874       Вызывает UE_LOGF(LogNavigationDataBuild, Verbose, "   RebuildAll skipped.  bIsLoadTime=%ls, NavData->NeedsRebuildOnLoad()=%ls, bIsInGame=%ls, NavData->SupportsRuntimeGeneration()=%ls, BuildBounds.IsValid=%ls", *LexToString(bIsLoadTime), *LexToString(NavData->NeedsRebuildOnLoad()), *LexToString(bIsInGame), *LexToString(NavData->SupportsRuntimeGeneration()), *LexToString(BuildBounds.IsValid))
```

<a id="sym-1482975"></a>

## UNavigationSystemV1::RebuildDirtyAreas

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4881 · function

```
void UNavigationSystemV1::RebuildDirtyAreas(float DeltaSeconds)
```

AST · строки 4881–4887

```
4883 Вызывает SCOPE_CYCLE_COUNTER(STAT_Navigation_TickMarkDirty)
4884 Объявляет — UWorld* World = GetWorld();
4885 Объявляет — const bool bForceRebuilding = (World != nullptr) && (World->IsGameWorld() == false);
4886 Вызывает DefaultDirtyAreasController.Tick(DeltaSeconds, NavDataSet, bForceRebuilding)
```

<a id="sym-1482976"></a>

## UNavigationSystemV1::IsNavigationBuildInProgress

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4889 · function

```
bool UNavigationSystemV1::IsNavigationBuildInProgress()
```

AST · строки 4889–4911

```
4891 Объявляет — bool bRet = false;
4893 Если (NavDataSet.Num() == 0)
4897   Вызывает GetDefaultNavDataInstance(FNavigationSystem::DontCreate)
4900 Цикл — for (int32 NavDataIndex = 0; NavDataIndex < NavDataSet.Num(); ++NavDataIndex)
4902   Объявляет — ANavigationData* NavData = NavDataSet[NavDataIndex];
4903   Если (NavData != nullptr && NavData->GetGenerator() != nullptr && NavData->GetGenerator()->IsBuildInProgressCheckDirty() == true)
4905     Записывает в bRet значение true
4906     Выходит из ближайшего цикла или switch — break;
4910 Возвращает bRet
```

<a id="sym-1482977"></a>

## UNavigationSystemV1::OnNavigationGenerationFinished

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4913 · function

```
void UNavigationSystemV1::OnNavigationGenerationFinished(ANavigationData & NavData)
```

AST · строки 4913–4931

```
4915 Вызывает OnNavigationGenerationFinishedDelegate.Broadcast(&NavData)
4917 Ветка препроцессора — #if WITH_EDITOR
4918   Если (GetWorld()->IsGameWorld() == false)
4920     Если (DirtyNavDataPackageOnNavigationGenerationFinished())
4922       Вызывает NavData.MarkPackageDirty()
4925     Вызывает UE_LOGF(LogNavigationDataBuild, Verbose, "Navigation data generation finished for %ls (%ls).", *NavData.GetActorLabel(), *NavData.GetFullName())
4929   Вызывает NavData.SetIsBuildingOnLoad(false)
```

<a id="sym-1482978"></a>

## UNavigationSystemV1::GetNumRemainingBuildTasks

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4933 · function

```
int32 UNavigationSystemV1::GetNumRemainingBuildTasks() const
```

AST · строки 4933–4946

```
4935 Объявляет — int32 NumTasks = 0;
4937 Перебор — for (ANavigationData* NavData : NavDataSet)
4939   Если (NavData && NavData->GetGenerator())
4941     Обновляет NumTasks операцией += с NavData->GetGenerator()->GetNumRemaningBuildTasks()
4945 Возвращает NumTasks
```

<a id="sym-1482979"></a>

## UNavigationSystemV1::GetNumRunningBuildTasks

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4948 · function

```
int32 UNavigationSystemV1::GetNumRunningBuildTasks() const
```

AST · строки 4948–4961

```
4950 Объявляет — int32 NumTasks = 0;
4952 Перебор — for (ANavigationData* NavData : NavDataSet)
4954   Если (NavData && NavData->GetGenerator())
4956     Обновляет NumTasks операцией += с NavData->GetGenerator()->GetNumRunningBuildTasks()
4960 Возвращает NumTasks
```

<a id="sym-1482980"></a>

## UNavigationSystemV1::OnLevelAddedToWorld

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 4963 · function

```
void UNavigationSystemV1::OnLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

AST с фрагментами · строки 4963–5018

```
4965 Если ((InWorld != GetWorld()) || (InLevel == nullptr))
4967   Завершает вызов без значения
4970 Вызывает UE_LOGF(LogNavigation, Verbose, "%s Level: %ls, World: %ls", __FUNCTION__, *GetNameSafe(InLevel), *GetNameSafe(InWorld))
4972 Если ((IsNavigationSystemStatic() == false))
4974   Вызывает AddLevelCollisionToOctree(InLevel)
4977 Если (!InLevel->IsPersistentLevel())
4979   Перебор — for (ANavigationData* NavData : NavDataSet)
4981     Если (NavData)
4983       Вызывает NavData->OnStreamingLevelAdded(InLevel, InWorld)
4988 Ветка препроцессора — #if WITH_EDITOR
4989   Если (FNavigationSystem::IsEditorRunMode(OperationMode))
4995     Перебор — for (AActor* Actor : InLevel->Actors)
4997       Объявляет — ANavigationData* NavData = Cast<ANavigationData>(Actor);
4998       Если (NavData != nullptr && NavData->IsRegistered() == false)
5000         Вызывает RequestRegistrationDeferred(*NavData)
5004   Фрагмент с неоднозначным синтаксисом — else
5006 Если (OperationMode == FNavigationSystemRunMode::InvalidMode)
5011   Вызывает UE_LOGF(LogNavigation, Log, "%s won't process navigation data registration candidates until OperationMode is set. Waiting for OnWorldInitDone.", __FUNCTION__)
5013 Иначе
5013   Если (NavDataRegistrationQueue.Num() > 0)
5015     Вызывает UE_LOGF(LogNavigation, Log, "%s Calling ProcessRegistrationCandidates (level: %ls, world: %ls).", __FUNCTION__, *GetFullNameSafe(InLevel), *GetFullNameSafe(InWorld))
5016     Вызывает ProcessRegistrationCandidates()
```

<a id="sym-1482981"></a>

## UNavigationSystemV1::OnLevelRemovedFromWorld

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5020 · function

```
void UNavigationSystemV1::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 5020–5050

```
5022 Если ((InWorld == GetWorld()) && (InLevel != nullptr))
5024   Если (IsNavigationSystemStatic() == false)
5026     Вызывает RemoveLevelCollisionFromOctree(InLevel)
5029   Если (InLevel && !InLevel->IsPersistentLevel())
5031     Цикл — for (int32 DataIndex = NavDataSet.Num() - 1; DataIndex >= 0; --DataIndex)
5033       Объявляет — ANavigationData* NavData = NavDataSet[DataIndex];
5034       Если (NavData)
5036         Если (NavData->GetLevel() != InLevel)
5038           Вызывает NavData->OnStreamingLevelRemoved(InLevel, InWorld)
5040         Иначе
5043           Вызывает NavDataSet.RemoveAt(DataIndex, EAllowShrinking::No)
5044           Вызывает UnregisterNavData(NavData)
```

<a id="sym-1482982"></a>

## UNavigationSystemV1::AddLevelToOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5052 · function

```
void UNavigationSystemV1::AddLevelToOctree(ULevel & Level)
```

Передаёт управление AddLevelCollisionToOctree с аргументами &Level. Сам вызов записан как отдельная инструкция.

AST · строки 5052–5057

```
5056 Вызывает AddLevelCollisionToOctree(&Level)
```

<a id="sym-1482983"></a>

## UNavigationSystemV1::AddLevelCollisionToOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5059 · function

```
void UNavigationSystemV1::AddLevelCollisionToOctree(ULevel * Level)
```

AST · строки 5059–5065

```
5061 Если (Level)
5063   Вызывает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).AddLevelCollisionToOctree(*Level)
```

<a id="sym-1482984"></a>

## UNavigationSystemV1::RemoveLevelCollisionFromOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5067 · function

```
void UNavigationSystemV1::RemoveLevelCollisionFromOctree(ULevel * Level)
```

AST · строки 5067–5073

```
5069 Если (Level)
5071   Вызывает FNavigationDataHandler(DefaultOctreeController, DefaultDirtyAreasController).RemoveLevelCollisionFromOctree(*Level)
```

<a id="sym-1482985"></a>

## UNavigationSystemV1::OnPostLoadMap

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5075 · function

```
void UNavigationSystemV1::OnPostLoadMap(UWorld * LoadedWorld)
```

AST · строки 5075–5097

```
5077 Если (LoadedWorld != GetWorld())
5079   Завершает вызов без значения
5082 Вызывает UE_LOGF(LogNavigation, Verbose, "%s (Package: %ls)", __FUNCTION__, *GetNameSafe(LoadedWorld->GetOuter()))
5086 Объявляет — ANavigationData* NavData = GetDefaultNavDataInstance(FNavigationSystem::DontCreate);
5089 Если ( NavData == nullptr && bAutoCreateNavigationData && IsThereAnywhereToBuildNavigation() && (GetRuntimeGenerationType() != ERuntimeGenerationType::Static) )
5094   Записывает в NavData значение GetDefaultNavDataInstance(FNavigationSystem::Create)
5095   Вызывает UE_LOGF(LogNavigation, Verbose, "%s Created DefaultNavDataInstance %ls", __FUNCTION__, *GetNameSafe(NavData))
```

<a id="sym-1482986"></a>

## UNavigationSystemV1::OnMapOpened

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5100 · function

```
void UNavigationSystemV1::OnMapOpened(const FString & Filename,bool bAsTemplate)
```

AST · строки 5100–5155

```
5103 Перебор — for (TWeakObjectPtr<ANavigationData> NavigationDataPtr : NavigationDataToRemove)
5105   Если (NavigationDataPtr.IsValid())
5107     Объявляет — bool bIsUsingExternalActor = false;
5108     Если (const UWorld* World = GetWorld())
5110       Объявляет — const ULevel* Level = World->PersistentLevel;
5111       Записывает в bIsUsingExternalActor значение Level && Level->IsUsingExternalActors()
5114     Объявляет — UPackage* Package = nullptr;
5115     Объявляет — FString PackageName;
5116     Если (bIsUsingExternalActor)
5118       Записывает в Package значение NavigationDataPtr->GetPackage()
5119       Если (Package)
5121         Записывает в PackageName значение SourceControlHelpers::PackageFilename(Package)
5125     Вызывает UE_LOGF(LogNavigation, Verbose, "%s Destroying %ls because it failed to register.", __FUNCTION__, *NavigationDataPtr->GetFullName())
5126     Вызывает NavigationDataPtr->DestroyActor()
5128     Если (bIsUsingExternalActor && Package)
5130       Объявляет — bool bDeleted = false;
5132       Объявляет — FPackageSourceControlHelper PackageHelper;
5133       Если (PackageHelper.UseSourceControl())
5136         Записывает в bDeleted значение PackageHelper.Delete(Package)
5138       Иначе
5141         Если (!PackageName.IsEmpty())
5143           Записывает в bDeleted значение FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*PackageName)
5147       Если (bDeleted)
5149         Вызывает UE_LOGF(LogNavigation, Verbose, "%s File deleted (%ls).", __FUNCTION__, *PackageName)
5154 Вызывает NavigationDataToRemove.Reset()
```

<a id="sym-1482987"></a>

## UNavigationSystemV1::OnActorMoved

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5157 · function

```
void UNavigationSystemV1::OnActorMoved(AActor * Actor)
```

AST · строки 5157–5170

```
5159 Если (Cast<ANavMeshBoundsVolume>(Actor))
5161   Вызывает OnNavigationBoundsUpdated((ANavMeshBoundsVolume*)Actor)
5166 Иначе
5166   Если (Actor && Actor->HasActorRegisteredAllComponents())
5168     Вызывает UpdateActorAndComponentsInNavOctree(*Actor, /*bUpdateAttachedActors=*/true)
```

<a id="sym-1482988"></a>

## UNavigationSystemV1::OnNavigationDirtied

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5173 · function

```
void UNavigationSystemV1::OnNavigationDirtied(const FBox & Bounds)
```

Передаёт управление AddDirtyArea с аргументами Bounds, ENavigationDirtyFlag::All, "OnNavigationDirtied". Сам вызов записан как отдельная инструкция.

AST · строки 5173–5176

```
5175 Вызывает AddDirtyArea(Bounds, ENavigationDirtyFlag::All, "OnNavigationDirtied")
```

<a id="sym-1482989"></a>

## UNavigationSystemV1::OnReloadComplete

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5178 · function

```
void UNavigationSystemV1::OnReloadComplete(EReloadCompleteReason Reason)
```

AST · строки 5178–5189

```
5180 Если (RequiresNavOctree() && DefaultOctreeController.NavOctree.IsValid() == false)
5182   Вызывает ConditionalPopulateNavOctree()
5184   Если (bInitialBuildingLocked)
5186     Вызывает RemoveNavigationBuildLock(ENavigationBuildLock::InitialLock, ELockRemovalRebuildAction::RebuildIfNotInEditor)
```

<a id="sym-1482990"></a>

## UNavigationSystemV1::CleanUp

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5191 · function

```
void UNavigationSystemV1::CleanUp(FNavigationSystem::ECleanupMode Mode)
```

AST с фрагментами · строки 5191–5283

```
5193 Если (bCleanUpDone)
5195   Завершает вызов без значения
5198 Вызывает UE_LOGF(LogNavigation, Log, "UNavigationSystemV1::CleanUp")
5200 Ветка препроцессора — #if WITH_EDITOR
5201   Если (GIsEditor && GEngine)
5203     Вызывает FEditorDelegates::OnMapOpened.RemoveAll(this)
5205     Вызывает GEngine->OnActorMoved().RemoveAll(this)
5208   Вызывает UE_LOGF(LogNavigation, Verbose, "%s Removing functions from OnAssetPostCompileEvent delegate.", __FUNCTION__)
5209   Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().Remove(OnAssetPostCompileEventHandle)
5210   Вызывает OnAssetPostCompileEventHandle.Reset()
5211   Вызывает UnregisterDelayedUnlock()
5214 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
5215 Вызывает UNavigationSystemV1::NavigationDirtyEvent.RemoveAll(this)
5216 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
5217 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
5218 Вызывает FWorldDelegates::OnWorldBeginTearDown.RemoveAll(this)
5219 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5220   Вызывает FCoreDelegates::OnGetOnScreenMessages.RemoveAll(this)
5223 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.Remove(ReloadCompleteDelegateHandle)
5228 Цикл — for (int32 Idx = NavDataSet.Num() - 1; Idx >= 0; --Idx)
5230   Объявляет — ANavigationData* NavData = NavDataSet[Idx];
5231   Если (NavData)
5234     Если (NavData->IsRegistered())
5236       Вызывает UnregisterNavData(NavData)
5242     Вызывает NavData->CleanUp()
5246 Вызывает DestroyNavOctree()
5248 Вызывает SetCrowdManager(nullptr)
5250 Если (NavDataSet.Num())
5252   Вызывает UE_LOGF(LogNavigation, Error, "UNavigationSystemV1::CleanUp still has data in NavDataSet after unregister them all")
5253   Вызывает NavDataSet.Reset()
5256 Если (AgentToNavDataMap.Num())
5258   Вызывает UE_LOGF(LogNavigation, Error, "UNavigationSystemV1::CleanUp still has agents mapped to navigation data after clean up")
5259   Вызывает AgentToNavDataMap.Reset()
5262 Записывает в MainNavData значение nullptr
5264 Объявляет — const UWorld* MyWorld = (Mode == FNavigationSystem::ECleanupMode::CleanupWithWorld) ? GetWorld() : nullptr;
5265 Если (MyWorld)
5267   Если (bInitialSetupHasBeenPerformed)
5269     Вызывает UnregisterFromRepositoryDelegates()
5273   Если (MyWorld->WorldType == EWorldType::Game || MyWorld->WorldType == EWorldType::Editor)
5275     Вызывает UE_LOGF(LogNavLink, VeryVerbose, "Reset navlink id on cleanup.")
5276     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS INavLinkCustomInterface::ResetUniqueId();
5278     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5282 Записывает в bCleanUpDone значение true
```

<a id="sym-1482991"></a>

## UNavigationSystemV1::DestroyNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5285 · function

```
void UNavigationSystemV1::DestroyNavOctree()
```

Передаёт управление DefaultOctreeController.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5285–5288

```
5287 Вызывает DefaultOctreeController.Reset()
```

<a id="sym-1482992"></a>

## UNavigationSystemV1::RequiresNavOctree

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5290 · function

```
bool UNavigationSystemV1::RequiresNavOctree() const
```

AST · строки 5290–5310

```
5292 Объявляет — UWorld* World = GetWorld();
5293 Вызывает check(World)
5296 Если (!World->IsGameWorld())
5298   Возвращает true
5301 Перебор — for (ANavigationData* NavData : NavDataSet)
5303   Если (NavData && NavData->SupportsRuntimeGeneration())
5305     Возвращает true
5309 Возвращает false
```

<a id="sym-1482993"></a>

## UNavigationSystemV1::GetRuntimeGenerationType

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5312 · function

```
ERuntimeGenerationType UNavigationSystemV1::GetRuntimeGenerationType() const
```

AST · строки 5312–5334

```
5314 Объявляет — UWorld* World = GetWorld();
5315 Вызывает check(World)
5318 Если (!World->IsGameWorld())
5320   Возвращает ERuntimeGenerationType::Dynamic
5323 Объявляет — ERuntimeGenerationType RuntimeGenerationType = ERuntimeGenerationType::Static;
5325 Перебор — for (ANavigationData* NavData : NavDataSet)
5327   Если (NavData && NavData->GetRuntimeGenerationMode() > RuntimeGenerationType)
5329     Записывает в RuntimeGenerationType значение NavData->GetRuntimeGenerationMode()
5333 Возвращает RuntimeGenerationType
```

<a id="sym-1482994"></a>

## UNavigationSystemV1::DoesAnyNavDataSupportRuntimeGeneration

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5336 · function

```
bool UNavigationSystemV1::DoesAnyNavDataSupportRuntimeGeneration() const
```

AST · строки 5336–5355

```
5338 Объявляет — UWorld* World = GetWorld();
5339 Вызывает check(World)
5341 Если (!World->IsGameWorld())
5343   Возвращает true
5346 Перебор — for (ANavigationData* NavData : NavDataSet)
5348   Если (NavData && NavData->SupportsRuntimeGeneration())
5350     Возвращает true
5354 Возвращает false
```

<a id="sym-1482995"></a>

## UNavigationSystemV1::DoesAnyNavDataRequireGeometryStorage

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5357 · function

```
bool UNavigationSystemV1::DoesAnyNavDataRequireGeometryStorage() const
```

AST · строки 5357–5376

```
5359 Объявляет — UWorld* World = GetWorld();
5360 Вызывает check(World)
5362 Если (!World->IsGameWorld())
5364   Возвращает true
5367 Перебор — for (ANavigationData* NavData : NavDataSet)
5369   Если (NavData && (NavData->GetRuntimeGenerationMode() == ERuntimeGenerationType::Dynamic || NavData->RequiresInitialRebuild()))
5371     Возвращает true
5375 Возвращает false
```

<a id="sym-1482996"></a>

## UNavigationSystemV1::LogNavDataRegistrationResult

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5379 · function

```
void UNavigationSystemV1::LogNavDataRegistrationResult(ERegistrationResult InResult)
```

Передаёт управление LogNavDataRegistrationResult с аргументами InResult, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 5379–5382

```
5381 Вызывает LogNavDataRegistrationResult(InResult, nullptr)
```

<a id="sym-1482997"></a>

## UNavigationSystemV1::LogNavDataRegistrationResult

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5384 · function

```
void UNavigationSystemV1::LogNavDataRegistrationResult(ERegistrationResult InResult,const ANavigationData * NavigationData) const
```

AST · строки 5384–5417

```
5386 Выбор ветви — switch (InResult)
5388   Ветка UNavigationSystemV1::RegistrationError
5389     Вызывает UE_VLOG_UELOG(this, LogNavigation, Warning, TEXT("NavData RegistrationError, could not be registered (%s)."), *GetNameSafe(NavigationData))
5391     Выходит из ближайшего цикла или switch — break;
5392   Ветка UNavigationSystemV1::RegistrationFailed_DataPendingKill
5393     Вызывает UE_VLOG_UELOG(this, LogNavigation, Warning, TEXT("NavData RegistrationFailed_DataPendingKill (%s)."), *GetNameSafe(NavigationData))
5395     Выходит из ближайшего цикла или switch — break;
5396   Ветка UNavigationSystemV1::RegistrationFailed_AgentAlreadySupported
5397     Вызывает UE_VLOG_UELOG(this, LogNavigation, Warning, TEXT("NavData RegistrationFailed_AgentAlreadySupported, specified agent type already has its navmesh implemented (%s)."), *GetNameSafe(NavigationData))
5399     Выходит из ближайшего цикла или switch — break;
5400   Ветка UNavigationSystemV1::RegistrationFailed_AgentNotValid
5401     Вызывает UE_VLOG_UELOG(this, LogNavigation, Warning, TEXT("NavData RegistrationFailed_AgentNotValid, NavData instance contains navmesh that doesn't support any of expected agent types (%s)."), *GetNameSafe(NavigationData))
5403     Выходит из ближайшего цикла или switch — break;
5404   Ветка UNavigationSystemV1::RegistrationFailed_NotSuitable
5405     Вызывает UE_VLOG_UELOG(this, LogNavigation, Warning, TEXT("NavData RegistrationFailed_NotSuitable (%s)."), *GetNameSafe(NavigationData))
5407     Выходит из ближайшего цикла или switch — break;
5408   Ветка UNavigationSystemV1::RegistrationSuccessful
5409     Вызывает UE_VLOG_UELOG(this, LogNavigation, Verbose, TEXT("NavData RegistrationSuccessful (%s)."), *GetNameSafe(NavigationData))
5411     Выходит из ближайшего цикла или switch — break;
5412   Ветка default
5413     Вызывает UE_VLOG_UELOG(this, LogNavigation, Warning, TEXT("Registration not successful default warning (%s)."), *GetNameSafe(NavigationData))
5415     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1482998"></a>

## UNavigationSystemV1::IsAllowedToRebuild

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5419 · function

```
bool UNavigationSystemV1::IsAllowedToRebuild() const
```

AST · строки 5419–5424

```
5421 Объявляет — const UWorld* World = GetWorld();
5423 Возвращает World && (!World->IsGameWorld() || DoesAnyNavDataSupportRuntimeGeneration())
```

<a id="sym-1482999"></a>

## UNavigationSystemV1::OnGenerateNavigationOnlyAroundNavigationInvokersChanged

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5426 · function

```
void UNavigationSystemV1::OnGenerateNavigationOnlyAroundNavigationInvokersChanged()
```

AST · строки 5426–5440

```
5428 Если (DefaultOctreeController.NavOctree.IsValid())
5430   Вызывает DefaultOctreeController.NavOctree->SetDataGatheringMode(DataGatheringMode)
5433 Перебор — for (auto NavData : NavDataSet)
5435   Если (NavData)
5437     Вызывает NavData->RestrictBuildingToActiveTiles(bGenerateNavigationOnlyAroundNavigationInvokers)
```

<a id="sym-1483000"></a>

## UNavigationSystemV1::GetNavigationSystem

Source/Runtime/NavigationSystem/Private/NavigationSystem.cpp, строка 5445 · function

```
UNavigationSystemV1 * UNavigationSystemV1::GetNavigationSystem(UObject * WorldContextObject)
```

Возвращает результат GetCurrent с аргументами WorldContextObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5445–5448

```
5447 Возвращает GetCurrent(WorldContextObject)
```

