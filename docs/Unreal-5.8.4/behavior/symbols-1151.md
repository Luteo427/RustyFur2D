# Записи 1150001–1151000

[По модулям](README.md) · [Предыдущий том](symbols-1150.md) · [Следующий том](symbols-1152.md)

<a id="sym-1150001"></a>

## FWorldPartitionHLODEditorData::UpdateLoadedActorsState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 169 · function

```
void FWorldPartitionHLODEditorData::UpdateLoadedActorsState()
```

AST · строки 169–282

```
171 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWorldPartitionHLODEditorData::UpdateLoadedActorsState)
174 Операция — LastStateUpdate++
176 Объявляет — TArray<FBoundsWithVolume> LoadedBounds;
179 Перебор — for (UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter : WorldPartition->GetRegisteredEditorLoaderAdapters())
181   Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = EditorLoaderAdapter->GetLoaderAdapter())
183     Если (LoaderAdapter->IsLoaded() && LoaderAdapter->GetBoundingBox().IsSet())
185       Вызывает LoadedBounds.Emplace(LoaderAdapter->GetBoundingBox().GetValue())
191 Вызывает FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, [&LoadedBounds](const FWorldPartitionActorDescInstance* ActorDescInstance) { if (ActorDescInstance->GetActorNativeClass()->ImplementsInterface(UWorldPartitionActorLoaderInterface::StaticClass())) { if (AActor* Actor = ActorDescInstance->GetActor(false)) { if (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(Actor)->GetLoaderAdapter()) { if (LoaderAdapter->IsLoaded() && LoaderAdapter->GetBoundingBox().IsSet()) { LoadedBounds.Emplace(ActorDescInstance->GetEditorBounds()); } } } } return true; })
210 Объявляет — TSet<const FWorldPartitionActorDescInstance*> ProcessedActors;
213 Если (WorldPartition->PinnedActors)
215   Перебор — for (const FWorldPartitionHandle& PinnedActor : WorldPartition->PinnedActors->GetActors())
217     Если (PinnedActor.IsValid())
219       Вызывает GatherLoadedActorsBounds(LoadedBounds, ProcessedActors, *PinnedActor, WorldPartition->GetActorDescContainerInstance())
225 Цикл — for (FExternalDirtyActorsTracker::MapType::TConstIterator MapIt(ExternalDirtyActorsTracker->GetDirtyActors()); MapIt; ++MapIt)
227   Объявляет — const TWeakObjectPtr<AActor>& Actor = MapIt.Key();
228   Если (Actor.IsValid())
230     Объявляет — FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(Actor->GetActorGuid());
231     Вызывает GatherLoadedActorsBounds(LoadedBounds, ProcessedActors, ActorDescInstance, WorldPartition->GetActorDescContainerInstance())
236 Вызывает Algo::Sort(LoadedBounds, [](const FBoundsWithVolume& BoxA, const FBoundsWithVolume& BoxB) { return BoxA.Volume > BoxB.Volume; })
238 Объявляет — const auto UpdateNodeState = [StateUpdate = LastStateUpdate, &LoadedBounds](FHLODSceneNode* HLODSceneNode) { auto UpdateNodeStateImpl = [StateUpdate, &LoadedBounds](FHLODSceneNode* HLODSceneNode, auto& UpdateNodeStateRef) -> void { FBox HLODSceneNodeBox = HLODSceneNode->Bounds.GetBox(); // Perform an overlap test that exclude shared edges. For example, this prevents neighbor landscape HLODs actors that are // perfectly matching landscape proxy bounds from being hidden when a landscape proxy is pinned. const bool bHasAnyIntersectingLoadedRegion = Algo::AnyOf(LoadedBounds, [&HLODSceneNodeBox](const FBoundsWithVolume& Bounds) { const FBox BoxOverlap = Bounds.Box.Overlap(HLODSceneNodeBox); if (!BoxOverlap.IsValid) { return false; } const FVector OverlapSize = BoxOverlap.GetSize(); return OverlapSize.X > UE_THRESH_POINTS_ARE_NEAR && OverlapSize.Y > UE_THRESH_POINTS_ARE_NEAR; }); if (bHasAnyIntersectingLoadedRegion) { HLODSceneNode->HasIntersectingLoadedRegion = StateUpdate; for (FHLODSceneNode* Child : HLODSceneNode->ChildrenHLODs) { UpdateNodeStateRef(Child, UpdateNodeStateRef); } } }; return UpdateNodeStateImpl(HLODSceneNode, UpdateNodeStateImpl); };
273 Перебор — for (auto& MapEntry : PerContainerInstanceHLODActorDataMap)
275   Объявляет — FContainerInstanceHLODActorData& ContainerInstanceHLODActorData = MapEntry.Value;
277   Перебор — for (FHLODSceneNode* HLODSceneNode : ContainerInstanceHLODActorData.TopLevelHLODActorNodes)
279     Вызывает UpdateNodeState(HLODSceneNode)
```

<a id="sym-1150002"></a>

## FWorldPartitionHLODEditorData::UpdateLoadedActorsState::__anonb7ae77bd0202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 192 · function

```
FWorldPartitionHLODEditorData::UpdateLoadedActorsState::__anonb7ae77bd0202(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 192–208

```
191 Захват лямбды — [&LoadedBounds]
193 Если (ActorDescInstance->GetActorNativeClass()->ImplementsInterface(UWorldPartitionActorLoaderInterface::StaticClass()))
195   Если (AActor* Actor = ActorDescInstance->GetActor(false))
197     Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(Actor)->GetLoaderAdapter())
199       Если (LoaderAdapter->IsLoaded() && LoaderAdapter->GetBoundingBox().IsSet())
201         Вызывает LoadedBounds.Emplace(ActorDescInstance->GetEditorBounds())
207 Возвращает true
```

<a id="sym-1150003"></a>

## FWorldPartitionHLODEditorData::UpdateLoadedActorsState::__anonb7ae77bd0302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 236 · function

```
FWorldPartitionHLODEditorData::UpdateLoadedActorsState::__anonb7ae77bd0302(const FBoundsWithVolume& BoxA, const FBoundsWithVolume& BoxB)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — []
236 Возвращает BoxA.Volume > BoxB.Volume
```

<a id="sym-1150004"></a>

## FWorldPartitionHLODEditorData::UpdateLoadedActorsState::__anonb7ae77bd0402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 239 · function

```
FWorldPartitionHLODEditorData::UpdateLoadedActorsState::__anonb7ae77bd0402(FHLODSceneNode* HLODSceneNode)
```

Лямбда AST · строки 239–270

```
238 Захват лямбды — [StateUpdate = LastStateUpdate, &LoadedBounds]
240 Объявляет — auto UpdateNodeStateImpl = [StateUpdate, &LoadedBounds](FHLODSceneNode* HLODSceneNode, auto& UpdateNodeStateRef) -> void { FBox HLODSceneNodeBox = HLODSceneNode->Bounds.GetBox(); // Perform an overlap test that exclude shared edges. For example, this prevents neighbor landscape HLODs actors that are // perfectly matching landscape proxy bounds from being hidden when a landscape proxy is pinned. const bool bHasAnyIntersectingLoadedRegion = Algo::AnyOf(LoadedBounds, [&HLODSceneNodeBox](const FBoundsWithVolume& Bounds) { const FBox BoxOverlap = Bounds.Box.Overlap(HLODSceneNodeBox); if (!BoxOverlap.IsValid) { return false; } const FVector OverlapSize = BoxOverlap.GetSize(); return OverlapSize.X > UE_THRESH_POINTS_ARE_NEAR && OverlapSize.Y > UE_THRESH_POINTS_ARE_NEAR; }); if (bHasAnyIntersectingLoadedRegion) { HLODSceneNode->HasIntersectingLoadedRegion = StateUpdate; for (FHLODSceneNode* Child : HLODSceneNode->ChildrenHLODs) { UpdateNodeStateRef(Child, UpdateNodeStateRef); } } };
269 Возвращает UpdateNodeStateImpl(HLODSceneNode, UpdateNodeStateImpl)
```

<a id="sym-1150005"></a>

## FWorldPartitionHLODEditorData::UpdateLoadedActorsState::__anonb7ae77bd0402::__anonb7ae77bd0502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 241 · function

```
void FWorldPartitionHLODEditorData::UpdateLoadedActorsState::__anonb7ae77bd0402::__anonb7ae77bd0502(FHLODSceneNode* HLODSceneNode, auto& UpdateNodeStateRef)
```

Лямбда AST · строки 241–267

```
240 Захват лямбды — [StateUpdate, &LoadedBounds]
242 Объявляет — FBox HLODSceneNodeBox = HLODSceneNode->Bounds.GetBox();
246 Объявляет — const bool bHasAnyIntersectingLoadedRegion = Algo::AnyOf(LoadedBounds, [&HLODSceneNodeBox](const FBoundsWithVolume& Bounds) { const FBox BoxOverlap = Bounds.Box.Overlap(HLODSceneNodeBox); if (!BoxOverlap.IsValid) { return false; } const FVector OverlapSize = BoxOverlap.GetSize(); return OverlapSize.X > UE_THRESH_POINTS_ARE_NEAR && OverlapSize.Y > UE_THRESH_POINTS_ARE_NEAR; });
258 Если (bHasAnyIntersectingLoadedRegion)
260   Записывает в HLODSceneNode->HasIntersectingLoadedRegion значение StateUpdate
262   Перебор — for (FHLODSceneNode* Child : HLODSceneNode->ChildrenHLODs)
264     Вызывает UpdateNodeStateRef(Child, UpdateNodeStateRef)
```

<a id="sym-1150006"></a>

## FWorldPartitionHLODEditorData::UpdateLoadedActorsState::__anonb7ae77bd0402::__anonb7ae77bd0502::__anonb7ae77bd0602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 247 · function

```
FWorldPartitionHLODEditorData::UpdateLoadedActorsState::__anonb7ae77bd0402::__anonb7ae77bd0502::__anonb7ae77bd0602(const FBoundsWithVolume& Bounds)
```

Лямбда AST · строки 247–256

```
246 Захват лямбды — [&HLODSceneNodeBox]
248 Объявляет — const FBox BoxOverlap = Bounds.Box.Overlap(HLODSceneNodeBox);
249 Если (!BoxOverlap.IsValid)
251   Возвращает false
254 Объявляет — const FVector OverlapSize = BoxOverlap.GetSize();
255 Возвращает OverlapSize.X > UE_THRESH_POINTS_ARE_NEAR && OverlapSize.Y > UE_THRESH_POINTS_ARE_NEAR
```

<a id="sym-1150007"></a>

## FWorldPartitionHLODEditorData::UpdateVisibility

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 284 · function

```
void FWorldPartitionHLODEditorData::UpdateVisibility(const FVector & InCameraLocation,double InMinDrawDistance,double InMaxDrawDistance,bool bInForceVisibilityUpdate)
```

AST · строки 284–310

```
286 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWorldPartitionHLODEditorData::UpdateVisibility)
289 Если (!HLODActorsLoader.IsValid())
291   Завершает вызов без значения
294 Перебор — for (auto& MapEntry : PerContainerInstanceHLODActorDataMap)
296   Объявляет — FContainerInstanceHLODActorData& ContainerInstanceHLODActorData = MapEntry.Value;
304   Перебор — for (const auto HLODActorNode : ContainerInstanceHLODActorData.TopLevelHLODActorNodes)
307     Вызывает HLODActorNode->UpdateVisibility(InCameraLocation, InMinDrawDistance, InMaxDrawDistance, /*bInForceHidden*/false, bInForceVisibilityUpdate, LastStateUpdate)
```

<a id="sym-1150008"></a>

## FHLODSceneNode::UpdateVisibility

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 312 · function

```
void FHLODSceneNode::UpdateVisibility(const FVector & InCameraLocation,double InMinDrawDistance,double InMaxDrawDistance,bool bInForceHidden,bool bInForceVisibilityUpdate,int32 InLastStateUpdate)
```

AST · строки 312–367

```
314 Объявляет — bool bNodeShouldBeVisible = !bInForceHidden;
316 Если (HLODActor)
319   Если (bNodeShouldBeVisible)
321     Объявляет — const bool bHasLoadedActors = HasIntersectingLoadedRegion == InLastStateUpdate;
322     Записывает в bNodeShouldBeVisible значение !bHasLoadedActors
326   Если (bNodeShouldBeVisible)
329     Объявляет — const bool bHasLoadedAndRegisteredChildrenHLODs = Algo::AnyOf(ChildrenHLODs, [](FHLODSceneNode* ChildHLODNode) { return ChildHLODNode->HLODActor != nullptr; });
334     Объявляет — const bool bNeedsDistanceCheck = bHasLoadedAndRegisteredChildrenHLODs || (InMinDrawDistance != 0 || InMaxDrawDistance != 0);
335     Если (bNeedsDistanceCheck)
337       Объявляет — const double DistanceSquared = Bounds.ComputeSquaredDistanceFromBoxToPoint(InCameraLocation);
339       Если (bHasLoadedAndRegisteredChildrenHLODs)
341         Объявляет — const bool bNearCulled = DistanceSquared < FMath::Square(HLODActor->GetMinVisibleDistance());
342         Записывает в bNodeShouldBeVisible значение !bNearCulled
346       Если (bNodeShouldBeVisible && (InMinDrawDistance != 0 || InMaxDrawDistance != 0))
348         Объявляет — const bool bNearCulled = InMinDrawDistance == 0 ? false : DistanceSquared < FMath::Square(InMinDrawDistance);
349         Объявляет — const bool bFarCulled = InMaxDrawDistance == 0 ? false : DistanceSquared > FMath::Square(InMaxDrawDistance);
350         Записывает в bNodeShouldBeVisible значение !bNearCulled && !bFarCulled
355   Если (bInForceVisibilityUpdate || bCachedIsVisible != bNodeShouldBeVisible)
357     Записывает в bCachedIsVisible значение bNodeShouldBeVisible
358     Вызывает HLODActor->SetVisibility(bNodeShouldBeVisible)
362 Объявляет — const bool bForceHideChildren = bNodeShouldBeVisible || bInForceHidden;
363 Перебор — for (FHLODSceneNode* Child : ChildrenHLODs)
365   Вызывает Child->UpdateVisibility(InCameraLocation, InMinDrawDistance, InMaxDrawDistance, bForceHideChildren, bInForceVisibilityUpdate, InLastStateUpdate)
```

<a id="sym-1150009"></a>

## FHLODSceneNode::UpdateVisibility::__anonb7ae77bd0702

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 330 · function

```
FHLODSceneNode::UpdateVisibility::__anonb7ae77bd0702(FHLODSceneNode* ChildHLODNode)
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — []
331 Возвращает ChildHLODNode->HLODActor != nullptr
```

<a id="sym-1150010"></a>

## FWorldPartitionHLODEditorData::SetHLODLoadingState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 369 · function

```
bool FWorldPartitionHLODEditorData::SetHLODLoadingState(bool bInShouldBeLoaded)
```

AST · строки 369–397

```
371 Если (bInShouldBeLoaded && !HLODActorsLoader.IsValid())
373   Вызывает HLODActorsLoader.Reset(new FLoaderAdapterHLOD(WorldPartition->GetTypedOuter<UWorld>()))
374   Возвращает true
376 Иначе
376   Если (!bInShouldBeLoaded && HLODActorsLoader.IsValid())
378     Вызывает HLODActorsLoader.Reset()
382     Перебор — for (auto& [ContainerInstance, HLODActorData] : PerContainerInstanceHLODActorDataMap)
384       Перебор — for (auto& [HLODActorGuid, HLODActorNode] : HLODActorData.HLODActorNodes)
386         Если (HLODActorNode->HLODActor)
388           Записывает в HLODActorNode->bCachedIsVisible значение false
389           Вызывает HLODActorNode->HLODActor->SetVisibility(false)
393     Возвращает true
396 Возвращает false
```

<a id="sym-1150011"></a>

## FWorldPartitionHLODEditorData::FindHLODActorNode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 399 · function

```
FHLODSceneNode * FWorldPartitionHLODEditorData::FindHLODActorNode(const FGuid & InActorGuid) const
```

AST · строки 399–409

```
401 Перебор — for (const auto& [ContainerInstance, HLODActorData] : PerContainerInstanceHLODActorDataMap)
403   Если (const TUniquePtr<FHLODSceneNode>* NodePtr = HLODActorData.HLODActorNodes.Find(InActorGuid))
405     Возвращает NodePtr->Get()
408 Возвращает nullptr
```

<a id="sym-1150012"></a>

## FWorldPartitionHLODEditorData::RemoveFromTopLevelHLODActorNodes

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 411 · function

```
void FWorldPartitionHLODEditorData::RemoveFromTopLevelHLODActorNodes(FHLODSceneNode * InHLODSceneNode)
```

AST · строки 411–420

```
413 Перебор — for (auto& [ContainerInstance, HLODActorData] : PerContainerInstanceHLODActorDataMap)
415   Если (HLODActorData.TopLevelHLODActorNodes.RemoveSingleSwap(InHLODSceneNode) > 0)
417     Завершает вызов без значения
```

<a id="sym-1150013"></a>

## FWorldPartitionHLODEditorData::RegisterHLODActor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 422 · function

```
void FWorldPartitionHLODEditorData::RegisterHLODActor(AWorldPartitionHLOD * Actor,bool bInHideActor)
```

AST · строки 422–451

```
424 Объявляет — const FGuid& ActorGuid = Actor->GetActorGuid();
426 Объявляет — FHLODSceneNode* HLODSceneNode = FindHLODActorNode(ActorGuid);
430 Если (!HLODSceneNode)
432   Объявляет — FContainerInstanceHLODActorData& ContainerInstanceHLODActorData = PerContainerInstanceHLODActorDataMap.FindOrAdd(WorldPartition->GetActorDescContainerInstance());
433   Объявляет — TUniquePtr<FHLODSceneNode>& NewHLODSceneNode = ContainerInstanceHLODActorData.HLODActorNodes.Emplace(ActorGuid, new FHLODSceneNode());
434   Записывает в HLODSceneNode значение NewHLODSceneNode.Get()
436   Объявляет — FVector Origin, Extent;
437   Вызывает Actor->GetActorBounds(false, Origin, Extent)
438   Записывает в HLODSceneNode->Bounds значение FBox::BuildAABB(Origin, Extent)
441   Вызывает ContainerInstanceHLODActorData.TopLevelHLODActorNodes.Add(HLODSceneNode)
444 Записывает в HLODSceneNode->HLODActor значение Actor
446 Если (bInHideActor)
448   Записывает в HLODSceneNode->bCachedIsVisible значение false
449   Вызывает Actor->SetVisibility(false)
```

<a id="sym-1150014"></a>

## FWorldPartitionHLODEditorData::UnregisterHLODActor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 453 · function

```
void FWorldPartitionHLODEditorData::UnregisterHLODActor(AWorldPartitionHLOD * Actor)
```

AST · строки 453–459

```
455 Если (FHLODSceneNode* HLODSceneNode = FindHLODActorNode(Actor->GetActorGuid()))
457   Записывает в HLODSceneNode->HLODActor значение nullptr
```

<a id="sym-1150015"></a>

## FWorldPartitionHLODEditorData::UpdateHLODActor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.cpp, строка 461 · function

```
void FWorldPartitionHLODEditorData::UpdateHLODActor(AWorldPartitionHLOD * Actor)
```

AST · строки 461–493

```
463 Объявляет — FHLODSceneNode* HLODSceneNode = FindHLODActorNode(Actor->GetActorGuid());
464 Если (!HLODSceneNode)
466   Завершает вызов без значения
470 Объявляет — FVector Origin, Extent;
471 Вызывает Actor->GetActorBounds(false, Origin, Extent)
472 Записывает в HLODSceneNode->Bounds значение FBox::BuildAABB(Origin, Extent)
476 Если (const UWorldPartitionHLODSourceActorsFromCell* HLODCellSourceActors = Cast<UWorldPartitionHLODSourceActorsFromCell>(Actor->GetSourceActors()))
478   Перебор — for (const FWorldPartitionRuntimeCellObjectMapping& SubActor : HLODCellSourceActors->GetActors())
480     Если (SubActor.ContainerID.IsMainContainer())
483       Объявляет — FHLODSceneNode* ChildHLODSceneNode = FindHLODActorNode(SubActor.ActorInstanceGuid);
484       Если (ChildHLODSceneNode && ChildHLODSceneNode->ParentHLOD == nullptr)
486         Записывает в ChildHLODSceneNode->ParentHLOD значение HLODSceneNode
487         Вызывает HLODSceneNode->ChildrenHLODs.Add(ChildHLODSceneNode)
488         Вызывает RemoveFromTopLevelHLODActorNodes(ChildHLODSceneNode)
```

<a id="sym-1150016"></a>

## FHLODSceneNode::UpdateVisibility

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 15 · prototype

```
void FHLODSceneNode::UpdateVisibility(const FVector & InCameraLocation,double InMinDrawDistance,double InMaxDrawDistance,bool bInForceHidden,bool bInForceVisibilityUpdate,int32 InLastStateUpdate)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150008)

<a id="sym-1150017"></a>

## FWorldPartitionHLODEditorData::FWorldPartitionHLODEditorData

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 32 · prototype

```
FWorldPartitionHLODEditorData::FWorldPartitionHLODEditorData(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149992)

<a id="sym-1150018"></a>

## FWorldPartitionHLODEditorData::~FWorldPartitionHLODEditorData

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 33 · prototype

```
FWorldPartitionHLODEditorData::~FWorldPartitionHLODEditorData()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149994)

<a id="sym-1150019"></a>

## FWorldPartitionHLODEditorData::IsLoadedActorsStateInitialized

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 35 · prototype

```
bool FWorldPartitionHLODEditorData::IsLoadedActorsStateInitialized() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149999)

<a id="sym-1150020"></a>

## FWorldPartitionHLODEditorData::ClearLoadedActorsState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 36 · prototype

```
void FWorldPartitionHLODEditorData::ClearLoadedActorsState()
```

[Разбор связанной реализации](symbols-1150.md#sym-1150000)

<a id="sym-1150021"></a>

## FWorldPartitionHLODEditorData::UpdateLoadedActorsState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 37 · prototype

```
void FWorldPartitionHLODEditorData::UpdateLoadedActorsState()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150001)

<a id="sym-1150022"></a>

## FWorldPartitionHLODEditorData::UpdateVisibility

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 38 · prototype

```
void FWorldPartitionHLODEditorData::UpdateVisibility(const FVector & InCameraLocation,double InMinDrawDistance,double InMaxDrawDistance,bool bForceVisibilityUpdate)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150007)

<a id="sym-1150023"></a>

## FWorldPartitionHLODEditorData::SetHLODLoadingState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 41 · prototype

```
bool FWorldPartitionHLODEditorData::SetHLODLoadingState(bool bInShouldBeLoaded)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150010)

Комментарий исходника

```
Returns true if the loading state changed.
```

<a id="sym-1150024"></a>

## FWorldPartitionHLODEditorData::RegisterHLODActor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 43 · prototype

```
void FWorldPartitionHLODEditorData::RegisterHLODActor(AWorldPartitionHLOD * Actor,bool bInHideActor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150013)

<a id="sym-1150025"></a>

## FWorldPartitionHLODEditorData::UnregisterHLODActor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 44 · prototype

```
void FWorldPartitionHLODEditorData::UnregisterHLODActor(AWorldPartitionHLOD * Actor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150014)

<a id="sym-1150026"></a>

## FWorldPartitionHLODEditorData::UpdateHLODActor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 45 · prototype

```
void FWorldPartitionHLODEditorData::UpdateHLODActor(AWorldPartitionHLOD * Actor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150015)

<a id="sym-1150027"></a>

## FWorldPartitionHLODEditorData::OnActorDescContainerInstanceRegistered

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 48 · prototype

```
void FWorldPartitionHLODEditorData::OnActorDescContainerInstanceRegistered(UActorDescContainerInstance * InContainerInstance)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149995)

<a id="sym-1150028"></a>

## FWorldPartitionHLODEditorData::OnActorDescContainerInstanceUnregistered

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 49 · prototype

```
void FWorldPartitionHLODEditorData::OnActorDescContainerInstanceUnregistered(UActorDescContainerInstance * InContainerInstance)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149996)

<a id="sym-1150029"></a>

## FWorldPartitionHLODEditorData::FindHLODActorNode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 51 · prototype

```
FHLODSceneNode * FWorldPartitionHLODEditorData::FindHLODActorNode(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150011)

<a id="sym-1150030"></a>

## FWorldPartitionHLODEditorData::RemoveFromTopLevelHLODActorNodes

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 52 · prototype

```
void FWorldPartitionHLODEditorData::RemoveFromTopLevelHLODActorNodes(FHLODSceneNode * InHLODSceneNode)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150012)

<a id="sym-1150031"></a>

## FWorldPartitionHLODEditorData::FExternalDirtyActorTrackerGuid::Store

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorData.h, строка 70 · function

```
FGuid FWorldPartitionHLODEditorData::FExternalDirtyActorTrackerGuid::Store(FWorldPartitionHLODEditorData * InOwner,AActor * InActor)
```

Возвращает результат InActor->GetActorGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает InActor->GetActorGuid()
```

<a id="sym-1150032"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHLODEditorSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1150033"></a>

## UWorldPartitionHLODEditorSubsystem::UWorldPartitionHLODEditorSubsystem

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 49 · function

```
UWorldPartitionHLODEditorSubsystem::UWorldPartitionHLODEditorSubsystem()
```

AST · строки 49–88

```
51 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
52   Если (HasAnyFlags(RF_ClassDefaultObject) && ExactCast<UWorldPartitionHLODEditorSubsystem>(this))
54     Объявляет — FActorPrimitiveColorHandler::FPrimitiveColorHandler HLODRelevantColorHandler;
55     Записывает в HLODRelevantColorHandler.HandlerName значение NAME_HLODRelevantColorHandler
56     Записывает в HLODRelevantColorHandler.HandlerText значение LOCTEXT("HLODRelevantColor", "HLOD Relevant Color")
57     Записывает в HLODRelevantColorHandler.HandlerToolTipText значение LOCTEXT("HLODRelevantColor_ToolTip", "Colorize actor if relevant to the HLOD system. Green means relevant, otherwise the color is Red.")
58     Записывает в HLODRelevantColorHandler.GetColorFunc значение [](const UPrimitiveComponent* InPrimitiveComponent) -> FLinearColor { if (AActor* Actor = InPrimitiveComponent->GetOwner()) { if (InPrimitiveComponent->IsHLODRelevant() && Actor->IsHLODRelevant()) { return FLinearColor::Green; } } return FLinearColor::Red; }
70     Записывает в HLODRelevantColorHandler.ActivateFunc значение [this]() { FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UWorldPartitionHLODEditorSubsystem::OnColorHandlerPropertyChangedEvent); }
75     Записывает в HLODRelevantColorHandler.DeactivateFunc значение [this]() { FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this); }
80     Вызывает FActorPrimitiveColorHandler::Get().RegisterPrimitiveColorHandler(HLODRelevantColorHandler)
84 Если (IsTemplate())
86   Вызывает HLOD_ADD_CLASS_SETTING_FILTER_NAME(BasicSettings, UHLODLayer, UHLODLayer::GetHLODBuilderSettingsPropertyName())
```

<a id="sym-1150034"></a>

## UWorldPartitionHLODEditorSubsystem::UWorldPartitionHLODEditorSubsystem::__anon6ba01f920102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 59 · function

```
FLinearColor UWorldPartitionHLODEditorSubsystem::UWorldPartitionHLODEditorSubsystem::__anon6ba01f920102(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 59–68

```
58 Захват лямбды — []
60 Если (AActor* Actor = InPrimitiveComponent->GetOwner())
62   Если (InPrimitiveComponent->IsHLODRelevant() && Actor->IsHLODRelevant())
64     Возвращает FLinearColor::Green
67 Возвращает FLinearColor::Red
```

<a id="sym-1150035"></a>

## UWorldPartitionHLODEditorSubsystem::UWorldPartitionHLODEditorSubsystem::__anon6ba01f920202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 71 · function

```
UWorldPartitionHLODEditorSubsystem::UWorldPartitionHLODEditorSubsystem::__anon6ba01f920202()
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this]
72 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UWorldPartitionHLODEditorSubsystem::OnColorHandlerPropertyChangedEvent)
```

<a id="sym-1150036"></a>

## UWorldPartitionHLODEditorSubsystem::UWorldPartitionHLODEditorSubsystem::__anon6ba01f920302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 76 · function

```
UWorldPartitionHLODEditorSubsystem::UWorldPartitionHLODEditorSubsystem::__anon6ba01f920302()
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [this]
77 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-1150037"></a>

## UWorldPartitionHLODEditorSubsystem::~UWorldPartitionHLODEditorSubsystem

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 90 · function

```
UWorldPartitionHLODEditorSubsystem::~UWorldPartitionHLODEditorSubsystem()
```

AST · строки 90–98

```
92 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
93   Если (HasAnyFlags(RF_ClassDefaultObject) && ExactCast<UWorldPartitionHLODEditorSubsystem>(this))
95     Вызывает FActorPrimitiveColorHandler::Get().UnregisterPrimitiveColorHandler(NAME_HLODRelevantColorHandler)
```

<a id="sym-1150038"></a>

## UWorldPartitionHLODEditorSubsystem::OnColorHandlerPropertyChangedEvent

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 100 · function

```
void UWorldPartitionHLODEditorSubsystem::OnColorHandlerPropertyChangedEvent(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 100–128

```
103 Если (ILevelInstanceInterface* LevelInstanceInterface = Cast<ILevelInstanceInterface>(InObject))
105   Если (UWorld* World = InObject->GetWorld())
107     Объявляет — ULevelInstanceSubsystem* const LevelInstanceSubsystem = World->GetSubsystem<ULevelInstanceSubsystem>();
108     Объявляет — auto RefreshForLI = [LevelInstanceSubsystem](const ILevelInstanceInterface* LI) { ULevel* Level = LevelInstanceSubsystem->GetLevelInstanceLevel(LI); if (Level) { FActorPrimitiveColorHandler::Get().RefreshPrimitiveColorHandler(NAME_HLODRelevantColorHandler, Level->Actors); } };
118     Вызывает RefreshForLI(LevelInstanceInterface)
121     Вызывает LevelInstanceSubsystem->ForEachLevelInstanceChild(LevelInstanceInterface, /*bRecursive=*/true, [&RefreshForLI](ILevelInstanceInterface* ChildLevelInstance) { RefreshForLI(ChildLevelInstance); return true; })
```

<a id="sym-1150039"></a>

## UWorldPartitionHLODEditorSubsystem::OnColorHandlerPropertyChangedEvent::__anon6ba01f920402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 109 · function

```
UWorldPartitionHLODEditorSubsystem::OnColorHandlerPropertyChangedEvent::__anon6ba01f920402(const ILevelInstanceInterface* LI)
```

Лямбда AST · строки 109–115

```
108 Захват лямбды — [LevelInstanceSubsystem]
110 Объявляет — ULevel* Level = LevelInstanceSubsystem->GetLevelInstanceLevel(LI);
111 Если (Level)
113   Вызывает FActorPrimitiveColorHandler::Get().RefreshPrimitiveColorHandler(NAME_HLODRelevantColorHandler, Level->Actors)
```

<a id="sym-1150040"></a>

## UWorldPartitionHLODEditorSubsystem::OnColorHandlerPropertyChangedEvent::__anon6ba01f920502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 122 · function

```
UWorldPartitionHLODEditorSubsystem::OnColorHandlerPropertyChangedEvent::__anon6ba01f920502(ILevelInstanceInterface* ChildLevelInstance)
```

Лямбда AST · строки 122–125

```
121 Захват лямбды — [&RefreshForLI]
123 Вызывает RefreshForLI(ChildLevelInstance)
124 Возвращает true
```

<a id="sym-1150041"></a>

## UWorldPartitionHLODEditorSubsystem::IsHLODInEditorEnabled

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 130 · function

```
bool UWorldPartitionHLODEditorSubsystem::IsHLODInEditorEnabled()
```

AST · строки 130–148

```
132 Если (IsRunningCommandlet())
134   Возвращает false
137 Если (!GEditor)
139   Возвращает false
142 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
143 Объявляет — const IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor");
144 Объявляет — const bool bShowHLODsInEditorForWorld = WorldPartitionEditorModule && WorldPartitionEditorModule->IsHLODInEditorAllowed(CurrentWorld);
145 Объявляет — const bool bShowHLODsInEditorUserSetting = WorldPartitionEditorModule && WorldPartitionEditorModule->GetShowHLODsInEditor();
146 Объявляет — const bool bWorldPartitionLoadingInEditorEnabled = WorldPartitionEditorModule && WorldPartitionEditorModule->GetEnableLoadingInEditor();
147 Возвращает CVarHLODInEditorEnabled.GetValueOnGameThread() && bShowHLODsInEditorUserSetting && bShowHLODsInEditorForWorld && bWorldPartitionLoadingInEditorEnabled
```

<a id="sym-1150042"></a>

## UWorldPartitionHLODEditorSubsystem::Initialize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 150 · function

```
void UWorldPartitionHLODEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 150–204

```
152 Вызывает Super::Initialize(Collection)
154 Записывает в bForceHLODStateUpdate значение true
155 Записывает в bForceHLODVisibilityUpdate значение true
156 Записывает в CachedCameraLocation значение FVector::Zero()
157 Записывает в CachedHLODMinDrawDistance значение 0
158 Записывает в CachedHLODMaxDrawDistance значение 0
159 Записывает в bCachedShowHLODsOverLoadedRegions значение false
160 Записывает в bHLODSettingsFilteringActive значение false
162 Вызывает FWorldDelegates::OnPostWorldInitialization.AddUObject(this, &UWorldPartitionHLODEditorSubsystem::OnPostWorldInitialization)
164 Вызывает GEngine->OnLevelActorListChanged().AddUObject(this, &UWorldPartitionHLODEditorSubsystem::ForceHLODStateUpdate)
166 Вызывает UWorldPartitionEditorSettings::OnSettingsChanged().AddUObject(this, &UWorldPartitionHLODEditorSubsystem::OnWorldPartitionEditorSettingsChanged)
168 Вызывает UWorldPartitionHLODsBuilder::GetOnWorldPartitionHLODBuildWithFiltersCompleted().AddUObject(this, &UWorldPartitionHLODEditorSubsystem::ForceHLODVisibilityUpdate)
170 Вызывает ApplyHLODSettingsFiltering()
172 Записывает в HLODActorEditorRegisteredHandle значение AWorldPartitionHLOD::GetHLODActorEditorRegisteredDelegate().AddUObject(this, &UWorldPartitionHLODEditorSubsystem::OnHLODActorRegistered)
173 Записывает в HLODActorEditorUnregisteredHandle значение AWorldPartitionHLOD::GetHLODActorEditorUnregisteredDelegate().AddUObject(this, &UWorldPartitionHLODEditorSubsystem::OnHLODActorUnregistered)
175 Вызывает AWorldPartitionHLOD::GetHLODBuildEventDelegate().AddWeakLambda(this, [this](const FWorldPartitionHLODBuildEvent& InBuildEvent) { if (InBuildEvent.EventType != FWorldPartitionHLODBuildEvent::EEventType::EndBuild) { return; } AWorldPartitionHLOD* Actor = InBuildEvent.TargetHLODActor; if (UWorld* World = Actor ? Actor->GetWorld() : nullptr) { if (UWorldPartition* WorldPartition = World->GetWorldPartition()) { if (TPimplPtr<FWorldPartitionHLODEditorData>* HLODEditorData = WorldPartitionsHLODEditorData.Find(WorldPartition)) { (*HLODEditorData)->UpdateHLODActor(Actor); } } } })
195 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
196 Если (TSharedPtr<ILevelEditor> FirstLevelEditor = LevelEditorModule.GetFirstLevelEditor())
198   Вызывает OnLevelEditorCreated(FirstLevelEditor)
200 Иначе
202   Вызывает LevelEditorModule.OnLevelEditorCreated().AddUObject(this, &UWorldPartitionHLODEditorSubsystem::OnLevelEditorCreated)
```

<a id="sym-1150043"></a>

## UWorldPartitionHLODEditorSubsystem::Initialize::__anon6ba01f920602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 176 · function

```
UWorldPartitionHLODEditorSubsystem::Initialize::__anon6ba01f920602(const FWorldPartitionHLODBuildEvent& InBuildEvent)
```

Лямбда AST · строки 176–193

```
175 Захват лямбды — [this]
177 Если (InBuildEvent.EventType != FWorldPartitionHLODBuildEvent::EEventType::EndBuild)
179   Завершает вызов без значения
182 Объявляет — AWorldPartitionHLOD* Actor = InBuildEvent.TargetHLODActor;
183 Если (UWorld* World = Actor ? Actor->GetWorld() : nullptr)
185   Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
187     Если (TPimplPtr<FWorldPartitionHLODEditorData>* HLODEditorData = WorldPartitionsHLODEditorData.Find(WorldPartition))
189       Вызывает (*HLODEditorData)->UpdateHLODActor(Actor)
```

<a id="sym-1150044"></a>

## UWorldPartitionHLODEditorSubsystem::Deinitialize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 206 · function

```
void UWorldPartitionHLODEditorSubsystem::Deinitialize()
```

AST · строки 206–225

```
208 Вызывает Super::Deinitialize()
210 Вызывает AWorldPartitionHLOD::GetHLODActorEditorRegisteredDelegate().Remove(HLODActorEditorRegisteredHandle)
211 Вызывает AWorldPartitionHLOD::GetHLODActorEditorUnregisteredDelegate().Remove(HLODActorEditorUnregisteredHandle)
213 Вызывает AWorldPartitionHLOD::GetHLODBuildEventDelegate().RemoveAll(this)
215 Вызывает UWorldPartitionHLODsBuilder::GetOnWorldPartitionHLODBuildWithFiltersCompleted().RemoveAll(this)
217 Вызывает UWorldPartitionEditorSettings::OnSettingsChanged().RemoveAll(this)
219 Вызывает GEngine->OnLevelActorListChanged().RemoveAll(this)
221 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
222 Вызывает LevelEditorModule.OnLevelEditorCreated().RemoveAll(this)
224 Вызывает FWorldDelegates::OnPostWorldInitialization.RemoveAll(this)
```

<a id="sym-1150045"></a>

## UWorldPartitionHLODEditorSubsystem::OnLevelEditorCreated

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 227 · function

```
void UWorldPartitionHLODEditorSubsystem::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

AST · строки 227–233

```
229 Если (GEditor)
231   Вызывает ExtendShowFlagsMenu()
```

<a id="sym-1150046"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 235 · function

```
void UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu()
```

AST · строки 235–530

```
237 Вызывает check(GEditor)
239 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ViewportToolbar.Show");
240 Если (!Menu)
242   Завершает вызов без значения
245 Объявляет — FToolMenuSection& AllShowFlagsSection = Menu->FindOrAddSection("AllShowFlags");
249 Вызывает AllShowFlagsSection.AddEntry(FToolMenuEntry::InitDynamicEntry( "ShowHLODsDynamic", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { TSharedPtr<SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(InDynamicSection); if (!Viewport) { return; } UWorld* World = Viewport->GetWorld(); if (!World) { return; } // Only add this submenu for partitioned worlds. if (!World->IsPartitionedWorld()) { return; } InDynamicSection.AddSubMenu( "ShowHLODsMenu", LOCTEXT("ShowHLODsMenu", "HLODs"), LOCTEXT("ShowHLODsMenu_ToolTip", "Settings for HLODs in editor"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) { TSharedPtr<SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(Submenu); if (!Viewport) { return; } UWorld* World = Viewport->GetWorld(); UWorldPartition* WorldPartition = World ? World->GetWorldPartition() : nullptr; if (!WorldPartition) { return; } IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); if (!WorldPartitionEditorModule) { return; } FText HLODInEditorDisallowedReason; const bool bHLODInEditorAllowed = WorldPartitionEditorModule->IsHLODInEditorAllowed(World, &HLODInEditorDisallowedReason); // Show HLODs { FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { WorldPartitionEditorModule->SetShowHLODsInEditor( !WorldPartitionEditorModule->GetShowHLODsInEditor() ); } ); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda( [bHLODInEditorAllowed](const FToolMenuContext& InContext) { return bHLODInEditorAllowed; } ); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { return WorldPartitionEditorModule->GetShowHLODsInEditor() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); FToolMenuEntry MenuEntry = FToolMenuEntry::InitMenuEntry( "ShowHLODs", LOCTEXT("ShowHLODs", "Show HLODs"), bHLODInEditorAllowed ? LOCTEXT("ShowHLODsToolTip", "Show/Hide HLODs") : HLODInEditorDisallowedReason, FSlateIcon(), UIAction, EUserInterfaceActionType::ToggleButton ); Submenu->AddMenuEntry(NAME_None, MenuEntry); } // Show HLODs Over Loaded Regions { FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { WorldPartitionEditorModule->SetShowHLODsOverLoadedRegions( !WorldPartitionEditorModule->GetShowHLODsOverLoadedRegions() ); } ); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda( [bHLODInEditorAllowed](const FToolMenuContext& InContext) { return bHLODInEditorAllowed; } ); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { return WorldPartitionEditorModule->GetShowHLODsOverLoadedRegions() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); FToolMenuEntry ShowHLODsEntry = FToolMenuEntry::InitMenuEntry( "ShowHLODsOverLoadedRegions", LOCTEXT("ShowHLODsOverLoadedRegions", "Show HLODs Over Loaded Regions"), bHLODInEditorAllowed ? LOCTEXT("ShowHLODsOverLoadedRegions_ToolTip", "Show/Hide HLODs over loaded actors or regions") : HLODInEditorDisallowedReason, FSlateIcon(), UIAction, EUserInterfaceActionType::ToggleButton ); Submenu->AddMenuEntry(NAME_None, ShowHLODsEntry); } // Min/Max Draw Distance { const double MinDrawDistanceMinValue = 0; const double MinDrawDistanceMaxValue = 102400; const double MaxDrawDistanceMinValue = 0; const double MaxDrawDistanceMaxValue = 1638400; // double SLevelViewportToolBar::OnGetHLODInEditorMinDrawDistanceValue() const auto OnGetHLODInEditorMinDrawDistanceValue = []() -> double { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); return WorldPartitionEditorModule ? WorldPartitionEditorModule->GetHLODInEditorMinDrawDistance() : 0; }; // void SLevelViewportToolBar::OnHLODInEditorMinDrawDistanceValueChanged(double NewValue) const auto OnHLODInEditorMinDrawDistanceValueChanged = [](double NewValue) -> void { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); if (WorldPartitionEditorModule) { WorldPartitionEditorModule->SetHLODInEditorMinDrawDistance(NewValue); GEditor->RedrawLevelEditingViewports(true); } }; TSharedRef<SSpinBox<double>> MinDrawDistanceSpinBox = SNew(SSpinBox<double>) .MinValue(MinDrawDistanceMinValue) .MaxValue(MinDrawDistanceMaxValue) .IsEnabled(bHLODInEditorAllowed) .Value_Lambda(OnGetHLODInEditorMinDrawDistanceValue) .OnValueChanged_Lambda(OnHLODInEditorMinDrawDistanceValueChanged) .ToolTipText( bHLODInEditorAllowed ? LOCTEXT( "HLODsInEditor_MinDrawDistance_Tooltip", "Sets the minimum distance at which HLOD will be rendered" ) : HLODInEditorDisallowedReason ) .OnBeginSliderMovement_Lambda( []() { // Disable Slate throttling during slider drag to ensure immediate updates while moving the slider. FSlateThrottleManager::Get().DisableThrottle(true); } ) .OnEndSliderMovement_Lambda( [](double) { FSlateThrottleManager::Get().DisableThrottle(false); } ); // double SLevelViewportToolBar::OnGetHLODInEditorMaxDrawDistanceValue() const auto OnGetHLODInEditorMaxDrawDistanceValue = []() -> double { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); return WorldPartitionEditorModule ? WorldPartitionEditorModule->GetHLODInEditorMaxDrawDistance() : 0; }; // void SLevelViewportToolBar::OnHLODInEditorMaxDrawDistanceValueChanged(double NewValue) const auto OnHLODInEditorMaxDrawDistanceValueChanged = [](double NewValue) -> void { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); if (WorldPartitionEditorModule) { WorldPartitionEditorModule->SetHLODInEditorMaxDrawDistance(NewValue); GEditor->RedrawLevelEditingViewports(true); } }; TSharedRef<SSpinBox<double>> MaxDrawDistanceSpinBox = SNew(SSpinBox<double>) .MinValue(MaxDrawDistanceMinValue) .MaxValue(MaxDrawDistanceMaxValue) .IsEnabled(bHLODInEditorAllowed) .Value_Lambda(OnGetHLODInEditorMaxDrawDistanceValue) .OnValueChanged_Lambda(OnHLODInEditorMaxDrawDistanceValueChanged) .ToolTipText( bHLODInEditorAllowed ? LOCTEXT( "HLODsInEditor_MaxDrawDistance_Tooltip", "Sets the maximum distance at which HLODs will be rendered (0.0 means infinite)" ) : HLODInEditorDisallowedReason ) .OnBeginSliderMovement_Lambda( []() { // Disable Slate throttling during slider drag to ensure immediate updates while moving the slider. FSlateThrottleManager::Get().DisableThrottle(true); } ) .OnEndSliderMovement_Lambda( [](double) { FSlateThrottleManager::Get().DisableThrottle(false); } ); auto CreateDrawDistanceWidget = [](TSharedRef<SSpinBox<double>> InSpinBoxWidget) { // clang-format off return SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ InSpinBoxWidget ] ] ]; // clang-format on }; FToolMenuEntry MinDrawDistanceMenuEntry = FToolMenuEntry::InitWidget( "Min Draw Distance", CreateDrawDistanceWidget(MinDrawDistanceSpinBox), LOCTEXT("MinDrawDistance", "Min Draw Distance") ); Submenu->AddMenuEntry(NAME_None, MinDrawDistanceMenuEntry); FToolMenuEntry MaxDrawDistanceMenuEntry = FToolMenuEntry::InitWidget( "Max Draw Distance", CreateDrawDistanceWidget(MaxDrawDistanceSpinBox), LOCTEXT("MaxDrawDistance", "Max Draw Distance") ); Submenu->AddMenuEntry(NAME_None, MaxDrawDistanceMenuEntry); } } ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ShowFlagsMenu.SubMenu.HLODs") ); } ) ))
```

<a id="sym-1150047"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 253 · function

```
void UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 253–527

```
252 Захват лямбды — []
254 Объявляет — TSharedPtr<SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(InDynamicSection);
255 Если (!Viewport)
257   Завершает вызов без значения
260 Объявляет — UWorld* World = Viewport->GetWorld();
261 Если (!World)
263   Завершает вызов без значения
267 Если (!World->IsPartitionedWorld())
269   Завершает вызов без значения
272 Вызывает InDynamicSection.AddSubMenu( "ShowHLODsMenu", LOCTEXT("ShowHLODsMenu", "HLODs"), LOCTEXT("ShowHLODsMenu_ToolTip", "Settings for HLODs in editor"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) { TSharedPtr<SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(Submenu); if (!Viewport) { return; } UWorld* World = Viewport->GetWorld(); UWorldPartition* WorldPartition = World ? World->GetWorldPartition() : nullptr; if (!WorldPartition) { return; } IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); if (!WorldPartitionEditorModule) { return; } FText HLODInEditorDisallowedReason; const bool bHLODInEditorAllowed = WorldPartitionEditorModule->IsHLODInEditorAllowed(World, &HLODInEditorDisallowedReason); // Show HLODs { FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { WorldPartitionEditorModule->SetShowHLODsInEditor( !WorldPartitionEditorModule->GetShowHLODsInEditor() ); } ); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda( [bHLODInEditorAllowed](const FToolMenuContext& InContext) { return bHLODInEditorAllowed; } ); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { return WorldPartitionEditorModule->GetShowHLODsInEditor() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); FToolMenuEntry MenuEntry = FToolMenuEntry::InitMenuEntry( "ShowHLODs", LOCTEXT("ShowHLODs", "Show HLODs"), bHLODInEditorAllowed ? LOCTEXT("ShowHLODsToolTip", "Show/Hide HLODs") : HLODInEditorDisallowedReason, FSlateIcon(), UIAction, EUserInterfaceActionType::ToggleButton ); Submenu->AddMenuEntry(NAME_None, MenuEntry); } // Show HLODs Over Loaded Regions { FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { WorldPartitionEditorModule->SetShowHLODsOverLoadedRegions( !WorldPartitionEditorModule->GetShowHLODsOverLoadedRegions() ); } ); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda( [bHLODInEditorAllowed](const FToolMenuContext& InContext) { return bHLODInEditorAllowed; } ); UIAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { return WorldPartitionEditorModule->GetShowHLODsOverLoadedRegions() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); FToolMenuEntry ShowHLODsEntry = FToolMenuEntry::InitMenuEntry( "ShowHLODsOverLoadedRegions", LOCTEXT("ShowHLODsOverLoadedRegions", "Show HLODs Over Loaded Regions"), bHLODInEditorAllowed ? LOCTEXT("ShowHLODsOverLoadedRegions_ToolTip", "Show/Hide HLODs over loaded actors or regions") : HLODInEditorDisallowedReason, FSlateIcon(), UIAction, EUserInterfaceActionType::ToggleButton ); Submenu->AddMenuEntry(NAME_None, ShowHLODsEntry); } // Min/Max Draw Distance { const double MinDrawDistanceMinValue = 0; const double MinDrawDistanceMaxValue = 102400; const double MaxDrawDistanceMinValue = 0; const double MaxDrawDistanceMaxValue = 1638400; // double SLevelViewportToolBar::OnGetHLODInEditorMinDrawDistanceValue() const auto OnGetHLODInEditorMinDrawDistanceValue = []() -> double { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); return WorldPartitionEditorModule ? WorldPartitionEditorModule->GetHLODInEditorMinDrawDistance() : 0; }; // void SLevelViewportToolBar::OnHLODInEditorMinDrawDistanceValueChanged(double NewValue) const auto OnHLODInEditorMinDrawDistanceValueChanged = [](double NewValue) -> void { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); if (WorldPartitionEditorModule) { WorldPartitionEditorModule->SetHLODInEditorMinDrawDistance(NewValue); GEditor->RedrawLevelEditingViewports(true); } }; TSharedRef<SSpinBox<double>> MinDrawDistanceSpinBox = SNew(SSpinBox<double>) .MinValue(MinDrawDistanceMinValue) .MaxValue(MinDrawDistanceMaxValue) .IsEnabled(bHLODInEditorAllowed) .Value_Lambda(OnGetHLODInEditorMinDrawDistanceValue) .OnValueChanged_Lambda(OnHLODInEditorMinDrawDistanceValueChanged) .ToolTipText( bHLODInEditorAllowed ? LOCTEXT( "HLODsInEditor_MinDrawDistance_Tooltip", "Sets the minimum distance at which HLOD will be rendered" ) : HLODInEditorDisallowedReason ) .OnBeginSliderMovement_Lambda( []() { // Disable Slate throttling during slider drag to ensure immediate updates while moving the slider. FSlateThrottleManager::Get().DisableThrottle(true); } ) .OnEndSliderMovement_Lambda( [](double) { FSlateThrottleManager::Get().DisableThrottle(false); } ); // double SLevelViewportToolBar::OnGetHLODInEditorMaxDrawDistanceValue() const auto OnGetHLODInEditorMaxDrawDistanceValue = []() -> double { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); return WorldPartitionEditorModule ? WorldPartitionEditorModule->GetHLODInEditorMaxDrawDistance() : 0; }; // void SLevelViewportToolBar::OnHLODInEditorMaxDrawDistanceValueChanged(double NewValue) const auto OnHLODInEditorMaxDrawDistanceValueChanged = [](double NewValue) -> void { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); if (WorldPartitionEditorModule) { WorldPartitionEditorModule->SetHLODInEditorMaxDrawDistance(NewValue); GEditor->RedrawLevelEditingViewports(true); } }; TSharedRef<SSpinBox<double>> MaxDrawDistanceSpinBox = SNew(SSpinBox<double>) .MinValue(MaxDrawDistanceMinValue) .MaxValue(MaxDrawDistanceMaxValue) .IsEnabled(bHLODInEditorAllowed) .Value_Lambda(OnGetHLODInEditorMaxDrawDistanceValue) .OnValueChanged_Lambda(OnHLODInEditorMaxDrawDistanceValueChanged) .ToolTipText( bHLODInEditorAllowed ? LOCTEXT( "HLODsInEditor_MaxDrawDistance_Tooltip", "Sets the maximum distance at which HLODs will be rendered (0.0 means infinite)" ) : HLODInEditorDisallowedReason ) .OnBeginSliderMovement_Lambda( []() { // Disable Slate throttling during slider drag to ensure immediate updates while moving the slider. FSlateThrottleManager::Get().DisableThrottle(true); } ) .OnEndSliderMovement_Lambda( [](double) { FSlateThrottleManager::Get().DisableThrottle(false); } ); auto CreateDrawDistanceWidget = [](TSharedRef<SSpinBox<double>> InSpinBoxWidget) { // clang-format off return SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ InSpinBoxWidget ] ] ]; // clang-format on }; FToolMenuEntry MinDrawDistanceMenuEntry = FToolMenuEntry::InitWidget( "Min Draw Distance", CreateDrawDistanceWidget(MinDrawDistanceSpinBox), LOCTEXT("MinDrawDistance", "Min Draw Distance") ); Submenu->AddMenuEntry(NAME_None, MinDrawDistanceMenuEntry); FToolMenuEntry MaxDrawDistanceMenuEntry = FToolMenuEntry::InitWidget( "Max Draw Distance", CreateDrawDistanceWidget(MaxDrawDistanceSpinBox), LOCTEXT("MaxDrawDistance", "Max Draw Distance") ); Submenu->AddMenuEntry(NAME_None, MaxDrawDistanceMenuEntry); } } ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ShowFlagsMenu.SubMenu.HLODs") )
```

<a id="sym-1150048"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 278 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802(UToolMenu* Submenu)
```

Лямбда AST · строки 278–522

```
277 Захват лямбды — []
279 Объявляет — TSharedPtr<SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(Submenu);
280 Если (!Viewport)
282   Завершает вызов без значения
285 Объявляет — UWorld* World = Viewport->GetWorld();
286 Объявляет — UWorldPartition* WorldPartition = World ? World->GetWorldPartition() : nullptr;
287 Если (!WorldPartition)
289   Завершает вызов без значения
292 Объявляет — IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor");
294 Если (!WorldPartitionEditorModule)
296   Завершает вызов без значения
299 Объявляет — FText HLODInEditorDisallowedReason;
300 Объявляет — const bool bHLODInEditorAllowed = WorldPartitionEditorModule->IsHLODInEditorAllowed(World, &HLODInEditorDisallowedReason);
305 Объявляет — FToolUIAction UIAction;
306 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { WorldPartitionEditorModule->SetShowHLODsInEditor( !WorldPartitionEditorModule->GetShowHLODsInEditor() ); } )
314 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda( [bHLODInEditorAllowed](const FToolMenuContext& InContext) { return bHLODInEditorAllowed; } )
320 Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { return WorldPartitionEditorModule->GetShowHLODsInEditor() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
328 Объявляет — FToolMenuEntry MenuEntry = FToolMenuEntry::InitMenuEntry( "ShowHLODs", LOCTEXT("ShowHLODs", "Show HLODs"), bHLODInEditorAllowed ? LOCTEXT("ShowHLODsToolTip", "Show/Hide HLODs") : HLODInEditorDisallowedReason, FSlateIcon(), UIAction, EUserInterfaceActionType::ToggleButton );
337 Вызывает Submenu->AddMenuEntry(NAME_None, MenuEntry)
342 Объявляет — FToolUIAction UIAction;
343 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { WorldPartitionEditorModule->SetShowHLODsOverLoadedRegions( !WorldPartitionEditorModule->GetShowHLODsOverLoadedRegions() ); } )
351 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda( [bHLODInEditorAllowed](const FToolMenuContext& InContext) { return bHLODInEditorAllowed; } )
357 Записывает в UIAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda( [WorldPartitionEditorModule](const FToolMenuContext& InContext) { return WorldPartitionEditorModule->GetShowHLODsOverLoadedRegions() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
365 Объявляет — FToolMenuEntry ShowHLODsEntry = FToolMenuEntry::InitMenuEntry( "ShowHLODsOverLoadedRegions", LOCTEXT("ShowHLODsOverLoadedRegions", "Show HLODs Over Loaded Regions"), bHLODInEditorAllowed ? LOCTEXT("ShowHLODsOverLoadedRegions_ToolTip", "Show/Hide HLODs over loaded actors or regions") : HLODInEditorDisallowedReason, FSlateIcon(), UIAction, EUserInterfaceActionType::ToggleButton );
375 Вызывает Submenu->AddMenuEntry(NAME_None, ShowHLODsEntry)
380 Объявляет — const double MinDrawDistanceMinValue = 0;
381 Объявляет — const double MinDrawDistanceMaxValue = 102400;
383 Объявляет — const double MaxDrawDistanceMinValue = 0;
384 Объявляет — const double MaxDrawDistanceMaxValue = 1638400;
387 Объявляет — auto OnGetHLODInEditorMinDrawDistanceValue = []() -> double { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); return WorldPartitionEditorModule ? WorldPartitionEditorModule->GetHLODInEditorMinDrawDistance() : 0; };
397 Объявляет — auto OnHLODInEditorMinDrawDistanceValueChanged = [](double NewValue) -> void { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); if (WorldPartitionEditorModule) { WorldPartitionEditorModule->SetHLODInEditorMinDrawDistance(NewValue); GEditor->RedrawLevelEditingViewports(true); } };
408 Объявляет — TSharedRef<SSpinBox<double>> MinDrawDistanceSpinBox = SNew(SSpinBox<double>) .MinValue(MinDrawDistanceMinValue) .MaxValue(MinDrawDistanceMaxValue) .IsEnabled(bHLODInEditorAllowed) .Value_Lambda(OnGetHLODInEditorMinDrawDistanceValue) .OnValueChanged_Lambda(OnHLODInEditorMinDrawDistanceValueChanged) .ToolTipText( bHLODInEditorAllowed ? LOCTEXT( "HLODsInEditor_MinDrawDistance_Tooltip", "Sets the minimum distance at which HLOD will be rendered" ) : HLODInEditorDisallowedReason ) .OnBeginSliderMovement_Lambda( []() { // Disable Slate throttling during slider drag to ensure immediate updates while moving the slider. FSlateThrottleManager::Get().DisableThrottle(true); } ) .OnEndSliderMovement_Lambda( [](double) { FSlateThrottleManager::Get().DisableThrottle(false); } );
438 Объявляет — auto OnGetHLODInEditorMaxDrawDistanceValue = []() -> double { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); return WorldPartitionEditorModule ? WorldPartitionEditorModule->GetHLODInEditorMaxDrawDistance() : 0; };
448 Объявляет — auto OnHLODInEditorMaxDrawDistanceValueChanged = [](double NewValue) -> void { IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor"); if (WorldPartitionEditorModule) { WorldPartitionEditorModule->SetHLODInEditorMaxDrawDistance(NewValue); GEditor->RedrawLevelEditingViewports(true); } };
459 Объявляет — TSharedRef<SSpinBox<double>> MaxDrawDistanceSpinBox = SNew(SSpinBox<double>) .MinValue(MaxDrawDistanceMinValue) .MaxValue(MaxDrawDistanceMaxValue) .IsEnabled(bHLODInEditorAllowed) .Value_Lambda(OnGetHLODInEditorMaxDrawDistanceValue) .OnValueChanged_Lambda(OnHLODInEditorMaxDrawDistanceValueChanged) .ToolTipText( bHLODInEditorAllowed ? LOCTEXT( "HLODsInEditor_MaxDrawDistance_Tooltip", "Sets the maximum distance at which HLODs will be rendered (0.0 means infinite)" ) : HLODInEditorDisallowedReason ) .OnBeginSliderMovement_Lambda( []() { // Disable Slate throttling during slider drag to ensure immediate updates while moving the slider. FSlateThrottleManager::Get().DisableThrottle(true); } ) .OnEndSliderMovement_Lambda( [](double) { FSlateThrottleManager::Get().DisableThrottle(false); } );
487 Объявляет — auto CreateDrawDistanceWidget = [](TSharedRef<SSpinBox<double>> InSpinBoxWidget) { // clang-format off return SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ InSpinBoxWidget ] ] ]; // clang-format on };
508 Объявляет — FToolMenuEntry MinDrawDistanceMenuEntry = FToolMenuEntry::InitWidget( "Min Draw Distance", CreateDrawDistanceWidget(MinDrawDistanceSpinBox), LOCTEXT("MinDrawDistance", "Min Draw Distance") );
513 Вызывает Submenu->AddMenuEntry(NAME_None, MinDrawDistanceMenuEntry)
515 Объявляет — FToolMenuEntry MaxDrawDistanceMenuEntry = FToolMenuEntry::InitWidget( "Max Draw Distance", CreateDrawDistanceWidget(MaxDrawDistanceSpinBox), LOCTEXT("MaxDrawDistance", "Max Draw Distance") );
520 Вызывает Submenu->AddMenuEntry(NAME_None, MaxDrawDistanceMenuEntry)
```

<a id="sym-1150049"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920902

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 308 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920902(const FToolMenuContext& InContext)
```

Лямбда AST · строки 308–312

```
307 Захват лямбды — [WorldPartitionEditorModule]
309 Вызывает WorldPartitionEditorModule->SetShowHLODsInEditor( !WorldPartitionEditorModule->GetShowHLODsInEditor() )
```

<a id="sym-1150050"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920a02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 316 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920a02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — [bHLODInEditorAllowed]
317 Возвращает bHLODInEditorAllowed
```

<a id="sym-1150051"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920b02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 322 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920b02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 322–326

```
321 Захват лямбды — [WorldPartitionEditorModule]
323 Возвращает WorldPartitionEditorModule->GetShowHLODsInEditor() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1150052"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920c02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 345 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920c02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 345–349

```
344 Захват лямбды — [WorldPartitionEditorModule]
346 Вызывает WorldPartitionEditorModule->SetShowHLODsOverLoadedRegions( !WorldPartitionEditorModule->GetShowHLODsOverLoadedRegions() )
```

<a id="sym-1150053"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920d02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 353 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920d02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — [bHLODInEditorAllowed]
354 Возвращает bHLODInEditorAllowed
```

<a id="sym-1150054"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920e02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 359 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920e02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 359–363

```
358 Захват лямбды — [WorldPartitionEditorModule]
360 Возвращает WorldPartitionEditorModule->GetShowHLODsOverLoadedRegions() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1150055"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920f02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 388 · function

```
double UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f920f02()
```

Лямбда AST · строки 388–394

```
387 Захват лямбды — []
389 Объявляет — IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor");
391 Возвращает WorldPartitionEditorModule ? WorldPartitionEditorModule->GetHLODInEditorMinDrawDistance() : 0
```

<a id="sym-1150056"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921002

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 398 · function

```
void UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921002(double NewValue)
```

Лямбда AST · строки 398–406

```
397 Захват лямбды — []
399 Объявляет — IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor");
401 Если (WorldPartitionEditorModule)
403   Вызывает WorldPartitionEditorModule->SetHLODInEditorMinDrawDistance(NewValue)
404   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1150057"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 425 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921102()
```

Лямбда AST · строки 425–428

```
424 Захват лямбды — []
427 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
```

<a id="sym-1150058"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 432 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921202(double)
```

Лямбда AST · строки 432–434

```
431 Захват лямбды — []
433 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-1150059"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 439 · function

```
double UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921302()
```

Лямбда AST · строки 439–445

```
438 Захват лямбды — []
440 Объявляет — IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor");
442 Возвращает WorldPartitionEditorModule ? WorldPartitionEditorModule->GetHLODInEditorMaxDrawDistance() : 0
```

<a id="sym-1150060"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 449 · function

```
void UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921402(double NewValue)
```

Лямбда AST · строки 449–457

```
448 Захват лямбды — []
450 Объявляет — IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor");
452 Если (WorldPartitionEditorModule)
454   Вызывает WorldPartitionEditorModule->SetHLODInEditorMaxDrawDistance(NewValue)
455   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-1150061"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 475 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921502()
```

Лямбда AST · строки 475–478

```
474 Захват лямбды — []
477 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
```

<a id="sym-1150062"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 482 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921602(double)
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — []
483 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-1150063"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921702

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 488 · function

```
UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu::__anon6ba01f920702::__anon6ba01f920802::__anon6ba01f921702(TSharedRef<SSpinBox<double>> InSpinBoxWidget)
```

Лямбда AST · строки 488–506

```
487 Захват лямбды — []
490 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ InSpinBoxWidget ] ] ]
```

<a id="sym-1150064"></a>

## UWorldPartitionHLODEditorSubsystem::OnPostWorldInitialization

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 532 · function

```
void UWorldPartitionHLODEditorSubsystem::OnPostWorldInitialization(UWorld * InWorld,const UWorld::InitializationValues InIVS)
```

AST · строки 532–540

```
534 Если (InWorld && InWorld->WorldType == EWorldType::Editor)
536   Вызывает check(!WorldPartitionsHLODEditorData.Contains(InWorld->GetWorldPartition()))
537   Вызывает InWorld->OnWorldPartitionInitialized().AddUObject(this, &UWorldPartitionHLODEditorSubsystem::OnWorldPartitionInitialized)
538   Вызывает InWorld->OnWorldPartitionUninitialized().AddUObject(this, &UWorldPartitionHLODEditorSubsystem::OnWorldPartitionUninitialized)
```

<a id="sym-1150065"></a>

## UWorldPartitionHLODEditorSubsystem::OnWorldPartitionEditorSettingsChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 542 · function

```
void UWorldPartitionHLODEditorSubsystem::OnWorldPartitionEditorSettingsChanged(const FName & InPropertyName,const UWorldPartitionEditorSettings & InWorldPartitionEditorSettings)
```

AST · строки 542–548

```
544 Если (InPropertyName == UWorldPartitionEditorSettings::GetEnableAdvancedHLODSettingsPropertyName())
546   Вызывает ApplyHLODSettingsFiltering()
```

<a id="sym-1150066"></a>

## UWorldPartitionHLODEditorSubsystem::ApplyHLODSettingsFiltering

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 550 · function

```
void UWorldPartitionHLODEditorSubsystem::ApplyHLODSettingsFiltering()
```

AST · строки 550–570

```
552 Объявляет — static const FName PropertyPermissionListOwnerName = "AdvancedHLODSettingsFiltering";
554 Если (bHLODSettingsFilteringActive != !GetDefault<UWorldPartitionEditorSettings>()->GetEnableAdvancedHLODSettings())
556   Записывает в bHLODSettingsFilteringActive значение !GetDefault<UWorldPartitionEditorSettings>()->GetEnableAdvancedHLODSettings()
558   Если (!bHLODSettingsFilteringActive)
560     Вызывает FPropertyEditorPermissionList::Get().UnregisterOwner(PropertyPermissionListOwnerName)
562   Иначе
564     Перебор — for (const TPair<TSoftObjectPtr<UStruct>, TSet<FName>>& StructProperties : StructsPropertiesVisibility.FindOrAdd(EHLODSettingsVisibility::BasicSettings))
566       Вызывает FPropertyEditorPermissionList::Get().AddToAllowList(StructProperties.Key, StructProperties.Value.Array(), PropertyPermissionListOwnerName)
```

<a id="sym-1150067"></a>

## UWorldPartitionHLODEditorSubsystem::OnWorldPartitionInitialized

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 572 · function

```
void UWorldPartitionHLODEditorSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

AST · строки 572–583

```
574 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODEditorSubsystem::OnWorldPartitionInitialized)
576 Если (InWorldPartition->IsMainWorldPartition() || InWorldPartition->IsStandaloneHLODWorld())
578   Вызывает InWorldPartition->LoaderAdapterStateChanged.AddUObject(this, &UWorldPartitionHLODEditorSubsystem::OnLoaderAdapterStateChanged)
579   Объявляет — TPimplPtr<FWorldPartitionHLODEditorData>& HLODEditorData = WorldPartitionsHLODEditorData.Emplace(InWorldPartition, MakePimpl<FWorldPartitionHLODEditorData>(InWorldPartition));
580   Вызывает HLODEditorData->ClearLoadedActorsState()
581   Вызывает ForceHLODStateUpdate()
```

<a id="sym-1150068"></a>

## UWorldPartitionHLODEditorSubsystem::OnWorldPartitionUninitialized

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 585 · function

```
void UWorldPartitionHLODEditorSubsystem::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

AST · строки 585–594

```
587 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODEditorSubsystem::OnWorldPartitionUninitialized)
589 Если (InWorldPartition->IsMainWorldPartition() || InWorldPartition->IsStandaloneHLODWorld())
591   Вызывает InWorldPartition->LoaderAdapterStateChanged.RemoveAll(this)
592   Вызывает WorldPartitionsHLODEditorData.Remove(InWorldPartition)
```

<a id="sym-1150069"></a>

## UWorldPartitionHLODEditorSubsystem::OnLoaderAdapterStateChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 596 · function

```
void UWorldPartitionHLODEditorSubsystem::OnLoaderAdapterStateChanged(const IWorldPartitionActorLoaderInterface::ILoaderAdapter * LoaderAdapter)
```

AST · строки 596–601

```
598 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODEditorSubsystem::OnLoaderAdapterStateChanged)
600 Вызывает ForceHLODStateUpdate()
```

<a id="sym-1150070"></a>

## UWorldPartitionHLODEditorSubsystem::OnHLODActorRegistered

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 603 · function

```
void UWorldPartitionHLODEditorSubsystem::OnHLODActorRegistered(AWorldPartitionHLOD * Actor)
```

AST · строки 603–619

```
605 Если (UWorld* World = Actor->GetWorld())
607   Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
609     Если (TPimplPtr<FWorldPartitionHLODEditorData>* HLODEditorData = WorldPartitionsHLODEditorData.Find(WorldPartition))
614       Объявляет — const bool bHideActor = !IsHLODInEditorEnabled() && !IsRunningCommandlet();
615       Вызывает (*HLODEditorData)->RegisterHLODActor(Actor, bHideActor)
```

<a id="sym-1150071"></a>

## UWorldPartitionHLODEditorSubsystem::OnHLODActorUnregistered

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 621 · function

```
void UWorldPartitionHLODEditorSubsystem::OnHLODActorUnregistered(AWorldPartitionHLOD * Actor)
```

AST · строки 621–633

```
623 Если (UWorld* World = Actor->GetWorld())
625   Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
627     Если (TPimplPtr<FWorldPartitionHLODEditorData>* HLODEditorData = WorldPartitionsHLODEditorData.Find(WorldPartition))
629       Вызывает (*HLODEditorData)->UnregisterHLODActor(Actor)
```

<a id="sym-1150072"></a>

## UWorldPartitionHLODEditorSubsystem::ForceHLODVisibilityUpdate

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 635 · function

```
void UWorldPartitionHLODEditorSubsystem::ForceHLODVisibilityUpdate()
```

AST · строки 635–641

```
637 Если (IsHLODInEditorEnabled())
639   Записывает в bForceHLODVisibilityUpdate значение true
```

<a id="sym-1150073"></a>

## UWorldPartitionHLODEditorSubsystem::ForceHLODStateUpdate

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 643 · function

```
void UWorldPartitionHLODEditorSubsystem::ForceHLODStateUpdate()
```

AST · строки 643–649

```
645 Если (IsHLODInEditorEnabled())
647   Записывает в bForceHLODStateUpdate значение true
```

<a id="sym-1150074"></a>

## UWorldPartitionHLODEditorSubsystem::IsTickable

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 651 · function

```
bool UWorldPartitionHLODEditorSubsystem::IsTickable() const
```

Результат определяет оператор != для левого операнда GEditor и правого операнда nullptr.

AST · строки 651–654

```
653 Возвращает GEditor != nullptr
```

<a id="sym-1150075"></a>

## UWorldPartitionHLODEditorSubsystem::Tick

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 656 · function

```
void UWorldPartitionHLODEditorSubsystem::Tick(float DeltaTime)
```

AST · строки 656–745

```
658 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODEditorSubsystem::Tick)
660 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
662 Объявляет — bool bCameraMoved = false;
663 Объявляет — bool bClearLoadedActorState = false;
665 Объявляет — const bool bHLODInEditorEnabled = IsHLODInEditorEnabled();
668 Если (bHLODInEditorEnabled)
670   Объявляет — IWorldPartitionEditorModule* WorldPartitionEditorModule = FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor");
673   Если (WorldPartitionEditorModule->GetShowHLODsOverLoadedRegions() != bCachedShowHLODsOverLoadedRegions)
675     Записывает в bCachedShowHLODsOverLoadedRegions значение WorldPartitionEditorModule->GetShowHLODsOverLoadedRegions()
676     Записывает в bForceHLODVisibilityUpdate значение true
677     Записывает в bForceHLODStateUpdate значение true
678     Записывает в bClearLoadedActorState значение bCachedShowHLODsOverLoadedRegions
682   Если (WorldPartitionEditorModule->GetHLODInEditorMinDrawDistance() != CachedHLODMinDrawDistance || WorldPartitionEditorModule->GetHLODInEditorMaxDrawDistance() != CachedHLODMaxDrawDistance)
685     Записывает в CachedHLODMinDrawDistance значение WorldPartitionEditorModule->GetHLODInEditorMinDrawDistance()
686     Записывает в CachedHLODMaxDrawDistance значение WorldPartitionEditorModule->GetHLODInEditorMaxDrawDistance()
687     Записывает в bForceHLODVisibilityUpdate значение true
690   Если (UnrealEditorSubsystem)
692     Объявляет — FVector CameraLocation;
693     Объявляет — FRotator CameraRotation;
695     Если (FWorldPartitionEditorModule::GetActiveLevelViewportCameraInfo(CameraLocation, CameraRotation))
698       Записывает в bCameraMoved значение CameraLocation != CachedCameraLocation
699       Если (bCameraMoved)
701         Записывает в CachedCameraLocation значение CameraLocation
707 Перебор — for (TPair<TObjectKey<UWorldPartition>, TPimplPtr<FWorldPartitionHLODEditorData>>& Pair : WorldPartitionsHLODEditorData)
709   Объявляет — TPimplPtr<FWorldPartitionHLODEditorData>& HLODEditorData = Pair.Value;
714   Объявляет — const bool bHLODLoadingStateChanged = HLODEditorData->SetHLODLoadingState(bHLODInEditorEnabled);
715   Если (bHLODLoadingStateChanged && bHLODInEditorEnabled)
717     Записывает в bForceHLODStateUpdate значение true
718     Записывает в bForceHLODVisibilityUpdate значение true
721   Если (bHLODInEditorEnabled)
723     Объявляет — bool bNeedsInitialization = !HLODEditorData->IsLoadedActorsStateInitialized();
725     Если (bClearLoadedActorState || (bNeedsInitialization && bCachedShowHLODsOverLoadedRegions))
727       Вызывает HLODEditorData->ClearLoadedActorsState()
731     Если ((bForceHLODStateUpdate || bNeedsInitialization) && !bCachedShowHLODsOverLoadedRegions)
733       Вызывает HLODEditorData->UpdateLoadedActorsState()
734       Записывает в bForceHLODVisibilityUpdate значение true
737     Если (bForceHLODVisibilityUpdate || bCameraMoved || bNeedsInitialization)
739       Вызывает HLODEditorData->UpdateVisibility(CachedCameraLocation, CachedHLODMinDrawDistance, CachedHLODMaxDrawDistance, bForceHLODVisibilityUpdate)
743 Записывает в bForceHLODStateUpdate значение false
744 Записывает в bForceHLODVisibilityUpdate значение false
```

<a id="sym-1150076"></a>

## UWorldPartitionHLODEditorSubsystem::GetStatId

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 747 · function

```
TStatId UWorldPartitionHLODEditorSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами WorldPartitionHLODEditorSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 747–750

```
749 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(WorldPartitionHLODEditorSubsystem, STATGROUP_Tickables)
```

<a id="sym-1150077"></a>

## UWorldPartitionHLODEditorSubsystem::AddHLODSettingsFilter

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 752 · function

```
void UWorldPartitionHLODEditorSubsystem::AddHLODSettingsFilter(EHLODSettingsVisibility InSettingsVisibility,TSoftObjectPtr<UStruct> InStruct,FName InPropertyName)
```

AST · строки 752–755

```
754 Вызывает StructsPropertiesVisibility.FindOrAdd(InSettingsVisibility).FindOrAdd(InStruct).Add(InPropertyName)
```

<a id="sym-1150078"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 757 · function

```
bool UWorldPartitionHLODEditorSubsystem::WriteHLODStats(const IWorldPartitionEditorModule::FWriteHLODStatsParams & Params)
```

AST · строки 757–782

```
759 Объявляет — bool bResult = false;
761 Выбор ветви — switch(Params.StatsType)
763   Ветка IWorldPartitionEditorModule::FWriteHLODStatsParams::EStatsType::Default
764     Записывает в bResult значение WriteHLODStats(Params.World, Params.Filename)
765     Выходит из ближайшего цикла или switch — break;
767   Ветка IWorldPartitionEditorModule::FWriteHLODStatsParams::EStatsType::InputDetails
768     Записывает в bResult значение WriteHLODInputStats(Params.World, Params.Filename)
769     Выходит из ближайшего цикла или switch — break;
772 Если (bResult)
774   Вызывает UE_LOGF(LogHLODEditorSubsystem, Display, "Wrote HLOD stats to %ls", *Params.Filename)
776 Иначе
778   Вызывает UE_LOGF(LogHLODEditorSubsystem, Error, "Failed to write HLOD stats to %ls", *Params.Filename)
781 Возвращает bResult
```

<a id="sym-1150079"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 784 · function

```
bool UWorldPartitionHLODEditorSubsystem::WriteHLODStats(UWorld * InWorld,const FString & InFilename)
```

AST с фрагментами · строки 784–867

```
786 Объявляет — UWorldPartition* WorldPartition = InWorld->GetWorldPartition();
787 Если (!WorldPartition)
789   Возвращает false
792 Операция — typedef TFunction<FString(FWorldPartitionActorDescInstance* InActorDescInstance, const FHLODActorDesc&)> FGetStatFunc;
794 Объявляет — auto GetHLODStat = [](FName InStatName) { return TPair<FName, FGetStatFunc>(InStatName, [InStatName](FWorldPartitionActorDescInstance* InActorDescInstance, const FHLODActorDesc& InActorDesc) { return FString::Printf(TEXT("%lld"), InActorDesc.GetStat(InStatName)); }); };
802 Объявляет — const UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager();
804 Объявляет — auto GetDataLayerShortName = [DataLayerManager](FName DataLayerInstanceName) { const UDataLayerInstance* DataLayerInstance = DataLayerManager ? DataLayerManager->GetDataLayerInstance(DataLayerInstanceName) : nullptr; return DataLayerInstance ? DataLayerInstance->GetDataLayerShortName() : DataLayerInstanceName.ToString(); };
810 Объявляет — TArray<TPair<FName, FGetStatFunc>> StatsToWrite = { { "WorldPackage", [InWorld](FWorldPartitionActorDescInstance* InActorDescInstance, const FHLODActorDesc& InActorDesc) { return InWorld->GetPackage()->GetName(); } }, { "Name", [](FWorldPartitionActorDescInstance* InActorDescInstance, const FHLODActorDesc& InActorDesc) { return InActorDescInstance->GetActorLabelString(); } }, { "HLODLayer", [](FWorldPartitionActorDescInstance* InActorDescInstance, const FHLODActorDesc& InActorDesc) { return InActorDesc.GetSourceHLODLayer().GetAssetName().ToString(); }}, { "SpatiallyLoaded", [](FWorldPartitionActorDescInstance* InActorDescInstance, const FHLODActorDesc& InActorDesc) { return InActorDescInstance->GetIsSpatiallyLoaded() ? TEXT("true") : TEXT("false"); } }, { "DataLayers", [&GetDataLayerShortName](FWorldPartitionActorDescInstance* InActorDescInstance, const FHLODActorDesc& InActorDesc) { return FString::JoinBy(InActorDescInstance->GetDataLayerInstanceNames().ToArray(), TEXT(" | "), GetDataLayerShortName); }}, GetHLODStat(FWorldPartitionHLODStats::InputActorCount), GetHLODStat(FWorldPartitionHLODStats::InputTriangleCount), GetHLODStat(FWorldPartitionHLODStats::InputVertexCount), GetHLODStat(FWorldPartitionHLODStats::MeshInstanceCount), GetHLODStat(FWorldPartitionHLODStats::MeshNaniteTriangleCount), GetHLODStat(FWorldPartitionHLODStats::MeshNaniteVertexCount), GetHLODStat(FWorldPartitionHLODStats::MeshTriangleCount), GetHLODStat(FWorldPartitionHLODStats::MeshVertexCount), GetHLODStat(FWorldPartitionHLODStats::MeshUVChannelCount), GetHLODStat(FWorldPartitionHLODStats::MaterialBaseColorTextureSize), GetHLODStat(FWorldPartitionHLODStats::MaterialNormalTextureSize), GetHLODStat(FWorldPartitionHLODStats::MaterialEmissiveTextureSize), GetHLODStat(FWorldPartitionHLODStats::MaterialMetallicTextureSize), GetHLODStat(FWorldPartitionHLODStats::MaterialRoughnessTextureSize), GetHLODStat(FWorldPartitionHLODStats::MaterialSpecularTextureSize), GetHLODStat(FWorldPartitionHLODStats::MemoryMeshResourceSizeBytes), GetHLODStat(FWorldPartitionHLODStats::MemoryTexturesResourceSizeBytes), GetHLODStat(FWorldPartitionHLODStats::MemoryDiskSizeBytes), GetHLODStat(FWorldPartitionHLODStats::BuildTimeLoadMilliseconds), GetHLODStat(FWorldPartitionHLODStats::BuildTimeBuildMilliseconds), GetHLODStat(FWorldPartitionHLODStats::BuildTimeTotalMilliseconds) };
845 Объявляет — FStringOutputDevice Output;
848 Если (!IFileManager::Get().FileExists(*InFilename))
850   Объявляет — const FString StatHeader = FString::JoinBy(StatsToWrite, TEXT(","), [](const TPair<FName, FGetStatFunc>& Pair) { return Pair.Key.ToString(); });
851   Вызывает Output.Logf(TEXT("%s" LINE_TERMINATOR_ANSI), *StatHeader)
855 Цикл — for (FActorDescContainerInstanceCollection::TIterator<AWorldPartitionHLOD> HLODIterator(WorldPartition); HLODIterator; ++HLODIterator)
857   Объявляет — const FString StatLine = FString::JoinBy(StatsToWrite, TEXT(","), [&HLODIterator](const TPair<FName, FGetStatFunc>& Pair) { const FHLODActorDesc& HLODActorDesc = *(FHLODActorDesc*)HLODIterator->GetActorDesc(); return Pair.Value(*HLODIterator, HLODActorDesc); });
862   Вызывает Output.Logf(TEXT("%s" LINE_TERMINATOR_ANSI), *StatLine)
866 Возвращает FFileHelper::SaveStringToFile(Output, *InFilename, FFileHelper::EEncodingOptions::AutoDetect, &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
```

<a id="sym-1150080"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921802

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 795 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921802(FName InStatName)
```

Лямбда AST · строки 795–800

```
794 Захват лямбды — []
796 Возвращает TPair<FName, FGetStatFunc>(InStatName, [InStatName](FWorldPartitionActorDescInstance* InActorDescInstance, const FHLODActorDesc& InActorDesc) { return FString::Printf(TEXT("%lld"), InActorDesc.GetStat(InStatName)); })
```

<a id="sym-1150081"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921802::__anon6ba01f921902

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 797 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921802::__anon6ba01f921902(FWorldPartitionActorDescInstance* InActorDescInstance, const FHLODActorDesc& InActorDesc)
```

Лямбда AST · строки 797–799

```
796 Захват лямбды — [InStatName]
798 Возвращает FString::Printf(TEXT("%lld"), InActorDesc.GetStat(InStatName))
```

<a id="sym-1150082"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921a02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 805 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921a02(FName DataLayerInstanceName)
```

Лямбда AST · строки 805–808

```
804 Захват лямбды — [DataLayerManager]
806 Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerManager ? DataLayerManager->GetDataLayerInstance(DataLayerInstanceName) : nullptr;
807 Возвращает DataLayerInstance ? DataLayerInstance->GetDataLayerShortName() : DataLayerInstanceName.ToString()
```

<a id="sym-1150083"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921b02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 812 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921b02()
```

Лямбда AST · строки 812–812

```
812 Захват лямбды — [InWorld]
812 Возвращает InWorld->GetPackage()->GetName()
```

<a id="sym-1150084"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921c02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 813 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921c02()
```

Лямбда AST · строки 813–813

```
813 Захват лямбды — []
813 Возвращает InActorDescInstance->GetActorLabelString()
```

<a id="sym-1150085"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921d02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 814 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921d02()
```

Лямбда AST · строки 814–814

```
814 Захват лямбды — []
814 Возвращает InActorDesc.GetSourceHLODLayer().GetAssetName().ToString()
```

<a id="sym-1150086"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921e02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 815 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921e02()
```

Лямбда AST · строки 815–815

```
815 Захват лямбды — []
815 Возвращает InActorDescInstance->GetIsSpatiallyLoaded() ? TEXT("true") : TEXT("false")
```

<a id="sym-1150087"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921f02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 816 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f921f02()
```

Лямбда AST · строки 816–816

```
816 Захват лямбды — [&GetDataLayerShortName]
816 Возвращает FString::JoinBy(InActorDescInstance->GetDataLayerInstanceNames().ToArray(), TEXT(" | "), GetDataLayerShortName)
```

<a id="sym-1150088"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f922002

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 850 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f922002(const TPair<FName, FGetStatFunc>& Pair)
```

Лямбда AST · строки 850–850

```
850 Захват лямбды — []
850 Возвращает Pair.Key.ToString()
```

<a id="sym-1150089"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f922102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 858 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODStats::__anon6ba01f922102(const TPair<FName, FGetStatFunc>& Pair)
```

Лямбда AST · строки 858–861

```
857 Захват лямбды — [&HLODIterator]
859 Объявляет — const FHLODActorDesc& HLODActorDesc = *(FHLODActorDesc*)HLODIterator->GetActorDesc();
860 Возвращает Pair.Value(*HLODIterator, HLODActorDesc)
```

<a id="sym-1150090"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODInputStats

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 869 · function

```
bool UWorldPartitionHLODEditorSubsystem::WriteHLODInputStats(UWorld * InWorld,const FString & InFilename)
```

AST с фрагментами · строки 869–946

```
871 Объявляет — UWorldPartition* WorldPartition = InWorld->GetWorldPartition();
872 Если (!WorldPartition)
874   Возвращает false
877 Объявляет — FWorldPartitionHelpers::FForEachActorWithLoadingParams ForEachActorWithLoadingParams;
878 Записывает в ForEachActorWithLoadingParams.ActorClasses значение { AWorldPartitionHLOD::StaticClass() }
880 Объявляет — TMap<TPair<int32, FName>, FHLODBuildInputReferencedAssets> BuildersReferencedAssets;
883 Вызывает FWorldPartitionHelpers::ForEachActorWithLoading(WorldPartition, [WorldPartition, &BuildersReferencedAssets](const FWorldPartitionActorDescInstance* ActorDescInstance) { AWorldPartitionHLOD* HLODActor = Cast<AWorldPartitionHLOD>(ActorDescInstance->GetActor()); if (!HLODActor) { UE_LOGF(LogHLODEditorSubsystem, Error, "HLOD actor failed to load: %ls (%ls)", *ActorDescInstance->GetActorNameString(), *ActorDescInstance->GetActorPackage().ToString()); return false; } const FHLODBuildInputStats& InputStats = HLODActor->GetInputStats(); for (const TPair<FName, FHLODBuildInputReferencedAssets>& Entry : InputStats.BuildersReferencedAssets) { FHLODBuildInputReferencedAssets& BuilderReferencedAssets = BuildersReferencedAssets.FindOrAdd(TPair<int32, FName>(HLODActor->GetLODLevel(), Entry.Key)); for (const TPair<FTopLevelAssetPath, uint32>& ReferencedMesh : Entry.Value.StaticMeshes) { BuilderReferencedAssets.StaticMeshes.FindOrAdd(ReferencedMesh.Key) += ReferencedMesh.Value; } } return true; }, ForEachActorWithLoadingParams)
906 Объявляет — FStringOutputDevice Output;
908 Вызывает Output.Logf(TEXT("HLODLevel,BuilderName,AssetName,RefCount,LastLODTriCount,LastLODVtxCount" LINE_TERMINATOR_ANSI))
910 Вызывает BuildersReferencedAssets.KeySort([](const TPair<int32, FName>& PairA, const TPair<int32, FName> PairB) { if (PairA.Key != PairB.Key) { return PairA.Key < PairB.Key; } return PairA.Value.LexicalLess(PairB.Value); })
920 Перебор — for (TPair<TPair<int32,FName>, FHLODBuildInputReferencedAssets>& Entry : BuildersReferencedAssets)
922   Вызывает Entry.Value.StaticMeshes.KeySort(FTopLevelAssetPathFastLess())
924   Перебор — for (const TPair<FTopLevelAssetPath, uint32>& ReferencedMesh : Entry.Value.StaticMeshes)
926     Объявляет — const FTopLevelAssetPath& StaticMeshAssetPath = ReferencedMesh.Key;
928     Объявляет — UObject* LoadedObject = StaticLoadAsset(UObject::StaticClass(), StaticMeshAssetPath, LOAD_NoWarn);
929     Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(LoadedObject))
931       Объявляет — const FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
932       Объявляет — const bool bHasRenderData = RenderData && !RenderData->LODResources.IsEmpty();
933       Если (bHasRenderData)
935         Объявляет — const int32 LODIndex = StaticMesh->GetNumLODs() - 1;
936         Объявляет — const int64 LastLODTriCount = RenderData->LODResources[LODIndex].GetNumTriangles();
937         Объявляет — const int64 LastLODVtxCount = RenderData->LODResources[LODIndex].GetNumVertices();
938         Вызывает Output.Logf(TEXT("HLOD%d,%s,%s,%d,%d,%d" LINE_TERMINATOR_ANSI), Entry.Key.Key, *Entry.Key.Value.ToString(), *StaticMeshAssetPath.GetPackageName().ToString(), ReferencedMesh.Value, LastLODTriCount, LastLODVtxCount)
945 Возвращает FFileHelper::SaveStringToFile(Output, *InFilename)
```

<a id="sym-1150091"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODInputStats::__anon6ba01f922202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 884 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODInputStats::__anon6ba01f922202(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 884–904

```
883 Захват лямбды — [WorldPartition, &BuildersReferencedAssets]
885 Объявляет — AWorldPartitionHLOD* HLODActor = Cast<AWorldPartitionHLOD>(ActorDescInstance->GetActor());
886 Если (!HLODActor)
888   Вызывает UE_LOGF(LogHLODEditorSubsystem, Error, "HLOD actor failed to load: %ls (%ls)", *ActorDescInstance->GetActorNameString(), *ActorDescInstance->GetActorPackage().ToString())
889   Возвращает false
892 Объявляет — const FHLODBuildInputStats& InputStats = HLODActor->GetInputStats();
894 Перебор — for (const TPair<FName, FHLODBuildInputReferencedAssets>& Entry : InputStats.BuildersReferencedAssets)
896   Объявляет — FHLODBuildInputReferencedAssets& BuilderReferencedAssets = BuildersReferencedAssets.FindOrAdd(TPair<int32, FName>(HLODActor->GetLODLevel(), Entry.Key));
897   Перебор — for (const TPair<FTopLevelAssetPath, uint32>& ReferencedMesh : Entry.Value.StaticMeshes)
899     Обновляет BuilderReferencedAssets.StaticMeshes.FindOrAdd(ReferencedMesh.Key) операцией += с ReferencedMesh.Value
903 Возвращает true
```

<a id="sym-1150092"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODInputStats::__anon6ba01f922302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 911 · function

```
UWorldPartitionHLODEditorSubsystem::WriteHLODInputStats::__anon6ba01f922302(const TPair<int32, FName>& PairA, const TPair<int32, FName> PairB)
```

Лямбда AST · строки 911–918

```
910 Захват лямбды — []
912 Если (PairA.Key != PairB.Key)
914   Возвращает PairA.Key < PairB.Key
917 Возвращает PairA.Value.LexicalLess(PairB.Value)
```

<a id="sym-1150093"></a>

## __anon6ba01f922402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 952 · function

```
__anon6ba01f922402(const TArray<FString>& Args)
```

Лямбда AST · строки 952–966

```
951 Захват лямбды — []
953 Объявляет — const FString HLODStatsOutputFilename = FPaths::ProjectLogDir() / TEXT("WorldPartition") / FString::Printf(TEXT("HLODStats-%08x-%s.csv"), FPlatformProcess::GetCurrentProcessId(), *FDateTime::Now().ToString());
955 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
957   Если (UWorld* World = Context.World())
959     Объявляет — IWorldPartitionEditorModule::FWriteHLODStatsParams Params;
960     Записывает в Params.World значение World
961     Записывает в Params.StatsType значение IWorldPartitionEditorModule::FWriteHLODStatsParams::EStatsType::Default
962     Записывает в Params.Filename значение HLODStatsOutputFilename
963     Вызывает UWorldPartitionHLODEditorSubsystem::WriteHLODStats(Params)
```

<a id="sym-1150094"></a>

## __anon6ba01f922502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODEditorSubsystem.cpp, строка 973 · function

```
__anon6ba01f922502(const TArray<FString>& Args)
```

Лямбда AST · строки 973–987

```
972 Захват лямбды — []
974 Объявляет — const FString HLODStatsOutputFilename = FPaths::ProjectLogDir() / TEXT("WorldPartition") / FString::Printf(TEXT("HLODInputStats-%08x-%s.csv"), FPlatformProcess::GetCurrentProcessId(), *FDateTime::Now().ToString());
976 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
978   Если (UWorld* World = Context.World())
980     Объявляет — IWorldPartitionEditorModule::FWriteHLODStatsParams Params;
981     Записывает в Params.World значение World
982     Записывает в Params.StatsType значение IWorldPartitionEditorModule::FWriteHLODStatsParams::EStatsType::InputDetails
983     Записывает в Params.Filename значение HLODStatsOutputFilename
984     Вызывает UWorldPartitionHLODEditorSubsystem::WriteHLODStats(Params)
```

<a id="sym-1150095"></a>

## UHLODLayerFactory::UHLODLayerFactory

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODLayerFactory.cpp, строка 12 · function

```
UHLODLayerFactory::UHLODLayerFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–20

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение UHLODLayer::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
19 Записывает в bEditorImport значение false
```

<a id="sym-1150096"></a>

## UHLODLayerFactory::FactoryCreateNew

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODLayerFactory.cpp, строка 22 · function

```
UObject * UHLODLayerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–43

```
24 Объявляет — UHLODLayer* HLODLayer = nullptr;
26 Если (UHLODLayer* HLODLayerTemplate = UHLODLayer::GetEngineDefaultHLODLayersSetup())
28   Записывает в HLODLayer значение DuplicateObject<UHLODLayer>(HLODLayerTemplate, InParent, Name)
29   Вызывает HLODLayer->ClearFlags(RF_AllFlags)
30   Вызывает HLODLayer->SetFlags(Flags)
33   Вызывает HLODLayer->SetParentLayer(nullptr)
36 Если (!HLODLayer)
38   Записывает в HLODLayer значение NewObject<UHLODLayer>(InParent, Class, Name, Flags)
41 Вызывает check(HLODLayer)
42 Возвращает HLODLayer
```

<a id="sym-1150097"></a>

## FLoaderAdapterHLOD::FLoaderAdapterHLOD

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODLoaderAdapter.cpp, строка 17 · function

```
FLoaderAdapterHLOD::FLoaderAdapterHLOD(UWorld * InWorld)
```

AST · строки 17–21

```
18 Инициализирует — : ILoaderAdapter(InWorld)
20 Вызывает Load()
```

<a id="sym-1150098"></a>

## FLoaderAdapterHLOD::ForEachActor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODLoaderAdapter.cpp, строка 23 · function

```
void FLoaderAdapterHLOD::ForEachActor(TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

AST · строки 23–31

```
25 Объявляет — UWorldPartition* WorldPartition = GetWorld()->GetWorldPartition();
27 Цикл — for (FActorDescContainerInstanceCollection::TIterator<AWorldPartitionHLOD> HLODIterator(WorldPartition); HLODIterator; ++HLODIterator)
29   Вызывает InOperation(FWorldPartitionHandle(WorldPartition, HLODIterator->GetGuid()))
```

<a id="sym-1150099"></a>

## FLoaderAdapterHLOD::PassActorDescFilter

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/HLODLoaderAdapter.cpp, строка 33 · function

```
bool FLoaderAdapterHLOD::PassActorDescFilter(const FWorldPartitionHandle & ActorHandle) const
```

AST · строки 33–60

```
37 Объявляет — const FHLODActorDesc* HLODActorDesc = static_cast<const FHLODActorDesc*>(ActorHandle->GetActorDesc());
38 Если (HLODActorDesc)
40   Объявляет — FSoftObjectPath HLODLayerPath(HLODActorDesc->GetSourceHLODLayer());
41   Если (UHLODLayer* HLODLayer = Cast<UHLODLayer>(HLODLayerPath.TryLoad()))
43     Выбор ветви — switch (HLODLayer->GetEditorLoadingBehavior())
45       Ветка EHLODLayerEditorLoadingBehavior::ForceLoaded
46         Возвращает true
47       Ветка EHLODLayerEditorLoadingBehavior::ForceNotLoaded
48         Возвращает false
49       Ветка EHLODLayerEditorLoadingBehavior::Default
50       Ветка default
51         Если (!HLODActorDesc->GetIsSpatiallyLoaded() || HLODLayer->GetLayerType() != EHLODLayerType::Instancing)
53           Возвращает true
59 Возвращает false
```

<a id="sym-1150100"></a>

## SHLODClipWrapper::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODClipWrapper.h, строка 16 · function

```
SHLODClipWrapper::SLATE_BEGIN_ARGS(SHLODClipWrapper)
```

AST · строки 16–18

```
17 Инициализирует — : _WipePosition(0.5f)
18 Пустое тело функции.
```

<a id="sym-1150101"></a>

## SHLODClipWrapper::SLATE_DEFAULT_SLOT

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODClipWrapper.h, строка 19 · function

```
SHLODClipWrapper::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 19–33

```
25 Записывает в WipePosition значение InArgs._WipePosition
27 Операция — ChildSlot [ InArgs._Content.Widget ]
32 Вызывает SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-1150102"></a>

## SHLODClipWrapper::OnPaint

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODClipWrapper.h, строка 35 · function

```
int32 SHLODClipWrapper::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 35–50

```
37 Объявляет — const FVector2D AbsPos = AllottedGeometry.GetAbsolutePosition();
38 Объявляет — const FVector2D AbsSize = AllottedGeometry.GetAbsoluteSize();
39 Объявляет — const float WipeAbsX = AbsPos.X + AbsSize.X * WipePosition.Get();
41 Объявляет — FSlateRect ClipRect(WipeAbsX, AbsPos.Y, AbsPos.X + AbsSize.X, AbsPos.Y + AbsSize.Y);
42 Объявляет — FSlateClippingZone ClipZone(ClipRect);
43 Вызывает ClipZone.SetShouldIntersectParent(true)
45 Вызывает OutDrawElements.PushClip(ClipZone)
46 Объявляет — int32 Result = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
47 Вызывает OutDrawElements.PopClip()
49 Возвращает Result
```

<a id="sym-1150103"></a>

## PopulateHLODCompareViewModesMenu

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.cpp, строка 13 · function

```
void PopulateHLODCompareViewModesMenu(UToolMenu * InMenu)
```

AST · строки 13–40

```
15 Объявляет — const FHLODCompareCommands& Commands = FHLODCompareCommands::Get();
16 Объявляет — const FName StyleSetName = FAppStyle::GetAppStyleSetName();
18 Объявляет — auto ViewModeIcon = [&StyleSetName](const TCHAR* IconName) -> FSlateIcon { return FSlateIcon(StyleSetName, IconName); };
25 Объявляет — FToolMenuSection& Section = InMenu->AddSection("ViewMode", LOCTEXT("ViewModeHeader", "View Mode"));
26 Вызывает Section.AddMenuEntry(Commands.ViewModeLit, TAttribute<FText>(), TAttribute<FText>(), ViewModeIcon(TEXT("EditorViewport.LitMode")))
27 Вызывает Section.AddMenuEntry(Commands.ViewModeWireframe, TAttribute<FText>(), TAttribute<FText>(), ViewModeIcon(TEXT("EditorViewport.WireframeMode")))
32 Объявляет — FSlateIcon BufferIcon = ViewModeIcon(TEXT("EditorViewport.VisualizeBufferMode"));
33 Объявляет — FToolMenuSection& Section = InMenu->AddSection("BufferVisualization", LOCTEXT("BufferVisualizationHeader", "Buffer Visualization"));
34 Вызывает Section.AddMenuEntry(Commands.ViewModeBaseColor, TAttribute<FText>(), TAttribute<FText>(), BufferIcon)
35 Вызывает Section.AddMenuEntry(Commands.ViewModeMetallic, TAttribute<FText>(), TAttribute<FText>(), BufferIcon)
36 Вызывает Section.AddMenuEntry(Commands.ViewModeRoughness, TAttribute<FText>(), TAttribute<FText>(), BufferIcon)
37 Вызывает Section.AddMenuEntry(Commands.ViewModeSpecular, TAttribute<FText>(), TAttribute<FText>(), BufferIcon)
38 Вызывает Section.AddMenuEntry(Commands.ViewModeWorldNormal, TAttribute<FText>(), TAttribute<FText>(), BufferIcon)
```

<a id="sym-1150104"></a>

## PopulateHLODCompareViewModesMenu::__anon8b4352760102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.cpp, строка 19 · function

```
FSlateIcon PopulateHLODCompareViewModesMenu::__anon8b4352760102(const TCHAR* IconName)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [&StyleSetName]
20 Возвращает FSlateIcon(StyleSetName, IconName)
```

<a id="sym-1150105"></a>

## SHLODCompareViewport::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.cpp, строка 42 · function

```
void SHLODCompareViewport::Construct(const FArguments & InArgs)
```

AST · строки 42–48

```
44 Записывает в PreviewScene значение InArgs._PreviewScene
45 Записывает в CompareWindow значение InArgs._CompareWindow
47 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
```

<a id="sym-1150106"></a>

## SHLODCompareViewport::OnKeyDown

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.cpp, строка 50 · function

```
FReply SHLODCompareViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 50–71

```
55 Если (PriorityCommandList.IsValid() && PriorityCommandList->ProcessCommandBindings(InKeyEvent))
57   Возвращает FReply::Handled()
61 Если (InKeyEvent.IsAltDown())
63   Объявляет — const FKey Key = InKeyEvent.GetKey();
64   Если (Key == EKeys::Eight || Key == EKeys::Nine || Key == EKeys::Zero)
66     Возвращает FReply::Handled()
70 Возвращает SEditorViewport::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1150107"></a>

## SHLODCompareViewport::MakeEditorViewportClient

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.cpp, строка 73 · function

```
TSharedRef<FEditorViewportClient> SHLODCompareViewport::MakeEditorViewportClient()
```

AST · строки 73–77

```
75 Записывает в CompareViewportClient значение MakeShareable(new FHLODCompareViewportClient(PreviewScene.Get(), SharedThis(this), CompareWindow))
76 Возвращает CompareViewportClient.ToSharedRef()
```

<a id="sym-1150108"></a>

## SHLODCompareViewport::BuildExternalViewModeToolbar

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.cpp, строка 79 · function

```
TSharedRef<SWidget> SHLODCompareViewport::BuildExternalViewModeToolbar(const TSharedPtr<FUICommandList> & InCommandList)
```

AST · строки 79–141

```
81 Объявляет — const FName ViewportToolbarName = "HLODCompare.ViewportToolbar";
83 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
85   Объявляет — UToolMenu* ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar );
88   Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
90   Объявляет — FToolMenuSection& ToolbarSection = ViewportToolbarMenu->AddSection("Right");
91   Записывает в ToolbarSection.Alignment значение EToolMenuSectionAlign::Last
94   Вызывает ToolbarSection.AddEntry(FToolMenuEntry::InitDynamicEntry("DynamicViewModes", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { UUnrealEdViewportToolbarContext* Context = InSection.FindContext<UUnrealEdViewportToolbarContext>(); if (!Context) { return; } TAttribute<FText> LabelAttribute = TAttribute<FText>::CreateLambda( [WeakViewport = Context->Viewport]() { return UE::UnrealEd::GetViewModesSubmenuLabel(WeakViewport); }); TAttribute<FSlateIcon> IconAttribute = TAttribute<FSlateIcon>::CreateLambda( [WeakViewport = Context->Viewport]() { return UE::UnrealEd::GetViewModesSubmenuIcon(WeakViewport); }); InSection.AddSubMenu( "ViewModes", LabelAttribute, LOCTEXT("ViewModesSubmenuTooltip", "View mode settings for the current viewport."), FNewToolMenuDelegate::CreateStatic(&PopulateHLODCompareViewModesMenu), false, IconAttribute ); })))
127 Объявляет — FToolMenuContext ViewportToolbarContext;
129 Если (InCommandList.IsValid())
131   Вызывает ViewportToolbarContext.AppendCommandList(InCommandList)
134 Объявляет — UUnrealEdViewportToolbarContext* ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
136 Записывает в ContextObject->bShowCoordinateSystemControls значение false
137 Вызывает ViewportToolbarContext.AddObject(ContextObject)
140 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext)
```

<a id="sym-1150109"></a>

## SHLODCompareViewport::BuildExternalViewModeToolbar::__anon8b4352760202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.cpp, строка 97 · function

```
SHLODCompareViewport::BuildExternalViewModeToolbar::__anon8b4352760202(FToolMenuSection& InSection)
```

Лямбда AST · строки 97–124

```
96 Захват лямбды — []
98 Объявляет — UUnrealEdViewportToolbarContext* Context = InSection.FindContext<UUnrealEdViewportToolbarContext>();
99 Если (!Context)
101   Завершает вызов без значения
104 Объявляет — TAttribute<FText> LabelAttribute = TAttribute<FText>::CreateLambda( [WeakViewport = Context->Viewport]() { return UE::UnrealEd::GetViewModesSubmenuLabel(WeakViewport); });
110 Объявляет — TAttribute<FSlateIcon> IconAttribute = TAttribute<FSlateIcon>::CreateLambda( [WeakViewport = Context->Viewport]() { return UE::UnrealEd::GetViewModesSubmenuIcon(WeakViewport); });
116 Вызывает InSection.AddSubMenu( "ViewModes", LabelAttribute, LOCTEXT("ViewModesSubmenuTooltip", "View mode settings for the current viewport."), FNewToolMenuDelegate::CreateStatic(&PopulateHLODCompareViewModesMenu), false, IconAttribute )
```

<a id="sym-1150110"></a>

## SHLODCompareViewport::BuildExternalViewModeToolbar::__anon8b4352760202::__anon8b4352760302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.cpp, строка 106 · function

```
SHLODCompareViewport::BuildExternalViewModeToolbar::__anon8b4352760202::__anon8b4352760302()
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [WeakViewport = Context->Viewport]
107 Возвращает UE::UnrealEd::GetViewModesSubmenuLabel(WeakViewport)
```

<a id="sym-1150111"></a>

## SHLODCompareViewport::BuildExternalViewModeToolbar::__anon8b4352760202::__anon8b4352760402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.cpp, строка 112 · function

```
SHLODCompareViewport::BuildExternalViewModeToolbar::__anon8b4352760202::__anon8b4352760402()
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [WeakViewport = Context->Viewport]
113 Возвращает UE::UnrealEd::GetViewModesSubmenuIcon(WeakViewport)
```

<a id="sym-1150112"></a>

## SHLODCompareViewport::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.h, строка 14 · function

```
SHLODCompareViewport::SLATE_BEGIN_ARGS(SHLODCompareViewport)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1150113"></a>

## SHLODCompareViewport::SLATE_ARGUMENT

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.h, строка 15 · prototype

```
SHLODCompareViewport::SLATE_ARGUMENT(TSharedPtr<FPreviewScene>,PreviewScene)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1150114"></a>

## SHLODCompareViewport::GetCompareViewportClient

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.h, строка 21 · function

```
TSharedPtr<FHLODCompareViewportClient> SHLODCompareViewport::GetCompareViewportClient() const
```

AST · строки 21–21

```
21 Возвращает CompareViewportClient
```

<a id="sym-1150115"></a>

## SHLODCompareViewport::BuildExternalViewModeToolbar

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.h, строка 24 · prototype

```
TSharedRef<SWidget> SHLODCompareViewport::BuildExternalViewModeToolbar(const TSharedPtr<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150108)

Комментарий исходника

```
Build a standalone view mode toolbar widget for this viewport (used by SHLODCompareWindow).
```

<a id="sym-1150116"></a>

## SHLODCompareViewport::SetPriorityCommandList

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.h, строка 27 · function

```
void SHLODCompareViewport::SetPriorityCommandList(const TSharedPtr<FUICommandList> & InCommandList)
```

Выполняет присваивание PriorityCommandList из InCommandList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в PriorityCommandList значение InCommandList
```

<a id="sym-1150117"></a>

## SHLODCompareViewport::MakeEditorViewportClient

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.h, строка 30 · prototype

```
TSharedRef<FEditorViewportClient> SHLODCompareViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150107)

<a id="sym-1150118"></a>

## SHLODCompareViewport::BuildViewportToolbar

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.h, строка 31 · function

```
TSharedPtr<SWidget> SHLODCompareViewport::BuildViewportToolbar()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-1150119"></a>

## SHLODCompareViewport::OnKeyDown

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareViewport.h, строка 32 · prototype

```
FReply SHLODCompareViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150106)

<a id="sym-1150120"></a>

## SHLODCompareWindow::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 32 · function

```
void SHLODCompareWindow::Construct(const FArguments & InArgs)
```

AST · строки 32–265

```
34 Записывает в HLODActors значение InArgs._HLODActors
36 Записывает в SourcePreviewScene значение MakeShared<FPreviewScene>(FPreviewScene::ConstructionValues() .SetCreateDefaultLighting(true) .SetCreatePhysicsScene(false) .ShouldSimulatePhysics(false) .SetTransactional(false))
42 Записывает в HLODPreviewScene значение MakeShared<FPreviewScene>(FPreviewScene::ConstructionValues() .SetCreateDefaultLighting(true) .SetCreatePhysicsScene(false) .ShouldSimulatePhysics(false) .SetTransactional(false))
48 Объявляет — TSharedPtr<SHLODCompareWindow> ThisPtr = SharedThis(this);
50 Операция — ChildSlot [ SNew(SVerticalBox) // Labels row + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .Padding(8.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("SourceActorsLabel", "Source Actors")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 11)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .Padding(8.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("HLODLabel", "HLOD")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 11)) ] ] // Toolbar row: view mode selector (left) + Go to HLOD distance button (right) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ViewModeToolbarContainer, SBox) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(8.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("GoToHLODDistance", "Go to HLOD Distance")) .ToolTipText(LOCTEXT("GoToHLODDistance_Tooltip", "Move camera to the distance at which the HLOD first becomes visible")) .OnClicked(this, &SHLODCompareWindow::OnGoToMinVisibleDistance) ] ] // Wipe overlay viewports + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SOverlay) // Z=0: Source viewport (full area, receives all input) + SOverlay::Slot() [ SAssignNew(SourceViewport, SHLODCompareViewport) .PreviewScene(SourcePreviewScene) .CompareWindow(ThisPtr) ] // Z=1: Clipped HLOD viewport (HitTestInvisible so input passes through) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ClipWrapper, SHLODClipWrapper) .WipePosition(TAttribute<float>::CreateLambda([this]() { return WipePosition; })) [ SAssignNew(HLODViewport, SHLODCompareViewport) .PreviewScene(HLODPreviewScene) .CompareWindow(ThisPtr) ] ] // Z=2: Wipe handle via SCanvas + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SCanvas) + SCanvas::Slot() .Position(TAttribute<FVector2D>::CreateLambda([this]() { // Get canvas geometry to compute pixel position float Width = 1.0f; if (SourceViewport.IsValid()) { Width = FMath::Max(SourceViewport->GetTickSpaceGeometry().GetLocalSize().X, 1.0f); } float HandleX = Width * WipePosition - 6.0f; // center 12px handle on wipe line return FVector2D(HandleX, 0.0); })) .Size(TAttribute<FVector2D>::CreateLambda([this]() { float Height = 1.0f; if (SourceViewport.IsValid()) { Height = FMath::Max(SourceViewport->GetTickSpaceGeometry().GetLocalSize().Y, 1.0f); } return FVector2D(12.0, Height); })) [ SNew(SHLODWipeHandle) .OnWipePositionChanged(FOnWipePositionChanged::CreateSP(this, &SHLODCompareWindow::OnWipePositionChanged)) ] ] ] // Status text (hidden by default) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SAssignNew(StatusText, STextBlock) .ColorAndOpacity(FLinearColor::Yellow) .Visibility(EVisibility::Collapsed) ] // Distance ruler (bottom of window) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SHLODDistanceRuler) .SourceMinDrawDistance(TAttribute<float>::CreateSP(this, &SHLODCompareWindow::GetSourceMinDrawDistance)) .HLODMinVisibleDistance(TAttribute<float>::CreateSP(this, &SHLODCompareWindow::GetHLODMinVisibleDistance)) .CameraDistance(TAttribute<float>::CreateSP(this, &SHLODCompareWindow::GetCameraDistanceToBounds)) .SourceZoneLabel(TAttribute<FString>::CreateSP(this, &SHLODCompareWindow::GetSourceZoneLabel)) .HLODZoneLabel(TAttribute<FString>::CreateSP(this, &SHLODCompareWindow::GetHLODZoneLabel)) .WorldToMeters(TAttribute<float>::CreateLambda([]() { UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr; return (World && World->GetWorldSettings()) ? World->GetWorldSettings()->WorldToMeters : 100.0f; })) ] ]
196 Вызывает BindCommands()
199 Если (SourceViewport.IsValid())
201   Вызывает ViewModeToolbarContainer->SetContent(SourceViewport->BuildExternalViewModeToolbar(CommandList))
205 Если (SourceViewport.IsValid() && CommandList.IsValid())
207   Вызывает SourceViewport->SetPriorityCommandList(CommandList)
211 Если (SourceViewport.IsValid() && HLODViewport.IsValid())
213   Объявляет — TSharedPtr<FHLODCompareViewportClient> SourceClient = SourceViewport->GetCompareViewportClient();
214   Объявляет — TSharedPtr<FHLODCompareViewportClient> HLODClient = HLODViewport->GetCompareViewportClient();
215   Если (SourceClient.IsValid() && HLODClient.IsValid())
217     Вызывает HLODClient->SetSiblingClient(SourceClient)
222 Объявляет — bool bSourceOk = PopulateSourceScene();
223 Объявляет — bool bHLODOk = PopulateHLODScene();
225 Если (!bSourceOk)
227   Вызывает StatusText->SetText(LOCTEXT("SourceLoadFailed", "Warning: Failed to load source actors. Left side of wipe may be empty."))
228   Вызывает StatusText->SetVisibility(EVisibility::Visible)
230 Иначе
230   Если (!bHLODOk)
232     Вызывает StatusText->SetText(LOCTEXT("HLODLoadFailed", "Warning: HLOD actor has no visual components. Right side of wipe may be empty."))
233     Вызывает StatusText->SetVisibility(EVisibility::Visible)
236 Вызывает CopyWorldLighting()
237 Вызывает FocusCamerasOnContent()
240 Если (SourceViewport.IsValid())
242   Объявляет — TWeakPtr<SHLODCompareViewport> WeakViewport = SourceViewport;
243   Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda( [WeakViewport](double, float) -> EActiveTimerReturnType { if (TSharedPtr<SHLODCompareViewport> Viewport = WeakViewport.Pin()) { FSlateApplication::Get().SetKeyboardFocus(Viewport); } return EActiveTimerReturnType::Stop; }))
255 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
257   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
258   Записывает в OnMapChangedHandle значение LevelEditor.OnMapChanged().AddSP(this, &SHLODCompareWindow::OnMapChanged)
264 Записывает в OnEditorPreExitHandle значение FEditorDelegates::OnEditorPreExit.AddSP(this, &SHLODCompareWindow::OnEditorPreExit)
```

<a id="sym-1150121"></a>

## SHLODCompareWindow::Construct::__anon8b3002ae0102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 124 · function

```
SHLODCompareWindow::Construct::__anon8b3002ae0102()
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this]
124 Возвращает WipePosition
```

<a id="sym-1150122"></a>

## SHLODCompareWindow::Construct::__anon8b3002ae0202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 140 · function

```
SHLODCompareWindow::Construct::__anon8b3002ae0202()
```

Лямбда AST · строки 140–149

```
139 Захват лямбды — [this]
142 Объявляет — float Width = 1.0f;
143 Если (SourceViewport.IsValid())
145   Записывает в Width значение FMath::Max(SourceViewport->GetTickSpaceGeometry().GetLocalSize().X, 1.0f)
147 Объявляет — float HandleX = Width * WipePosition - 6.0f;
148 Возвращает FVector2D(HandleX, 0.0)
```

<a id="sym-1150123"></a>

## SHLODCompareWindow::Construct::__anon8b3002ae0302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 151 · function

```
SHLODCompareWindow::Construct::__anon8b3002ae0302()
```

Лямбда AST · строки 151–158

```
150 Захват лямбды — [this]
152 Объявляет — float Height = 1.0f;
153 Если (SourceViewport.IsValid())
155   Записывает в Height значение FMath::Max(SourceViewport->GetTickSpaceGeometry().GetLocalSize().Y, 1.0f)
157 Возвращает FVector2D(12.0, Height)
```

<a id="sym-1150124"></a>

## SHLODCompareWindow::Construct::__anon8b3002ae0402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 188 · function

```
SHLODCompareWindow::Construct::__anon8b3002ae0402()
```

Лямбда AST · строки 188–191

```
187 Захват лямбды — []
189 Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
190 Возвращает (World && World->GetWorldSettings()) ? World->GetWorldSettings()->WorldToMeters : 100.0f
```

<a id="sym-1150125"></a>

## SHLODCompareWindow::Construct::__anon8b3002ae0502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 245 · function

```
EActiveTimerReturnType SHLODCompareWindow::Construct::__anon8b3002ae0502(double, float)
```

Лямбда AST · строки 245–251

```
244 Захват лямбды — [WeakViewport]
246 Если (TSharedPtr<SHLODCompareViewport> Viewport = WeakViewport.Pin())
248   Вызывает FSlateApplication::Get().SetKeyboardFocus(Viewport)
250 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1150126"></a>

## SHLODCompareWindow::~SHLODCompareWindow

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 267 · function

```
SHLODCompareWindow::~SHLODCompareWindow()
```

AST · строки 267–294

```
269 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
271   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
272   Вызывает LevelEditor.OnMapChanged().Remove(OnMapChangedHandle)
274 Вызывает FEditorDelegates::OnEditorPreExit.Remove(OnEditorPreExitHandle)
277 Перебор — for (UActorComponent* Component : SourceSceneComponents)
279   Если (Component)
281     Вызывает SourcePreviewScene->RemoveComponent(Component)
284 Вызывает SourceSceneComponents.Empty()
286 Перебор — for (UActorComponent* Component : HLODSceneComponents)
288   Если (Component)
290     Вызывает HLODPreviewScene->RemoveComponent(Component)
293 Вызывает HLODSceneComponents.Empty()
```

<a id="sym-1150127"></a>

## SHLODCompareWindow::RequestCloseWindow

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 296 · function

```
void SHLODCompareWindow::RequestCloseWindow()
```

AST · строки 296–303

```
298 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
299 Если (ParentWindow.IsValid())
301   Вызывает FSlateApplication::Get().DestroyWindowImmediately(ParentWindow.ToSharedRef())
```

<a id="sym-1150128"></a>

## SHLODCompareWindow::OnMapChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 305 · function

```
void SHLODCompareWindow::OnMapChanged(UWorld * World,EMapChangeType ChangeType)
```

AST · строки 305–311

```
307 Если (ChangeType == EMapChangeType::TearDownWorld)
309   Вызывает RequestCloseWindow()
```

<a id="sym-1150129"></a>

## SHLODCompareWindow::OnEditorPreExit

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 313 · function

```
void SHLODCompareWindow::OnEditorPreExit()
```

Передаёт управление RequestCloseWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает RequestCloseWindow()
```

<a id="sym-1150130"></a>

## SHLODCompareWindow::PopulateSourceScene

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 318 · function

```
bool SHLODCompareWindow::PopulateSourceScene()
```

AST · строки 318–371

```
320 Объявляет — UWorld* PreviewWorld = SourcePreviewScene->GetWorld();
322 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(HLODActors.Num()), LOCTEXT("LoadingSourceActors", "Loading HLOD source actors..."));
323 Вызывает SlowTask.MakeDialog()
325 Перебор — for (const TWeakObjectPtr<AWorldPartitionHLOD>& WeakHLODActor : HLODActors)
327   Объявляет — AWorldPartitionHLOD* HLODActorPtr = WeakHLODActor.Get();
328   Если (!HLODActorPtr)
330     Переходит к следующей итерации — continue;
333   Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("LoadingSourceActorsStep", "Loading source actors for {0}"), FText::FromString(HLODActorPtr->GetActorLabel())))
335   Объявляет — UWorldPartitionHLODSourceActors* SourceActors = HLODActorPtr->GetSourceActors();
336   Если (!SourceActors)
338     Переходит к следующей итерации — continue;
342   Объявляет — bool bDirty = false;
343   Если (!SourceActors->LoadSourceActors(bDirty, PreviewWorld))
345     Переходит к следующей итерации — continue;
349   Цикл — for (TActorIterator<AActor> It(PreviewWorld); It; ++It)
351     Объявляет — AActor* Actor = *It;
352     Если (!SourceActors->IsHLODRelevant(Actor))
354       Переходит к следующей итерации — continue;
357     Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
358     Вызывает Actor->GetComponents<UPrimitiveComponent>(PrimitiveComponents)
359     Перебор — for (UPrimitiveComponent* PrimComp : PrimitiveComponents)
361       Если (PrimComp && !SourceSceneComponents.Contains(PrimComp))
363         Вызывает SourcePreviewScene->AddComponent(PrimComp, PrimComp->GetComponentTransform())
364         Вызывает SourceSceneComponents.Add(PrimComp)
370 Возвращает SourceSceneComponents.Num() > 0
```

<a id="sym-1150131"></a>

## SHLODCompareWindow::PopulateHLODScene

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 373 · function

```
bool SHLODCompareWindow::PopulateHLODScene()
```

AST · строки 373–404

```
375 Перебор — for (const TWeakObjectPtr<AWorldPartitionHLOD>& WeakHLODActor : HLODActors)
377   Объявляет — AWorldPartitionHLOD* HLODActorPtr = WeakHLODActor.Get();
378   Если (!HLODActorPtr)
380     Переходит к следующей итерации — continue;
383   Объявляет — const TArray<UActorComponent*>& InstanceComponents = HLODActorPtr->GetInstanceComponents();
384   Перебор — for (UActorComponent* Component : InstanceComponents)
386     Объявляет — USceneComponent* SceneComp = Cast<USceneComponent>(Component);
387     Если (!SceneComp)
389       Переходит к следующей итерации — continue;
394     Объявляет — USceneComponent* DuplicatedComp = DuplicateObject<USceneComponent>(SceneComp, HLODPreviewScene->GetWorld());
395     Если (DuplicatedComp)
397       Вызывает HLODPreviewScene->AddComponent(DuplicatedComp, SceneComp->GetComponentTransform())
398       Вызывает HLODSceneComponents.Add(DuplicatedComp)
403 Возвращает HLODSceneComponents.Num() > 0
```

<a id="sym-1150132"></a>

## SHLODCompareWindow::OnCameraMoved

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 406 · function

```
void SHLODCompareWindow::OnCameraMoved(FHLODCompareViewportClient * Source)
```

AST · строки 406–430

```
408 Если (!SourceViewport.IsValid() || !HLODViewport.IsValid())
410   Завершает вызов без значения
413 Объявляет — TSharedPtr<FHLODCompareViewportClient> SourceClient = SourceViewport->GetCompareViewportClient();
414 Объявляет — TSharedPtr<FHLODCompareViewportClient> HLODClient = HLODViewport->GetCompareViewportClient();
416 Если (!SourceClient.IsValid() || !HLODClient.IsValid())
418   Завершает вызов без значения
422 Если (Source == SourceClient.Get())
424   Вызывает HLODClient->SyncCameraFrom(*SourceClient)
426 Иначе
426   Если (Source == HLODClient.Get())
428     Вызывает SourceClient->SyncCameraFrom(*HLODClient)
```

<a id="sym-1150133"></a>

## SHLODCompareWindow::OnViewModeChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 432 · function

```
void SHLODCompareWindow::OnViewModeChanged(FHLODCompareViewportClient * Source)
```

AST · строки 432–457

```
434 Если (!SourceViewport.IsValid() || !HLODViewport.IsValid())
436   Завершает вызов без значения
439 Объявляет — TSharedPtr<FHLODCompareViewportClient> SourceClient = SourceViewport->GetCompareViewportClient();
440 Объявляет — TSharedPtr<FHLODCompareViewportClient> HLODClient = HLODViewport->GetCompareViewportClient();
442 Если (!SourceClient.IsValid() || !HLODClient.IsValid())
444   Завершает вызов без значения
448 Если (Source == SourceClient.Get())
450   Вызывает HLODClient->SyncViewModeFrom(*SourceClient)
452 Иначе
452   Если (Source == HLODClient.Get())
454     Вызывает SourceClient->SyncViewModeFrom(*HLODClient)
```

<a id="sym-1150134"></a>

## SHLODCompareWindow::CopyWorldLighting

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 459 · function

```
void SHLODCompareWindow::CopyWorldLighting()
```

AST · строки 459–514

```
461 Объявляет — UWorld* EditorWorld = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
462 Если (!EditorWorld)
464   Завершает вызов без значения
467 Объявляет — auto ApplyToScene = [](FPreviewScene* Scene, UDirectionalLightComponent* WorldDirLight, USkyLightComponent* WorldSkyLight) { if (!Scene) { return; } if (WorldDirLight && Scene->DirectionalLight) { Scene->SetLightDirection(WorldDirLight->GetComponentRotation()); Scene->SetLightBrightness(WorldDirLight->Intensity); Scene->SetLightColor(WorldDirLight->LightColor); } if (WorldSkyLight && Scene->SkyLight) { Scene->SetSkyBrightness(WorldSkyLight->Intensity); if (WorldSkyLight->SourceType == ESkyLightSourceType::SLS_SpecifiedCubemap && WorldSkyLight->Cubemap) { Scene->SetSkyCubemap(WorldSkyLight->Cubemap); } Scene->SkyLight->bLowerHemisphereIsBlack = WorldSkyLight->bLowerHemisphereIsBlack; } };
493 Объявляет — UDirectionalLightComponent* WorldDirLight = nullptr;
494 Объявляет — USkyLightComponent* WorldSkyLight = nullptr;
496 Цикл — for (TActorIterator<AActor> It(EditorWorld); It; ++It)
498   Если (!WorldDirLight)
500     Записывает в WorldDirLight значение It->FindComponentByClass<UDirectionalLightComponent>()
502   Если (!WorldSkyLight)
504     Записывает в WorldSkyLight значение It->FindComponentByClass<USkyLightComponent>()
506   Если (WorldDirLight && WorldSkyLight)
508     Выходит из ближайшего цикла или switch — break;
512 Вызывает ApplyToScene(SourcePreviewScene.Get(), WorldDirLight, WorldSkyLight)
513 Вызывает ApplyToScene(HLODPreviewScene.Get(), WorldDirLight, WorldSkyLight)
```

<a id="sym-1150135"></a>

## SHLODCompareWindow::CopyWorldLighting::__anon8b3002ae0602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 468 · function

```
SHLODCompareWindow::CopyWorldLighting::__anon8b3002ae0602(FPreviewScene* Scene, UDirectionalLightComponent* WorldDirLight, USkyLightComponent* WorldSkyLight)
```

Лямбда AST · строки 468–490

```
467 Захват лямбды — []
469 Если (!Scene)
471   Завершает вызов без значения
474 Если (WorldDirLight && Scene->DirectionalLight)
476   Вызывает Scene->SetLightDirection(WorldDirLight->GetComponentRotation())
477   Вызывает Scene->SetLightBrightness(WorldDirLight->Intensity)
478   Вызывает Scene->SetLightColor(WorldDirLight->LightColor)
481 Если (WorldSkyLight && Scene->SkyLight)
483   Вызывает Scene->SetSkyBrightness(WorldSkyLight->Intensity)
484   Если (WorldSkyLight->SourceType == ESkyLightSourceType::SLS_SpecifiedCubemap && WorldSkyLight->Cubemap)
486     Вызывает Scene->SetSkyCubemap(WorldSkyLight->Cubemap)
488   Записывает в Scene->SkyLight->bLowerHemisphereIsBlack значение WorldSkyLight->bLowerHemisphereIsBlack
```

<a id="sym-1150136"></a>

## SHLODCompareWindow::FocusCamerasOnContent

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 516 · function

```
void SHLODCompareWindow::FocusCamerasOnContent()
```

AST · строки 516–586

```
519 Объявляет — FBox SourceBounds(ForceInit);
520 Перебор — for (UActorComponent* Component : SourceSceneComponents)
522   Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
524     Обновляет SourceBounds операцией += с PrimComp->Bounds.GetBox()
528 Если (!SourceBounds.IsValid)
530   Завершает вызов без значения
533 Объявляет — const FVector Center = SourceBounds.GetCenter();
536 Объявляет — FVector CameraLocation = Center - FVector(1, 0, 0) * 500.0f;
537 Объявляет — FRotator CameraRotation = FRotator::ZeroRotator;
539 Если (GCurrentLevelEditingViewportClient)
541   Записывает в CameraLocation значение GCurrentLevelEditingViewportClient->GetViewLocation()
542   Записывает в CameraRotation значение GCurrentLevelEditingViewportClient->GetViewRotation()
547 Объявляет — float MinVisibleDistance = 0.0f;
548 Перебор — for (const TWeakObjectPtr<AWorldPartitionHLOD>& WeakHLODActor : HLODActors)
550   Если (AWorldPartitionHLOD* HLODActorPtr = WeakHLODActor.Get())
552     Объявляет — float Dist = static_cast<float>(HLODActorPtr->GetMinVisibleDistance());
553     Если (MinVisibleDistance == 0.0f || (Dist > 0.0f && Dist < MinVisibleDistance))
555       Записывает в MinVisibleDistance значение Dist
559 Если (MinVisibleDistance > 0.0f)
561   Объявляет — const float DistanceToBounds = FMath::Sqrt(SourceBounds.ComputeSquaredDistanceToPoint(CameraLocation));
562   Объявляет — const float BoundsRadius = SourceBounds.GetExtent().Size();
563   Объявляет — const float DesiredDistance = BoundsRadius + MinVisibleDistance;
564   Объявляет — const FVector ToCamera = CameraLocation - Center;
565   Если (ToCamera.Size() > DesiredDistance)
567     Записывает в CameraLocation значение Center + ToCamera.GetSafeNormal() * DesiredDistance
571 Объявляет — TSharedPtr<FHLODCompareViewportClient> SourceClient = SourceViewport.IsValid() ? SourceViewport->GetCompareViewportClient() : nullptr;
572 Объявляет — TSharedPtr<FHLODCompareViewportClient> HLODClient = HLODViewport.IsValid() ? HLODViewport->GetCompareViewportClient() : nullptr;
574 Объявляет — auto ApplyCamera = [&](const TSharedPtr<FHLODCompareViewportClient>& ViewportClient) { if (ViewportClient.IsValid()) { ViewportClient->SetViewLocation(CameraLocation); ViewportClient->SetViewRotation(CameraRotation); ViewportClient->SetLookAtLocation(Center); } };
584 Вызывает ApplyCamera(SourceClient)
585 Вызывает ApplyCamera(HLODClient)
```

<a id="sym-1150137"></a>

## SHLODCompareWindow::FocusCamerasOnContent::__anon8b3002ae0702

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 575 · function

```
SHLODCompareWindow::FocusCamerasOnContent::__anon8b3002ae0702(const TSharedPtr<FHLODCompareViewportClient>& ViewportClient)
```

Лямбда AST · строки 575–582

```
574 Захват лямбды — [&]
576 Если (ViewportClient.IsValid())
578   Вызывает ViewportClient->SetViewLocation(CameraLocation)
579   Вызывает ViewportClient->SetViewRotation(CameraRotation)
580   Вызывает ViewportClient->SetLookAtLocation(Center)
```

<a id="sym-1150138"></a>

## SHLODCompareWindow::GetCameraDistanceToBounds

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 588 · function

```
float SHLODCompareWindow::GetCameraDistanceToBounds() const
```

AST · строки 588–613

```
590 Объявляет — TSharedPtr<FHLODCompareViewportClient> Client = SourceViewport.IsValid() ? SourceViewport->GetCompareViewportClient() : nullptr;
591 Если (!Client.IsValid())
593   Возвращает 0.0f
596 Объявляет — FBox SourceBounds(ForceInit);
597 Перебор — for (UActorComponent* Component : SourceSceneComponents)
599   Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
601     Обновляет SourceBounds операцией += с PrimComp->Bounds.GetBox()
605 Если (!SourceBounds.IsValid)
607   Возвращает 0.0f
610 Объявляет — const float BoundsRadius = SourceBounds.GetExtent().Size();
611 Объявляет — const float DistToCenter = FVector::Dist(Client->GetViewLocation(), SourceBounds.GetCenter());
612 Возвращает FMath::Max(DistToCenter - BoundsRadius, 0.0f)
```

<a id="sym-1150139"></a>

## SHLODCompareWindow::GetSourceMinDrawDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 615 · function

```
float SHLODCompareWindow::GetSourceMinDrawDistance() const
```

AST · строки 615–651

```
619 Если (HLODActors.Num() > 0 && HLODActors[0].IsValid() && HLODActors[0]->GetLODLevel() > 0)
621   Объявляет — UWorld* PreviewWorld = SourcePreviewScene.IsValid() ? SourcePreviewScene->GetWorld() : nullptr;
622   Если (PreviewWorld)
624     Объявляет — float MaxMinVisible = 0.0f;
625     Цикл — for (TActorIterator<AWorldPartitionHLOD> It(PreviewWorld); It; ++It)
627       Записывает в MaxMinVisible значение FMath::Max(MaxMinVisible, static_cast<float>(It->GetMinVisibleDistance()))
629     Если (MaxMinVisible > 0.0f)
631       Возвращает MaxMinVisible
637 Объявляет — FBox SourceBounds(ForceInit);
638 Перебор — for (UActorComponent* Component : SourceSceneComponents)
640   Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
642     Обновляет SourceBounds операцией += с PrimComp->Bounds.GetBox()
645 Если (SourceBounds.IsValid)
647   Возвращает SourceBounds.GetExtent().Size()
650 Возвращает 0.0f
```

<a id="sym-1150140"></a>

## SHLODCompareWindow::GetHLODMinVisibleDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 653 · function

```
float SHLODCompareWindow::GetHLODMinVisibleDistance() const
```

AST · строки 653–668

```
655 Объявляет — float MinDist = 0.0f;
656 Перебор — for (const TWeakObjectPtr<AWorldPartitionHLOD>& WeakHLODActor : HLODActors)
658   Если (AWorldPartitionHLOD* HLODActorPtr = WeakHLODActor.Get())
660     Объявляет — float Dist = static_cast<float>(HLODActorPtr->GetMinVisibleDistance());
661     Если (MinDist == 0.0f || (Dist > 0.0f && Dist < MinDist))
663       Записывает в MinDist значение Dist
667 Возвращает MinDist
```

<a id="sym-1150141"></a>

## SHLODCompareWindow::GetSourceZoneLabel

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 670 · function

```
FString SHLODCompareWindow::GetSourceZoneLabel() const
```

AST · строки 670–682

```
673 Если (HLODActors.Num() > 0 && HLODActors[0].IsValid())
675   Объявляет — uint32 LODLevel = HLODActors[0]->GetLODLevel();
676   Если (LODLevel > 0)
678     Возвращает FString::Printf(TEXT("HLOD%u"), LODLevel - 1)
681 Возвращает TEXT("Actors")
```

<a id="sym-1150142"></a>

## SHLODCompareWindow::GetHLODZoneLabel

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 684 · function

```
FString SHLODCompareWindow::GetHLODZoneLabel() const
```

AST · строки 684–696

```
686 Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
687 Объявляет — float W2M = (World && World->GetWorldSettings()) ? World->GetWorldSettings()->WorldToMeters : 100.0f;
689 Если (HLODActors.Num() > 0 && HLODActors[0].IsValid())
691   Объявляет — uint32 LODLevel = HLODActors[0]->GetLODLevel();
692   Объявляет — float Dist = GetHLODMinVisibleDistance();
693   Возвращает FString::Printf(TEXT("HLOD%u (%.0fm)"), LODLevel, Dist / W2M)
695 Возвращает TEXT("HLOD")
```

<a id="sym-1150143"></a>

## SHLODCompareWindow::SetCompareViewMode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 698 · function

```
void SHLODCompareWindow::SetCompareViewMode(EViewModeIndex ViewMode,FName BufferVizMode)
```

AST · строки 698–726

```
700 Объявляет — TSharedPtr<FHLODCompareViewportClient> SourceClient = SourceViewport.IsValid() ? SourceViewport->GetCompareViewportClient() : nullptr;
701 Объявляет — TSharedPtr<FHLODCompareViewportClient> HLODClient = HLODViewport.IsValid() ? HLODViewport->GetCompareViewportClient() : nullptr;
703 Если (SourceClient.IsValid())
705   Если (ViewMode == VMI_VisualizeBuffer)
707     Вызывает SourceClient->ChangeBufferVisualizationMode(BufferVizMode)
709   Иначе
711     Вызывает SourceClient->SetViewMode(ViewMode)
715 Если (HLODClient.IsValid())
717   Если (ViewMode == VMI_VisualizeBuffer)
719     Вызывает HLODClient->ChangeBufferVisualizationMode(BufferVizMode)
721   Иначе
723     Вызывает HLODClient->SetViewMode(ViewMode)
```

<a id="sym-1150144"></a>

## SHLODCompareWindow::BindCommands

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 728 · function

```
void SHLODCompareWindow::BindCommands()
```

AST · строки 728–766

```
730 Вызывает FHLODCompareCommands::Register()
731 Объявляет — const FHLODCompareCommands& Commands = FHLODCompareCommands::Get();
733 Записывает в CommandList значение MakeShared<FUICommandList>()
735 Объявляет — auto IsViewMode = [this](EViewModeIndex ViewMode, FName BufferVizMode) -> bool { TSharedPtr<FHLODCompareViewportClient> Client = SourceViewport.IsValid() ? SourceViewport->GetCompareViewportClient() : nullptr; if (!Client.IsValid()) { return false; } if (ViewMode == VMI_VisualizeBuffer) { return Client->GetViewMode() == VMI_VisualizeBuffer && Client->CurrentBufferVisualizationMode == BufferVizMode; } return Client->GetViewMode() == ViewMode; };
749 Объявляет — auto MapViewMode = [&](const TSharedPtr<FUICommandInfo>& Command, EViewModeIndex ViewMode, FName BufferVizMode = NAME_None) { CommandList->MapAction(Command, FExecuteAction::CreateSP(this, &SHLODCompareWindow::SetCompareViewMode, ViewMode, BufferVizMode), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ViewMode, BufferVizMode, IsViewMode]() { return IsViewMode(ViewMode, BufferVizMode); })); };
757 Вызывает MapViewMode(Commands.ViewModeLit, VMI_Lit)
758 Вызывает MapViewMode(Commands.ViewModeWireframe, VMI_BrushWireframe)
759 Вызывает MapViewMode(Commands.ViewModeBaseColor, VMI_VisualizeBuffer, FName(TEXT("BaseColor")))
760 Вызывает MapViewMode(Commands.ViewModeMetallic, VMI_VisualizeBuffer, FName(TEXT("Metallic")))
761 Вызывает MapViewMode(Commands.ViewModeRoughness, VMI_VisualizeBuffer, FName(TEXT("Roughness")))
762 Вызывает MapViewMode(Commands.ViewModeSpecular, VMI_VisualizeBuffer, FName(TEXT("Specular")))
763 Вызывает MapViewMode(Commands.ViewModeWorldNormal, VMI_VisualizeBuffer, FName(TEXT("WorldNormal")))
764 Вызывает CommandList->MapAction(Commands.GoToHLODDistance, FExecuteAction::CreateLambda([this]() { OnGoToMinVisibleDistance(); }))
```

<a id="sym-1150145"></a>

## SHLODCompareWindow::BindCommands::__anon8b3002ae0802

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 736 · function

```
bool SHLODCompareWindow::BindCommands::__anon8b3002ae0802(EViewModeIndex ViewMode, FName BufferVizMode)
```

Лямбда AST · строки 736–747

```
735 Захват лямбды — [this]
737 Объявляет — TSharedPtr<FHLODCompareViewportClient> Client = SourceViewport.IsValid() ? SourceViewport->GetCompareViewportClient() : nullptr;
738 Если (!Client.IsValid())
740   Возвращает false
742 Если (ViewMode == VMI_VisualizeBuffer)
744   Возвращает Client->GetViewMode() == VMI_VisualizeBuffer && Client->CurrentBufferVisualizationMode == BufferVizMode
746 Возвращает Client->GetViewMode() == ViewMode
```

<a id="sym-1150146"></a>

## SHLODCompareWindow::BindCommands::__anon8b3002ae0902

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 750 · function

```
SHLODCompareWindow::BindCommands::__anon8b3002ae0902(const TSharedPtr<FUICommandInfo>& Command, EViewModeIndex ViewMode, FName BufferVizMode = NAME_None)
```

Лямбда AST · строки 750–755

```
749 Захват лямбды — [&]
751 Вызывает CommandList->MapAction(Command, FExecuteAction::CreateSP(this, &SHLODCompareWindow::SetCompareViewMode, ViewMode, BufferVizMode), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ViewMode, BufferVizMode, IsViewMode]() { return IsViewMode(ViewMode, BufferVizMode); }))
```

<a id="sym-1150147"></a>

## SHLODCompareWindow::BindCommands::__anon8b3002ae0902::__anon8b3002ae0a02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 754 · function

```
SHLODCompareWindow::BindCommands::__anon8b3002ae0902::__anon8b3002ae0a02()
```

Лямбда AST · строки 754–754

```
754 Захват лямбды — [this, ViewMode, BufferVizMode, IsViewMode]
754 Возвращает IsViewMode(ViewMode, BufferVizMode)
```

<a id="sym-1150148"></a>

## SHLODCompareWindow::BindCommands::__anon8b3002ae0b02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 765 · function

```
SHLODCompareWindow::BindCommands::__anon8b3002ae0b02()
```

Лямбда AST · строки 765–765

```
765 Захват лямбды — [this]
765 Вызывает OnGoToMinVisibleDistance()
```

<a id="sym-1150149"></a>

## SHLODCompareWindow::OnKeyDown

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 768 · function

```
FReply SHLODCompareWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 768–787

```
771 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
773   Возвращает FReply::Handled()
777 Если (InKeyEvent.IsAltDown())
779   Объявляет — const FKey Key = InKeyEvent.GetKey();
780   Если (Key == EKeys::Eight || Key == EKeys::Nine || Key == EKeys::Zero)
782     Возвращает FReply::Handled()
786 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1150150"></a>

## SHLODCompareWindow::OnWipePositionChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 789 · function

```
void SHLODCompareWindow::OnWipePositionChanged(float NewPosition)
```

AST · строки 789–792

```
791 Записывает в WipePosition значение FMath::Clamp(NewPosition, 0.0f, 1.0f)
```

<a id="sym-1150151"></a>

## SHLODCompareWindow::OnGoToMinVisibleDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.cpp, строка 794 · function

```
FReply SHLODCompareWindow::OnGoToMinVisibleDistance()
```

AST · строки 794–871

```
797 Объявляет — FBox SourceBounds(ForceInit);
798 Перебор — for (UActorComponent* Component : SourceSceneComponents)
800   Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
802     Обновляет SourceBounds операцией += с PrimComp->Bounds.GetBox()
806 Если (!SourceBounds.IsValid)
808   Возвращает FReply::Handled()
812 Объявляет — FBox HLODBounds(ForceInit);
813 Перебор — for (UActorComponent* Component : HLODSceneComponents)
815   Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
817     Обновляет HLODBounds операцией += с PrimComp->Bounds.GetBox()
821 Объявляет — const FVector LookAtCenter = HLODBounds.IsValid ? HLODBounds.GetCenter() : SourceBounds.GetCenter();
822 Объявляет — const FVector SourceCenter = SourceBounds.GetCenter();
825 Объявляет — float MinVisibleDistance = 0.0f;
826 Перебор — for (const TWeakObjectPtr<AWorldPartitionHLOD>& WeakHLODActor : HLODActors)
828   Если (AWorldPartitionHLOD* HLODActorPtr = WeakHLODActor.Get())
830     Объявляет — float Dist = static_cast<float>(HLODActorPtr->GetMinVisibleDistance());
831     Если (MinVisibleDistance == 0.0f || (Dist > 0.0f && Dist < MinVisibleDistance))
833       Записывает в MinVisibleDistance значение Dist
838 Если (MinVisibleDistance <= 0.0f)
840   Возвращает FReply::Handled()
843 Объявляет — TSharedPtr<FHLODCompareViewportClient> SourceClient = SourceViewport.IsValid() ? SourceViewport->GetCompareViewportClient() : nullptr;
844 Объявляет — TSharedPtr<FHLODCompareViewportClient> HLODClient = HLODViewport.IsValid() ? HLODViewport->GetCompareViewportClient() : nullptr;
846 Если (!SourceClient.IsValid())
848   Возвращает FReply::Handled()
853 Объявляет — const FVector CurrentLocation = SourceClient->GetViewLocation();
854 Объявляет — const FVector Direction = (CurrentLocation - SourceCenter).GetSafeNormal();
855 Объявляет — const float BoundsRadius = SourceBounds.GetExtent().Size();
856 Объявляет — const FVector NewLocation = SourceCenter + Direction * (BoundsRadius + MinVisibleDistance);
857 Объявляет — const FRotator NewRotation = (LookAtCenter - NewLocation).Rotation();
859 Вызывает SourceClient->SetViewLocation(NewLocation)
860 Вызывает SourceClient->SetViewRotation(NewRotation)
861 Вызывает SourceClient->SetLookAtLocation(LookAtCenter)
863 Если (HLODClient.IsValid())
865   Вызывает HLODClient->SetViewLocation(NewLocation)
866   Вызывает HLODClient->SetViewRotation(NewRotation)
867   Вызывает HLODClient->SetLookAtLocation(LookAtCenter)
870 Возвращает FReply::Handled()
```

<a id="sym-1150152"></a>

## SHLODCompareWindow::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 23 · function

```
SHLODCompareWindow::SLATE_BEGIN_ARGS(SHLODCompareWindow)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1150153"></a>

## SHLODCompareWindow::SLATE_ARGUMENT

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 24 · prototype

```
SHLODCompareWindow::SLATE_ARGUMENT(TArray<TWeakObjectPtr<AWorldPartitionHLOD>>,HLODActors)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1150154"></a>

## SHLODCompareWindow::~SHLODCompareWindow

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 28 · prototype

```
SHLODCompareWindow::~SHLODCompareWindow()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150126)

<a id="sym-1150155"></a>

## SHLODCompareWindow::OnKeyDown

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 30 · prototype

```
FReply SHLODCompareWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150149)

<a id="sym-1150156"></a>

## SHLODCompareWindow::SupportsKeyboardFocus

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 31 · function

```
bool SHLODCompareWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1150157"></a>

## SHLODCompareWindow::OnCameraMoved

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 33 · prototype

```
void SHLODCompareWindow::OnCameraMoved(FHLODCompareViewportClient * Source)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150132)

<a id="sym-1150158"></a>

## SHLODCompareWindow::OnViewModeChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 34 · prototype

```
void SHLODCompareWindow::OnViewModeChanged(FHLODCompareViewportClient * Source)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150133)

<a id="sym-1150159"></a>

## SHLODCompareWindow::BindCommands

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 37 · prototype

```
void SHLODCompareWindow::BindCommands()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150144)

<a id="sym-1150160"></a>

## SHLODCompareWindow::SetCompareViewMode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 38 · prototype

```
void SHLODCompareWindow::SetCompareViewMode(EViewModeIndex ViewMode,FName BufferVizMode=NAME_None)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150143)

<a id="sym-1150161"></a>

## SHLODCompareWindow::PopulateSourceScene

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 39 · prototype

```
bool SHLODCompareWindow::PopulateSourceScene()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150130)

<a id="sym-1150162"></a>

## SHLODCompareWindow::PopulateHLODScene

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 40 · prototype

```
bool SHLODCompareWindow::PopulateHLODScene()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150131)

<a id="sym-1150163"></a>

## SHLODCompareWindow::FocusCamerasOnContent

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 41 · prototype

```
void SHLODCompareWindow::FocusCamerasOnContent()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150136)

<a id="sym-1150164"></a>

## SHLODCompareWindow::CopyWorldLighting

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 42 · prototype

```
void SHLODCompareWindow::CopyWorldLighting()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150134)

<a id="sym-1150165"></a>

## SHLODCompareWindow::OnWipePositionChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 43 · prototype

```
void SHLODCompareWindow::OnWipePositionChanged(float NewPosition)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150150)

<a id="sym-1150166"></a>

## SHLODCompareWindow::OnGoToMinVisibleDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 44 · prototype

```
FReply SHLODCompareWindow::OnGoToMinVisibleDistance()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150151)

<a id="sym-1150167"></a>

## SHLODCompareWindow::RequestCloseWindow

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 45 · prototype

```
void SHLODCompareWindow::RequestCloseWindow()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150127)

<a id="sym-1150168"></a>

## SHLODCompareWindow::OnMapChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 46 · prototype

```
void SHLODCompareWindow::OnMapChanged(UWorld * World,EMapChangeType ChangeType)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150128)

<a id="sym-1150169"></a>

## SHLODCompareWindow::OnEditorPreExit

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 47 · prototype

```
void SHLODCompareWindow::OnEditorPreExit()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150129)

<a id="sym-1150170"></a>

## SHLODCompareWindow::GetCameraDistanceToBounds

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 60 · prototype

```
float SHLODCompareWindow::GetCameraDistanceToBounds() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150138)

<a id="sym-1150171"></a>

## SHLODCompareWindow::GetSourceMinDrawDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 61 · prototype

```
float SHLODCompareWindow::GetSourceMinDrawDistance() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150139)

<a id="sym-1150172"></a>

## SHLODCompareWindow::GetHLODMinVisibleDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 62 · prototype

```
float SHLODCompareWindow::GetHLODMinVisibleDistance() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150140)

<a id="sym-1150173"></a>

## SHLODCompareWindow::GetSourceZoneLabel

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 63 · prototype

```
FString SHLODCompareWindow::GetSourceZoneLabel() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150141)

<a id="sym-1150174"></a>

## SHLODCompareWindow::GetHLODZoneLabel

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODCompareWindow.h, строка 64 · prototype

```
FString SHLODCompareWindow::GetHLODZoneLabel() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150142)

<a id="sym-1150175"></a>

## SHLODDistanceRuler::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODDistanceRuler.cpp, строка 26 · function

```
void SHLODDistanceRuler::Construct(const FArguments & InArgs)
```

AST · строки 26–34

```
28 Записывает в SourceMinDrawDistance значение InArgs._SourceMinDrawDistance
29 Записывает в HLODMinVisibleDistance значение InArgs._HLODMinVisibleDistance
30 Записывает в CameraDistance значение InArgs._CameraDistance
31 Записывает в SourceZoneLabel значение InArgs._SourceZoneLabel
32 Записывает в HLODZoneLabel значение InArgs._HLODZoneLabel
33 Записывает в WorldToMeters значение InArgs._WorldToMeters
```

<a id="sym-1150176"></a>

## SHLODDistanceRuler::ComputeDesiredSize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODDistanceRuler.cpp, строка 36 · function

```
FVector2D SHLODDistanceRuler::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 100.0f, RulerHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FVector2D(100.0f, RulerHeight)
```

<a id="sym-1150177"></a>

## SHLODDistanceRuler::OnPaint

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODDistanceRuler.cpp, строка 41 · function

```
int32 SHLODDistanceRuler::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 41–182

```
43 Объявляет — const float Width = AllottedGeometry.GetLocalSize().X;
44 Объявляет — const float TrackLeft = HorizontalPadding;
45 Объявляет — const float TrackRight = Width - HorizontalPadding;
46 Объявляет — const float TrackWidth = TrackRight - TrackLeft;
48 Если (TrackWidth <= 0.0f)
50   Возвращает LayerId
53 Объявляет — const float SourceDist = SourceMinDrawDistance.Get();
54 Объявляет — const float HLODDist = HLODMinVisibleDistance.Get();
55 Объявляет — const float CamDist = CameraDistance.Get();
58 Объявляет — const float MaxRange = FMath::Max(HLODDist * 1.3f, FMath::Max(SourceDist, 1.0f) * 3.0f);
60 Объявляет — auto DistToX = [&](float Dist) -> float { return TrackLeft + FMath::Clamp(Dist / MaxRange, 0.0f, 1.0f) * TrackWidth; };
65 Объявляет — const FSlateBrush* WhiteBrush = FCoreStyle::Get().GetBrush("WhiteBrush");
66 Объявляет — const FSlateFontInfo Font = FCoreStyle::GetDefaultFontStyle("Regular", 8);
67 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
70 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(TrackWidth, TrackHeight), FSlateLayoutTransform(FVector2D(TrackLeft, TrackY))), WhiteBrush, ESlateDrawEffect::None, FLinearColor(0.15f, 0.15f, 0.15f, 1.0f))
77 Объявляет — float ZoneRight = DistToX(HLODDist);
78 Объявляет — float ZoneWidth = ZoneRight - TrackLeft;
79 Если (ZoneWidth > 0.0f)
81   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2D(ZoneWidth, TrackHeight), FSlateLayoutTransform(FVector2D(TrackLeft, TrackY))), WhiteBrush, ESlateDrawEffect::None, TooCloseColor)
89 Если (HLODDist > 0.0f)
91   Объявляет — float ZoneLeft = DistToX(HLODDist);
92   Объявляет — float ZoneWidth = TrackRight - ZoneLeft;
93   Если (ZoneWidth > 0.0f)
95     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2D(ZoneWidth, TrackHeight), FSlateLayoutTransform(FVector2D(ZoneLeft, TrackY))), WhiteBrush, ESlateDrawEffect::None, CorrectRangeColor)
104 Объявляет — float CamX = DistToX(CamDist);
105 Объявляет — const FLinearColor CamColor = (CamDist >= HLODDist) ? CorrectRangeMarkerColor : TooCloseMarkerColor;
108 Объявляет — const FSlateBrush* CameraBrush = FAppStyle::Get().GetBrush("ClassIcon.CameraComponent");
109 Объявляет — float IconX = CamX - CameraIconSize * 0.5f;
110 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 3, AllottedGeometry.ToPaintGeometry(FVector2D(CameraIconSize, CameraIconSize), FSlateLayoutTransform(FVector2D(IconX, CameraRowY))), CameraBrush, ESlateDrawEffect::None, CamColor)
116 Объявляет — const float W2M = FMath::Max(WorldToMeters.Get(), 1.0f);
117 Объявляет — FString CamLabel = FString::Printf(TEXT("(%.1fm)"), CamDist / W2M);
118 Объявляет — FVector2D LabelSize = FontMeasure->Measure(CamLabel, Font);
119 Объявляет — float LabelX = FMath::Clamp(CamX + CameraIconSize * 0.5f + 3.0f, TrackLeft, TrackRight - LabelSize.X);
120 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId + 3, AllottedGeometry.ToPaintGeometry(LabelSize, FSlateLayoutTransform(FVector2D(LabelX, CameraRowY + (CameraIconSize - LabelSize.Y) * 0.5f))), CamLabel, Font, ESlateDrawEffect::None, CamColor)
127 Объявляет — const float MarkerTopY = TrackY + TrackHeight;
128 Объявляет — const float LabelY = MarkerTopY + MarkerHeight + 1.0f;
131 Если (SourceDist > 0.0f)
133   Объявляет — float MarkerX = DistToX(SourceDist);
134   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 2, AllottedGeometry.ToPaintGeometry(FVector2D(1.0f, MarkerHeight), FSlateLayoutTransform(FVector2D(MarkerX, MarkerTopY))), WhiteBrush, ESlateDrawEffect::None, TooCloseMarkerColor)
141 Если (HLODDist > 0.0f)
143   Объявляет — float MarkerX = DistToX(HLODDist);
144   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 2, AllottedGeometry.ToPaintGeometry(FVector2D(1.0f, MarkerHeight), FSlateLayoutTransform(FVector2D(MarkerX, MarkerTopY))), WhiteBrush, ESlateDrawEffect::None, CorrectRangeMarkerColor)
152 Объявляет — FString Label = SourceZoneLabel.Get();
153 Если (!Label.IsEmpty())
155   Объявляет — float MarkerX = DistToX(SourceDist);
156   Объявляет — FVector2D LabelSize = FontMeasure->Measure(Label, Font);
157   Объявляет — float LabelX = FMath::Clamp(MarkerX - LabelSize.X * 0.5f, TrackLeft, TrackRight - LabelSize.X);
158   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId + 2, AllottedGeometry.ToPaintGeometry(LabelSize, FSlateLayoutTransform(FVector2D(LabelX, LabelY))), Label, Font, ESlateDrawEffect::None, TooCloseMarkerColor)
166 Если (HLODDist > 0.0f)
168   Объявляет — FString Label = HLODZoneLabel.Get();
169   Если (!Label.IsEmpty())
171     Объявляет — float MarkerX = DistToX(HLODDist);
172     Объявляет — FVector2D LabelSize = FontMeasure->Measure(Label, Font);
173     Объявляет — float LabelX = FMath::Clamp(MarkerX - LabelSize.X * 0.5f, TrackLeft, TrackRight - LabelSize.X);
174     Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId + 2, AllottedGeometry.ToPaintGeometry(LabelSize, FSlateLayoutTransform(FVector2D(LabelX, LabelY))), Label, Font, ESlateDrawEffect::None, CorrectRangeMarkerColor)
181 Возвращает LayerId + 4
```

<a id="sym-1150178"></a>

## SHLODDistanceRuler::OnPaint::__anon4e480a840102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODDistanceRuler.cpp, строка 61 · function

```
float SHLODDistanceRuler::OnPaint::__anon4e480a840102(float Dist)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [&]
62 Возвращает TrackLeft + FMath::Clamp(Dist / MaxRange, 0.0f, 1.0f) * TrackWidth
```

<a id="sym-1150179"></a>

## SHLODDistanceRuler::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODDistanceRuler.h, строка 18 · function

```
SHLODDistanceRuler::SLATE_BEGIN_ARGS(SHLODDistanceRuler)
```

AST · строки 18–22

```
19 Инициализирует — : _SourceMinDrawDistance(0.0f) , _HLODMinVisibleDistance(0.0f) , _CameraDistance(0.0f)
22 Пустое тело функции.
```

<a id="sym-1150180"></a>

## SHLODDistanceRuler::SLATE_ATTRIBUTE

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODDistanceRuler.h, строка 23 · prototype

```
SHLODDistanceRuler::SLATE_ATTRIBUTE(float,SourceMinDrawDistance)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1150181"></a>

## SHLODDistanceRuler::OnPaint

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODDistanceRuler.h, строка 34 · prototype

```
int32 SHLODDistanceRuler::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150177)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1150182"></a>

## SHLODDistanceRuler::ComputeDesiredSize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODDistanceRuler.h, строка 35 · prototype

```
FVector2D SHLODDistanceRuler::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150176)

<a id="sym-1150183"></a>

## SHLODWipeHandle::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.cpp, строка 12 · function

```
void SHLODWipeHandle::Construct(const FArguments & InArgs)
```

Выполняет присваивание OnWipePositionChanged из InArgs._OnWipePositionChanged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в OnWipePositionChanged значение InArgs._OnWipePositionChanged
```

<a id="sym-1150184"></a>

## SHLODWipeHandle::OnPaint

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.cpp, строка 17 · function

```
int32 SHLODWipeHandle::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 17–34

```
19 Объявляет — const FVector2D LocalSize = AllottedGeometry.GetLocalSize();
22 Объявляет — const float LineOffset = (LocalSize.X - WipeLineVisualWidth) * 0.5f;
24 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(WipeLineVisualWidth, LocalSize.Y), FSlateLayoutTransform(FVector2D(LineOffset, 0.0f))), FCoreStyle::Get().GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor(1.0f, 1.0f, 1.0f, 0.7f) )
33 Возвращает LayerId + 1
```

<a id="sym-1150185"></a>

## SHLODWipeHandle::ComputeDesiredSize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.cpp, строка 36 · function

```
FVector2D SHLODWipeHandle::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами WipeHandleHitWidth, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FVector2D(WipeHandleHitWidth, 1.0f)
```

<a id="sym-1150186"></a>

## SHLODWipeHandle::OnMouseButtonDown

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.cpp, строка 41 · function

```
FReply SHLODWipeHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 41–49

```
43 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
45   Записывает в bDragging значение true
46   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
48 Возвращает FReply::Unhandled()
```

<a id="sym-1150187"></a>

## SHLODWipeHandle::OnMouseButtonUp

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.cpp, строка 51 · function

```
FReply SHLODWipeHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 51–59

```
53 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bDragging)
55   Записывает в bDragging значение false
56   Возвращает FReply::Handled().ReleaseMouseCapture()
58 Возвращает FReply::Unhandled()
```

<a id="sym-1150188"></a>

## SHLODWipeHandle::OnMouseMove

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.cpp, строка 61 · function

```
FReply SHLODWipeHandle::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 61–85

```
63 Если (bDragging)
68   Объявляет — TSharedPtr<SWidget> ParentWidget = GetParentWidget();
69   Если (ParentWidget.IsValid())
71     Объявляет — FGeometry ParentGeometry = ParentWidget->GetTickSpaceGeometry();
72     Объявляет — FVector2D LocalMousePos = ParentGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
73     Объявляет — float ParentWidth = ParentGeometry.GetLocalSize().X;
75     Если (ParentWidth > 0.0f)
77       Объявляет — float NewPosition = FMath::Clamp(LocalMousePos.X / ParentWidth, 0.0f, 1.0f);
78       Вызывает OnWipePositionChanged.ExecuteIfBound(NewPosition)
82   Возвращает FReply::Handled()
84 Возвращает FReply::Unhandled()
```

<a id="sym-1150189"></a>

## SHLODWipeHandle::OnCursorQuery

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.cpp, строка 87 · function

```
FCursorReply SHLODWipeHandle::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::ResizeLeftRight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
```

<a id="sym-1150190"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.h, строка 7 · prototype

```
DECLARE_DELEGATE_OneParam(FOnWipePositionChanged,float)
```

Явное объявление · строки 7–7

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWipePositionChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1150191"></a>

## SHLODWipeHandle::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.h, строка 16 · function

```
SHLODWipeHandle::SLATE_BEGIN_ARGS(SHLODWipeHandle)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1150192"></a>

## SHLODWipeHandle::SLATE_EVENT

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.h, строка 17 · prototype

```
SHLODWipeHandle::SLATE_EVENT(FOnWipePositionChanged,OnWipePositionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1150193"></a>

## SHLODWipeHandle::OnPaint

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.h, строка 23 · prototype

```
int32 SHLODWipeHandle::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150184)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1150194"></a>

## SHLODWipeHandle::ComputeDesiredSize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.h, строка 24 · prototype

```
FVector2D SHLODWipeHandle::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150185)

<a id="sym-1150195"></a>

## SHLODWipeHandle::OnMouseButtonDown

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.h, строка 25 · prototype

```
FReply SHLODWipeHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150186)

<a id="sym-1150196"></a>

## SHLODWipeHandle::OnMouseButtonUp

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.h, строка 26 · prototype

```
FReply SHLODWipeHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150187)

<a id="sym-1150197"></a>

## SHLODWipeHandle::OnMouseMove

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.h, строка 27 · prototype

```
FReply SHLODWipeHandle::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150188)

<a id="sym-1150198"></a>

## SHLODWipeHandle::OnCursorQuery

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SHLODWipeHandle.h, строка 28 · prototype

```
FCursorReply SHLODWipeHandle::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150189)

<a id="sym-1150199"></a>

## SWorldPartitionBuildHLODsDialog::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.cpp, строка 21 · function

```
void SWorldPartitionBuildHLODsDialog::Construct(const FArguments & InArgs)
```

AST · строки 21–87

```
23 Записывает в ParentWindowPtr значение InArgs._ParentWindow.Get()
24 Записывает в Result значение DialogResult::Cancel
26 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(200.0f) [ // Options here SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(20, 20, 20, 20) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("BuildHLODDescription", "Select the operation you wish to perform. Note that this will require the current map be saved & unloaded. It will be reopened once the operation is completed.")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SWorldPartitionBuildHLODsDialog::OnBuildClicked) .Text(LOCTEXT("BuildButton", "Build HLODs")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SWorldPartitionBuildHLODsDialog::OnDeleteClicked) .Text(LOCTEXT("DeleteButton", "Delete HLODs")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SWorldPartitionBuildHLODsDialog::OnCancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] ]
```

<a id="sym-1150200"></a>

## SWorldPartitionBuildHLODsDialog::OnBuildClicked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.cpp, строка 89 · function

```
FReply SWorldPartitionBuildHLODsDialog::OnBuildClicked()
```

AST · строки 89–94

```
91 Записывает в Result значение DialogResult::BuildHLODs
92 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
93 Возвращает FReply::Handled()
```

<a id="sym-1150201"></a>

## SWorldPartitionBuildHLODsDialog::OnDeleteClicked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.cpp, строка 97 · function

```
FReply SWorldPartitionBuildHLODsDialog::OnDeleteClicked()
```

AST · строки 97–102

```
99 Записывает в Result значение DialogResult::DeleteHLODs
100 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
101 Возвращает FReply::Handled()
```

<a id="sym-1150202"></a>

## SWorldPartitionBuildHLODsDialog::OnCancelClicked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.cpp, строка 104 · function

```
FReply SWorldPartitionBuildHLODsDialog::OnCancelClicked()
```

AST · строки 104–109

```
106 Записывает в Result значение DialogResult::Cancel
107 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
108 Возвращает FReply::Handled()
```

<a id="sym-1150203"></a>

## SWorldPartitionBuildHLODsDialog::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.h, строка 26 · function

```
SWorldPartitionBuildHLODsDialog::SLATE_BEGIN_ARGS(SWorldPartitionBuildHLODsDialog)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1150204"></a>

## SWorldPartitionBuildHLODsDialog::SLATE_ATTRIBUTE

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.h, строка 28 · prototype

```
SWorldPartitionBuildHLODsDialog::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
A pointer to the parent window
```

<a id="sym-1150205"></a>

## SWorldPartitionBuildHLODsDialog::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.h, строка 39 · prototype

```
void SWorldPartitionBuildHLODsDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150199)

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs				Declaration used by the SNew() macro to construct this widget
@param	InViewModel			The UI logic not specific to slate
```

<a id="sym-1150206"></a>

## SWorldPartitionBuildHLODsDialog::GetDialogResult

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.h, строка 43 · function

```
DialogResult SWorldPartitionBuildHLODsDialog::GetDialogResult() const
```

AST · строки 43–43

```
43 Возвращает Result
```

<a id="sym-1150207"></a>

## SWorldPartitionBuildHLODsDialog::OnBuildClicked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.h, строка 46 · prototype

```
FReply SWorldPartitionBuildHLODsDialog::OnBuildClicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150200)

<a id="sym-1150208"></a>

## SWorldPartitionBuildHLODsDialog::OnDeleteClicked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.h, строка 47 · prototype

```
FReply SWorldPartitionBuildHLODsDialog::OnDeleteClicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150201)

<a id="sym-1150209"></a>

## SWorldPartitionBuildHLODsDialog::OnCancelClicked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/HLOD/SWorldPartitionBuildHLODsDialog.h, строка 48 · prototype

```
FReply SWorldPartitionBuildHLODsDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150202)

<a id="sym-1150210"></a>

## SWorldPartitionConvertDialog::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.cpp, строка 13 · function

```
void SWorldPartitionConvertDialog::Construct(const FArguments & InArgs)
```

AST · строки 13–74

```
15 Записывает в ParentWindowPtr значение InArgs._ParentWindow.Get()
16 Записывает в ConvertOptions значение InArgs._ConvertOptions.Get()
17 Записывает в bClickedOk значение false
19 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
20 Объявляет — FDetailsViewArgs DetailsViewArgs;
21 Записывает в DetailsViewArgs.bAllowSearch значение false
22 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
23 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
25 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
28 Вызывает DetailsView->SetObject(ConvertOptions.Get(), true)
30 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(500.0f) [ DetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .IsEnabled(this, &SWorldPartitionConvertDialog::IsOkEnabled) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SWorldPartitionConvertDialog::OnOkClicked) .Text(LOCTEXT("OkButton", "Ok")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SWorldPartitionConvertDialog::OnCancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] ]
```

<a id="sym-1150211"></a>

## SWorldPartitionConvertDialog::IsOkEnabled

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.cpp, строка 76 · function

```
bool SWorldPartitionConvertDialog::IsOkEnabled() const
```

Результат определяет оператор != для левого операнда ConvertOptions->CommandletClass и правого операнда nullptr.

AST · строки 76–79

```
78 Возвращает ConvertOptions->CommandletClass != nullptr
```

<a id="sym-1150212"></a>

## SWorldPartitionConvertDialog::OnOkClicked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.cpp, строка 81 · function

```
FReply SWorldPartitionConvertDialog::OnOkClicked()
```

AST · строки 81–86

```
83 Записывает в bClickedOk значение true
84 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
85 Возвращает FReply::Handled()
```

<a id="sym-1150213"></a>

## SWorldPartitionConvertDialog::OnCancelClicked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.cpp, строка 88 · function

```
FReply SWorldPartitionConvertDialog::OnCancelClicked()
```

AST · строки 88–93

```
90 Записывает в bClickedOk значение false
91 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
92 Возвращает FReply::Handled()
```

<a id="sym-1150214"></a>

## SWorldPartitionConvertDialog::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.h, строка 22 · function

```
SWorldPartitionConvertDialog::SLATE_BEGIN_ARGS(SWorldPartitionConvertDialog)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1150215"></a>

## SWorldPartitionConvertDialog::SLATE_ATTRIBUTE

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.h, строка 24 · prototype

```
SWorldPartitionConvertDialog::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
A pointer to the parent window
```

<a id="sym-1150216"></a>

## SWorldPartitionConvertDialog::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.h, строка 36 · prototype

```
void SWorldPartitionConvertDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150210)

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs				Declaration used by the SNew() macro to construct this widget
@param	InViewModel			The UI logic not specific to slate
```

<a id="sym-1150217"></a>

## SWorldPartitionConvertDialog::ClickedOk

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.h, строка 40 · function

```
bool SWorldPartitionConvertDialog::ClickedOk() const
```

AST · строки 40–40

```
40 Возвращает bClickedOk
```

<a id="sym-1150218"></a>

## SWorldPartitionConvertDialog::OnOkClicked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.h, строка 43 · prototype

```
FReply SWorldPartitionConvertDialog::OnOkClicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150212)

<a id="sym-1150219"></a>

## SWorldPartitionConvertDialog::IsOkEnabled

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.h, строка 44 · prototype

```
bool SWorldPartitionConvertDialog::IsOkEnabled() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150211)

<a id="sym-1150220"></a>

## SWorldPartitionConvertDialog::OnCancelClicked

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionConvertDialog.h, строка 46 · prototype

```
FReply SWorldPartitionConvertDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150213)

<a id="sym-1150221"></a>

## SWorldPartitionEditor::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditor.cpp, строка 14 · function

```
void SWorldPartitionEditor::Construct(const FArguments & InArgs)
```

AST · строки 14–29

```
16 Операция — ChildSlot [ SAssignNew(ContentParent, SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) ]
22 Вызывает OnBrowseWorld(InArgs._InWorld)
24 Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::LoadModuleChecked<FWorldBrowserModule>("WorldBrowser");
25 Вызывает WorldBrowserModule.OnBrowseWorld.AddSP(this, &SWorldPartitionEditor::OnBrowseWorld)
26 Вызывает UWorldPartition::WorldPartitionChangedEvent.AddSP(this, &SWorldPartitionEditor::OnBrowseWorld)
28 Вызывает IWorldPartitionEditorModule::Get().OnWorldPartitionCreated().AddSP(this, &SWorldPartitionEditor::OnBrowseWorld)
```

<a id="sym-1150222"></a>

## SWorldPartitionEditor::~SWorldPartitionEditor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditor.cpp, строка 31 · function

```
SWorldPartitionEditor::~SWorldPartitionEditor()
```

AST · строки 31–51

```
33 Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::GetModuleChecked<FWorldBrowserModule>("WorldBrowser");
34 Вызывает WorldBrowserModule.OnBrowseWorld.RemoveAll(this)
35 Вызывает UWorldPartition::WorldPartitionChangedEvent.RemoveAll(this)
37 Вызывает IWorldPartitionEditorModule::Get().OnWorldPartitionCreated().RemoveAll(this)
39 Если (World.IsValid())
41   Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
43     Вызывает check(WorldPartition->GetWorld() == World)
44     Если (WorldPartition->WorldPartitionEditor)
46       Вызывает check(WorldPartition->WorldPartitionEditor == this)
47       Записывает в WorldPartition->WorldPartitionEditor значение nullptr
```

<a id="sym-1150223"></a>

## SWorldPartitionEditor::Refresh

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditor.cpp, строка 53 · function

```
void SWorldPartitionEditor::Refresh()
```

Передаёт управление GridView->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает GridView->Refresh()
```

<a id="sym-1150224"></a>

## SWorldPartitionEditor::Reconstruct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditor.cpp, строка 58 · function

```
void SWorldPartitionEditor::Reconstruct()
```

AST · строки 58–61

```
60 Вызывает ContentParent->SetContent(ConstructContentWidget())
```

<a id="sym-1150225"></a>

## SWorldPartitionEditor::FocusBox

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditor.cpp, строка 63 · function

```
void SWorldPartitionEditor::FocusBox(const FBox & Box) const
```

Передаёт управление GridView->FocusBox с аргументами Box. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает GridView->FocusBox(Box)
```

<a id="sym-1150226"></a>

## SWorldPartitionEditor::OnBrowseWorld

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditor.cpp, строка 68 · function

```
void SWorldPartitionEditor::OnBrowseWorld(UWorld * InWorld)
```

AST · строки 68–72

```
70 Записывает в World значение InWorld
71 Вызывает Reconstruct()
```

<a id="sym-1150227"></a>

## SWorldPartitionEditor::ConstructContentWidget

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditor.cpp, строка 74 · function

```
TSharedRef<SWidget> SWorldPartitionEditor::ConstructContentWidget()
```

AST · строки 74–140

```
76 Объявляет — FName EditorName = NAME_None;
77 Если (World.IsValid())
79   Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
81     Вызывает check(WorldPartition->GetWorld() == World)
82     Записывает в EditorName значение WorldPartition->GetWorldPartitionEditorName()
83     Записывает в WorldPartition->WorldPartitionEditor значение this
87 Объявляет — SWorldPartitionEditorGrid::PartitionEditorGridCreateInstanceFunc PartitionEditorGridCreateInstanceFunc = SWorldPartitionEditorGrid::GetPartitionEditorGridCreateInstanceFunc(EditorName);
89 Объявляет — TSharedRef<SWidget> Result = SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ SNew(SOverlay) // Grid view +SOverlay::Slot() [ PartitionEditorGridCreateInstanceFunc(GridView, World.Get()) ] // Grid view top status bar +SOverlay::Slot() .VAlign(VAlign_Top) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) ] ] ] // Grid view bottom status bar +SOverlay::Slot() .VAlign(VAlign_Bottom) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) ] ] ] ];
138 Вызывает Refresh()
139 Возвращает Result
```

<a id="sym-1150228"></a>

## SWorldPartitionEditorGrid::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid.cpp, строка 18 · function

```
void SWorldPartitionEditorGrid::Construct(const FArguments & InArgs)
```

AST · строки 18–37

```
20 Записывает в World значение InArgs._InWorld
21 Записывает в WorldPartition значение World.IsValid() ? World->GetWorldPartition() : nullptr
23 Если (IsDisabled())
25   Объявляет — const FText Message = LOCTEXT("WorldPartitionIsDisabled", "World Partition is disabled for this map");
27   Операция — ChildSlot .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(Message) .ColorAndOpacity(FSlateColor::UseForeground()) ]
36 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
```

<a id="sym-1150229"></a>

## SWorldPartitionEditorGrid::RegisterPartitionEditorGridCreateInstanceFunc

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid.cpp, строка 39 · function

```
void SWorldPartitionEditorGrid::RegisterPartitionEditorGridCreateInstanceFunc(FName Name,PartitionEditorGridCreateInstanceFunc CreateFunc)
```

Передаёт управление PartitionEditorGridCreateInstanceFactory.Add с аргументами Name, CreateFunc. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает PartitionEditorGridCreateInstanceFactory.Add(Name, CreateFunc)
```

<a id="sym-1150230"></a>

## SWorldPartitionEditorGrid::GetPartitionEditorGridCreateInstanceFunc

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid.cpp, строка 44 · function

```
SWorldPartitionEditorGrid::PartitionEditorGridCreateInstanceFunc SWorldPartitionEditorGrid::GetPartitionEditorGridCreateInstanceFunc(FName Name)
```

AST · строки 44–47

```
46 Возвращает *PartitionEditorGridCreateInstanceFactory.Find(Name)
```

<a id="sym-1150231"></a>

## SWorldPartitionEditorGrid::GetPlayerView

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid.cpp, строка 49 · function

```
bool SWorldPartitionEditorGrid::GetPlayerView(FVector & Location,FRotator & Rotation) const
```

AST · строки 49–65

```
52 Если (GEditor->PlayWorld)
54   Цикл — for (FConstPlayerControllerIterator Iterator = GEditor->PlayWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
56     Если (APlayerController* PlayerActor = Iterator->Get())
58       Вызывает PlayerActor->GetPlayerViewPoint(Location, Rotation)
59       Возвращает true
64 Возвращает false
```

<a id="sym-1150232"></a>

## SWorldPartitionEditorGrid::GetObserverView

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid.cpp, строка 67 · function

```
bool SWorldPartitionEditorGrid::GetObserverView(FVector & Location,FRotator & Rotation) const
```

AST · строки 67–87

```
70 Если (GEditor->bIsSimulatingInEditor && GCurrentLevelEditingViewportClient->IsSimulateInEditorViewport())
72   Записывает в Rotation значение GCurrentLevelEditingViewportClient->GetViewRotation()
73   Записывает в Location значение GCurrentLevelEditingViewportClient->GetViewLocation()
74   Возвращает true
78 Если (!GEditor->PlayWorld)
80   Если (FWorldPartitionEditorModule::GetActiveLevelViewportCameraInfo(Location, Rotation))
82     Возвращает true
86 Возвращает false
```

<a id="sym-1150233"></a>

## SWorldPartitionEditorGrid::Refresh

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid.cpp, строка 89 · function

```
void SWorldPartitionEditorGrid::Refresh()
```

AST · строки 89–104

```
91 Объявляет — TWeakPtr<class ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")).GetLevelEditorInstance();
92 Если (LevelEditor.IsValid())
94   Объявляет — TArray<TWeakPtr<class ISceneOutliner>> SceneOutlinerPtrs = LevelEditor.Pin()->GetAllSceneOutliners();
96   Перебор — for (TWeakPtr<class ISceneOutliner> SceneOutlinerPtr : SceneOutlinerPtrs)
98     Если (TSharedPtr<class ISceneOutliner> SceneOutlinerPin = SceneOutlinerPtr.Pin())
100       Вызывает SceneOutlinerPin->FullRefresh()
```

<a id="sym-1150234"></a>

## SWorldPartitionEditorGrid::IsDisabled

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid.cpp, строка 106 · function

```
bool SWorldPartitionEditorGrid::IsDisabled() const
```

AST · строки 106–109

```
108 Возвращает !WorldPartition.IsValid()
```

<a id="sym-1150235"></a>

## __anonc7a51c570102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 63 · function

```
__anonc7a51c570102
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Записывает в GShowEditorProfilingStats значение !GShowEditorProfilingStats
```

<a id="sym-1150236"></a>

## FWeightedMovingAverageScope::FWeightedMovingAverageScope

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 69 · function

```
FWeightedMovingAverageScope::FWeightedMovingAverageScope(double & InValue)
```

Границы Ctags · строки 69–73

```
72 Записывает в Time значение -FPlatformTime::Seconds()
```

<a id="sym-1150237"></a>

## FWeightedMovingAverageScope::~FWeightedMovingAverageScope

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 75 · function

```
FWeightedMovingAverageScope::~FWeightedMovingAverageScope()
```

AST · строки 75–78

```
77 Записывает в Value значение FMath::WeightedMovingAverage(Time + FPlatformTime::Seconds(), Value, 0.05)
```

<a id="sym-1150238"></a>

## F2DRectBooleanSubtract::F2DRectBooleanSubtract

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 88 · function

```
F2DRectBooleanSubtract::F2DRectBooleanSubtract(const FBox2D & Rect)
```

Передаёт управление Rects.Add с аргументами Rect. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Rects.Add(Rect)
```

<a id="sym-1150239"></a>

## F2DRectBooleanSubtract::SubRect

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 93 · function

```
void F2DRectBooleanSubtract::SubRect(const FBox2D & SubRect)
```

AST · строки 93–145

```
95 Объявляет — TArray<FBox2D> NewRects;
97 Цикл — for (auto It(Rects.CreateIterator()); It; ++It)
99   Если (SubRect.Intersect(*It))
101     Если (SubRect.IsInsideOrOn(It->Min) && SubRect.IsInsideOrOn(It->Max))
103       Вызывает It.RemoveCurrent()
104       Переходит к следующей итерации — continue;
107     Объявляет — const FBox2D ClipRect = It->Overlap(SubRect);
109     Если (ClipRect.GetArea())
111       Объявляет — const bool bClipTop = (ClipRect.Min.Y > It->Min.Y) && (ClipRect.Min.Y < It->Max.Y);
112       Объявляет — const bool bClipBottom = (ClipRect.Max.Y < It->Max.Y) && (ClipRect.Max.Y > It->Min.Y);
113       Объявляет — const bool bClipLeft = (ClipRect.Min.X > It->Min.X) && (ClipRect.Min.X < It->Max.X);
114       Объявляет — const bool bClipRight = (ClipRect.Max.X < It->Max.X) && (ClipRect.Max.X > It->Min.X);
116       Если (bClipTop || bClipBottom || bClipLeft || bClipRight)
118         Если (bClipTop)
120           Вызывает NewRects.Emplace(It->Min, FVector2D(It->Max.X, ClipRect.Min.Y))
123         Если (bClipBottom)
125           Вызывает NewRects.Emplace(FVector2D(It->Min.X, ClipRect.Max.Y), It->Max)
128         Если (bClipLeft)
130           Вызывает NewRects.Emplace(FVector2D(It->Min.X, ClipRect.Min.Y), FVector2D(ClipRect.Min.X, ClipRect.Max.Y))
133         Если (bClipRight)
135           Вызывает NewRects.Emplace(FVector2D(ClipRect.Max.X, ClipRect.Min.Y), FVector2D(It->Max.X, ClipRect.Max.Y))
138         Вызывает It.RemoveCurrent()
144 Обновляет Rects операцией += с NewRects
```

<a id="sym-1150240"></a>

## F2DRectBooleanSubtract::GetRects

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 147 · function

```
const TArray<FBox2D> F2DRectBooleanSubtract::GetRects() const
```

AST · строки 147–150

```
149 Возвращает Rects
```

<a id="sym-1150241"></a>

## IsBoundsSelected

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 156 · function

```
bool IsBoundsSelected(const FBox & SelectBox,const FBox & Bounds)
```

AST · строки 156–159

```
158 Возвращает SelectBox.IsValid && Bounds.IntersectXY(SelectBox) && !Bounds.IsInsideXY(SelectBox)
```

<a id="sym-1150242"></a>

## IsBoundsHovered

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 161 · function

```
bool IsBoundsHovered(const FVector2D & Point,const FBox & Bounds)
```

AST · строки 161–164

```
163 Возвращает Bounds.IsInsideOrOnXY(FVector(Point.X, Point.Y, 0))
```

<a id="sym-1150243"></a>

## IsBoundsEdgeHovered

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 166 · function

```
bool IsBoundsEdgeHovered(const FVector2D & Point,const FBox2D & Bounds,float Size)
```

AST · строки 166–170

```
168 Объявляет — const float DistanceToPoint = FMath::Sqrt(Bounds.ExpandBy(-Size * 0.5f).ComputeSquaredDistanceToPoint(Point));
169 Возвращает DistanceToPoint > UE_KINDA_SMALL_NUMBER && DistanceToPoint < Size
```

<a id="sym-1150244"></a>

## HitTestZFromLocation

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 172 · function

```
bool HitTestZFromLocation(UWorld * World,const FVector2D & WorldLocation,FHitResult & OutResult)
```

AST · строки 172–178

```
174 Объявляет — const FVector TraceStart(WorldLocation.X, WorldLocation.Y, HALF_WORLD_MAX);
175 Объявляет — const FVector TraceEnd(WorldLocation.X, WorldLocation.Y, -HALF_WORLD_MAX);
176 Объявляет — const FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(SWorldPartitionEditorGrid2D_HitTestZFromLocation), true);
177 Возвращает World->LineTraceSingleByChannel(OutResult, TraceStart, TraceEnd, ECC_Visibility, TraceParams)
```

<a id="sym-1150245"></a>

## GetRegisteredEditorLoaderAdapters

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 180 · function

```
const TSet<TObjectPtr<UWorldPartitionEditorLoaderAdapter>> & GetRegisteredEditorLoaderAdapters(UWorldPartition * WorldPartition)
```

Границы Ctags · строки 180–184

```
182 Объявляет — static const TSet<TObjectPtr<UWorldPartitionEditorLoaderAdapter>> EmptyRegisteredEditorLoaderAdapters;
183 Возвращает WorldPartition->IsStreamingEnabled() ? WorldPartition->GetRegisteredEditorLoaderAdapters() : EmptyRegisteredEditorLoaderAdapters
```

<a id="sym-1150246"></a>

## ForEachIntersectingLoaderAdapters

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 187 · function

```
void ForEachIntersectingLoaderAdapters(UWorldPartition * WorldPartition,const FBox & SelectBox,T Func)
```

AST · строки 187–218

```
189 Перебор — for (UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter : GetRegisteredEditorLoaderAdapters(WorldPartition))
191   Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = EditorLoaderAdapter->GetLoaderAdapter())
193     Если (LoaderAdapter->GetBoundingBox().IsSet() && IsBoundsSelected(SelectBox, *LoaderAdapter->GetBoundingBox()))
195       Вызывает Func(EditorLoaderAdapter)
200 Вызывает FWorldPartitionHelpers::ForEachIntersectingActorDescInstance(WorldPartition, SelectBox, [&](const FWorldPartitionActorDescInstance* ActorDescInstance) { if (AActor* Actor = ActorDescInstance->GetActor()) { if (ActorDescInstance->GetActorNativeClass()->ImplementsInterface(UWorldPartitionActorLoaderInterface::StaticClass())) { if (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(Actor)->GetLoaderAdapter()) { if (IsBoundsSelected(SelectBox, ActorDescInstance->GetEditorBounds())) { Func(Actor); } } } } return true; })
```

<a id="sym-1150247"></a>

## ForEachIntersectingLoaderAdapters::__anonc7a51c570202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 201 · function

```
ForEachIntersectingLoaderAdapters::__anonc7a51c570202(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 201–217

```
200 Захват лямбды — [&]
202 Если (AActor* Actor = ActorDescInstance->GetActor())
204   Если (ActorDescInstance->GetActorNativeClass()->ImplementsInterface(UWorldPartitionActorLoaderInterface::StaticClass()))
206     Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(Actor)->GetLoaderAdapter())
208       Если (IsBoundsSelected(SelectBox, ActorDescInstance->GetEditorBounds()))
210         Вызывает Func(Actor)
216 Возвращает true
```

<a id="sym-1150248"></a>

## SWorldPartitionEditorGrid2D::FEditorCommands::FEditorCommands

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 220 · function

```
SWorldPartitionEditorGrid2D::FEditorCommands::FEditorCommands()
```

Границы Ctags · строки 220–228

```
228 Пустое тело функции.
```

<a id="sym-1150249"></a>

## SWorldPartitionEditorGrid2D::FEditorCommands::RegisterCommands

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 230 · function

```
void SWorldPartitionEditorGrid2D::FEditorCommands::RegisterCommands()
```

Границы Ctags · строки 230–259

```
233 Вызывает UI_COMMAND(CreateRegionFromSelection, "Load Region From Selection", "Load region from selection.", EUserInterfaceActionType::Button, FInputChord())
234 Вызывает UI_COMMAND(BuildHLODsForSelection, "Build HLODs For Selection", "Build HLODs in selected area.", EUserInterfaceActionType::Button, FInputChord())
235 Вызывает UI_COMMAND(BuildHLODsForSelectedRegions, "Build HLODs For Selected Region(s)", "Build HLODs for the selected region(s).", EUserInterfaceActionType::Button, FInputChord())
236 Вызывает UI_COMMAND(ConvertSelectedRegionsToActors, "Convert Selected Region(s) To Actor(s)", "Convert the selected region(s) to actor(s).", EUserInterfaceActionType::Button, FInputChord())
237 Вызывает UI_COMMAND(LoadSelectedRegions, "Load Selected Region(s)", "Load the selected region(s).", EUserInterfaceActionType::Button, FInputChord())
238 Вызывает UI_COMMAND(UnloadSelectedRegions, "Unload Selected Region(s)", "Unload the selected region(s).", EUserInterfaceActionType::Button, FInputChord())
239 Вызывает UI_COMMAND(MoveCameraHere, "Move Camera Here", "Move the camera to the selected location.", EUserInterfaceActionType::Button, FInputChord())
240 Вызывает UI_COMMAND(PlayFromHere, "Play From Here", "Play from here.", EUserInterfaceActionType::Button, FInputChord())
241 Вызывает UI_COMMAND(LoadFromHere, "Load From Here", "Load from here.", EUserInterfaceActionType::Button, FInputChord())
242 Вызывает UI_COMMAND(BugItHere, "Bug It Here", "Log BugItGo command of the selected location to console (also adds it to clipboard).", EUserInterfaceActionType::Button, FInputChord())
245 Вызывает UI_COMMAND(FollowPlayerInPIE, "Follow Player In PIE", "Follow Player In PIE.", EUserInterfaceActionType::ToggleButton, FInputChord())
246 Вызывает UI_COMMAND(BugItGoLoadRegion, "BugItGo Load Region", "Using BugItGo command, it will create a loading region and zoom on it.", EUserInterfaceActionType::ToggleButton, FInputChord())
248 Вызывает UI_COMMAND(ShowActors, "Actor(s)", "Show Actor(s).", EUserInterfaceActionType::ToggleButton, FInputChord())
249 Вызывает UI_COMMAND(ShowHLODActors, "HLOD Actor(s)", "Show HLOD Actor(s).", EUserInterfaceActionType::ToggleButton, FInputChord())
250 Вызывает UI_COMMAND(ShowGrid, "Grid", "Show Grid.", EUserInterfaceActionType::ToggleButton, FInputChord())
251 Вызывает UI_COMMAND(ShowMiniMap, "Minimap", "Show the minimap texture.", EUserInterfaceActionType::ToggleButton, FInputChord())
252 Вызывает UI_COMMAND(ShowCoords, "Coordinates", "Show grid cell coordinates, you might need to zoom closer to see them.", EUserInterfaceActionType::ToggleButton, FInputChord())
253 Вызывает UI_COMMAND(ShowMouseCoords, "Mouse Coordinates", "Show mouse world coordinates.", EUserInterfaceActionType::ToggleButton, FInputChord())
254 Вызывает UI_COMMAND(ShowLoadingRegions, "Loading Regions", "Show loading regions.", EUserInterfaceActionType::ToggleButton, FInputChord())
256 Вызывает UI_COMMAND(FocusSelection, "Focus Selection", "Focus Selection.", EUserInterfaceActionType::ToggleButton, FInputChord())
257 Вызывает UI_COMMAND(FocusLoadedRegions, "Focus Loaded Regions", "Focus Loaded Regions.", EUserInterfaceActionType::ToggleButton, FInputChord())
258 Вызывает UI_COMMAND(FocusWorld, "Focus World", "Focus World.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-1150250"></a>

## SWorldPartitionEditorGrid2D::SToolBar::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 261 · function

```
void SWorldPartitionEditorGrid2D::SToolBar::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 261–352

```
263 Записывает в WPEditorGrid2D значение InArgs._WPEditorGrid2D
264 Вызывает check(WPEditorGrid2D)
265 Записывает в CommandList значение WPEditorGrid2D->CommandList
267 Объявляет — auto MakeQuickActionsToolBarWidget = [this]() { FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None); FName ToolBarStyle = "EditorViewportToolBar"; ToolbarBuilder.SetStyle(&FAppStyle::Get(), ToolBarStyle); ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed); const FEditableTextBoxStyle& TextBoxStyle = FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox"); ToolbarBuilder.BeginSection("QuickActions"); { ToolbarBuilder.BeginBlockGroup(); const FEditorCommands& Commands = FEditorCommands::Get(); ToolbarBuilder.AddToolBarButton(Commands.FocusSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>()); ToolbarBuilder.AddToolBarButton(Commands.FocusLoadedRegions, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>()); ToolbarBuilder.AddToolBarButton(Commands.FocusWorld, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>()); ToolbarBuilder.EndBlockGroup(); } ToolbarBuilder.EndSection(); return ToolbarBuilder.MakeWidget(); };
293 Объявляет — const FMargin ToolbarSlotPadding(4.0f, 1.0f);
294 Объявляет — const FMargin ToolbarButtonPadding(4.0f, 0.0f);
296 Объявляет — TSharedPtr<SHorizontalBox> MainBoxPtr;
298 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewportToolBar.Background")) .Cursor(EMouseCursor::Default) [ SAssignNew(MainBoxPtr, SHorizontalBox) ] ]
309 Операция — MainBoxPtr->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Cursor(EMouseCursor::Default) .Image("EditorViewportToolBar.OptionsDropdown") .OnGetMenuContent(this, &SToolBar::GenerateOptionsMenu) .Visibility(this, &SToolBar::IsOptionsMenuVisible) ]
322 Операция — MainBoxPtr->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .Label(LOCTEXT("ShowMenuTitle", "Show")) .Cursor(EMouseCursor::Default) .ParentToolBar(SharedThis(this)) .OnGetMenuContent(this, &SToolBar::GenerateShowMenu) ]
334 Операция — MainBoxPtr->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .Label(LOCTEXT("BuildMenuTitle", "Build")) .Cursor(EMouseCursor::Default) .ParentToolBar(SharedThis(this)) .OnGetMenuContent(this, &SToolBar::GenerateBuildMenu) ]
346 Операция — MainBoxPtr->AddSlot() .Padding(ToolbarSlotPadding) .HAlign(HAlign_Right) [ MakeQuickActionsToolBarWidget() ]
```

<a id="sym-1150251"></a>

## SWorldPartitionEditorGrid2D::SToolBar::Construct::__anonc7a51c570302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 268 · function

```
SWorldPartitionEditorGrid2D::SToolBar::Construct::__anonc7a51c570302()
```

Лямбда AST · строки 268–291

```
267 Захват лямбды — [this]
269 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None);
271 Объявляет — FName ToolBarStyle = "EditorViewportToolBar";
272 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), ToolBarStyle)
273 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
275 Объявляет — const FEditableTextBoxStyle& TextBoxStyle = FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
277 Вызывает ToolbarBuilder.BeginSection("QuickActions")
279 Вызывает ToolbarBuilder.BeginBlockGroup()
281 Объявляет — const FEditorCommands& Commands = FEditorCommands::Get();
282 Вызывает ToolbarBuilder.AddToolBarButton(Commands.FocusSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>())
283 Вызывает ToolbarBuilder.AddToolBarButton(Commands.FocusLoadedRegions, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>())
284 Вызывает ToolbarBuilder.AddToolBarButton(Commands.FocusWorld, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>())
286 Вызывает ToolbarBuilder.EndBlockGroup()
288 Вызывает ToolbarBuilder.EndSection()
290 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-1150252"></a>

## SWorldPartitionEditorGrid2D::SToolBar::IsOptionsMenuVisible

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 354 · function

```
EVisibility SWorldPartitionEditorGrid2D::SToolBar::IsOptionsMenuVisible() const
```

Границы Ctags · строки 354–362

```
356 Если (GetDefault<UWorldPartitionEditorSettings>()->GetDisablePIE() && !GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor())
358   Возвращает EVisibility::Collapsed
361 Возвращает EVisibility::Visible
```

<a id="sym-1150253"></a>

## SWorldPartitionEditorGrid2D::SToolBar::GenerateUnloadedOpacitySlider

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 364 · function

```
TSharedRef<SWidget> SWorldPartitionEditorGrid2D::SToolBar::GenerateUnloadedOpacitySlider() const
```

Границы Ctags · строки 364–378

```
366 Объявляет — const float OpacityMinValue = 0.5f;
367 Объявляет — const float OpacityMaxValue = 0.8f;
369 Возвращает SNew(SSlider) .ToolTipText(LOCTEXT("MinimapUnloadedOpactiyToolTip", "Adjust the opacity of the unloaded regions of the minimap.")) .MinValue(OpacityMinValue) .MaxValue(OpacityMaxValue) .Value(WPEditorGrid2D, &SWorldPartitionEditorGrid2D::GetMiniMapUnloadedOpacity) .OnValueChanged(WPEditorGrid2D, &SWorldPartitionEditorGrid2D::SetMiniMapUnloadedOpacity) .OnMouseCaptureEnd(WPEditorGrid2D, &SWorldPartitionEditorGrid2D::SaveMiniMapUnloadedOpacityUserSetting) .IsEnabled(WPEditorGrid2D, &SWorldPartitionEditorGrid2D::IsMiniMapUnloadedOpacityEnabled)
```

<a id="sym-1150254"></a>

## SWorldPartitionEditorGrid2D::SToolBar::GenerateOptionsMenu

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 380 · function

```
TSharedRef<SWidget> SWorldPartitionEditorGrid2D::SToolBar::GenerateOptionsMenu() const
```

Границы Ctags · строки 380–398

```
382 Объявляет — static const FName MenuName(TEXT("WorldPartition.OptionsMenu"));
384 Объявляет — const FEditorCommands& Commands = FEditorCommands::Get();
385 Объявляет — UToolMenu* OptionsMenu = UToolMenus::Get()->RegisterMenu(MenuName);
387 Объявляет — static const FName SectionGeneralName(TEXT("Options.General"));
388 Объявляет — FToolMenuSection& SectionGeneral = OptionsMenu->FindOrAddSection(SectionGeneralName);
389 Вызывает SectionGeneral.AddMenuEntry(Commands.FollowPlayerInPIE)
390 Вызывает SectionGeneral.AddMenuEntry(Commands.BugItGoLoadRegion)
392 Объявляет — static const FName SectionMinimapName(TEXT("Options.Minimap"));
393 Объявляет — FToolMenuSection& SectionMinimap = OptionsMenu->AddSection(SectionMinimapName, LOCTEXT("WorldPartitionOptionsMenuMinimap", "Minimap"));
394 Объявляет — static const FName SliderUnloadedOpacityName(TEXT("UnloadedOpacity"));
395 Вызывает SectionMinimap.AddEntry(FToolMenuEntry::InitWidget(SliderUnloadedOpacityName, GenerateUnloadedOpacitySlider(), LOCTEXT("UnloadedOpacity", "Unloaded Opacity"), true))
397 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(CommandList))
```

<a id="sym-1150255"></a>

## SWorldPartitionEditorGrid2D::SToolBar::GenerateShowMenu

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 400 · function

```
TSharedRef<SWidget> SWorldPartitionEditorGrid2D::SToolBar::GenerateShowMenu() const
```

Границы Ctags · строки 400–418

```
402 Объявляет — static const FName MenuName(TEXT("WorldPartition.ShowMenu"));
403 Объявляет — static const FName SectionName(TEXT("Show"));
405 Объявляет — const FEditorCommands& Commands = FEditorCommands::Get();
406 Объявляет — UToolMenu* ShowMenu = UToolMenus::Get()->RegisterMenu(MenuName);
408 Объявляет — FToolMenuSection& Section = ShowMenu->FindOrAddSection(SectionName);
409 Вызывает Section.AddMenuEntry(Commands.ShowActors)
410 Вызывает Section.AddMenuEntry(Commands.ShowHLODActors)
411 Вызывает Section.AddMenuEntry(Commands.ShowGrid)
412 Вызывает Section.AddMenuEntry(Commands.ShowMiniMap)
413 Вызывает Section.AddMenuEntry(Commands.ShowCoords)
414 Вызывает Section.AddMenuEntry(Commands.ShowMouseCoords)
415 Вызывает Section.AddMenuEntry(Commands.ShowLoadingRegions)
417 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(CommandList))
```

<a id="sym-1150256"></a>

## SWorldPartitionEditorGrid2D::SToolBar::GenerateBuildMenu

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 420 · function

```
TSharedRef<SWidget> SWorldPartitionEditorGrid2D::SToolBar::GenerateBuildMenu() const
```

Границы Ctags · строки 420–436

```
422 Объявляет — static const FName MenuName(TEXT("WorldPartition.BuildMenu"));
423 Объявляет — static const FName SectionName(TEXT("Build"));
425 Объявляет — UToolMenu* BuildMenu = UToolMenus::Get()->RegisterMenu(MenuName);
427 Объявляет — FToolMenuSection& Section = BuildMenu->FindOrAddSection(SectionName);
428 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
429 Объявляет — const FLevelEditorCommands& LevelEditorCommands = LevelEditorModule.GetLevelEditorCommands();
430 Вызывает Section.AddMenuEntry(LevelEditorCommands.BuildHLODs)
431 Вызывает Section.AddMenuEntry(LevelEditorCommands.BuildHLODs_SelectedActors)
432 Вызывает Section.AddMenuEntry(LevelEditorCommands.BuildMinimap)
433 Вызывает Section.AddMenuEntry(LevelEditorCommands.BuildLandscapeSplineMeshes)
435 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(LevelEditorModule.GetGlobalLevelEditorActions()))
```

<a id="sym-1150257"></a>

## SWorldPartitionEditorGrid2D::SWorldPartitionEditorGrid2D

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 438 · function

```
SWorldPartitionEditorGrid2D::SWorldPartitionEditorGrid2D()
```

AST · строки 438–466

```
439 Инициализирует — : CommandList(MakeShareable(new FUICommandList)) , ChildSlot(this) , Scale(0.001f) , Trans(ForceInit) , ScreenRect(ForceInit) , bIsDragSelecting(false) , bIsPanning(false) , bIsMeasuring(false) , bShowActors(false) , bShowHLODActors(false) , bShowGrid(true) , bShowLoadingRegions(true) , bShowMiniMap(true) , bShowMouseCoords(false) , bFollowPlayerInPIE(false) , SelectBox(ForceInit) , SelectBoxGridSnapped(ForceInit) , WorldMiniMapBounds(ForceInit) , TickTime(0) , PaintTime(0)
460 Вызывает FEditorCommands::Register()
462 Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::LoadModuleChecked<FWorldBrowserModule>("WorldBrowser");
463 Вызывает WorldBrowserModule.OnShutdown().AddLambda([](){ FEditorCommands::Unregister(); })
465 Записывает в MiniMapUnloadedOpacity значение GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetMinimapUnloadedOpacity()
```

<a id="sym-1150258"></a>

## SWorldPartitionEditorGrid2D::SWorldPartitionEditorGrid2D::__anonc7a51c570402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 463 · function

```
SWorldPartitionEditorGrid2D::SWorldPartitionEditorGrid2D::__anonc7a51c570402()
```

Лямбда AST · строки 463–463

```
463 Захват лямбды — []
463 Вызывает FEditorCommands::Unregister()
```

<a id="sym-1150259"></a>

## SWorldPartitionEditorGrid2D::~SWorldPartitionEditorGrid2D

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 468 · function

```
SWorldPartitionEditorGrid2D::~SWorldPartitionEditorGrid2D()
```

AST · строки 468–469

```
469 Пустое тело функции.
```

<a id="sym-1150260"></a>

## SWorldPartitionEditorGrid2D::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 471 · function

```
void SWorldPartitionEditorGrid2D::Construct(const FArguments & InArgs)
```

AST · строки 471–553

```
473 Вызывает SWorldPartitionEditorGrid::Construct(SWorldPartitionEditorGrid::FArguments().InWorld(InArgs._InWorld))
476 Записывает в Trans значение FVector2D(0, 0)
477 Записывает в Scale значение 0.00133333332f
478 Записывает в TotalMouseDelta значение 0
479 Записывает в SmallLayoutFont значение FCoreStyle::GetDefaultFontStyle("Regular", 10)
481 Если (GetWorldPartition())
483   Вызывает UpdateWorldMiniMapDetails()
484   Записывает в bShowActors значение !WorldMiniMapBrush.HasUObject()
488 Объявляет — const FMargin ToolbarSlotPadding(4.0f, 1.0f);
489 Объявляет — const float BottomPartMinDesiredHeight(25.0f);
491 Операция — ChildSlot [ SNew(SOverlay) // Toolbar + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(ToolbarSlotPadding) [ SNew(SToolBar) .WPEditorGrid2D(this) ] // Bottom section +SOverlay::Slot() .VAlign(VAlign_Bottom) .Padding(10.f, 0.f, 0.f, 1.f) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(ViewportWidget, SWorldPartitionViewportWidget) .Clickable(false) .Visibility_Lambda([this]() { return ViewportWidget->GetVisibility(GetWorld()); }) ] ] + SUniformGridPanel::Slot(1, 0) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .MinDesiredHeight(BottomPartMinDesiredHeight) [ SAssignNew(TextWorldBoundsInKMWidget, STextBlock) ] ] + SUniformGridPanel::Slot(2, 0) [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .MinDesiredHeight(BottomPartMinDesiredHeight) [ SAssignNew(TextRulerWidget, STextBlock) ] ] ] ]
546 Вызывает BindCommands()
548 Вызывает ExternalDirtyActorsTracker.Reset()
549 Если (InArgs._InWorld)
551   Записывает в ExternalDirtyActorsTracker значение MakeUnique<FExternalDirtyActorsTracker>(InArgs._InWorld->PersistentLevel, this)
```

<a id="sym-1150261"></a>

## SWorldPartitionEditorGrid2D::Construct::__anonc7a51c570502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 520 · function

```
SWorldPartitionEditorGrid2D::Construct::__anonc7a51c570502()
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — [this]
520 Возвращает ViewportWidget->GetVisibility(GetWorld())
```

<a id="sym-1150262"></a>

## SWorldPartitionEditorGrid2D::BindCommands

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 555 · function

```
void SWorldPartitionEditorGrid2D::BindCommands()
```

AST · строки 555–654

```
557 Объявляет — auto CanCreateRegionFromSelection = [this]() { return !!SelectBoxGridSnapped.IsValid; };
562 Объявляет — auto CanLoadUnloadSelectedRegions = [this](bool bLoad) { for (const TWeakInterfacePtr<IWorldPartitionActorLoaderInterface>& SelectedLoaderAdapter : SelectedLoaderInterfaces) { if (IWorldPartitionActorLoaderInterface* LoaderInterface = SelectedLoaderAdapter.Get()) { if (bLoad != LoaderInterface->GetLoaderAdapter()->IsLoaded()) { return true; } } } return false; };
578 Объявляет — auto CanBuildHLODsForSelectedRegions = [this]() { for (const TWeakInterfacePtr<IWorldPartitionActorLoaderInterface>& SelectedLoaderAdapter : SelectedLoaderInterfaces) { if (IWorldPartitionActorLoaderInterface* LoaderInterface = SelectedLoaderAdapter.Get()) { if (LoaderInterface->GetLoaderAdapter()->GetBoundingBox().IsSet()) { return true; } } } return false; };
593 Объявляет — auto CanConvertSelectedRegionsToActors = [this]() { for (const TWeakInterfacePtr<IWorldPartitionActorLoaderInterface>& SelectedLoaderAdapter : SelectedLoaderInterfaces) { if (UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = Cast<UWorldPartitionEditorLoaderAdapter>(SelectedLoaderAdapter.Get())) { return true; } }; return false; };
605 Объявляет — auto CanLoadSelectedRegions = [this, CanLoadUnloadSelectedRegions]() { return CanLoadUnloadSelectedRegions(true); };
606 Объявляет — auto CanUnloadSelectedRegions = [this, CanLoadUnloadSelectedRegions]() { return CanLoadUnloadSelectedRegions(false); };
608 Объявляет — auto CanLoadFromHere = [this]() { return GetWorldPartition()->IsStreamingEnabled(); };
613 Объявляет — auto CanFocusSelection = [this]() { if (UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(GetWorld())) { return IsInteractive() && (GEditor->GetSelectedActors()->Num() || WorldPartitionSubsystem->SelectedActorHandles.Num()); } return false; };
624 Объявляет — const FEditorCommands& Commands = FEditorCommands::Get();
626 Вызывает CommandList->MapAction(Commands.CreateRegionFromSelection, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::CreateRegionFromSelection), FCanExecuteAction::CreateLambda(CanCreateRegionFromSelection))
627 Вызывает CommandList->MapAction(Commands.BuildHLODsForSelection, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::BuildHLODsForSelection), FCanExecuteAction::CreateLambda(CanCreateRegionFromSelection))
628 Вызывает CommandList->MapAction(Commands.BuildHLODsForSelectedRegions, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::BuildHLODsForSelectedRegions), FCanExecuteAction::CreateLambda(CanBuildHLODsForSelectedRegions))
629 Вызывает CommandList->MapAction(Commands.LoadSelectedRegions, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::LoadSelectedRegions), FCanExecuteAction::CreateLambda(CanLoadSelectedRegions))
630 Вызывает CommandList->MapAction(Commands.UnloadSelectedRegions, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::UnloadSelectedRegions), FCanExecuteAction::CreateLambda(CanUnloadSelectedRegions))
631 Вызывает CommandList->MapAction(Commands.ConvertSelectedRegionsToActors, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::ConvertSelectedRegionsToActors), FCanExecuteAction::CreateLambda(CanConvertSelectedRegionsToActors))
632 Вызывает CommandList->MapAction(Commands.MoveCameraHere, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::MoveCameraHere))
633 Вызывает CommandList->MapAction(Commands.PlayFromHere, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::PlayFromHere))
634 Вызывает CommandList->MapAction(Commands.LoadFromHere, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::LoadFromHere), FCanExecuteAction::CreateLambda(CanLoadFromHere))
635 Вызывает CommandList->MapAction(Commands.BugItHere, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::BugItHere))
638 Вызывает CommandList->MapAction(Commands.FollowPlayerInPIE, FExecuteAction::CreateLambda([this]() { bFollowPlayerInPIE = !bFollowPlayerInPIE; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bFollowPlayerInPIE; }), FIsActionButtonVisible::CreateLambda([this]() { return !GetDefault<UWorldPartitionEditorSettings>()->GetDisablePIE(); }))
639 Вызывает CommandList->MapAction(Commands.BugItGoLoadRegion, FExecuteAction::CreateLambda([this]() { GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->SetBugItGoLoadRegion(!GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetBugItGoLoadRegion()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetBugItGoLoadRegion(); }), FIsActionButtonVisible::CreateLambda([this]() { return GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor(); }))
642 Вызывает CommandList->MapAction(Commands.ShowActors, FExecuteAction::CreateLambda([this]() { bShowActors = !bShowActors; InvalidateShownActorsCache(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bShowActors; }))
643 Вызывает CommandList->MapAction(Commands.ShowHLODActors, FExecuteAction::CreateLambda([this]() { bShowHLODActors = !bShowHLODActors; InvalidateShownActorsCache(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bShowHLODActors; }))
644 Вызывает CommandList->MapAction(Commands.ShowGrid, FExecuteAction::CreateLambda([this]() { bShowGrid = !bShowGrid; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bShowGrid; }))
645 Вызывает CommandList->MapAction(Commands.ShowMiniMap, FExecuteAction::CreateLambda([this]() { bShowMiniMap = !bShowMiniMap; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bShowMiniMap; }))
646 Вызывает CommandList->MapAction(Commands.ShowCoords, FExecuteAction::CreateLambda([this]() { GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->SetShowCellCoords(!GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetShowCellCoords()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetShowCellCoords(); }), FIsActionButtonVisible::CreateLambda([this]() { return (GetWorldPartition() && GetWorldPartition()->IsStreamingEnabled()); }))
647 Вызывает CommandList->MapAction(Commands.ShowMouseCoords, FExecuteAction::CreateLambda([this]() { bShowMouseCoords = !bShowMouseCoords; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bShowMouseCoords; }))
648 Вызывает CommandList->MapAction(Commands.ShowLoadingRegions, FExecuteAction::CreateLambda([this]() { bShowLoadingRegions = !bShowLoadingRegions; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bShowLoadingRegions; }))
651 Вызывает CommandList->MapAction(Commands.FocusSelection, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::FocusSelection), FCanExecuteAction::CreateLambda(CanFocusSelection))
652 Вызывает CommandList->MapAction(Commands.FocusLoadedRegions, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::FocusLoadedRegions), FCanExecuteAction::CreateLambda([this]() { return IsInteractive() && GetWorldPartition() && GetWorldPartition()->HasLoadedUserCreatedRegions(); }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this]() { return GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor(); }))
653 Вызывает CommandList->MapAction(Commands.FocusWorld, FExecuteAction::CreateSP(this, &SWorldPartitionEditorGrid2D::FocusWorld), FCanExecuteAction::CreateLambda([this]() { return IsInteractive(); }))
```

<a id="sym-1150263"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 558 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570602()
```

Лямбда AST · строки 558–560

```
557 Захват лямбды — [this]
559 Возвращает !!SelectBoxGridSnapped.IsValid
```

<a id="sym-1150264"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570702

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 563 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570702(bool bLoad)
```

Лямбда AST · строки 563–576

```
562 Захват лямбды — [this]
564 Перебор — for (const TWeakInterfacePtr<IWorldPartitionActorLoaderInterface>& SelectedLoaderAdapter : SelectedLoaderInterfaces)
566   Если (IWorldPartitionActorLoaderInterface* LoaderInterface = SelectedLoaderAdapter.Get())
568     Если (bLoad != LoaderInterface->GetLoaderAdapter()->IsLoaded())
570       Возвращает true
575 Возвращает false
```

<a id="sym-1150265"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570802

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 579 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570802()
```

Лямбда AST · строки 579–591

```
578 Захват лямбды — [this]
580 Перебор — for (const TWeakInterfacePtr<IWorldPartitionActorLoaderInterface>& SelectedLoaderAdapter : SelectedLoaderInterfaces)
582   Если (IWorldPartitionActorLoaderInterface* LoaderInterface = SelectedLoaderAdapter.Get())
584     Если (LoaderInterface->GetLoaderAdapter()->GetBoundingBox().IsSet())
586       Возвращает true
590 Возвращает false
```

<a id="sym-1150266"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570902

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 594 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570902()
```

Лямбда AST · строки 594–603

```
593 Захват лямбды — [this]
595 Перебор — for (const TWeakInterfacePtr<IWorldPartitionActorLoaderInterface>& SelectedLoaderAdapter : SelectedLoaderInterfaces)
597   Если (UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = Cast<UWorldPartitionEditorLoaderAdapter>(SelectedLoaderAdapter.Get()))
599     Возвращает true
601 Операция — ;
602 Возвращает false
```

<a id="sym-1150267"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570a02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 605 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570a02()
```

Лямбда AST · строки 605–605

```
605 Захват лямбды — [this, CanLoadUnloadSelectedRegions]
605 Возвращает CanLoadUnloadSelectedRegions(true)
```

<a id="sym-1150268"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570b02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 606 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570b02()
```

Лямбда AST · строки 606–606

```
606 Захват лямбды — [this, CanLoadUnloadSelectedRegions]
606 Возвращает CanLoadUnloadSelectedRegions(false)
```

<a id="sym-1150269"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570c02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 609 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570c02()
```

Лямбда AST · строки 609–611

```
608 Захват лямбды — [this]
610 Возвращает GetWorldPartition()->IsStreamingEnabled()
```

<a id="sym-1150270"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570d02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 614 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570d02()
```

Лямбда AST · строки 614–621

```
613 Захват лямбды — [this]
615 Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(GetWorld()))
617   Возвращает IsInteractive() && (GEditor->GetSelectedActors()->Num() || WorldPartitionSubsystem->SelectedActorHandles.Num())
620 Возвращает false
```

<a id="sym-1150271"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570e02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 638 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570e02()
```

Комментарий исходника

```
Options
```

<a id="sym-1150272"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570f02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 638 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c570f02()
```

Комментарий исходника

```
Options
```

<a id="sym-1150273"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571002

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 638 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571002()
```

Комментарий исходника

```
Options
```

<a id="sym-1150274"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 639 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571102()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150274)

<a id="sym-1150275"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 639 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150275)

<a id="sym-1150276"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 639 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150276)

<a id="sym-1150277"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 642 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571402()
```

Комментарий исходника

```
Show toggles
```

<a id="sym-1150278"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 642 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571502()
```

Комментарий исходника

```
Show toggles
```

<a id="sym-1150279"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 643 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571602()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150279)

<a id="sym-1150280"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571702

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 643 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571702()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150280)

<a id="sym-1150281"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571802

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 644 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571802()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150281)

<a id="sym-1150282"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571902

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 644 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571902()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150282)

<a id="sym-1150283"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571a02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 645 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571a02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150283)

<a id="sym-1150284"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571b02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 645 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571b02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150284)

<a id="sym-1150285"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571c02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 646 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571c02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150285)

<a id="sym-1150286"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571d02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 646 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571d02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150286)

<a id="sym-1150287"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571e02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 646 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571e02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150287)

<a id="sym-1150288"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571f02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 647 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c571f02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150288)

<a id="sym-1150289"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572002

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 647 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572002()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150289)

<a id="sym-1150290"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 648 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572102()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150290)

<a id="sym-1150291"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 648 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150291)

<a id="sym-1150292"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572302

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 652 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150292)

<a id="sym-1150293"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572402

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 652 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572402()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1150293)

<a id="sym-1150294"></a>

## SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572502

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 653 · function

```
SWorldPartitionEditorGrid2D::BindCommands::__anonc7a51c572502()
```

Лямбда AST · строки 653–653

```
653 Захват лямбды — [this]
653 Возвращает IsInteractive()
```

<a id="sym-1150295"></a>

## SWorldPartitionEditorGrid2D::SaveMiniMapUnloadedOpacityUserSetting

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 656 · function

```
void SWorldPartitionEditorGrid2D::SaveMiniMapUnloadedOpacityUserSetting()
```

AST · строки 656–659

```
658 Вызывает GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->SetMinimapUnloadedOpacity(MiniMapUnloadedOpacity)
```

<a id="sym-1150296"></a>

## SWorldPartitionEditorGrid2D::IsMiniMapUnloadedOpacityEnabled

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 661 · function

```
bool SWorldPartitionEditorGrid2D::IsMiniMapUnloadedOpacityEnabled() const
```

AST · строки 661–685

```
663 Если (!bShowMiniMap)
665   Возвращает false
668 Если (!GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor())
670   Возвращает false
673 Если (!GetWorldPartition()->IsStreamingEnabled())
675   Возвращает false
678 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(WorldMiniMapBrush.GetResourceObject());
679 Если (Texture2D == nullptr)
681   Возвращает false
684 Возвращает true
```

<a id="sym-1150297"></a>

## SWorldPartitionEditorGrid2D::UpdateWorldMiniMapDetails

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 687 · function

```
void SWorldPartitionEditorGrid2D::UpdateWorldMiniMapDetails()
```

AST · строки 687–699

```
689 Если (AWorldPartitionMiniMap* WorldMiniMap = FWorldPartitionMiniMapHelper::GetWorldPartitionMiniMap(GetWorld()))
691   Записывает в WorldMiniMapBounds значение FBox2D(FVector2D(WorldMiniMap->MiniMapWorldBounds.Min), FVector2D(WorldMiniMap->MiniMapWorldBounds.Max))
692   Если (UTexture2D* MiniMapTexture = WorldMiniMap->MiniMapTexture)
694     Вызывает WorldMiniMapBrush.SetUVRegion(WorldMiniMap->UVOffset)
695     Вызывает WorldMiniMapBrush.SetImageSize(MiniMapTexture->GetImportedSize())
696     Вызывает WorldMiniMapBrush.SetResourceObject(MiniMapTexture)
```

<a id="sym-1150298"></a>

## SWorldPartitionEditorGrid2D::CreateRegionFromSelection

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 701 · function

```
void SWorldPartitionEditorGrid2D::CreateRegionFromSelection()
```

AST · строки 701–713

```
703 Объявляет — const FBox RegionBox(FVector(SelectBoxGridSnapped.Min.X, SelectBoxGridSnapped.Min.Y, -HALF_WORLD_MAX), FVector(SelectBoxGridSnapped.Max.X, SelectBoxGridSnapped.Max.Y, HALF_WORLD_MAX));
704 Объявляет — UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = GetWorldPartition()->CreateEditorLoaderAdapter<FLoaderAdapterShape>(GetWorld(), RegionBox, TEXT("Loaded Region"));
705 Вызывает EditorLoaderAdapter->GetLoaderAdapter()->SetUserCreated(true)
706 Вызывает EditorLoaderAdapter->GetLoaderAdapter()->Load()
708 Вызывает ClearSelection()
709 Вызывает SelectedLoaderInterfaces.Add(EditorLoaderAdapter)
711 Вызывает GEditor->RedrawLevelEditingViewports()
712 Вызывает Refresh()
```

<a id="sym-1150299"></a>

## SWorldPartitionEditorGrid2D::BuildHLODsForSelection

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 715 · function

```
void SWorldPartitionEditorGrid2D::BuildHLODsForSelection()
```

AST · строки 715–723

```
717 Объявляет — TArray<FBox> FilterVolumes = { FBox(FVector(SelectBoxGridSnapped.Min.X, SelectBoxGridSnapped.Min.Y, -HALF_WORLD_MAX), FVector(SelectBoxGridSnapped.Max.X, SelectBoxGridSnapped.Max.Y, HALF_WORLD_MAX)) };
719 Вызывает UWorldPartitionHLODsBuilder::BuildWithFilters(GetWorld(), { MakeShared<FHLODCreationVolumeFilter>(MoveTemp(FilterVolumes)) })
721 Вызывает ClearSelection()
722 Вызывает Refresh()
```

<a id="sym-1150300"></a>

## SWorldPartitionEditorGrid2D::BuildHLODsForSelectedRegions

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 725 · function

```
void SWorldPartitionEditorGrid2D::BuildHLODsForSelectedRegions()
```

AST · строки 725–744

```
727 Объявляет — TArray<FBox> FilterVolumes;
728 Перебор — for (const TWeakInterfacePtr<IWorldPartitionActorLoaderInterface>& SelectedLoaderAdapter : SelectedLoaderInterfaces)
730   Если (IWorldPartitionActorLoaderInterface* LoaderInterface = SelectedLoaderAdapter.Get())
732     Объявляет — TOptional<FBox> BoundingBox = LoaderInterface->GetLoaderAdapter()->GetBoundingBox();
733     Если (BoundingBox.IsSet())
735       Вызывает FilterVolumes.Add(BoundingBox.GetValue())
740 Вызывает UWorldPartitionHLODsBuilder::BuildWithFilters(GetWorld(), { MakeShared<FHLODCreationVolumeFilter>(MoveTemp(FilterVolumes)) })
742 Вызывает ClearSelection()
743 Вызывает Refresh()
```

<a id="sym-1150301"></a>

## SWorldPartitionEditorGrid2D::LoadSelectedRegions

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 746 · function

```
void SWorldPartitionEditorGrid2D::LoadSelectedRegions()
```

AST · строки 746–761

```
748 Перебор — for (const TWeakInterfacePtr<IWorldPartitionActorLoaderInterface>& SelectedLoaderAdapter : SelectedLoaderInterfaces)
750   Если (IWorldPartitionActorLoaderInterface* LoaderInterface = SelectedLoaderAdapter.Get())
752     Вызывает LoaderInterface->GetLoaderAdapter()->Load()
756 Вызывает SelectBox.Init()
757 Вызывает SelectBoxGridSnapped.Init()
759 Вызывает GEditor->RedrawLevelEditingViewports()
760 Вызывает Refresh()
```

<a id="sym-1150302"></a>

## SWorldPartitionEditorGrid2D::UnloadSelectedRegions

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 763 · function

```
void SWorldPartitionEditorGrid2D::UnloadSelectedRegions()
```

AST · строки 763–785

```
765 Объявляет — FLoaderInterfaceSet CopySelectedLoaderInterfaces(SelectedLoaderInterfaces);
766 Перебор — for (const TWeakInterfacePtr<IWorldPartitionActorLoaderInterface>& SelectedLoaderAdapter : CopySelectedLoaderInterfaces)
768   Если (IWorldPartitionActorLoaderInterface* LoaderInterface = SelectedLoaderAdapter.Get())
770     Вызывает LoaderInterface->GetLoaderAdapter()->Unload()
772     Если (UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = Cast<UWorldPartitionEditorLoaderAdapter>(LoaderInterface))
774       Вызывает SelectedLoaderInterfaces.Remove(EditorLoaderAdapter)
775       Вызывает GetWorldPartition()->ReleaseEditorLoaderAdapter(EditorLoaderAdapter)
778 Операция — ;
780 Вызывает SelectBox.Init()
781 Вызывает SelectBoxGridSnapped.Init()
783 Вызывает GEditor->RedrawLevelEditingViewports()
784 Вызывает Refresh()
```

<a id="sym-1150303"></a>

## SWorldPartitionEditorGrid2D::ConvertSelectedRegionsToActors

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 787 · function

```
void SWorldPartitionEditorGrid2D::ConvertSelectedRegionsToActors()
```

AST · строки 787–829

```
789 Объявляет — FLoaderInterfaceSet TmpSelectedLoaderInterfaces = MoveTemp(SelectedLoaderInterfaces);
790 Вызывает ClearSelection()
792 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConvertSelectedRegionsToActors", "Convert Selected Region(s) to Actor(s)"));
793 Объявляет — const FBox WorldBounds = GetWorldPartition()->GetRuntimeWorldBounds();
794 Перебор — for (const TWeakInterfacePtr<IWorldPartitionActorLoaderInterface>& SelectedLoaderAdapter : TmpSelectedLoaderInterfaces)
796   Если (UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = Cast<UWorldPartitionEditorLoaderAdapter>(SelectedLoaderAdapter.Get()))
798     Объявляет — IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = EditorLoaderAdapter->GetLoaderAdapter();
800     Объявляет — const FBox LoaderVolumeBox(*LoaderAdapter->GetBoundingBox());
801     Объявляет — const FBox ActorVolumeBox(FVector(LoaderVolumeBox.Min.X, LoaderVolumeBox.Min.Y, WorldBounds.Min.Z), FVector(LoaderVolumeBox.Max.X, LoaderVolumeBox.Max.Y, WorldBounds.Max.Z));
803     Объявляет — ALocationVolume* LocationVolume = GetWorld()->SpawnActor<ALocationVolume>(ActorVolumeBox.GetCenter(), FRotator::ZeroRotator);
804     Вызывает LocationVolume->Modify(true)
805     Вызывает FActorLabelUtilities::SetActorLabelUnique(LocationVolume, LocationVolume->GetActorLabel())
807     Объявляет — UCubeBuilder* Builder = NewObject<UCubeBuilder>();
808     Вызывает Builder->Modify()
809     Объявляет — FVector Extent = ActorVolumeBox.GetExtent();
810     Записывает в Builder->X значение Extent.X * 2
811     Записывает в Builder->Y значение Extent.Y * 2
812     Записывает в Builder->Z значение FMath::Max(Extent.Z * 2, 200.0f)
814     Вызывает UActorFactory::CreateBrushForVolumeActor(LocationVolume, Builder)
816     Вызывает LocationVolume->GetLoaderAdapter()->Load()
817     Вызывает LoaderAdapter->Unload()
819     Вызывает GetWorldPartition()->ReleaseEditorLoaderAdapter(EditorLoaderAdapter)
821   Иначе
823     Вызывает SelectedLoaderInterfaces.Add(SelectedLoaderAdapter)
827 Вызывает GEditor->RedrawLevelEditingViewports()
828 Вызывает Refresh()
```

<a id="sym-1150304"></a>

## SWorldPartitionEditorGrid2D::MoveCameraHere

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 831 · function

```
void SWorldPartitionEditorGrid2D::MoveCameraHere()
```

AST · строки 831–847

```
833 Объявляет — FVector WorldLocation = FVector(MouseCursorPosWorld, 0);
835 Объявляет — FHitResult HitResult;
836 Объявляет — const bool bHitResultValid = HitTestZFromLocation(GetWorld(), MouseCursorPosWorld, HitResult);
838 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
840   Записывает в WorldLocation.Z значение bHitResultValid ? HitResult.ImpactPoint.Z + 1000.0f : LevelVC->GetViewLocation().Z
842   Вызывает LevelVC->SetViewLocation(WorldLocation)
843   Вызывает LevelVC->Invalidate()
845   Вызывает FEditorDelegates::OnEditorCameraMoved.Broadcast(WorldLocation, LevelVC->GetViewRotation(), LevelVC->ViewportType, LevelVC->ViewIndex)
```

<a id="sym-1150305"></a>

## SWorldPartitionEditorGrid2D::PlayFromHere

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 849 · function

```
void SWorldPartitionEditorGrid2D::PlayFromHere()
```

AST · строки 849–867

```
851 Объявляет — FVector StartLocation = FVector(MouseCursorPosWorld, 0);
852 Объявляет — FRotator StartRotation;
854 Объявляет — FHitResult HitResult;
855 Объявляет — const bool bHitResultValid = HitTestZFromLocation(GetWorld(), MouseCursorPosWorld, HitResult);
857 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
858 Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveViewport();
860 Если (ActiveLevelViewport.IsValid() && ActiveLevelViewport->GetAssetViewportClient().IsPerspective())
862   Записывает в StartLocation.Z значение bHitResultValid ? HitResult.ImpactPoint.Z : ActiveLevelViewport->GetAssetViewportClient().GetViewLocation().Z
863   Записывает в StartRotation значение ActiveLevelViewport->GetAssetViewportClient().GetViewRotation()
865   Вызывает FPlayWorldCommandCallbacks::StartPlayFromHere(StartLocation, StartRotation, ActiveLevelViewport)
```

<a id="sym-1150306"></a>

## SWorldPartitionEditorGrid2D::LoadFromHere

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 869 · function

```
void SWorldPartitionEditorGrid2D::LoadFromHere()
```

AST · строки 869–895

```
871 Объявляет — const double SelectionSnap = GetSelectionSnap();
872 Объявляет — const FVector LoadLocation = FVector(MouseCursorPosWorld, 0);
873 Объявляет — const FVector LoadExtent(SelectionSnap, SelectionSnap, HALF_WORLD_MAX);
874 Объявляет — FBox LoadCellsBox(LoadLocation - LoadExtent, LoadLocation + LoadExtent);
877 Записывает в LoadCellsBox.Min.X значение FMath::GridSnap(LoadCellsBox.Min.X - SelectionSnap / 2, SelectionSnap)
878 Записывает в LoadCellsBox.Min.Y значение FMath::GridSnap(LoadCellsBox.Min.Y - SelectionSnap / 2, SelectionSnap)
879 Записывает в LoadCellsBox.Max.X значение FMath::GridSnap(LoadCellsBox.Max.X + SelectionSnap / 2, SelectionSnap)
880 Записывает в LoadCellsBox.Max.Y значение FMath::GridSnap(LoadCellsBox.Max.Y + SelectionSnap / 2, SelectionSnap)
883 Если (WorldMiniMapBounds.bIsValid && WorldMiniMapBounds.IsInside(FVector2D(MouseCursorPosWorld)))
885   Записывает в LoadCellsBox.Min.X значение FMath::Max(LoadCellsBox.Min.X, WorldMiniMapBounds.Min.X)
886   Записывает в LoadCellsBox.Min.Y значение FMath::Max(LoadCellsBox.Min.Y, WorldMiniMapBounds.Min.Y)
887   Записывает в LoadCellsBox.Max.X значение FMath::Min(LoadCellsBox.Max.X, WorldMiniMapBounds.Max.X)
888   Записывает в LoadCellsBox.Max.Y значение FMath::Min(LoadCellsBox.Max.Y, WorldMiniMapBounds.Max.Y)
892 Объявляет — UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = GetWorldPartition()->CreateEditorLoaderAdapter<FLoaderAdapterShape>(GetWorld(), LoadCellsBox, TEXT("Loaded Region"));
893 Вызывает EditorLoaderAdapter->GetLoaderAdapter()->SetUserCreated(true)
894 Вызывает EditorLoaderAdapter->GetLoaderAdapter()->Load()
```

<a id="sym-1150307"></a>

## SWorldPartitionEditorGrid2D::BugItHere

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 897 · function

```
void SWorldPartitionEditorGrid2D::BugItHere()
```

AST · строки 897–913

```
899 Объявляет — FVector WorldLocation = FVector(MouseCursorPosWorld, 0);
901 Объявляет — FHitResult HitResult;
902 Объявляет — const bool bHitResultValid = HitTestZFromLocation(GetWorld(), MouseCursorPosWorld, HitResult);
904 Если (bHitResultValid && GCurrentLevelEditingViewportClient)
906   Объявляет — const FRotator ViewRotation = GCurrentLevelEditingViewportClient->GetViewRotation();
907   Объявляет — const FString GoString = FString::Printf(TEXT("BugItGo %f %f %f %f %f %f"), MouseCursorPosWorld.X, MouseCursorPosWorld.Y, HitResult.Location.Z + 1000.0f, ViewRotation.Pitch, ViewRotation.Yaw, ViewRotation.Roll);
909   Вызывает UE_LOGF(LogWorldPartition, Log, "%ls", *GoString)
911   Вызывает FPlatformApplicationMisc::ClipboardCopy(*GoString)
```

<a id="sym-1150308"></a>

## SWorldPartitionEditorGrid2D::IsFollowPlayerInPIE

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 915 · function

```
bool SWorldPartitionEditorGrid2D::IsFollowPlayerInPIE() const
```

AST · строки 915–918

```
917 Возвращает bFollowPlayerInPIE && (UWorldPartition::IsSimulating() || GEditor->PlayWorld)
```

<a id="sym-1150309"></a>

## SWorldPartitionEditorGrid2D::IsInteractive

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 920 · function

```
bool SWorldPartitionEditorGrid2D::IsInteractive() const
```

AST · строки 920–923

```
922 Возвращает !IsFollowPlayerInPIE()
```

<a id="sym-1150310"></a>

## SWorldPartitionEditorGrid2D::GetSelectionSnap

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 925 · function

```
int64 SWorldPartitionEditorGrid2D::GetSelectionSnap() const
```

AST · строки 925–928

```
927 Возвращает 1
```

<a id="sym-1150311"></a>

## SWorldPartitionEditorGrid2D::OnMouseButtonDown

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 930 · function

```
FReply SWorldPartitionEditorGrid2D::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 930–968

```
932 Объявляет — const bool bIsLeftMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
933 Объявляет — const bool bIsRightMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
934 Объявляет — const bool bIsMiddleMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton;
935 Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
936 Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
937 Объявляет — const bool bIsMiddleMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
939 Записывает в TotalMouseDelta значение 0
941 Если (bIsLeftMouseButtonEffecting || bIsMiddleMouseButtonEffecting || bIsRightMouseButtonEffecting)
943   Объявляет — FReply ReplyState = FReply::Handled();
944   Вызывает ReplyState.CaptureMouse(SharedThis(this))
946   Если (bIsLeftMouseButtonEffecting)
948     Если (!MouseEvent.IsControlDown())
950       Вызывает ClearSelection()
953     Записывает в SelectionStart значение MouseCursorPosWorld
954     Записывает в SelectionEnd значение SelectionStart
955     Вызывает SelectBox.Init()
956     Вызывает SelectBoxGridSnapped.Init()
959   Если (bIsMiddleMouseButtonEffecting)
961     Записывает в MeasureStart значение MeasureEnd = MouseCursorPosWorld
964   Возвращает ReplyState
967 Возвращает FReply::Unhandled()
```

<a id="sym-1150312"></a>

## SWorldPartitionEditorGrid2D::GenerateContextualMenu

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 970 · function

```
TSharedRef<SWidget> SWorldPartitionEditorGrid2D::GenerateContextualMenu() const
```

AST · строки 970–1022

```
972 Объявляет — static const FName MenuName(TEXT("WorldPartition.ContextualMenu"));
974 Объявляет — const FEditorCommands& Commands = FEditorCommands::Get();
975 Объявляет — UToolMenu* ContextualMenu = UToolMenus::Get()->RegisterMenu(MenuName);
977 Если (GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor())
979   Объявляет — static const FName SectionSelectionName(TEXT("ContextMenu.Selection"));
980   Объявляет — FToolMenuSection& SectionSelection = ContextualMenu->AddSection(SectionSelectionName, LOCTEXT("WorldPartitionSelectionHeader", "Selection"));
981   Вызывает SectionSelection.AddMenuEntry(Commands.CreateRegionFromSelection)
983   Объявляет — static const FName SectionRegionsName(TEXT("ContextMenu.Regions"));
984   Объявляет — FToolMenuSection& SectionRegions = ContextualMenu->AddSection(SectionRegionsName, LOCTEXT("WorldPartitionRegionsHeader", "Region(s)"));
985   Вызывает SectionRegions.AddMenuEntry(Commands.LoadSelectedRegions)
986   Вызывает SectionRegions.AddMenuEntry(Commands.UnloadSelectedRegions)
987   Вызывает SectionRegions.AddSeparator(TEXT("RegionsSeparator"))
988   Вызывает SectionRegions.AddMenuEntry(Commands.ConvertSelectedRegionsToActors)
991 Если (GetWorldPartition() && GetWorldPartition()->IsStreamingEnabled())
993   Объявляет — static const FName SectionHLODName(TEXT("ContextMenu.HLOD"));
994   Объявляет — FToolMenuSection& SectionHLOD = ContextualMenu->AddSection(SectionHLODName, LOCTEXT("WorldPartitionHLODHeader", "HLOD"));
995   Вызывает SectionHLOD.AddMenuEntry(Commands.BuildHLODsForSelection)
996   Если (GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor())
998     Вызывает SectionHLOD.AddMenuEntry(Commands.BuildHLODsForSelectedRegions)
1002 Объявляет — static const FName SectionMiscName(TEXT("ContextMenu.Misc"));
1003 Объявляет — FToolMenuSection& SectionMisc = ContextualMenu->AddSection(SectionMiscName, LOCTEXT("WorldPartitionMiscHeader", "Misc"));
1004 Вызывает SectionMisc.AddMenuEntry(Commands.MoveCameraHere)
1006 Если (!GetDefault<UWorldPartitionEditorSettings>()->GetDisableBugIt())
1008   Вызывает SectionMisc.AddMenuEntry(Commands.BugItHere)
1011 Если (!GetDefault<UWorldPartitionEditorSettings>()->GetDisablePIE())
1013   Вызывает SectionMisc.AddMenuEntry(Commands.PlayFromHere)
1016 Если (GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor())
1018   Вызывает SectionMisc.AddMenuEntry(Commands.LoadFromHere)
1021 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(CommandList))
```

<a id="sym-1150313"></a>

## SWorldPartitionEditorGrid2D::OnMouseButtonUp

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1024 · function

```
FReply SWorldPartitionEditorGrid2D::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1024–1110

```
1026 Объявляет — const bool bIsLeftMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
1027 Объявляет — const bool bIsRightMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
1028 Объявляет — const bool bIsMiddleMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton;
1029 Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
1030 Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
1031 Объявляет — const bool bIsMiddleMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
1033 Записывает в TotalMouseDelta значение 0
1035 Если (bIsLeftMouseButtonEffecting || bIsMiddleMouseButtonEffecting || bIsRightMouseButtonEffecting)
1037   Объявляет — FReply ReplyState = FReply::Handled();
1039   Объявляет — const bool bHasMouseCapture = bIsDragSelecting || bIsPanning || bIsMeasuring;
1040   Записывает в MouseCursorPos значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1041   Записывает в MouseCursorPosWorld значение ScreenToWorld.TransformPoint(MouseCursorPos)
1043   Если (!bHasMouseCapture && bIsRightMouseButtonEffecting)
1045     Если (HoveredLoaderInterface.IsValid() && !SelectedLoaderInterfaces.Contains(HoveredLoaderInterface))
1047       Вызывает SelectedLoaderInterfaces.Reset()
1048       Вызывает SelectedLoaderInterfaces.Add(HoveredLoaderInterface)
1051     Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
1052     Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, GenerateContextualMenu(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
1055   Если (bIsLeftMouseButtonEffecting)
1057     Объявляет — FLoaderInterfaceSet LoaderAdaptersToSelect;
1058     Если (bIsDragSelecting)
1060       Вызывает ForEachIntersectingLoaderAdapters(GetWorldPartition(), SelectBoxGridSnapped, [&LoaderAdaptersToSelect](UObject* AdapterObject) { LoaderAdaptersToSelect.Add(AdapterObject); })
1065     Иначе
1065       Если (HoveredLoaderInterface.IsValid())
1067         Если (MouseEvent.IsControlDown() && SelectedLoaderInterfaces.Contains(HoveredLoaderInterface))
1069           Вызывает SelectedLoaderInterfaces.Remove(HoveredLoaderInterface)
1071         Иначе
1073           Вызывает LoaderAdaptersToSelect.Add(HoveredLoaderInterface)
1077     Если (MouseEvent.IsControlDown())
1079       Вызывает SelectedLoaderInterfaces.Append(LoaderAdaptersToSelect)
1081     Иначе
1083       Записывает в SelectedLoaderInterfaces значение MoveTemp(LoaderAdaptersToSelect)
1086     Записывает в SelectBox значение SelectBoxGridSnapped
1088     Записывает в bIsDragSelecting значение false
1091   Если (bIsRightMouseButtonEffecting)
1093     Записывает в bIsPanning значение false
1096   Если (bIsMiddleMouseButtonEffecting)
1098     Записывает в bIsMeasuring значение false
1101   Если (HasMouseCapture() && !bIsDragSelecting && !bIsPanning && !bIsMeasuring)
1103     Вызывает ReplyState.ReleaseMouseCapture()
1106   Возвращает ReplyState
1109 Возвращает FReply::Unhandled()
```

<a id="sym-1150314"></a>

## SWorldPartitionEditorGrid2D::OnMouseButtonUp::__anonc7a51c572602

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1061 · function

```
SWorldPartitionEditorGrid2D::OnMouseButtonUp::__anonc7a51c572602(UObject* AdapterObject)
```

Лямбда AST · строки 1061–1063

```
1060 Захват лямбды — [&LoaderAdaptersToSelect]
1062 Вызывает LoaderAdaptersToSelect.Add(AdapterObject)
```

<a id="sym-1150315"></a>

## SWorldPartitionEditorGrid2D::OnMouseButtonDoubleClick

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1112 · function

```
FReply SWorldPartitionEditorGrid2D::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1112–1134

```
1114 Если (IsInteractive())
1116   Если (InMouseEvent.IsShiftDown())
1118     Если (!GetDefault<UWorldPartitionEditorSettings>()->GetDisablePIE())
1120       Вызывает PlayFromHere()
1123   Иначе
1125     Вызывает MoveCameraHere()
1127     Если (InMouseEvent.IsControlDown() && GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor())
1129       Вызывает LoadFromHere()
1133 Возвращает FReply::Handled()
```

<a id="sym-1150316"></a>

## SWorldPartitionEditorGrid2D::OnMouseMove

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1136 · function

```
FReply SWorldPartitionEditorGrid2D::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1136–1198

```
1138 Объявляет — const FVector2D CursorDelta = MouseEvent.GetCursorDelta();
1140 Записывает в MouseCursorPos значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1141 Записывает в MouseCursorPosWorld значение ScreenToWorld.TransformPoint(MouseCursorPos)
1143 Если (HasMouseCapture())
1145   Обновляет TotalMouseDelta операцией += с CursorDelta.Size()
1147   Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
1148   Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
1149   Объявляет — const bool bIsMiddleMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
1150   Объявляет — const bool bIsDragTrigger = IsInteractive() && (TotalMouseDelta > FSlateApplication::Get().GetDragTriggerDistance());
1152   Если (bIsMiddleMouseButtonDown)
1154     Если (!bIsMeasuring && bIsDragTrigger)
1156       Записывает в bIsMeasuring значение true
1159     Если (bIsMeasuring)
1161       Записывает в MeasureEnd значение MouseCursorPosWorld
1165   Если (bIsLeftMouseButtonDown)
1167     Если (!bIsDragSelecting && bIsDragTrigger)
1169       Записывает в bIsDragSelecting значение true
1172     Если (bIsDragSelecting)
1174       Записывает в SelectionEnd значение MouseCursorPosWorld
1175       Вызывает UpdateSelectionBox(MouseEvent.IsShiftDown())
1176       Возвращает FReply::Handled()
1180   Если (bIsRightMouseButtonDown && !bIsDragSelecting)
1182     Если (!bIsPanning && bIsDragTrigger)
1184       Записывает в bIsPanning значение true
1185       Записывает в LastMouseCursorPosWorldDrag значение MouseCursorPosWorld
1188     Если (bIsPanning)
1190       Обновляет Trans операцией += с (MouseCursorPosWorld - LastMouseCursorPosWorldDrag)
1191       Вызывает UpdateTransform()
1192       Возвращает FReply::Handled()
1197 Возвращает FReply::Unhandled()
```

<a id="sym-1150317"></a>

## SWorldPartitionEditorGrid2D::OnMouseWheel

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1200 · function

```
FReply SWorldPartitionEditorGrid2D::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1200–1213

```
1202 Если (IsInteractive())
1204   Объявляет — FVector2D MousePosLocalSpace = MouseCursorPos - MyGeometry.GetLocalSize() * 0.5f;
1205   Объявляет — FVector2D P0 = MousePosLocalSpace / Scale;
1206   Объявляет — float Delta = 1.0f + FMath::Abs(MouseEvent.GetWheelDelta() / 8.0f);
1207   Записывает в Scale значение FMath::Clamp(Scale * (MouseEvent.GetWheelDelta() > 0 ? Delta : (1.0f / Delta)), 0.00000001f, 10.0f)
1208   Объявляет — FVector2D P1 = MousePosLocalSpace / Scale;
1209   Обновляет Trans операцией += с (P1 - P0)
1210   Вызывает UpdateTransform()
1212 Возвращает FReply::Handled()
```

<a id="sym-1150318"></a>

## SWorldPartitionEditorGrid2D::OnCursorQuery

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1215 · function

```
FCursorReply SWorldPartitionEditorGrid2D::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Cursor с аргументами bIsPanning ? EMouseCursor::GrabHandClosed : EMouseCursor::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1215–1218

```
1217 Возвращает FCursorReply::Cursor(bIsPanning ? EMouseCursor::GrabHandClosed : EMouseCursor::Default)
```

<a id="sym-1150319"></a>

## SWorldPartitionEditorGrid2D::PaintGrid

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1220 · function

```
int32 SWorldPartitionEditorGrid2D::PaintGrid(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 1220–1271

```
1223 Объявляет — TArray<FVector2D> LinePoints;
1224 Вызывает LinePoints.SetNum(2)
1226 Объявляет — const FVector2D ScreenWorldOrigin = WorldToScreen.TransformPoint(FVector2D(0, 0));
1229 Если (ScreenWorldOrigin.X > ScreenRect.Min.X && ScreenWorldOrigin.X < ScreenRect.Max.X)
1231   Записывает в LinePoints[0] значение FVector2D(ScreenWorldOrigin.X, ScreenRect.Min.Y)
1232   Записывает в LinePoints[1] значение FVector2D(ScreenWorldOrigin.X, ScreenRect.Max.Y)
1234   Объявляет — FLinearColor YAxisColor = AxisDisplayInfo::GetAxisColor(EAxisList::Y);
1235   Записывает в YAxisColor.A значение 0.4f
1237   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, YAxisColor, true, 2.0f )
1250 Если (ScreenWorldOrigin.Y > ScreenRect.Min.Y && ScreenWorldOrigin.Y < ScreenRect.Max.Y)
1252   Записывает в LinePoints[0] значение FVector2D(ScreenRect.Min.X, ScreenWorldOrigin.Y)
1253   Записывает в LinePoints[1] значение FVector2D(ScreenRect.Max.X, ScreenWorldOrigin.Y)
1255   Объявляет — FLinearColor XAxisColor = AxisDisplayInfo::GetAxisColor(EAxisList::X);
1256   Записывает в XAxisColor.A значение 0.4f
1258   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, XAxisColor, true, 2.0f )
1270 Возвращает LayerId + 1
```

<a id="sym-1150320"></a>

## SWorldPartitionEditorGrid2D::ShouldShowActorBounds

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1273 · function

```
bool SWorldPartitionEditorGrid2D::ShouldShowActorBounds(AActor * InActor) const
```

AST · строки 1273–1276

```
1275 Возвращает bShowActors && (bShowHLODActors || !InActor->IsA<AWorldPartitionHLOD>())
```

<a id="sym-1150321"></a>

## SWorldPartitionEditorGrid2D::ShouldShowActorBounds

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1278 · function

```
bool SWorldPartitionEditorGrid2D::ShouldShowActorBounds(FWorldPartitionActorDescInstance * ActorDescInstance) const
```

AST · строки 1278–1281

```
1280 Возвращает bShowActors && (bShowHLODActors || !ActorDescInstance->GetActorNativeClass()->IsChildOf<AWorldPartitionHLOD>())
```

<a id="sym-1150322"></a>

## SWorldPartitionEditorGrid2D::Tick

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1283 · function

```
void SWorldPartitionEditorGrid2D::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1283–1448

```
1285 Объявляет — FWeightedMovingAverageScope ProfileMeanValue(TickTime);
1287 Объявляет — const FBox2D ViewRect(FVector2D(ForceInitToZero), AllottedGeometry.GetLocalSize());
1288 Объявляет — const FBox2D WorldViewRect(ScreenToWorld.TransformPoint(ViewRect.Min), ScreenToWorld.TransformPoint(ViewRect.Max));
1289 Объявляет — const FBox ViewRectWorld(FVector(WorldViewRect.Min.X, WorldViewRect.Min.Y, -HALF_WORLD_MAX), FVector(WorldViewRect.Max.X, WorldViewRect.Max.Y, HALF_WORLD_MAX));
1291 Вызывает ShownActorGuids.Reset()
1292 Вызывает DirtyActorGuids.Reset()
1293 Вызывает SelectedActorGuids.Reset()
1294 Вызывает ShownLoaderInterfaces.Reset()
1296 Перебор — for (UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter : GetRegisteredEditorLoaderAdapters(GetWorldPartition()))
1298   Вызывает check(EditorLoaderAdapter)
1299   Объявляет — IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = EditorLoaderAdapter->GetLoaderAdapter();
1300   Вызывает check(LoaderAdapter)
1302   Если (LoaderAdapter->GetBoundingBox().IsSet() && LoaderAdapter->GetBoundingBox()->IntersectXY(ViewRectWorld))
1304     Вызывает ShownLoaderInterfaces.Add(EditorLoaderAdapter)
1308 Объявляет — UWorldPartitionEditorHash::FForEachIntersectingActorParams ForEachIntersectingActorParams = UWorldPartitionEditorHash::FForEachIntersectingActorParams() .SetMinimumBox(FBox(FVector::ZeroVector, FVector(GetSelectionSnap())));
1311 Если (ViewRectWorld != ViewRectWorldCache)
1313   Вызывает ShownActorGuidsCache.Reset()
1314   Вызывает ShownLoaderInterfacesCache.Reset()
1316   Вызывает GetWorldPartition()->EditorHash->ForEachIntersectingActor(ViewRectWorld, [&](FWorldPartitionActorDescInstance* ActorDescInstance) { if (ShouldShowActorBounds(ActorDescInstance)) { if (ActorDescInstance->IsListedInSceneOutliner() && (!GetWorldPartition()->IsStreamingEnabled() || ActorDescInstance->GetIsSpatiallyLoaded())) { ShownActorGuidsCache.Add(ActorDescInstance->GetGuid()); } } if (ActorDescInstance->GetActorNativeClass()->ImplementsInterface(UWorldPartitionActorLoaderInterface::StaticClass())) { if (AActor* Actor = ActorDescInstance->GetActor()) { if (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(Actor)->GetLoaderAdapter()) { ShownLoaderInterfacesCache.Add(Actor); } } } }, ForEachIntersectingActorParams)
1338   Записывает в ViewRectWorldCache значение ViewRectWorld
1341 Вызывает ShownActorGuids.Append(ShownActorGuidsCache)
1342 Вызывает ShownLoaderInterfaces.Append(ShownLoaderInterfacesCache)
1345 Если (ExternalDirtyActorsTracker.IsValid())
1347   Перебор — for (auto& [WeakActor, ActorGuid] : ExternalDirtyActorsTracker->GetDirtyActors())
1349     Если (WeakActor.IsValid())
1351       Вызывает DirtyActorGuids.Add(ActorGuid)
1355       Если (WeakActor->Implements<UWorldPartitionActorLoaderInterface>())
1357         Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(WeakActor.Get())->GetLoaderAdapter())
1359           Вызывает ShownLoaderInterfaces.Add(WeakActor.Get())
1363       Если (ShouldShowActorBounds(WeakActor.Get()))
1365         Вызывает ShownActorGuids.Add(ActorGuid)
1371 Объявляет — FLoaderInterfaceSet LastHoveredLoaderInterfaces = MoveTemp(HoveredLoaderInterfaces);
1372 Перебор — for (const FLoaderInterface& LoaderInterface : ShownLoaderInterfaces)
1374   Если (!LoaderInterface.IsValid())
1376     Переходит к следующей итерации — continue;
1379   Объявляет — const IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = LoaderInterface->GetLoaderAdapter();
1381   Если (LoaderAdapter->GetBoundingBox().IsSet())
1383     Если (IsBoundsHovered(MouseCursorPosWorld, *LoaderAdapter->GetBoundingBox()))
1385       Вызывает HoveredLoaderInterfaces.Add(LoaderInterface)
1390 Объявляет — FLoaderInterfaceSet EnteredHoveredLoaderInterfaces = HoveredLoaderInterfaces.Difference(LastHoveredLoaderInterfaces);
1391 Объявляет — FLoaderInterfaceSet ExitedHoveredLoaderInterfaces = LastHoveredLoaderInterfaces.Difference(HoveredLoaderInterfaces);
1393 Если (EnteredHoveredLoaderInterfaces.Num())
1395   Если (HoveredLoaderInterface.IsValid())
1397     Вызывает HoveredLoaderInterfacesStack.Push(HoveredLoaderInterface)
1400   Записывает в HoveredLoaderInterface значение *FLoaderInterfaceSet::TIterator(EnteredHoveredLoaderInterfaces)
1402 Иначе
1402   Если (ExitedHoveredLoaderInterfaces.Num())
1404     Если (ExitedHoveredLoaderInterfaces.Contains(HoveredLoaderInterface))
1406       Вызывает HoveredLoaderInterfaces.Remove(HoveredLoaderInterface)
1407       Записывает в HoveredLoaderInterface значение nullptr
1410       Цикл с условием — while (!HoveredLoaderInterfacesStack.IsEmpty())
1412         Если (FLoaderInterface StackedHoveredLoaderInterface = HoveredLoaderInterfacesStack.Pop(); StackedHoveredLoaderInterface.IsValid())
1414           Объявляет — IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = StackedHoveredLoaderInterface->GetLoaderAdapter();
1415           Если (LoaderAdapter && IsBoundsHovered(MouseCursorPosWorld, *StackedHoveredLoaderInterface->GetLoaderAdapter()->GetBoundingBox()))
1417             Записывает в HoveredLoaderInterface значение StackedHoveredLoaderInterface
1418             Выходит из ближайшего цикла или switch — break;
1424       Если (!HoveredLoaderInterface.IsValid() && HoveredLoaderInterfaces.Num())
1426         Записывает в HoveredLoaderInterface значение *FLoaderInterfaceSet::TIterator(HoveredLoaderInterfaces)
1432 Цикл — for (FSelectionIterator It = GEditor->GetSelectedActorIterator(); It; ++It)
1434   Если (AActor* Actor = Cast<AActor>(*It))
1436     Вызывает ShownActorGuids.Add(Actor->GetActorGuid())
1437     Вызывает SelectedActorGuids.Add(Actor->GetActorGuid())
1442 Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(GetWorld());
1443 Перебор — for (const FWorldPartitionHandle& SelectedActorHandle : WorldPartitionSubsystem->SelectedActorHandles)
1445   Вызывает ShownActorGuids.Add(SelectedActorHandle->GetGuid())
1446   Вызывает SelectedActorGuids.Add(SelectedActorHandle->GetGuid())
```

<a id="sym-1150323"></a>

## SWorldPartitionEditorGrid2D::Tick::__anonc7a51c572702

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1317 · function

```
SWorldPartitionEditorGrid2D::Tick::__anonc7a51c572702(FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 1317–1336

```
1316 Захват лямбды — [&]
1318 Если (ShouldShowActorBounds(ActorDescInstance))
1320   Если (ActorDescInstance->IsListedInSceneOutliner() && (!GetWorldPartition()->IsStreamingEnabled() || ActorDescInstance->GetIsSpatiallyLoaded()))
1322     Вызывает ShownActorGuidsCache.Add(ActorDescInstance->GetGuid())
1326 Если (ActorDescInstance->GetActorNativeClass()->ImplementsInterface(UWorldPartitionActorLoaderInterface::StaticClass()))
1328   Если (AActor* Actor = ActorDescInstance->GetActor())
1330     Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(Actor)->GetLoaderAdapter())
1332       Вызывает ShownLoaderInterfacesCache.Add(Actor)
```

<a id="sym-1150324"></a>

## SWorldPartitionEditorGrid2D::PaintActors

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1450 · function

```
uint32 SWorldPartitionEditorGrid2D::PaintActors(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,uint32 LayerId) const
```

AST · строки 1450–1790

```
1452 Объявляет — const UWorldPartition* ThisWorldPartition = GetWorldPartition();
1453 Объявляет — const FBox2D ViewRect(FVector2D(ForceInitToZero), AllottedGeometry.GetLocalSize());
1454 Объявляет — const FBox2D WorldViewRect(ScreenToWorld.TransformPoint(ViewRect.Min), ScreenToWorld.TransformPoint(ViewRect.Max));
1455 Объявляет — const FBox ViewRectWorld(FVector(WorldViewRect.Min.X, WorldViewRect.Min.Y, -HALF_WORLD_MAX), FVector(WorldViewRect.Max.X, WorldViewRect.Max.Y, HALF_WORLD_MAX));
1456 Объявляет — const UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(GetWorld());
1458 Объявляет — const IWorldPartitionActorLoaderInterface::ILoaderAdapter* LocalHoveredLoaderAdapter = nullptr;
1459 Если (IWorldPartitionActorLoaderInterface* HoveredLoaderAdapterInterface = Cast<IWorldPartitionActorLoaderInterface>(HoveredLoaderInterface.Get()))
1461   Записывает в LocalHoveredLoaderAdapter значение HoveredLoaderInterface->GetLoaderAdapter()
1464 Операция — struct FActorBoundsDesc { FActorBoundsDesc(const FWorldPartitionActorDescInstance* InActorDescInstance, const AActor* InActor) { if (InActor) { Guid = InActor->GetActorGuid(); Label = *InActor->GetActorLabel(false); FBox RuntimeActorBounds; InActor->GetStreamingBounds(RuntimeActorBounds, ActorBounds); DescBounds = InActorDescInstance ? InActorDescInstance->GetEditorBounds() : ActorBounds; bIsSpatiallyLoaded = InActor->GetIsSpatiallyLoaded(); } else if (InActorDescInstance) { Guid = InActorDescInstance->GetGuid(); Label = InActorDescInstance->GetActorLabel(); ActorBounds = DescBounds = InActorDescInstance->GetEditorBounds(); bIsSpatiallyLoaded = InActorDescInstance->GetIsSpatiallyLoaded(); } } FGuid Guid; FName Label; FBox DescBounds; FBox ActorBounds; bool bIsSpatiallyLoaded; }
1493 Объявляет — TArray<FActorBoundsDesc> ActorBoundsDescs;
1494 Вызывает ActorBoundsDescs.Reserve(ShownActorGuids.Num())
1496 Перебор — for (const FGuid& ActorGuid : ShownActorGuids)
1498   Если (const FWorldPartitionActorDescInstance* ActorDescInstance = ThisWorldPartition->GetActorDescInstance(ActorGuid))
1500     Вызывает ActorBoundsDescs.Emplace(ActorDescInstance, DirtyActorGuids.Contains(ActorGuid) ? ActorDescInstance->GetActor(false) : nullptr)
1504 Если (ExternalDirtyActorsTracker.IsValid())
1506   Перебор — for (auto& [WeakActor, ActorGuid] : ExternalDirtyActorsTracker->GetDirtyActors())
1508     Если (WeakActor.IsValid() && (ShouldShowActorBounds(WeakActor.Get()) || SelectedActorGuids.Contains(ActorGuid)) && !ThisWorldPartition->GetActorDescInstance(ActorGuid))
1510       Вызывает ActorBoundsDescs.Emplace(nullptr, WeakActor.Get())
1515 Объявляет — auto DrawActorLabel = [this, &OutDrawElements, &LayerId, &AllottedGeometry](const FString& Label, const FVector2D& Pos, const FPaintGeometry& Geometry, const FLinearColor& Color, const FSlateFontInfo& Font, bool bShowBackground) { const FVector2D LabelTextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(Label, Font); if (LabelTextSize.X > 0) { const FVector2D BackgroundGrowSize(2.0f); const FVector2D LabelTextPos = Pos - LabelTextSize * 0.5f; if (bShowBackground) { const FSlateColorBrush BackgroundBrush(USlateThemeManager::Get().GetColor(EStyleColor::Black)); const FLinearColor LabelBackgroundColor = USlateThemeManager::Get().GetColor(EStyleColor::Black).CopyWithNewOpacity(Color.A * 0.1f); FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(LabelTextSize + BackgroundGrowSize, FSlateLayoutTransform(LabelTextPos - BackgroundGrowSize)), &BackgroundBrush, ESlateDrawEffect::None, LabelBackgroundColor ); } LayerId = DrawTextLabel( OutDrawElements, ++LayerId, AllottedGeometry, Label, Pos, Color, Font ); } };
1551 Если (bShowLoadingRegions && ShownLoaderInterfaces.Num())
1553   Объявляет — TArray<FVector2D> LinePoints;
1554   Вызывает LinePoints.SetNum(5)
1556   Перебор — for (const FLoaderInterface& LoaderInterface : ShownLoaderInterfaces)
1558     Если (!LoaderInterface.IsValid())
1560       Переходит к следующей итерации — continue;
1563     Объявляет — const IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = LoaderInterface->GetLoaderAdapter();
1565     Если (LoaderAdapter->GetBoundingBox().IsSet())
1567       Объявляет — const FBox AdapterBounds = *LoaderAdapter->GetBoundingBox();
1569       Объявляет — FVector Origin, Extent;
1570       Вызывает AdapterBounds.GetCenterAndExtents(Origin, Extent)
1572       Объявляет — const FVector2D TopLeftW = FVector2D(Origin - Extent);
1573       Объявляет — const FVector2D BottomRightW = FVector2D(Origin + Extent);
1574       Объявляет — const FVector2D TopRightW = FVector2D(BottomRightW.X, TopLeftW.Y);
1575       Объявляет — const FVector2D BottomLeftW = FVector2D(TopLeftW.X, BottomRightW.Y);
1577       Объявляет — const FVector2D TopLeft = WorldToScreen.TransformPoint(TopLeftW);
1578       Объявляет — const FVector2D BottomRight = WorldToScreen.TransformPoint(BottomRightW);
1579       Объявляет — const FVector2D TopRight = WorldToScreen.TransformPoint(TopRightW);
1580       Объявляет — const FVector2D BottomLeft = WorldToScreen.TransformPoint(BottomLeftW);
1582       Объявляет — const FBox2D ActorViewBox(TopLeft, BottomRight);
1584       Объявляет — const float FullScreenColorGradient = FMath::Min(ViewRect.GetArea() / ActorViewBox.GetArea(), 1.0f);
1586       Если (FullScreenColorGradient > 0.0f)
1588         Объявляет — const float MinimumAreaCull = 32.0f;
1589         Объявляет — const float AreaFadeDistance = 128.0f;
1590         Если ((Extent.Size2D() < KINDA_SMALL_NUMBER) || (ActorViewBox.GetArea() > MinimumAreaCull))
1592           Объявляет — const FPaintGeometry ActorGeometry = AllottedGeometry.ToPaintGeometry(BottomRight - TopLeft, FSlateLayoutTransform(TopLeft));
1593           Объявляет — const float LoaderColorGradient = FMath::Min((ActorViewBox.GetArea() - MinimumAreaCull) / AreaFadeDistance, 1.0f);
1594           Объявляет — const FLinearColor LoaderColor = LoaderAdapter->GetColor().IsSet() ? *LoaderAdapter->GetColor() : USlateThemeManager::Get().GetColor(EStyleColor::White);
1595           Объявляет — const bool bIsLocalHovered = LocalHoveredLoaderAdapter == LoaderAdapter;
1599           Объявляет — const FSlateColorBrush LoadedBrush(USlateThemeManager::Get().GetColor(EStyleColor::White));
1600           Объявляет — const FSlateColorBrush UnloadedBrush(USlateThemeManager::Get().GetColor(EStyleColor::AccentGray));
1601           Объявляет — const FLinearColor LoadedColor(LoaderColor.R, LoaderColor.G, LoaderColor.B, 0.23f * LoaderColorGradient * FullScreenColorGradient);
1602           Объявляет — const FLinearColor UnloadedColor(LoaderColor.R * 0.15f, LoaderColor.G * 0.15f, LoaderColor.B * 0.15f, 0.25f * LoaderColorGradient * FullScreenColorGradient);
1605           Объявляет — F2DRectBooleanSubtract LoaderInterfaceHighlight(ActorViewBox);
1607           Если (!bIsLocalHovered)
1609             Если (WorldMiniMapBounds.bIsValid)
1611               Объявляет — const FBox2D MinimapBounds( WorldToScreen.TransformPoint(WorldMiniMapBounds.Min), WorldToScreen.TransformPoint(WorldMiniMapBounds.Max) );
1616               Вызывает LoaderInterfaceHighlight.SubRect(MinimapBounds)
1620           Перебор — for (const FBox2D& Rect : LoaderInterfaceHighlight.GetRects())
1622             Объявляет — const FPaintGeometry RectAreaGeometry = AllottedGeometry.ToPaintGeometry( Rect.Max - Rect.Min, FSlateLayoutTransform(Rect.Min) );
1627             Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, RectAreaGeometry, LoaderAdapter->IsLoaded() ? &LoadedBrush : &UnloadedBrush, ESlateDrawEffect::None, LoaderAdapter->IsLoaded() ? LoadedColor : UnloadedColor )
1640           Объявляет — const bool bIsSelected = SelectedLoaderInterfaces.Contains(LoaderInterface);
1641           Объявляет — const bool bIsInsideSelection = (SelectBoxGridSnapped.GetVolume() > 0) && SelectBoxGridSnapped.Intersect(AdapterBounds);
1643           Объявляет — float OutlineThickness = 2.0f;
1644           Объявляет — FLinearColor OutlineColor = USlateThemeManager::Get().GetColor(EStyleColor::AccentGray);
1646           Если (bIsSelected)
1648             Записывает в OutlineThickness значение 4.0f
1649             Записывает в OutlineColor значение USlateThemeManager::Get().GetColor(EStyleColor::Primary)
1651           Иначе
1651             Если (bIsInsideSelection)
1653               Записывает в OutlineThickness значение 4.0f
1654               Записывает в OutlineColor значение USlateThemeManager::Get().GetColor(EStyleColor::Primary) * 0.5f
1656             Иначе
1656               Если (bIsLocalHovered)
1658                 Записывает в OutlineThickness значение 4.0f
1659                 Записывает в OutlineColor значение USlateThemeManager::Get().GetColor(EStyleColor::White)
1662           Записывает в LinePoints[0] значение TopLeft
1663           Записывает в LinePoints[1] значение TopRight
1664           Записывает в LinePoints[2] значение BottomRight
1665           Записывает в LinePoints[3] значение BottomLeft
1666           Записывает в LinePoints[4] значение TopLeft
1668           Вызывает FSlateDrawElement::MakeLines ( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, OutlineColor, true, OutlineThickness )
1683           Объявляет — const FString ActorLabel = *LoaderAdapter->GetLabel();
1684           Объявляет — const FLinearColor LabelColor = USlateThemeManager::Get().GetColor(EStyleColor::White).CopyWithNewOpacity(LoaderColorGradient * FullScreenColorGradient);
1685           Вызывает DrawActorLabel(ActorLabel, ActorViewBox.GetCenter(), ActorGeometry, LabelColor, SmallLayoutFont, false)
1693 Если (ActorBoundsDescs.Num())
1695   Объявляет — TArray<FVector2D> LinePoints;
1696   Вызывает LinePoints.SetNum(5)
1698   Объявляет — bool bIsBoundsEdgeHoveredFound = false;
1699   Перебор — for (const FActorBoundsDesc& ActorBoundsDesc : ActorBoundsDescs)
1701     Объявляет — auto ShowActorBox = [this, &AllottedGeometry, &OutDrawElements, &LayerId, &bIsBoundsEdgeHoveredFound, &DrawActorLabel](const FBox& ActorBounds, bool bIsSelected, bool bIsSpatiallyLoaded, const FName ActorLabel) { FVector Origin, Extent; ActorBounds.GetCenterAndExtents(Origin, Extent); FVector2D TopLeftW = FVector2D(Origin - Extent); FVector2D BottomRightW = FVector2D(Origin + Extent); FVector2D TopRightW = FVector2D(BottomRightW.X, TopLeftW.Y); FVector2D BottomLeftW = FVector2D(TopLeftW.X, BottomRightW.Y); FVector2D TopLeft = WorldToScreen.TransformPoint(TopLeftW); FVector2D BottomRight = WorldToScreen.TransformPoint(BottomRightW); FVector2D TopRight = WorldToScreen.TransformPoint(TopRightW); FVector2D BottomLeft = WorldToScreen.TransformPoint(BottomLeftW); FBox2D ActorViewBox(TopLeft, BottomRight); const float MinimumAreaCull = 32.0f; const float AreaFadeDistance = 128.0f; if ((Extent.Size2D() < KINDA_SMALL_NUMBER) || (ActorViewBox.GetArea() > MinimumAreaCull)) { const FPaintGeometry ActorGeometry = AllottedGeometry.ToPaintGeometry(BottomRight - TopLeft, FSlateLayoutTransform(TopLeft)); const FPaintGeometry ActorGeometryShadow = AllottedGeometry.ToPaintGeometry(BottomRight - TopLeft + FVector2D::One() * 2.0, FSlateLayoutTransform(TopLeft - FVector2D::One())); const bool bIsBoundsEdgeHovered = !bIsBoundsEdgeHoveredFound && IsBoundsEdgeHovered(MouseCursorPos, ActorViewBox, 10.0f); const float ActorColorGradient = FMath::Cube(FMath::Clamp((ActorViewBox.GetArea() - MinimumAreaCull) / AreaFadeDistance, 0.0f, 1.0f)); const float ActorBrightness = bIsSpatiallyLoaded ? 1.0f : 0.3f; // Only draw the first edge bounds hovered bIsBoundsEdgeHoveredFound |= bIsBoundsEdgeHovered; FLinearColor ActorColor(ActorBrightness, ActorBrightness, ActorBrightness, bIsBoundsEdgeHovered ? 1.0f : ActorColorGradient); if (bIsSelected || bIsBoundsEdgeHovered) { if (!ActorLabel.IsNone()) { const FLinearColor LabelColor = USlateThemeManager::Get().GetColor(EStyleColor::AccentOrange).CopyWithNewOpacity(ActorColorGradient); DrawActorLabel(ActorLabel.ToString(), !bIsSelected ? MouseCursorPos : ActorViewBox.GetCenter(), ActorGeometry, LabelColor, SmallLayoutFont, true); } ActorColor = USlateThemeManager::Get().GetColor(EStyleColor::AccentOrange).CopyWithNewOpacity(ActorColor.A); } else if ((SelectBoxGridSnapped.GetVolume() > 0) && SelectBoxGridSnapped.Intersect(ActorBounds)) { ActorColor = USlateThemeManager::Get().GetColor(EStyleColor::White).CopyWithNewOpacity(ActorColor.A); } FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, ActorGeometryShadow, FAppStyle::GetBrush(TEXT("Border")), ESlateDrawEffect::None, USlateThemeManager::Get().GetColor(EStyleColor::Black).CopyWithNewOpacity(ActorColor.A) ); FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, ActorGeometry, FAppStyle::GetBrush(TEXT("Border")), ESlateDrawEffect::None, ActorColor ); } };
1768     Если (ActorBoundsDesc.Guid.IsValid())
1770       Объявляет — const FBox ActorBounds = ActorBoundsDesc.ActorBounds;
1771       Объявляет — const bool bIsSelected = SelectedActorGuids.Contains(ActorBoundsDesc.Guid);
1772       Объявляет — const bool bIsSpatiallyLoaded = ActorBoundsDesc.bIsSpatiallyLoaded;
1773       Объявляет — const FName ActorLabel = ActorBoundsDesc.Label;
1775       Если (bIsSelected)
1777         Объявляет — const FBox ActorDescBounds = ActorBoundsDesc.DescBounds;
1778         Если (!ActorDescBounds.Equals(ActorBounds, 1.0f))
1780           Вызывает ShowActorBox(ActorDescBounds, false, bIsSpatiallyLoaded, ActorLabel)
1784       Вызывает ShowActorBox(ActorBounds, bIsSelected, bIsSpatiallyLoaded, ActorLabel)
1786   Операция — ;
1789 Возвращает LayerId + 1
```

<a id="sym-1150325"></a>

## SWorldPartitionEditorGrid2D::PaintActors::FActorBoundsDesc::FActorBoundsDesc

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1466 · function

```
SWorldPartitionEditorGrid2D::PaintActors::FActorBoundsDesc::FActorBoundsDesc(const FWorldPartitionActorDescInstance * InActorDescInstance,const AActor * InActor)
```

AST · строки 1466–1484

```
1468 Если (InActor)
1470   Записывает в Guid значение InActor->GetActorGuid()
1471   Записывает в Label значение *InActor->GetActorLabel(false)
1472   Объявляет — FBox RuntimeActorBounds;
1473   Вызывает InActor->GetStreamingBounds(RuntimeActorBounds, ActorBounds)
1474   Записывает в DescBounds значение InActorDescInstance ? InActorDescInstance->GetEditorBounds() : ActorBounds
1475   Записывает в bIsSpatiallyLoaded значение InActor->GetIsSpatiallyLoaded()
1477 Иначе
1477   Если (InActorDescInstance)
1479     Записывает в Guid значение InActorDescInstance->GetGuid()
1480     Записывает в Label значение InActorDescInstance->GetActorLabel()
1481     Записывает в ActorBounds значение DescBounds = InActorDescInstance->GetEditorBounds()
1482     Записывает в bIsSpatiallyLoaded значение InActorDescInstance->GetIsSpatiallyLoaded()
```

<a id="sym-1150326"></a>

## SWorldPartitionEditorGrid2D::PaintActors::__anonc7a51c572802

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1516 · function

```
SWorldPartitionEditorGrid2D::PaintActors::__anonc7a51c572802(const FString& Label, const FVector2D& Pos, const FPaintGeometry& Geometry, const FLinearColor& Color, const FSlateFontInfo& Font, bool bShowBackground)
```

Лямбда AST · строки 1516–1549

```
1515 Захват лямбды — [this, &OutDrawElements, &LayerId, &AllottedGeometry]
1517 Объявляет — const FVector2D LabelTextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(Label, Font);
1519 Если (LabelTextSize.X > 0)
1521   Объявляет — const FVector2D BackgroundGrowSize(2.0f);
1522   Объявляет — const FVector2D LabelTextPos = Pos - LabelTextSize * 0.5f;
1524   Если (bShowBackground)
1526     Объявляет — const FSlateColorBrush BackgroundBrush(USlateThemeManager::Get().GetColor(EStyleColor::Black));
1527     Объявляет — const FLinearColor LabelBackgroundColor = USlateThemeManager::Get().GetColor(EStyleColor::Black).CopyWithNewOpacity(Color.A * 0.1f);
1529     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(LabelTextSize + BackgroundGrowSize, FSlateLayoutTransform(LabelTextPos - BackgroundGrowSize)), &BackgroundBrush, ESlateDrawEffect::None, LabelBackgroundColor )
1539   Записывает в LayerId значение DrawTextLabel( OutDrawElements, ++LayerId, AllottedGeometry, Label, Pos, Color, Font )
```

<a id="sym-1150327"></a>

## SWorldPartitionEditorGrid2D::PaintActors::__anonc7a51c572902

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1702 · function

```
SWorldPartitionEditorGrid2D::PaintActors::__anonc7a51c572902(const FBox& ActorBounds, bool bIsSelected, bool bIsSpatiallyLoaded, const FName ActorLabel)
```

Лямбда AST · строки 1702–1766

```
1701 Захват лямбды — [this, &AllottedGeometry, &OutDrawElements, &LayerId, &bIsBoundsEdgeHoveredFound, &DrawActorLabel]
1703 Объявляет — FVector Origin, Extent;
1704 Вызывает ActorBounds.GetCenterAndExtents(Origin, Extent)
1706 Объявляет — FVector2D TopLeftW = FVector2D(Origin - Extent);
1707 Объявляет — FVector2D BottomRightW = FVector2D(Origin + Extent);
1708 Объявляет — FVector2D TopRightW = FVector2D(BottomRightW.X, TopLeftW.Y);
1709 Объявляет — FVector2D BottomLeftW = FVector2D(TopLeftW.X, BottomRightW.Y);
1711 Объявляет — FVector2D TopLeft = WorldToScreen.TransformPoint(TopLeftW);
1712 Объявляет — FVector2D BottomRight = WorldToScreen.TransformPoint(BottomRightW);
1713 Объявляет — FVector2D TopRight = WorldToScreen.TransformPoint(TopRightW);
1714 Объявляет — FVector2D BottomLeft = WorldToScreen.TransformPoint(BottomLeftW);
1716 Объявляет — FBox2D ActorViewBox(TopLeft, BottomRight);
1718 Объявляет — const float MinimumAreaCull = 32.0f;
1719 Объявляет — const float AreaFadeDistance = 128.0f;
1720 Если ((Extent.Size2D() < KINDA_SMALL_NUMBER) || (ActorViewBox.GetArea() > MinimumAreaCull))
1722   Объявляет — const FPaintGeometry ActorGeometry = AllottedGeometry.ToPaintGeometry(BottomRight - TopLeft, FSlateLayoutTransform(TopLeft));
1723   Объявляет — const FPaintGeometry ActorGeometryShadow = AllottedGeometry.ToPaintGeometry(BottomRight - TopLeft + FVector2D::One() * 2.0, FSlateLayoutTransform(TopLeft - FVector2D::One()));
1724   Объявляет — const bool bIsBoundsEdgeHovered = !bIsBoundsEdgeHoveredFound && IsBoundsEdgeHovered(MouseCursorPos, ActorViewBox, 10.0f);
1725   Объявляет — const float ActorColorGradient = FMath::Cube(FMath::Clamp((ActorViewBox.GetArea() - MinimumAreaCull) / AreaFadeDistance, 0.0f, 1.0f));
1726   Объявляет — const float ActorBrightness = bIsSpatiallyLoaded ? 1.0f : 0.3f;
1729   Обновляет bIsBoundsEdgeHoveredFound операцией |= с bIsBoundsEdgeHovered
1731   Объявляет — FLinearColor ActorColor(ActorBrightness, ActorBrightness, ActorBrightness, bIsBoundsEdgeHovered ? 1.0f : ActorColorGradient);
1733   Если (bIsSelected || bIsBoundsEdgeHovered)
1735     Если (!ActorLabel.IsNone())
1737       Объявляет — const FLinearColor LabelColor = USlateThemeManager::Get().GetColor(EStyleColor::AccentOrange).CopyWithNewOpacity(ActorColorGradient);
1738       Вызывает DrawActorLabel(ActorLabel.ToString(), !bIsSelected ? MouseCursorPos : ActorViewBox.GetCenter(), ActorGeometry, LabelColor, SmallLayoutFont, true)
1741     Записывает в ActorColor значение USlateThemeManager::Get().GetColor(EStyleColor::AccentOrange).CopyWithNewOpacity(ActorColor.A)
1743   Иначе
1743     Если ((SelectBoxGridSnapped.GetVolume() > 0) && SelectBoxGridSnapped.Intersect(ActorBounds))
1745       Записывает в ActorColor значение USlateThemeManager::Get().GetColor(EStyleColor::White).CopyWithNewOpacity(ActorColor.A)
1748   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, ActorGeometryShadow, FAppStyle::GetBrush(TEXT("Border")), ESlateDrawEffect::None, USlateThemeManager::Get().GetColor(EStyleColor::Black).CopyWithNewOpacity(ActorColor.A) )
1757   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, ActorGeometry, FAppStyle::GetBrush(TEXT("Border")), ESlateDrawEffect::None, ActorColor )
```

<a id="sym-1150328"></a>

## SWorldPartitionEditorGrid2D::PaintTextInfo

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1792 · function

```
uint32 SWorldPartitionEditorGrid2D::PaintTextInfo(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,uint32 LayerId) const
```

AST · строки 1792–1872

```
1794 Объявляет — const float ScaleRulerLength = 100.f;
1795 Объявляет — TArray<FVector2D> LinePoints;
1796 Вызывает LinePoints.Add(FVector2D::ZeroVector)
1797 Вызывает LinePoints.Add(FVector2D::ZeroVector + FVector2D(ScaleRulerLength, 0.f))
1799 Объявляет — int InX = AllottedGeometry.GetLocalSize().X - ScaleRulerLength;
1800 Объявляет — int InY = AllottedGeometry.GetLocalSize().Y - 8;
1802 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry(FVector2D(InX, InY)), LinePoints, ESlateDrawEffect::None, USlateThemeManager::Get().GetColor(EStyleColor::White))
1810 Объявляет — const float UnitsInRuler = ScaleRulerLength/Scale + 0.05f;
1811 Объявляет — const int32 UnitsInMeter = 100;
1812 Объявляет — const int32 UnitsInKilometer = UnitsInMeter*1000;
1814 Объявляет — FString RulerText = (UnitsInRuler >= UnitsInKilometer) ? FString::Printf(TEXT("%.2f km"), UnitsInRuler / UnitsInKilometer) : FString::Printf(TEXT("%.2f m"), UnitsInRuler / UnitsInMeter);
1815 Если (TextRulerWidget.IsValid())
1817   Вызывает TextRulerWidget->SetText(FText::FromString(RulerText))
1821 Объявляет — const FBox WorldBounds = GetWorldPartition()->GetRuntimeWorldBounds();
1822 Объявляет — const FVector WorldBoundsExtentInKM = (WorldBounds.GetExtent() * 2.0f) / 100000.0f;
1823 Если (TextWorldBoundsInKMWidget.IsValid())
1825   Вызывает TextWorldBoundsInKMWidget->SetText(FText::FromString(FString::Printf(TEXT("%.2fx%.2fx%.2f km"), WorldBoundsExtentInKM.X, WorldBoundsExtentInKM.Y, WorldBoundsExtentInKM.Z)))
1829 Если (GShowEditorProfilingStats)
1831   Записывает в RulerText значение FString::Printf(TEXT("TickTime=%s"), *FPlatformTime::PrettyTime(TickTime))
1832   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry(FVector2D(10, 107)), RulerText, FAppStyle::GetFontStyle("NormalFont"), ESlateDrawEffect::None, USlateThemeManager::Get().GetColor(EStyleColor::AccentGray))
1841   Объявляет — const FVector2D TextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(RulerText, FAppStyle::GetFontStyle("NormalFont"));
1843   Записывает в RulerText значение FString::Printf(TEXT("PaintTime=%s"), *FPlatformTime::PrettyTime(PaintTime))
1844   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry(FVector2D(10, 107 + TextSize.Y + 2)), RulerText, FAppStyle::GetFontStyle("NormalFont"), ESlateDrawEffect::None, USlateThemeManager::Get().GetColor(EStyleColor::AccentGray))
1854 Если (bShowMouseCoords)
1856   Объявляет — const FString MouseCursorPosWorldText = FString::Printf(TEXT("(%.2f, %.2f)"), MouseCursorPosWorld.X, MouseCursorPosWorld.Y);
1857   Объявляет — const FVector2D MouseCursorPosWorldTextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(MouseCursorPosWorldText, FAppStyle::GetFontStyle("NormalFont"));
1858   Объявляет — const FVector2D CurrentCursorSize = FSlateApplication::Get().GetCursorSize();
1859   Объявляет — const float OneThirdCursorY = (CurrentCursorSize.Y * 0.5) - (MouseCursorPosWorldTextSize.Y * 0.3);
1861   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToOffsetPaintGeometry(FVector2D(MouseCursorPos.X + (CurrentCursorSize.X * 0.5) + 6, MouseCursorPos.Y + OneThirdCursorY)), MouseCursorPosWorldText, FAppStyle::GetFontStyle("NormalFont"), ESlateDrawEffect::None, USlateThemeManager::Get().GetColor(EStyleColor::White))
1871 Возвращает LayerId + 1
```

<a id="sym-1150329"></a>

## SWorldPartitionEditorGrid2D::PaintViewer

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1874 · function

```
uint32 SWorldPartitionEditorGrid2D::PaintViewer(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,uint32 LayerId) const
```

AST · строки 1874–1932

```
1876 Объявляет — auto MakeRotatedBoxWithShadow = [this, &AllottedGeometry, &OutDrawElements, &LayerId](const FVector2D& Location, const FRotator& Rotation, const FSlateBrush* Image, const FLinearColor& Color, const FVector2D& ShadowSize) { const FVector2D LocalLocation = WorldToScreen.TransformPoint(Location); const FPaintGeometry PaintGeometryShadow = AllottedGeometry.ToPaintGeometry( Image->ImageSize + ShadowSize, FSlateLayoutTransform(LocalLocation - (Image->ImageSize + ShadowSize) * 0.5f) ); FSlateDrawElement::MakeRotatedBox( OutDrawElements, ++LayerId, PaintGeometryShadow, Image, ESlateDrawEffect::None, FMath::DegreesToRadians(Rotation.Yaw), (Image->ImageSize + ShadowSize) * 0.5f, FSlateDrawElement::RelativeToElement, USlateThemeManager::Get().GetColor(EStyleColor::Black) ); const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry( Image->ImageSize, FSlateLayoutTransform(LocalLocation - Image->ImageSize * 0.5f) ); FSlateDrawElement::MakeRotatedBox( OutDrawElements, ++LayerId, PaintGeometry, Image, ESlateDrawEffect::None, FMath::DegreesToRadians(Rotation.Yaw), Image->ImageSize * 0.5f, FSlateDrawElement::RelativeToElement, Color ); };
1914 Объявляет — const FVector2D ShadowSize(2, 2);
1915 Объявляет — const FSlateBrush* CameraImage = FAppStyle::GetBrush(TEXT("WorldPartition.SimulationViewPosition"));
1917 Объявляет — FVector ObserverPosition;
1918 Объявляет — FRotator ObserverRotation;
1919 Если (GetObserverView(ObserverPosition, ObserverRotation))
1921   Вызывает MakeRotatedBoxWithShadow(FVector2D(ObserverPosition), ObserverRotation, CameraImage, USlateThemeManager::Get().GetColor(EStyleColor::White), ShadowSize)
1924 Объявляет — FVector PlayerPosition;
1925 Объявляет — FRotator PlayerRotation;
1926 Если (GetPlayerView(PlayerPosition, PlayerRotation))
1928   Вызывает MakeRotatedBoxWithShadow(FVector2D(PlayerPosition), PlayerRotation, CameraImage, USlateThemeManager::Get().GetColor(EStyleColor::AccentOrange), ShadowSize)
1931 Возвращает LayerId + 1
```

<a id="sym-1150330"></a>

## SWorldPartitionEditorGrid2D::PaintViewer::__anonc7a51c572a02

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1877 · function

```
SWorldPartitionEditorGrid2D::PaintViewer::__anonc7a51c572a02(const FVector2D& Location, const FRotator& Rotation, const FSlateBrush* Image, const FLinearColor& Color, const FVector2D& ShadowSize)
```

Лямбда AST · строки 1877–1912

```
1876 Захват лямбды — [this, &AllottedGeometry, &OutDrawElements, &LayerId]
1878 Объявляет — const FVector2D LocalLocation = WorldToScreen.TransformPoint(Location);
1879 Объявляет — const FPaintGeometry PaintGeometryShadow = AllottedGeometry.ToPaintGeometry( Image->ImageSize + ShadowSize, FSlateLayoutTransform(LocalLocation - (Image->ImageSize + ShadowSize) * 0.5f) );
1884 Вызывает FSlateDrawElement::MakeRotatedBox( OutDrawElements, ++LayerId, PaintGeometryShadow, Image, ESlateDrawEffect::None, FMath::DegreesToRadians(Rotation.Yaw), (Image->ImageSize + ShadowSize) * 0.5f, FSlateDrawElement::RelativeToElement, USlateThemeManager::Get().GetColor(EStyleColor::Black) )
1896 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry( Image->ImageSize, FSlateLayoutTransform(LocalLocation - Image->ImageSize * 0.5f) );
1901 Вызывает FSlateDrawElement::MakeRotatedBox( OutDrawElements, ++LayerId, PaintGeometry, Image, ESlateDrawEffect::None, FMath::DegreesToRadians(Rotation.Yaw), Image->ImageSize * 0.5f, FSlateDrawElement::RelativeToElement, Color )
```

<a id="sym-1150331"></a>

## SWorldPartitionEditorGrid2D::PaintSelection

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 1934 · function

```
uint32 SWorldPartitionEditorGrid2D::PaintSelection(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,uint32 LayerId) const
```

AST · строки 1934–2025

```
1936 Если (SelectBoxGridSnapped.IsValid)
1938   Объявляет — TArray<FVector2D> LinePoints;
1939   Вызывает LinePoints.SetNum(5)
1941   Объявляет — FLinearColor OutlineColor(USlateThemeManager::Get().GetColor(EStyleColor::White));
1942   Объявляет — float OutlineThickness = 1.0f;
1946   Объявляет — FVector2D TopLeftW = FVector2D(SelectBoxGridSnapped.Min);
1947   Объявляет — FVector2D BottomRightW = FVector2D(SelectBoxGridSnapped.Max);
1948   Объявляет — FVector2D TopRightW = FVector2D(BottomRightW.X, TopLeftW.Y);
1949   Объявляет — FVector2D BottomLeftW = FVector2D(TopLeftW.X, BottomRightW.Y);
1951   Объявляет — FVector2D TopLeft = WorldToScreen.TransformPoint(TopLeftW);
1952   Объявляет — FVector2D BottomRight = WorldToScreen.TransformPoint(BottomRightW);
1953   Объявляет — FVector2D TopRight = WorldToScreen.TransformPoint(TopRightW);
1954   Объявляет — FVector2D BottomLeft = WorldToScreen.TransformPoint(BottomLeftW);
1956   Записывает в LinePoints[0] значение TopLeft
1957   Записывает в LinePoints[1] значение TopRight
1958   Записывает в LinePoints[2] значение BottomRight
1959   Записывает в LinePoints[3] значение BottomLeft
1960   Записывает в LinePoints[4] значение TopLeft
1963   Объявляет — FSlateColorBrush CellBrush(USlateThemeManager::Get().GetColor(EStyleColor::White));
1964   Объявляет — FLinearColor CellColor = USlateThemeManager::Get().GetColor(EStyleColor::White).CopyWithNewOpacity(0.1f);
1966   Объявляет — FPaintGeometry CellGeometry = AllottedGeometry.ToPaintGeometry( BottomRight - TopLeft, FSlateLayoutTransform(TopLeft) );
1971   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, CellGeometry, &CellBrush, ESlateDrawEffect::None, CellColor )
1981   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, OutlineColor, true, OutlineThickness )
1995   Объявляет — FVector2D TopLeftW = FVector2D(SelectBox.Min);
1996   Объявляет — FVector2D BottomRightW = FVector2D(SelectBox.Max);
1997   Объявляет — FVector2D TopRightW = FVector2D(BottomRightW.X, TopLeftW.Y);
1998   Объявляет — FVector2D BottomLeftW = FVector2D(TopLeftW.X, BottomRightW.Y);
2000   Объявляет — FVector2D TopLeft = WorldToScreen.TransformPoint(TopLeftW);
2001   Объявляет — FVector2D BottomRight = WorldToScreen.TransformPoint(BottomRightW);
2002   Объявляет — FVector2D TopRight = WorldToScreen.TransformPoint(TopRightW);
2003   Объявляет — FVector2D BottomLeft = WorldToScreen.TransformPoint(BottomLeftW);
2005   Записывает в LinePoints[0] значение TopLeft
2006   Записывает в LinePoints[1] значение TopRight
2007   Записывает в LinePoints[2] значение BottomRight
2008   Записывает в LinePoints[3] значение BottomLeft
2009   Записывает в LinePoints[4] значение TopLeft
2011   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, OutlineColor, true, OutlineThickness )
2024 Возвращает LayerId + 1
```

<a id="sym-1150332"></a>

## SWorldPartitionEditorGrid2D::OnPaint

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2027 · function

```
int32 SWorldPartitionEditorGrid2D::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 2027–2053

```
2029 Объявляет — FWeightedMovingAverageScope ProfileMeanValue(PaintTime);
2031 Если (GetWorldPartition())
2033   Объявляет — const bool bResetView = !ScreenRect.bIsValid;
2035   Записывает в ScreenRect значение FBox2D(FVector2D(0, 0), AllottedGeometry.GetLocalSize())
2037   Если (bResetView)
2039     Вызывает const_cast<SWorldPartitionEditorGrid2D*>(this)->FocusWorld()
2042   Вызывает UpdateTransform()
2044   Записывает в LayerId значение PaintGrid(AllottedGeometry, MyCullingRect, OutDrawElements, ++LayerId)
2045   Записывает в LayerId значение PaintActors(AllottedGeometry, MyCullingRect, OutDrawElements, ++LayerId)
2046   Записывает в LayerId значение PaintTextInfo(AllottedGeometry, MyCullingRect, OutDrawElements, ++LayerId)
2047   Записывает в LayerId значение PaintViewer(AllottedGeometry, MyCullingRect, OutDrawElements, ++LayerId)
2048   Записывает в LayerId значение PaintSelection(AllottedGeometry, MyCullingRect, OutDrawElements, ++LayerId)
2049   Записывает в LayerId значение PaintMeasureTool(AllottedGeometry, MyCullingRect, OutDrawElements, ++LayerId)
2052 Возвращает SWorldPartitionEditorGrid::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1150333"></a>

## SWorldPartitionEditorGrid2D::PaintMinimap

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2055 · function

```
int32 SWorldPartitionEditorGrid2D::PaintMinimap(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 2055–2157

```
2058 Если (UTexture2D* Texture2D = Cast<UTexture2D>(WorldMiniMapBrush.GetResourceObject()))
2060   Объявляет — const FBox2D MinimapBounds( WorldToScreen.TransformPoint(WorldMiniMapBounds.Min), WorldToScreen.TransformPoint(WorldMiniMapBounds.Max) );
2065   Объявляет — const FPaintGeometry WorldImageGeometry = AllottedGeometry.ToPaintGeometry( MinimapBounds.GetSize(), FSlateLayoutTransform(MinimapBounds.Min) );
2070   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, WorldImageGeometry, &WorldMiniMapBrush, ESlateDrawEffect::None, USlateThemeManager::Get().GetColor(EStyleColor::White) )
2079   Если (GetWorldPartition()->IsStreamingEnabled())
2081     Объявляет — F2DRectBooleanSubtract ShadowAreas(MinimapBounds);
2082     Перебор — for (const FLoaderInterface& LoaderInterface : ShownLoaderInterfaces)
2084       Если (LoaderInterface.IsValid())
2086         Объявляет — const IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = LoaderInterface->GetLoaderAdapter();
2088         Если (LoaderAdapter->IsLoaded() && LoaderAdapter->GetBoundingBox().IsSet())
2090           Объявляет — const FBox AdapterBounds = *LoaderAdapter->GetBoundingBox();
2092           Объявляет — FVector Origin, Extent;
2093           Вызывает AdapterBounds.GetCenterAndExtents(Origin, Extent)
2095           Объявляет — const FVector2D TopLeftW = FVector2D(Origin - Extent);
2096           Объявляет — const FVector2D BottomRightW = FVector2D(Origin + Extent);
2097           Объявляет — const FVector2D TopRightW = FVector2D(BottomRightW.X, TopLeftW.Y);
2098           Объявляет — const FVector2D BottomLeftW = FVector2D(TopLeftW.X, BottomRightW.Y);
2100           Объявляет — const FVector2D TopLeft = WorldToScreen.TransformPoint(TopLeftW);
2101           Объявляет — const FVector2D BottomRight = WorldToScreen.TransformPoint(BottomRightW);
2102           Объявляет — const FVector2D TopRight = WorldToScreen.TransformPoint(TopRightW);
2103           Объявляет — const FVector2D BottomLeft = WorldToScreen.TransformPoint(BottomLeftW);
2105           Объявляет — const FBox2D ActorViewBox(TopLeft, BottomRight);
2107           Вызывает ShadowAreas.SubRect(ActorViewBox)
2112     Перебор — for (const FBox2D& ShadowArea : ShadowAreas.GetRects())
2114       Объявляет — const FPaintGeometry ShadowAreaGeometry = AllottedGeometry.ToPaintGeometry( ShadowArea.Max - ShadowArea.Min, FSlateLayoutTransform(ShadowArea.Min) );
2119       Объявляет — const FSlateColorBrush ShadowdBrush(USlateThemeManager::Get().GetColor(EStyleColor::AccentGray));
2120       Объявляет — const FLinearColor ShadowColor = USlateThemeManager::Get().GetColor(EStyleColor::Black).CopyWithNewOpacity(MiniMapUnloadedOpacity);
2122       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, ShadowAreaGeometry, &ShadowdBrush, ESlateDrawEffect::None, ShadowColor )
2135   Объявляет — const TArray<FVector2D> LinePoints( { MinimapBounds.Min, FVector2D(MinimapBounds.Max.X, MinimapBounds.Min.Y), MinimapBounds.Max, FVector2D(MinimapBounds.Min.X, MinimapBounds.Max.Y), MinimapBounds.Min });
2144   Вызывает FSlateDrawElement::MakeLines ( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, USlateThemeManager::Get().GetColor(EStyleColor::Black) )
2156 Возвращает LayerId
```

<a id="sym-1150334"></a>

## SWorldPartitionEditorGrid2D::PaintMeasureTool

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2159 · function

```
int32 SWorldPartitionEditorGrid2D::PaintMeasureTool(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 2159–2195

```
2162 Если (bIsMeasuring)
2164   Объявляет — TArray<FVector2D> LinePoints;
2165   Вызывает LinePoints.SetNum(2)
2167   Объявляет — const FVector2D MeasureStartScreen = WorldToScreen.TransformPoint(MeasureStart);
2168   Объявляет — const FVector2D MeasureEndScreen = WorldToScreen.TransformPoint(MeasureEnd);
2169   Записывает в LinePoints[0] значение MeasureStartScreen
2170   Записывает в LinePoints[1] значение MeasureEndScreen
2172   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, USlateThemeManager::Get().GetColor(EStyleColor::AccentOrange), true, 2.0f )
2183   Вызывает DrawTextLabel( OutDrawElements, LayerId, AllottedGeometry, FString::Printf(TEXT("%d"), (int32)FVector2D::Distance(MeasureStart, MeasureEnd)), (MeasureStartScreen + MeasureEndScreen) * 0.5f, USlateThemeManager::Get().GetColor(EStyleColor::White), SmallLayoutFont )
2194 Возвращает LayerId
```

<a id="sym-1150335"></a>

## SWorldPartitionEditorGrid2D::DrawTextLabel

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2197 · function

```
int32 SWorldPartitionEditorGrid2D::DrawTextLabel(FSlateWindowElementList & OutDrawElements,int32 LayerId,const FGeometry & AllottedGeometry,const FString & Label,const FVector2D & Pos,const FLinearColor & Color,const FSlateFontInfo & Font) const
```

AST · строки 2197–2229

```
2199 Объявляет — const FVector2D LabelTextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(Label, Font);
2201 Если (LabelTextSize.X > 0)
2203   Объявляет — const FVector2D LabelTextPos = Pos - LabelTextSize * 0.5f;
2204   Объявляет — const FLinearColor LabelForegroundColor = USlateThemeManager::Get().GetColor(EStyleColor::White).CopyWithNewOpacity(Color.A);
2205   Объявляет — const FLinearColor LabelShadowColor = USlateThemeManager::Get().GetColor(EStyleColor::Black).CopyWithNewOpacity(Color.A);
2207   Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(1, 1), FSlateLayoutTransform(LabelTextPos + FVector2D(2, 2))), Label, Font, ESlateDrawEffect::None, LabelShadowColor )
2217   Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(1,1), FSlateLayoutTransform(LabelTextPos)), Label, Font, ESlateDrawEffect::None, LabelForegroundColor )
2228 Возвращает LayerId
```

<a id="sym-1150336"></a>

## SWorldPartitionEditorGrid2D::FocusSelection

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2231 · function

```
void SWorldPartitionEditorGrid2D::FocusSelection()
```

AST · строки 2231–2256

```
2233 Объявляет — FBox SelectionBox(ForceInit);
2235 Цикл — for (FSelectionIterator It(*GEditor->GetSelectedActors()); It; ++It)
2237   Если (AActor* Actor = Cast<AActor>(*It))
2239     Объявляет — FBox RuntimeBounds;
2240     Объявляет — FBox EditorBounds;
2241     Вызывает Actor->GetStreamingBounds(RuntimeBounds, EditorBounds)
2242     Обновляет SelectionBox операцией += с EditorBounds
2246 Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(GetWorld());
2247 Перебор — for (const FWorldPartitionHandle& SelectedActorHandle : WorldPartitionSubsystem->SelectedActorHandles)
2249   Обновляет SelectionBox операцией += с SelectedActorHandle->GetEditorBounds()
2252 Если (SelectionBox.IsValid)
2254   Вызывает FocusBox(SelectionBox)
```

<a id="sym-1150337"></a>

## SWorldPartitionEditorGrid2D::FocusLoadedRegions

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2258 · function

```
void SWorldPartitionEditorGrid2D::FocusLoadedRegions()
```

AST · строки 2258–2292

```
2260 Объявляет — FBox SelectionBox(ForceInit);
2262 Перебор — for (UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter : GetRegisteredEditorLoaderAdapters(GetWorldPartition()))
2264   Вызывает check(EditorLoaderAdapter)
2265   Объявляет — IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = EditorLoaderAdapter->GetLoaderAdapter();
2266   Вызывает check(LoaderAdapter)
2268   Если (LoaderAdapter->GetBoundingBox().IsSet() && LoaderAdapter->IsLoaded())
2270     Обновляет SelectionBox операцией += с *LoaderAdapter->GetBoundingBox()
2274 Цикл — for (TActorIterator<AActor> ActorIt(GetWorld()); ActorIt; ++ActorIt)
2276   Если (AActor* Actor = *ActorIt)
2278     Если (Actor->Implements<UWorldPartitionActorLoaderInterface>())
2280       Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(Actor)->GetLoaderAdapter())
2282         Если (LoaderAdapter->GetBoundingBox().IsSet() && LoaderAdapter->IsLoaded())
2284           Обновляет SelectionBox операцией += с *LoaderAdapter->GetBoundingBox()
2291 Вызывает FocusBox(SelectionBox)
```

<a id="sym-1150338"></a>

## SWorldPartitionEditorGrid2D::FocusWorld

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2294 · function

```
void SWorldPartitionEditorGrid2D::FocusWorld()
```

AST · строки 2294–2313

```
2296 Объявляет — FBox SelectionBox(ForceInit);
2299 Цикл — for (TActorIterator<AWorldPartitionMiniMapVolume> It(GetWorld()); It; ++It)
2301   Если (AWorldPartitionMiniMapVolume* WorldPartitionMiniMapVolume = *It)
2303     Обновляет SelectionBox операцией += с WorldPartitionMiniMapVolume->GetBounds().GetBox()
2307 Если (!SelectionBox.IsValid)
2309   Записывает в SelectionBox значение GetWorldPartition()->GetRuntimeWorldBounds()
2312 Вызывает FocusBox(SelectionBox)
```

<a id="sym-1150339"></a>

## SWorldPartitionEditorGrid2D::FocusBox

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2315 · function

```
void SWorldPartitionEditorGrid2D::FocusBox(const FBox & Box) const
```

AST · строки 2315–2331

```
2317 Если (ScreenRect.bIsValid)
2319   Объявляет — const FBox2D Box2D(FVector2D(Box.Min), FVector2D(Box.Max));
2320   Записывает в Trans значение -FVector2D(Box2D.GetCenter())
2322   Если (Box2D.GetArea() > 0.0f)
2324     Объявляет — const FVector2D ScreenExtent = ScreenRect.GetExtent();
2325     Объявляет — const FVector2D SelectExtent = FVector2D(Box2D.GetExtent());
2326     Записывает в Scale значение (ScreenExtent / SelectExtent).GetMin() * 0.85f
2329   Вызывает UpdateTransform()
```

<a id="sym-1150340"></a>

## SWorldPartitionEditorGrid2D::UpdateTransform

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2333 · function

```
void SWorldPartitionEditorGrid2D::UpdateTransform() const
```

AST · строки 2333–2358

```
2335 Объявляет — FTransform2d T;
2336 Объявляет — FTransform2d V;
2338 Если (IsFollowPlayerInPIE())
2340   Объявляет — FVector FollowPosition;
2341   Объявляет — FRotator FollowRotation;
2343   Если (UWorldPartition::IsSimulating() ? GetObserverView(FollowPosition, FollowRotation) : GetPlayerView(FollowPosition, FollowRotation))
2345     Объявляет — const FVector2D PlayerExtent = FVector2D(10000);
2346     Записывает в T значение FTransform2d(1.0f, -FVector2D(FollowPosition))
2347     Записывает в V значение FTransform2d((ScreenRect.GetExtent() / PlayerExtent).GetMin(), FVector2D(ScreenRect.GetSize().X * 0.5f, ScreenRect.GetSize().Y * 0.5f))
2350 Иначе
2352   Записывает в T значение FTransform2d(1.0f, Trans)
2353   Записывает в V значение FTransform2d(Scale, FVector2D(ScreenRect.GetSize().X * 0.5f, ScreenRect.GetSize().Y * 0.5f))
2356 Записывает в WorldToScreen значение T.Concatenate(V)
2357 Записывает в ScreenToWorld значение WorldToScreen.Inverse()
```

<a id="sym-1150341"></a>

## SWorldPartitionEditorGrid2D::UpdateSelectionBox

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2360 · function

```
void SWorldPartitionEditorGrid2D::UpdateSelectionBox(bool bSnap)
```

AST · строки 2360–2382

```
2362 Если (GetWorldPartition()->IsStreamingEnabled())
2364   Объявляет — const FBox2D SelectBox2D(FVector2D::Min(SelectionStart, SelectionEnd), FVector2D::Max(SelectionStart, SelectionEnd));
2366   Если (SelectBox2D.GetArea() > 0.0f)
2368     Объявляет — const float MinX = SelectBox2D.Min.X;
2369     Объявляет — const float MinY = SelectBox2D.Min.Y;
2370     Объявляет — const float MaxX = SelectBox2D.Max.X;
2371     Объявляет — const float MaxY = SelectBox2D.Max.Y;
2372     Записывает в SelectBox значение FBox(FVector(MinX, MinY, -HALF_WORLD_MAX), FVector(MaxX, MaxY, HALF_WORLD_MAX))
2374     Объявляет — const int64 SelectionSnap = bSnap ? GetSelectionSnap() : 1;
2375     Объявляет — const float SnapMinX = FMath::GridSnap(MinX - SelectionSnap / 2, SelectionSnap);
2376     Объявляет — const float SnapMinY = FMath::GridSnap(MinY - SelectionSnap / 2, SelectionSnap);
2377     Объявляет — const float SnapMaxX = FMath::GridSnap(MaxX + SelectionSnap / 2, SelectionSnap);
2378     Объявляет — const float SnapMaxY = FMath::GridSnap(MaxY + SelectionSnap / 2, SelectionSnap);
2379     Записывает в SelectBoxGridSnapped значение FBox(FVector(SnapMinX, SnapMinY, -HALF_WORLD_MAX), FVector(SnapMaxX, SnapMaxY, HALF_WORLD_MAX))
```

<a id="sym-1150342"></a>

## SWorldPartitionEditorGrid2D::ClearSelection

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGrid2D.cpp, строка 2384 · function

```
void SWorldPartitionEditorGrid2D::ClearSelection()
```

AST · строки 2384–2389

```
2386 Вызывает SelectedLoaderInterfaces.Empty()
2387 Вызывает SelectBox.Init()
2388 Вызывает SelectBoxGridSnapped.Init()
```

<a id="sym-1150343"></a>

## ToBox2D

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGridSpatialHash.cpp, строка 12 · function

```
FBox2D ToBox2D(const FBox & Box)
```

AST · строки 12–15

```
14 Возвращает FBox2D(FVector2D(Box.Min), FVector2D(Box.Max))
```

<a id="sym-1150344"></a>

## SWorldPartitionEditorGridSpatialHash::Construct

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGridSpatialHash.cpp, строка 17 · function

```
void SWorldPartitionEditorGridSpatialHash::Construct(const FArguments & InArgs)
```

AST · строки 17–20

```
19 Вызывает SWorldPartitionEditorGrid2D::Construct(SWorldPartitionEditorGrid::FArguments().InWorld(InArgs._InWorld))
```

<a id="sym-1150345"></a>

## SWorldPartitionEditorGridSpatialHash::GetSelectionSnap

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGridSpatialHash.cpp, строка 22 · function

```
int64 SWorldPartitionEditorGridSpatialHash::GetSelectionSnap() const
```

AST · строки 22–27

```
24 Объявляет — float FadeRatio;
25 Объявляет — float CellScreenSize;
26 Возвращает GetSelectionSnap(FadeRatio, CellScreenSize)
```

<a id="sym-1150346"></a>

## SWorldPartitionEditorGridSpatialHash::GetSelectionSnap

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGridSpatialHash.cpp, строка 29 · function

```
int64 SWorldPartitionEditorGridSpatialHash::GetSelectionSnap(float & FadeRatio,float & CellScreenSize) const
```

AST · строки 29–49

```
31 Объявляет — UWorldPartitionEditorSpatialHash* EditorSpatialHash = (UWorldPartitionEditorSpatialHash*)GetWorldPartition()->EditorHash;
33 Объявляет — int64 EffectiveCellSize = EditorSpatialHash->CellSize;
34 Цикл — for (;;)
36   Записывает в CellScreenSize значение WorldToScreen.TransformVector(FVector2D(EffectiveCellSize, EffectiveCellSize)).GetMax()
39   Если ((CellScreenSize <= 0.0) || (CellScreenSize > WantedCellScreenSize))
41     Записывает в FadeRatio значение FMath::Clamp((CellScreenSize - WantedCellScreenSize) / WantedCellScreenSize, 0.0f, 1.0f)
42     Выходит из ближайшего цикла или switch — break;
45   Обновляет EffectiveCellSize операцией *= с 2
48 Возвращает EffectiveCellSize
```

<a id="sym-1150347"></a>

## SWorldPartitionEditorGridSpatialHash::PaintGrid

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGridSpatialHash.cpp, строка 51 · function

```
int32 SWorldPartitionEditorGridSpatialHash::PaintGrid(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 51–253

```
53 Объявляет — UWorldPartitionEditorSpatialHash* EditorSpatialHash = (UWorldPartitionEditorSpatialHash*)GetWorldPartition()->EditorHash;
56 Объявляет — float FadeRatio;
57 Объявляет — float CellScreenSize;
58 Объявляет — int64 EffectiveCellSize = GetSelectionSnap(FadeRatio, CellScreenSize);
61 Объявляет — const FBox2D ViewRect(FVector2D(ForceInitToZero), AllottedGeometry.GetLocalSize());
62 Объявляет — const FBox2D ViewRectWorld(ScreenToWorld.TransformPoint(ViewRect.Min), ScreenToWorld.TransformPoint(ViewRect.Max));
64 Объявляет — const FBox VisibleGridRectWorld( FVector( FMath::Max(FMath::FloorToFloat(ViewRectWorld.Min.X / EffectiveCellSize) * EffectiveCellSize, ViewRectWorld.Min.X), FMath::Max(FMath::FloorToFloat(ViewRectWorld.Min.Y / EffectiveCellSize) * EffectiveCellSize, ViewRectWorld.Min.Y), FMath::FloorToFloat(EditorSpatialHash->EditorBounds.Min.Z / EffectiveCellSize) * EffectiveCellSize ), FVector( FMath::Min(FMath::CeilToFloat(ViewRectWorld.Max.X / EffectiveCellSize) * EffectiveCellSize, ViewRectWorld.Max.X), FMath::Min(FMath::CeilToFloat(ViewRectWorld.Max.Y / EffectiveCellSize) * EffectiveCellSize, ViewRectWorld.Max.Y), FMath::CeilToFloat(EditorSpatialHash->EditorBounds.Max.Z / EffectiveCellSize) * EffectiveCellSize ) );
78 Если (bShowMiniMap)
80   Объявляет — const FBox VisibleMinimapRectWorld( FVector( FMath::Max(FMath::FloorToFloat(EditorSpatialHash->RuntimeBounds.Min.X / EditorSpatialHash->CellSize) * EditorSpatialHash->CellSize, ViewRectWorld.Min.X), FMath::Max(FMath::FloorToFloat(EditorSpatialHash->RuntimeBounds.Min.Y / EditorSpatialHash->CellSize) * EditorSpatialHash->CellSize, ViewRectWorld.Min.Y), FMath::FloorToFloat(EditorSpatialHash->RuntimeBounds.Min.Z / EditorSpatialHash->CellSize) * EditorSpatialHash->CellSize ), FVector( FMath::Min(FMath::CeilToFloat(EditorSpatialHash->RuntimeBounds.Max.X / EditorSpatialHash->CellSize) * EditorSpatialHash->CellSize, ViewRectWorld.Max.X), FMath::Min(FMath::CeilToFloat(EditorSpatialHash->RuntimeBounds.Max.Y / EditorSpatialHash->CellSize) * EditorSpatialHash->CellSize, ViewRectWorld.Max.Y), FMath::CeilToFloat(EditorSpatialHash->RuntimeBounds.Max.Z / EditorSpatialHash->CellSize) * EditorSpatialHash->CellSize ) );
94   Объявляет — FSlateColorBrush ShadowBrush(FLinearColor::Black);
95   Объявляет — FLinearColor ShadowColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.5f));
97   Объявляет — FPaintGeometry GridGeometry = AllottedGeometry.ToPaintGeometry( WorldToScreen.TransformPoint(FVector2D(VisibleMinimapRectWorld.Max)) - WorldToScreen.TransformPoint(FVector2D(VisibleMinimapRectWorld.Min)), FSlateLayoutTransform(WorldToScreen.TransformPoint(FVector2D(VisibleMinimapRectWorld.Min))) );
102   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, GridGeometry, &ShadowBrush, ESlateDrawEffect::None, ShadowColor )
111   Записывает в LayerId значение PaintMinimap(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
115 Если (ToBox2D(VisibleGridRectWorld).GetArea() > 0.0f)
117   Объявляет — auto PaintGridLines = [this, &OutDrawElements, &LayerId, &AllottedGeometry](const FBox& VisibleGridRectWorld, int64 EffectiveCellSize, float Thickness, const FLinearColor& Color) { if (Color.A > 0.0f) { UE::Math::TIntVector2<int64> TopLeftW( FMath::FloorToFloat(VisibleGridRectWorld.Min.X / EffectiveCellSize) * EffectiveCellSize, FMath::FloorToFloat(VisibleGridRectWorld.Min.Y / EffectiveCellSize) * EffectiveCellSize ); UE::Math::TIntVector2<int64> BottomRightW( FMath::CeilToFloat(VisibleGridRectWorld.Max.X / EffectiveCellSize) * EffectiveCellSize, FMath::CeilToFloat(VisibleGridRectWorld.Max.Y / EffectiveCellSize) * EffectiveCellSize ); TArray<FVector2D> LinePoints; LinePoints.SetNum(2); // Horizontal for (int64 i=TopLeftW.Y; i<=BottomRightW.Y; i+=EffectiveCellSize) { FVector2D LineStartH(TopLeftW.X, i); FVector2D LineEndH(BottomRightW.X, i); LinePoints[0] = WorldToScreen.TransformPoint(LineStartH); LinePoints[1] = WorldToScreen.TransformPoint(LineEndH); FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Color, false, Thickness ); } // Vertical for (int64 i=TopLeftW.X; i<=BottomRightW.X; i+=EffectiveCellSize) { FVector2D LineStartH(i, TopLeftW.Y); FVector2D LineEndH(i, BottomRightW.Y); LinePoints[0] = WorldToScreen.TransformPoint(LineStartH); LinePoints[1] = WorldToScreen.TransformPoint(LineEndH); FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Color, false, Thickness ); } } };
177   Объявляет — auto PaintGridLinesFaded = [this, &EffectiveCellSize, EditorSpatialHash, &PaintGridLines, &VisibleGridRectWorld, CellScreenSize](int32 Granularity, float Thickness) { const float Alpha = FMath::Min(CellScreenSize / (WantedCellScreenSize * Granularity), (EffectiveCellSize >= EditorSpatialHash->CellSize * Granularity) ? 1.0f : 0.5f); PaintGridLines(VisibleGridRectWorld, EffectiveCellSize / Granularity, Thickness, FLinearColor(0.1f, 0.1f, 0.1f, Alpha * 0.25f)); };
183   Если (bShowGrid)
185     Вызывает PaintGridLinesFaded(4, 1.0f)
186     Вызывает PaintGridLinesFaded(2, 1.0f)
187     Вызывает PaintGridLinesFaded(1, 2.0f)
191   Если ((EffectiveCellSize == EditorSpatialHash->CellSize) && GetMutableDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetShowCellCoords())
193     Объявляет — UE::Math::TIntVector2<int64> TopLeftW( FMath::FloorToFloat(VisibleGridRectWorld.Min.X / EffectiveCellSize) * EffectiveCellSize, FMath::FloorToFloat(VisibleGridRectWorld.Min.Y / EffectiveCellSize) * EffectiveCellSize );
198     Объявляет — UE::Math::TIntVector2<int64> BottomRightW( FMath::CeilToFloat(VisibleGridRectWorld.Max.X / EffectiveCellSize) * EffectiveCellSize, FMath::CeilToFloat(VisibleGridRectWorld.Max.Y / EffectiveCellSize) * EffectiveCellSize );
203     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
205     Объявляет — FSlateFontInfo CoordsFont;
206     Объявляет — FVector2D DefaultCoordTextSize;
207     Объявляет — bool bNeedsGradient = true;
209     Объявляет — const FString DefaultCoordText(FString::Printf(TEXT("(%lld,%lld)"), TopLeftW.X / EffectiveCellSize, TopLeftW.Y / EffectiveCellSize));
210     Цикл — for(int32 DesiredFontSize = 24; DesiredFontSize >= 8; DesiredFontSize -= 2)
212       Записывает в CoordsFont значение FCoreStyle::GetDefaultFontStyle("Bold", DesiredFontSize)
213       Записывает в DefaultCoordTextSize значение FontMeasure->Measure(DefaultCoordText, CoordsFont)
215       Если (CellScreenSize > DefaultCoordTextSize.X)
217         Записывает в bNeedsGradient значение (DesiredFontSize == 8)
218         Выходит из ближайшего цикла или switch — break;
222     Если (CellScreenSize > DefaultCoordTextSize.X)
224       Объявляет — static float GradientDistance = WantedCellScreenSize;
225       Объявляет — float ColorGradient = bNeedsGradient ? FMath::Min((CellScreenSize - DefaultCoordTextSize.X) / GradientDistance, 1.0f) : 1.0f;
226       Объявляет — const FLinearColor CoordTextColor(1.0f, 1.0f, 1.0f, ColorGradient);
228       Цикл — for (int64 y = TopLeftW.Y; y < BottomRightW.Y; y += EffectiveCellSize)
230         Цикл — for (int64 x = TopLeftW.X; x < BottomRightW.X; x += EffectiveCellSize)
232           Объявляет — const FString CoordText(FString::Printf(TEXT("(%lld,%lld)"), x / EffectiveCellSize, y / EffectiveCellSize));
233           Объявляет — const FVector2D CoordTextSize = FontMeasure->Measure(CoordText, CoordsFont);
235           Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(1,1), FSlateLayoutTransform(WorldToScreen.TransformPoint(FVector2D(x + EffectiveCellSize / 2, y + EffectiveCellSize / 2)) - CoordTextSize / 2)), FString::Printf(TEXT("(%lld,%lld)"), x / EffectiveCellSize, y / EffectiveCellSize), CoordsFont, ESlateDrawEffect::None, CoordTextColor )
249   Операция — ++LayerId
252 Возвращает SWorldPartitionEditorGrid2D::PaintGrid(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
```

<a id="sym-1150348"></a>

## SWorldPartitionEditorGridSpatialHash::PaintGrid::__anonf77651330102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGridSpatialHash.cpp, строка 118 · function

```
SWorldPartitionEditorGridSpatialHash::PaintGrid::__anonf77651330102(const FBox& VisibleGridRectWorld, int64 EffectiveCellSize, float Thickness, const FLinearColor& Color)
```

Лямбда AST · строки 118–175

```
117 Захват лямбды — [this, &OutDrawElements, &LayerId, &AllottedGeometry]
119 Если (Color.A > 0.0f)
121   Объявляет — UE::Math::TIntVector2<int64> TopLeftW( FMath::FloorToFloat(VisibleGridRectWorld.Min.X / EffectiveCellSize) * EffectiveCellSize, FMath::FloorToFloat(VisibleGridRectWorld.Min.Y / EffectiveCellSize) * EffectiveCellSize );
126   Объявляет — UE::Math::TIntVector2<int64> BottomRightW( FMath::CeilToFloat(VisibleGridRectWorld.Max.X / EffectiveCellSize) * EffectiveCellSize, FMath::CeilToFloat(VisibleGridRectWorld.Max.Y / EffectiveCellSize) * EffectiveCellSize );
131   Объявляет — TArray<FVector2D> LinePoints;
132   Вызывает LinePoints.SetNum(2)
135   Цикл — for (int64 i=TopLeftW.Y; i<=BottomRightW.Y; i+=EffectiveCellSize)
137     Объявляет — FVector2D LineStartH(TopLeftW.X, i);
138     Объявляет — FVector2D LineEndH(BottomRightW.X, i);
140     Записывает в LinePoints[0] значение WorldToScreen.TransformPoint(LineStartH)
141     Записывает в LinePoints[1] значение WorldToScreen.TransformPoint(LineEndH)
143     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Color, false, Thickness )
156   Цикл — for (int64 i=TopLeftW.X; i<=BottomRightW.X; i+=EffectiveCellSize)
158     Объявляет — FVector2D LineStartH(i, TopLeftW.Y);
159     Объявляет — FVector2D LineEndH(i, BottomRightW.Y);
161     Записывает в LinePoints[0] значение WorldToScreen.TransformPoint(LineStartH)
162     Записывает в LinePoints[1] значение WorldToScreen.TransformPoint(LineEndH)
164     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, Color, false, Thickness )
```

<a id="sym-1150349"></a>

## SWorldPartitionEditorGridSpatialHash::PaintGrid::__anonf77651330202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/SWorldPartitionEditorGridSpatialHash.cpp, строка 178 · function

```
SWorldPartitionEditorGridSpatialHash::PaintGrid::__anonf77651330202(int32 Granularity, float Thickness)
```

Лямбда AST · строки 178–181

```
177 Захват лямбды — [this, &EffectiveCellSize, EditorSpatialHash, &PaintGridLines, &VisibleGridRectWorld, CellScreenSize]
179 Объявляет — const float Alpha = FMath::Min(CellScreenSize / (WantedCellScreenSize * Granularity), (EffectiveCellSize >= EditorSpatialHash->CellSize * Granularity) ? 1.0f : 0.5f);
180 Вызывает PaintGridLines(VisibleGridRectWorld, EffectiveCellSize / Granularity, Thickness, FLinearColor(0.1f, 0.1f, 0.1f, Alpha * 0.25f))
```

<a id="sym-1150350"></a>

## UWorldPartitionEditorSettings::UWorldPartitionEditorSettings

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 10 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UWorldPartitionEditorSettings::UWorldPartitionEditorSettings()
```

AST · строки 10–25

```
12 Записывает в CommandletClass значение UWorldPartitionConvertCommandlet::StaticClass()
13 Записывает в InstancedFoliageGridSize значение 25600
14 Записывает в MinimapLowQualityWorldUnitsPerPixelThreshold значение 12800
15 Записывает в bEnableLoadingInEditor значение true
16 Записывает в bEnableStreamingGenerationLogOnPIE значение false
17 Записывает в bShowHLODsInEditor значение true
18 Записывает в bShowHLODsOverLoadedRegions значение false
19 Записывает в HLODMinDrawDistance значение 0
20 Записывает в HLODMaxDrawDistance значение 0
21 Записывает в bDisablePIE значение false
22 Записывает в bDisableBugIt значение false
23 Записывает в bAdvancedMode значение true
24 Записывает в bEnableAdvancedHLODSettings значение true
```

<a id="sym-1150351"></a>

## UWorldPartitionEditorSettings::OnSettingsChanged

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 27 · function

```
UWorldPartitionEditorSettings::FOnWorldPartitionEditorSettingsChanged & UWorldPartitionEditorSettings::OnSettingsChanged()
```

Границы Ctags · строки 27–30

```
29 Возвращает GetMutableDefault<UWorldPartitionEditorSettings>()->SettingsChangedDelegate
```

<a id="sym-1150352"></a>

## UWorldPartitionEditorSettings::GetEnableLoadingInEditorPropertyName

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 32 · function

```
FName UWorldPartitionEditorSettings::GetEnableLoadingInEditorPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UWorldPartitionEditorSettings, bEnableLoadingInEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, bEnableLoadingInEditor)
```

<a id="sym-1150353"></a>

## UWorldPartitionEditorSettings::GetEnableAdvancedHLODSettingsPropertyName

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 37 · function

```
FName UWorldPartitionEditorSettings::GetEnableAdvancedHLODSettingsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UWorldPartitionEditorSettings, bEnableAdvancedHLODSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, bEnableAdvancedHLODSettings)
```

<a id="sym-1150354"></a>

## UWorldPartitionEditorSettings::GetCommandletClass

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 42 · function

```
TSubclassOf<UWorldPartitionConvertCommandlet> UWorldPartitionEditorSettings::GetCommandletClass() const
```

AST · строки 42–45

```
44 Возвращает CommandletClass
```

<a id="sym-1150355"></a>

## UWorldPartitionEditorSettings::SetCommandletClass

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 47 · function

```
void UWorldPartitionEditorSettings::SetCommandletClass(const TSubclassOf<UWorldPartitionConvertCommandlet> & InCommandletClass)
```

AST · строки 47–54

```
49 Если (CommandletClass != InCommandletClass)
51   Записывает в CommandletClass значение InCommandletClass
52   Вызывает TriggerPropertyChangeEvent(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, CommandletClass))
```

<a id="sym-1150356"></a>

## UWorldPartitionEditorSettings::GetInstancedFoliageGridSize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 56 · function

```
int32 UWorldPartitionEditorSettings::GetInstancedFoliageGridSize() const
```

AST · строки 56–59

```
58 Возвращает InstancedFoliageGridSize
```

<a id="sym-1150357"></a>

## UWorldPartitionEditorSettings::SetInstancedFoliageGridSize

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 61 · function

```
void UWorldPartitionEditorSettings::SetInstancedFoliageGridSize(int32 InInstancedFoliageGridSize)
```

AST · строки 61–68

```
63 Если (InstancedFoliageGridSize != InInstancedFoliageGridSize)
65   Записывает в InstancedFoliageGridSize значение InInstancedFoliageGridSize
66   Вызывает TriggerPropertyChangeEvent(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, InstancedFoliageGridSize))
```

<a id="sym-1150358"></a>

## UWorldPartitionEditorSettings::GetMinimapLowQualityWorldUnitsPerPixelThreshold

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 70 · function

```
int32 UWorldPartitionEditorSettings::GetMinimapLowQualityWorldUnitsPerPixelThreshold() const
```

AST · строки 70–73

```
72 Возвращает MinimapLowQualityWorldUnitsPerPixelThreshold
```

<a id="sym-1150359"></a>

## UWorldPartitionEditorSettings::SetMinimapLowQualityWorldUnitsPerPixelThreshold

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 75 · function

```
void UWorldPartitionEditorSettings::SetMinimapLowQualityWorldUnitsPerPixelThreshold(int32 InMinimapLowQualityWorldUnitsPerPixelThreshold)
```

AST · строки 75–82

```
77 Если (MinimapLowQualityWorldUnitsPerPixelThreshold != InMinimapLowQualityWorldUnitsPerPixelThreshold)
79   Записывает в MinimapLowQualityWorldUnitsPerPixelThreshold значение InMinimapLowQualityWorldUnitsPerPixelThreshold
80   Вызывает TriggerPropertyChangeEvent(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, MinimapLowQualityWorldUnitsPerPixelThreshold))
```

<a id="sym-1150360"></a>

## UWorldPartitionEditorSettings::GetEnableLoadingInEditor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 84 · function

```
bool UWorldPartitionEditorSettings::GetEnableLoadingInEditor() const
```

AST · строки 84–87

```
86 Возвращает bEnableLoadingInEditor
```

<a id="sym-1150361"></a>

## UWorldPartitionEditorSettings::SetEnableLoadingInEditor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 89 · function

```
void UWorldPartitionEditorSettings::SetEnableLoadingInEditor(bool bInEnableLoadingInEditor)
```

AST · строки 89–96

```
91 Если (bEnableLoadingInEditor != bInEnableLoadingInEditor)
93   Записывает в bEnableLoadingInEditor значение bInEnableLoadingInEditor
94   Вызывает TriggerPropertyChangeEvent(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, bEnableLoadingInEditor))
```

<a id="sym-1150362"></a>

## UWorldPartitionEditorSettings::GetEnableStreamingGenerationLogOnPIE

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 98 · function

```
bool UWorldPartitionEditorSettings::GetEnableStreamingGenerationLogOnPIE() const
```

AST · строки 98–101

```
100 Возвращает bEnableStreamingGenerationLogOnPIE
```

<a id="sym-1150363"></a>

## UWorldPartitionEditorSettings::SetEnableStreamingGenerationLogOnPIE

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 103 · function

```
void UWorldPartitionEditorSettings::SetEnableStreamingGenerationLogOnPIE(bool bInEnableStreamingGenerationLogOnPIE)
```

AST · строки 103–110

```
105 Если (bEnableStreamingGenerationLogOnPIE != bInEnableStreamingGenerationLogOnPIE)
107   Записывает в bEnableStreamingGenerationLogOnPIE значение bInEnableStreamingGenerationLogOnPIE
108   Вызывает TriggerPropertyChangeEvent(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, bEnableStreamingGenerationLogOnPIE))
```

<a id="sym-1150364"></a>

## UWorldPartitionEditorSettings::GetShowHLODsInEditor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 112 · function

```
bool UWorldPartitionEditorSettings::GetShowHLODsInEditor() const
```

AST · строки 112–115

```
114 Возвращает bShowHLODsInEditor
```

<a id="sym-1150365"></a>

## UWorldPartitionEditorSettings::SetShowHLODsInEditor

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 117 · function

```
void UWorldPartitionEditorSettings::SetShowHLODsInEditor(bool bInShowHLODsInEditor)
```

AST · строки 117–125

```
119 Если (bShowHLODsInEditor != bInShowHLODsInEditor)
121   Записывает в bShowHLODsInEditor значение bInShowHLODsInEditor
122   Вызывает SaveConfig()
123   Вызывает TriggerPropertyChangeEvent(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, bShowHLODsInEditor))
```

<a id="sym-1150366"></a>

## UWorldPartitionEditorSettings::GetShowHLODsOverLoadedRegions

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 127 · function

```
bool UWorldPartitionEditorSettings::GetShowHLODsOverLoadedRegions() const
```

AST · строки 127–130

```
129 Возвращает bShowHLODsOverLoadedRegions
```

<a id="sym-1150367"></a>

## UWorldPartitionEditorSettings::SetShowHLODsOverLoadedRegions

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 132 · function

```
void UWorldPartitionEditorSettings::SetShowHLODsOverLoadedRegions(bool bInShowHLODsOverLoadedRegions)
```

AST · строки 132–140

```
134 Если (bShowHLODsOverLoadedRegions != bInShowHLODsOverLoadedRegions)
136   Записывает в bShowHLODsOverLoadedRegions значение bInShowHLODsOverLoadedRegions
137   Вызывает SaveConfig()
138   Вызывает TriggerPropertyChangeEvent(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, bShowHLODsOverLoadedRegions))
```

<a id="sym-1150368"></a>

## UWorldPartitionEditorSettings::GetEnableAdvancedHLODSettings

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 142 · function

```
bool UWorldPartitionEditorSettings::GetEnableAdvancedHLODSettings() const
```

AST · строки 142–145

```
144 Возвращает bEnableAdvancedHLODSettings
```

<a id="sym-1150369"></a>

## UWorldPartitionEditorSettings::SetEnableAdvancedHLODSettings

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 147 · function

```
void UWorldPartitionEditorSettings::SetEnableAdvancedHLODSettings(bool bInEnableAdvancedHLODSettings)
```

AST · строки 147–154

```
149 Если (bEnableAdvancedHLODSettings != bInEnableAdvancedHLODSettings)
151   Записывает в bEnableAdvancedHLODSettings значение bInEnableAdvancedHLODSettings
152   Вызывает TriggerPropertyChangeEvent(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, bEnableAdvancedHLODSettings))
```

<a id="sym-1150370"></a>

## UWorldPartitionEditorSettings::GetHLODMinDrawDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 156 · function

```
double UWorldPartitionEditorSettings::GetHLODMinDrawDistance() const
```

AST · строки 156–159

```
158 Возвращает HLODMinDrawDistance
```

<a id="sym-1150371"></a>

## UWorldPartitionEditorSettings::SetHLODMinDrawDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 161 · function

```
void UWorldPartitionEditorSettings::SetHLODMinDrawDistance(double InHLODMinDrawDistance)
```

AST · строки 161–169

```
163 Если (HLODMinDrawDistance != InHLODMinDrawDistance)
165   Записывает в HLODMinDrawDistance значение InHLODMinDrawDistance
166   Вызывает SaveConfig()
167   Вызывает TriggerPropertyChangeEvent(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, HLODMinDrawDistance))
```

<a id="sym-1150372"></a>

## UWorldPartitionEditorSettings::GetHLODMaxDrawDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 171 · function

```
double UWorldPartitionEditorSettings::GetHLODMaxDrawDistance() const
```

AST · строки 171–174

```
173 Возвращает HLODMaxDrawDistance
```

<a id="sym-1150373"></a>

## UWorldPartitionEditorSettings::SetHLODMaxDrawDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 176 · function

```
void UWorldPartitionEditorSettings::SetHLODMaxDrawDistance(double InHLODMaxDrawDistance)
```

AST · строки 176–184

```
178 Если (HLODMaxDrawDistance != InHLODMaxDrawDistance)
180   Записывает в HLODMaxDrawDistance значение InHLODMaxDrawDistance
181   Вызывает SaveConfig()
182   Вызывает TriggerPropertyChangeEvent(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, HLODMaxDrawDistance))
```

<a id="sym-1150374"></a>

## UWorldPartitionEditorSettings::GetDisableBugIt

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 186 · function

```
bool UWorldPartitionEditorSettings::GetDisableBugIt() const
```

AST · строки 186–189

```
188 Возвращает bDisableBugIt
```

<a id="sym-1150375"></a>

## UWorldPartitionEditorSettings::SetDisableBugIt

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 191 · function

```
void UWorldPartitionEditorSettings::SetDisableBugIt(bool bInDisableBugIt)
```

Выполняет присваивание bDisableBugIt из bInDisableBugIt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в bDisableBugIt значение bInDisableBugIt
```

<a id="sym-1150376"></a>

## UWorldPartitionEditorSettings::GetDisablePIE

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 196 · function

```
bool UWorldPartitionEditorSettings::GetDisablePIE() const
```

AST · строки 196–199

```
198 Возвращает bDisablePIE
```

<a id="sym-1150377"></a>

## UWorldPartitionEditorSettings::SetDisablePIE

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 201 · function

```
void UWorldPartitionEditorSettings::SetDisablePIE(bool bInDisablePIE)
```

Выполняет присваивание bDisablePIE из bInDisablePIE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в bDisablePIE значение bInDisablePIE
```

<a id="sym-1150378"></a>

## UWorldPartitionEditorSettings::GetAdvancedMode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 206 · function

```
bool UWorldPartitionEditorSettings::GetAdvancedMode() const
```

AST · строки 206–209

```
208 Возвращает bAdvancedMode
```

<a id="sym-1150379"></a>

## UWorldPartitionEditorSettings::SetAdvancedMode

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 211 · function

```
void UWorldPartitionEditorSettings::SetAdvancedMode(bool bInAdvancedMode)
```

Выполняет присваивание bAdvancedMode из bInAdvancedMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в bAdvancedMode значение bInAdvancedMode
```

<a id="sym-1150380"></a>

## UWorldPartitionEditorSettings::TriggerPropertyChangeEvent

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 216 · function

```
void UWorldPartitionEditorSettings::TriggerPropertyChangeEvent(FName PropertyName)
```

AST · строки 216–220

```
218 Объявляет — FPropertyChangedEvent PCE(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, CommandletClass)), EPropertyChangeType::ValueSet);
219 Вызывает PostEditChangeProperty(PCE)
```

<a id="sym-1150381"></a>

## UWorldPartitionEditorSettings::PostEditChangeProperty

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorSettings.cpp, строка 222 · function

```
void UWorldPartitionEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 222–238

```
224 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
226 Если (PropertyChangedEvent.Property)
228   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UWorldPartitionEditorSettings, bEnableLoadingInEditor))
230     Если (UWorldPartition* WorldPartition = GWorld ? GWorld->GetWorldPartition() : nullptr)
232       Вызывает WorldPartition->OnEnableLoadingInEditorChanged()
236   Вызывает SettingsChangedDelegate.Broadcast(PropertyChangedEvent.Property->GetFName(), *this)
```

<a id="sym-1150382"></a>

## UWorldPartitionEditorState::UWorldPartitionEditorState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorState.cpp, строка 14 · function

```
UWorldPartitionEditorState::UWorldPartitionEditorState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-1150383"></a>

## UWorldPartitionEditorState::GetCategoryText

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorState.cpp, строка 19 · function

```
FText UWorldPartitionEditorState::GetCategoryText() const
```

AST · строки 19–22

```
21 Возвращает FText(LOCTEXT("WorldPartitionEditorStateCategoryText", "World Partition"))
```

<a id="sym-1150384"></a>

## UWorldPartitionEditorState::CaptureState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorState.cpp, строка 24 · function

```
UEditorState::FOperationResult UWorldPartitionEditorState::CaptureState()
```

AST · строки 24–77

```
26 Объявляет — UWorld* CurrentWorld = GetStateWorld();
27 Если (!ensure(CurrentWorld) || !CurrentWorld->IsPartitionedWorld())
29   Возвращает FOperationResult(FOperationResult::Skipped, LOCTEXT("CaptureStateSkipped_WorldIsNotPartitioned", "World is not partitioned"))
32 Если (!GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor())
34   Возвращает FOperationResult(FOperationResult::Skipped, LOCTEXT("CaptureStateSkipped_LoadingInEditorDisabled", "Loading in editor is disabled"))
37 Объявляет — auto GetRegionHash = [](const FBox& LoadedRegion) { return HashCombineFast(GetTypeHash(LoadedRegion.Min), GetTypeHash(LoadedRegion.Max)); };
43 Объявляет — TSet<uint32> LoadedEditorRegionsHashes;
44 Перебор — for (const FBox& LoadedRegion : CurrentWorld->GetWorldPartition()->GetUserLoadedEditorRegions())
46   Объявляет — bool bAlreadyInSet = false;
47   Вызывает LoadedEditorRegionsHashes.FindOrAdd(GetRegionHash(LoadedRegion), &bAlreadyInSet)
48   Если (!bAlreadyInSet)
50     Вызывает LoadedEditorRegions.Add(LoadedRegion)
55 Цикл — for (FActorDescContainerInstanceCollection::TConstIterator<> Iterator(CurrentWorld->GetWorldPartition()); Iterator; ++Iterator)
57   Если (ALocationVolume* LocationVolume = Cast<ALocationVolume>(Iterator->GetActor()); IsValid(LocationVolume))
59     Вызывает check(LocationVolume->GetClass()->ImplementsInterface(UWorldPartitionActorLoaderInterface::StaticClass()))
61     Объявляет — IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(LocationVolume)->GetLoaderAdapter();
62     Вызывает check(LoaderAdapter)
64     Если (LoaderAdapter->IsLoaded() && LoaderAdapter->GetUserCreated())
66       Вызывает LoadedEditorLocationVolumes.Add(LocationVolume->GetFName())
71 Если (LoadedEditorRegions.IsEmpty() && LoadedEditorLocationVolumes.IsEmpty())
73   Возвращает FOperationResult(FOperationResult::Skipped, LOCTEXT("CaptureStateSkipped_NoLoadedRegionsOrVolumes", "No regions or location volumes currently loaded"))
76 Возвращает FOperationResult(FOperationResult::Success, FText::Format(LOCTEXT("CaptureStateSuccess", "{0} regions and {1} location volumes currently loaded"), LoadedEditorRegions.Num(), LoadedEditorLocationVolumes.Num()))
```

<a id="sym-1150385"></a>

## UWorldPartitionEditorState::CaptureState::__anon9e4346690102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorState.cpp, строка 38 · function

```
UWorldPartitionEditorState::CaptureState::__anon9e4346690102(const FBox& LoadedRegion)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Возвращает HashCombineFast(GetTypeHash(LoadedRegion.Min), GetTypeHash(LoadedRegion.Max))
```

<a id="sym-1150386"></a>

## UWorldPartitionEditorState::RestoreState

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorState.cpp, строка 79 · function

```
UEditorState::FOperationResult UWorldPartitionEditorState::RestoreState() const
```

AST · строки 79–139

```
81 Объявляет — UWorld* CurrentWorld = GetStateWorld();
82 Если (!ensure(CurrentWorld) || !CurrentWorld->IsPartitionedWorld())
84   Возвращает FOperationResult(FOperationResult::Skipped, LOCTEXT("RestoreStateSkipped_WorldIsNotPartitioned", "World is not partitioned"))
87 Если (!GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor())
89   Возвращает FOperationResult(FOperationResult::Skipped, LOCTEXT("RestoreStateSkipped_LoadingInEditorDisabled", "Loading in editor is disabled"))
92 Объявляет — auto GetRegionHash = [](const FBox& LoadedRegion) { // Round region's min/max to avoid precision issues. FInt64Vector LoadedRegionMin(FMath::RoundToInt(LoadedRegion.Min.X), FMath::RoundToInt(LoadedRegion.Min.Y), FMath::RoundToInt(LoadedRegion.Min.Z)); FInt64Vector LoadedRegionMax(FMath::RoundToInt(LoadedRegion.Max.X), FMath::RoundToInt(LoadedRegion.Max.Y), FMath::RoundToInt(LoadedRegion.Max.Z)); return HashCombineFast(GetTypeHash(LoadedRegionMin), GetTypeHash(LoadedRegionMax)); };
101 Объявляет — TSet<uint32> LoadedEditorRegionsHashes;
102 Перебор — for (const FBox& LoadedRegion : CurrentWorld->GetWorldPartition()->GetUserLoadedEditorRegions())
104   Вызывает LoadedEditorRegionsHashes.FindOrAdd(GetRegionHash(LoadedRegion))
108 Объявляет — int32 NbRegionsLoaded = 0;
109 Перебор — for (const FBox& LoadedRegion : LoadedEditorRegions)
111   Если (LoadedRegion.IsValid)
113     Объявляет — bool bAlreadyInSet = false;
114     Вызывает LoadedEditorRegionsHashes.FindOrAdd(GetRegionHash(LoadedRegion), &bAlreadyInSet)
115     Если (!bAlreadyInSet)
117       Объявляет — UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = CurrentWorld->GetWorldPartition()->CreateEditorLoaderAdapter<FLoaderAdapterShape>(CurrentWorld, LoadedRegion, TEXT("Loaded Region"));
118       Объявляет — IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = EditorLoaderAdapter->GetLoaderAdapter();
119       Вызывает check(LoaderAdapter)
120       Вызывает LoaderAdapter->SetUserCreated(true)
121       Вызывает LoaderAdapter->Load()
122       Операция — NbRegionsLoaded++
128 Объявляет — int32 NbVolumesLoaded = 0;
129 Перебор — for (const FName& EditorLoadedLocationVolume : LoadedEditorLocationVolumes)
131   Если (ALocationVolume* LocationVolume = FindObject<ALocationVolume>(CurrentWorld->PersistentLevel, *EditorLoadedLocationVolume.ToString()))
133     Вызывает LocationVolume->Load()
134     Операция — NbVolumesLoaded++
138 Возвращает FOperationResult(FOperationResult::Success, FText::Format(LOCTEXT("RestoreStateSuccess", "Loaded {0} regions and {1} location volumes"), NbRegionsLoaded, NbVolumesLoaded))
```

<a id="sym-1150387"></a>

## UWorldPartitionEditorState::RestoreState::__anon9e4346690202

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionEditorState.cpp, строка 93 · function

```
UWorldPartitionEditorState::RestoreState::__anon9e4346690202(const FBox& LoadedRegion)
```

Лямбда AST · строки 93–98

```
92 Захват лямбды — []
95 Объявляет — FInt64Vector LoadedRegionMin(FMath::RoundToInt(LoadedRegion.Min.X), FMath::RoundToInt(LoadedRegion.Min.Y), FMath::RoundToInt(LoadedRegion.Min.Z));
96 Объявляет — FInt64Vector LoadedRegionMax(FMath::RoundToInt(LoadedRegion.Max.X), FMath::RoundToInt(LoadedRegion.Max.Y), FMath::RoundToInt(LoadedRegion.Max.Z));
97 Возвращает HashCombineFast(GetTypeHash(LoadedRegionMin), GetTypeHash(LoadedRegionMax))
```

<a id="sym-1150388"></a>

## __anon2629e2e50102

Source/Editor/WorldPartitionEditor/Private/WorldPartition/WorldPartitionMiniMapExporter.cpp, строка 21 · function

```
__anon2629e2e50102(const TArray<FString>& InArgs)
```

Лямбда AST с фрагментами · строки 21–151

```
20 Захват лямбды — []
22 Объявляет — UWorld* EditorWorld = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
23 Если (!EditorWorld)
25   Вызывает UE_LOGF(LogWorldPartition, Error, "No editor world is currently loaded.")
26   Завершает вызов без значения
28 Если (EditorWorld->IsGameWorld())
30   Вызывает UE_LOGF(LogWorldPartition, Error, "Cannot export minimap while a game world is active (e.g. PIE).")
31   Завершает вызов без значения
34 Объявляет — AWorldPartitionMiniMap* WorldMiniMap = FWorldPartitionMiniMapHelper::GetWorldPartitionMiniMap(EditorWorld, /*bCreateNewMiniMap=*/false);
35 Если (!WorldMiniMap)
37   Вызывает UE_LOGF(LogWorldPartition, Error, "No World Partition minimap actor found. Run WorldPartitionMiniMapBuilder to generate one.")
38   Завершает вызов без значения
41 Объявляет — const FString OutputBasePath = (InArgs.Num() >= 1 && !InArgs[0].IsEmpty()) ? InArgs[0] : FPaths::ProjectSavedDir() / TEXT("Profiling") / TEXT("WorldPartitionMinimaps") / FString::Printf(TEXT("%s_%s"), *FPaths::MakeValidFileName(EditorWorld->GetMapName(), TEXT('_')), *FDateTime::Now().ToString());
43 Объявляет — UTexture2D* MiniMapTexture = WorldMiniMap->MiniMapTexture;
44 Если (!MiniMapTexture)
46   Вызывает UE_LOGF(LogWorldPartition, Error, "Minimap actor exists but has no texture.")
47   Завершает вызов без значения
50 Объявляет — const FBox& Bounds = WorldMiniMap->MiniMapWorldBounds;
51 Если (!Bounds.IsValid || Bounds.GetSize().IsNearlyZero())
53   Вызывает UE_LOGF(LogWorldPartition, Error, "Minimap world bounds are invalid or degenerate.")
54   Завершает вызов без значения
57 Объявляет — const int32 NumBlocks = MiniMapTexture->Source.GetNumBlocks();
58 Если (NumBlocks <= 0)
60   Вызывает UE_LOGF(LogWorldPartition, Error, "Minimap texture source has no blocks.")
61   Завершает вызов без значения
64 Объявляет — const FIntPoint LogicalSize = MiniMapTexture->Source.GetLogicalSize();
65 Объявляет — const FIntPoint BlockGrid = MiniMapTexture->Source.GetSizeInBlocks();
66 Если (LogicalSize.X <= 0 || LogicalSize.Y <= 0 || BlockGrid.X <= 0 || BlockGrid.Y <= 0)
68   Вызывает UE_LOGF(LogWorldPartition, Error, "Minimap texture has invalid logical size (%dx%d) or block grid (%dx%d).", LogicalSize.X, LogicalSize.Y, BlockGrid.X, BlockGrid.Y)
69   Завершает вызов без значения
72 Объявляет — const int32 BlockSizeX = LogicalSize.X / BlockGrid.X;
73 Объявляет — const int32 BlockSizeY = LogicalSize.Y / BlockGrid.Y;
75 Объявляет — FImage SourceImage;
76 Вызывает SourceImage.Init(LogicalSize.X, LogicalSize.Y, ERawImageFormat::BGRA8, EGammaSpace::sRGB)
78 Объявляет — const int64 DestinationStride = SourceImage.GetStrideBytes();
80 Цикл — for (int32 BlockIndex = 0; BlockIndex < NumBlocks; ++BlockIndex)
82   Объявляет — FTextureSourceBlock Block;
83   Вызывает MiniMapTexture->Source.GetBlock(BlockIndex, Block)
85   Если (Block.SizeX != BlockSizeX || Block.SizeY != BlockSizeY)
87     Вызывает UE_LOGF(LogWorldPartition, Error, "Minimap UDIM block %d has non-uniform size (%dx%d, expected %dx%d).", BlockIndex, Block.SizeX, Block.SizeY, BlockSizeX, BlockSizeY)
88     Завершает вызов без значения
91   Объявляет — FImage BlockImage;
92   Если (!MiniMapTexture->Source.GetMipImage(BlockImage, BlockIndex, /*LayerIndex=*/0, /*MipIndex=*/0))
94     Вызывает UE_LOGF(LogWorldPartition, Error, "Failed to read source block %d.", BlockIndex)
95     Завершает вызов без значения
98   Объявляет — FImage BlockImageBGRA8;
99   Вызывает BlockImage.CopyTo(BlockImageBGRA8, ERawImageFormat::BGRA8, EGammaSpace::sRGB)
102   Объявляет — const int32 DestinationX = Block.BlockX * BlockSizeX;
103   Объявляет — const int32 DestinationY = (BlockGrid.Y - 1 - Block.BlockY) * BlockSizeY;
104   Объявляет — const int64 SourceStride = BlockImageBGRA8.GetStrideBytes();
105   Объявляет — const uint8* SourceBlockPixels = static_cast<const uint8*>(BlockImageBGRA8.GetPixelPointer(0, 0));
106   Объявляет — uint8* DestinationPixels = static_cast<uint8*>(SourceImage.GetPixelPointer(DestinationX, DestinationY));
107   Цикл — for (int32 Row = 0; Row < BlockSizeY; ++Row)
109     Вызывает FMemory::Memcpy(DestinationPixels + Row * DestinationStride, SourceBlockPixels + Row * SourceStride, SourceStride)
114 Вызывает FImageCore::SetAlphaOpaque(SourceImage)
116 Объявляет — const FString PngPath = OutputBasePath + TEXT(".png");
117 Если (!FImageUtils::SaveImageByExtension(*PngPath, SourceImage))
119   Вызывает UE_LOGF(LogWorldPartition, Error, "Failed to write PNG to: %ls", *PngPath)
120   Завершает вызов без значения
124 Объявляет — FString JsonContent;
126 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&JsonContent);
127 Вызывает Writer->WriteObjectStart()
128 Вызывает Writer->WriteArrayStart(TEXT("worldBoundsMin"))
129 Вызывает Writer->WriteValue(Bounds.Min.X)
130 Вызывает Writer->WriteValue(Bounds.Min.Y)
131 Вызывает Writer->WriteArrayEnd()
132 Вызывает Writer->WriteArrayStart(TEXT("worldBoundsMax"))
133 Вызывает Writer->WriteValue(Bounds.Max.X)
134 Вызывает Writer->WriteValue(Bounds.Max.Y)
135 Вызывает Writer->WriteArrayEnd()
136 Вызывает Writer->WriteObjectEnd()
137 Вызывает Writer->Close()
140 Объявляет — const FString JsonPath = PngPath + TEXT(".json");
141 Если (!FFileHelper::SaveStringToFile(JsonContent, *JsonPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
143   Вызывает UE_LOGF(LogWorldPartition, Error, "Failed to write JSON to: %ls", *JsonPath)
144   Завершает вызов без значения
147 Вызывает UE_LOGF(LogWorldPartition, Display, "Minimap exported:")
148 Вызывает UE_LOGF(LogWorldPartition, Display, "  PNG:  %ls (%" INT64_FMT "x%" INT64_FMT ")", *PngPath, SourceImage.GetWidth(), SourceImage.GetHeight())
149 Вызывает UE_LOGF(LogWorldPartition, Display, "  JSON: %ls", *JsonPath)
150 Вызывает UE_LOGF(LogWorldPartition, Display, "  Bounds: Min(%.1f, %.1f) Max(%.1f, %.1f)", Bounds.Min.X, Bounds.Min.Y, Bounds.Max.X, Bounds.Max.Y)
```

<a id="sym-1150389"></a>

## IMPLEMENT_MODULE

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 80 · prototype

```
IMPLEMENT_MODULE(FWorldPartitionEditorModule,WorldPartitionEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1150390"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 87 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionEditor,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1150391"></a>

## OnSelectedWorldPartitionVolumesToggleLoading

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 89 · function

```
void OnSelectedWorldPartitionVolumesToggleLoading(TArray<TWeakObjectPtr<AActor>> Volumes,bool bLoad)
```

AST · строки 89–108

```
91 Перебор — for (TWeakObjectPtr<AActor> Actor: Volumes)
93   Если (Actor->Implements<UWorldPartitionActorLoaderInterface>())
95     Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(Actor)->GetLoaderAdapter())
97       Если (bLoad)
99         Вызывает LoaderAdapter->Load()
101       Иначе
103         Вызывает LoaderAdapter->Unload()
```

<a id="sym-1150392"></a>

## CanLoadUnloadSelectedVolumes

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 110 · function

```
bool CanLoadUnloadSelectedVolumes(TArray<TWeakObjectPtr<AActor>> Volumes,bool bLoad)
```

AST · строки 110–127

```
112 Перебор — for (TWeakObjectPtr<AActor> Actor : Volumes)
114   Если (Actor->Implements<UWorldPartitionActorLoaderInterface>())
116     Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(Actor)->GetLoaderAdapter())
118       Если (bLoad != LoaderAdapter->IsLoaded())
120         Возвращает true
126 Возвращает false
```

<a id="sym-1150393"></a>

## CreateLevelViewportContextMenuEntries

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 129 · function

```
void CreateLevelViewportContextMenuEntries(FMenuBuilder & MenuBuilder,TArray<TWeakObjectPtr<AActor>> Volumes,FBox SelectionBox,TSharedPtr<FHLODCreationVolumeFilter> VolumeFilter,TArray<TWeakObjectPtr<AWorldPartitionHLOD>> CompareHLODActors)
```

AST · строки 129–247

```
131 Вызывает MenuBuilder.BeginSection("WorldPartition", LOCTEXT("WorldPartition", "World Partition"))
133 Если (!Volumes.IsEmpty())
135   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("WorldPartitionLoad", "Load selected volumes"), LOCTEXT("WorldPartitionLoad_Tooltip", "Load selected volumes"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(OnSelectedWorldPartitionVolumesToggleLoading, Volumes, true), FCanExecuteAction::CreateLambda([Volumes] { return CanLoadUnloadSelectedVolumes(Volumes, true); }) ), NAME_None, EUserInterfaceActionType::Button)
149   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("WorldPartitionUnload", "Unload selected volumes"), LOCTEXT("WorldPartitionUnload_Tooltip", "Load selected volumes"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(OnSelectedWorldPartitionVolumesToggleLoading, Volumes, false), FCanExecuteAction::CreateLambda([Volumes] { return CanLoadUnloadSelectedVolumes(Volumes, false); }) ), NAME_None, EUserInterfaceActionType::Button)
165 Если (GCurrentLevelEditingViewportClient && SelectionBox.GetSize().Size2D() > 0)
167   Объявляет — TWeakObjectPtr<UWorld> World = GCurrentLevelEditingViewportClient->GetWorld();
168   Объявляет — TWeakObjectPtr<UWorldPartition> WorldPartition = World->GetWorldPartition();
170   Объявляет — FUIAction LoadRegion( FExecuteAction::CreateLambda([World, WorldPartition, SelectionBox]() { if (World.IsValid() && WorldPartition.IsValid()) { UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = WorldPartition.Get()->CreateEditorLoaderAdapter<FLoaderAdapterShape>(World.Get(), SelectionBox, TEXT("Loaded Region")); EditorLoaderAdapter->GetLoaderAdapter()->SetUserCreated(true); EditorLoaderAdapter->GetLoaderAdapter()->Load(); } }), FCanExecuteAction::CreateLambda([World, WorldPartition]() { return (World.IsValid() && WorldPartition.IsValid()); }) );
188   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LoadRegionFromSelection", "Load Region From Selection"), LOCTEXT("LoadRegionFromSelection_Tooltip", "Load region from selected actor(s) bounds"), FSlateIcon(), LoadRegion)
191 Если (GCurrentLevelEditingViewportClient && VolumeFilter->IsActive())
193   Объявляет — TWeakObjectPtr<UWorld> World = GCurrentLevelEditingViewportClient->GetWorld();
195   Объявляет — FUIAction BuildHLODsFromSelection( FExecuteAction::CreateLambda([World, VolumeFilter]() { if (World.IsValid()) { UWorldPartitionHLODsBuilder::BuildWithFilters(World.Get(), { VolumeFilter }); } }), FCanExecuteAction::CreateLambda([World]() { if (World.IsValid()) { TWeakObjectPtr<UWorldPartition> WorldPartition = World->GetWorldPartition(); return WorldPartition.IsValid() && WorldPartition->IsStreamingEnabled(); } return false; }) );
214   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("BuildHLODsFromSelection", "Build HLODs From Selection"), LOCTEXT("BuildHLODSFromSelection_Tooltip", "Build HLODs from selected actor(s) bounds"), FSlateIcon(), BuildHLODsFromSelection)
218 Если (!CompareHLODActors.IsEmpty())
220   Объявляет — FUIAction CompareHLODAction( FExecuteAction::CreateLambda([CompareHLODActors]() { FText WindowTitle = (CompareHLODActors.Num() == 1 && CompareHLODActors[0].IsValid()) ? FText::Format(LOCTEXT("CompareWindowTitleSingle", "Compare HLOD: {0}"), FText::FromString(CompareHLODActors[0]->GetActorLabel())) : FText::Format(LOCTEXT("CompareWindowTitleMulti", "Compare HLOD ({0} HLOD actors)"), FText::AsNumber(CompareHLODActors.Num())); TSharedRef<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(1280, 720)) .SizingRule(ESizingRule::UserSized) .SupportsMinimize(true) .SupportsMaximize(true); Window->SetContent( SNew(SHLODCompareWindow) .HLODActors(CompareHLODActors) ); FSlateApplication::Get().AddWindow(Window); }) );
243   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CompareHLODAgainstSource", "Compare HLOD against source"), LOCTEXT("CompareHLODAgainstSource_Tooltip", "Open a wipe comparison of the selected HLODs against their source actors"), FSlateIcon(), CompareHLODAction)
246 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1150394"></a>

## CreateLevelViewportContextMenuEntries::__anonf7ce24dd0102

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 142 · function

```
CreateLevelViewportContextMenuEntries::__anonf7ce24dd0102
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [Volumes]
143 Возвращает CanLoadUnloadSelectedVolumes(Volumes, true)
```

<a id="sym-1150395"></a>

## CreateLevelViewportContextMenuEntries::__anonf7ce24dd0202

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 156 · function

```
CreateLevelViewportContextMenuEntries::__anonf7ce24dd0202
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [Volumes]
157 Возвращает CanLoadUnloadSelectedVolumes(Volumes, false)
```

<a id="sym-1150396"></a>

## CreateLevelViewportContextMenuEntries::__anonf7ce24dd0302

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 172 · function

```
CreateLevelViewportContextMenuEntries::__anonf7ce24dd0302()
```

Лямбда AST · строки 172–179

```
171 Захват лямбды — [World, WorldPartition, SelectionBox]
173 Если (World.IsValid() && WorldPartition.IsValid())
175   Объявляет — UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = WorldPartition.Get()->CreateEditorLoaderAdapter<FLoaderAdapterShape>(World.Get(), SelectionBox, TEXT("Loaded Region"));
176   Вызывает EditorLoaderAdapter->GetLoaderAdapter()->SetUserCreated(true)
177   Вызывает EditorLoaderAdapter->GetLoaderAdapter()->Load()
```

<a id="sym-1150397"></a>

## CreateLevelViewportContextMenuEntries::__anonf7ce24dd0402

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 181 · function

```
CreateLevelViewportContextMenuEntries::__anonf7ce24dd0402()
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [World, WorldPartition]
182 Возвращает (World.IsValid() && WorldPartition.IsValid())
```

<a id="sym-1150398"></a>

## CreateLevelViewportContextMenuEntries::__anonf7ce24dd0502

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 197 · function

```
CreateLevelViewportContextMenuEntries::__anonf7ce24dd0502()
```

Лямбда AST · строки 197–202

```
196 Захват лямбды — [World, VolumeFilter]
198 Если (World.IsValid())
200   Вызывает UWorldPartitionHLODsBuilder::BuildWithFilters(World.Get(), { VolumeFilter })
```

<a id="sym-1150399"></a>

## CreateLevelViewportContextMenuEntries::__anonf7ce24dd0602

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 204 · function

```
CreateLevelViewportContextMenuEntries::__anonf7ce24dd0602()
```

Лямбда AST · строки 204–211

```
203 Захват лямбды — [World]
205 Если (World.IsValid())
207   Объявляет — TWeakObjectPtr<UWorldPartition> WorldPartition = World->GetWorldPartition();
208   Возвращает WorldPartition.IsValid() && WorldPartition->IsStreamingEnabled()
210 Возвращает false
```

<a id="sym-1150400"></a>

## CreateLevelViewportContextMenuEntries::__anonf7ce24dd0702

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 222 · function

```
CreateLevelViewportContextMenuEntries::__anonf7ce24dd0702()
```

Лямбда AST · строки 222–240

```
221 Захват лямбды — [CompareHLODActors]
223 Объявляет — FText WindowTitle = (CompareHLODActors.Num() == 1 && CompareHLODActors[0].IsValid()) ? FText::Format(LOCTEXT("CompareWindowTitleSingle", "Compare HLOD: {0}"), FText::FromString(CompareHLODActors[0]->GetActorLabel())) : FText::Format(LOCTEXT("CompareWindowTitleMulti", "Compare HLOD ({0} HLOD actors)"), FText::AsNumber(CompareHLODActors.Num()));
227 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(1280, 720)) .SizingRule(ESizingRule::UserSized) .SupportsMinimize(true) .SupportsMaximize(true);
234 Вызывает Window->SetContent( SNew(SHLODCompareWindow) .HLODActors(CompareHLODActors) )
239 Вызывает FSlateApplication::Get().AddWindow(Window)
```

<a id="sym-1150401"></a>

## OnExtendLevelEditorMenu

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 249 · function

```
TSharedRef<FExtender> OnExtendLevelEditorMenu(const TSharedRef<FUICommandList> CommandList,TArray<AActor * > SelectedActors)
```

AST · строки 249–305

```
251 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
253 Объявляет — TArray<TWeakObjectPtr<AActor>> Volumes;
254 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
255 Объявляет — TArray<FBox> FilterVolumes;
257 Перебор — for (AActor* Actor : SelectedActors)
259   Если (Actor->Implements<UWorldPartitionActorLoaderInterface>())
261     Вызывает Volumes.Add(Actor)
264   Объявляет — FBoxSphereBounds ActorBounds;
265   Вызывает Actor->GetActorBounds(false, ActorBounds.Origin, ActorBounds.BoxExtent)
266   Обновляет BoundsBuilder операцией += с ActorBounds
268   Объявляет — FBox RuntimeBounds;
269   Объявляет — FBox EditorBounds;
270   Вызывает Actor->GetStreamingBounds(RuntimeBounds, EditorBounds)
271   Вызывает FilterVolumes.Add(RuntimeBounds)
274 Объявляет — TSharedPtr<FHLODCreationVolumeFilter> VolumeFilter = MakeShared<FHLODCreationVolumeFilter>(MoveTemp(FilterVolumes));
277 Объявляет — TArray<TWeakObjectPtr<AWorldPartitionHLOD>> CompareHLODActors;
278 Объявляет — bool bAllAreHLOD = !SelectedActors.IsEmpty();
279 Перебор — for (AActor* Actor : SelectedActors)
281   Если (AWorldPartitionHLOD* HLODActor = Cast<AWorldPartitionHLOD>(Actor))
283     Вызывает CompareHLODActors.Add(HLODActor)
285   Иначе
287     Записывает в bAllAreHLOD значение false
290 Если (!bAllAreHLOD)
292   Вызывает CompareHLODActors.Empty()
295 Если (!Volumes.IsEmpty() || BoundsBuilder.IsValid() || VolumeFilter->IsActive() || !CompareHLODActors.IsEmpty())
297   Вызывает Extender->AddMenuExtension( "ActorTypeTools", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateStatic(&CreateLevelViewportContextMenuEntries, Volumes, FBoxSphereBounds(BoundsBuilder).GetBox(), VolumeFilter, CompareHLODActors))
304 Возвращает Extender
```

<a id="sym-1150402"></a>

## FWorldPartitionEditorModule::StartupModule

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 307 · function

```
void FWorldPartitionEditorModule::StartupModule()
```

AST · строки 307–368

```
309 Вызывает SWorldPartitionEditorGrid::RegisterPartitionEditorGridCreateInstanceFunc(NAME_None, &SWorldPartitionEditorGrid::CreateInstance)
310 Вызывает SWorldPartitionEditorGrid::RegisterPartitionEditorGridCreateInstanceFunc(TEXT("SpatialHash"), &SWorldPartitionEditorGridSpatialHash::CreateInstance)
312 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
313 Вызывает PropertyEditor.RegisterCustomClassLayout("WorldPartition", FOnGetDetailCustomizationInstance::CreateStatic(&FWorldPartitionDetails::MakeInstance))
314 Вызывает PropertyEditor.RegisterCustomClassLayout("WorldPartitionRuntimeSpatialHash", FOnGetDetailCustomizationInstance::CreateStatic(&FWorldPartitionRuntimeSpatialHashDetails::MakeInstance))
315 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout("RuntimePartitionHLODSetup", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRuntimePartitionHLODSetupDetails::MakeInstance))
316 Вызывает PropertyEditor.RegisterCustomClassLayout("WorldPartitionHLOD", FOnGetDetailCustomizationInstance::CreateStatic(&FWorldPartitionHLODDetailsCustomization::MakeInstance))
317 Вызывает PropertyEditor.RegisterCustomClassLayout("HLODLayer", FOnGetDetailCustomizationInstance::CreateStatic(&FWorldPartitionHLODLayerDetailsCustomization::MakeInstance))
318 Вызывает PropertyEditor.RegisterCustomClassLayout("WorldDataLayers", FOnGetDetailCustomizationInstance::CreateStatic(&FWorldDataLayersActorDetails::MakeInstance))
319 Вызывает PropertyEditor.RegisterCustomClassLayout("WorldPartitionEditorPerProjectUserSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FWorldPartitionEditorPerProjectUserSettingsCustomization::MakeInstance))
320 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout("ExternalDataLayerUID", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FExternalDataLayerUIDStructCustomization::MakeInstance))
322 Вызывает FWorldPartitionClassDescRegistry().Get().Initialize()
324 Записывает в EditorInitializedHandle значение FEditorDelegates::OnEditorInitialized.AddLambda([this](double TimeToInitializeEditor) { UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FWorldPartitionEditorModule::RegisterMenus)); // Register the Scene Outliner "World" filter category if (FModuleManager::Get().IsModuleLoaded("LevelEditor")) { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor"); TSharedPtr<FFilterCategory> CommonFilterCategory = LevelEditorModule.GetOutlinerFilterCategory(FLevelEditorOutlinerBuiltInCategories::Common()); TSharedPtr<FFilterCategory> WorldFilterCategory = MakeShared<FFilterCategory>(LOCTEXT("WorldFilterCategory", "World"), FText::GetEmpty()); TArray<UClass*> WorldActorClasses = { AWorldPartitionHLOD::StaticClass() }; for (UClass* Class : WorldActorClasses) { TSharedRef<FCustomClassFilterData> ClassFilterData = MakeShared<FCustomClassFilterData>(AWorldPartitionHLOD::StaticClass(), WorldFilterCategory, FLinearColor::White); if (CommonFilterCategory.IsValid()) { ClassFilterData->AddCategory(CommonFilterCategory); } LevelEditorModule.AddCustomClassFilterToOutliner(ClassFilterData); } } UEditorStateSubsystem::RegisterEditorStateType<UWorldPartitionEditorState>(); EditorCloseHandle = GEditor->OnEditorClose().AddLambda([this]() { UEditorStateSubsystem::UnregisterEditorStateType<UWorldPartitionEditorState>(); GEditor->OnEditorClose().Remove(EditorCloseHandle); }); })
362 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
363 Вызывает SceneOutlinerModule.OnCreateActorBrowserColumns().AddRaw(this, &FWorldPartitionEditorModule::OnCreateActorBrowserColumns)
365 Вызывает IAssetReferenceFilter::OnIsCrossPluginReferenceAllowed().BindRaw(this, &FWorldPartitionEditorModule::OnIsCrossPluginReferenceAllowed)
367 Записывает в bRequireExplicitHLODLayerPartitionAssignation значение true
```

<a id="sym-1150403"></a>

## FWorldPartitionEditorModule::StartupModule::__anonf7ce24dd0802

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 325 · function

```
FWorldPartitionEditorModule::StartupModule::__anonf7ce24dd0802(double TimeToInitializeEditor)
```

Лямбда AST · строки 325–360

```
324 Захват лямбды — [this]
326 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FWorldPartitionEditorModule::RegisterMenus))
329 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
331   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
332   Объявляет — TSharedPtr<FFilterCategory> CommonFilterCategory = LevelEditorModule.GetOutlinerFilterCategory(FLevelEditorOutlinerBuiltInCategories::Common());
333   Объявляет — TSharedPtr<FFilterCategory> WorldFilterCategory = MakeShared<FFilterCategory>(LOCTEXT("WorldFilterCategory", "World"), FText::GetEmpty());
335   Объявляет — TArray<UClass*> WorldActorClasses = { AWorldPartitionHLOD::StaticClass() };
340   Перебор — for (UClass* Class : WorldActorClasses)
342     Объявляет — TSharedRef<FCustomClassFilterData> ClassFilterData = MakeShared<FCustomClassFilterData>(AWorldPartitionHLOD::StaticClass(), WorldFilterCategory, FLinearColor::White);
344     Если (CommonFilterCategory.IsValid())
346       Вызывает ClassFilterData->AddCategory(CommonFilterCategory)
349     Вызывает LevelEditorModule.AddCustomClassFilterToOutliner(ClassFilterData)
353 Вызывает UEditorStateSubsystem::RegisterEditorStateType<UWorldPartitionEditorState>()
355 Записывает в EditorCloseHandle значение GEditor->OnEditorClose().AddLambda([this]() { UEditorStateSubsystem::UnregisterEditorStateType<UWorldPartitionEditorState>(); GEditor->OnEditorClose().Remove(EditorCloseHandle); })
```

<a id="sym-1150404"></a>

## FWorldPartitionEditorModule::StartupModule::__anonf7ce24dd0802::__anonf7ce24dd0902

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 356 · function

```
FWorldPartitionEditorModule::StartupModule::__anonf7ce24dd0802::__anonf7ce24dd0902()
```

Лямбда AST · строки 356–359

```
355 Захват лямбды — [this]
357 Вызывает UEditorStateSubsystem::UnregisterEditorStateType<UWorldPartitionEditorState>()
358 Вызывает GEditor->OnEditorClose().Remove(EditorCloseHandle)
```

<a id="sym-1150405"></a>

## FWorldPartitionEditorModule::ShutdownModule

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 370 · function

```
void FWorldPartitionEditorModule::ShutdownModule()
```

AST · строки 370–409

```
372 Вызывает FWorldPartitionClassDescRegistry().Get().Uninitialize()
373 Вызывает FWorldPartitionClassDescRegistry().Get().TearDown()
375 Если (FSceneOutlinerModule* SceneOutlinerModule = FModuleManager::GetModulePtr<FSceneOutlinerModule>("SceneOutliner"))
377   Вызывает SceneOutlinerModule->OnCreateActorBrowserColumns().RemoveAll(this)
380 Вызывает IAssetReferenceFilter::OnIsCrossPluginReferenceAllowed().Unbind()
382 Если (!IsRunningGame())
384   Если (FLevelEditorModule* LevelEditorModule = FModuleManager::Get().GetModulePtr<FLevelEditorModule>("LevelEditor"))
386     Вызывает LevelEditorModule->GetAllLevelViewportContextMenuExtenders().RemoveAll([this](const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& In) { return In.GetHandle() == LevelEditorExtenderDelegateHandle; })
388     Вызывает LevelEditorModule->OnRegisterTabs().RemoveAll(this)
389     Вызывает LevelEditorModule->OnRegisterLayoutExtensions().RemoveAll(this)
391     Если (LevelEditorModule->GetLevelEditorTabManager())
393       Вызывает LevelEditorModule->GetLevelEditorTabManager()->UnregisterTabSpawner(WorldPartitionEditorTabId)
398   Вызывает UToolMenus::UnRegisterStartupCallback(this)
399   Вызывает UToolMenus::UnregisterOwner(this)
402 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
404   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
405   Вызывает PropertyEditor.UnregisterCustomClassLayout("WorldPartition")
408 Вызывает FEditorDelegates::OnEditorInitialized.Remove(EditorInitializedHandle)
```

<a id="sym-1150406"></a>

## FWorldPartitionEditorModule::ShutdownModule::__anonf7ce24dd0a02

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 386 · function

```
FWorldPartitionEditorModule::ShutdownModule::__anonf7ce24dd0a02(const FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors& In)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — [this]
386 Возвращает In.GetHandle() == LevelEditorExtenderDelegateHandle
```

<a id="sym-1150407"></a>

## FWorldPartitionEditorModule::OnCreateActorBrowserColumns

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 411 · function

```
void FWorldPartitionEditorModule::OnCreateActorBrowserColumns(FSceneOutlinerInitializationOptions & InitOptions,UWorld * World)
```

AST · строки 411–418

```
414 Если (World && World->IsPartitionedWorld())
416   Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Pinned(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 5, FCreateSceneOutlinerColumn(), true, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Pinned_Localized()))
```

<a id="sym-1150408"></a>

## FWorldPartitionEditorModule::OnIsCrossPluginReferenceAllowed

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 420 · function

```
bool FWorldPartitionEditorModule::OnIsCrossPluginReferenceAllowed(const FAssetData & ReferencingAssetData,const FAssetData & ReferencedAssetData)
```

AST · строки 420–437

```
423 Объявляет — const UClass* ReferencedAssetDataClass = ReferencedAssetData.GetClass();
424 Если (ReferencedAssetDataClass && ReferencedAssetDataClass->IsChildOf<UWorld>())
426   Объявляет — const FString ReferencingAssetPath = ReferencingAssetData.PackagePath.ToString();
427   Объявляет — FExternalDataLayerUID ReferencingExternalDataLayerUID;
428   Если (FExternalDataLayerHelper::IsExternalDataLayerPath(ReferencingAssetPath, &ReferencingExternalDataLayerUID); ReferencingExternalDataLayerUID.IsValid())
431     Объявляет — const FString ReferencingOptionalOuterPackageName = FSoftObjectPath(ReferencingAssetData.GetOptionalOuterPathName().ToString()).GetLongPackageName();
432     Возвращает ReferencingOptionalOuterPackageName == ReferencedAssetData.PackageName.ToString()
436 Возвращает false
```

<a id="sym-1150409"></a>

## FWorldPartitionEditorModule::RegisterMenus

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 439 · function

```
void FWorldPartitionEditorModule::RegisterMenus()
```

AST · строки 439–460

```
441 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
442 Объявляет — TArray<FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors>& MenuExtenderDelegates = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
444 Вызывает LevelEditorModule.OnRegisterTabs().AddRaw(this, &FWorldPartitionEditorModule::RegisterWorldPartitionTabs)
445 Вызывает LevelEditorModule.OnRegisterLayoutExtensions().AddRaw(this, &FWorldPartitionEditorModule::RegisterWorldPartitionLayout)
447 Вызывает MenuExtenderDelegates.Add(FLevelEditorModule::FLevelViewportMenuExtender_SelectedActors::CreateStatic(&OnExtendLevelEditorMenu))
448 Записывает в LevelEditorExtenderDelegateHandle значение MenuExtenderDelegates.Last().GetHandle()
450 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
451 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Tools");
452 Объявляет — FToolMenuSection& Section = Menu->AddSection("WorldPartition", LOCTEXT("WorldPartition", "World Partition"));
453 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry( "WorldPartition", LOCTEXT("WorldPartitionConvertTitle", "Convert Level..."), LOCTEXT("WorldPartitionConvertTooltip", "Converts a Level to World Partition."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DeveloperTools.MenuIcon"), FUIAction(FExecuteAction::CreateRaw(this, &FWorldPartitionEditorModule::OnConvertMap)) ))
```

<a id="sym-1150410"></a>

## FWorldPartitionEditorModule::CreateWorldPartitionEditor

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 462 · function

```
TSharedRef<SWidget> FWorldPartitionEditorModule::CreateWorldPartitionEditor()
```

AST · строки 462–466

```
464 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
465 Возвращает SNew(SWorldPartitionEditor).InWorld(EditorWorld)
```

<a id="sym-1150411"></a>

## FWorldPartitionEditorModule::CreateContentBundleBrowser

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 468 · function

```
TSharedRef<SWidget> FWorldPartitionEditorModule::CreateContentBundleBrowser()
```

AST · строки 468–474

```
470 Вызывает check(ContentBundleBrowser == nullptr)
471 Объявляет — TSharedRef<SContentBundleBrowser> NewDataLayerBrowser = SNew(SContentBundleBrowser);
472 Записывает в ContentBundleBrowser значение NewDataLayerBrowser
473 Возвращает NewDataLayerBrowser
```

<a id="sym-1150412"></a>

## FWorldPartitionEditorModule::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 476 · function

```
bool FWorldPartitionEditorModule::IsEditingContentBundle() const
```

AST · строки 476–480

```
478 Объявляет — UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get();
479 Возвращает ContentBundleEditorSubsystem && ContentBundleEditorSubsystem->IsEditingContentBundle()
```

<a id="sym-1150413"></a>

## FWorldPartitionEditorModule::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 482 · function

```
bool FWorldPartitionEditorModule::IsEditingContentBundle(const FGuid & ContentBundleGuid) const
```

AST · строки 482–486

```
484 Объявляет — UContentBundleEditorSubsystem* ContentBundleEditorSubsystem = UContentBundleEditorSubsystem::Get();
485 Возвращает ContentBundleEditorSubsystem && ContentBundleEditorSubsystem->IsEditingContentBundle(ContentBundleGuid)
```

<a id="sym-1150414"></a>

## FWorldPartitionEditorModule::GetActiveLevelViewportCameraInfo

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 488 · function

```
bool FWorldPartitionEditorModule::GetActiveLevelViewportCameraInfo(FVector & CameraLocation,FRotator & CameraRotation)
```

AST · строки 488–505

```
490 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
491 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
492 Если (LevelEditor.IsValid())
494   Объявляет — TSharedPtr<SLevelViewport> LevelViewport = LevelEditor->GetActiveViewportInterface();
495   Если (LevelViewport.IsValid())
497     Объявляет — const FLevelEditorViewportClient& LevelViewportClient = LevelViewport->GetLevelViewportClient();
498     Записывает в CameraLocation значение LevelViewportClient.GetViewLocation()
499     Записывает в CameraRotation значение LevelViewportClient.GetViewRotation()
500     Возвращает true
504 Возвращает false
```

<a id="sym-1150415"></a>

## FWorldPartitionEditorModule::GetPlacementGridSize

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 507 · function

```
int32 FWorldPartitionEditorModule::GetPlacementGridSize() const
```

AST · строки 507–511

```
510 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetInstancedFoliageGridSize()
```

<a id="sym-1150416"></a>

## FWorldPartitionEditorModule::GetInstancedFoliageGridSize

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 513 · function

```
int32 FWorldPartitionEditorModule::GetInstancedFoliageGridSize() const
```

AST · строки 513–516

```
515 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetInstancedFoliageGridSize()
```

<a id="sym-1150417"></a>

## FWorldPartitionEditorModule::GetMinimapLowQualityWorldUnitsPerPixelThreshold

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 518 · function

```
int32 FWorldPartitionEditorModule::GetMinimapLowQualityWorldUnitsPerPixelThreshold() const
```

AST · строки 518–521

```
520 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetMinimapLowQualityWorldUnitsPerPixelThreshold()
```

<a id="sym-1150418"></a>

## FWorldPartitionEditorModule::GetEnableLoadingInEditor

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 523 · function

```
bool FWorldPartitionEditorModule::GetEnableLoadingInEditor() const
```

AST · строки 523–526

```
525 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetEnableLoadingInEditor()
```

<a id="sym-1150419"></a>

## FWorldPartitionEditorModule::SetEnableLoadingInEditor

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 528 · function

```
void FWorldPartitionEditorModule::SetEnableLoadingInEditor(bool bInEnableLoadingInEditor)
```

AST · строки 528–531

```
530 Вызывает GetMutableDefault<UWorldPartitionEditorSettings>()->SetEnableLoadingInEditor(bInEnableLoadingInEditor)
```

<a id="sym-1150420"></a>

## FWorldPartitionEditorModule::GetEnableStreamingGenerationLogOnPIE

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 533 · function

```
bool FWorldPartitionEditorModule::GetEnableStreamingGenerationLogOnPIE() const
```

AST · строки 533–536

```
535 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetEnableStreamingGenerationLogOnPIE()
```

<a id="sym-1150421"></a>

## FWorldPartitionEditorModule::SetEnableStreamingGenerationLogOnPIE

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 538 · function

```
void FWorldPartitionEditorModule::SetEnableStreamingGenerationLogOnPIE(bool bEnableStreamingGenerationLogOnPIE)
```

AST · строки 538–541

```
540 Вызывает GetMutableDefault<UWorldPartitionEditorSettings>()->SetEnableStreamingGenerationLogOnPIE(bEnableStreamingGenerationLogOnPIE)
```

<a id="sym-1150422"></a>

## FWorldPartitionEditorModule::GetDisablePIE

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 543 · function

```
bool FWorldPartitionEditorModule::GetDisablePIE() const
```

AST · строки 543–546

```
545 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetDisablePIE()
```

<a id="sym-1150423"></a>

## FWorldPartitionEditorModule::SetDisablePIE

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 548 · function

```
void FWorldPartitionEditorModule::SetDisablePIE(bool bInDisablePIE)
```

AST · строки 548–551

```
550 Вызывает GetMutableDefault<UWorldPartitionEditorSettings>()->SetDisablePIE(bInDisablePIE)
```

<a id="sym-1150424"></a>

## FWorldPartitionEditorModule::GetDisableBugIt

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 553 · function

```
bool FWorldPartitionEditorModule::GetDisableBugIt() const
```

AST · строки 553–556

```
555 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetDisableBugIt()
```

<a id="sym-1150425"></a>

## FWorldPartitionEditorModule::SetDisableBugIt

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 558 · function

```
void FWorldPartitionEditorModule::SetDisableBugIt(bool bInDisableBugIt)
```

AST · строки 558–561

```
560 Вызывает GetMutableDefault<UWorldPartitionEditorSettings>()->SetDisableBugIt(bInDisableBugIt)
```

<a id="sym-1150426"></a>

## FWorldPartitionEditorModule::GetAdvancedMode

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 563 · function

```
bool FWorldPartitionEditorModule::GetAdvancedMode() const
```

AST · строки 563–566

```
565 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetAdvancedMode()
```

<a id="sym-1150427"></a>

## FWorldPartitionEditorModule::SetAdvancedMode

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 568 · function

```
void FWorldPartitionEditorModule::SetAdvancedMode(bool bInAdvancedMode)
```

AST · строки 568–571

```
570 Вызывает GetMutableDefault<UWorldPartitionEditorSettings>()->SetAdvancedMode(bInAdvancedMode)
```

<a id="sym-1150428"></a>

## FWorldPartitionEditorModule::GetRequireExplicitHLODLayerPartitionAssignation

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 573 · function

```
bool FWorldPartitionEditorModule::GetRequireExplicitHLODLayerPartitionAssignation() const
```

AST · строки 573–576

```
575 Возвращает bRequireExplicitHLODLayerPartitionAssignation
```

<a id="sym-1150429"></a>

## FWorldPartitionEditorModule::SetRequireExplicitHLODLayerPartitionAssignation

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 578 · function

```
void FWorldPartitionEditorModule::SetRequireExplicitHLODLayerPartitionAssignation(bool bInRequireExplicitHLODLayerPartitionAssignation)
```

Выполняет присваивание bRequireExplicitHLODLayerPartitionAssignation из bInRequireExplicitHLODLayerPartitionAssignation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–581

```
580 Записывает в bRequireExplicitHLODLayerPartitionAssignation значение bInRequireExplicitHLODLayerPartitionAssignation
```

<a id="sym-1150430"></a>

## FWorldPartitionEditorModule::GetShowHLODsInEditor

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 583 · function

```
bool FWorldPartitionEditorModule::GetShowHLODsInEditor() const
```

AST · строки 583–586

```
585 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetShowHLODsInEditor()
```

<a id="sym-1150431"></a>

## FWorldPartitionEditorModule::SetShowHLODsInEditor

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 588 · function

```
void FWorldPartitionEditorModule::SetShowHLODsInEditor(bool bInShowHLODsInEditor)
```

AST · строки 588–591

```
590 Вызывает GetMutableDefault<UWorldPartitionEditorSettings>()->SetShowHLODsInEditor(bInShowHLODsInEditor)
```

<a id="sym-1150432"></a>

## FWorldPartitionEditorModule::GetShowHLODsOverLoadedRegions

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 593 · function

```
bool FWorldPartitionEditorModule::GetShowHLODsOverLoadedRegions() const
```

AST · строки 593–596

```
595 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetShowHLODsOverLoadedRegions()
```

<a id="sym-1150433"></a>

## FWorldPartitionEditorModule::SetShowHLODsOverLoadedRegions

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 598 · function

```
void FWorldPartitionEditorModule::SetShowHLODsOverLoadedRegions(bool bInShowHLODsOverLoadedRegions)
```

AST · строки 598–601

```
600 Вызывает GetMutableDefault<UWorldPartitionEditorSettings>()->SetShowHLODsOverLoadedRegions(bInShowHLODsOverLoadedRegions)
```

<a id="sym-1150434"></a>

## FWorldPartitionEditorModule::GetHLODInEditorMinDrawDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 603 · function

```
double FWorldPartitionEditorModule::GetHLODInEditorMinDrawDistance() const
```

AST · строки 603–606

```
605 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetHLODMinDrawDistance()
```

<a id="sym-1150435"></a>

## FWorldPartitionEditorModule::SetHLODInEditorMinDrawDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 608 · function

```
void FWorldPartitionEditorModule::SetHLODInEditorMinDrawDistance(double InMinDrawDistance)
```

AST · строки 608–611

```
610 Вызывает GetMutableDefault<UWorldPartitionEditorSettings>()->SetHLODMinDrawDistance(InMinDrawDistance)
```

<a id="sym-1150436"></a>

## FWorldPartitionEditorModule::GetHLODInEditorMaxDrawDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 613 · function

```
double FWorldPartitionEditorModule::GetHLODInEditorMaxDrawDistance() const
```

AST · строки 613–616

```
615 Возвращает GetDefault<UWorldPartitionEditorSettings>()->GetHLODMaxDrawDistance()
```

<a id="sym-1150437"></a>

## FWorldPartitionEditorModule::SetHLODInEditorMaxDrawDistance

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 618 · function

```
void FWorldPartitionEditorModule::SetHLODInEditorMaxDrawDistance(double InMaxDrawDistance)
```

AST · строки 618–621

```
620 Вызывает GetMutableDefault<UWorldPartitionEditorSettings>()->SetHLODMaxDrawDistance(InMaxDrawDistance)
```

<a id="sym-1150438"></a>

## FWorldPartitionEditorModule::IsHLODInEditorAllowed

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 623 · function

```
bool FWorldPartitionEditorModule::IsHLODInEditorAllowed(UWorld * InWorld,FText * OutDisallowedReason) const
```

AST · строки 623–658

```
625 Объявляет — auto SetDissallowedReason = [OutDisallowedReason](const FText& DisallowedReason) { if (OutDisallowedReason) { *OutDisallowedReason = DisallowedReason; } };
633 Если (!InWorld)
635   Вызывает SetDissallowedReason(LOCTEXT("HLODInEditor_InvalidWorld", "Invalid world"))
636   Возвращает false
639 Если (!InWorld->IsPartitionedWorld())
641   Вызывает SetDissallowedReason(LOCTEXT("HLODInEditor_NoWorldPartition", "World is non partitioned"))
642   Возвращает false
645 Если (!InWorld->GetWorldPartition()->IsStreamingEnabledInEditor())
647   Вызывает SetDissallowedReason(LOCTEXT("HLODInEditor_StreamingDisabled", "Streaming is disabled for this world"))
648   Возвращает false
651 Если (!InWorld->GetWorldPartition()->IsHLODsInEditorAllowed())
653   Вызывает SetDissallowedReason(LOCTEXT("HLODInEditor_HLODsInEditorDisallowed", "HLOD in editor is disabled for this world"))
654   Возвращает false
657 Возвращает true
```

<a id="sym-1150439"></a>

## FWorldPartitionEditorModule::IsHLODInEditorAllowed::__anonf7ce24dd0b02

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 626 · function

```
FWorldPartitionEditorModule::IsHLODInEditorAllowed::__anonf7ce24dd0b02(const FText& DisallowedReason)
```

Лямбда AST · строки 626–631

```
625 Захват лямбды — [OutDisallowedReason]
627 Если (OutDisallowedReason)
629   Записывает в *OutDisallowedReason значение DisallowedReason
```

<a id="sym-1150440"></a>

## FWorldPartitionEditorModule::WriteHLODStats

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 660 · function

```
bool FWorldPartitionEditorModule::WriteHLODStats(const FWriteHLODStatsParams & Params) const
```

Возвращает результат UWorldPartitionHLODEditorSubsystem::WriteHLODStats с аргументами Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает UWorldPartitionHLODEditorSubsystem::WriteHLODStats(Params)
```

<a id="sym-1150441"></a>

## FWorldPartitionEditorModule::OnConvertMap

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 665 · function

```
void FWorldPartitionEditorModule::OnConvertMap()
```

AST · строки 665–683

```
667 Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
669 Объявляет — FOpenAssetDialogConfig Config;
670 Записывает в Config.bAllowMultipleSelection значение false
671 Объявляет — FString OutPathName;
672 Если (FPackageName::TryConvertFilenameToLongPackageName(FEditorDirectories::Get().GetLastDirectory(ELastDirectory::LEVEL), OutPathName))
674   Записывает в Config.DefaultPath значение OutPathName
676 Вызывает Config.AssetClassNames.Add(UWorld::StaticClass()->GetClassPathName())
678 Объявляет — TArray<FAssetData> Assets = ContentBrowserSingleton.CreateModalOpenAssetDialog(Config);
679 Если (Assets.Num() == 1)
681   Вызывает ConvertMap(Assets[0].PackageName.ToString())
```

<a id="sym-1150442"></a>

## AskSaveDirtyPackages

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 685 · function

```
bool AskSaveDirtyPackages(const bool bSaveContentPackages)
```

AST · строки 685–694

```
688 Объявляет — const bool bPromptUserToSave = true;
689 Объявляет — const bool bSaveMapPackages = true;
690 Объявляет — const bool bFastSave = false;
691 Объявляет — const bool bNotifyNoPackagesSaved = false;
692 Объявляет — const bool bCanBeDeclined = false;
693 Возвращает FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined)
```

<a id="sym-1150443"></a>

## UnloadCurrentMap

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 696 · function

```
bool UnloadCurrentMap(FString & MapPackageName)
```

AST · строки 696–713

```
698 Объявляет — UPackage* WorldPackage = FindPackage(nullptr, *MapPackageName);
701 Если (WorldPackage)
703   Записывает в MapPackageName значение WorldPackage->GetLoadedPath().GetPackageName()
707 Если (!UEditorLoadingAndSavingUtils::NewBlankMap(/*bSaveExistingMap*/false))
709   Возвращает false
712 Возвращает true
```

<a id="sym-1150444"></a>

## RescanAssets

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 715 · function

```
void RescanAssets(const FString & MapToScan)
```

AST · строки 715–729

```
718 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::Get().LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
719 Вызывает DirectoryWatcherModule.Get()->Tick(-1.0f)
722 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
723 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
725 Объявляет — TArray<FString> ExternalObjectsPaths = ULevel::GetExternalObjectsPaths(MapToScan);
727 Вызывает AssetRegistry.ScanModifiedAssetFiles({ MapToScan })
728 Вызывает AssetRegistry.ScanPathsSynchronous(ExternalObjectsPaths, true)
```

<a id="sym-1150445"></a>

## LoadMap

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 731 · function

```
void LoadMap(const FString & MapToLoad)
```

AST · строки 731–740

```
733 Вызывает FEditorFileUtils::LoadMap(MapToLoad)
735 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
736 Если (!World || World->GetPackage()->GetLoadedPath().GetPackageName() != MapToLoad)
738   Вызывает UE_LOGF(LogWorldPartitionEditor, Error, "Failed to reopen world.")
```

<a id="sym-1150446"></a>

## FWorldPartitionEditorModule::RunCommandletAsExternalProcess

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 742 · function

```
void FWorldPartitionEditorModule::RunCommandletAsExternalProcess(const FString & InCommandletArgs,const FText & InOperationDescription,int32 & OutResult,bool & bOutCancelled)
```

AST · строки 742–861

```
744 Записывает в OutResult значение 0
745 Записывает в bOutCancelled значение false
747 Объявляет — FProcHandle ProcessHandle;
749 Объявляет — FScopedSlowTask SlowTask(1.0f, InOperationDescription);
750 Вызывает SlowTask.MakeDialog(true)
752 Объявляет — void* ReadPipe = nullptr;
753 Объявляет — void* WritePipe = nullptr;
754 Вызывает verify(FPlatformProcess::CreatePipe(ReadPipe, WritePipe))
756 Объявляет — FString CurrentExecutableName = FPlatformProcess::ExecutablePath();
759 Объявляет — FString ProjectPath = FPaths::IsProjectFilePathSet() ? FPaths::GetProjectFilePath() : FApp::GetProjectName();
762 Объявляет — FString LogFilePrefix = TEXT("Commandlet");
763 Если (!FParse::Value(*InCommandletArgs, TEXT("Builder="), LogFilePrefix))
765   Вызывает FParse::Value(*InCommandletArgs, TEXT("Run="), LogFilePrefix)
767 Объявляет — const FString TimeStamp = FString::Printf(TEXT("-%08x-%s"), FPlatformProcess::GetCurrentProcessId(), *FDateTime::Now().ToIso8601().Replace(TEXT(":"), TEXT(".")));
768 Объявляет — const FString RelLogFilePath = FPaths::ProjectLogDir() / TEXT("WorldPartition") / LogFilePrefix + TimeStamp + TEXT(".log");
769 Объявляет — const FString AbsLogFilePath = FPaths::ConvertRelativePathToFull(RelLogFilePath);
771 Объявляет — TArray<FString> CommandletArgsArray;
772 Вызывает CommandletArgsArray.Add(TEXT("\"") + ProjectPath + TEXT('"'))
773 Вызывает CommandletArgsArray.Add(TEXT("-BaseDir=\"") + FString(FPlatformProcess::BaseDir()) + TEXT('"'))
774 Вызывает CommandletArgsArray.Add(TEXT("-Unattended"))
775 Вызывает CommandletArgsArray.Add(TEXT("-RunningFromUnrealEd"))
776 Вызывает CommandletArgsArray.Add(TEXT("-AbsLog=\"") + AbsLogFilePath + TEXT('"'))
777 Вызывает CommandletArgsArray.Add(InCommandletArgs)
779 Вызывает OnExecuteCommandletEvent.Broadcast(CommandletArgsArray)
781 Объявляет — FString Arguments;
782 Перебор — for (const FString& AdditionalArg : CommandletArgsArray)
784   Обновляет Arguments операцией += с " "
785   Обновляет Arguments операцией += с AdditionalArg
788 Вызывает UE_LOGF(LogWorldPartitionEditor, Display, "Running commandlet: %ls %ls", *CurrentExecutableName, *Arguments)
790 Объявляет — uint32 ProcessID;
791 Объявляет — const bool bLaunchDetached = false;
792 Объявляет — const bool bLaunchHidden = true;
793 Объявляет — const bool bLaunchReallyHidden = true;
794 Записывает в ProcessHandle значение FPlatformProcess::CreateProc(*CurrentExecutableName, *Arguments, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, 0, nullptr, WritePipe)
796 Цикл с условием — while (FPlatformProcess::IsProcRunning(ProcessHandle))
798   Если (SlowTask.ShouldCancel() || GEditor->GetMapBuildCancelled())
800     Записывает в bOutCancelled значение true
801     Вызывает FPlatformProcess::TerminateProc(ProcessHandle)
802     Выходит из ближайшего цикла или switch — break;
805   Объявляет — FString LogString = FPlatformProcess::ReadPipe(ReadPipe);
808   Объявляет — const FRegexPattern LogProgressPattern(TEXT("Display:\\s\\[([0-9]+)\\s\\/\\s([0-9]+)\\]\\s(.+)?(?=\\.{3}$)"));
809   Объявляет — FRegexMatcher Regex(LogProgressPattern, *LogString);
810   Цикл с условием — while (Regex.FindNext())
813     Записывает в SlowTask.CompletedWork значение FCString::Atoi(*Regex.GetCaptureGroup(1))
814     Записывает в SlowTask.TotalAmountOfWork значение FCString::Atoi(*Regex.GetCaptureGroup(2))
815     Записывает в SlowTask.DefaultMessage значение FText::FromString(Regex.GetCaptureGroup(3))
818   Вызывает SlowTask.EnterProgressFrame(0)
819   Вызывает FPlatformProcess::Sleep(0.1f)
822 Вызывает FPlatformProcess::GetProcReturnCode(ProcessHandle, &OutResult)
823 Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
825 Если (OutResult == 0)
827   Вызывает UE_LOGF(LogWorldPartitionEditor, Display, "Commandlet executed successfully.")
828   Вызывает UE_LOGF(LogWorldPartitionEditor, Display, "Detailed output can be found in %ls", *AbsLogFilePath)
830 Иначе
832   Вызывает UE_LOGF(LogWorldPartitionEditor, Error, "#### Commandlet Failed ####")
833   Вызывает UE_LOGF(LogWorldPartitionEditor, Error, "%ls %ls", *CurrentExecutableName, *Arguments)
834   Вызывает UE_LOGF(LogWorldPartitionEditor, Error, "Return Code: %i", OutResult)
836   Вызывает UE_LOGF(LogWorldPartitionEditor, Error, "#### BEGIN COMMANDLET OUTPUT (from %ls) ####", *AbsLogFilePath)
838   Объявляет — TArray<FString> OutputLines;
839   Вызывает FFileHelper::LoadFileToStringArray(OutputLines, *AbsLogFilePath)
840   Перебор — for (const FString& OutputLine : OutputLines)
842     Объявляет — const FRegexPattern LogCategoryVerbosityPattern(TEXT("^(?:\\[.*\\])?\\w*:\\s(\\w*):\\s"));
843     Объявляет — FRegexMatcher Regex(LogCategoryVerbosityPattern, *OutputLine);
844     Если (Regex.FindNext())
846       Объявляет — FString VerbosityString = Regex.GetCaptureGroup(1);
847       Объявляет — ELogVerbosity::Type Verbosity = ParseLogVerbosityFromString(VerbosityString);
848       Выбор ветви — switch (Verbosity)
850         Ветка ELogVerbosity::Display
850           Вызывает UE_LOGF(LogWorldPartitionEditor, Display, "#### COMMANDLET OUTPUT >> %ls", *OutputLine)
850           Выходит из ближайшего цикла или switch — break;
851         Ветка ELogVerbosity::Warning
851           Вызывает UE_LOGF(LogWorldPartitionEditor, Warning, "#### COMMANDLET OUTPUT >> %ls", *OutputLine)
851           Выходит из ближайшего цикла или switch — break;
852         Ветка ELogVerbosity::Error
852           Вызывает UE_LOGF(LogWorldPartitionEditor, Error, "  #### COMMANDLET OUTPUT >> %ls", *OutputLine)
852           Выходит из ближайшего цикла или switch — break;
853         Ветка ELogVerbosity::Fatal
853           Вызывает UE_LOGF(LogWorldPartitionEditor, Error, "  #### COMMANDLET OUTPUT >> %ls", *OutputLine)
853           Выходит из ближайшего цикла или switch — break;
854         Ветка default
854           Выходит из ближайшего цикла или switch — break;
859   Вызывает UE_LOGF(LogWorldPartitionEditor, Error, "#### END COMMANDLET OUTPUT ####")
```

<a id="sym-1150447"></a>

## FWorldPartitionEditorModule::ConvertMap

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 863 · function

```
bool FWorldPartitionEditorModule::ConvertMap(const FString & InLongPackageName)
```

AST · строки 863–946

```
865 Если (ULevel::GetIsLevelPartitionedFromPackage(FName(*InLongPackageName)))
867   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ConvertMapMsg", "Map is already using World Partition"))
868   Возвращает true
871 Объявляет — UWorldPartitionConvertOptions* DefaultConvertOptions = GetMutableDefault<UWorldPartitionConvertOptions>();
872 Записывает в DefaultConvertOptions->CommandletClass значение GetDefault<UWorldPartitionEditorSettings>()->GetCommandletClass()
873 Записывает в DefaultConvertOptions->bInPlace значение false
874 Записывает в DefaultConvertOptions->bSkipStableGUIDValidation значение false
875 Записывает в DefaultConvertOptions->LongPackageName значение InLongPackageName
877 Объявляет — TSharedPtr<SWindow> DlgWindow = SNew(SWindow) .Title(LOCTEXT("ConvertWindowTitle", "Convert Settings")) .ClientSize(SWorldPartitionConvertDialog::DEFAULT_WINDOW_SIZE) .SizingRule(ESizingRule::UserSized) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::FixedSize);
886 Объявляет — TSharedRef<SWorldPartitionConvertDialog> ConvertDialog = SNew(SWorldPartitionConvertDialog) .ParentWindow(DlgWindow) .ConvertOptions(DefaultConvertOptions);
891 Вызывает DlgWindow->SetContent(ConvertDialog)
893 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
894 Вызывает FSlateApplication::Get().AddModalWindow(DlgWindow.ToSharedRef(), MainFrameModule.GetParentWindow())
896 Если (ConvertDialog->ClickedOk())
899   Если (!AskSaveDirtyPackages(/*bAskSaveContentPackages=*/false))
901     Возвращает false
904   Если (!UnloadCurrentMap(DefaultConvertOptions->LongPackageName))
906     Возвращает false
909   Объявляет — const FString CommandletArgs = *DefaultConvertOptions->ToCommandletArgs();
910   Объявляет — const FText OperationDescription = LOCTEXT("ConvertProgress", "Converting map to world partition...");
912   Объявляет — int32 Result;
913   Объявляет — bool bCancelled;
914   Вызывает RunCommandletAsExternalProcess(CommandletArgs, OperationDescription, Result, bCancelled)
915   Если (!bCancelled && Result == 0)
917     Ветка препроцессора — #if PLATFORM_DESKTOP
918       Если (DefaultConvertOptions->bGenerateIni)
920         Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(DefaultConvertOptions->LongPackageName);
921         Объявляет — const FString PackageDirectory = FPaths::ConvertRelativePathToFull(FPaths::GetPath(PackageFilename));
922         Вызывает FPlatformProcess::ExploreFolder(*PackageDirectory)
926     Объявляет — FString MapToLoad = DefaultConvertOptions->LongPackageName;
927     Если (!DefaultConvertOptions->bInPlace)
929       Обновляет MapToLoad операцией += с UWorldPartitionConvertCommandlet::GetConversionSuffix(DefaultConvertOptions->bOnlyMergeSubLevels)
932     Вызывает RescanAssets(MapToLoad)
933     Вызывает LoadMap(MapToLoad)
935   Иначе
935     Если (bCancelled)
937       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ConvertMapCancelled", "Conversion cancelled!"))
939     Иначе
939       Если (Result != 0)
941         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ConvertMapFailed", "Conversion failed! See log for details."))
945 Возвращает false
```

<a id="sym-1150448"></a>

## IWorldPartitionEditorModule::RunBuilder

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 948 · function

```
bool IWorldPartitionEditorModule::RunBuilder(TSubclassOf<UWorldPartitionBuilder> InWorldPartitionBuilder,UWorld * InWorld)
```

AST · строки 948–954

```
950 Объявляет — FRunBuilderParams Params;
951 Записывает в Params.BuilderClass значение InWorldPartitionBuilder
952 Записывает в Params.World значение InWorld
953 Возвращает RunBuilder(Params)
```

<a id="sym-1150449"></a>

## FWorldPartitionEditorModule::RunBuilder

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 956 · function

```
bool FWorldPartitionEditorModule::RunBuilder(const FRunBuilderParams & InParams)
```

AST · строки 956–976

```
960 Если (InParams.BuilderClass == UWorldPartitionHLODsBuilder::StaticClass())
962   Возвращает BuildHLODs(InParams)
965 Если (InParams.BuilderClass == UWorldPartitionMiniMapBuilder::StaticClass())
967   Возвращает BuildMinimap(InParams)
970 Если (InParams.BuilderClass == UWorldPartitionLandscapeSplineMeshesBuilder::StaticClass())
972   Возвращает BuildLandscapeSplineMeshes(InParams.World)
975 Возвращает Build(InParams)
```

<a id="sym-1150450"></a>

## FWorldPartitionEditorModule::BuildHLODs

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 978 · function

```
bool FWorldPartitionEditorModule::BuildHLODs(const FRunBuilderParams & InParams)
```

AST · строки 978–1008

```
980 Объявляет — TSharedPtr<SWindow> DlgWindow = SNew(SWindow) .Title(LOCTEXT("BuildHLODsWindowTitle", "Build HLODs")) .ClientSize(SWorldPartitionBuildHLODsDialog::DEFAULT_WINDOW_SIZE) .SizingRule(ESizingRule::UserSized) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::FixedSize);
989 Объявляет — TSharedRef<SWorldPartitionBuildHLODsDialog> BuildHLODsDialog = SNew(SWorldPartitionBuildHLODsDialog) .ParentWindow(DlgWindow);
993 Вызывает DlgWindow->SetContent(BuildHLODsDialog)
995 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
996 Вызывает FSlateApplication::Get().AddModalWindow(DlgWindow.ToSharedRef(), MainFrameModule.GetParentWindow())
998 Если (BuildHLODsDialog->GetDialogResult() != SWorldPartitionBuildHLODsDialog::DialogResult::Cancel)
1000   Объявляет — FRunBuilderParams ParamsCopy(InParams);
1001   Записывает в ParamsCopy.ExtraArgs значение BuildHLODsDialog->GetDialogResult() == SWorldPartitionBuildHLODsDialog::DialogResult::BuildHLODs ? "-SetupHLODs -BuildHLODs -AllowCommandletRendering" : "-DeleteHLODs"
1002   Записывает в ParamsCopy.OperationDescription значение LOCTEXT("HLODBuildProgress", "Building HLODs...")
1004   Возвращает Build(ParamsCopy)
1007 Возвращает false
```

<a id="sym-1150451"></a>

## FWorldPartitionEditorModule::BuildMinimap

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1011 · function

```
bool FWorldPartitionEditorModule::BuildMinimap(const FRunBuilderParams & InParams)
```

AST · строки 1011–1017

```
1013 Объявляет — FRunBuilderParams ParamsCopy(InParams);
1014 Записывает в ParamsCopy.ExtraArgs значение "-AllowCommandletRendering"
1015 Записывает в ParamsCopy.OperationDescription значение LOCTEXT("MinimapBuildProgress", "Building minimap...")
1016 Возвращает Build(ParamsCopy)
```

<a id="sym-1150452"></a>

## FWorldPartitionEditorModule::Build

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1019 · function

```
bool FWorldPartitionEditorModule::Build(const FRunBuilderParams & InParams)
```

AST · строки 1019–1084

```
1021 Объявляет — FRunBuilderParams ParamsCopy(InParams);
1022 Вызывает OnPreExecuteCommandletEvent.Broadcast(ParamsCopy)
1024 Объявляет — UWorld* World = ParamsCopy.World;
1025 Объявляет — UPackage* WorldPackage = World->GetPackage();
1028 Если (!AskSaveDirtyPackages(/*bAskSaveContentPackages=*/true))
1030   Возвращает false
1034 Если (WorldPackage->HasAnyPackageFlags(PKG_NewlyCreated))
1036   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NewMap", "New world must be saved before performing this operation."))
1037   Возвращает false
1041 Объявляет — FString WorldPackageName = WorldPackage->GetName();
1042 Если (!UnloadCurrentMap(WorldPackageName))
1044   Возвращает false
1048 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllAssetEditors()
1050 Объявляет — TStringBuilder<512> CommandletArgsBuilder;
1051 Вызывает CommandletArgsBuilder.Append(WorldPackageName)
1052 Вызывает CommandletArgsBuilder.Append(" -run=WorldPartitionBuilderCommandlet -Builder=")
1053 Вызывает CommandletArgsBuilder.Append(ParamsCopy.BuilderClass->GetName())
1055 Если (!ParamsCopy.ExtraArgs.IsEmpty())
1057   Вызывает CommandletArgsBuilder.Append(" ")
1058   Вызывает CommandletArgsBuilder.Append(ParamsCopy.ExtraArgs)
1061 Объявляет — const FText OperationDescription = ParamsCopy.OperationDescription.IsEmptyOrWhitespace() ? LOCTEXT("BuildProgress", "Building...") : ParamsCopy.OperationDescription;
1063 Объявляет — int32 Result;
1064 Объявляет — bool bCancelled;
1066 Объявляет — FString CommandletArgs(CommandletArgsBuilder.ToString());
1067 Вызывает RunCommandletAsExternalProcess(CommandletArgs, OperationDescription, Result, bCancelled)
1069 Вызывает RescanAssets(WorldPackageName)
1070 Вызывает LoadMap(WorldPackageName)
1072 Если (bCancelled)
1074   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("BuildCancelled", "Build cancelled!"))
1076 Иначе
1076   Если (Result != 0)
1078     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("BuildFailed", "Build failed! See log for details."))
1081 Вызывает OnPostExecuteCommandletEvent.Broadcast()
1083 Возвращает !bCancelled && Result == 0
```

<a id="sym-1150453"></a>

## FWorldPartitionEditorModule::BuildLandscapeSplineMeshes

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1086 · function

```
bool FWorldPartitionEditorModule::BuildLandscapeSplineMeshes(UWorld * InWorld)
```

AST · строки 1086–1094

```
1088 Если (!UWorldPartitionLandscapeSplineMeshesBuilder::RunOnInitializedWorld(InWorld))
1090   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("LandscapeSplineMeshesBuildFailed", "Landscape Spline Meshes build failed! See log for details."))
1091   Возвращает false
1093 Возвращает true
```

<a id="sym-1150454"></a>

## FWorldPartitionEditorModule::SpawnWorldPartitionTab

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1096 · function

```
TSharedRef<SDockTab> FWorldPartitionEditorModule::SpawnWorldPartitionTab(const FSpawnTabArgs & Args)
```

AST · строки 1096–1107

```
1098 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .Label(NSLOCTEXT("LevelEditor", "WorldBrowserPartitionTabTitle", "World Partition")) [ CreateWorldPartitionEditor() ];
1105 Записывает в WorldPartitionTab значение NewTab
1106 Возвращает NewTab
```

<a id="sym-1150455"></a>

## FWorldPartitionEditorModule::SpawnContentBundleTab

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1109 · function

```
TSharedRef<SDockTab> FWorldPartitionEditorModule::SpawnContentBundleTab(const FSpawnTabArgs & Args)
```

AST · строки 1109–1120

```
1111 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .Label(NSLOCTEXT("LevelEditor", "ContentBundleTabTitle", "Content Bundles")) [ CreateContentBundleBrowser() ];
1118 Записывает в ContentBundleTab значение NewTab
1119 Возвращает NewTab
```

<a id="sym-1150456"></a>

## FWorldPartitionEditorModule::RegisterWorldPartitionTabs

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1122 · function

```
void FWorldPartitionEditorModule::RegisterWorldPartitionTabs(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 1122–1143

```
1124 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
1126 Объявляет — const FSlateIcon WorldPartitionIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.WorldPartition");
1128 Вызывает InTabManager->RegisterTabSpawner(WorldPartitionEditorTabId, FOnSpawnTab::CreateRaw(this, &FWorldPartitionEditorModule::SpawnWorldPartitionTab)) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "WorldPartitionEditor", "World Partition Editor")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "WorldPartitionEditorTooltipText", "Open the World Partition Editor.")) .SetGroup(MenuStructure.GetLevelEditorWorldPartitionCategory()) .SetIcon(WorldPartitionIcon)
1135 Объявляет — constexpr TCHAR PLACEHOLDER_ContentBundleIcon[] = TEXT("LevelEditor.Tabs.DataLayers");
1136 Объявляет — const FSlateIcon DataLayersIcon(FAppStyle::GetAppStyleSetName(), PLACEHOLDER_ContentBundleIcon);
1137 Вызывает InTabManager->RegisterTabSpawner(ContentBundleBrowserTabId, FOnSpawnTab::CreateRaw(this, &FWorldPartitionEditorModule::SpawnContentBundleTab)) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorContentBundleBrowser", "Content Bundles Outliner")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "LevelEditorContentBundleBrowserTooltipText", "Open the Content Bundles Outliner.")) .SetGroup(MenuStructure.GetLevelEditorWorldPartitionCategory()) .SetIcon(DataLayersIcon)
```

<a id="sym-1150457"></a>

## FWorldPartitionEditorModule::RegisterWorldPartitionLayout

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1145 · function

```
void FWorldPartitionEditorModule::RegisterWorldPartitionLayout(FLayoutExtender & Extender)
```

AST · строки 1145–1148

```
1147 Вызывает Extender.ExtendLayout(FTabId("LevelEditorSelectionDetails"), ELayoutExtensionPosition::After, FTabManager::FTab(WorldPartitionEditorTabId, ETabState::ClosedTab))
```

<a id="sym-1150458"></a>

## ShouldRepairWorldDataLayers

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1150 · function

```
bool ShouldRepairWorldDataLayers(UWorld * World)
```

AST · строки 1150–1162

```
1152 Объявляет — AWorldDataLayers* WorldDataLayers = World ? World->PersistentLevel->GetWorldDataLayers() : nullptr;
1153 Если (WorldDataLayers && WorldDataLayers->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated) && !World->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated) && !FPackageName::DoesPackageExist(WorldDataLayers->GetPackage()->GetName()) && FPackageName::DoesPackageExist(World->GetPackage()->GetName()))
1159   Возвращает true
1161 Возвращает false
```

<a id="sym-1150459"></a>

## FWorldPartitionEditorModule::HasErrors

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1164 · function

```
bool FWorldPartitionEditorModule::HasErrors(UWorld * World) const
```

AST · строки 1164–1188

```
1166 Если (UWorldPartition* const WorldPartition = World ? World->GetWorldPartition() : nullptr)
1168   Если (ShouldRepairWorldDataLayers(World))
1170     Возвращает true
1173   Объявляет — bool bHasErrors = false;
1175   Вызывает WorldPartition->ForEachActorDescContainerInstanceBreakable([&bHasErrors](UActorDescContainerInstance* ActorDescContainerInstance) { if (ActorDescContainerInstance->GetContainer()->HasInvalidActors()) { bHasErrors = true; } return !bHasErrors; })
1184   Возвращает bHasErrors
1187 Возвращает false
```

<a id="sym-1150460"></a>

## FWorldPartitionEditorModule::HasErrors::__anonf7ce24dd0c02

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1176 · function

```
FWorldPartitionEditorModule::HasErrors::__anonf7ce24dd0c02(UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 1176–1182

```
1175 Захват лямбды — [&bHasErrors]
1177 Если (ActorDescContainerInstance->GetContainer()->HasInvalidActors())
1179   Записывает в bHasErrors значение true
1181 Возвращает !bHasErrors
```

<a id="sym-1150461"></a>

## FWorldPartitionEditorModule::RepairErrors

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1190 · function

```
void FWorldPartitionEditorModule::RepairErrors(UWorld * World)
```

AST · строки 1190–1287

```
1192 Если (UWorldPartition* const WorldPartition = World ? World->GetWorldPartition() : nullptr)
1194   Если (ShouldRepairWorldDataLayers(World))
1196     Объявляет — TSet<UPackage*> PackagesToSave;
1197     Вызывает PackagesToSave.Add(World->PersistentLevel->GetWorldDataLayers()->GetPackage())
1198     Вызывает PackagesToSave.Add(World->GetPackage())
1199     Если (PackagesToSave.Num())
1201       Объявляет — FEditorFileUtils::FPromptForCheckoutAndSaveParams SaveParams;
1202       Записывает в SaveParams.bCheckDirty значение false
1203       Записывает в SaveParams.bPromptToSave значение false
1204       Записывает в SaveParams.bIsExplicitSave значение true
1205       Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave.Array(), SaveParams)
1209   Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
1210   Объявляет — ISourceControlProvider& SourceControlProvider = SourceControlModule.GetProvider();
1212   Объявляет — TArray<FAssetData> InvalidActorAssets;
1213   Вызывает WorldPartition->ForEachActorDescContainerInstance([&InvalidActorAssets](UActorDescContainerInstance* ActorDescContainerInstance) { for (const FAssetData& InvalidActor : ActorDescContainerInstance->GetContainer()->GetInvalidActors()) { InvalidActorAssets.Add(InvalidActor); } ActorDescContainerInstance->GetContainer()->ClearInvalidActors(); })
1222   Вызывает FlushAsyncLoading()
1224   Объявляет — TArray<FString> ActorFilesToDelete;
1225   Объявляет — TArray<FString> ActorFilesToRevert;
1227   Объявляет — FScopedSlowTask SlowTask(InvalidActorAssets.Num(), LOCTEXT("UpdatingSourceControlStatus", "Updating source control status..."));
1228   Вызывает SlowTask.MakeDialogDelayed(1.0f)
1230   Перебор — for (const FAssetData& InvalidActorAsset : InvalidActorAssets)
1232     Объявляет — FPackagePath PackagePath;
1233     Если (FPackagePath::TryFromPackageName(InvalidActorAsset.PackageName, PackagePath))
1235       Если (UPackage* ExistingPackage = FindObject<UPackage>(nullptr, *InvalidActorAsset.PackageName.ToString()))
1237         Вызывает ResetLoaders(ExistingPackage)
1240       Объявляет — const FString ActorFile = PackagePath.GetLocalFullPath();
1241       Объявляет — FSourceControlStatePtr SCState = SourceControlProvider.GetState(ActorFile, EStateCacheUsage::ForceUpdate);
1243       Если (SCState.IsValid() && SCState->IsSourceControlled())
1245         Если (SCState->IsAdded())
1247           Вызывает ActorFilesToRevert.Add(ActorFile)
1249         Иначе
1251           Если (SCState->IsCheckedOut())
1253             Вызывает ActorFilesToRevert.Add(ActorFile)
1256           Вызывает ActorFilesToDelete.Add(ActorFile)
1259       Иначе
1261         Вызывает IFileManager::Get().Delete(*ActorFile, false, true)
1265     Вызывает SlowTask.EnterProgressFrame(1)
1269   Если (ActorFilesToRevert.Num() || ActorFilesToDelete.Num())
1271     Объявляет — FScopedSlowTask SlowTask(ActorFilesToRevert.Num() + ActorFilesToDelete.Num(), LOCTEXT("DeletingFiles", "Deleting files..."));
1272     Вызывает SlowTask.MakeDialogDelayed(1.0f)
1274     Если (ActorFilesToRevert.Num())
1276       Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FRevert>(), ActorFilesToRevert)
1277       Вызывает SlowTask.EnterProgressFrame(ActorFilesToRevert.Num())
1280     Если (ActorFilesToDelete.Num())
1282       Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FDelete>(), ActorFilesToDelete)
1283       Вызывает SlowTask.EnterProgressFrame(ActorFilesToDelete.Num())
```

<a id="sym-1150462"></a>

## FWorldPartitionEditorModule::RepairErrors::__anonf7ce24dd0d02

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1214 · function

```
FWorldPartitionEditorModule::RepairErrors::__anonf7ce24dd0d02(UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 1214–1220

```
1213 Захват лямбды — [&InvalidActorAssets]
1215 Перебор — for (const FAssetData& InvalidActor : ActorDescContainerInstance->GetContainer()->GetInvalidActors())
1217   Вызывает InvalidActorAssets.Add(InvalidActor)
1219 Вызывает ActorDescContainerInstance->GetContainer()->ClearInvalidActors()
```

<a id="sym-1150463"></a>

## UWorldPartitionConvertOptions::ToCommandletArgs

Source/Editor/WorldPartitionEditor/Private/WorldPartitionEditorModule.cpp, строка 1289 · function

```
FString UWorldPartitionConvertOptions::ToCommandletArgs() const
```

AST · строки 1289–1335

```
1291 Объявляет — TStringBuilder<1024> CommandletArgsBuilder;
1292 Вызывает CommandletArgsBuilder.Appendf(TEXT("-run=%s %s -AllowCommandletRendering"), *CommandletClass->GetName(), *LongPackageName)
1294 Если (!bInPlace)
1296   Вызывает CommandletArgsBuilder.Append(TEXT(" -ConversionSuffix"))
1299 Если (bSkipStableGUIDValidation)
1301   Вызывает CommandletArgsBuilder.Append(TEXT(" -SkipStableGUIDValidation"))
1304 Если (bDeleteSourceLevels)
1306   Вызывает CommandletArgsBuilder.Append(TEXT(" -DeleteSourceLevels"))
1309 Если (bGenerateIni)
1311   Вызывает CommandletArgsBuilder.Append(TEXT(" -GenerateIni"))
1314 Если (bReportOnly)
1316   Вызывает CommandletArgsBuilder.Append(TEXT(" -ReportOnly"))
1319 Если (bVerbose)
1321   Вызывает CommandletArgsBuilder.Append(TEXT(" -Verbose"))
1324 Если (bOnlyMergeSubLevels)
1326   Вызывает CommandletArgsBuilder.Append(TEXT(" -OnlyMergeSubLevels"))
1329 Если (bSaveFoliageTypeToContentFolder)
1331   Вызывает CommandletArgsBuilder.Append(TEXT(" -FoliageTypePath=/Game/FoliageTypes"))
1334 Возвращает CommandletArgsBuilder.ToString()
```

<a id="sym-1150464"></a>

## UContentBundleEditorSubsystemModule::BeginDestroy

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 26 · function

```
void UContentBundleEditorSubsystemModule::BeginDestroy()
```

AST · строки 26–26

```
26 Вызывает check(!IsInitialize())
26 Вызывает Super::BeginDestroy()
```

<a id="sym-1150465"></a>

## UContentBundleEditorSubsystemModule::Initialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 29 · function

```
void UContentBundleEditorSubsystemModule::Initialize()
```

AST · строки 29–29

```
29 Вызывает DoInitialize()
29 Записывает в bIsInitialized значение true
```

<a id="sym-1150466"></a>

## UContentBundleEditorSubsystemModule::Deinitialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 30 · function

```
void UContentBundleEditorSubsystemModule::Deinitialize()
```

AST · строки 30–30

```
30 Записывает в bIsInitialized значение false
30 Вызывает DoDenitialize()
```

<a id="sym-1150467"></a>

## UContentBundleEditorSubsystemModule::IsInitialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 32 · function

```
bool UContentBundleEditorSubsystemModule::IsInitialize() const
```

AST · строки 32–32

```
32 Возвращает bIsInitialized
```

<a id="sym-1150468"></a>

## UContentBundleEditorSubsystemModule::GetSubsystem

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 34 · function

```
UContentBundleEditorSubsystem * UContentBundleEditorSubsystemModule::GetSubsystem() const
```

Возвращает результат GetOuterUContentBundleEditorSubsystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает GetOuterUContentBundleEditorSubsystem()
```

<a id="sym-1150469"></a>

## UContentBundleEditorSubsystemModule::DoInitialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 37 · function

```
void UContentBundleEditorSubsystemModule::DoInitialize()
```

Границы Ctags · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1150470"></a>

## UContentBundleEditorSubsystemModule::DoDenitialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 38 · function

```
void UContentBundleEditorSubsystemModule::DoDenitialize()
```

Границы Ctags · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1150471"></a>

## UContentBundleEditingSubmodule::OnExecuteActorEditorContextAction

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 63 · prototype

```
void UContentBundleEditingSubmodule::OnExecuteActorEditorContextAction(UWorld * InWorld,const EActorEditorContextAction & InType,AActor * InActor=nullptr)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149683)

Комментарий исходника

```
~ Begin IActorEditorContextClient interface
```

<a id="sym-1150472"></a>

## UContentBundleEditingSubmodule::CaptureActorEditorContextState

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 64 · prototype

```
void UContentBundleEditingSubmodule::CaptureActorEditorContextState(UWorld * InWorld,UActorEditorContextStateCollection * InStateCollection) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149684)

<a id="sym-1150473"></a>

## UContentBundleEditingSubmodule::RestoreActorEditorContextState

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 65 · prototype

```
void UContentBundleEditingSubmodule::RestoreActorEditorContextState(UWorld * InWorld,const UActorEditorContextStateCollection * InStateCollection)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149685)

<a id="sym-1150474"></a>

## UContentBundleEditingSubmodule::GetActorEditorContextDisplayInfo

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 66 · prototype

```
bool UContentBundleEditingSubmodule::GetActorEditorContextDisplayInfo(UWorld * InWorld,FActorEditorContextClientDisplayInfo & OutDiplayInfo) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149686)

<a id="sym-1150475"></a>

## UContentBundleEditingSubmodule::CanResetContext

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 67 · function

```
bool UContentBundleEditingSubmodule::CanResetContext(UWorld * InWorld) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-1150476"></a>

## UContentBundleEditingSubmodule::GetActorEditorContextWidget

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 68 · prototype

```
TSharedRef<SWidget> UContentBundleEditingSubmodule::GetActorEditorContextWidget(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149687)

<a id="sym-1150477"></a>

## UContentBundleEditingSubmodule::GetOnActorEditorContextClientChanged

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 69 · function

```
FOnActorEditorContextClientChanged & UContentBundleEditingSubmodule::GetOnActorEditorContextClientChanged()
```

Границы Ctags · строки 69–69

```
69 Возвращает ActorEditorContextClientChanged
```

<a id="sym-1150478"></a>

## UContentBundleEditingSubmodule::ActivateContentBundleEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 72 · prototype

```
bool UContentBundleEditingSubmodule::ActivateContentBundleEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149690)

<a id="sym-1150479"></a>

## UContentBundleEditingSubmodule::DeactivateContentBundleEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 73 · prototype

```
bool UContentBundleEditingSubmodule::DeactivateContentBundleEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149692)

<a id="sym-1150480"></a>

## UContentBundleEditingSubmodule::DeactivateCurrentContentBundleEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 74 · prototype

```
bool UContentBundleEditingSubmodule::DeactivateCurrentContentBundleEditing()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149691)

<a id="sym-1150481"></a>

## UContentBundleEditingSubmodule::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 75 · prototype

```
bool UContentBundleEditingSubmodule::IsEditingContentBundle() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149697)

<a id="sym-1150482"></a>

## UContentBundleEditingSubmodule::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 76 · prototype

```
bool UContentBundleEditingSubmodule::IsEditingContentBundle(const TSharedPtr<FContentBundleEditor> & ContentBundleEditor) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149698)

<a id="sym-1150483"></a>

## UContentBundleEditingSubmodule::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 77 · prototype

```
bool UContentBundleEditingSubmodule::IsEditingContentBundle(const FGuid & ContentBundleGuid) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149699)

<a id="sym-1150484"></a>

## UContentBundleEditingSubmodule::GetEditorContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 78 · prototype

```
TSharedPtr<FContentBundleEditor> UContentBundleEditingSubmodule::GetEditorContentBundle(const FGuid & ContentBundleGuid) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149700)

<a id="sym-1150485"></a>

## UContentBundleEditingSubmodule::DoInitialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 82 · prototype

```
void UContentBundleEditingSubmodule::DoInitialize()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149676)

Комментарий исходника

```
~ Begin UContentBundleEditorSubsystemModule interface
```

<a id="sym-1150486"></a>

## UContentBundleEditingSubmodule::DoDenitialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 83 · prototype

```
void UContentBundleEditingSubmodule::DoDenitialize()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149679)

<a id="sym-1150487"></a>

## UContentBundleEditingSubmodule::PushContentBundleEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 87 · prototype

```
void UContentBundleEditingSubmodule::PushContentBundleEditing(bool bDuplicateContext)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149695)

<a id="sym-1150488"></a>

## UContentBundleEditingSubmodule::PopContentBundleEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 88 · prototype

```
void UContentBundleEditingSubmodule::PopContentBundleEditing()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149696)

<a id="sym-1150489"></a>

## UContentBundleEditingSubmodule::StartEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 89 · prototype

```
void UContentBundleEditingSubmodule::StartEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149693)

<a id="sym-1150490"></a>

## UContentBundleEditingSubmodule::StopEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 90 · prototype

```
void UContentBundleEditingSubmodule::StopEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149694)

<a id="sym-1150491"></a>

## UContentBundleEditingSubmodule::ApplyContext

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 91 · prototype

```
void UContentBundleEditingSubmodule::ApplyContext(AActor * InActor)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149682)

<a id="sym-1150492"></a>

## UContentBundleEditingSubmodule::PreEditUndo

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 92 · prototype

```
void UContentBundleEditingSubmodule::PreEditUndo()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149680)

<a id="sym-1150493"></a>

## UContentBundleEditingSubmodule::PostEditUndo

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 93 · prototype

```
void UContentBundleEditingSubmodule::PostEditUndo()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149681)

<a id="sym-1150494"></a>

## UContentBundleEditorSubsystem::Get

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 113 · function

```
UContentBundleEditorSubsystem * UContentBundleEditorSubsystem::Get()
```

AST · строки 113–113

```
113 Возвращает StaticCast<UContentBundleEditorSubsystem*>(IContentBundleEditorSubsystemInterface::Get())
```

<a id="sym-1150495"></a>

## UContentBundleEditorSubsystem::UContentBundleEditorSubsystem

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 115 · function

```
UContentBundleEditorSubsystem::UContentBundleEditorSubsystem()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1150496"></a>

## UContentBundleEditorSubsystem::Initialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 118 · prototype

```
UE_API void UContentBundleEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149701)

Комментарий исходника

```
~ Begin UEditorSubsystem interface
```

<a id="sym-1150497"></a>

## UContentBundleEditorSubsystem::Deinitialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 119 · prototype

```
UE_API void UContentBundleEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149702)

<a id="sym-1150498"></a>

## UContentBundleEditorSubsystem::NotifyContentBundleAdded

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 123 · function

```
void UContentBundleEditorSubsystem::NotifyContentBundleAdded(const FContentBundleEditor * ContentBundle)
```

AST · строки 123–123

```
123 Вызывает OnContentBundleAdded().Broadcast(ContentBundle)
```

<a id="sym-1150499"></a>

## UContentBundleEditorSubsystem::NotifyContentBundleRemoved

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 124 · function

```
void UContentBundleEditorSubsystem::NotifyContentBundleRemoved(const FContentBundleEditor * ContentBundle)
```

AST · строки 124–124

```
124 Вызывает OnContentBundleRemoved().Broadcast(ContentBundle)
```

<a id="sym-1150500"></a>

## UContentBundleEditorSubsystem::NotifyContentBundleInjectedContent

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 125 · prototype

```
UE_API void UContentBundleEditorSubsystem::NotifyContentBundleInjectedContent(const FContentBundleEditor * ContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149704)

<a id="sym-1150501"></a>

## UContentBundleEditorSubsystem::NotifyContentBundleRemovedContent

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 126 · prototype

```
UE_API void UContentBundleEditorSubsystem::NotifyContentBundleRemovedContent(const FContentBundleEditor * ContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149705)

<a id="sym-1150502"></a>

## UContentBundleEditorSubsystem::NotifyContentBundleChanged

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 127 · function

```
void UContentBundleEditorSubsystem::NotifyContentBundleChanged(const FContentBundleEditor * ContentBundle)
```

AST · строки 127–127

```
127 Вызывает OnContentBundleChanged().Broadcast(ContentBundle)
```

<a id="sym-1150503"></a>

## UContentBundleEditorSubsystem::GetWorld

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 130 · prototype

```
UE_API UWorld * UContentBundleEditorSubsystem::GetWorld() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149703)

<a id="sym-1150504"></a>

## UContentBundleEditorSubsystem::GetEditingSubmodule

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 132 · function

```
UContentBundleEditingSubmodule * UContentBundleEditorSubsystem::GetEditingSubmodule()
```

AST · строки 132–132

```
132 Возвращает ContentBundleEditingSubModule
```

<a id="sym-1150505"></a>

## UContentBundleEditorSubsystem::GetEditorContentBundleForActor

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 134 · prototype

```
UE_API TSharedPtr<FContentBundleEditor> UContentBundleEditorSubsystem::GetEditorContentBundleForActor(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149706)

<a id="sym-1150506"></a>

## UContentBundleEditorSubsystem::GetEditorContentBundles

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 136 · prototype

```
UE_API TArray<TSharedPtr<FContentBundleEditor>> UContentBundleEditorSubsystem::GetEditorContentBundles()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149707)

<a id="sym-1150507"></a>

## UContentBundleEditorSubsystem::GetEditorContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 137 · prototype

```
UE_API TSharedPtr<FContentBundleEditor> UContentBundleEditorSubsystem::GetEditorContentBundle(const UContentBundleDescriptor * ContentBundleDescriptor) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149708)

<a id="sym-1150508"></a>

## UContentBundleEditorSubsystem::GetEditorContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 138 · prototype

```
UE_API TSharedPtr<FContentBundleEditor> UContentBundleEditorSubsystem::GetEditorContentBundle(const FGuid & ContentBundleGuid) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149709)

<a id="sym-1150509"></a>

## UContentBundleEditorSubsystem::SelectActors

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 140 · prototype

```
UE_API void UContentBundleEditorSubsystem::SelectActors(FContentBundleEditor & EditorContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149712)

<a id="sym-1150510"></a>

## UContentBundleEditorSubsystem::DeselectActors

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 141 · prototype

```
UE_API void UContentBundleEditorSubsystem::DeselectActors(FContentBundleEditor & EditorContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149713)

<a id="sym-1150511"></a>

## UContentBundleEditorSubsystem::ReferenceAllActors

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 143 · prototype

```
UE_API void UContentBundleEditorSubsystem::ReferenceAllActors(FContentBundleEditor & EditorContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149714)

<a id="sym-1150512"></a>

## UContentBundleEditorSubsystem::UnreferenceAllActors

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 144 · prototype

```
UE_API void UContentBundleEditorSubsystem::UnreferenceAllActors(FContentBundleEditor & EditorContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149715)

<a id="sym-1150513"></a>

## UContentBundleEditorSubsystem::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 146 · prototype

```
UE_API bool UContentBundleEditorSubsystem::IsEditingContentBundle() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149710)

<a id="sym-1150514"></a>

## UContentBundleEditorSubsystem::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 147 · prototype

```
UE_API bool UContentBundleEditorSubsystem::IsEditingContentBundle(const FGuid & ContentBundleGuid) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149711)

<a id="sym-1150515"></a>

## UContentBundleEditorSubsystem::ActivateContentBundleEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 148 · prototype

```
UE_API bool UContentBundleEditorSubsystem::ActivateContentBundleEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149716)

<a id="sym-1150516"></a>

## UContentBundleEditorSubsystem::DeactivateContentBundleEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 149 · prototype

```
UE_API bool UContentBundleEditorSubsystem::DeactivateContentBundleEditing(TSharedPtr<FContentBundleEditor> & ContentBundleEditor) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149717)

<a id="sym-1150517"></a>

## UContentBundleEditorSubsystem::DeactivateCurrentContentBundleEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 150 · prototype

```
UE_API bool UContentBundleEditorSubsystem::DeactivateCurrentContentBundleEditing() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149718)

<a id="sym-1150518"></a>

## UContentBundleEditorSubsystem::IsContentBundleEditingActivated

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 151 · prototype

```
UE_API bool UContentBundleEditorSubsystem::IsContentBundleEditingActivated(TSharedPtr<FContentBundleEditor> & ContentBundleEditor) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149719)

<a id="sym-1150519"></a>

## UContentBundleEditorSubsystem::PushContentBundleEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 153 · prototype

```
UE_API void UContentBundleEditorSubsystem::PushContentBundleEditing(bool bDuplicateContext)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149720)

<a id="sym-1150520"></a>

## UContentBundleEditorSubsystem::PopContentBundleEditing

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 154 · prototype

```
UE_API void UContentBundleEditorSubsystem::PopContentBundleEditing()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149721)

<a id="sym-1150521"></a>

## UContentBundleEditorSubsystem::OnGetLevelExternalActorsPaths

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 159 · prototype

```
void UContentBundleEditorSubsystem::OnGetLevelExternalActorsPaths(const FString & InLevelPackageName,const FString & InPackageShortName,TArray<FString> & OutExternalActorsPaths)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149723)

<a id="sym-1150522"></a>

## UContentBundleEditorSubsystem::SelectActorsInternal

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/ContentBundleEditorSubsystem.h, строка 161 · prototype

```
UE_API void UContentBundleEditorSubsystem::SelectActorsInternal(FContentBundleEditor & EditorContentBundle,bool bSelect)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149722)

<a id="sym-1150523"></a>

## FContentBundleOutlinerActorCountColumn::FContentBundleOutlinerActorCountColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.h, строка 16 · function

```
FContentBundleOutlinerActorCountColumn::FContentBundleOutlinerActorCountColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 16–16

```
16 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
16 Пустое тело функции.
```

<a id="sym-1150524"></a>

## FContentBundleOutlinerActorCountColumn::~FContentBundleOutlinerActorCountColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.h, строка 17 · prototype

```
FContentBundleOutlinerActorCountColumn::~FContentBundleOutlinerActorCountColumn()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1150525"></a>

## FContentBundleOutlinerActorCountColumn::GetID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.h, строка 18 · prototype

```
FName FContentBundleOutlinerActorCountColumn::GetID()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149725)

<a id="sym-1150526"></a>

## FContentBundleOutlinerActorCountColumn::GetColumnID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.h, строка 22 · function

```
FName FContentBundleOutlinerActorCountColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает GetID()
```

<a id="sym-1150527"></a>

## FContentBundleOutlinerActorCountColumn::ConstructHeaderRowColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.h, строка 23 · prototype

```
SHeaderRow::FColumn::FArguments FContentBundleOutlinerActorCountColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149726)

<a id="sym-1150528"></a>

## FContentBundleOutlinerActorCountColumn::ConstructRowWidget

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.h, строка 24 · prototype

```
const TSharedRef<SWidget> FContentBundleOutlinerActorCountColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149727)

<a id="sym-1150529"></a>

## FContentBundleOutlinerActorCountColumn::SupportsSorting

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleActorCountColumn.h, строка 25 · function

```
bool FContentBundleOutlinerActorCountColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1150530"></a>

## FContentBundleOutlinerClientColumn::FContentBundleOutlinerClientColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.h, строка 18 · function

```
FContentBundleOutlinerClientColumn::FContentBundleOutlinerClientColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 18–18

```
18 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
18 Пустое тело функции.
```

<a id="sym-1150531"></a>

## FContentBundleOutlinerClientColumn::~FContentBundleOutlinerClientColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.h, строка 19 · prototype

```
FContentBundleOutlinerClientColumn::~FContentBundleOutlinerClientColumn()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1150532"></a>

## FContentBundleOutlinerClientColumn::GetID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.h, строка 20 · prototype

```
FName FContentBundleOutlinerClientColumn::GetID()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149730)

<a id="sym-1150533"></a>

## FContentBundleOutlinerClientColumn::GetColumnID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.h, строка 24 · function

```
FName FContentBundleOutlinerClientColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает GetID()
```

<a id="sym-1150534"></a>

## FContentBundleOutlinerClientColumn::ConstructHeaderRowColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.h, строка 25 · prototype

```
SHeaderRow::FColumn::FArguments FContentBundleOutlinerClientColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149731)

<a id="sym-1150535"></a>

## FContentBundleOutlinerClientColumn::ConstructRowWidget

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.h, строка 26 · prototype

```
const TSharedRef<SWidget> FContentBundleOutlinerClientColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149732)

<a id="sym-1150536"></a>

## FContentBundleOutlinerClientColumn::SupportsSorting

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.h, строка 27 · function

```
bool FContentBundleOutlinerClientColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-1150537"></a>

## FContentBundleOutlinerClientColumn::SortItems

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.h, строка 28 · prototype

```
void FContentBundleOutlinerClientColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149735)

<a id="sym-1150538"></a>

## FContentBundleOutlinerClientColumn::GetClientDisplayName

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleClientColumn.h, строка 33 · prototype

```
FText FContentBundleOutlinerClientColumn::GetClientDisplayName(const TWeakPtr<FContentBundleEditor> & ContentBundleEditor) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149738)

<a id="sym-1150539"></a>

## FContentBundleOutlinerEditingColumn::FContentBundleOutlinerEditingColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.h, строка 16 · function

```
FContentBundleOutlinerEditingColumn::FContentBundleOutlinerEditingColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 16–16

```
16 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
16 Пустое тело функции.
```

<a id="sym-1150540"></a>

## FContentBundleOutlinerEditingColumn::~FContentBundleOutlinerEditingColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.h, строка 17 · prototype

```
FContentBundleOutlinerEditingColumn::~FContentBundleOutlinerEditingColumn()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1150541"></a>

## FContentBundleOutlinerEditingColumn::GetID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.h, строка 18 · prototype

```
FName FContentBundleOutlinerEditingColumn::GetID()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149739)

<a id="sym-1150542"></a>

## FContentBundleOutlinerEditingColumn::GetColumnID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.h, строка 22 · function

```
FName FContentBundleOutlinerEditingColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает GetID()
```

<a id="sym-1150543"></a>

## FContentBundleOutlinerEditingColumn::ConstructHeaderRowColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.h, строка 23 · prototype

```
SHeaderRow::FColumn::FArguments FContentBundleOutlinerEditingColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149740)

<a id="sym-1150544"></a>

## FContentBundleOutlinerEditingColumn::ConstructRowWidget

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.h, строка 24 · prototype

```
const TSharedRef<SWidget> FContentBundleOutlinerEditingColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149741)

<a id="sym-1150545"></a>

## FContentBundleOutlinerEditingColumn::SupportsSorting

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleEditingColumn.h, строка 25 · function

```
bool FContentBundleOutlinerEditingColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1150546"></a>

## FContentBundleHiearchy::Create

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.h, строка 14 · prototype

```
TUniquePtr<FContentBundleHiearchy> FContentBundleHiearchy::Create(FContentBundleMode * Mode)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149746)

<a id="sym-1150547"></a>

## FContentBundleHiearchy::~FContentBundleHiearchy

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.h, строка 16 · prototype

```
FContentBundleHiearchy::~FContentBundleHiearchy()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149745)

<a id="sym-1150548"></a>

## FContentBundleHiearchy::CreateItems

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.h, строка 19 · prototype

```
void FContentBundleHiearchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149747)

Комментарий исходника

```
~ Begin ISceneOutlinerHierarchy interface
```

<a id="sym-1150549"></a>

## FContentBundleHiearchy::CreateChildren

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.h, строка 20 · prototype

```
void FContentBundleHiearchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149748)

<a id="sym-1150550"></a>

## FContentBundleHiearchy::FindOrCreateParentItem

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.h, строка 21 · prototype

```
FSceneOutlinerTreeItemPtr FContentBundleHiearchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate=false)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149749)

<a id="sym-1150551"></a>

## FContentBundleHiearchy::OnContentBundleChanged

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.h, строка 25 · prototype

```
void FContentBundleHiearchy::OnContentBundleChanged(const FContentBundleEditor * ContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149750)

<a id="sym-1150552"></a>

## FContentBundleHiearchy::OnContentBundleAdded

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.h, строка 26 · prototype

```
void FContentBundleHiearchy::OnContentBundleAdded(const FContentBundleEditor * ContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149751)

<a id="sym-1150553"></a>

## FContentBundleHiearchy::OnContentBundleRemoved

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.h, строка 27 · prototype

```
void FContentBundleHiearchy::OnContentBundleRemoved(const FContentBundleEditor * ContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149752)

<a id="sym-1150554"></a>

## FContentBundleHiearchy::FContentBundleHiearchy

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleHierarchy.h, строка 29 · prototype

```
FContentBundleHiearchy::FContentBundleHiearchy(FContentBundleMode * Mode)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149744)

<a id="sym-1150555"></a>

## FContentBundleModeCreationParams::FContentBundleModeCreationParams

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 14 · function

```
FContentBundleModeCreationParams::FContentBundleModeCreationParams(SSceneOutliner * InSceneOutliner)
```

AST · строки 14–16

```
15 Инициализирует — :SceneOutliner(InSceneOutliner)
16 Пустое тело функции.
```

<a id="sym-1150556"></a>

## FContentBundleMode::FContentBundleMode

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 25 · prototype

```
FContentBundleMode::FContentBundleMode(const FContentBundleModeCreationParams & Params)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149753)

<a id="sym-1150557"></a>

## FContentBundleMode::~FContentBundleMode

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 26 · prototype

```
FContentBundleMode::~FContentBundleMode()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149754)

<a id="sym-1150558"></a>

## FContentBundleMode::Rebuild

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 29 · prototype

```
void FContentBundleMode::Rebuild()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149755)

Комментарий исходника

```
~ Begin ISceneOutlinerMode interface
```

<a id="sym-1150559"></a>

## FContentBundleMode::CreateContextMenu

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 30 · prototype

```
TSharedPtr<SWidget> FContentBundleMode::CreateContextMenu()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149756)

<a id="sym-1150560"></a>

## FContentBundleMode::OnItemDoubleClick

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 32 · prototype

```
void FContentBundleMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149758)

<a id="sym-1150561"></a>

## FContentBundleMode::OnKeyDown

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 33 · prototype

```
FReply FContentBundleMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149759)

<a id="sym-1150562"></a>

## FContentBundleMode::GetEditingWorld

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 36 · prototype

```
UWorld * FContentBundleMode::GetEditingWorld() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149760)

<a id="sym-1150563"></a>

## FContentBundleMode::CreateHierarchy

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 40 · prototype

```
TUniquePtr<ISceneOutlinerHierarchy> FContentBundleMode::CreateHierarchy()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149757)

Комментарий исходника

```
~ Begin ISceneOutlinerMode interface
```

<a id="sym-1150564"></a>

## FContentBundleMode::GetSelectedContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 43 · prototype

```
TWeakPtr<FContentBundleEditor> FContentBundleMode::GetSelectedContentBundle(SSceneOutliner * InSceneOutliner) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149782)

<a id="sym-1150565"></a>

## FContentBundleMode::GetSelectedContentBundlePin

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 44 · prototype

```
TSharedPtr<FContentBundleEditor> FContentBundleMode::GetSelectedContentBundlePin(SSceneOutliner * InSceneOutliner) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149785)

<a id="sym-1150566"></a>

## FContentBundleMode::ToggleContentBundleActivation

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 45 · prototype

```
void FContentBundleMode::ToggleContentBundleActivation(const TWeakPtr<FContentBundleEditor> & ContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149781)

<a id="sym-1150567"></a>

## FContentBundleMode::RegisterContextMenu

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 47 · prototype

```
void FContentBundleMode::RegisterContextMenu()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149764)

<a id="sym-1150568"></a>

## FContentBundleMode::UnregisterContextMenu

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 48 · prototype

```
void FContentBundleMode::UnregisterContextMenu()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149780)

<a id="sym-1150569"></a>

## FContentBundleMode::FindInContentBrowser

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 53 · prototype

```
void FContentBundleMode::FindInContentBrowser()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149761)

Комментарий исходника

```
Delegate to handle "Find in Content Browser" context menu option
```

<a id="sym-1150570"></a>

## FContentBundleMode::CanFindInContentBrowser

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleMode.h, строка 56 · prototype

```
bool FContentBundleMode::CanFindInContentBrowser() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149763)

Комментарий исходника

```
Delegate to handle enabling the "Find in Content Browser" context menu option
```

<a id="sym-1150571"></a>

## FContentBundleOutlinerStatusColumn::FContentBundleOutlinerStatusColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.h, строка 16 · function

```
FContentBundleOutlinerStatusColumn::FContentBundleOutlinerStatusColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 16–16

```
16 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
16 Пустое тело функции.
```

<a id="sym-1150572"></a>

## FContentBundleOutlinerStatusColumn::~FContentBundleOutlinerStatusColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.h, строка 17 · prototype

```
FContentBundleOutlinerStatusColumn::~FContentBundleOutlinerStatusColumn()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1150573"></a>

## FContentBundleOutlinerStatusColumn::GetID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.h, строка 18 · prototype

```
FName FContentBundleOutlinerStatusColumn::GetID()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149786)

<a id="sym-1150574"></a>

## FContentBundleOutlinerStatusColumn::GetColumnID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.h, строка 22 · function

```
FName FContentBundleOutlinerStatusColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает GetID()
```

<a id="sym-1150575"></a>

## FContentBundleOutlinerStatusColumn::ConstructHeaderRowColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.h, строка 23 · prototype

```
SHeaderRow::FColumn::FArguments FContentBundleOutlinerStatusColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149787)

<a id="sym-1150576"></a>

## FContentBundleOutlinerStatusColumn::ConstructRowWidget

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.h, строка 24 · prototype

```
const TSharedRef<SWidget> FContentBundleOutlinerStatusColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149788)

<a id="sym-1150577"></a>

## FContentBundleOutlinerStatusColumn::SupportsSorting

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleStatusColumn.h, строка 25 · function

```
bool FContentBundleOutlinerStatusColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1150578"></a>

## FContentBundleTreeItem::FInitializationValues::FInitializationValues

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 18 · function

```
FContentBundleTreeItem::FInitializationValues::FInitializationValues(const TWeakPtr<FContentBundleEditor> & InContentBundleEditor,const FContentBundleMode & InMode)
```

AST · строки 18–23

```
19 Инициализирует — :ContentBundleEditor(InContentBundleEditor), Mode(InMode)
21 Пустое тело функции.
```

<a id="sym-1150579"></a>

## FContentBundleTreeItem::FContentBundleTreeItem

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 29 · prototype

```
FContentBundleTreeItem::FContentBundleTreeItem(const FInitializationValues & InitializationValues)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149791)

<a id="sym-1150580"></a>

## FContentBundleTreeItem::GetContentBundleEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 30 · function

```
TWeakPtr<FContentBundleEditor> FContentBundleTreeItem::GetContentBundleEditor() const
```

AST · строки 30–30

```
30 Возвращает IsValid() ? ContentBundleEditor : nullptr
```

<a id="sym-1150581"></a>

## FContentBundleTreeItem::GetContentBundleEditorPin

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 31 · function

```
TSharedPtr<FContentBundleEditor> FContentBundleTreeItem::GetContentBundleEditorPin() const
```

AST · строки 31–31

```
31 Возвращает IsValid() ? ContentBundleEditor.Pin() : nullptr
```

<a id="sym-1150582"></a>

## FContentBundleTreeItem::IsValid

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 34 · prototype

```
bool FContentBundleTreeItem::IsValid() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149792)

Комментарий исходника

```
Begin ISceneOutlinerTreeItem Implementation
```

<a id="sym-1150583"></a>

## FContentBundleTreeItem::GetID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 35 · prototype

```
FSceneOutlinerTreeItemID FContentBundleTreeItem::GetID() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149793)

<a id="sym-1150584"></a>

## FContentBundleTreeItem::GetDisplayString

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 36 · prototype

```
FString FContentBundleTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149794)

<a id="sym-1150585"></a>

## FContentBundleTreeItem::CanInteract

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 37 · prototype

```
bool FContentBundleTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149795)

<a id="sym-1150586"></a>

## FContentBundleTreeItem::GenerateLabelWidget

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 38 · prototype

```
TSharedRef<SWidget> FContentBundleTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149796)

<a id="sym-1150587"></a>

## FContentBundleTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 43 · prototype

```
FContentBundleTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const FContentBundleEditor *)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const FContentBundleEditor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1150588"></a>

## FContentBundleTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 44 · prototype

```
FContentBundleTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const FContentBundleEditor *)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const FContentBundleEditor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1150589"></a>

## FContentBundleTreeItem::Filter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 46 · function

```
bool FContentBundleTreeItem::Filter(FFilterPredicate Pred) const
```

AST · строки 46–49

```
48 Возвращает Pred.Execute(GetContentBundleEditorPin().Get())
```

<a id="sym-1150590"></a>

## FContentBundleTreeItem::GetInteractiveState

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 51 · function

```
bool FContentBundleTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

AST · строки 51–54

```
53 Возвращает Pred.Execute(GetContentBundleEditorPin().Get())
```

<a id="sym-1150591"></a>

## FContentBundleTreeItem::GetItemColor

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/ContentBundleTreeItem.h, строка 56 · prototype

```
FSlateColor FContentBundleTreeItem::GetItemColor() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149799)

<a id="sym-1150592"></a>

## SContentBundleOutliner::Construct

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/SContentBundleOutliner.h, строка 13 · function

```
void SContentBundleOutliner::Construct(const FArguments & InArgs,const FSceneOutlinerInitializationOptions & InitOptions)
```

Передаёт управление SSceneOutliner::Construct с аргументами InArgs, InitOptions. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает SSceneOutliner::Construct(InArgs, InitOptions)
```

<a id="sym-1150593"></a>

## SContentBundleOutliner::SContentBundleOutliner

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/SContentBundleOutliner.h, строка 18 · function

```
SContentBundleOutliner::SContentBundleOutliner()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1150594"></a>

## SContentBundleOutliner::~SContentBundleOutliner

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/SContentBundleOutliner.h, строка 19 · prototype

```
SContentBundleOutliner::~SContentBundleOutliner()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1150595"></a>

## SContentBundleOutliner::SelectContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/Outliner/SContentBundleOutliner.h, строка 21 · prototype

```
void SContentBundleOutliner::SelectContentBundle(const TWeakPtr<FContentBundleEditor> & ContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149800)

<a id="sym-1150596"></a>

## SContentBundleBrowser::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/SContentBundleBrowser.h, строка 15 · function

```
SContentBundleBrowser::SLATE_BEGIN_ARGS(SContentBundleBrowser)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1150597"></a>

## SContentBundleBrowser::SLATE_END_ARGS

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/SContentBundleBrowser.h, строка 16 · prototype

```
SContentBundleBrowser::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1150598"></a>

## SContentBundleBrowser::SelectContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartition/ContentBundle/SContentBundleBrowser.h, строка 20 · prototype

```
void SContentBundleBrowser::SelectContentBundle(const TWeakPtr<FContentBundleEditor> & ContentBundle)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149808)

<a id="sym-1150599"></a>

## FWorldPartitionActorFilterColumn::FWorldPartitionActorFilterColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterColumn.h, строка 15 · function

```
FWorldPartitionActorFilterColumn::FWorldPartitionActorFilterColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 15–15

```
15 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
15 Пустое тело функции.
```

<a id="sym-1150600"></a>

## FWorldPartitionActorFilterColumn::~FWorldPartitionActorFilterColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterColumn.h, строка 16 · prototype

```
FWorldPartitionActorFilterColumn::~FWorldPartitionActorFilterColumn()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1150601"></a>

## FWorldPartitionActorFilterColumn::GetID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterColumn.h, строка 17 · prototype

```
FName FWorldPartitionActorFilterColumn::GetID()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149923)

<a id="sym-1150602"></a>

## FWorldPartitionActorFilterColumn::GetColumnID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterColumn.h, строка 21 · function

```
FName FWorldPartitionActorFilterColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает GetID()
```

<a id="sym-1150603"></a>

## FWorldPartitionActorFilterColumn::ConstructHeaderRowColumn

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterColumn.h, строка 22 · prototype

```
SHeaderRow::FColumn::FArguments FWorldPartitionActorFilterColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149924)

<a id="sym-1150604"></a>

## FWorldPartitionActorFilterColumn::ConstructRowWidget

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterColumn.h, строка 23 · prototype

```
const TSharedRef<SWidget> FWorldPartitionActorFilterColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149925)

<a id="sym-1150605"></a>

## FWorldPartitionActorFilterColumn::SupportsSorting

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterColumn.h, строка 24 · function

```
bool FWorldPartitionActorFilterColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-1150606"></a>

## FWorldPartitionActorFilterHierarchy::Create

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.h, строка 13 · prototype

```
TUniquePtr<FWorldPartitionActorFilterHierarchy> FWorldPartitionActorFilterHierarchy::Create(FWorldPartitionActorFilterMode * Mode)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149933)

<a id="sym-1150607"></a>

## FWorldPartitionActorFilterHierarchy::~FWorldPartitionActorFilterHierarchy

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.h, строка 15 · prototype

```
FWorldPartitionActorFilterHierarchy::~FWorldPartitionActorFilterHierarchy()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149932)

<a id="sym-1150608"></a>

## FWorldPartitionActorFilterHierarchy::CreateItems

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.h, строка 18 · prototype

```
void FWorldPartitionActorFilterHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149934)

Комментарий исходника

```
~ Begin ISceneOutlinerHierarchy interface
```

<a id="sym-1150609"></a>

## FWorldPartitionActorFilterHierarchy::CreateChildren

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.h, строка 19 · prototype

```
void FWorldPartitionActorFilterHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149935)

<a id="sym-1150610"></a>

## FWorldPartitionActorFilterHierarchy::FindOrCreateParentItem

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.h, строка 20 · prototype

```
FSceneOutlinerTreeItemPtr FWorldPartitionActorFilterHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate=false)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149937)

<a id="sym-1150611"></a>

## FWorldPartitionActorFilterHierarchy::CreateChildren

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.h, строка 24 · prototype

```
void FWorldPartitionActorFilterHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutItems,bool bRecursive) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149936)

<a id="sym-1150612"></a>

## FWorldPartitionActorFilterHierarchy::FWorldPartitionActorFilterHierarchy

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterHierarchy.h, строка 25 · prototype

```
FWorldPartitionActorFilterHierarchy::FWorldPartitionActorFilterHierarchy(FWorldPartitionActorFilterMode * Mode)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149931)

<a id="sym-1150613"></a>

## FWorldPartitionActorFilterMode::FFilter::FFilter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 22 · prototype

```
UE_API FWorldPartitionActorFilterMode::FFilter::FFilter(TSharedPtr<FWorldPartitionActorFilter> LevelFilter,const TArray<const FWorldPartitionActorFilter * > & SelectedFilters)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149942)

<a id="sym-1150614"></a>

## FWorldPartitionActorFilterMode::FFilter::Apply

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 24 · prototype

```
UE_API void FWorldPartitionActorFilterMode::FFilter::Apply(FWorldPartitionActorFilter * Result) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149950)

<a id="sym-1150615"></a>

## FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter::FDataLayerFilter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 28 · function

```
FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter::FDataLayerFilter()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1150616"></a>

## FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter::FDataLayerFilter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 29 · function

```
FWorldPartitionActorFilterMode::FFilter::FDataLayerFilter::FDataLayerFilter(bool bInOverride,bool bInIncluded)
```

AST · строки 29–29

```
29 Инициализирует — : bOverride(bInOverride), bIncluded(bInIncluded)
29 Пустое тело функции.
```

<a id="sym-1150617"></a>

## FWorldPartitionActorFilterMode::FFilter::Initialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 37 · prototype

```
UE_API void FWorldPartitionActorFilterMode::FFilter::Initialize(const FWorldPartitionActorFilter * Filter)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149943)

<a id="sym-1150618"></a>

## FWorldPartitionActorFilterMode::FFilter::Override

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 38 · prototype

```
UE_API void FWorldPartitionActorFilterMode::FFilter::Override(const FWorldPartitionActorFilter * Other)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149945)

<a id="sym-1150619"></a>

## FWorldPartitionActorFilterMode::FFilter::Merge

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 39 · prototype

```
UE_API void FWorldPartitionActorFilterMode::FFilter::Merge(const FWorldPartitionActorFilter * Other)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149947)

<a id="sym-1150620"></a>

## FWorldPartitionActorFilterMode::FWorldPartitionActorFilterMode

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 49 · prototype

```
UE_API FWorldPartitionActorFilterMode::FWorldPartitionActorFilterMode(SSceneOutliner * InSceneOutliner,TSharedPtr<FFilter> InFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1150621"></a>

## FWorldPartitionActorFilterMode::Rebuild

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 52 · prototype

```
UE_API void FWorldPartitionActorFilterMode::Rebuild()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149939)

Комментарий исходника

```
~ Begin ISceneOutlinerMode interface
```

<a id="sym-1150622"></a>

## FWorldPartitionActorFilterMode::GetTypeSortPriority

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 53 · prototype

```
UE_API int32 FWorldPartitionActorFilterMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149940)

<a id="sym-1150623"></a>

## FWorldPartitionActorFilterMode::Apply

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 56 · prototype

```
UE_API void FWorldPartitionActorFilterMode::Apply(FWorldPartitionActorFilter & InOutResult) const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149949)

<a id="sym-1150624"></a>

## FWorldPartitionActorFilterMode::FindChecked

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 58 · function

```
FFilter::FDataLayerFilters & FWorldPartitionActorFilterMode::FindChecked(const FWorldPartitionActorFilter * InFilter) const
```

Возвращает результат Filter->FilterValues.FindChecked с аргументами InFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58–61

```
60 Возвращает Filter->FilterValues.FindChecked(InFilter)
```

<a id="sym-1150625"></a>

## FWorldPartitionActorFilterMode::GetFilter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 63 · function

```
const FWorldPartitionActorFilter * FWorldPartitionActorFilterMode::GetFilter() const
```

Возвращает результат Filter->LevelFilter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Filter->LevelFilter.Get()
```

<a id="sym-1150626"></a>

## FWorldPartitionActorFilterMode::CreateHierarchy

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterMode.h, строка 70 · prototype

```
UE_API TUniquePtr<ISceneOutlinerHierarchy> FWorldPartitionActorFilterMode::CreateHierarchy()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149941)

Комментарий исходника

```
~ Begin ISceneOutlinerMode interface
```

<a id="sym-1150627"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::~FWorldPartitionActorFilterPropertyTypeCustomization

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.h, строка 22 · prototype

```
UE_API FWorldPartitionActorFilterPropertyTypeCustomization::~FWorldPartitionActorFilterPropertyTypeCustomization()
```

[Разбор связанной реализации](symbols-1150.md#sym-1149952)

<a id="sym-1150628"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.h, строка 24 · prototype

```
UE_API void FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149953)

<a id="sym-1150629"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeChildren

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.h, строка 25 · function

```
void FWorldPartitionActorFilterPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1150630"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::CreateModeFilter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.h, строка 28 · prototype

```
TSharedPtr<FWorldPartitionActorFilterMode::FFilter> FWorldPartitionActorFilterPropertyTypeCustomization::CreateModeFilter(TArray<UObject * > OuterObjects)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1150631"></a>

## FWorldPartitionActorFilterPropertyTypeCustomization::ApplyFilter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterPropertyTypeCustomization.h, строка 29 · prototype

```
void FWorldPartitionActorFilterPropertyTypeCustomization::ApplyFilter(TSharedRef<IPropertyHandle> PropertyHandle,const FWorldPartitionActorFilterMode & Mode)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1150632"></a>

## FWorldPartitionActorFilterItemBase::FWorldPartitionActorFilterItemBase

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 15 · function

```
FWorldPartitionActorFilterItemBase::FWorldPartitionActorFilterItemBase(FSceneOutlinerTreeItemType InType)
```

AST · строки 15–15

```
15 Инициализирует — : ISceneOutlinerTreeItem(InType)
15 Пустое тело функции.
```

<a id="sym-1150633"></a>

## FWorldPartitionActorFilterItemBase::GetIconClass

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 16 · prototype

```
UClass * FWorldPartitionActorFilterItemBase::GetIconClass() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1150634"></a>

## FWorldPartitionActorFilterItemBase::GenerateLabelWidget

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 17 · prototype

```
TSharedRef<SWidget> FWorldPartitionActorFilterItemBase::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149964)

<a id="sym-1150635"></a>

## FWorldPartitionActorFilterItemBase::CanInteract

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 18 · function

```
bool FWorldPartitionActorFilterItemBase::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1150636"></a>

## FWorldPartitionActorFilterItem::FTreeItemData::FTreeItemData

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 28 · function

```
FWorldPartitionActorFilterItem::FTreeItemData::FTreeItemData(const FWorldPartitionActorFilter * InFilter)
```

AST · строки 28–30

```
29 Инициализирует — : Filter(InFilter)
30 Пустое тело функции.
```

<a id="sym-1150637"></a>

## FWorldPartitionActorFilterItem::FWorldPartitionActorFilterItem

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 35 · prototype

```
FWorldPartitionActorFilterItem::FWorldPartitionActorFilterItem(const FTreeItemData & InData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1150638"></a>

## FWorldPartitionActorFilterItem::ComputeTreeItemID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 37 · prototype

```
FSceneOutlinerTreeItemID FWorldPartitionActorFilterItem::ComputeTreeItemID(const FWorldPartitionActorFilterItem::FTreeItemData & InData)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149969)

<a id="sym-1150639"></a>

## FWorldPartitionActorFilterItem::IsValid

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 40 · function

```
bool FWorldPartitionActorFilterItem::IsValid() const
```

Результат определяет оператор != для левого операнда Data.Filter и правого операнда nullptr.

AST · строки 40–40

```
40 Возвращает Data.Filter != nullptr
```

<a id="sym-1150640"></a>

## FWorldPartitionActorFilterItem::GetID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 41 · prototype

```
FSceneOutlinerTreeItemID FWorldPartitionActorFilterItem::GetID() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149966)

<a id="sym-1150641"></a>

## FWorldPartitionActorFilterItem::GetDisplayString

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 42 · prototype

```
FString FWorldPartitionActorFilterItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149967)

<a id="sym-1150642"></a>

## FWorldPartitionActorFilterItem::GetIconClass

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 45 · prototype

```
UClass * FWorldPartitionActorFilterItem::GetIconClass() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149968)

<a id="sym-1150643"></a>

## FWorldPartitionActorFilterItem::GetFilter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 46 · function

```
const FWorldPartitionActorFilter * FWorldPartitionActorFilterItem::GetFilter() const
```

AST · строки 46–46

```
46 Возвращает Data.Filter
```

<a id="sym-1150644"></a>

## FWorldPartitionActorFilterDataLayerItem::FTreeItemData::FTreeItemData

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 58 · function

```
FWorldPartitionActorFilterDataLayerItem::FTreeItemData::FTreeItemData(const FWorldPartitionActorFilter * InFilter,const FSoftObjectPath & InAssetPath)
```

AST · строки 58–60

```
59 Инициализирует — : Filter(InFilter), AssetPath(InAssetPath)
60 Пустое тело функции.
```

<a id="sym-1150645"></a>

## FWorldPartitionActorFilterDataLayerItem::FWorldPartitionActorFilterDataLayerItem

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 66 · prototype

```
FWorldPartitionActorFilterDataLayerItem::FWorldPartitionActorFilterDataLayerItem(const FTreeItemData & InData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1150646"></a>

## FWorldPartitionActorFilterDataLayerItem::ComputeTreeItemID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 68 · prototype

```
FSceneOutlinerTreeItemID FWorldPartitionActorFilterDataLayerItem::ComputeTreeItemID(const FWorldPartitionActorFilterDataLayerItem::FTreeItemData & InData)
```

[Разбор связанной реализации](symbols-1150.md#sym-1149974)

<a id="sym-1150647"></a>

## FWorldPartitionActorFilterDataLayerItem::IsValid

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 71 · function

```
bool FWorldPartitionActorFilterDataLayerItem::IsValid() const
```

Результат определяет оператор != для левого операнда Data.Filter и правого операнда nullptr.

AST · строки 71–71

```
71 Возвращает Data.Filter != nullptr
```

<a id="sym-1150648"></a>

## FWorldPartitionActorFilterDataLayerItem::GetID

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 72 · prototype

```
FSceneOutlinerTreeItemID FWorldPartitionActorFilterDataLayerItem::GetID() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149971)

<a id="sym-1150649"></a>

## FWorldPartitionActorFilterDataLayerItem::GetDisplayString

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 73 · prototype

```
FString FWorldPartitionActorFilterDataLayerItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149972)

<a id="sym-1150650"></a>

## FWorldPartitionActorFilterDataLayerItem::GetIconClass

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 76 · prototype

```
UClass * FWorldPartitionActorFilterDataLayerItem::GetIconClass() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149973)

<a id="sym-1150651"></a>

## FWorldPartitionActorFilterDataLayerItem::GetFilter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 77 · function

```
const FWorldPartitionActorFilter * FWorldPartitionActorFilterDataLayerItem::GetFilter() const
```

AST · строки 77–77

```
77 Возвращает Data.Filter
```

<a id="sym-1150652"></a>

## FWorldPartitionActorFilterDataLayerItem::GetAssetPath

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 78 · function

```
const FSoftObjectPath & FWorldPartitionActorFilterDataLayerItem::GetAssetPath() const
```

Границы Ctags · строки 78–78

```
78 Возвращает Data.AssetPath
```

<a id="sym-1150653"></a>

## FWorldPartitionActorFilterDataLayerItem::GetDefaultValue

Source/Editor/WorldPartitionEditor/Public/WorldPartition/Filter/WorldPartitionActorFilterTreeItems.h, строка 79 · prototype

```
bool FWorldPartitionActorFilterDataLayerItem::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1150.md#sym-1149975)

<a id="sym-1150654"></a>

## UWorldPartitionHLODEditorSubsystem::UWorldPartitionHLODEditorSubsystem

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 44 · prototype

```
UE_API UWorldPartitionHLODEditorSubsystem::UWorldPartitionHLODEditorSubsystem()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150033)

<a id="sym-1150655"></a>

## UWorldPartitionHLODEditorSubsystem::~UWorldPartitionHLODEditorSubsystem

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 45 · prototype

```
UE_API UWorldPartitionHLODEditorSubsystem::~UWorldPartitionHLODEditorSubsystem()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150037)

<a id="sym-1150656"></a>

## UWorldPartitionHLODEditorSubsystem::Initialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 48 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150042)

Комментарий исходника

```
~ Begin USubsystem Interface.
```

<a id="sym-1150657"></a>

## UWorldPartitionHLODEditorSubsystem::Deinitialize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 49 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150044)

<a id="sym-1150658"></a>

## UWorldPartitionHLODEditorSubsystem::IsTickable

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 53 · prototype

```
bool UWorldPartitionHLODEditorSubsystem::IsTickable() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150074)

Комментарий исходника

```
~ Begin FTickableGameObject Interface
```

<a id="sym-1150659"></a>

## UWorldPartitionHLODEditorSubsystem::IsTickableInEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 54 · function

```
bool UWorldPartitionHLODEditorSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1150660"></a>

## UWorldPartitionHLODEditorSubsystem::Tick

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 55 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150075)

<a id="sym-1150661"></a>

## UWorldPartitionHLODEditorSubsystem::GetStatId

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 56 · prototype

```
UE_API TStatId UWorldPartitionHLODEditorSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150076)

<a id="sym-1150662"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 59 · prototype

```
UE_API bool UWorldPartitionHLODEditorSubsystem::WriteHLODStats(const IWorldPartitionEditorModule::FWriteHLODStatsParams & Params)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150078)

<a id="sym-1150663"></a>

## UWorldPartitionHLODEditorSubsystem::AddHLODSettingsFilter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 61 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::AddHLODSettingsFilter(EHLODSettingsVisibility InSettingsVisibility,TSoftObjectPtr<UStruct> InStruct,FName InPropertyName)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150077)

<a id="sym-1150664"></a>

## UWorldPartitionHLODEditorSubsystem::ForceHLODVisibilityUpdate

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 63 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::ForceHLODVisibilityUpdate()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150072)

<a id="sym-1150665"></a>

## UWorldPartitionHLODEditorSubsystem::IsHLODInEditorEnabled

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 66 · prototype

```
UE_API bool UWorldPartitionHLODEditorSubsystem::IsHLODInEditorEnabled()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150041)

<a id="sym-1150666"></a>

## UWorldPartitionHLODEditorSubsystem::SetHLODInEditorEnabled

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 67 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::SetHLODInEditorEnabled(bool bInEnable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1150667"></a>

## UWorldPartitionHLODEditorSubsystem::OnWorldPartitionInitialized

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 69 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150067)

<a id="sym-1150668"></a>

## UWorldPartitionHLODEditorSubsystem::OnWorldPartitionUninitialized

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 70 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150068)

<a id="sym-1150669"></a>

## UWorldPartitionHLODEditorSubsystem::OnLoaderAdapterStateChanged

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 72 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::OnLoaderAdapterStateChanged(const IWorldPartitionActorLoaderInterface::ILoaderAdapter * LoaderAdapter)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150069)

<a id="sym-1150670"></a>

## UWorldPartitionHLODEditorSubsystem::ForceHLODStateUpdate

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 74 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::ForceHLODStateUpdate()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150073)

<a id="sym-1150671"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODStats

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 76 · prototype

```
UE_API bool UWorldPartitionHLODEditorSubsystem::WriteHLODStats(UWorld * InWorld,const FString & InFilename)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150079)

<a id="sym-1150672"></a>

## UWorldPartitionHLODEditorSubsystem::WriteHLODInputStats

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 77 · prototype

```
UE_API bool UWorldPartitionHLODEditorSubsystem::WriteHLODInputStats(UWorld * InWorld,const FString & InFilename)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150090)

<a id="sym-1150673"></a>

## UWorldPartitionHLODEditorSubsystem::OnWorldPartitionEditorSettingsChanged

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 79 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::OnWorldPartitionEditorSettingsChanged(const FName & PropertyName,const UWorldPartitionEditorSettings & WorldPartitionEditorSettings)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150065)

<a id="sym-1150674"></a>

## UWorldPartitionHLODEditorSubsystem::ApplyHLODSettingsFiltering

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 80 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::ApplyHLODSettingsFiltering()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150066)

<a id="sym-1150675"></a>

## UWorldPartitionHLODEditorSubsystem::OnColorHandlerPropertyChangedEvent

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 82 · prototype

```
UE_API void UWorldPartitionHLODEditorSubsystem::OnColorHandlerPropertyChangedEvent(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150038)

<a id="sym-1150676"></a>

## UWorldPartitionHLODEditorSubsystem::OnHLODActorRegistered

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 84 · prototype

```
void UWorldPartitionHLODEditorSubsystem::OnHLODActorRegistered(AWorldPartitionHLOD * Actor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150070)

<a id="sym-1150677"></a>

## UWorldPartitionHLODEditorSubsystem::OnHLODActorUnregistered

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 85 · prototype

```
void UWorldPartitionHLODEditorSubsystem::OnHLODActorUnregistered(AWorldPartitionHLOD * Actor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150071)

<a id="sym-1150678"></a>

## UWorldPartitionHLODEditorSubsystem::OnLevelEditorCreated

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 87 · prototype

```
void UWorldPartitionHLODEditorSubsystem::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150045)

<a id="sym-1150679"></a>

## UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 88 · prototype

```
void UWorldPartitionHLODEditorSubsystem::ExtendShowFlagsMenu()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150046)

<a id="sym-1150680"></a>

## UWorldPartitionHLODEditorSubsystem::OnPostWorldInitialization

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODEditorSubsystem.h, строка 90 · prototype

```
void UWorldPartitionHLODEditorSubsystem::OnPostWorldInitialization(UWorld * InWorld,const UWorld::InitializationValues InIVS)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150064)

<a id="sym-1150681"></a>

## UHLODLayerFactory::FactoryCreateNew

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODLayerFactory.h, строка 23 · prototype

```
UE_API UObject * UHLODLayerFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150096)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1150682"></a>

## FLoaderAdapterHLOD::FLoaderAdapterHLOD

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODLoaderAdapter.h, строка 12 · prototype

```
FLoaderAdapterHLOD::FLoaderAdapterHLOD(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150097)

<a id="sym-1150683"></a>

## FLoaderAdapterHLOD::ForEachActor

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODLoaderAdapter.h, строка 16 · prototype

```
void FLoaderAdapterHLOD::ForEachActor(TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150098)

Комментарий исходника

```
~ Begin ILoaderAdapter interface
```

<a id="sym-1150684"></a>

## FLoaderAdapterHLOD::PassActorDescFilter

Source/Editor/WorldPartitionEditor/Public/WorldPartition/HLOD/HLODLoaderAdapter.h, строка 17 · prototype

```
bool FLoaderAdapterHLOD::PassActorDescFilter(const FWorldPartitionHandle & ActorHandle) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150099)

<a id="sym-1150685"></a>

## SWorldPartitionEditor::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditor.h, строка 13 · function

```
SWorldPartitionEditor::SLATE_BEGIN_ARGS(SWorldPartitionEditor)
```

AST · строки 13–15

```
14 Инициализирует — :_InWorld(nullptr)
15 Пустое тело функции.
```

<a id="sym-1150686"></a>

## SWorldPartitionEditor::SLATE_ARGUMENT

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditor.h, строка 16 · prototype

```
SWorldPartitionEditor::SLATE_ARGUMENT(UWorld *,InWorld)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1150687"></a>

## SWorldPartitionEditor::~SWorldPartitionEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditor.h, строка 21 · prototype

```
SWorldPartitionEditor::~SWorldPartitionEditor()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150222)

<a id="sym-1150688"></a>

## SWorldPartitionEditor::Refresh

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditor.h, строка 24 · prototype

```
void SWorldPartitionEditor::Refresh()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150223)

Комментарий исходника

```
IWorldPartitionEditor interface
```

<a id="sym-1150689"></a>

## SWorldPartitionEditor::Reconstruct

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditor.h, строка 25 · prototype

```
void SWorldPartitionEditor::Reconstruct()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150224)

<a id="sym-1150690"></a>

## SWorldPartitionEditor::FocusBox

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditor.h, строка 26 · prototype

```
void SWorldPartitionEditor::FocusBox(const FBox & Box) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150225)

<a id="sym-1150691"></a>

## SWorldPartitionEditor::OnBrowseWorld

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditor.h, строка 29 · prototype

```
void SWorldPartitionEditor::OnBrowseWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150226)

<a id="sym-1150692"></a>

## SWorldPartitionEditor::ConstructContentWidget

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditor.h, строка 31 · prototype

```
TSharedRef<SWidget> SWorldPartitionEditor::ConstructContentWidget()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150227)

<a id="sym-1150693"></a>

## SWorldPartitionEditor::GetMouseLocationText

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditor.h, строка 33 · prototype

```
FText SWorldPartitionEditor::GetMouseLocationText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1150694"></a>

## SWorldPartitionEditorGrid::WORLD_PARTITION_EDITOR_IMPL

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 32 · prototype

```
SWorldPartitionEditorGrid::WORLD_PARTITION_EDITOR_IMPL(SWorldPartitionEditorGrid)
```

[Одноимённые определения макроса](macros.md#macro-2036)

<a id="sym-1150695"></a>

## SWorldPartitionEditorGrid::SWorldPartitionEditorGrid

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 34 · function

```
SWorldPartitionEditorGrid::SWorldPartitionEditorGrid()
```

AST · строки 34–36

```
35 Инициализирует — : World(nullptr)
36 Пустое тело функции.
```

<a id="sym-1150696"></a>

## SWorldPartitionEditorGrid::Construct

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 38 · prototype

```
void SWorldPartitionEditorGrid::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150228)

<a id="sym-1150697"></a>

## SWorldPartitionEditorGrid::RegisterPartitionEditorGridCreateInstanceFunc

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 41 · prototype

```
void SWorldPartitionEditorGrid::RegisterPartitionEditorGridCreateInstanceFunc(FName Name,PartitionEditorGridCreateInstanceFunc CreateFunc)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150229)

Комментарий исходника

```
Interface to register world partition editors
```

<a id="sym-1150698"></a>

## SWorldPartitionEditorGrid::GetPartitionEditorGridCreateInstanceFunc

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 42 · prototype

```
PartitionEditorGridCreateInstanceFunc SWorldPartitionEditorGrid::GetPartitionEditorGridCreateInstanceFunc(FName Name)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150230)

<a id="sym-1150699"></a>

## SWorldPartitionEditorGrid::OnArrangeChildren

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 45 · function

```
void SWorldPartitionEditorGrid::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 45–51

```
47 Если (IsDisabled())
49   Вызывает SCompoundWidget::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1150700"></a>

## SWorldPartitionEditorGrid::ComputeDesiredSize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 53 · function

```
FVector2D SWorldPartitionEditorGrid::ComputeDesiredSize(float Scale) const
```

AST · строки 53–56

```
55 Возвращает IsDisabled() ? FVector2D(100.0f, 100.0f) : SCompoundWidget::ComputeDesiredSize(Scale)
```

<a id="sym-1150701"></a>

## SWorldPartitionEditorGrid::GetChildren

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 58 · function

```
FChildren * SWorldPartitionEditorGrid::GetChildren()
```

AST · строки 58–61

```
60 Возвращает IsDisabled() ? &ChildSlot : (FChildren*)&FNoChildren::NoChildrenInstance
```

<a id="sym-1150702"></a>

## SWorldPartitionEditorGrid::GetPlayerView

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 63 · prototype

```
bool SWorldPartitionEditorGrid::GetPlayerView(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150231)

<a id="sym-1150703"></a>

## SWorldPartitionEditorGrid::GetObserverView

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 64 · prototype

```
bool SWorldPartitionEditorGrid::GetObserverView(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150232)

<a id="sym-1150704"></a>

## SWorldPartitionEditorGrid::Refresh

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 66 · prototype

```
void SWorldPartitionEditorGrid::Refresh()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150233)

<a id="sym-1150705"></a>

## SWorldPartitionEditorGrid::FocusBox

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 67 · function

```
void SWorldPartitionEditorGrid::FocusBox(const FBox & Box) const
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1150706"></a>

## SWorldPartitionEditorGrid::GetWorld

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 69 · function

```
UWorld * SWorldPartitionEditorGrid::GetWorld()
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает World.Get()
```

<a id="sym-1150707"></a>

## SWorldPartitionEditorGrid::GetWorld

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 70 · function

```
const UWorld * SWorldPartitionEditorGrid::GetWorld() const
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает World.Get()
```

<a id="sym-1150708"></a>

## SWorldPartitionEditorGrid::GetWorldPartition

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 72 · function

```
UWorldPartition * SWorldPartitionEditorGrid::GetWorldPartition()
```

Возвращает результат WorldPartition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает WorldPartition.Get()
```

<a id="sym-1150709"></a>

## SWorldPartitionEditorGrid::GetWorldPartition

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 73 · function

```
const UWorldPartition * SWorldPartitionEditorGrid::GetWorldPartition() const
```

Возвращает результат WorldPartition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает WorldPartition.Get()
```

<a id="sym-1150710"></a>

## SWorldPartitionEditorGrid::IsDisabled

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid.h, строка 79 · prototype

```
bool SWorldPartitionEditorGrid::IsDisabled() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150234)

<a id="sym-1150711"></a>

## SWorldPartitionEditorGrid2D::FEditorCommands::FEditorCommands

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 25 · prototype

```
SWorldPartitionEditorGrid2D::FEditorCommands::FEditorCommands()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150248)

<a id="sym-1150712"></a>

## SWorldPartitionEditorGrid2D::FEditorCommands::RegisterCommands

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 62 · prototype

```
void SWorldPartitionEditorGrid2D::FEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150249)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1150713"></a>

## SWorldPartitionEditorGrid2D::SToolBar::SLATE_BEGIN_ARGS

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 69 · function

```
SWorldPartitionEditorGrid2D::SToolBar::SLATE_BEGIN_ARGS(SToolBar)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1150714"></a>

## SWorldPartitionEditorGrid2D::SToolBar::SLATE_ARGUMENT

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 70 · prototype

```
SWorldPartitionEditorGrid2D::SToolBar::SLATE_ARGUMENT(SWorldPartitionEditorGrid2D *,WPEditorGrid2D)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1150715"></a>

## SWorldPartitionEditorGrid2D::SToolBar::IsOptionsMenuVisible

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 76 · prototype

```
EVisibility SWorldPartitionEditorGrid2D::SToolBar::IsOptionsMenuVisible() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150252)

<a id="sym-1150716"></a>

## SWorldPartitionEditorGrid2D::SToolBar::GenerateUnloadedOpacitySlider

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 78 · prototype

```
TSharedRef<SWidget> SWorldPartitionEditorGrid2D::SToolBar::GenerateUnloadedOpacitySlider() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150253)

<a id="sym-1150717"></a>

## SWorldPartitionEditorGrid2D::SToolBar::GenerateOptionsMenu

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 80 · prototype

```
TSharedRef<SWidget> SWorldPartitionEditorGrid2D::SToolBar::GenerateOptionsMenu() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150254)

<a id="sym-1150718"></a>

## SWorldPartitionEditorGrid2D::SToolBar::GenerateShowMenu

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 81 · prototype

```
TSharedRef<SWidget> SWorldPartitionEditorGrid2D::SToolBar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150255)

<a id="sym-1150719"></a>

## SWorldPartitionEditorGrid2D::SToolBar::GenerateBuildMenu

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 82 · prototype

```
TSharedRef<SWidget> SWorldPartitionEditorGrid2D::SToolBar::GenerateBuildMenu() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150256)

<a id="sym-1150720"></a>

## SWorldPartitionEditorGrid2D::SWorldPartitionEditorGrid2D

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 90 · prototype

```
SWorldPartitionEditorGrid2D::SWorldPartitionEditorGrid2D()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150257)

<a id="sym-1150721"></a>

## SWorldPartitionEditorGrid2D::~SWorldPartitionEditorGrid2D

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 91 · prototype

```
SWorldPartitionEditorGrid2D::~SWorldPartitionEditorGrid2D()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150259)

<a id="sym-1150722"></a>

## SWorldPartitionEditorGrid2D::Construct

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 94 · prototype

```
void SWorldPartitionEditorGrid2D::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150260)

<a id="sym-1150723"></a>

## SWorldPartitionEditorGrid2D::BindCommands

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 95 · prototype

```
void SWorldPartitionEditorGrid2D::BindCommands()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150262)

<a id="sym-1150724"></a>

## SWorldPartitionEditorGrid2D::CreateRegionFromSelection

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 97 · prototype

```
void SWorldPartitionEditorGrid2D::CreateRegionFromSelection()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150298)

<a id="sym-1150725"></a>

## SWorldPartitionEditorGrid2D::BuildHLODsForSelection

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 98 · prototype

```
void SWorldPartitionEditorGrid2D::BuildHLODsForSelection()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150299)

<a id="sym-1150726"></a>

## SWorldPartitionEditorGrid2D::BuildHLODsForSelectedRegions

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 99 · prototype

```
void SWorldPartitionEditorGrid2D::BuildHLODsForSelectedRegions()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150300)

<a id="sym-1150727"></a>

## SWorldPartitionEditorGrid2D::LoadSelectedRegions

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 100 · prototype

```
void SWorldPartitionEditorGrid2D::LoadSelectedRegions()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150301)

<a id="sym-1150728"></a>

## SWorldPartitionEditorGrid2D::UnloadSelectedRegions

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 101 · prototype

```
void SWorldPartitionEditorGrid2D::UnloadSelectedRegions()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150302)

<a id="sym-1150729"></a>

## SWorldPartitionEditorGrid2D::ConvertSelectedRegionsToActors

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 102 · prototype

```
void SWorldPartitionEditorGrid2D::ConvertSelectedRegionsToActors()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150303)

<a id="sym-1150730"></a>

## SWorldPartitionEditorGrid2D::MoveCameraHere

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 104 · prototype

```
void SWorldPartitionEditorGrid2D::MoveCameraHere()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150304)

<a id="sym-1150731"></a>

## SWorldPartitionEditorGrid2D::PlayFromHere

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 105 · prototype

```
void SWorldPartitionEditorGrid2D::PlayFromHere()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150305)

<a id="sym-1150732"></a>

## SWorldPartitionEditorGrid2D::LoadFromHere

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 106 · prototype

```
void SWorldPartitionEditorGrid2D::LoadFromHere()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150306)

<a id="sym-1150733"></a>

## SWorldPartitionEditorGrid2D::BugItHere

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 107 · prototype

```
void SWorldPartitionEditorGrid2D::BugItHere()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150307)

<a id="sym-1150734"></a>

## SWorldPartitionEditorGrid2D::IsFollowPlayerInPIE

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 109 · prototype

```
bool SWorldPartitionEditorGrid2D::IsFollowPlayerInPIE() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150308)

<a id="sym-1150735"></a>

## SWorldPartitionEditorGrid2D::IsInteractive

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 110 · prototype

```
bool SWorldPartitionEditorGrid2D::IsInteractive() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150309)

<a id="sym-1150736"></a>

## SWorldPartitionEditorGrid2D::GetSelectionSnap

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 112 · prototype

```
int64 SWorldPartitionEditorGrid2D::GetSelectionSnap() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150310)

<a id="sym-1150737"></a>

## SWorldPartitionEditorGrid2D::GenerateContextualMenu

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 114 · prototype

```
TSharedRef<SWidget> SWorldPartitionEditorGrid2D::GenerateContextualMenu() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150312)

<a id="sym-1150738"></a>

## SWorldPartitionEditorGrid2D::Tick

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 116 · prototype

```
void SWorldPartitionEditorGrid2D::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150322)

<a id="sym-1150739"></a>

## SWorldPartitionEditorGrid2D::OnMouseButtonDown

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 117 · prototype

```
FReply SWorldPartitionEditorGrid2D::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150311)

<a id="sym-1150740"></a>

## SWorldPartitionEditorGrid2D::OnMouseButtonUp

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 118 · prototype

```
FReply SWorldPartitionEditorGrid2D::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150313)

<a id="sym-1150741"></a>

## SWorldPartitionEditorGrid2D::OnMouseButtonDoubleClick

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 119 · prototype

```
FReply SWorldPartitionEditorGrid2D::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150315)

<a id="sym-1150742"></a>

## SWorldPartitionEditorGrid2D::OnMouseMove

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 120 · prototype

```
FReply SWorldPartitionEditorGrid2D::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150316)

<a id="sym-1150743"></a>

## SWorldPartitionEditorGrid2D::OnMouseWheel

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 121 · prototype

```
FReply SWorldPartitionEditorGrid2D::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150317)

<a id="sym-1150744"></a>

## SWorldPartitionEditorGrid2D::OnCursorQuery

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 122 · prototype

```
FCursorReply SWorldPartitionEditorGrid2D::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150318)

<a id="sym-1150745"></a>

## SWorldPartitionEditorGrid2D::OnPaint

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 124 · prototype

```
int32 SWorldPartitionEditorGrid2D::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150332)

<a id="sym-1150746"></a>

## SWorldPartitionEditorGrid2D::PaintGrid

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 125 · prototype

```
int32 SWorldPartitionEditorGrid2D::PaintGrid(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150319)

<a id="sym-1150747"></a>

## SWorldPartitionEditorGrid2D::PaintActors

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 126 · prototype

```
uint32 SWorldPartitionEditorGrid2D::PaintActors(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,uint32 LayerId) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150324)

<a id="sym-1150748"></a>

## SWorldPartitionEditorGrid2D::PaintTextInfo

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 127 · prototype

```
uint32 SWorldPartitionEditorGrid2D::PaintTextInfo(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,uint32 LayerId) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150328)

<a id="sym-1150749"></a>

## SWorldPartitionEditorGrid2D::PaintViewer

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 128 · prototype

```
uint32 SWorldPartitionEditorGrid2D::PaintViewer(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,uint32 LayerId) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150329)

<a id="sym-1150750"></a>

## SWorldPartitionEditorGrid2D::PaintSelection

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 129 · prototype

```
uint32 SWorldPartitionEditorGrid2D::PaintSelection(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,uint32 LayerId) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150331)

<a id="sym-1150751"></a>

## SWorldPartitionEditorGrid2D::PaintMinimap

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 130 · prototype

```
int32 SWorldPartitionEditorGrid2D::PaintMinimap(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150333)

<a id="sym-1150752"></a>

## SWorldPartitionEditorGrid2D::PaintMeasureTool

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 131 · prototype

```
int32 SWorldPartitionEditorGrid2D::PaintMeasureTool(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150334)

<a id="sym-1150753"></a>

## SWorldPartitionEditorGrid2D::DrawTextLabel

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 133 · prototype

```
int32 SWorldPartitionEditorGrid2D::DrawTextLabel(FSlateWindowElementList & OutDrawElements,int32 LayerId,const FGeometry & AllottedGeometry,const FString & Label,const FVector2D & Pos,const FLinearColor & Color,const FSlateFontInfo & Font) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150335)

<a id="sym-1150754"></a>

## SWorldPartitionEditorGrid2D::FocusSelection

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 135 · prototype

```
void SWorldPartitionEditorGrid2D::FocusSelection()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150336)

<a id="sym-1150755"></a>

## SWorldPartitionEditorGrid2D::FocusLoadedRegions

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 136 · prototype

```
void SWorldPartitionEditorGrid2D::FocusLoadedRegions()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150337)

<a id="sym-1150756"></a>

## SWorldPartitionEditorGrid2D::FocusWorld

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 137 · prototype

```
void SWorldPartitionEditorGrid2D::FocusWorld()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150338)

<a id="sym-1150757"></a>

## SWorldPartitionEditorGrid2D::UpdateTransform

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 139 · prototype

```
void SWorldPartitionEditorGrid2D::UpdateTransform() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150340)

<a id="sym-1150758"></a>

## SWorldPartitionEditorGrid2D::UpdateSelectionBox

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 140 · prototype

```
void SWorldPartitionEditorGrid2D::UpdateSelectionBox(bool bSnap)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150341)

<a id="sym-1150759"></a>

## SWorldPartitionEditorGrid2D::ClearSelection

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 141 · prototype

```
void SWorldPartitionEditorGrid2D::ClearSelection()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150342)

<a id="sym-1150760"></a>

## SWorldPartitionEditorGrid2D::ShouldShowActorBounds

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 143 · prototype

```
bool SWorldPartitionEditorGrid2D::ShouldShowActorBounds(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150320)

<a id="sym-1150761"></a>

## SWorldPartitionEditorGrid2D::ShouldShowActorBounds

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 144 · prototype

```
bool SWorldPartitionEditorGrid2D::ShouldShowActorBounds(FWorldPartitionActorDescInstance * ActorDescInstance) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150321)

<a id="sym-1150762"></a>

## SWorldPartitionEditorGrid2D::GetChildren

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 150 · function

```
FChildren * SWorldPartitionEditorGrid2D::GetChildren()
```

Применяет унарный оператор & к ChildSlot и возвращает результат.

AST · строки 150–153

```
152 Возвращает &ChildSlot
```

<a id="sym-1150763"></a>

## SWorldPartitionEditorGrid2D::OnArrangeChildren

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 155 · function

```
void SWorldPartitionEditorGrid2D::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 155–158

```
157 Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(ChildSlot.GetWidget(), FVector2D::ZeroVector, AllottedGeometry.GetLocalSize()))
```

<a id="sym-1150764"></a>

## SWorldPartitionEditorGrid2D::FocusBox

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 160 · prototype

```
void SWorldPartitionEditorGrid2D::FocusBox(const FBox & Box) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150339)

<a id="sym-1150765"></a>

## SWorldPartitionEditorGrid2D::FKeyFuncs::GetSetKey

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 193 · function

```
KeyInitType SWorldPartitionEditorGrid2D::FKeyFuncs::GetSetKey(ElementInitType Entry)
```

AST · строки 193–196

```
195 Возвращает Entry
```

<a id="sym-1150766"></a>

## SWorldPartitionEditorGrid2D::FKeyFuncs::Matches

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 198 · function

```
bool SWorldPartitionEditorGrid2D::FKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 198–201

```
200 Возвращает A == B
```

<a id="sym-1150767"></a>

## SWorldPartitionEditorGrid2D::FKeyFuncs::GetKeyHash

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 203 · function

```
uint32 SWorldPartitionEditorGrid2D::FKeyFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 203–206

```
205 Возвращает GetTypeHash(Key.GetWeakObjectPtr())
```

<a id="sym-1150768"></a>

## SWorldPartitionEditorGrid2D::InvalidateShownActorsCache

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 228 · function

```
void SWorldPartitionEditorGrid2D::InvalidateShownActorsCache()
```

Передаёт управление ViewRectWorldCache.Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает ViewRectWorldCache.Init()
```

<a id="sym-1150769"></a>

## SWorldPartitionEditorGrid2D::UpdateWorldMiniMapDetails

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 231 · prototype

```
void SWorldPartitionEditorGrid2D::UpdateWorldMiniMapDetails()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150297)

Комментарий исходника

```
Minimap
```

<a id="sym-1150770"></a>

## SWorldPartitionEditorGrid2D::SaveMiniMapUnloadedOpacityUserSetting

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 232 · prototype

```
void SWorldPartitionEditorGrid2D::SaveMiniMapUnloadedOpacityUserSetting()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150295)

<a id="sym-1150771"></a>

## SWorldPartitionEditorGrid2D::IsMiniMapUnloadedOpacityEnabled

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 233 · prototype

```
bool SWorldPartitionEditorGrid2D::IsMiniMapUnloadedOpacityEnabled() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150296)

<a id="sym-1150772"></a>

## SWorldPartitionEditorGrid2D::GetMiniMapUnloadedOpacity

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 234 · function

```
float SWorldPartitionEditorGrid2D::GetMiniMapUnloadedOpacity() const
```

AST · строки 234–234

```
234 Возвращает MiniMapUnloadedOpacity
```

<a id="sym-1150773"></a>

## SWorldPartitionEditorGrid2D::SetMiniMapUnloadedOpacity

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 235 · function

```
void SWorldPartitionEditorGrid2D::SetMiniMapUnloadedOpacity(float InOpacity)
```

Выполняет присваивание MiniMapUnloadedOpacity из InOpacity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–235

```
235 Записывает в MiniMapUnloadedOpacity значение InOpacity
```

<a id="sym-1150774"></a>

## SWorldPartitionEditorGrid2D::FExternalDirtyActorTrackerGuid::Store

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGrid2D.h, строка 252 · function

```
FGuid SWorldPartitionEditorGrid2D::FExternalDirtyActorTrackerGuid::Store(SWorldPartitionEditorGrid2D * InOwner,AActor * InActor)
```

Возвращает результат InActor->GetActorGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает InActor->GetActorGuid()
```

<a id="sym-1150775"></a>

## SWorldPartitionEditorGridSpatialHash::WORLD_PARTITION_EDITOR_IMPL

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGridSpatialHash.h, строка 10 · prototype

```
SWorldPartitionEditorGridSpatialHash::WORLD_PARTITION_EDITOR_IMPL(SWorldPartitionEditorGridSpatialHash)
```

[Одноимённые определения макроса](macros.md#macro-2036)

<a id="sym-1150776"></a>

## SWorldPartitionEditorGridSpatialHash::Construct

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGridSpatialHash.h, строка 12 · prototype

```
void SWorldPartitionEditorGridSpatialHash::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150344)

<a id="sym-1150777"></a>

## SWorldPartitionEditorGridSpatialHash::GetSelectionSnap

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGridSpatialHash.h, строка 14 · prototype

```
int64 SWorldPartitionEditorGridSpatialHash::GetSelectionSnap() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150345)

<a id="sym-1150778"></a>

## SWorldPartitionEditorGridSpatialHash::PaintGrid

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGridSpatialHash.h, строка 15 · prototype

```
int32 SWorldPartitionEditorGridSpatialHash::PaintGrid(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150347)

<a id="sym-1150779"></a>

## SWorldPartitionEditorGridSpatialHash::GetSelectionSnap

Source/Editor/WorldPartitionEditor/Public/WorldPartition/SWorldPartitionEditorGridSpatialHash.h, строка 18 · prototype

```
int64 SWorldPartitionEditorGridSpatialHash::GetSelectionSnap(float & FadeRatio,float & CellScreenSize) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150346)

<a id="sym-1150780"></a>

## UWorldPartitionConvertOptions::ToCommandletArgs

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionConvertOptions.h, строка 15 · prototype

```
FString UWorldPartitionConvertOptions::ToCommandletArgs() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150463)

<a id="sym-1150781"></a>

## UWorldPartitionEditorSettings::UWorldPartitionEditorSettings

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 18 · prototype

```
UE_API UWorldPartitionEditorSettings::UWorldPartitionEditorSettings()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150350)

<a id="sym-1150782"></a>

## UWorldPartitionEditorSettings::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 20 · prototype

```
UWorldPartitionEditorSettings::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnWorldPartitionEditorSettingsChanged,const FName &,const UWorldPartitionEditorSettings &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldPartitionEditorSettingsChanged,const FName &,const UWorldPartitionEditorSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1150783"></a>

## UWorldPartitionEditorSettings::OnSettingsChanged

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 21 · prototype

```
UE_API FOnWorldPartitionEditorSettingsChanged & UWorldPartitionEditorSettings::OnSettingsChanged()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150351)

<a id="sym-1150784"></a>

## UWorldPartitionEditorSettings::GetEnableLoadingInEditorPropertyName

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 23 · prototype

```
UE_API FName UWorldPartitionEditorSettings::GetEnableLoadingInEditorPropertyName()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150352)

<a id="sym-1150785"></a>

## UWorldPartitionEditorSettings::GetEnableAdvancedHLODSettingsPropertyName

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 24 · prototype

```
UE_API FName UWorldPartitionEditorSettings::GetEnableAdvancedHLODSettingsPropertyName()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150353)

<a id="sym-1150786"></a>

## UWorldPartitionEditorSettings::GetCommandletClass

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 26 · prototype

```
UE_API TSubclassOf<UWorldPartitionConvertCommandlet> UWorldPartitionEditorSettings::GetCommandletClass() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150354)

<a id="sym-1150787"></a>

## UWorldPartitionEditorSettings::SetCommandletClass

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 27 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetCommandletClass(const TSubclassOf<UWorldPartitionConvertCommandlet> & InCommandletClass)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150355)

<a id="sym-1150788"></a>

## UWorldPartitionEditorSettings::GetInstancedFoliageGridSize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 29 · prototype

```
UE_API int32 UWorldPartitionEditorSettings::GetInstancedFoliageGridSize() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150356)

<a id="sym-1150789"></a>

## UWorldPartitionEditorSettings::SetInstancedFoliageGridSize

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 30 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetInstancedFoliageGridSize(int32 InInstancedFoliageGridSize)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150357)

<a id="sym-1150790"></a>

## UWorldPartitionEditorSettings::GetMinimapLowQualityWorldUnitsPerPixelThreshold

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 32 · prototype

```
UE_API int32 UWorldPartitionEditorSettings::GetMinimapLowQualityWorldUnitsPerPixelThreshold() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150358)

<a id="sym-1150791"></a>

## UWorldPartitionEditorSettings::SetMinimapLowQualityWorldUnitsPerPixelThreshold

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 33 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetMinimapLowQualityWorldUnitsPerPixelThreshold(int32 InMinimapLowQualityWorldUnitsPerPixelThreshold)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150359)

<a id="sym-1150792"></a>

## UWorldPartitionEditorSettings::GetEnableLoadingInEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 35 · prototype

```
UE_API bool UWorldPartitionEditorSettings::GetEnableLoadingInEditor() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150360)

<a id="sym-1150793"></a>

## UWorldPartitionEditorSettings::SetEnableLoadingInEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 36 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetEnableLoadingInEditor(bool bInEnableLoadingInEditor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150361)

<a id="sym-1150794"></a>

## UWorldPartitionEditorSettings::GetEnableStreamingGenerationLogOnPIE

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 38 · prototype

```
UE_API bool UWorldPartitionEditorSettings::GetEnableStreamingGenerationLogOnPIE() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150362)

<a id="sym-1150795"></a>

## UWorldPartitionEditorSettings::SetEnableStreamingGenerationLogOnPIE

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 39 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetEnableStreamingGenerationLogOnPIE(bool bInEnableStreamingGenerationLogOnPIE)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150363)

<a id="sym-1150796"></a>

## UWorldPartitionEditorSettings::GetShowHLODsInEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 41 · prototype

```
UE_API bool UWorldPartitionEditorSettings::GetShowHLODsInEditor() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150364)

<a id="sym-1150797"></a>

## UWorldPartitionEditorSettings::SetShowHLODsInEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 42 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetShowHLODsInEditor(bool bInShowHLODsInEditor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150365)

<a id="sym-1150798"></a>

## UWorldPartitionEditorSettings::GetShowHLODsOverLoadedRegions

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 44 · prototype

```
UE_API bool UWorldPartitionEditorSettings::GetShowHLODsOverLoadedRegions() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150366)

<a id="sym-1150799"></a>

## UWorldPartitionEditorSettings::SetShowHLODsOverLoadedRegions

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 45 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetShowHLODsOverLoadedRegions(bool bInShowHLODsOverLoadedRegions)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150367)

<a id="sym-1150800"></a>

## UWorldPartitionEditorSettings::GetEnableAdvancedHLODSettings

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 47 · prototype

```
UE_API bool UWorldPartitionEditorSettings::GetEnableAdvancedHLODSettings() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150368)

<a id="sym-1150801"></a>

## UWorldPartitionEditorSettings::SetEnableAdvancedHLODSettings

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 48 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetEnableAdvancedHLODSettings(bool bInEnableAdvancedHLODSettings)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150369)

<a id="sym-1150802"></a>

## UWorldPartitionEditorSettings::GetHLODMinDrawDistance

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 50 · prototype

```
UE_API double UWorldPartitionEditorSettings::GetHLODMinDrawDistance() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150370)

<a id="sym-1150803"></a>

## UWorldPartitionEditorSettings::SetHLODMinDrawDistance

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 51 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetHLODMinDrawDistance(double bInHLODMinDrawDistance)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150371)

<a id="sym-1150804"></a>

## UWorldPartitionEditorSettings::GetHLODMaxDrawDistance

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 53 · prototype

```
UE_API double UWorldPartitionEditorSettings::GetHLODMaxDrawDistance() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150372)

<a id="sym-1150805"></a>

## UWorldPartitionEditorSettings::SetHLODMaxDrawDistance

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 54 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetHLODMaxDrawDistance(double bInHLODMaxDrawDistance)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150373)

<a id="sym-1150806"></a>

## UWorldPartitionEditorSettings::GetDisableBugIt

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 56 · prototype

```
UE_API bool UWorldPartitionEditorSettings::GetDisableBugIt() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150374)

<a id="sym-1150807"></a>

## UWorldPartitionEditorSettings::SetDisableBugIt

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 57 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetDisableBugIt(bool bInEnableBugIt)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150375)

<a id="sym-1150808"></a>

## UWorldPartitionEditorSettings::GetDisablePIE

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 59 · prototype

```
UE_API bool UWorldPartitionEditorSettings::GetDisablePIE() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150376)

<a id="sym-1150809"></a>

## UWorldPartitionEditorSettings::SetDisablePIE

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 60 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetDisablePIE(bool bInEnablePIE)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150377)

<a id="sym-1150810"></a>

## UWorldPartitionEditorSettings::GetAdvancedMode

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 62 · prototype

```
UE_API bool UWorldPartitionEditorSettings::GetAdvancedMode() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150378)

<a id="sym-1150811"></a>

## UWorldPartitionEditorSettings::SetAdvancedMode

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 63 · prototype

```
UE_API void UWorldPartitionEditorSettings::SetAdvancedMode(bool bInAdvancedMode)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150379)

<a id="sym-1150812"></a>

## UWorldPartitionEditorSettings::TriggerPropertyChangeEvent

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 118 · prototype

```
UE_API void UWorldPartitionEditorSettings::TriggerPropertyChangeEvent(FName PropertyName)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150380)

<a id="sym-1150813"></a>

## UWorldPartitionEditorSettings::PostEditChangeProperty

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorSettings.h, строка 119 · prototype

```
UE_API void UWorldPartitionEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150381)

<a id="sym-1150814"></a>

## UWorldPartitionEditorState::GetCategoryText

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorState.h, строка 14 · prototype

```
FText UWorldPartitionEditorState::GetCategoryText() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150383)

Комментарий исходника

```
~ Begin UEditorState Interface
```

<a id="sym-1150815"></a>

## UWorldPartitionEditorState::CaptureState

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorState.h, строка 16 · prototype

```
FOperationResult UWorldPartitionEditorState::CaptureState()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150384)

<a id="sym-1150816"></a>

## UWorldPartitionEditorState::RestoreState

Source/Editor/WorldPartitionEditor/Public/WorldPartition/WorldPartitionEditorState.h, строка 17 · prototype

```
FOperationResult UWorldPartitionEditorState::RestoreState() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150386)

<a id="sym-1150817"></a>

## FWorldPartitionEditorModule::StartupModule

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 25 · prototype

```
void FWorldPartitionEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150402)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1150818"></a>

## FWorldPartitionEditorModule::ShutdownModule

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 30 · prototype

```
void FWorldPartitionEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150405)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1150819"></a>

## FWorldPartitionEditorModule::CreateWorldPartitionEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 35 · prototype

```
TSharedRef<class SWidget> FWorldPartitionEditorModule::CreateWorldPartitionEditor()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150410)

Комментарий исходника

```
Creates a world partition widget
```

<a id="sym-1150820"></a>

## FWorldPartitionEditorModule::GetPlacementGridSize

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 40 · prototype

```
int32 FWorldPartitionEditorModule::GetPlacementGridSize() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150415)

Комментарий исходника

```
Returns placement grid size setting that should be assigned to new AWorldSettings actors.
```

<a id="sym-1150821"></a>

## FWorldPartitionEditorModule::GetInstancedFoliageGridSize

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 45 · prototype

```
int32 FWorldPartitionEditorModule::GetInstancedFoliageGridSize() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150416)

Комментарий исходника

```
Returns foliage grid size setting that should be assigned to new AWorldSettings actors.
```

<a id="sym-1150822"></a>

## FWorldPartitionEditorModule::GetMinimapLowQualityWorldUnitsPerPixelThreshold

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 50 · prototype

```
int32 FWorldPartitionEditorModule::GetMinimapLowQualityWorldUnitsPerPixelThreshold() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150417)

Комментарий исходника

```
Returns the threshold from which minimap generates a warning if its WorldUnitsPerPixel is above this value.
```

<a id="sym-1150823"></a>

## FWorldPartitionEditorModule::GetEnableLoadingInEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 55 · prototype

```
bool FWorldPartitionEditorModule::GetEnableLoadingInEditor() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150418)

Комментарий исходника

```
Returns if loading in the editor is enabled or not.
```

<a id="sym-1150824"></a>

## FWorldPartitionEditorModule::SetEnableLoadingInEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 56 · prototype

```
void FWorldPartitionEditorModule::SetEnableLoadingInEditor(bool bInEnableLoadingInEditor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150419)

<a id="sym-1150825"></a>

## FWorldPartitionEditorModule::GetEnableStreamingGenerationLogOnPIE

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 61 · prototype

```
bool FWorldPartitionEditorModule::GetEnableStreamingGenerationLogOnPIE() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150420)

Комментарий исходника

```
Returns if streaming generation log on PIE is enabled or not.
```

<a id="sym-1150826"></a>

## FWorldPartitionEditorModule::SetEnableStreamingGenerationLogOnPIE

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 62 · prototype

```
void FWorldPartitionEditorModule::SetEnableStreamingGenerationLogOnPIE(bool bInEnableLoadingInEditor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150421)

<a id="sym-1150827"></a>

## FWorldPartitionEditorModule::GetDisablePIE

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 67 · prototype

```
bool FWorldPartitionEditorModule::GetDisablePIE() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150422)

Комментарий исходника

```
Returns if pie is disabled or not.
```

<a id="sym-1150828"></a>

## FWorldPartitionEditorModule::SetDisablePIE

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 68 · prototype

```
void FWorldPartitionEditorModule::SetDisablePIE(bool bInDisablePIE)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150423)

<a id="sym-1150829"></a>

## FWorldPartitionEditorModule::GetDisableBugIt

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 73 · prototype

```
bool FWorldPartitionEditorModule::GetDisableBugIt() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150424)

Комментарий исходника

```
Returns if bugit command in the editor is disabled or not.
```

<a id="sym-1150830"></a>

## FWorldPartitionEditorModule::SetDisableBugIt

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 74 · prototype

```
void FWorldPartitionEditorModule::SetDisableBugIt(bool bInDisableBugIt)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150425)

<a id="sym-1150831"></a>

## FWorldPartitionEditorModule::GetAdvancedMode

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 79 · prototype

```
bool FWorldPartitionEditorModule::GetAdvancedMode() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150426)

Комментарий исходника

```
Returns if world partition is in advanced mode or not.
```

<a id="sym-1150832"></a>

## FWorldPartitionEditorModule::SetAdvancedMode

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 80 · prototype

```
void FWorldPartitionEditorModule::SetAdvancedMode(bool bInAdvancedMode)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150427)

<a id="sym-1150833"></a>

## FWorldPartitionEditorModule::GetRequireExplicitHLODLayerPartitionAssignation

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 82 · prototype

```
bool FWorldPartitionEditorModule::GetRequireExplicitHLODLayerPartitionAssignation() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150428)

<a id="sym-1150834"></a>

## FWorldPartitionEditorModule::SetRequireExplicitHLODLayerPartitionAssignation

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 83 · prototype

```
void FWorldPartitionEditorModule::SetRequireExplicitHLODLayerPartitionAssignation(bool bInRequireExplicitHLODLayerPartitionAssignation)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150429)

<a id="sym-1150835"></a>

## FWorldPartitionEditorModule::GetShowHLODsInEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 85 · prototype

```
bool FWorldPartitionEditorModule::GetShowHLODsInEditor() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150430)

<a id="sym-1150836"></a>

## FWorldPartitionEditorModule::SetShowHLODsInEditor

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 86 · prototype

```
void FWorldPartitionEditorModule::SetShowHLODsInEditor(bool bInShowHLODsInEditor)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150431)

<a id="sym-1150837"></a>

## FWorldPartitionEditorModule::GetShowHLODsOverLoadedRegions

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 88 · prototype

```
bool FWorldPartitionEditorModule::GetShowHLODsOverLoadedRegions() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150432)

<a id="sym-1150838"></a>

## FWorldPartitionEditorModule::SetShowHLODsOverLoadedRegions

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 89 · prototype

```
void FWorldPartitionEditorModule::SetShowHLODsOverLoadedRegions(bool bInShowHLODsOverLoadedRegions)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150433)

<a id="sym-1150839"></a>

## FWorldPartitionEditorModule::GetHLODInEditorMinDrawDistance

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 91 · prototype

```
double FWorldPartitionEditorModule::GetHLODInEditorMinDrawDistance() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150434)

<a id="sym-1150840"></a>

## FWorldPartitionEditorModule::SetHLODInEditorMinDrawDistance

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 92 · prototype

```
void FWorldPartitionEditorModule::SetHLODInEditorMinDrawDistance(double InMinDrawDistance)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150435)

<a id="sym-1150841"></a>

## FWorldPartitionEditorModule::GetHLODInEditorMaxDrawDistance

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 94 · prototype

```
double FWorldPartitionEditorModule::GetHLODInEditorMaxDrawDistance() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150436)

<a id="sym-1150842"></a>

## FWorldPartitionEditorModule::SetHLODInEditorMaxDrawDistance

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 95 · prototype

```
void FWorldPartitionEditorModule::SetHLODInEditorMaxDrawDistance(double InMaxDrawDistance)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150437)

<a id="sym-1150843"></a>

## FWorldPartitionEditorModule::IsHLODInEditorAllowed

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 97 · prototype

```
bool FWorldPartitionEditorModule::IsHLODInEditorAllowed(UWorld * InWorld,FText * OutDisallowedReason) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150438)

<a id="sym-1150844"></a>

## FWorldPartitionEditorModule::HasErrors

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 99 · prototype

```
bool FWorldPartitionEditorModule::HasErrors(UWorld * World) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150459)

<a id="sym-1150845"></a>

## FWorldPartitionEditorModule::RepairErrors

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 100 · prototype

```
void FWorldPartitionEditorModule::RepairErrors(UWorld * World)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150461)

<a id="sym-1150846"></a>

## FWorldPartitionEditorModule::WriteHLODStats

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 105 · prototype

```
bool FWorldPartitionEditorModule::WriteHLODStats(const FWriteHLODStatsParams & Params) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150440)

Комментарий исходника

```
Writes various HLOD stats to a file.
```

<a id="sym-1150847"></a>

## FWorldPartitionEditorModule::ConvertMap

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 110 · prototype

```
bool FWorldPartitionEditorModule::ConvertMap(const FString & InLongPackageName)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150447)

Комментарий исходника

```
Convert the specified map to a world partition map.
```

<a id="sym-1150848"></a>

## FWorldPartitionEditorModule::RunBuilder

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 115 · prototype

```
bool FWorldPartitionEditorModule::RunBuilder(const FRunBuilderParams & InParams)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150449)

Комментарий исходника

```
Run a world partition builder for the current map. Will display a dialog to specify options for the generation.
```

<a id="sym-1150849"></a>

## FWorldPartitionEditorModule::OnWorldPartitionCreated

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 118 · function

```
FWorldPartitionCreated & FWorldPartitionEditorModule::OnWorldPartitionCreated()
```

Границы Ctags · строки 118–118

```
118 Возвращает WorldPartitionCreatedEvent
```

<a id="sym-1150850"></a>

## FWorldPartitionEditorModule::OnPreExecuteCommandlet

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 121 · function

```
FOnPreExecuteCommandlet & FWorldPartitionEditorModule::OnPreExecuteCommandlet()
```

Границы Ctags · строки 121–121

```
121 Возвращает OnPreExecuteCommandletEvent
```

<a id="sym-1150851"></a>

## FWorldPartitionEditorModule::OnExecuteCommandlet

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 124 · function

```
FOnExecuteCommandlet & FWorldPartitionEditorModule::OnExecuteCommandlet()
```

Границы Ctags · строки 124–124

```
124 Возвращает OnExecuteCommandletEvent
```

<a id="sym-1150852"></a>

## FWorldPartitionEditorModule::OnPostExecuteCommandlet

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 127 · function

```
FOnPostExecuteCommandlet & FWorldPartitionEditorModule::OnPostExecuteCommandlet()
```

Границы Ctags · строки 127–127

```
127 Возвращает OnPostExecuteCommandletEvent
```

<a id="sym-1150853"></a>

## FWorldPartitionEditorModule::CreateContentBundleBrowser

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 133 · prototype

```
TSharedRef<class SWidget> FWorldPartitionEditorModule::CreateContentBundleBrowser()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150411)

Комментарий исходника

```
Creates a Content Bundle Browser widget
```

<a id="sym-1150854"></a>

## FWorldPartitionEditorModule::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 138 · prototype

```
bool FWorldPartitionEditorModule::IsEditingContentBundle() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150412)

Комментарий исходника

```
Returns if there's a content bundle in editing mode.
```

<a id="sym-1150855"></a>

## FWorldPartitionEditorModule::IsEditingContentBundle

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 143 · prototype

```
bool FWorldPartitionEditorModule::IsEditingContentBundle(const FGuid & ContentBundleGuid) const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150413)

Комментарий исходника

```
Returns if the content bundle is in editing mode.
```

<a id="sym-1150856"></a>

## FWorldPartitionEditorModule::GetActiveLevelViewportCameraInfo

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 148 · prototype

```
bool FWorldPartitionEditorModule::GetActiveLevelViewportCameraInfo(FVector & CameraLocation,FRotator & CameraRotation)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150414)

Комментарий исходника

```
Get the camera location & rotation from the active level viewport.
```

<a id="sym-1150857"></a>

## FWorldPartitionEditorModule::RegisterMenus

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 152 · prototype

```
void FWorldPartitionEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150409)

Комментарий исходника

```
Register menus
```

<a id="sym-1150858"></a>

## FWorldPartitionEditorModule::RegisterWorldPartitionTabs

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 155 · prototype

```
void FWorldPartitionEditorModule::RegisterWorldPartitionTabs(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150456)

Комментарий исходника

```
Registers world partition tabs spawners with the level editor
```

<a id="sym-1150859"></a>

## FWorldPartitionEditorModule::RegisterWorldPartitionLayout

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 158 · prototype

```
void FWorldPartitionEditorModule::RegisterWorldPartitionLayout(FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150457)

Комментарий исходника

```
Inserts world partition tabs into the level editor layout
```

<a id="sym-1150860"></a>

## FWorldPartitionEditorModule::SpawnWorldPartitionTab

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 161 · prototype

```
TSharedRef<SDockTab> FWorldPartitionEditorModule::SpawnWorldPartitionTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150454)

Комментарий исходника

```
Spawns the world partition tab
```

<a id="sym-1150861"></a>

## FWorldPartitionEditorModule::SpawnContentBundleTab

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 164 · prototype

```
TSharedRef<SDockTab> FWorldPartitionEditorModule::SpawnContentBundleTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150455)

Комментарий исходника

```
Spawns the content bundle tab
```

<a id="sym-1150862"></a>

## FWorldPartitionEditorModule::Build

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 166 · prototype

```
bool FWorldPartitionEditorModule::Build(const FRunBuilderParams & InParams)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150452)

<a id="sym-1150863"></a>

## FWorldPartitionEditorModule::BuildMinimap

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 167 · prototype

```
bool FWorldPartitionEditorModule::BuildMinimap(const FRunBuilderParams & InParams)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150451)

<a id="sym-1150864"></a>

## FWorldPartitionEditorModule::BuildHLODs

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 168 · prototype

```
bool FWorldPartitionEditorModule::BuildHLODs(const FRunBuilderParams & InParams)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150450)

<a id="sym-1150865"></a>

## FWorldPartitionEditorModule::BuildLandscapeSplineMeshes

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 169 · prototype

```
bool FWorldPartitionEditorModule::BuildLandscapeSplineMeshes(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150453)

<a id="sym-1150866"></a>

## FWorldPartitionEditorModule::RunCommandletAsExternalProcess

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 172 · prototype

```
void FWorldPartitionEditorModule::RunCommandletAsExternalProcess(const FString & InCommandletArgs,const FText & InOperationDescription,int32 & OutResult,bool & bOutCancelled)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150446)

<a id="sym-1150867"></a>

## FWorldPartitionEditorModule::OnConvertMap

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 173 · prototype

```
void FWorldPartitionEditorModule::OnConvertMap()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150441)

<a id="sym-1150868"></a>

## FWorldPartitionEditorModule::OnIsCrossPluginReferenceAllowed

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 174 · prototype

```
bool FWorldPartitionEditorModule::OnIsCrossPluginReferenceAllowed(const FAssetData & ReferencingAssetData,const FAssetData & ReferencedAssetData)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150408)

<a id="sym-1150869"></a>

## FWorldPartitionEditorModule::OnCreateActorBrowserColumns

Source/Editor/WorldPartitionEditor/Public/WorldPartitionEditorModule.h, строка 175 · prototype

```
void FWorldPartitionEditorModule::OnCreateActorBrowserColumns(FSceneOutlinerInitializationOptions & InitOptions,UWorld * World)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150407)

<a id="sym-1150870"></a>

## FZenStausBarCommands::ActionList

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 58 · prototype

```
TSharedRef<FUICommandList> FZenStausBarCommands::ActionList(new FUICommandList ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1150871"></a>

## FZenStausBarCommands::FZenStausBarCommands

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 69 · function

```
FZenStausBarCommands::FZenStausBarCommands()
```

AST · строки 69–77

```
70 Инициализирует — : TCommands<FZenStausBarCommands> ( "ZenSettings", NSLOCTEXT("Contexts", "Zen", "Zen"), "LevelEditor", FAppStyle::GetAppStyleSetName() )
77 Пустое тело функции.
```

<a id="sym-1150872"></a>

## FZenStausBarCommands::RegisterCommands

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 79 · function

```
void FZenStausBarCommands::RegisterCommands()
```

AST · строки 79–137

```
81 Записывает в ServiceInstanceManager значение MakeShared<UE::Zen::FServiceInstanceManager>()
83 Вызывает UI_COMMAND(ChangeCacheSettings, "Cache Settings", "Opens a dialog to change Cache settings.", EUserInterfaceActionType::Button, FInputChord())
84 Вызывает UI_COMMAND(ViewCacheStatistics, "Cache Statistics", "Opens the Cache Statistics panel.", EUserInterfaceActionType::Button, FInputChord())
85 Вызывает UI_COMMAND(ViewResourceUsage, "Cache Resource Usage", "Opens the Cache Resource Usage panel.", EUserInterfaceActionType::Button, FInputChord())
86 Вызывает UI_COMMAND(ViewServerStatus, "Server Status", "Opens the Zen Server Status panel.", EUserInterfaceActionType::Button, FInputChord())
87 Вызывает UI_COMMAND(ViewZenStore, "View Store", "Opens the Zen Store page in your browser.", EUserInterfaceActionType::Button, FInputChord())
88 Вызывает UI_COMMAND(LaunchZenDashboard, "Launch Dashboard", "Launches the Zen Dashboard utility.", EUserInterfaceActionType::Button, FInputChord())
89 Вызывает UI_COMMAND(StartZenServer, "Start Server", "Starts the Zen Server.", EUserInterfaceActionType::Button, FInputChord())
90 Вызывает UI_COMMAND(StopZenServer, "Stop Server", "Stops the Zen Server.", EUserInterfaceActionType::Button, FInputChord())
91 Вызывает UI_COMMAND(RestartZenServer, "Restart Server", "Restarts the Zen Server.", EUserInterfaceActionType::Button, FInputChord())
93 Вызывает ActionList->MapAction( ChangeCacheSettings, FExecuteAction::CreateStatic(&FZenStausBarCommands::ChangeCacheSettings_Clicked) )
98 Вызывает ActionList->MapAction( ViewCacheStatistics, FExecuteAction::CreateStatic(&FZenStausBarCommands::ViewCacheStatistics_Clicked) )
103 Вызывает ActionList->MapAction( ViewResourceUsage, FExecuteAction::CreateStatic(&FZenStausBarCommands::ViewResourceUsage_Clicked) )
108 Вызывает ActionList->MapAction( ViewServerStatus, FExecuteAction::CreateStatic(&FZenStausBarCommands::ViewServerStatus_Clicked) )
113 Вызывает ActionList->MapAction( ViewZenStore, FExecuteAction::CreateStatic(&FZenStausBarCommands::ViewZenStore_Clicked) )
118 Вызывает ActionList->MapAction( LaunchZenDashboard, FExecuteAction::CreateStatic(&FZenStausBarCommands::LaunchZenDashboard_Clicked) )
123 Вызывает ActionList->MapAction( StartZenServer, FExecuteAction::CreateStatic(&FZenStausBarCommands::StartZenServer_Clicked) )
128 Вызывает ActionList->MapAction( StopZenServer, FExecuteAction::CreateStatic(&FZenStausBarCommands::StopZenServer_Clicked) )
133 Вызывает ActionList->MapAction( RestartZenServer, FExecuteAction::CreateStatic(&FZenStausBarCommands::RestartZenServer_Clicked) )
```

<a id="sym-1150873"></a>

## FZenStausBarCommands::ChangeCacheSettings_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 139 · function

```
void FZenStausBarCommands::ChangeCacheSettings_Clicked()
```

AST · строки 139–142

```
141 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "Global")
```

<a id="sym-1150874"></a>

## FZenStausBarCommands::ViewCacheStatistics_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 144 · function

```
void FZenStausBarCommands::ViewCacheStatistics_Clicked()
```

AST · строки 144–148

```
146 Объявляет — FZenEditor& ZenEditor = FModuleManager::LoadModuleChecked<FZenEditor>("ZenEditor");
147 Вызывает ZenEditor.ShowCacheStatisticsTab()
```

<a id="sym-1150875"></a>

## FZenStausBarCommands::ViewResourceUsage_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 150 · function

```
void FZenStausBarCommands::ViewResourceUsage_Clicked()
```

AST · строки 150–154

```
152 Объявляет — FZenEditor& ZenEditor = FModuleManager::LoadModuleChecked<FZenEditor>("ZenEditor");
153 Вызывает ZenEditor.ShowResourceUsageTab()
```

<a id="sym-1150876"></a>

## FZenStausBarCommands::ViewServerStatus_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 156 · function

```
void FZenStausBarCommands::ViewServerStatus_Clicked()
```

AST · строки 156–160

```
158 Объявляет — FZenEditor& ZenEditor = FModuleManager::LoadModuleChecked<FZenEditor>("ZenEditor");
159 Вызывает ZenEditor.ShowZenServerStatusTab()
```

<a id="sym-1150877"></a>

## FZenStausBarCommands::StartZenServer_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 162 · function

```
void FZenStausBarCommands::StartZenServer_Clicked()
```

AST · строки 162–166

```
164 Объявляет — FZenEditor& ZenEditor = FModuleManager::LoadModuleChecked<FZenEditor>("ZenEditor");
165 Вызывает ZenEditor.StartZenServer()
```

<a id="sym-1150878"></a>

## FZenStausBarCommands::StopZenServer_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 168 · function

```
void FZenStausBarCommands::StopZenServer_Clicked()
```

AST · строки 168–172

```
170 Объявляет — FZenEditor& ZenEditor = FModuleManager::LoadModuleChecked<FZenEditor>("ZenEditor");
171 Вызывает ZenEditor.StopZenServer()
```

<a id="sym-1150879"></a>

## FZenStausBarCommands::RestartZenServer_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 174 · function

```
void FZenStausBarCommands::RestartZenServer_Clicked()
```

AST · строки 174–178

```
176 Объявляет — FZenEditor& ZenEditor = FModuleManager::LoadModuleChecked<FZenEditor>("ZenEditor");
177 Вызывает ZenEditor.RestartZenServer()
```

<a id="sym-1150880"></a>

## FZenStausBarCommands::ViewZenStore_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 180 · function

```
void FZenStausBarCommands::ViewZenStore_Clicked()
```

AST · строки 180–190

```
182 Объявляет — using namespace UE::Zen;
183 Объявляет — TSharedPtr<FZenServiceInstance> ServerInstance = ServiceInstanceManager.Get()->GetZenServiceInstance();
185 Если (ServerInstance.IsValid())
187   Объявляет — FString URL = ServerInstance->GetEndpoint().GetURL();
188   Вызывает FPlatformProcess::LaunchURL(*FString::Printf(TEXT("%s/dashboard/?"), *URL), nullptr, nullptr)
```

<a id="sym-1150881"></a>

## FZenStausBarCommands::LaunchZenDashboard_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 192 · function

```
void FZenStausBarCommands::LaunchZenDashboard_Clicked()
```

AST · строки 192–196

```
194 Объявляет — using namespace UE::Zen;
195 Вызывает FZenDashboardLauncher::Get()->StartZenDashboard(FZenDashboardLauncher::Get()->GetZenDashboardApplicationPath())
```

<a id="sym-1150882"></a>

## SZenStatusBarWidget::CreateStatusBarMenu

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 199 · function

```
TSharedRef<SWidget> SZenStatusBarWidget::CreateStatusBarMenu()
```

AST · строки 199–298

```
201 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(ZenMenuName, NAME_None, EMultiBoxType::Menu, false);
204 Объявляет — FToolMenuSection& Section = Menu->AddSection(ZenMenuToolsSectionName, LOCTEXT("ZenMenuToolsSection", "Tools"));
206 Вызывает Section.AddMenuEntry( FZenStausBarCommands::Get().LaunchZenDashboard, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Zen.Dashboard.Icon") )
215 Объявляет — FToolMenuSection& Section = Menu->AddSection(ZenMenuServerSectionName, LOCTEXT("ZenMenuServerSection", "Server"));
217 Вызывает Section.AddMenuEntry( FZenStausBarCommands::Get().ViewServerStatus, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Zen.Server") )
225 Вызывает Section.AddSubMenu(TEXT("ZenServerActionSubMenu"), LOCTEXT("ZenServerActions", "Server Actions"), LOCTEXT("ZenServerActionsSubMenu", "Server Actions"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InSubMenu) { using namespace UE::Zen; TSharedPtr<FZenServiceInstance> ServerInstance = ServiceInstanceManager.Get()->GetZenServiceInstance(); FToolMenuSection& Section = InSubMenu->AddSection(NAME_None); if (ServerInstance.IsValid() && ServerInstance->IsServiceRunning()) { Section.AddMenuEntry( FZenStausBarCommands::Get().StopZenServer, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Zen.Server.Stop") ); Section.AddMenuEntry( FZenStausBarCommands::Get().RestartZenServer, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Zen.Server.Restart") ); } else { Section.AddMenuEntry( FZenStausBarCommands::Get().StartZenServer, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Zen.Server.Start") ); } }))
262 Объявляет — FToolMenuSection& Section = Menu->AddSection(ZenMenuStoreSectionName, LOCTEXT("ZenMenuStoreSection", "Store"));
264 Вызывает Section.AddMenuEntry( FZenStausBarCommands::Get().ViewZenStore, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Zen.Store") )
273 Объявляет — FToolMenuSection& Section = Menu->AddSection(ZenMenuCacheSectionName, LOCTEXT("ZenMenuDerivedDataSection", "Cache"));
275 Вызывает Section.AddMenuEntry( FZenStausBarCommands::Get().ViewCacheStatistics, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.Cache.Statistics") )
282 Вызывает Section.AddMenuEntry( FZenStausBarCommands::Get().ViewResourceUsage, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.ResourceUsage") )
289 Вызывает Section.AddMenuEntry( FZenStausBarCommands::Get().ChangeCacheSettings, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.Cache.Settings") )
297 Возвращает UToolMenus::Get()->GenerateWidget(ZenMenuName, FToolMenuContext(FZenStausBarCommands::ActionList))
```

<a id="sym-1150883"></a>

## SZenStatusBarWidget::CreateStatusBarMenu::__anon448227320102

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 227 · function

```
SZenStatusBarWidget::CreateStatusBarMenu::__anon448227320102(UToolMenu* InSubMenu)
```

Лямбда AST · строки 227–257

```
226 Захват лямбды — [this]
228 Объявляет — using namespace UE::Zen;
229 Объявляет — TSharedPtr<FZenServiceInstance> ServerInstance = ServiceInstanceManager.Get()->GetZenServiceInstance();
230 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection(NAME_None);
232 Если (ServerInstance.IsValid() && ServerInstance->IsServiceRunning())
234   Вызывает Section.AddMenuEntry( FZenStausBarCommands::Get().StopZenServer, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Zen.Server.Stop") )
241   Вызывает Section.AddMenuEntry( FZenStausBarCommands::Get().RestartZenServer, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Zen.Server.Restart") )
248 Иначе
250   Вызывает Section.AddMenuEntry( FZenStausBarCommands::Get().StartZenServer, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Zen.Server.Start") )
```

<a id="sym-1150884"></a>

## SZenStatusBarWidget::Construct

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 300 · function

```
void SZenStatusBarWidget::Construct(const FArguments & InArgs)
```

AST · строки 300–377

```
302 Записывает в ServiceInstanceManager значение MakeShared<UE::Zen::FServiceInstanceManager>()
304 Операция — this->ChildSlot [ SNew(SComboButton) .ContentPadding(FMargin(6.0f, 0.0f)) .MenuPlacement(MenuPlacement_AboveAnchor) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 3, 0) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this] { return GetServerStateBackgroundIcon(); }) .ToolTipText_Lambda([this] { return GetServerStateToolTipText(); }) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this] { return GetServerStateBadgeIcon(); }) .ToolTipText_Lambda([this] { return GetServerStateToolTipText(); }) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Zen.Status.Uploading")) .ColorAndOpacity_Lambda([this] { return IsUploading? FLinearColor::White.CopyWithNewOpacity(FMath::MakePulsatingValue(ElapsedUploadTime, 2)) : FLinearColor(0,0,0,0); }) .ToolTipText_Lambda([this] { return GetServerStateToolTipText(); }) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Zen.Status.Downloading")) .ColorAndOpacity_Lambda([this] { return IsDownloading ? FLinearColor::White.CopyWithNewOpacity(FMath::MakePulsatingValue(ElapsedDownloadTime, 2)) : FLinearColor(0, 0, 0, 0); }) .ToolTipText_Lambda([this] { return GetServerStateToolTipText(); }) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 10, 0) [ SNew(STextBlock) .Text_Lambda([this] { return GetTitleText(); }) .ToolTipText_Lambda([this] { return GetTitleToolTipText(); }) ] ] .OnGetMenuContent(FOnGetContent::CreateRaw(this, &SZenStatusBarWidget::CreateStatusBarMenu)) ]
375 Вызывает RegisterActiveTimer(0.2f, FWidgetActiveTimerDelegate::CreateSP(this, &SZenStatusBarWidget::UpdateBusyIndicator))
376 Вызывает RegisterActiveTimer(5.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SZenStatusBarWidget::UpdateWarnings))
```

<a id="sym-1150885"></a>

## SZenStatusBarWidget::Construct::__anon448227320202

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 327 · function

```
SZenStatusBarWidget::Construct::__anon448227320202
```

Лямбда AST · строки 327–327

```
327 Захват лямбды — [this]
327 Возвращает GetServerStateBackgroundIcon()
```

<a id="sym-1150886"></a>

## SZenStatusBarWidget::Construct::__anon448227320302

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 328 · function

```
SZenStatusBarWidget::Construct::__anon448227320302
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — [this]
328 Возвращает GetServerStateToolTipText()
```

<a id="sym-1150887"></a>

## SZenStatusBarWidget::Construct::__anon448227320402

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 337 · function

```
SZenStatusBarWidget::Construct::__anon448227320402
```

Лямбда AST · строки 337–337

```
337 Захват лямбды — [this]
337 Возвращает GetServerStateBadgeIcon()
```

<a id="sym-1150888"></a>

## SZenStatusBarWidget::Construct::__anon448227320502

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 338 · function

```
SZenStatusBarWidget::Construct::__anon448227320502
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — [this]
338 Возвращает GetServerStateToolTipText()
```

<a id="sym-1150889"></a>

## SZenStatusBarWidget::Construct::__anon448227320602

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 347 · function

```
SZenStatusBarWidget::Construct::__anon448227320602
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — [this]
347 Возвращает IsUploading? FLinearColor::White.CopyWithNewOpacity(FMath::MakePulsatingValue(ElapsedUploadTime, 2)) : FLinearColor(0,0,0,0)
```

<a id="sym-1150890"></a>

## SZenStatusBarWidget::Construct::__anon448227320702

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 348 · function

```
SZenStatusBarWidget::Construct::__anon448227320702
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [this]
348 Возвращает GetServerStateToolTipText()
```

<a id="sym-1150891"></a>

## SZenStatusBarWidget::Construct::__anon448227320802

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 357 · function

```
SZenStatusBarWidget::Construct::__anon448227320802
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — [this]
357 Возвращает IsDownloading ? FLinearColor::White.CopyWithNewOpacity(FMath::MakePulsatingValue(ElapsedDownloadTime, 2)) : FLinearColor(0, 0, 0, 0)
```

<a id="sym-1150892"></a>

## SZenStatusBarWidget::Construct::__anon448227320902

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 358 · function

```
SZenStatusBarWidget::Construct::__anon448227320902
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [this]
358 Возвращает GetServerStateToolTipText()
```

<a id="sym-1150893"></a>

## SZenStatusBarWidget::Construct::__anon448227320a02

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 368 · function

```
SZenStatusBarWidget::Construct::__anon448227320a02
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — [this]
368 Возвращает GetTitleText()
```

<a id="sym-1150894"></a>

## SZenStatusBarWidget::Construct::__anon448227320b02

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 369 · function

```
SZenStatusBarWidget::Construct::__anon448227320b02
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [this]
369 Возвращает GetTitleToolTipText()
```

<a id="sym-1150895"></a>

## SZenStatusBarWidget::UpdateBusyIndicator

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 379 · function

```
EActiveTimerReturnType SZenStatusBarWidget::UpdateBusyIndicator(double InCurrentTime,float InDeltaTime)
```

AST · строки 379–464

```
381 Объявляет — using namespace UE::Zen;
382 Объявляет — TSharedPtr<FZenServiceInstance> ServerInstance = ServiceInstanceManager.Get()->GetZenServiceInstance();
384 Объявляет — static int64 LastTotalHits=0;
385 Объявляет — static int64 LastTotalReads=0;
386 Объявляет — static int64 LastTotalWrites=0;
388 Если (ServerInstance.IsValid() && ServerInstance->IsServiceRunning())
390   Объявляет — FZenCacheStats CacheStats;
391   Вызывает ServerInstance->GetCacheStats(CacheStats)
393   Объявляет — FZenProjectStats ProjectStats;
394   Вызывает ServerInstance->GetProjectStats(ProjectStats)
396   Объявляет — const int64 TotalCacheHits = CacheStats.General.Hits + CacheStats.General.CidHits;
397   Объявляет — const int64 TotalCacheWrites = CacheStats.General.Writes + CacheStats.General.CidWrites;
398   Объявляет — const int64 TotalProjectReads = ProjectStats.General.Project.ReadCount + ProjectStats.General.Oplog.ReadCount;
399   Объявляет — const int64 TotalProjectWrites = ProjectStats.General.Project.ReadCount + ProjectStats.General.Oplog.ReadCount;
401   Объявляет — const int64 TotalHits = TotalCacheHits;
402   Объявляет — const int64 TotalReads = TotalProjectReads;
403   Объявляет — const int64 TotalWrites = TotalCacheWrites + TotalProjectWrites;
405   Записывает в IsRunning значение true
406   Записывает в IsDownloading значение CacheStats.Upstream.Reading
407   Записывает в IsUploading значение CacheStats.Upstream.Writing
408   Записывает в IsReading значение TotalReads > LastTotalReads
409   Записывает в IsWriting значение TotalWrites > LastTotalWrites
411   Записывает в LastTotalHits значение TotalHits
412   Записывает в LastTotalReads значение TotalReads
413   Записывает в LastTotalWrites значение TotalWrites
415 Иначе
417   Записывает в IsRunning значение false
418   Записывает в IsDownloading значение false
419   Записывает в IsUploading значение false
420   Записывает в IsReading значение false
421   Записывает в IsWriting значение false
423   Записывает в LastTotalHits значение 0
424   Записывает в LastTotalReads значение 0
425   Записывает в LastTotalWrites значение 0
428 Записывает в IsBusy значение IsUploading || IsDownloading || IsReading || IsWriting
430 Вызывает FDerivedDataInformation::UpdateRemoteCacheState()
432 Записывает в IsBusy значение GetDerivedDataCache()->AnyAsyncRequestsRemaining()
433 Записывает в IsUploading значение FDerivedDataInformation::IsUploading() && FDerivedDataInformation::GetRemoteCacheState() == ERemoteCacheState::Busy
434 Записывает в IsDownloading значение FDerivedDataInformation::IsDownloading() && FDerivedDataInformation::GetRemoteCacheState() == ERemoteCacheState::Busy
436 Если (IsUploading)
438   Обновляет ElapsedUploadTime операцией += с fmod(InDeltaTime,3600.0)
440 Иначе
442   Записывает в ElapsedUploadTime значение 0.0
445 Если (IsDownloading)
447   Обновляет ElapsedDownloadTime операцией += с fmod(InDeltaTime, 3600.0)
449 Иначе
451   Записывает в ElapsedDownloadTime значение 0.0
454 Если (IsBusy)
456   Обновляет ElapsedBusyTime операцией += с fmod(InDeltaTime, 3600.0)
458 Иначе
460   Записывает в ElapsedBusyTime значение 0
463 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1150896"></a>

## SZenStatusBarWidget::UpdateWarnings

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 466 · function

```
EActiveTimerReturnType SZenStatusBarWidget::UpdateWarnings(double InCurrentTime,float InDeltaTime)
```

AST · строки 466–514

```
468 Если ( FDerivedDataInformation::GetRemoteCacheState()== ERemoteCacheState::Warning )
470   Если ( NotificationItem.IsValid() == false || NotificationItem->GetCompletionState()== SNotificationItem::CS_None)
473     Объявляет — TPromise<TWeakPtr<SNotificationItem>> NotificationPromise;
475     Объявляет — FNotificationInfo Info(FDerivedDataInformation::GetRemoteCacheWarningMessage());
476     Записывает в Info.bUseSuccessFailIcons значение true
477     Записывает в Info.bFireAndForget значение false
478     Записывает в Info.bUseThrobber значение false
479     Записывает в Info.FadeOutDuration значение 0.0f
480     Записывает в Info.ExpireDuration значение 0.0f
482     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("OpenSettings", "Open Settings"), FText(), FSimpleDelegate::CreateLambda([NotificationFuture = NotificationPromise.GetFuture().Share()]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "Global"); TWeakPtr<SNotificationItem> NotificationPtr = NotificationFuture.Get(); if (TSharedPtr<SNotificationItem> Notification = NotificationPtr.Pin()) { Notification->SetCompletionState(SNotificationItem::CS_None); Notification->ExpireAndFadeout(); } }), SNotificationItem::ECompletionState::CS_Fail))
494     Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
496     Если (NotificationItem.IsValid())
498       Вызывает NotificationPromise.SetValue(NotificationItem)
499       Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
503 Иначе
506   Если (NotificationItem.IsValid())
508     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_None)
509     Вызывает NotificationItem->ExpireAndFadeout()
513 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1150897"></a>

## SZenStatusBarWidget::UpdateWarnings::__anon448227320c02

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 482 · function

```
SZenStatusBarWidget::UpdateWarnings::__anon448227320c02()
```

Лямбда AST · строки 482–491

```
482 Захват лямбды — [NotificationFuture = NotificationPromise.GetFuture().Share()]
483 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "Global")
485 Объявляет — TWeakPtr<SNotificationItem> NotificationPtr = NotificationFuture.Get();
486 Если (TSharedPtr<SNotificationItem> Notification = NotificationPtr.Pin())
488   Вызывает Notification->SetCompletionState(SNotificationItem::CS_None)
489   Вызывает Notification->ExpireAndFadeout()
```

<a id="sym-1150898"></a>

## SZenStatusBarWidget::GetTitleToolTipText

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 516 · function

```
FText SZenStatusBarWidget::GetTitleToolTipText() const
```

Возвращает результат GetServerStateToolTipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает GetServerStateToolTipText()
```

<a id="sym-1150899"></a>

## SZenStatusBarWidget::GetTitleText

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 521 · function

```
FText SZenStatusBarWidget::GetTitleText() const
```

Возвращает результат LOCTEXT с аргументами "ZenStatusBarName", "Zen Server". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает LOCTEXT("ZenStatusBarName", "Zen Server")
```

<a id="sym-1150900"></a>

## SZenStatusBarWidget::GetServerStateToolTipText

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 526 · function

```
FText SZenStatusBarWidget::GetServerStateToolTipText() const
```

AST · строки 526–540

```
528 Объявляет — FTextBuilder DescBuilder;
530 Если (IsRunning)
532   Вызывает DescBuilder.AppendLineFormat(LOCTEXT("ZenServerStaus", "{0}"), FText::FromString(IsBusy ? TEXT("Busy") : TEXT("Idle")))
534 Иначе
536   Вызывает DescBuilder.AppendLineFormat(LOCTEXT("ZenServerStaus", "{0}"), FText::FromString(TEXT("Stopped")))
539 Возвращает DescBuilder.ToText()
```

<a id="sym-1150901"></a>

## SZenStatusBarWidget::GetServerStateBackgroundIcon

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 542 · function

```
const FSlateBrush * SZenStatusBarWidget::GetServerStateBackgroundIcon() const
```

AST · строки 542–550

```
544 Если (IsRunning)
546   Возвращает IsBusy ? FAppStyle::Get().GetBrush("Zen.Status.BusyBG") : FAppStyle::Get().GetBrush("Zen.Status.IdleBG")
549 Возвращает FAppStyle::Get().GetBrush("Zen.Status.UnavailableBG")
```

<a id="sym-1150902"></a>

## SZenStatusBarWidget::GetServerStateBadgeIcon

Source/Editor/ZenEditor/Private/SZenStatusBar.cpp, строка 552 · function

```
const FSlateBrush * SZenStatusBarWidget::GetServerStateBadgeIcon() const
```

AST · строки 552–560

```
554 Если (IsRunning)
556   Возвращает IsBusy ? FAppStyle::Get().GetBrush("Zen.Status.Busy") : FAppStyle::Get().GetBrush("Zen.Status.Idle")
559 Возвращает FAppStyle::Get().GetBrush("Zen.Status.Unavailable")
```

<a id="sym-1150903"></a>

## FZenStausBarCommands::FZenStausBarCommands

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 25 · prototype

```
FZenStausBarCommands::FZenStausBarCommands()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150871)

<a id="sym-1150904"></a>

## FZenStausBarCommands::RegisterCommands

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 27 · prototype

```
void FZenStausBarCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150872)

<a id="sym-1150905"></a>

## FZenStausBarCommands::ChangeCacheSettings_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 31 · prototype

```
void FZenStausBarCommands::ChangeCacheSettings_Clicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150873)

<a id="sym-1150906"></a>

## FZenStausBarCommands::ViewCacheStatistics_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 32 · prototype

```
void FZenStausBarCommands::ViewCacheStatistics_Clicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150874)

<a id="sym-1150907"></a>

## FZenStausBarCommands::ViewResourceUsage_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 33 · prototype

```
void FZenStausBarCommands::ViewResourceUsage_Clicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150875)

<a id="sym-1150908"></a>

## FZenStausBarCommands::ViewServerStatus_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 34 · prototype

```
void FZenStausBarCommands::ViewServerStatus_Clicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150876)

<a id="sym-1150909"></a>

## FZenStausBarCommands::ViewZenStore_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 35 · prototype

```
void FZenStausBarCommands::ViewZenStore_Clicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150880)

<a id="sym-1150910"></a>

## FZenStausBarCommands::LaunchZenDashboard_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 36 · prototype

```
void FZenStausBarCommands::LaunchZenDashboard_Clicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150881)

<a id="sym-1150911"></a>

## FZenStausBarCommands::StartZenServer_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 37 · prototype

```
void FZenStausBarCommands::StartZenServer_Clicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150877)

<a id="sym-1150912"></a>

## FZenStausBarCommands::StopZenServer_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 38 · prototype

```
void FZenStausBarCommands::StopZenServer_Clicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150878)

<a id="sym-1150913"></a>

## FZenStausBarCommands::RestartZenServer_Clicked

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 39 · prototype

```
void FZenStausBarCommands::RestartZenServer_Clicked()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150879)

<a id="sym-1150914"></a>

## SZenStatusBarWidget::SLATE_BEGIN_ARGS

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 60 · function

```
SZenStatusBarWidget::SLATE_BEGIN_ARGS(SZenStatusBarWidget)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1150915"></a>

## SZenStatusBarWidget::SLATE_END_ARGS

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 61 · prototype

```
SZenStatusBarWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1150916"></a>

## SZenStatusBarWidget::GetTitleToolTipText

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 67 · prototype

```
FText SZenStatusBarWidget::GetTitleToolTipText() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150898)

<a id="sym-1150917"></a>

## SZenStatusBarWidget::GetTitleText

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 68 · prototype

```
FText SZenStatusBarWidget::GetTitleText() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150899)

<a id="sym-1150918"></a>

## SZenStatusBarWidget::GetServerStateToolTipText

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 70 · prototype

```
FText SZenStatusBarWidget::GetServerStateToolTipText() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150900)

<a id="sym-1150919"></a>

## SZenStatusBarWidget::GetServerStateBadgeIcon

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 71 · prototype

```
const FSlateBrush * SZenStatusBarWidget::GetServerStateBadgeIcon() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150902)

<a id="sym-1150920"></a>

## SZenStatusBarWidget::GetServerStateBackgroundIcon

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 72 · prototype

```
const FSlateBrush * SZenStatusBarWidget::GetServerStateBackgroundIcon() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150901)

<a id="sym-1150921"></a>

## SZenStatusBarWidget::CreateStatusBarMenu

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 74 · prototype

```
TSharedRef<SWidget> SZenStatusBarWidget::CreateStatusBarMenu()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150882)

<a id="sym-1150922"></a>

## SZenStatusBarWidget::UpdateBusyIndicator

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 75 · prototype

```
EActiveTimerReturnType SZenStatusBarWidget::UpdateBusyIndicator(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150895)

<a id="sym-1150923"></a>

## SZenStatusBarWidget::UpdateWarnings

Source/Editor/ZenEditor/Private/SZenStatusBar.h, строка 76 · prototype

```
EActiveTimerReturnType SZenStatusBarWidget::UpdateWarnings(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150896)

<a id="sym-1150924"></a>

## UE::Zen::DEFINE_LOG_CATEGORY_STATIC

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.cpp, строка 16 · prototype

```
UE::Zen::DEFINE_LOG_CATEGORY_STATIC(LogZenDashboardLauncher,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1150925"></a>

## UE::Zen::FZenDashboardLauncher::FZenDashboardLauncher

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.cpp, строка 20 · function

```
UE::Zen::FZenDashboardLauncher::FZenDashboardLauncher()
```

AST · строки 20–23

```
21 Пустое тело функции.
```

<a id="sym-1150926"></a>

## UE::Zen::FZenDashboardLauncher::~FZenDashboardLauncher

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.cpp, строка 25 · function

```
UE::Zen::FZenDashboardLauncher::~FZenDashboardLauncher()
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-1150927"></a>

## UE::Zen::FZenDashboardLauncher::GetZenDashboardApplicationPath

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.cpp, строка 30 · function

```
FString UE::Zen::FZenDashboardLauncher::GetZenDashboardApplicationPath()
```

AST · строки 30–34

```
32 Объявляет — FString Path = FPlatformProcess::GenerateApplicationPath(TEXT("ZenDashboard"), EBuildConfiguration::Development);
33 Возвращает FPaths::ConvertRelativePathToFull(Path)
```

<a id="sym-1150928"></a>

## UE::Zen::FZenDashboardLauncher::StartZenDashboard

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.cpp, строка 36 · function

```
void UE::Zen::FZenDashboardLauncher::StartZenDashboard(const FString & Path,const FString & Parameters)
```

AST · строки 36–40

```
38 Объявляет — auto Callback = [](const EStartZenDashboardResult Result) {};
39 Вызывает StartZenDashboard(Path, Parameters, Callback)
```

<a id="sym-1150929"></a>

## UE::Zen::FZenDashboardLauncher::StartZenDashboard::__anonded140e00102

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.cpp, строка 38 · function

```
UE::Zen::FZenDashboardLauncher::StartZenDashboard::__anonded140e00102(const EStartZenDashboardResult Result)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Пустое тело функции.
```

<a id="sym-1150930"></a>

## UE::Zen::FZenDashboardLauncher::StartZenDashboard

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.cpp, строка 42 · function

```
void UE::Zen::FZenDashboardLauncher::StartZenDashboard(const FString & Path,const FString & Parameters,StartZenDashboardCallback Callback)
```

AST · строки 42–72

```
44 Если (!FPaths::FileExists(Path))
46   Вызывает BuildZenDashboard(Path, Parameters, Callback)
47   Завершает вызов без значения
50 Объявляет — constexpr bool bLaunchDetached = true;
51 Объявляет — constexpr bool bLaunchHidden = false;
52 Объявляет — constexpr bool bLaunchReallyHidden = false;
54 Объявляет — uint32 ProcessID = 0;
55 Объявляет — const int32 PriorityModifier = 0;
57 Объявляет — const TCHAR* OptionalWorkingDirectory = nullptr;
59 Объявляет — void* PipeWriteChild = nullptr;
60 Объявляет — void* PipeReadChild = nullptr;
61 Записывает в ZenDashboardHandle значение FPlatformProcess::CreateProc(*Path, *Parameters, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild)
63 Если (ZenDashboardHandle.IsValid())
65   Вызывает UE_LOGF(LogZenDashboardLauncher, Log, "Launched Zen Dashboard executable: %ls %ls", *Path, *Parameters)
66   Вызывает Callback(EStartZenDashboardResult::Completed)
68 Иначе
70   Вызывает Callback(EStartZenDashboardResult::LaunchFailed)
```

<a id="sym-1150931"></a>

## UE::Zen::FZenDashboardLauncher::CloseZenDashboard

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.cpp, строка 74 · function

```
void UE::Zen::FZenDashboardLauncher::CloseZenDashboard()
```

AST · строки 74–84

```
76 Если (ZenDashboardHandle.IsValid())
78   Вызывает FPlatformProcess::TerminateProc(ZenDashboardHandle)
80 Иначе
82   Вызывает UE_LOGF(LogZenDashboardLauncher, Log, "Could not find the Zen Dashboard process handler")
```

<a id="sym-1150932"></a>

## UE::Zen::FZenDashboardLauncher::BuildZenDashboard

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.cpp, строка 86 · function

```
void UE::Zen::FZenDashboardLauncher::BuildZenDashboard(const FString & Path,const FString & LaunchParameters,StartZenDashboardCallback Callback)
```

AST · строки 86–121

```
88 Вызывает UE_LOGF(LogZenDashboardLauncher, Log, "Could not find the Zen Dashboard executable: %ls. Attempting to build Zen Dashboard.", *Path)
90 Объявляет — FString Arguments;
91 Ветка препроцессора — #if PLATFORM_WINDOWS
92   Объявляет — FText PlatformName = LOCTEXT("PlatformName_Windows", "Windows");
93   Записывает в Arguments значение TEXT("BuildTarget -Target=ZenDashboard -Platform=Win64")
94   Ветка препроцессора — #elif PLATFORM_MAC
95     Объявляет — FText PlatformName = LOCTEXT("PlatformName_Mac", "Mac");
96     Записывает в Arguments значение TEXT("BuildTarget -Target=ZenDashboard -Platform=Mac")
97     Ветка препроцессора — #elif PLATFORM_LINUX
98       Объявляет — FText PlatformName = LOCTEXT("PlatformName_Linux", "Linux");
99       Записывает в Arguments значение TEXT("BuildTarget -Target=ZenDashboard -Platform=Linux")
102 Вызывает IUATHelperModule::Get().CreateUatTask(Arguments, PlatformName, LOCTEXT("BuildingZenDashboard", "Building Zen Dashboard"), LOCTEXT("BuildZenDashboardTask", "Build Zen Dashboard Task"), FAppStyle::GetBrush(TEXT("MainFrame.CookContent")), nullptr, [this, Path, LaunchParameters, Callback](FString Result, double Time) { if (Result.Equals(TEXT("Completed"))) { #if PLATFORM_MAC // On Mac we genereate the path again so that it includes the newly built executable. FString NewPath = GetZenDashboardApplicationPath(); this->StartZenDashboard(NewPath, LaunchParameters, Callback); #else this->StartZenDashboard(Path, LaunchParameters, Callback); #endif } else { Callback(EStartZenDashboardResult::BuildFailed); } })
```

<a id="sym-1150933"></a>

## UE::Zen::FZenDashboardLauncher::BuildZenDashboard::__anonded140e00202

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.cpp, строка 105 · function

```
UE::Zen::FZenDashboardLauncher::BuildZenDashboard::__anonded140e00202(FString Result, double Time)
```

Лямбда AST · строки 105–120

```
104 Захват лямбды — [this, Path, LaunchParameters, Callback]
106 Если (Result.Equals(TEXT("Completed")))
108   Ветка препроцессора — #if PLATFORM_MAC
110     Объявляет — FString NewPath = GetZenDashboardApplicationPath();
111     Вызывает this->StartZenDashboard(NewPath, LaunchParameters, Callback)
112     Ветка препроцессора — #else
113       Вызывает this->StartZenDashboard(Path, LaunchParameters, Callback)
116 Иначе
118   Вызывает Callback(EStartZenDashboardResult::BuildFailed)
```

<a id="sym-1150934"></a>

## UE::Zen::FZenDashboardLauncher::FZenDashboardLauncher

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.h, строка 25 · prototype

```
UE_API UE::Zen::FZenDashboardLauncher::FZenDashboardLauncher()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150925)

<a id="sym-1150935"></a>

## UE::Zen::FZenDashboardLauncher::~FZenDashboardLauncher

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.h, строка 26 · prototype

```
UE_API UE::Zen::FZenDashboardLauncher::~FZenDashboardLauncher()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150926)

<a id="sym-1150936"></a>

## UE::Zen::FZenDashboardLauncher::Get

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.h, строка 28 · function

```
const TSharedPtr<FZenDashboardLauncher> & UE::Zen::FZenDashboardLauncher::Get()
```

Границы Ctags · строки 28–35

```
30 Если (!Instance)
32   Записывает в Instance значение MakeShared<FZenDashboardLauncher>()
34 Возвращает Instance
```

<a id="sym-1150937"></a>

## UE::Zen::FZenDashboardLauncher::GetZenDashboardApplicationPath

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.h, строка 40 · prototype

```
UE_API FString UE::Zen::FZenDashboardLauncher::GetZenDashboardApplicationPath()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150927)

Комментарий исходника

```
Returns the full path to ZenDashboard.exe for the current engine installation
```

<a id="sym-1150938"></a>

## UE::Zen::FZenDashboardLauncher::StartZenDashboard

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.h, строка 48 · prototype

```
UE_API void UE::Zen::FZenDashboardLauncher::StartZenDashboard(const FString & Path,const FString & Parameters=TEXT (""))
```

[Разбор связанной реализации](symbols-1151.md#sym-1150928)

Комментарий исходника

```
Launches the ZenDashboard executable from the given Path, displays an editor message if it fails.
If the executable is not found, a build process is started.
@param Path The full filename of ZenDashboard.exe to launch
@param Parameters The command line parameters to use when launching the exe
```

<a id="sym-1150939"></a>

## UE::Zen::FZenDashboardLauncher::StartZenDashboard

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.h, строка 57 · prototype

```
UE_API void UE::Zen::FZenDashboardLauncher::StartZenDashboard(const FString & Path,const FString & Parameters,StartZenDashboardCallback Callback)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150930)

Комментарий исходника

```
Launches the ZenDashboard executable from the given Path, displays an editor message if it fails.
If the executable is not found, a build process is started.
@param Path The full filename of ZenDashboard.exe to launch
@param Parameters The command line parameters to use when launching the exe
@param Callback A Callback that will be called when the launch process is completed.
```

<a id="sym-1150940"></a>

## UE::Zen::FZenDashboardLauncher::CloseZenDashboard

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.h, строка 62 · prototype

```
UE_API void UE::Zen::FZenDashboardLauncher::CloseZenDashboard()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150931)

Комментарий исходника

```
Closes ZenDashboard.exe.
```

<a id="sym-1150941"></a>

## UE::Zen::FZenDashboardLauncher::BuildZenDashboard

Source/Editor/ZenEditor/Private/ZenDashboardLauncher.h, строка 69 · prototype

```
UE_API void UE::Zen::FZenDashboardLauncher::BuildZenDashboard(const FString & Path,const FString & LaunchParameters,StartZenDashboardCallback Callback)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150932)

Комментарий исходника

```
Attempts building ZenDashboard via UAT, will launch with forwarded parameters if successful.
Assumes that the ZenDashboard Executable in path belongs to this engine.
```

<a id="sym-1150942"></a>

## IMPLEMENT_MODULE

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FZenEditor,ZenEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1150943"></a>

## FZenEditor::StartupModule

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 25 · function

```
void FZenEditor::StartupModule()
```

AST · строки 25–62

```
27 Объявляет — const FSlateIcon ResourceUsageIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.ResourceUsage");
29 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(DerivedDataResourceUsageTabName, FOnSpawnTab::CreateRaw(this, &FZenEditor::CreateResourceUsageTab)) .SetDisplayName(LOCTEXT("DerivedDataResourceUsageTabTitle", "Resource Usage")) .SetTooltipText(LOCTEXT("DerivedDataResourceUsageTabToolTipText", "Derived Data Resource Usage")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(ResourceUsageIcon)
35 Объявляет — const FSlateIcon CacheStatisticsIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.Cache.Statistics");
37 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(DerivedDataCacheStatisticsTabName, FOnSpawnTab::CreateRaw(this, &FZenEditor::CreateCacheStatisticsTab)) .SetDisplayName(LOCTEXT("DerivedDataCacheStatisticsTabTitle", "Cache Statistics")) .SetTooltipText(LOCTEXT("DerivedDataCacheStatisticsTabToolTipText", "Derived Data Cache Statistics")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(CacheStatisticsIcon)
43 Объявляет — const FSlateIcon ZenServerIcon(FAppStyle::GetAppStyleSetName(), "Zen.Server");
45 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ZenServerStatusTabName, FOnSpawnTab::CreateRaw(this, &FZenEditor::CreateZenServerStatusTab)) .SetDisplayName(LOCTEXT("ZenServerStatusTabTitle", "Zen Server Status")) .SetTooltipText(LOCTEXT("ZenServerStatusTabToolTipText", "Zen Server Status")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(ZenServerIcon)
51 Ветка препроцессора — #if WITH_RELOAD
53   Если (IsReloadActive() && FSlateApplication::IsInitialized())
55     Вызывает ShowCacheStatisticsTab()
56     Вызывает ShowResourceUsageTab()
57     Вызывает ShowZenServerStatusTab()
61 Вызывает FZenStausBarCommands::Register()
```

<a id="sym-1150944"></a>

## FZenEditor::ShutdownModule

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 64 · function

```
void FZenEditor::ShutdownModule()
```

AST · строки 64–91

```
66 Если (FSlateApplication::IsInitialized())
68   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DerivedDataResourceUsageTabName)
70   Если (ResourceUsageTab.IsValid())
72     Вызывает ResourceUsageTab.Pin()->RequestCloseTab()
75   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DerivedDataCacheStatisticsTabName)
77   Если (CacheStatisticsTab.IsValid())
79     Вызывает CacheStatisticsTab.Pin()->RequestCloseTab()
82   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ZenServerStatusTabName)
84   Если (ZenServerStatusTab.IsValid())
86     Вызывает ZenServerStatusTab.Pin()->RequestCloseTab()
90 Вызывает FZenStausBarCommands::Unregister()
```

<a id="sym-1150945"></a>

## FZenEditor::IsZenEnabled

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 93 · function

```
bool FZenEditor::IsZenEnabled() const
```

Возвращает результат UE::Zen::IsDefaultServicePresent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает UE::Zen::IsDefaultServicePresent()
```

<a id="sym-1150946"></a>

## FZenEditor::CreateStatusBarWidget

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 98 · function

```
TSharedRef<SWidget> FZenEditor::CreateStatusBarWidget()
```

Возвращает результат SNew с аргументами SZenStatusBarWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает SNew(SZenStatusBarWidget)
```

<a id="sym-1150947"></a>

## FZenEditor::CreateResourceUsageDialog

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 103 · function

```
TSharedPtr<SWidget> FZenEditor::CreateResourceUsageDialog()
```

Возвращает результат SNew с аргументами SDerivedDataResourceUsageDialog. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает SNew(SDerivedDataResourceUsageDialog)
```

<a id="sym-1150948"></a>

## FZenEditor::CreateResourceUsageTab

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 108 · function

```
TSharedRef<SDockTab> FZenEditor::CreateResourceUsageTab(const FSpawnTabArgs & Args)
```

AST · строки 108–115

```
110 Возвращает SAssignNew(ResourceUsageTab, SDockTab) .TabRole(ETabRole::NomadTab) [ CreateResourceUsageDialog().ToSharedRef() ]
```

<a id="sym-1150949"></a>

## FZenEditor::ShowResourceUsageTab

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 117 · function

```
void FZenEditor::ShowResourceUsageTab()
```

AST · строки 117–120

```
119 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(DerivedDataResourceUsageTabName))
```

<a id="sym-1150950"></a>

## FZenEditor::CreateCacheStatisticsDialog

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 122 · function

```
TSharedPtr<SWidget> FZenEditor::CreateCacheStatisticsDialog()
```

Возвращает результат SNew с аргументами SDerivedDataCacheStatisticsDialog. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает SNew(SDerivedDataCacheStatisticsDialog)
```

<a id="sym-1150951"></a>

## FZenEditor::CreateCacheStatisticsTab

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 127 · function

```
TSharedRef<SDockTab> FZenEditor::CreateCacheStatisticsTab(const FSpawnTabArgs & Args)
```

AST · строки 127–134

```
129 Возвращает SAssignNew(CacheStatisticsTab, SDockTab) .TabRole(ETabRole::NomadTab) [ CreateCacheStatisticsDialog().ToSharedRef() ]
```

<a id="sym-1150952"></a>

## FZenEditor::ShowCacheStatisticsTab

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 136 · function

```
void FZenEditor::ShowCacheStatisticsTab()
```

AST · строки 136–139

```
138 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(DerivedDataCacheStatisticsTabName))
```

<a id="sym-1150953"></a>

## FZenEditor::CreateZenStoreDialog

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 141 · function

```
TSharedPtr<SWidget> FZenEditor::CreateZenStoreDialog()
```

Возвращает результат SNew с аргументами SZenStoreStausDialog. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает SNew(SZenStoreStausDialog)
```

<a id="sym-1150954"></a>

## FZenEditor::ShowZenServerStatusTab

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 146 · function

```
void FZenEditor::ShowZenServerStatusTab()
```

AST · строки 146–149

```
148 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(ZenServerStatusTabName))
```

<a id="sym-1150955"></a>

## FZenEditor::CreateZenServerStatusTab

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 151 · function

```
TSharedRef<SDockTab> FZenEditor::CreateZenServerStatusTab(const FSpawnTabArgs & Args)
```

AST · строки 151–158

```
153 Возвращает SAssignNew(ZenServerStatusTab, SDockTab) .TabRole(ETabRole::NomadTab) [ CreateZenStoreDialog().ToSharedRef() ]
```

<a id="sym-1150956"></a>

## FZenEditor::StartZenServer

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 160 · function

```
void FZenEditor::StartZenServer()
```

AST · строки 160–167

```
162 Объявляет — UE::Zen::FZenLocalServiceRunContext RunContext;
163 Если (UE::Zen::TryGetLocalServiceRunContext(RunContext))
165   Вызывает UE::Zen::StartLocalService(RunContext)
```

<a id="sym-1150957"></a>

## FZenEditor::StopZenServer

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 169 · function

```
void FZenEditor::StopZenServer()
```

AST · строки 169–176

```
171 Объявляет — UE::Zen::FZenLocalServiceRunContext RunContext;
172 Если (UE::Zen::TryGetLocalServiceRunContext(RunContext))
174   Вызывает UE::Zen::StopLocalService(*RunContext.GetDataPath())
```

<a id="sym-1150958"></a>

## FZenEditor::RestartZenServer

Source/Editor/ZenEditor/Private/ZenEditor.cpp, строка 178 · function

```
void FZenEditor::RestartZenServer()
```

AST · строки 178–182

```
180 Вызывает StopZenServer()
181 Вызывает StartZenServer()
```

<a id="sym-1150959"></a>

## FZenEditor::StartupModule

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 30 · prototype

```
UE_API void FZenEditor::StartupModule()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150943)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1150960"></a>

## FZenEditor::ShutdownModule

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 35 · prototype

```
UE_API void FZenEditor::ShutdownModule()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150944)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1150961"></a>

## FZenEditor::IsZenEnabled

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 37 · prototype

```
UE_API bool FZenEditor::IsZenEnabled() const
```

[Разбор связанной реализации](symbols-1151.md#sym-1150945)

<a id="sym-1150962"></a>

## FZenEditor::CreateStatusBarWidget

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 38 · prototype

```
UE_API TSharedRef<SWidget> FZenEditor::CreateStatusBarWidget()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150946)

<a id="sym-1150963"></a>

## FZenEditor::ShowResourceUsageTab

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 40 · prototype

```
UE_API void FZenEditor::ShowResourceUsageTab()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150949)

<a id="sym-1150964"></a>

## FZenEditor::ShowCacheStatisticsTab

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 41 · prototype

```
UE_API void FZenEditor::ShowCacheStatisticsTab()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150952)

<a id="sym-1150965"></a>

## FZenEditor::ShowZenServerStatusTab

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 42 · prototype

```
UE_API void FZenEditor::ShowZenServerStatusTab()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150954)

<a id="sym-1150966"></a>

## FZenEditor::StartZenServer

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 43 · prototype

```
UE_API void FZenEditor::StartZenServer()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150956)

<a id="sym-1150967"></a>

## FZenEditor::StopZenServer

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 44 · prototype

```
UE_API void FZenEditor::StopZenServer()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150957)

<a id="sym-1150968"></a>

## FZenEditor::RestartZenServer

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 45 · prototype

```
UE_API void FZenEditor::RestartZenServer()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150958)

<a id="sym-1150969"></a>

## FZenEditor::CreateResourceUsageDialog

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 49 · prototype

```
UE_API TSharedPtr<SWidget> FZenEditor::CreateResourceUsageDialog()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150947)

<a id="sym-1150970"></a>

## FZenEditor::CreateCacheStatisticsDialog

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 50 · prototype

```
UE_API TSharedPtr<SWidget> FZenEditor::CreateCacheStatisticsDialog()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150950)

<a id="sym-1150971"></a>

## FZenEditor::CreateZenStoreDialog

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 51 · prototype

```
UE_API TSharedPtr<SWidget> FZenEditor::CreateZenStoreDialog()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150953)

<a id="sym-1150972"></a>

## FZenEditor::CreateResourceUsageTab

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 53 · prototype

```
UE_API TSharedRef<SDockTab> FZenEditor::CreateResourceUsageTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150948)

<a id="sym-1150973"></a>

## FZenEditor::CreateCacheStatisticsTab

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 54 · prototype

```
UE_API TSharedRef<SDockTab> FZenEditor::CreateCacheStatisticsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150951)

<a id="sym-1150974"></a>

## FZenEditor::CreateZenServerStatusTab

Source/Editor/ZenEditor/Public/ZenEditor.h, строка 55 · prototype

```
UE_API TSharedRef<SDockTab> FZenEditor::CreateZenServerStatusTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150955)

<a id="sym-1150975"></a>

## LiveLinkHub::PluginHelpers::GetPluginConfigPath

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.cpp, строка 19 · function

```
FString LiveLinkHub::PluginHelpers::GetPluginConfigPath()
```

Границы Ctags · строки 19–41

```
22 Если (FPaths::ShouldSaveToUserDir() || FApp::IsEngineInstalled())
25   Возвращает FPaths::Combine( FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), *FString(TEXT("LiveLinkHub_")) + FEngineVersion::Current().ToString(EVersionComponent::Minor), TEXT("Config"), TEXT("LiveLinkHubPlugins.ini") )
33 Иначе
35   Возвращает FPaths::Combine( *FPaths::EngineConfigDir(), TEXT("LiveLinkHub"), TEXT("LiveLinkHubPlugins.ini") )
```

<a id="sym-1150976"></a>

## LiveLinkHub::PluginHelpers::ReadPluginDirectoriesFromConfig

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.cpp, строка 43 · function

```
void LiveLinkHub::PluginHelpers::ReadPluginDirectoriesFromConfig(TArray<FString> & OutDirectories)
```

Границы Ctags · строки 43–48

```
45 Объявляет — FConfigFile ConfigFile;
46 Вызывает ConfigFile.Read(GetPluginConfigPath())
47 Вызывает ConfigFile.GetArray(ConfigSection, ConfigKey, OutDirectories)
```

<a id="sym-1150977"></a>

## LiveLinkHub::PluginHelpers::WritePluginDirectoriesToConfig

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.cpp, строка 50 · function

```
void LiveLinkHub::PluginHelpers::WritePluginDirectoriesToConfig(const TArray<FString> & InDirectories)
```

Границы Ctags · строки 50–62

```
52 Объявляет — FConfigFile ConfigFile;
53 Вызывает ConfigFile.Read(GetPluginConfigPath())
55 Вызывает ConfigFile.ResetKeyInSection(ConfigSection, ConfigKey)
56 Перебор — for (const FString& Directory : InDirectories)
58   Вызывает ConfigFile.AddUniqueToSection(ConfigSection, ConfigKey, Directory)
61 Вызывает ConfigFile.Write(GetPluginConfigPath())
```

<a id="sym-1150978"></a>

## LiveLinkHub::PluginHelpers::RestoreSavedPluginDirectories

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.cpp, строка 64 · function

```
void LiveLinkHub::PluginHelpers::RestoreSavedPluginDirectories()
```

Границы Ctags · строки 64–82

```
66 Объявляет — TArray<FString> SavedDirectories;
67 Вызывает ReadPluginDirectoriesFromConfig(SavedDirectories)
69 Объявляет — bool bPluginPathsChanged = false;
71 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
72 Перебор — for (const FString& Directory : SavedDirectories)
74   Объявляет — const bool bRefresh_false = false;
75   Обновляет bPluginPathsChanged операцией |= с PluginManager.AddPluginSearchPath(Directory, bRefresh_false)
78 Если (bPluginPathsChanged)
80   Вызывает PluginManager.RefreshPluginsList()
```

<a id="sym-1150979"></a>

## LiveLinkHub::PluginHelpers::HandlePluginDirectoriesChanged

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.cpp, строка 84 · function

```
void LiveLinkHub::PluginHelpers::HandlePluginDirectoriesChanged()
```

Границы Ctags · строки 84–101

```
86 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
88 Объявляет — TSet<FExternalPluginPath> PluginSources;
89 Вызывает PluginManager.GetExternalPluginSources(PluginSources)
91 Объявляет — TArray<FString> UserDirectories;
92 Перебор — for (const FExternalPluginPath& Path : PluginSources)
94   Если (Path.Source == EPluginExternalSource::Other)
96     Вызывает UserDirectories.Add(Path.Path)
100 Вызывает WritePluginDirectoriesToConfig(UserDirectories)
```

<a id="sym-1150980"></a>

## LiveLinkHub::PluginHelpers::RegisterPluginDirectoriesChangedHandler

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.cpp, строка 103 · function

```
void LiveLinkHub::PluginHelpers::RegisterPluginDirectoriesChangedHandler()
```

Границы Ctags · строки 103–107

```
105 Объявляет — IPluginBrowser& PluginBrowser = IPluginBrowser::Get();
106 Вызывает PluginBrowser.OnPluginDirectoriesChanged().AddStatic(HandlePluginDirectoriesChanged)
```

<a id="sym-1150981"></a>

## LiveLinkHub::PluginHelpers::GetPluginConfigPath

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.h, строка 10 · prototype

```
FString LiveLinkHub::PluginHelpers::GetPluginConfigPath()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150975)

Комментарий исходника

```
Returns the path to LiveLinkHubPlugins.ini.
```

<a id="sym-1150982"></a>

## LiveLinkHub::PluginHelpers::ReadPluginDirectoriesFromConfig

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.h, строка 13 · prototype

```
void LiveLinkHub::PluginHelpers::ReadPluginDirectoriesFromConfig(TArray<FString> & OutDirectories)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150976)

Комментарий исходника

```
Returns the user plugin directories stored in LiveLinkHubPlugins.ini.
```

<a id="sym-1150983"></a>

## LiveLinkHub::PluginHelpers::WritePluginDirectoriesToConfig

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.h, строка 16 · prototype

```
void LiveLinkHub::PluginHelpers::WritePluginDirectoriesToConfig(const TArray<FString> & InDirectories)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150977)

Комментарий исходника

```
Serializes the specified user plugin directories out to LiveLinkHubPlugins.ini.
```

<a id="sym-1150984"></a>

## LiveLinkHub::PluginHelpers::RestoreSavedPluginDirectories

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.h, строка 19 · prototype

```
void LiveLinkHub::PluginHelpers::RestoreSavedPluginDirectories()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150978)

Комментарий исходника

```
Reads the configured user plugin directories and adds them to the plugin manager search path.
```

<a id="sym-1150985"></a>

## LiveLinkHub::PluginHelpers::HandlePluginDirectoriesChanged

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.h, строка 22 · prototype

```
void LiveLinkHub::PluginHelpers::HandlePluginDirectoriesChanged()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150979)

Комментарий исходника

```
Stores the latest plugin manager search paths to disk.
```

<a id="sym-1150986"></a>

## LiveLinkHub::PluginHelpers::RegisterPluginDirectoriesChangedHandler

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubPluginHelpers.h, строка 25 · prototype

```
void LiveLinkHub::PluginHelpers::RegisterPluginDirectoriesChangedHandler()
```

[Разбор связанной реализации](symbols-1151.md#sym-1150980)

Комментарий исходника

```
Connects the `HandlePluginDirectoriesChanged` handler to the plugin browser directories changed event.
```

<a id="sym-1150987"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubRun.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkHub,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1150988"></a>

## RunLiveLinkHub

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubRun.cpp, строка 29 · function

```
int32 RunLiveLinkHub(const TCHAR * CommandLine)
```

AST с фрагментами · строки 29–155

```
31 Объявляет — FTaskTagScope Scope(ETaskTag::EGameThread);
34 Вызывает FCommandLine::Set(CommandLine)
36 Объявляет — const FText AppName = NSLOCTEXT("LiveLinkHub", "SplashTextName", "Live Link Hub");
37 Вызывает FPlatformSplash::SetSplashText(SplashTextType::GameName, AppName)
39 Ветка препроцессора — #if !UE_BUILD_SHIPPING
40   Если (FParse::Param(CommandLine, TEXT("WaitForDebugger")))
42     Цикл с условием — while (!FPlatformMisc::IsDebuggerPresent())
44       Вызывает FPlatformProcess::Sleep(0.1f)
46     Вызывает UE_DEBUG_BREAK()
50 Ветка препроцессора — #if WITH_ASSET_LOADING_AUDIT
51   Вызывает FCoreDelegates::OnSyncLoadPackage.AddLambda([](const FString& PackageName) { UE_LOGF(LogLiveLinkHub, Display, "Audit: Loaded %ls", *PackageName); })
57 Объявляет — bool bPendingRestart = false;
59 Объявляет — FString DevelopmentProjectPath = TEXT("../../Source/Programs/LiveLinkHub/LiveLinkHub.uproject");
60 Объявляет — FString StagedProjectPath = TEXT("../../../LiveLinkHub/LiveLinkHub.uproject");
62 Ветка препроцессора — #if PLATFORM_MAC
64   Записывает в DevelopmentProjectPath значение FPaths::ConvertRelativePathToFull(DevelopmentProjectPath)
65   Записывает в StagedProjectPath значение FPaths::ConvertRelativePathToFull(StagedProjectPath)
68 Если (FPaths::FileExists(*DevelopmentProjectPath))
71   Вызывает FPaths::SetProjectFilePath(*DevelopmentProjectPath)
73 Иначе
73   Если (FPaths::FileExists(StagedProjectPath))
76     Вызывает FPaths::SetProjectFilePath(StagedProjectPath)
79     Объявляет — const FString GameContentPath = FPaths::Combine(FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), TEXT("LiveLinkHub"), TEXT("Content"));
80     Вызывает FPackageName::RegisterMountPoint(TEXT("/Game/"), GameContentPath)
84 Вызывает FPlatformMisc::SetUBTTargetName(TEXT("LiveLinkHub"))
87 Вызывает FCoreDelegates::TSConfigReadyForUse().AddStatic(LiveLinkHub::PluginHelpers::RestoreSavedPluginDirectories)
88 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddLambda([&bPendingRestart]() { LiveLinkHub::PluginHelpers::RegisterPluginDirectoriesChangedHandler(); IPluginBrowser& PluginBrowser = IPluginBrowser::Get(); PluginBrowser.OnRestartClicked().BindLambda([&bPendingRestart]() { bPendingRestart = true; RequestEngineExit(TEXT("Plugin browser requested restart")); }); })
101 Объявляет — const TCHAR* const ExtraArgs = TEXT("-xrtrackingonly");
102 Объявляет — int32 Result = GEngineLoop.PreInit(*FString::Printf(TEXT("%s %s %s"), *FPaths::GetProjectFilePath(), CommandLine, ExtraArgs));
107 Операция — ON_SCOPE_EXIT { GEngineLoop.Exit()
113 Если (bPendingRestart)
115   Объявляет — const FString ExeFilename = FUnrealEdMisc::GetProjectEditorBinaryPath();
116   Объявляет — FProcHandle Handle = FPlatformProcess::CreateProc(*ExeFilename, FCommandLine::Get(), true, false, false, NULL, 0, NULL, NULL);
117   Объявляет — const bool bSuccess = Handle.IsValid();
118   Если (bSuccess)
120     Вызывает FPlatformProcess::CloseProc(Handle)
122   Иначе
124     Вызывает UE_LOGF(LogLiveLinkHub, Error, "Pending restart: FPlatformProcess::CreateProc failed")
```

<a id="sym-1150989"></a>

## RunLiveLinkHub::__anonad3824560102

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubRun.cpp, строка 52 · function

```
RunLiveLinkHub::__anonad3824560102(const FString& PackageName)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Вызывает UE_LOGF(LogLiveLinkHub, Display, "Audit: Loaded %ls", *PackageName)
```

<a id="sym-1150990"></a>

## RunLiveLinkHub::__anonad3824560202

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubRun.cpp, строка 89 · function

```
RunLiveLinkHub::__anonad3824560202()
```

Лямбда AST · строки 89–98

```
88 Захват лямбды — [&bPendingRestart]
90 Вызывает LiveLinkHub::PluginHelpers::RegisterPluginDirectoriesChangedHandler()
92 Объявляет — IPluginBrowser& PluginBrowser = IPluginBrowser::Get();
93 Вызывает PluginBrowser.OnRestartClicked().BindLambda([&bPendingRestart]() { bPendingRestart = true; RequestEngineExit(TEXT("Plugin browser requested restart")); })
```

<a id="sym-1150991"></a>

## RunLiveLinkHub::__anonad3824560202::__anonad3824560302

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubRun.cpp, строка 94 · function

```
RunLiveLinkHub::__anonad3824560202::__anonad3824560302()
```

Лямбда AST · строки 94–97

```
93 Захват лямбды — [&bPendingRestart]
95 Записывает в bPendingRestart значение true
96 Вызывает RequestEngineExit(TEXT("Plugin browser requested restart"))
```

<a id="sym-1150992"></a>

## RunLiveLinkHub::__anonad3824560402

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubRun.cpp, строка 142 · function

```
RunLiveLinkHub::__anonad3824560402()
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — []
142 Возвращает true
```

<a id="sym-1150993"></a>

## RunLiveLinkHub

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/LiveLinkHubRun.h, строка 7 · prototype

```
int32 RunLiveLinkHub(const TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1151.md#sym-1150988)

<a id="sym-1150994"></a>

## main

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/Platform/Linux/LinuxLiveLinkHubLauncherMain.cpp, строка 8 · function

```
int main(int argc,char * argv[])
```

Возвращает результат CommonUnixMain с аргументами argc, argv, &RunLiveLinkHub, [] { } . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает CommonUnixMain(argc, argv, &RunLiveLinkHub, [] { } )
```

<a id="sym-1150995"></a>

## main::__anon3cb649db0102

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/Platform/Linux/LinuxLiveLinkHubLauncherMain.cpp, строка 10 · function

```
main::__anon3cb649db0102
```

Лямбда AST · строки 10–10

```
10 Захват лямбды — []
10 Пустое тело функции.
```

<a id="sym-1150996"></a>

## main

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/Platform/Mac/MacLiveLinkHubLauncherMain.cpp, строка 7 · function

```
int main(int argc,char * argv[])
```

AST с фрагментами · строки 7–10

```
9 Возвращает [MacProgramDelegate mainWithArgc:argc argv:argv programMain:RunLiveLinkHub programExit:FEngineLoop::AppExit]
```

<a id="sym-1150997"></a>

## ProcessCommandLine

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/Platform/Windows/WindowsLiveLinkHubLauncherMain.cpp, строка 29 · function

```
bool ProcessCommandLine()
```

AST · строки 29–65

```
31 Объявляет — int argc = 0;
32 Объявляет — LPWSTR* argv = ::CommandLineToArgvW(::GetCommandLineW(), &argc);
33 Если (argv != nullptr)
36   Записывает в GSavedCommandLine значение ""
37   Цикл — for (int32 Option = 1; Option < argc; Option++)
39     Обновляет GSavedCommandLine операцией += с TEXT(" ")
42     Объявляет — FString Temp = argv[Option];
43     Если (Temp.Contains(TEXT(" ")))
45       Объявляет — int32 Quote = 0;
46       Если (Temp.StartsWith(TEXT("-")))
48         Объявляет — int32 Separator;
49         Если (Temp.FindChar('=', Separator))
51           Записывает в Quote значение Separator + 1
54       Записывает в Temp значение Temp.Left(Quote) + TEXT("\"") + Temp.Mid(Quote) + TEXT("\"")
56     Обновляет GSavedCommandLine операцией += с Temp
60   Вызывает ::LocalFree(argv)
61   Возвращает true
64 Возвращает false
```

<a id="sym-1150998"></a>

## WinMain

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/Private/Platform/Windows/WindowsLiveLinkHubLauncherMain.cpp, строка 76 · function

```
int32 WINAPI WinMain(_In_ HINSTANCE hInInstance,_In_opt_ HINSTANCE hPrevInstance,_In_ char * lpCmdLine,_In_ int32 nShowCmd)
```

AST с фрагментами · строки 76–129

```
78 Записывает в hInstance значение hInInstance
80 Объявляет — const TCHAR* CmdLine = ::GetCommandLineW();
84 Если (ProcessCommandLine())
86   Записывает в CmdLine значение *GSavedCommandLine
89 Ветка препроцессора — #if !UE_BUILD_SHIPPING
90   Если (FParse::Param(CmdLine, TEXT("crashreports")))
92     Записывает в GAlwaysReportCrash значение true
96 Объявляет — int32 ErrorLevel = 0;
98 Ветка препроцессора — #if UE_BUILD_DEBUG
99   Если (!GAlwaysReportCrash)
101     Если (FPlatformMisc::IsDebuggerPresent() && !GAlwaysReportCrash)
104       Записывает в ErrorLevel значение RunLiveLinkHub(CmdLine)
106     Иначе
108       Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
109         Фрагмент с неоднозначным синтаксисом — __try
112       Записывает в GIsGuarded значение 1
113       Записывает в ErrorLevel значение RunLiveLinkHub(CmdLine)
114       Записывает в GIsGuarded значение 0
116       Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
117         Вложенное определение — __except (ReportCrash(GetExceptionInformation()))
126   Вызывает FEngineLoop::AppExit()
128   Возвращает ErrorLevel
```

<a id="sym-1150999"></a>

## FClientUser::FClientUser

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 82 · function

```
FClientUser::FClientUser(FWriteBuffer * WriteBuffer,FOnBufferReadyFn * OnBufferReady)
```

AST · строки 82–86

```
84 Вызывает SetWriteBuffer(WriteBuffer)
85 Записывает в this->OnBufferReady значение OnBufferReady
```

<a id="sym-1151000"></a>

## FClientUser::File

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 88 · prototype

```
FileSys * FClientUser::File(FileSysType type)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151069)

