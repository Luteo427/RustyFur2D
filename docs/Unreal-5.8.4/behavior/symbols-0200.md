# Записи 199001–200000

[По модулям](README.md) · [Предыдущий том](symbols-0199.md) · [Следующий том](symbols-0201.md)

<a id="sym-199001"></a>

## ULidarPointCloud::PostLoad

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 364 · function

```
void ULidarPointCloud::PostLoad()
```

AST · строки 364–369

```
366 Вызывает Super::PostLoad()
368 Вызывает InitializeCollisionRendering()
```

<a id="sym-199002"></a>

## ULidarPointCloud::GetAssetRegistryTags

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 371 · function

```
void ULidarPointCloud::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 371–376

```
373 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
374 Вызывает Super::GetAssetRegistryTags(OutTags)
375 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-199003"></a>

## ULidarPointCloud::GetAssetRegistryTags

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 378 · function

```
void ULidarPointCloud::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 378–384

```
380 Вызывает Context.AddTag(FAssetRegistryTag("PointCount", PointCloudAssetRegistryCache.PointCount, FAssetRegistryTag::TT_Numerical))
381 Вызывает Context.AddTag(FAssetRegistryTag("ApproxSize", PointCloudAssetRegistryCache.ApproxSize, FAssetRegistryTag::TT_Dimensional))
383 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-199004"></a>

## ULidarPointCloud::BeginDestroy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 386 · function

```
void ULidarPointCloud::BeginDestroy()
```

AST · строки 386–402

```
388 Вызывает Super::BeginDestroy()
391 Записывает в bAsyncCancelled значение true
392 Объявляет — FScopeLock LockImport(&ProcessingLock);
395 Вызывает Notifications.CloseAll()
398 Объявляет — FScopeLock LockOctree(&Octree.DataLock);
401 Вызывает ReleaseCollisionRendering(true)
```

<a id="sym-199005"></a>

## ULidarPointCloud::PreSave

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 404 · function

```
void ULidarPointCloud::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 404–408

```
406 Вызывает Super::PreSave(ObjectSaveContext)
407 Вызывает OnPreSaveCleanupEvent.Broadcast()
```

<a id="sym-199006"></a>

## ULidarPointCloud::ClearAllCachedCookedPlatformData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 411 · function

```
void ULidarPointCloud::ClearAllCachedCookedPlatformData()
```

AST · строки 411–417

```
413 Если (GetDefault<ULidarPointCloudSettings>()->bReleaseAssetAfterCooking)
415   Вызывает Octree.ReleaseAllNodes(true)
```

<a id="sym-199007"></a>

## ULidarPointCloud::PostEditChangeProperty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 419 · function

```
void ULidarPointCloud::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 419–443

```
421 Если (PropertyChangedEvent.MemberProperty)
423   Если (IS_PROPERTY(SourcePath))
425     Вызывает SetSourcePath(SourcePath.FilePath)
428   Если (IS_PROPERTY(bOptimizedForDynamicData))
430     Вызывает SetOptimizedForDynamicData(bOptimizedForDynamicData)
433   Если (IS_PROPERTY(MaxCollisionError))
435     Если (MaxCollisionError < Octree.GetEstimatedPointSpacing())
437       Вызывает FMessageDialog::Open(EAppMsgType::Type::Ok, FText::FromString(FString::Printf(TEXT("Average point spacing is estimated to be around %f cm.\nSetting accuracy close to or lower than that value may result in collision holes."), FMath::RoundToFloat(Octree.GetEstimatedPointSpacing() * 100) * 0.01f)))
442 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-199008"></a>

## ULidarPointCloud::GetDataSize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 446 · function

```
int32 ULidarPointCloud::GetDataSize() const
```

AST · строки 446–452

```
448 Объявляет — const int64 OctreeSize = Octree.GetAllocatedSize();
449 Объявляет — const int64 CollisionSize = Octree.GetCollisionData()->Indices.GetAllocatedSize() + Octree.GetCollisionData()->Vertices.GetAllocatedSize();
451 Возвращает (OctreeSize + CollisionSize) >> 20
```

<a id="sym-199009"></a>

## ULidarPointCloud::RefreshBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 454 · function

```
void ULidarPointCloud::RefreshBounds()
```

Передаёт управление Octree.RefreshBounds без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 454–457

```
456 Вызывает Octree.RefreshBounds()
```

<a id="sym-199010"></a>

## ULidarPointCloud::HasCollisionData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 459 · function

```
bool ULidarPointCloud::HasCollisionData() const
```

Возвращает результат Octree.HasCollisionData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает Octree.HasCollisionData()
```

<a id="sym-199011"></a>

## ULidarPointCloud::GetColliderPolys

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 464 · function

```
int32 ULidarPointCloud::GetColliderPolys() const
```

AST · строки 464–467

```
466 Возвращает Octree.HasCollisionData() ? Octree.GetCollisionData()->Indices.Num() : 0
```

<a id="sym-199012"></a>

## ULidarPointCloud::RefreshRendering

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 469 · function

```
void ULidarPointCloud::RefreshRendering()
```

AST · строки 469–473

```
471 Вызывает Octree.MarkRenderDataDirty()
472 Вызывает OnPointCloudRebuiltEvent.Broadcast()
```

<a id="sym-199013"></a>

## ULidarPointCloud::GetPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 475 · function

```
void ULidarPointCloud::GetPoints(TArray64<FLidarPointCloudPoint * > & Points,int64 StartIndex,int64 Count)
```

Передаёт управление GetPoints_Internal с аргументами Points, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 475–478

```
477 Вызывает GetPoints_Internal(Points, StartIndex, Count)
```

<a id="sym-199014"></a>

## ULidarPointCloud::GetPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 480 · function

```
void ULidarPointCloud::GetPoints(TArray<FLidarPointCloudPoint * > & Points,int64 StartIndex,int64 Count)
```

Передаёт управление GetPoints_Internal с аргументами Points, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 480–483

```
482 Вызывает GetPoints_Internal(Points, StartIndex, Count)
```

<a id="sym-199015"></a>

## ULidarPointCloud::GetPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 485 · function

```
void ULidarPointCloud::GetPointsInSphere(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInSphere_Internal с аргументами SelectedPoints, Sphere, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 485–488

```
487 Вызывает GetPointsInSphere_Internal(SelectedPoints, Sphere, bVisibleOnly)
```

<a id="sym-199016"></a>

## ULidarPointCloud::GetPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 490 · function

```
void ULidarPointCloud::GetPointsInSphere(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInSphere_Internal с аргументами SelectedPoints, Sphere, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 490–493

```
492 Вызывает GetPointsInSphere_Internal(SelectedPoints, Sphere, bVisibleOnly)
```

<a id="sym-199017"></a>

## ULidarPointCloud::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 495 · function

```
void ULidarPointCloud::GetPointsInBox(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInBox_Internal с аргументами SelectedPoints, Box, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 495–498

```
497 Вызывает GetPointsInBox_Internal(SelectedPoints, Box, bVisibleOnly)
```

<a id="sym-199018"></a>

## ULidarPointCloud::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 500 · function

```
void ULidarPointCloud::GetPointsInBox(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInBox_Internal с аргументами SelectedPoints, Box, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает GetPointsInBox_Internal(SelectedPoints, Box, bVisibleOnly)
```

<a id="sym-199019"></a>

## ULidarPointCloud::GetPointsInConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 505 · function

```
void ULidarPointCloud::GetPointsInConvexVolume(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & ConvexVolume,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInConvexVolume_Internal с аргументами SelectedPoints, ConvexVolume, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 505–508

```
507 Вызывает GetPointsInConvexVolume_Internal(SelectedPoints, ConvexVolume, bVisibleOnly)
```

<a id="sym-199020"></a>

## ULidarPointCloud::GetPointsInConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 510 · function

```
void ULidarPointCloud::GetPointsInConvexVolume(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & ConvexVolume,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInConvexVolume_Internal с аргументами SelectedPoints, ConvexVolume, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает GetPointsInConvexVolume_Internal(SelectedPoints, ConvexVolume, bVisibleOnly)
```

<a id="sym-199021"></a>

## ULidarPointCloud::GetPointsInFrustum

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 515 · function

```
void ULidarPointCloud::GetPointsInFrustum(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & Frustum,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInConvexVolume_Internal с аргументами SelectedPoints, Frustum, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 515–518

```
517 Вызывает GetPointsInConvexVolume_Internal(SelectedPoints, Frustum, bVisibleOnly)
```

<a id="sym-199022"></a>

## ULidarPointCloud::GetPointsInFrustum

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 520 · function

```
void ULidarPointCloud::GetPointsInFrustum(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & Frustum,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInConvexVolume_Internal с аргументами SelectedPoints, Frustum, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает GetPointsInConvexVolume_Internal(SelectedPoints, Frustum, bVisibleOnly)
```

<a id="sym-199023"></a>

## ULidarPointCloud::GetPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 525 · function

```
TArray<FLidarPointCloudPoint> ULidarPointCloud::GetPointsAsCopies(bool bReturnWorldSpace,int32 StartIndex,int32 Count) const
```

AST · строки 525–530

```
527 Объявляет — TArray<FLidarPointCloudPoint> Points;
528 Вызывает GetPointsAsCopies(Points, bReturnWorldSpace, StartIndex, Count)
529 Возвращает Points
```

<a id="sym-199024"></a>

## ULidarPointCloud::GetPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 532 · function

```
void ULidarPointCloud::GetPointsAsCopies(TArray64<FLidarPointCloudPoint> & Points,bool bReturnWorldSpace,int64 StartIndex,int64 Count) const
```

Передаёт управление GetPointsAsCopies_Internal с аргументами Points, bReturnWorldSpace, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 532–535

```
534 Вызывает GetPointsAsCopies_Internal(Points, bReturnWorldSpace, StartIndex, Count)
```

<a id="sym-199025"></a>

## ULidarPointCloud::GetPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 537 · function

```
void ULidarPointCloud::GetPointsAsCopies(TArray<FLidarPointCloudPoint> & Points,bool bReturnWorldSpace,int64 StartIndex,int64 Count) const
```

Передаёт управление GetPointsAsCopies_Internal с аргументами Points, bReturnWorldSpace, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 537–540

```
539 Вызывает GetPointsAsCopies_Internal(Points, bReturnWorldSpace, StartIndex, Count)
```

<a id="sym-199026"></a>

## ULidarPointCloud::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 542 · function

```
TArray<FLidarPointCloudPoint> ULidarPointCloud::GetPointsInSphereAsCopies(FVector Center,float Radius,bool bVisibleOnly,bool bReturnWorldSpace)
```

AST · строки 542–547

```
544 Объявляет — TArray<FLidarPointCloudPoint> Points;
545 Вызывает GetPointsInSphereAsCopies(Points, FSphere(Center, Radius), bVisibleOnly, bReturnWorldSpace)
546 Возвращает Points
```

<a id="sym-199027"></a>

## ULidarPointCloud::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 549 · function

```
void ULidarPointCloud::GetPointsInSphereAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

Передаёт управление GetPointsInSphereAsCopies_Internal с аргументами SelectedPoints, Sphere, bVisibleOnly, bReturnWorldSpace. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает GetPointsInSphereAsCopies_Internal(SelectedPoints, Sphere, bVisibleOnly, bReturnWorldSpace)
```

<a id="sym-199028"></a>

## ULidarPointCloud::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 554 · function

```
void ULidarPointCloud::GetPointsInSphereAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

Передаёт управление GetPointsInSphereAsCopies_Internal с аргументами SelectedPoints, Sphere, bVisibleOnly, bReturnWorldSpace. Сам вызов записан как отдельная инструкция.

AST · строки 554–557

```
556 Вызывает GetPointsInSphereAsCopies_Internal(SelectedPoints, Sphere, bVisibleOnly, bReturnWorldSpace)
```

<a id="sym-199029"></a>

## ULidarPointCloud::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 559 · function

```
TArray<FLidarPointCloudPoint> ULidarPointCloud::GetPointsInBoxAsCopies(FVector Center,FVector Extent,bool bVisibleOnly,bool bReturnWorldSpace)
```

AST · строки 559–564

```
561 Объявляет — TArray<FLidarPointCloudPoint> Points;
562 Вызывает GetPointsInBoxAsCopies(Points, FBox(Center - Extent, Center + Extent), bVisibleOnly, bReturnWorldSpace)
563 Возвращает Points
```

<a id="sym-199030"></a>

## ULidarPointCloud::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 566 · function

```
void ULidarPointCloud::GetPointsInBoxAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

Передаёт управление GetPointsInBoxAsCopies_Internal с аргументами SelectedPoints, Box, bVisibleOnly, bReturnWorldSpace. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает GetPointsInBoxAsCopies_Internal(SelectedPoints, Box, bVisibleOnly, bReturnWorldSpace)
```

<a id="sym-199031"></a>

## ULidarPointCloud::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 571 · function

```
void ULidarPointCloud::GetPointsInBoxAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

Передаёт управление GetPointsInBoxAsCopies_Internal с аргументами SelectedPoints, Box, bVisibleOnly, bReturnWorldSpace. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает GetPointsInBoxAsCopies_Internal(SelectedPoints, Box, bVisibleOnly, bReturnWorldSpace)
```

<a id="sym-199032"></a>

## ULidarPointCloud::LineTraceSingle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 576 · function

```
bool ULidarPointCloud::LineTraceSingle(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly,FLidarPointCloudPoint & PointHit)
```

AST · строки 576–586

```
578 Объявляет — FLidarPointCloudPoint* Point = LineTraceSingle(FLidarPointCloudRay((FVector3f)Origin, (FVector3f)Direction), Radius, bVisibleOnly);
579 Если (Point)
581   Записывает в PointHit значение *Point
582   Возвращает true
585 Возвращает false
```

<a id="sym-199033"></a>

## ULidarPointCloud::SelectByConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 589 · function

```
void ULidarPointCloud::SelectByConvexVolume(FConvexVolume ConvexVolume,bool bAdditive,bool bApplyLocationOffset,bool bVisibleOnly)
```

AST · строки 589–602

```
591 Если (bApplyLocationOffset)
593   Перебор — for(FPlane& Plane : ConvexVolume.Planes)
595     Записывает в Plane значение Plane.TranslateBy(-LocationOffset)
598   Вызывает ConvexVolume.Init()
601 Вызывает Octree.SelectByConvexVolume(ConvexVolume, bAdditive, bVisibleOnly)
```

<a id="sym-199034"></a>

## ULidarPointCloud::SelectBySphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 604 · function

```
void ULidarPointCloud::SelectBySphere(FSphere Sphere,bool bAdditive,bool bApplyLocationOffset,bool bVisibleOnly)
```

AST · строки 604–612

```
606 Если (bApplyLocationOffset)
608   Обновляет Sphere.Center операцией -= с LocationOffset
611 Вызывает Octree.SelectBySphere(Sphere, bAdditive, bVisibleOnly)
```

<a id="sym-199035"></a>

## ULidarPointCloud::HideSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 614 · function

```
void ULidarPointCloud::HideSelected()
```

Передаёт управление Octree.HideSelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 614–617

```
616 Вызывает Octree.HideSelected()
```

<a id="sym-199036"></a>

## ULidarPointCloud::DeleteSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 619 · function

```
void ULidarPointCloud::DeleteSelected()
```

Передаёт управление Octree.DeleteSelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 619–622

```
621 Вызывает Octree.DeleteSelected()
```

<a id="sym-199037"></a>

## ULidarPointCloud::InvertSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 624 · function

```
void ULidarPointCloud::InvertSelection()
```

Передаёт управление Octree.InvertSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает Octree.InvertSelection()
```

<a id="sym-199038"></a>

## ULidarPointCloud::NumSelectedPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 629 · function

```
int64 ULidarPointCloud::NumSelectedPoints() const
```

Возвращает результат Octree.NumSelectedPoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает Octree.NumSelectedPoints()
```

<a id="sym-199039"></a>

## ULidarPointCloud::HasSelectedPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 634 · function

```
bool ULidarPointCloud::HasSelectedPoints() const
```

Возвращает результат Octree.HasSelectedPoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает Octree.HasSelectedPoints()
```

<a id="sym-199040"></a>

## ULidarPointCloud::GetSelectedPointsAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 640 · function

```
void ULidarPointCloud::GetSelectedPointsAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & SelectedPoints,FTransform Transform) const
```

AST · строки 640–644

```
642 Вызывает Transform.AddToTranslation(LocationOffset)
643 Вызывает Octree.GetSelectedPointsAsCopies(SelectedPoints, Transform)
```

<a id="sym-199041"></a>

## ULidarPointCloud::GetSelectedPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 646 · function

```
void ULidarPointCloud::GetSelectedPointsAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FTransform & Transform) const
```

Передаёт управление GetSelectedPointsAsCopies_Internal с аргументами SelectedPoints, Transform. Сам вызов записан как отдельная инструкция.

AST · строки 646–649

```
648 Вызывает GetSelectedPointsAsCopies_Internal(SelectedPoints, Transform)
```

<a id="sym-199042"></a>

## ULidarPointCloud::GetSelectedPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 651 · function

```
void ULidarPointCloud::GetSelectedPointsAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FTransform & Transform) const
```

Передаёт управление GetSelectedPointsAsCopies_Internal с аргументами SelectedPoints, Transform. Сам вызов записан как отдельная инструкция.

AST · строки 651–654

```
653 Вызывает GetSelectedPointsAsCopies_Internal(SelectedPoints, Transform)
```

<a id="sym-199043"></a>

## ULidarPointCloud::CalculateNormalsForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 656 · function

```
void ULidarPointCloud::CalculateNormalsForSelection()
```

AST · строки 656–664

```
658 Объявляет — TArray64<FLidarPointCloudPoint*>* SelectedPoints = new TArray64<FLidarPointCloudPoint*>();
659 Вызывает Octree.GetSelectedPoints(*SelectedPoints)
660 Вызывает CalculateNormals(SelectedPoints, [SelectedPoints] { delete SelectedPoints; })
```

<a id="sym-199044"></a>

## ULidarPointCloud::CalculateNormalsForSelection::__anonf7874a8a0402

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 661 · function

```
ULidarPointCloud::CalculateNormalsForSelection::__anonf7874a8a0402
```

Лямбда AST · строки 661–663

```
660 Захват лямбды — [SelectedPoints]
662 Операция — delete SelectedPoints
```

<a id="sym-199045"></a>

## ULidarPointCloud::ClearSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 666 · function

```
void ULidarPointCloud::ClearSelection()
```

Передаёт управление Octree.ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 666–669

```
668 Вызывает Octree.ClearSelection()
```

<a id="sym-199046"></a>

## ULidarPointCloud::BuildStaticMeshBuffersForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 671 · function

```
void ULidarPointCloud::BuildStaticMeshBuffersForSelection(float CellSize,LidarPointCloudMeshing::FMeshBuffers * OutMeshBuffers,const FTransform & Transform)
```

Передаёт управление Octree.BuildStaticMeshBuffersForSelection с аргументами CellSize, OutMeshBuffers, Transform. Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает Octree.BuildStaticMeshBuffersForSelection(CellSize, OutMeshBuffers, Transform)
```

<a id="sym-199047"></a>

## ULidarPointCloud::SetSourcePath

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 677 · function

```
void ULidarPointCloud::SetSourcePath(const FString & NewSourcePath)
```

AST · строки 677–696

```
679 Записывает в SourcePath.FilePath значение NewSourcePath
681 Если (FPaths::FileExists(SourcePath.FilePath))
683   Если (FPaths::IsRelative(SourcePath.FilePath))
685     Записывает в SourcePath.FilePath значение FPaths::ConvertRelativePathToFull(SourcePath.FilePath)
689   Записывает в ImportSettings значение ULidarPointCloudFileIO::GetImportSettings(SourcePath.FilePath)
691 Иначе
694   Записывает в ImportSettings значение nullptr
```

<a id="sym-199048"></a>

## ULidarPointCloud::SetOptimizedForDynamicData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 698 · function

```
void ULidarPointCloud::SetOptimizedForDynamicData(bool bNewOptimizedForDynamicData)
```

AST · строки 698–715

```
700 Ветка препроцессора — #if WITH_EDITOR
701   Объявляет — FScopedSlowTask ProgressDialog(1, LOCTEXT("Optimize", "Optimizing Point Clouds..."));
702   Вызывает ProgressDialog.MakeDialog()
705 Записывает в bOptimizedForDynamicData значение bNewOptimizedForDynamicData
707 Если (bOptimizedForDynamicData)
709   Вызывает Octree.OptimizeForDynamicData()
711 Иначе
713   Вызывает Octree.OptimizeForStaticData()
```

<a id="sym-199049"></a>

## ULidarPointCloud::SetOptimalCollisionError

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 717 · function

```
void ULidarPointCloud::SetOptimalCollisionError()
```

AST · строки 717–720

```
719 Записывает в MaxCollisionError значение FMath::CeilToInt(Octree.GetEstimatedPointSpacing() * 300) * 0.01f
```

<a id="sym-199050"></a>

## ULidarPointCloud::BuildCollisionWithCallback

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 722 · function

```
void ULidarPointCloud::BuildCollisionWithCallback(UObject * WorldContextObject,FLatentActionInfo LatentInfo,bool & bSuccess)
```

AST · строки 722–740

```
724 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
726   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
727   Если (LatentActionManager.FindExistingAction<FPointCloudLatentAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
729     Объявляет — FPointCloudSimpleLatentAction* CompletionAction = new FPointCloudSimpleLatentAction(LatentInfo);
731     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, CompletionAction)
733     Вызывает BuildCollision([CompletionAction, &bSuccess](bool bCompletedSuccessfully) { bSuccess = bCompletedSuccessfully; CompletionAction->bComplete = true; })
```

<a id="sym-199051"></a>

## ULidarPointCloud::BuildCollisionWithCallback::__anonf7874a8a0502

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 734 · function

```
ULidarPointCloud::BuildCollisionWithCallback::__anonf7874a8a0502(bool bCompletedSuccessfully)
```

Лямбда AST · строки 734–737

```
733 Захват лямбды — [CompletionAction, &bSuccess]
735 Записывает в bSuccess значение bCompletedSuccessfully
736 Записывает в CompletionAction->bComplete значение true
```

<a id="sym-199052"></a>

## ULidarPointCloud::BuildCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 742 · function

```
void ULidarPointCloud::BuildCollision(TFunction<void (bool)> CompletionCallback)
```

AST · строки 742–789

```
744 Если (bCollisionBuildInProgress)
746   Вызывает PC_ERROR("Another collision operation already in progress.")
747   Если (CompletionCallback)
749     Вызывает CompletionCallback(false)
751   Завершает вызов без значения
754 Объявляет — TSharedRef<FLidarPointCloudNotification, ESPMode::ThreadSafe> Notification = Notifications.Create("Building Collision", nullptr, "LidarPointCloudEditor.BuildCollision");
756 Записывает в bCollisionBuildInProgress значение true
757 Вызывает MarkPackageDirty()
759 Записывает в NewBodySetup значение NewObject<UBodySetup>(this)
760 Записывает в NewBodySetup->BodySetupGuid значение FGuid::NewGuid()
761 Записывает в NewBodySetup->CollisionTraceFlag значение CTF_UseComplexAsSimple
762 Записывает в NewBodySetup->bHasCookedCollisionData значение true
764 Объявляет — TWeakObjectPtr<ULidarPointCloud> WeakThis = this;
766 Вызывает Async(EAsyncExecution::Thread, [WeakThis = MoveTemp(WeakThis), Notification, CompletionCallback = MoveTemp(CompletionCallback)]() mutable { if (ULidarPointCloud* RawPtr = WeakThis.Get()) { FGCObjectScopeGuard Guard(RawPtr); RawPtr->Octree.BuildCollision(RawPtr->MaxCollisionError, true); FBenchmarkTimer::Reset(); RawPtr->NewBodySetup->CreatePhysicsMeshes(); AsyncTask(ENamedThreads::GameThread, [WeakThis = MoveTemp(WeakThis), Notification, CompletionCallback = MoveTemp(CompletionCallback)] { if (ULidarPointCloud* RawPtr = WeakThis.Get()) { RawPtr->FinishPhysicsAsyncCook(true, Notification); if(CompletionCallback) { CompletionCallback(true); } } }); } })
```

<a id="sym-199053"></a>

## ULidarPointCloud::BuildCollision::__anonf7874a8a0602

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 767 · function

```
ULidarPointCloud::BuildCollision::__anonf7874a8a0602()
```

Лямбда AST · строки 767–788

```
766 Захват лямбды — [WeakThis = MoveTemp(WeakThis), Notification, CompletionCallback = MoveTemp(CompletionCallback)]
768 Если (ULidarPointCloud* RawPtr = WeakThis.Get())
770   Объявляет — FGCObjectScopeGuard Guard(RawPtr);
771   Вызывает RawPtr->Octree.BuildCollision(RawPtr->MaxCollisionError, true)
773   Вызывает FBenchmarkTimer::Reset()
775   Вызывает RawPtr->NewBodySetup->CreatePhysicsMeshes()
776   Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis = MoveTemp(WeakThis), Notification, CompletionCallback = MoveTemp(CompletionCallback)] { if (ULidarPointCloud* RawPtr = WeakThis.Get()) { RawPtr->FinishPhysicsAsyncCook(true, Notification); if(CompletionCallback) { CompletionCallback(true); } } })
```

<a id="sym-199054"></a>

## ULidarPointCloud::BuildCollision::__anonf7874a8a0602::__anonf7874a8a0702

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 777 · function

```
ULidarPointCloud::BuildCollision::__anonf7874a8a0602::__anonf7874a8a0702
```

Лямбда AST · строки 777–786

```
776 Захват лямбды — [WeakThis = MoveTemp(WeakThis), Notification, CompletionCallback = MoveTemp(CompletionCallback)]
778 Если (ULidarPointCloud* RawPtr = WeakThis.Get())
780   Вызывает RawPtr->FinishPhysicsAsyncCook(true, Notification)
781   Если (CompletionCallback)
783     Вызывает CompletionCallback(true)
```

<a id="sym-199055"></a>

## ULidarPointCloud::RemoveCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 791 · function

```
void ULidarPointCloud::RemoveCollision()
```

AST · строки 791–811

```
793 Если (bCollisionBuildInProgress)
795   Вызывает PC_ERROR("Another collision operation already in progress.")
796   Завершает вызов без значения
799 Записывает в bCollisionBuildInProgress значение true
801 Вызывает MarkPackageDirty()
803 Вызывает Octree.RemoveCollision()
805 Записывает в BodySetup значение NewObject<UBodySetup>(this)
806 Вызывает ReleaseCollisionRendering(false)
807 Вызывает InitializeCollisionRendering()
808 Вызывает OnPointCloudUpdateCollisionEvent.Broadcast()
810 Записывает в bCollisionBuildInProgress значение false
```

<a id="sym-199056"></a>

## ULidarPointCloud::BuildStaticMeshBuffers

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 813 · function

```
void ULidarPointCloud::BuildStaticMeshBuffers(float CellSize,LidarPointCloudMeshing::FMeshBuffers * OutMeshBuffers,const FTransform & Transform)
```

Передаёт управление Octree.BuildStaticMeshBuffers с аргументами CellSize, OutMeshBuffers, Transform. Сам вызов записан как отдельная инструкция.

AST · строки 813–816

```
815 Вызывает Octree.BuildStaticMeshBuffers(CellSize, OutMeshBuffers, Transform)
```

<a id="sym-199057"></a>

## ULidarPointCloud::SetLocationOffset

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 818 · function

```
void ULidarPointCloud::SetLocationOffset(FVector Offset)
```

AST · строки 818–823

```
820 Записывает в LocationOffset значение Offset
821 Вызывает MarkPackageDirty()
822 Вызывает OnPointCloudRebuiltEvent.Broadcast()
```

<a id="sym-199058"></a>

## ULidarPointCloud::Reimport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 825 · function

```
void ULidarPointCloud::Reimport(const FLidarPointCloudAsyncParameters & AsyncParameters)
```

AST · строки 825–1006

```
827 Если (FPaths::FileExists(SourcePath.FilePath))
829   Объявляет — FScopeTryLock Lock(&ProcessingLock);
831   Если (!Lock.IsLocked())
833     Вызывает PC_ERROR("Cannot reimport the asset - data is currently being used.")
834     Завершает вызов без значения
837   Записывает в bAsyncCancelled значение false
838   Объявляет — TSharedRef<FLidarPointCloudNotification, ESPMode::ThreadSafe> Notification = Notifications.Create("Importing Point Cloud", &bAsyncCancelled);
840   Объявляет — const bool bCenter = GetDefault<ULidarPointCloudSettings>()->bAutoCenterOnImport;
843   Записывает в bOptimizedForDynamicData значение false
846   Объявляет — auto ImportFunction = [this, Notification, AsyncParameters, bCenter] { // This will take over the lock FScopeLock Lock(&ProcessingLock); bool bSuccess = false; // Wait for rendering to complete before proceeding and lock the access to the data FScopeLock DataLock(&Octree.DataLock); FLidarPointCloudImportResults ImportResults; // If the file supports concurrent insertion, we can stream the data in chunks and perform async insertion at the same time if (ULidarPointCloudFileIO::FileSupportsConcurrentInsertion(SourcePath.FilePath)) { PC_LOG("Using Concurrent Insertion"); ImportResults = FLidarPointCloudImportResults(&bAsyncCancelled, [this, Notification, AsyncParameters](float Progress) { Notification->SetProgress(100.0f * Progress); if (AsyncParameters.ProgressCallback) { AsyncParameters.ProgressCallback(100.0f * Progress); } }, [this](const FBox& Bounds, FVector InOriginalCoordinates) { Initialize(Bounds.ShiftBy(-InOriginalCoordinates)); }, [this](TArray64<FLidarPointCloudPoint>* Points) { Octree.InsertPoints(Points->GetData(), Points->Num(), GetDefault<ULidarPointCloudSettings>()->DuplicateHandling, false, (FVector3f)-LocationOffset); }); bSuccess = ULidarPointCloudFileIO::Import(SourcePath.FilePath, ImportSettings, ImportResults); } else { ImportResults = FLidarPointCloudImportResults(&bAsyncCancelled, [this, Notification, AsyncParameters](float Progress) { Notification->SetProgress(50.0f * Progress); if (AsyncParameters.ProgressCallback) { AsyncParameters.ProgressCallback(50.0f * Progress); } }); if (ULidarPointCloudFileIO::Import(SourcePath.FilePath, ImportSettings, ImportResults)) { // Re-initialize the Octree Initialize(ImportResults.Bounds); FScopeBenchmarkTimer BenchmarkTimer("Octree Build-Up"); bSuccess = InsertPoints_NoLock(ImportResults.Points.GetData(), ImportResults.Points.Num(), GetDefault<ULidarPointCloudSettings>()->DuplicateHandling, false, -LocationOffset, &bAsyncCancelled, [this, Notification, AsyncParameters](float Progress) { Notification->SetProgress(50.0f + 50.0f * Progress); if (AsyncParameters.ProgressCallback) { AsyncParameters.ProgressCallback(50.0f + 50.0f * Progress); } }); if (!bSuccess) { BenchmarkTimer.bActive = false; } } } if (bSuccess) { ClassificationsImported = ImportResults.ClassificationsImported; RefreshBounds(); OriginalCoordinates = LocationOffset + ImportResults.OriginalCoordinates; // Show the cloud at its original location, if selected LocationOffset = bCenter ? FVector::ZeroVector : OriginalCoordinates; // Adjust default max collision error SetOptimalCollisionError(); } else { Octree.Empty(true); OriginalCoordinates = FVector::ZeroVector; LocationOffset = FVector::ZeroVector; // Update PointCloudAssetRegistryCache PointCloudAssetRegistryCache.PointCount = FString::FromInt(Octree.GetNumPoints()); } // Only process those if not being destroyed if (!HasAnyFlags(RF_BeginDestroyed)) { auto PostFunction = [this, Notification, bSuccess]() { MarkPackageDirty(); Notification->Close(bSuccess); OnPointCloudRebuiltEvent.Broadcast(); if (bSuccess) { FScopeLock Lock(&ProcessingLock); if (GetDefault<ULidarPointCloudSettings>()->bAutoCalculateNormalsOnImport) { CalculateNormals(nullptr, nullptr); } if (GetDefault<ULidarPointCloudSettings>()->bAutoBuildCollisionOnImport) { BuildCollision(); } } }; // Make sure the call is executed on the correct thread if using async if (IsInGameThread()) { PostFunction(); } else { AsyncTask(ENamedThreads::GameThread, MoveTemp(PostFunction)); } } if (AsyncParameters.CompletionCallback) { AsyncParameters.CompletionCallback(bSuccess); } if(!bSuccess) { PC_ERROR("Point Cloud importing failed or cancelled."); } };
988   Если (AsyncParameters.bUseAsync)
990     Вызывает Async(EAsyncExecution::Thread, MoveTemp(ImportFunction))
992   Иначе
994     Вызывает ImportFunction()
997 Иначе
999   Вызывает PC_ERROR("Reimport failed, provided source path '%s' could not be found.", *SourcePath.FilePath)
1001   Если (AsyncParameters.CompletionCallback)
1003     Вызывает AsyncParameters.CompletionCallback(false)
```

<a id="sym-199059"></a>

## ULidarPointCloud::Reimport::__anonf7874a8a0802

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 847 · function

```
ULidarPointCloud::Reimport::__anonf7874a8a0802
```

Лямбда AST · строки 847–986

```
846 Захват лямбды — [this, Notification, AsyncParameters, bCenter]
849 Объявляет — FScopeLock Lock(&ProcessingLock);
851 Объявляет — bool bSuccess = false;
854 Объявляет — FScopeLock DataLock(&Octree.DataLock);
856 Объявляет — FLidarPointCloudImportResults ImportResults;
859 Если (ULidarPointCloudFileIO::FileSupportsConcurrentInsertion(SourcePath.FilePath))
861   Вызывает PC_LOG("Using Concurrent Insertion")
863   Записывает в ImportResults значение FLidarPointCloudImportResults(&bAsyncCancelled, [this, Notification, AsyncParameters](float Progress) { Notification->SetProgress(100.0f * Progress); if (AsyncParameters.ProgressCallback) { AsyncParameters.ProgressCallback(100.0f * Progress); } }, [this](const FBox& Bounds, FVector InOriginalCoordinates) { Initialize(Bounds.ShiftBy(-InOriginalCoordinates)); }, [this](TArray64<FLidarPointCloudPoint>* Points) { Octree.InsertPoints(Points->GetData(), Points->Num(), GetDefault<ULidarPointCloudSettings>()->DuplicateHandling, false, (FVector3f)-LocationOffset); })
881   Записывает в bSuccess значение ULidarPointCloudFileIO::Import(SourcePath.FilePath, ImportSettings, ImportResults)
883 Иначе
885   Записывает в ImportResults значение FLidarPointCloudImportResults(&bAsyncCancelled, [this, Notification, AsyncParameters](float Progress) { Notification->SetProgress(50.0f * Progress); if (AsyncParameters.ProgressCallback) { AsyncParameters.ProgressCallback(50.0f * Progress); } })
894   Если (ULidarPointCloudFileIO::Import(SourcePath.FilePath, ImportSettings, ImportResults))
897     Вызывает Initialize(ImportResults.Bounds)
899     Объявляет — FScopeBenchmarkTimer BenchmarkTimer("Octree Build-Up");
901     Записывает в bSuccess значение InsertPoints_NoLock(ImportResults.Points.GetData(), ImportResults.Points.Num(), GetDefault<ULidarPointCloudSettings>()->DuplicateHandling, false, -LocationOffset, &bAsyncCancelled, [this, Notification, AsyncParameters](float Progress) { Notification->SetProgress(50.0f + 50.0f * Progress); if (AsyncParameters.ProgressCallback) { AsyncParameters.ProgressCallback(50.0f + 50.0f * Progress); } })
910     Если (!bSuccess)
912       Записывает в BenchmarkTimer.bActive значение false
917 Если (bSuccess)
919   Записывает в ClassificationsImported значение ImportResults.ClassificationsImported
921   Вызывает RefreshBounds()
922   Записывает в OriginalCoordinates значение LocationOffset + ImportResults.OriginalCoordinates
925   Записывает в LocationOffset значение bCenter ? FVector::ZeroVector : OriginalCoordinates
928   Вызывает SetOptimalCollisionError()
930 Иначе
932   Вызывает Octree.Empty(true)
934   Записывает в OriginalCoordinates значение FVector::ZeroVector
935   Записывает в LocationOffset значение FVector::ZeroVector
938   Записывает в PointCloudAssetRegistryCache.PointCount значение FString::FromInt(Octree.GetNumPoints())
942 Если (!HasAnyFlags(RF_BeginDestroyed))
944   Объявляет — auto PostFunction = [this, Notification, bSuccess]() { MarkPackageDirty(); Notification->Close(bSuccess); OnPointCloudRebuiltEvent.Broadcast(); if (bSuccess) { FScopeLock Lock(&ProcessingLock); if (GetDefault<ULidarPointCloudSettings>()->bAutoCalculateNormalsOnImport) { CalculateNormals(nullptr, nullptr); } if (GetDefault<ULidarPointCloudSettings>()->bAutoBuildCollisionOnImport) { BuildCollision(); } } };
967   Если (IsInGameThread())
969     Вызывает PostFunction()
971   Иначе
973     Вызывает AsyncTask(ENamedThreads::GameThread, MoveTemp(PostFunction))
977 Если (AsyncParameters.CompletionCallback)
979   Вызывает AsyncParameters.CompletionCallback(bSuccess)
982 Если (!bSuccess)
984   Вызывает PC_ERROR("Point Cloud importing failed or cancelled.")
```

<a id="sym-199060"></a>

## ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0902

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 865 · function

```
ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0902(float Progress)
```

Лямбда AST · строки 865–871

```
864 Захват лямбды — [this, Notification, AsyncParameters]
866 Вызывает Notification->SetProgress(100.0f * Progress)
867 Если (AsyncParameters.ProgressCallback)
869   Вызывает AsyncParameters.ProgressCallback(100.0f * Progress)
```

<a id="sym-199061"></a>

## ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0a02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 873 · function

```
ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0a02(const FBox& Bounds, FVector InOriginalCoordinates)
```

Лямбда AST · строки 873–875

```
872 Захват лямбды — [this]
874 Вызывает Initialize(Bounds.ShiftBy(-InOriginalCoordinates))
```

<a id="sym-199062"></a>

## ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0b02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 877 · function

```
ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0b02(TArray64<FLidarPointCloudPoint>* Points)
```

Лямбда AST · строки 877–879

```
876 Захват лямбды — [this]
878 Вызывает Octree.InsertPoints(Points->GetData(), Points->Num(), GetDefault<ULidarPointCloudSettings>()->DuplicateHandling, false, (FVector3f)-LocationOffset)
```

<a id="sym-199063"></a>

## ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0c02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 886 · function

```
ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0c02(float Progress)
```

Лямбда AST · строки 886–892

```
885 Захват лямбды — [this, Notification, AsyncParameters]
887 Вызывает Notification->SetProgress(50.0f * Progress)
888 Если (AsyncParameters.ProgressCallback)
890   Вызывает AsyncParameters.ProgressCallback(50.0f * Progress)
```

<a id="sym-199064"></a>

## ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0d02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 902 · function

```
ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0d02(float Progress)
```

Лямбда AST · строки 902–908

```
901 Захват лямбды — [this, Notification, AsyncParameters]
903 Вызывает Notification->SetProgress(50.0f + 50.0f * Progress)
904 Если (AsyncParameters.ProgressCallback)
906   Вызывает AsyncParameters.ProgressCallback(50.0f + 50.0f * Progress)
```

<a id="sym-199065"></a>

## ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0e02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 944 · function

```
ULidarPointCloud::Reimport::__anonf7874a8a0802::__anonf7874a8a0e02()
```

Лямбда AST · строки 944–964

```
944 Захват лямбды — [this, Notification, bSuccess]
945 Вызывает MarkPackageDirty()
946 Вызывает Notification->Close(bSuccess)
947 Вызывает OnPointCloudRebuiltEvent.Broadcast()
949 Если (bSuccess)
951   Объявляет — FScopeLock Lock(&ProcessingLock);
953   Если (GetDefault<ULidarPointCloudSettings>()->bAutoCalculateNormalsOnImport)
955     Вызывает CalculateNormals(nullptr, nullptr)
958   Если (GetDefault<ULidarPointCloudSettings>()->bAutoBuildCollisionOnImport)
960     Вызывает BuildCollision()
```

<a id="sym-199066"></a>

## ULidarPointCloud::Reimport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1008 · function

```
void ULidarPointCloud::Reimport(UObject * WorldContextObject,bool bUseAsync,FLatentActionInfo LatentInfo,ELidarPointCloudAsyncMode & AsyncMode,float & Progress)
```

AST · строки 1008–1031

```
1010 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1012   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
1013   Если (LatentActionManager.FindExistingAction<FPointCloudLatentAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
1015     Записывает в AsyncMode значение ELidarPointCloudAsyncMode::Progress
1016     Объявляет — FPointCloudLatentAction* CompletionAction = new FPointCloudLatentAction(LatentInfo, AsyncMode);
1018     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, CompletionAction)
1020     Вызывает Reimport(FLidarPointCloudAsyncParameters(bUseAsync, [&Progress, &AsyncMode](float InProgress) { Progress = InProgress; }, [&AsyncMode](bool bSuccess) { AsyncMode = bSuccess ? ELidarPointCloudAsyncMode::Success : ELidarPointCloudAsyncMode::Failure; }))
```

<a id="sym-199067"></a>

## ULidarPointCloud::Reimport::__anonf7874a8a0f02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1022 · function

```
ULidarPointCloud::Reimport::__anonf7874a8a0f02(float InProgress)
```

Лямбда AST · строки 1022–1024

```
1021 Захват лямбды — [&Progress, &AsyncMode]
1023 Записывает в Progress значение InProgress
```

<a id="sym-199068"></a>

## ULidarPointCloud::Reimport::__anonf7874a8a1002

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1026 · function

```
ULidarPointCloud::Reimport::__anonf7874a8a1002(bool bSuccess)
```

Лямбда AST · строки 1026–1028

```
1025 Захват лямбды — [&AsyncMode]
1027 Записывает в AsyncMode значение bSuccess ? ELidarPointCloudAsyncMode::Success : ELidarPointCloudAsyncMode::Failure
```

<a id="sym-199069"></a>

## ULidarPointCloud::Export

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1033 · function

```
bool ULidarPointCloud::Export(const FString & Filename)
```

Возвращает результат ULidarPointCloudFileIO::Export с аргументами Filename, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1033–1036

```
1035 Возвращает ULidarPointCloudFileIO::Export(Filename, this)
```

<a id="sym-199070"></a>

## ULidarPointCloud::InsertPoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1038 · function

```
void ULidarPointCloud::InsertPoint(const FLidarPointCloudPoint & Point,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation)
```

AST · строки 1038–1046

```
1040 Объявляет — FScopeLock Lock(&Octree.DataLock);
1042 Вызывает Octree.InsertPoint(&Point, DuplicateHandling, bRefreshPointsBounds, (FVector3f)Translation)
1045 Записывает в PointCloudAssetRegistryCache.PointCount значение FString::FromInt(Octree.GetNumPoints())
```

<a id="sym-199071"></a>

## ULidarPointCloud::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1048 · function

```
bool ULidarPointCloud::InsertPoints(FLidarPointCloudPoint * InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled,TFunction<void (float)> ProgressCallback)
```

AST · строки 1048–1051

```
1050 Возвращает InsertPoints_Internal(InPoints, Count, DuplicateHandling, bRefreshPointsBounds, Translation, bCanceled, MoveTemp(ProgressCallback))
```

<a id="sym-199072"></a>

## ULidarPointCloud::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1053 · function

```
bool ULidarPointCloud::InsertPoints(const FLidarPointCloudPoint * InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled,TFunction<void (float)> ProgressCallback)
```

AST · строки 1053–1056

```
1055 Возвращает InsertPoints_Internal(InPoints, Count, DuplicateHandling, bRefreshPointsBounds, Translation, bCanceled, MoveTemp(ProgressCallback))
```

<a id="sym-199073"></a>

## ULidarPointCloud::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1058 · function

```
bool ULidarPointCloud::InsertPoints(FLidarPointCloudPoint ** InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled,TFunction<void (float)> ProgressCallback)
```

AST · строки 1058–1061

```
1060 Возвращает InsertPoints_Internal(InPoints, Count, DuplicateHandling, bRefreshPointsBounds, Translation, bCanceled, MoveTemp(ProgressCallback))
```

<a id="sym-199074"></a>

## ULidarPointCloud::InsertPoints_NoLock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1063 · function

```
bool ULidarPointCloud::InsertPoints_NoLock(FLidarPointCloudPoint * InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled,TFunction<void (float)> ProgressCallback)
```

AST · строки 1063–1066

```
1065 Возвращает InsertPoints_NoLock_Internal(InPoints, Count, DuplicateHandling, bRefreshPointsBounds, Translation, bCanceled, MoveTemp(ProgressCallback))
```

<a id="sym-199075"></a>

## ULidarPointCloud::InsertPoints_NoLock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1068 · function

```
bool ULidarPointCloud::InsertPoints_NoLock(const FLidarPointCloudPoint * InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled,TFunction<void (float)> ProgressCallback)
```

AST · строки 1068–1071

```
1070 Возвращает InsertPoints_NoLock_Internal(InPoints, Count, DuplicateHandling, bRefreshPointsBounds, Translation, bCanceled, MoveTemp(ProgressCallback))
```

<a id="sym-199076"></a>

## ULidarPointCloud::InsertPoints_NoLock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1073 · function

```
bool ULidarPointCloud::InsertPoints_NoLock(FLidarPointCloudPoint ** InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled,TFunction<void (float)> ProgressCallback)
```

AST · строки 1073–1076

```
1075 Возвращает InsertPoints_NoLock_Internal(InPoints, Count, DuplicateHandling, bRefreshPointsBounds, Translation, bCanceled, MoveTemp(ProgressCallback))
```

<a id="sym-199077"></a>

## ULidarPointCloud::InsertPoints_NoLock_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1079 · function

```
bool ULidarPointCloud::InsertPoints_NoLock_Internal(T InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled,TFunction<void (float)> ProgressCallback)
```

AST · строки 1079–1161

```
1081 Если (bOptimizedForDynamicData)
1083   Вызывает Octree.InsertPoints(InPoints, Count, DuplicateHandling, bRefreshPointsBounds, (FVector3f)Translation)
1085   Если (ProgressCallback)
1087     Вызывает ProgressCallback(1.0)
1090   Возвращает true
1092 Иначе
1094   Объявляет — const int32 MaxBatchSize = GetDefault<ULidarPointCloudSettings>()->MultithreadingInsertionBatchSize;
1097   Объявляет — int64 RefreshStatusFrequency = Count * 0.01f;
1098   Объявляет — FThreadSafeCounter64 ProcessedPoints(0);
1099   Объявляет — int64 TotalProcessedPoints = 0;
1101   Объявляет — const int32 NumThreads = FMath::Min(FPlatformMisc::NumberOfCoresIncludingHyperthreads() - 1, (int32)(Count / MaxBatchSize) + 1);
1102   Объявляет — TArray<TFuture<void>>ThreadResults;
1103   Вызывает ThreadResults.Reserve(NumThreads)
1104   Объявляет — const int64 NumPointsPerThread = Count / NumThreads + 1;
1106   Объявляет — FCriticalSection ProgressCallbackLock;
1109   Цикл — for (int32 ThreadID = 0; ThreadID < NumThreads; ThreadID++)
1111     Вызывает ThreadResults.Add(Async(EAsyncExecution::Thread, [this, ThreadID, DuplicateHandling, bRefreshPointsBounds, MaxBatchSize, NumPointsPerThread, RefreshStatusFrequency, &ProcessedPoints, &TotalProcessedPoints, InPoints, Count, &ProgressCallback, &ProgressCallbackLock, &bCanceled, &Translation] { int64 Idx = ThreadID * NumPointsPerThread; int64 MaxIdx = FMath::Min(Idx + NumPointsPerThread, Count); T DataPointer = InPoints + Idx; while (Idx < MaxIdx) { int32 BatchSize = FMath::Min(MaxIdx - Idx, (int64)MaxBatchSize); Octree.InsertPoints(DataPointer, BatchSize, DuplicateHandling, bRefreshPointsBounds, (FVector3f)Translation); if (ProgressCallback) { ProcessedPoints.Add(BatchSize); if (ProcessedPoints.GetValue() > RefreshStatusFrequency) { FScopeLock Lock(&ProgressCallbackLock); TotalProcessedPoints += ProcessedPoints.GetValue(); ProcessedPoints.Reset(); ProgressCallback((double)TotalProcessedPoints / Count); } } if (bCanceled && *bCanceled) { break; } Idx += BatchSize; DataPointer += BatchSize; } }))
1147   Перебор — for (const TFuture<void>& ThreadResult : ThreadResults)
1149     Вызывает ThreadResult.Get()
1153   Если (!HasAnyFlags(RF_BeginDestroyed))
1156     Записывает в PointCloudAssetRegistryCache.PointCount значение FString::FromInt(Octree.GetNumPoints())
1159   Возвращает !bCanceled || !(*bCanceled)
```

<a id="sym-199078"></a>

## ULidarPointCloud::InsertPoints_NoLock_Internal::__anonf7874a8a1102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1112 · function

```
ULidarPointCloud::InsertPoints_NoLock_Internal::__anonf7874a8a1102
```

Лямбда AST · строки 1112–1143

```
1111 Захват лямбды — [this, ThreadID, DuplicateHandling, bRefreshPointsBounds, MaxBatchSize, NumPointsPerThread, RefreshStatusFrequency, &ProcessedPoints, &TotalProcessedPoints, InPoints, Count, &ProgressCallback, &ProgressCallbackLock, &bCanceled, &Translation]
1113 Объявляет — int64 Idx = ThreadID * NumPointsPerThread;
1114 Объявляет — int64 MaxIdx = FMath::Min(Idx + NumPointsPerThread, Count);
1115 Объявляет — T DataPointer = InPoints + Idx;
1117 Цикл с условием — while (Idx < MaxIdx)
1119   Объявляет — int32 BatchSize = FMath::Min(MaxIdx - Idx, (int64)MaxBatchSize);
1121   Вызывает Octree.InsertPoints(DataPointer, BatchSize, DuplicateHandling, bRefreshPointsBounds, (FVector3f)Translation)
1123   Если (ProgressCallback)
1125     Вызывает ProcessedPoints.Add(BatchSize)
1126     Если (ProcessedPoints.GetValue() > RefreshStatusFrequency)
1128       Объявляет — FScopeLock Lock(&ProgressCallbackLock);
1129       Обновляет TotalProcessedPoints операцией += с ProcessedPoints.GetValue()
1130       Вызывает ProcessedPoints.Reset()
1131       Вызывает ProgressCallback((double)TotalProcessedPoints / Count)
1135   Если (bCanceled && *bCanceled)
1137     Выходит из ближайшего цикла или switch — break;
1140   Обновляет Idx операцией += с BatchSize
1141   Обновляет DataPointer операцией += с BatchSize
```

<a id="sym-199079"></a>

## ULidarPointCloud::SetData_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1164 · function

```
bool ULidarPointCloud::SetData_Internal(T Points,const int64 & Count,TFunction<void (float)> ProgressCallback)
```

AST · строки 1164–1216

```
1167 Объявляет — FScopeLock Lock(&ProcessingLock);
1170 Объявляет — FBox Bounds = CalculateBoundsFromPoints(Points, Count);
1172 Объявляет — bool bSuccess = false;
1175 Если (Bounds.IsValid)
1178   Объявляет — FScopeLock DataLock(&Octree.DataLock);
1181   Вызывает Initialize(Bounds)
1183   Записывает в bSuccess значение InsertPoints_NoLock(Points, Count, GetDefault<ULidarPointCloudSettings>()->DuplicateHandling, false, -LocationOffset, nullptr, MoveTemp(ProgressCallback))
1185   Если (!bSuccess)
1187     Вызывает Octree.Empty(true)
1191   Если (!HasAnyFlags(RF_BeginDestroyed))
1193     Объявляет — auto PostFunction = [this, bSuccess]() { MarkPackageDirty(); OnPointCloudRebuiltEvent.Broadcast(); };
1199     Если (IsInGameThread())
1201       Вызывает PostFunction()
1203     Иначе
1205       Вызывает AsyncTask(ENamedThreads::GameThread, MoveTemp(PostFunction))
1210 Если (!bSuccess)
1212   Вызывает PC_ERROR("Setting Point Cloud data failed.")
1215 Возвращает bSuccess
```

<a id="sym-199080"></a>

## ULidarPointCloud::SetData_Internal::__anonf7874a8a1202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1193 · function

```
ULidarPointCloud::SetData_Internal::__anonf7874a8a1202()
```

Лямбда AST · строки 1193–1196

```
1193 Захват лямбды — [this, bSuccess]
1194 Вызывает MarkPackageDirty()
1195 Вызывает OnPointCloudRebuiltEvent.Broadcast()
```

<a id="sym-199081"></a>

## ULidarPointCloud::SetData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1218 · function

```
bool ULidarPointCloud::SetData(const FLidarPointCloudPoint * Points,const int64 & Count,TFunction<void (float)> ProgressCallback)
```

AST · строки 1218–1221

```
1220 Возвращает SetData_Internal(Points, Count, MoveTemp(ProgressCallback))
```

<a id="sym-199082"></a>

## ULidarPointCloud::SetData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1223 · function

```
bool ULidarPointCloud::SetData(FLidarPointCloudPoint ** Points,const int64 & Count,TFunction<void (float)> ProgressCallback)
```

AST · строки 1223–1226

```
1225 Возвращает SetData_Internal(Points, Count, MoveTemp(ProgressCallback))
```

<a id="sym-199083"></a>

## ULidarPointCloud::Merge

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1228 · function

```
void ULidarPointCloud::Merge(TArray<ULidarPointCloud * > PointCloudsToMerge,TFunction<void (void)> ProgressCallback)
```

AST · строки 1228–1333

```
1230 Цикл — for (int32 i = 0; i < PointCloudsToMerge.Num(); i++)
1232   Если (!IsValid(PointCloudsToMerge[i]) || PointCloudsToMerge[i] == this)
1234     Вызывает PointCloudsToMerge.RemoveAtSwap(i--, EAllowShrinking::No)
1238 Вызывает PointCloudsToMerge.Shrink()
1241 Если (PointCloudsToMerge.Num() == 0)
1243   Завершает вызов без значения
1246 Объявляет — FScopeBenchmarkTimer Timer("Merge");
1249 Объявляет — FScopeLock Lock(&ProcessingLock);
1250 Объявляет — FScopeLock DataLock(&Octree.DataLock);
1252 Если (ProgressCallback)
1254   Вызывает ProgressCallback()
1258 Объявляет — FBox NewBounds(EForceInit::ForceInit);
1259 Объявляет — FBox NewAbsoluteBounds(EForceInit::ForceInit);
1262 Если (GetNumPoints() > 0)
1264   Обновляет NewBounds операцией += с GetBounds(false)
1265   Обновляет NewAbsoluteBounds операцией += с GetBounds(true)
1268 Перебор — for (ULidarPointCloud* Asset : PointCloudsToMerge)
1270   Обновляет NewBounds операцией += с Asset->GetBounds(false)
1271   Обновляет NewAbsoluteBounds операцией += с Asset->GetBounds(true)
1273   Перебор — for (uint8& Classification : Asset->ClassificationsImported)
1275     Вызывает ClassificationsImported.AddUnique(Classification)
1280 Объявляет — TArray<FLidarPointCloudPoint> Points;
1281 Вызывает GetPointsAsCopies(Points, false)
1283 Объявляет — FVector OldLocationOffset = LocationOffset;
1286 Вызывает Initialize(NewBounds)
1288 Записывает в OriginalCoordinates значение NewAbsoluteBounds.GetCenter()
1291 Вызывает InsertPoints(Points, GetDefault<ULidarPointCloudSettings>()->DuplicateHandling, false, OldLocationOffset - LocationOffset)
1293 Вызывает Points.Empty()
1295 Объявляет — TArray<TFuture<void>> ThreadResults;
1297 Объявляет — const ULidarPointCloudSettings* Settings = GetDefault<ULidarPointCloudSettings>();
1298 Объявляет — const int32 MaxBatchSize = Settings->MultithreadingInsertionBatchSize;
1299 Объявляет — const ELidarPointCloudDuplicateHandling DuplicateHandling = Settings->DuplicateHandling;
1302 Перебор — for (ULidarPointCloud* Asset : PointCloudsToMerge)
1304   Если (ProgressCallback)
1306     Вызывает ProgressCallback()
1309   Объявляет — const FVector3f Translation = (FVector3f)(Asset->LocationOffset - LocationOffset);
1310   Вызывает Asset->Octree.GetPointsAsCopiesInBatches([this, &ThreadResults, DuplicateHandling, Translation](TSharedPtr<TArray64<FLidarPointCloudPoint>> Points) { ThreadResults.Add(Async(EAsyncExecution::ThreadPool, [this, Points, DuplicateHandling, Translation]() { Octree.InsertPoints(Points->GetData(), Points->Num(), DuplicateHandling, false, Translation); })); }, MaxBatchSize, false)
1319 Если (ProgressCallback)
1321   Вызывает ProgressCallback()
1324 Перебор — for (const TFuture<void>& ThreadResult : ThreadResults)
1326   Вызывает ThreadResult.Get()
1329 Вызывает SetOptimalCollisionError()
1331 Вызывает MarkPackageDirty()
1332 Вызывает OnPointCloudRebuiltEvent.Broadcast()
```

<a id="sym-199084"></a>

## ULidarPointCloud::Merge::__anonf7874a8a1302

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1311 · function

```
ULidarPointCloud::Merge::__anonf7874a8a1302(TSharedPtr<TArray64<FLidarPointCloudPoint>> Points)
```

Лямбда AST · строки 1311–1315

```
1310 Захват лямбды — [this, &ThreadResults, DuplicateHandling, Translation]
1312 Вызывает ThreadResults.Add(Async(EAsyncExecution::ThreadPool, [this, Points, DuplicateHandling, Translation]() { Octree.InsertPoints(Points->GetData(), Points->Num(), DuplicateHandling, false, Translation); }))
```

<a id="sym-199085"></a>

## ULidarPointCloud::Merge::__anonf7874a8a1302::__anonf7874a8a1402

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1312 · function

```
ULidarPointCloud::Merge::__anonf7874a8a1302::__anonf7874a8a1402()
```

Лямбда AST · строки 1312–1314

```
1312 Захват лямбды — [this, Points, DuplicateHandling, Translation]
1313 Вызывает Octree.InsertPoints(Points->GetData(), Points->Num(), DuplicateHandling, false, Translation)
```

<a id="sym-199086"></a>

## ULidarPointCloud::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1335 · function

```
void ULidarPointCloud::CalculateNormals(FLatentActionInfo LatentInfo)
```

AST · строки 1335–1348

```
1337 Если (UWorld* World = GetWorld())
1339   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
1340   Если (LatentActionManager.FindExistingAction<FPointCloudLatentAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
1342     Объявляет — ELidarPointCloudAsyncMode AsyncMode = ELidarPointCloudAsyncMode::Progress;
1343     Объявляет — FPointCloudLatentAction* CompletionAction = new FPointCloudLatentAction(LatentInfo, AsyncMode);
1344     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, CompletionAction)
1345     Вызывает CalculateNormals(nullptr, [&AsyncMode] { AsyncMode = ELidarPointCloudAsyncMode::Success; })
```

<a id="sym-199087"></a>

## ULidarPointCloud::CalculateNormals::__anonf7874a8a1502

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1345 · function

```
ULidarPointCloud::CalculateNormals::__anonf7874a8a1502
```

Лямбда AST · строки 1345–1345

```
1345 Захват лямбды — [&AsyncMode]
1345 Записывает в AsyncMode значение ELidarPointCloudAsyncMode::Success
```

<a id="sym-199088"></a>

## ULidarPointCloud::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1350 · function

```
void ULidarPointCloud::CalculateNormals(TArray64<FLidarPointCloudPoint * > * Points,TFunction<void (void)> CompletionCallback)
```

AST · строки 1350–1387

```
1352 Объявляет — FScopeTryLock Lock(&ProcessingLock);
1354 Если (!Lock.IsLocked())
1356   Вызывает PC_ERROR("Cannot calculate normals for the asset - data is currently being used.")
1357   Завершает вызов без значения
1360 Записывает в bAsyncCancelled значение false
1361 Объявляет — TSharedRef<FLidarPointCloudNotification, ESPMode::ThreadSafe> Notification = Notifications.Create("Calculating Normals", &bAsyncCancelled);
1362 Вызывает Async(EAsyncExecution::Thread, [this, Points] { // This will take over the lock FScopeLock Lock(&ProcessingLock); // Wait for rendering to complete before proceeding and lock the access to the data FScopeLock DataLock(&Octree.DataLock); Octree.CalculateNormals(&bAsyncCancelled, NormalsQuality, NormalsNoiseTolerance, Points); }, [this, Notification, _CompletionCallback = MoveTemp(CompletionCallback)] { AsyncTask(ENamedThreads::GameThread, [this, Notification] { MarkPackageDirty(); Notification->Close(!bAsyncCancelled); OnPointCloudNormalsUpdatedEvent.Broadcast(); }); if (_CompletionCallback) { _CompletionCallback(); } })
```

<a id="sym-199089"></a>

## ULidarPointCloud::CalculateNormals::__anonf7874a8a1602

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1364 · function

```
ULidarPointCloud::CalculateNormals::__anonf7874a8a1602
```

Лямбда AST · строки 1364–1372

```
1363 Захват лямбды — [this, Points]
1366 Объявляет — FScopeLock Lock(&ProcessingLock);
1369 Объявляет — FScopeLock DataLock(&Octree.DataLock);
1371 Вызывает Octree.CalculateNormals(&bAsyncCancelled, NormalsQuality, NormalsNoiseTolerance, Points)
```

<a id="sym-199090"></a>

## ULidarPointCloud::CalculateNormals::__anonf7874a8a1702

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1374 · function

```
ULidarPointCloud::CalculateNormals::__anonf7874a8a1702
```

Лямбда AST · строки 1374–1386

```
1373 Захват лямбды — [this, Notification, _CompletionCallback = MoveTemp(CompletionCallback)]
1375 Вызывает AsyncTask(ENamedThreads::GameThread, [this, Notification] { MarkPackageDirty(); Notification->Close(!bAsyncCancelled); OnPointCloudNormalsUpdatedEvent.Broadcast(); })
1382 Если (_CompletionCallback)
1384   Вызывает _CompletionCallback()
```

<a id="sym-199091"></a>

## ULidarPointCloud::CalculateNormals::__anonf7874a8a1702::__anonf7874a8a1802

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1376 · function

```
ULidarPointCloud::CalculateNormals::__anonf7874a8a1702::__anonf7874a8a1802
```

Лямбда AST · строки 1376–1380

```
1375 Захват лямбды — [this, Notification]
1377 Вызывает MarkPackageDirty()
1378 Вызывает Notification->Close(!bAsyncCancelled)
1379 Вызывает OnPointCloudNormalsUpdatedEvent.Broadcast()
```

<a id="sym-199092"></a>

## ULidarPointCloud::GetTriMeshSizeEstimates

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1389 · function

```
bool ULidarPointCloud::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

AST · строки 1389–1394

```
1391 Записывает в OutTriMeshEstimates.VerticeCount значение Octree.GetCollisionData()->Vertices.Num()
1393 Возвращает true
```

<a id="sym-199093"></a>

## ULidarPointCloud::GetPhysicsTriMeshData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1396 · function

```
bool ULidarPointCloud::GetPhysicsTriMeshData(FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

AST · строки 1396–1402

```
1398 Записывает в CollisionData->Vertices значение Octree.GetCollisionData()->Vertices
1399 Записывает в CollisionData->Indices значение Octree.GetCollisionData()->Indices
1401 Возвращает true
```

<a id="sym-199094"></a>

## ULidarPointCloud::GetBodySetup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1404 · function

```
UBodySetup * ULidarPointCloud::GetBodySetup()
```

AST · строки 1404–1407

```
1406 Возвращает IsValid(BodySetup) ? BodySetup : nullptr
```

<a id="sym-199095"></a>

## ULidarPointCloud::AlignClouds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1409 · function

```
void ULidarPointCloud::AlignClouds(TArray<ULidarPointCloud * > PointCloudsToAlign)
```

AST · строки 1409–1424

```
1411 Объявляет — FBox CombinedBounds(EForceInit::ForceInit);
1414 Перебор — for (ULidarPointCloud* Asset : PointCloudsToAlign)
1416   Обновляет CombinedBounds операцией += с Asset->GetBounds(true)
1420 Перебор — for (ULidarPointCloud* Asset : PointCloudsToAlign)
1422   Вызывает Asset->SetLocationOffset(Asset->OriginalCoordinates - CombinedBounds.GetCenter())
```

<a id="sym-199096"></a>

## ULidarPointCloud::CreateFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1426 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromFile(const FString & Filename,const FLidarPointCloudAsyncParameters & AsyncParameters,TSharedPtr<struct FLidarPointCloudImportSettings> ImportSettings,UObject * InParent,FName InName,EObjectFlags Flags)
```

AST · строки 1426–1460

```
1428 Ветка препроцессора — #if WITH_EDITOR
1429   Объявляет — FOnPointCloudChanged OnPointCloudRebuiltEvent;
1430   Объявляет — FOnPointCloudChanged OnPointCloudUpdateCollisionEvent;
1431   Объявляет — bool bOldPointCloudExists = false;
1434   Объявляет — ULidarPointCloud* OldPointCloud = Cast<ULidarPointCloud>(StaticFindObjectFast(nullptr, InParent, InName, EFindObjectFlags::ExactClass));
1435   Если (OldPointCloud)
1437     Записывает в bOldPointCloudExists значение true
1440     Записывает в OnPointCloudRebuiltEvent значение OldPointCloud->OnPointCloudRebuiltEvent
1441     Записывает в OnPointCloudUpdateCollisionEvent значение OldPointCloud->OnPointCloudUpdateCollisionEvent
1445 Объявляет — ULidarPointCloud* PointCloud = NewObject<ULidarPointCloud>(InParent, InName, Flags);
1447 Ветка препроцессора — #if WITH_EDITOR
1448   Если (bOldPointCloudExists)
1450     Записывает в PointCloud->OnPointCloudRebuiltEvent значение OnPointCloudRebuiltEvent
1451     Записывает в PointCloud->OnPointCloudUpdateCollisionEvent значение OnPointCloudUpdateCollisionEvent
1455 Вызывает PointCloud->SetSourcePath(Filename)
1456 Записывает в PointCloud->ImportSettings значение ImportSettings
1457 Вызывает PointCloud->Reimport(AsyncParameters)
1459 Возвращает PointCloud
```

<a id="sym-199097"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1463 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(T Points,const int64 & Count,const FLidarPointCloudAsyncParameters & AsyncParameters)
```

AST · строки 1463–1489

```
1465 Объявляет — ULidarPointCloud* PC = NewObject<ULidarPointCloud>();
1468 Если (Points && Count > 0)
1471   Если (AsyncParameters.bUseAsync)
1473     Вызывает Async(EAsyncExecution::Thread, [PC, AsyncParameters, Points, Count] { bool bSuccess = PC->SetData(Points, Count, AsyncParameters.ProgressCallback); if (AsyncParameters.CompletionCallback) { AsyncParameters.CompletionCallback(bSuccess); } })
1482   Иначе
1484     Вызывает PC->SetData(Points, Count)
1488 Возвращает PC
```

<a id="sym-199098"></a>

## ULidarPointCloud::CreateFromData::__anonf7874a8a1902

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1474 · function

```
ULidarPointCloud::CreateFromData::__anonf7874a8a1902
```

Лямбда AST · строки 1474–1480

```
1473 Захват лямбды — [PC, AsyncParameters, Points, Count]
1475 Объявляет — bool bSuccess = PC->SetData(Points, Count, AsyncParameters.ProgressCallback);
1476 Если (AsyncParameters.CompletionCallback)
1478   Вызывает AsyncParameters.CompletionCallback(bSuccess)
```

<a id="sym-199099"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1491 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(const TArray<FLidarPointCloudPoint> & Points,const bool & bUseAsync)
```

AST · строки 1491–1494

```
1493 Возвращает CreateFromData(Points.GetData(), Points.Num(), FLidarPointCloudAsyncParameters(bUseAsync))
```

<a id="sym-199100"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1496 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(const TArray64<FLidarPointCloudPoint> & Points,const bool & bUseAsync)
```

AST · строки 1496–1499

```
1498 Возвращает CreateFromData(Points.GetData(), Points.Num(), FLidarPointCloudAsyncParameters(bUseAsync))
```

<a id="sym-199101"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1501 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(const TArray<FLidarPointCloudPoint> & Points,const FLidarPointCloudAsyncParameters & AsyncParameters)
```

AST · строки 1501–1504

```
1503 Возвращает CreateFromData(Points.GetData(), Points.Num(), AsyncParameters)
```

<a id="sym-199102"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1506 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(const TArray64<FLidarPointCloudPoint> & Points,const FLidarPointCloudAsyncParameters & AsyncParameters)
```

AST · строки 1506–1509

```
1508 Возвращает CreateFromData(Points.GetData(), Points.Num(), AsyncParameters)
```

<a id="sym-199103"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1511 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(TArray<FLidarPointCloudPoint * > & Points,const bool & bUseAsync)
```

AST · строки 1511–1514

```
1513 Возвращает CreateFromData(Points.GetData(), Points.Num(), FLidarPointCloudAsyncParameters(bUseAsync))
```

<a id="sym-199104"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1516 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(TArray64<FLidarPointCloudPoint * > & Points,const bool & bUseAsync)
```

AST · строки 1516–1519

```
1518 Возвращает CreateFromData(Points.GetData(), Points.Num(), FLidarPointCloudAsyncParameters(bUseAsync))
```

<a id="sym-199105"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1521 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(TArray<FLidarPointCloudPoint * > & Points,const FLidarPointCloudAsyncParameters & AsyncParameters)
```

AST · строки 1521–1524

```
1523 Возвращает CreateFromData(Points.GetData(), Points.Num(), AsyncParameters)
```

<a id="sym-199106"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1526 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(TArray64<FLidarPointCloudPoint * > & Points,const FLidarPointCloudAsyncParameters & AsyncParameters)
```

AST · строки 1526–1529

```
1528 Возвращает CreateFromData(Points.GetData(), Points.Num(), AsyncParameters)
```

<a id="sym-199107"></a>

## ULidarPointCloud::CalculateBoundsFromPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1531 · function

```
FBox ULidarPointCloud::CalculateBoundsFromPoints(const FLidarPointCloudPoint * Points,const int64 & Count)
```

AST · строки 1531–1545

```
1533 Объявляет — FBox Bounds(EForceInit::ForceInit);
1536 Если (Points && Count > 0)
1538   Цикл — for (const FLidarPointCloudPoint* Data = Points, *DataEnd = Data + Count; Data != DataEnd; ++Data)
1540     Обновляет Bounds операцией += с (FVector)Data->Location
1544 Возвращает Bounds
```

<a id="sym-199108"></a>

## ULidarPointCloud::CalculateBoundsFromPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1547 · function

```
FBox ULidarPointCloud::CalculateBoundsFromPoints(FLidarPointCloudPoint ** Points,const int64 & Count)
```

AST · строки 1547–1561

```
1549 Объявляет — FBox Bounds(EForceInit::ForceInit);
1552 Если (Points && Count > 0)
1554   Цикл — for (FLidarPointCloudPoint** Data = Points, **DataEnd = Data + Count; Data != DataEnd; ++Data)
1556     Обновляет Bounds операцией += с (FVector)(*Data)->Location
1560 Возвращает Bounds
```

<a id="sym-199109"></a>

## ULidarPointCloud::FinishPhysicsAsyncCook

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1563 · function

```
void ULidarPointCloud::FinishPhysicsAsyncCook(bool bSuccess,TSharedRef<FLidarPointCloudNotification,ESPMode::ThreadSafe> Notification)
```

AST · строки 1563–1577

```
1565 Вызывает FBenchmarkTimer::Log("CookingCollision")
1566 Вызывает Notification->Close(bSuccess)
1568 Если (bSuccess)
1570   Записывает в BodySetup значение NewBodySetup
1571   Вызывает ReleaseCollisionRendering(false)
1572   Вызывает InitializeCollisionRendering()
1573   Вызывает OnPointCloudUpdateCollisionEvent.Broadcast()
1576 Записывает в bCollisionBuildInProgress значение false
```

<a id="sym-199110"></a>

## ULidarPointCloud::GetPoints_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1580 · function

```
void ULidarPointCloud::GetPoints_Internal(TArray<FLidarPointCloudPoint *,T> & Points,int64 StartIndex,int64 Count)
```

Передаёт управление Octree.GetPoints с аргументами Points, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 1580–1583

```
1582 Вызывает Octree.GetPoints(Points, StartIndex, Count)
```

<a id="sym-199111"></a>

## ULidarPointCloud::GetPointsInSphere_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1586 · function

```
void ULidarPointCloud::GetPointsInSphere_Internal(TArray<FLidarPointCloudPoint *,T> & SelectedPoints,FSphere Sphere,const bool & bVisibleOnly)
```

AST · строки 1586–1590

```
1588 Обновляет Sphere.Center операцией -= с LocationOffset
1589 Вызывает Octree.GetPointsInSphere(SelectedPoints, Sphere, bVisibleOnly)
```

<a id="sym-199112"></a>

## ULidarPointCloud::GetPointsInBox_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1593 · function

```
void ULidarPointCloud::GetPointsInBox_Internal(TArray<FLidarPointCloudPoint *,T> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 1593–1596

```
1595 Вызывает Octree.GetPointsInBox(SelectedPoints, Box.ShiftBy(-LocationOffset), bVisibleOnly)
```

<a id="sym-199113"></a>

## ULidarPointCloud::GetPointsInConvexVolume_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1599 · function

```
void ULidarPointCloud::GetPointsInConvexVolume_Internal(TArray<FLidarPointCloudPoint *,T> & SelectedPoints,const FConvexVolume & ConvexVolume,const bool & bVisibleOnly)
```

Передаёт управление Octree.GetPointsInConvexVolume с аргументами SelectedPoints, ConvexVolume, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1599–1602

```
1601 Вызывает Octree.GetPointsInConvexVolume(SelectedPoints, ConvexVolume, bVisibleOnly)
```

<a id="sym-199114"></a>

## ULidarPointCloud::GetPointsAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1605 · function

```
void ULidarPointCloud::GetPointsAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & Points,bool bReturnWorldSpace,int64 StartIndex,int64 Count) const
```

AST · строки 1605–1609

```
1607 Объявляет — FTransform LocalToWorld(LocationOffset);
1608 Вызывает Octree.GetPointsAsCopies(Points, bReturnWorldSpace ? &LocalToWorld : nullptr, StartIndex, Count)
```

<a id="sym-199115"></a>

## ULidarPointCloud::GetPointsInSphereAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1612 · function

```
void ULidarPointCloud::GetPointsInSphereAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & SelectedPoints,FSphere Sphere,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

AST · строки 1612–1617

```
1614 Объявляет — FTransform LocalToWorld(LocationOffset);
1615 Обновляет Sphere.Center операцией -= с LocationOffset
1616 Вызывает Octree.GetPointsInSphereAsCopies(SelectedPoints, Sphere, bVisibleOnly, bReturnWorldSpace ? &LocalToWorld : nullptr)
```

<a id="sym-199116"></a>

## ULidarPointCloud::GetPointsInBoxAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1620 · function

```
void ULidarPointCloud::GetPointsInBoxAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

AST · строки 1620–1624

```
1622 Объявляет — FTransform LocalToWorld(LocationOffset);
1623 Вызывает Octree.GetPointsInBoxAsCopies(SelectedPoints, Box.ShiftBy(-LocationOffset), bVisibleOnly, bReturnWorldSpace ? &LocalToWorld : nullptr)
```

<a id="sym-199117"></a>

## ULidarPointCloud::InsertPoints_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1627 · function

```
bool ULidarPointCloud::InsertPoints_Internal(T InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled,TFunction<void (float)> ProgressCallback)
```

AST · строки 1627–1631

```
1629 Объявляет — FScopeLock Lock(&Octree.DataLock);
1630 Возвращает InsertPoints_NoLock_Internal(InPoints, Count, DuplicateHandling, bRefreshPointsBounds, Translation, bCanceled, MoveTemp(ProgressCallback))
```

<a id="sym-199118"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1646 · function

```
void ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile(UObject * WorldContextObject,const FString & Filename,bool bUseAsync,FLatentActionInfo LatentInfo,ELidarPointCloudAsyncMode & AsyncMode,float & Progress,ULidarPointCloud * & PointCloud)
```

AST · строки 1646–1649

```
1648 Вызывает CreatePointCloudFromFile(WorldContextObject, Filename, bUseAsync, LatentInfo, FLidarPointCloudImportSettings::MakeGeneric(Filename), AsyncMode, Progress, PointCloud)
```

<a id="sym-199119"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1651 · function

```
void ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile(UObject * WorldContextObject,const FString & Filename,bool bUseAsync,FLatentActionInfo LatentInfo,TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,ELidarPointCloudAsyncMode & AsyncMode,float & Progress,ULidarPointCloud * & PointCloud)
```

AST · строки 1651–1676

```
1653 Записывает в PointCloud значение nullptr
1654 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1656   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
1657   Если (LatentActionManager.FindExistingAction<FPointCloudLatentAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
1659     Записывает в AsyncMode значение ELidarPointCloudAsyncMode::Progress
1660     Объявляет — FPointCloudLatentAction* CompletionAction = new FPointCloudLatentAction(LatentInfo, AsyncMode);
1662     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, CompletionAction)
1664     Записывает в PointCloud значение ULidarPointCloud::CreateFromFile(Filename, FLidarPointCloudAsyncParameters(bUseAsync, [&Progress, &AsyncMode](float InProgress) { Progress = InProgress; }, [&AsyncMode](bool bSuccess) { AsyncMode = bSuccess ? ELidarPointCloudAsyncMode::Success : ELidarPointCloudAsyncMode::Failure; }), ImportSettings)
```

<a id="sym-199120"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile::__anonf7874a8a1a02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1666 · function

```
ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile::__anonf7874a8a1a02(float InProgress)
```

Лямбда AST · строки 1666–1668

```
1665 Захват лямбды — [&Progress, &AsyncMode]
1667 Записывает в Progress значение InProgress
```

<a id="sym-199121"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile::__anonf7874a8a1b02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1670 · function

```
ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile::__anonf7874a8a1b02(bool bSuccess)
```

Лямбда AST · строки 1670–1672

```
1669 Захват лямбды — [&AsyncMode]
1671 Записывает в AsyncMode значение bSuccess ? ELidarPointCloudAsyncMode::Success : ELidarPointCloudAsyncMode::Failure
```

<a id="sym-199122"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1678 · function

```
void ULidarPointCloudBlueprintLibrary::CreatePointCloudFromData(UObject * WorldContextObject,const TArray<FLidarPointCloudPoint> & Points,bool bUseAsync,FLatentActionInfo LatentInfo,ELidarPointCloudAsyncMode & AsyncMode,float & Progress,ULidarPointCloud * & PointCloud)
```

AST · строки 1678–1702

```
1680 Записывает в PointCloud значение nullptr
1681 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1683   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
1684   Если (LatentActionManager.FindExistingAction<FPointCloudLatentAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
1686     Записывает в AsyncMode значение ELidarPointCloudAsyncMode::Progress
1687     Объявляет — FPointCloudLatentAction* CompletionAction = new FPointCloudLatentAction(LatentInfo, AsyncMode);
1689     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, CompletionAction)
1691     Записывает в PointCloud значение ULidarPointCloud::CreateFromData(Points, FLidarPointCloudAsyncParameters(bUseAsync, [&Progress, &AsyncMode](float InProgress) { Progress = InProgress; }, [&AsyncMode](bool bSuccess) { AsyncMode = bSuccess ? ELidarPointCloudAsyncMode::Success : ELidarPointCloudAsyncMode::Failure; }))
```

<a id="sym-199123"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudFromData::__anonf7874a8a1c02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1693 · function

```
ULidarPointCloudBlueprintLibrary::CreatePointCloudFromData::__anonf7874a8a1c02(float InProgress)
```

Лямбда AST · строки 1693–1695

```
1692 Захват лямбды — [&Progress, &AsyncMode]
1694 Записывает в Progress значение InProgress
```

<a id="sym-199124"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudFromData::__anonf7874a8a1d02

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1697 · function

```
ULidarPointCloudBlueprintLibrary::CreatePointCloudFromData::__anonf7874a8a1d02(bool bSuccess)
```

Лямбда AST · строки 1697–1699

```
1696 Захват лямбды — [&AsyncMode]
1698 Записывает в AsyncMode значение bSuccess ? ELidarPointCloudAsyncMode::Success : ELidarPointCloudAsyncMode::Failure
```

<a id="sym-199125"></a>

## ULidarPointCloudBlueprintLibrary::ArePointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1704 · function

```
bool ULidarPointCloudBlueprintLibrary::ArePointsInSphere(UObject * WorldContextObject,FVector Center,float Radius,bool bVisibleOnly)
```

AST · строки 1704–1713

```
1706 Вызывает ITERATE_CLOUDS({ if (Component->HasPointsInSphere(Center, Radius, bVisibleOnly)) { return true; } })
1712 Возвращает false
```

<a id="sym-199126"></a>

## ULidarPointCloudBlueprintLibrary::ArePointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1715 · function

```
bool ULidarPointCloudBlueprintLibrary::ArePointsInBox(UObject * WorldContextObject,FVector Center,FVector Extent,bool bVisibleOnly)
```

AST · строки 1715–1724

```
1717 Вызывает ITERATE_CLOUDS({ if(Component->HasPointsInBox(Center, Extent, bVisibleOnly)) { return true; } })
1723 Возвращает false
```

<a id="sym-199127"></a>

## ULidarPointCloudBlueprintLibrary::ArePointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1726 · function

```
bool ULidarPointCloudBlueprintLibrary::ArePointsByRay(UObject * WorldContextObject,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 1726–1735

```
1728 Вызывает ITERATE_CLOUDS({ if(Component->HasPointsByRay(Origin, Direction, Radius, bVisibleOnly)) { return true; } })
1734 Возвращает false
```

<a id="sym-199128"></a>

## ULidarPointCloudBlueprintLibrary::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1737 · function

```
void ULidarPointCloudBlueprintLibrary::GetPointsInSphereAsCopies(UObject * WorldContextObject,TArray<FLidarPointCloudPoint> & SelectedPoints,FVector Center,float Radius,bool bVisibleOnly)
```

AST · строки 1737–1748

```
1739 Вызывает SelectedPoints.Reset()
1741 Объявляет — const FSphere Sphere(Center, Radius);
1743 Вызывает ITERATE_CLOUDS({ TArray<FLidarPointCloudPoint> _SelectedPoints; Component->GetPointsInSphereAsCopies(_SelectedPoints, Sphere, bVisibleOnly, true); SelectedPoints.Append(_SelectedPoints); })
```

<a id="sym-199129"></a>

## ULidarPointCloudBlueprintLibrary::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1750 · function

```
void ULidarPointCloudBlueprintLibrary::GetPointsInBoxAsCopies(UObject * WorldContextObject,TArray<FLidarPointCloudPoint> & SelectedPoints,FVector Center,FVector Extent,const bool & bVisibleOnly)
```

AST · строки 1750–1761

```
1752 Вызывает SelectedPoints.Reset()
1754 Объявляет — const FBox Box(Center - Extent, Center + Extent);
1756 Вызывает ITERATE_CLOUDS({ TArray<FLidarPointCloudPoint> _SelectedPoints; Component->GetPointsInBoxAsCopies(_SelectedPoints, Box, bVisibleOnly, true); SelectedPoints.Append(_SelectedPoints); })
```

<a id="sym-199130"></a>

## ULidarPointCloudBlueprintLibrary::LineTraceSingle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1763 · function

```
bool ULidarPointCloudBlueprintLibrary::LineTraceSingle(UObject * WorldContextObject,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly,FLidarPointCloudTraceHit & Hit)
```

AST · строки 1763–1777

```
1765 Объявляет — const FLidarPointCloudRay Ray((FVector3f)Origin, (FVector3f)Direction);
1767 Вызывает ITERATE_CLOUDS({ if (FLidarPointCloudPoint* Point = Component->LineTraceSingle(Ray, Radius, bVisibleOnly)) { Hit = FLidarPointCloudTraceHit(Actor, Component); Hit.Points.Add(*Point); return true; } })
1776 Возвращает false
```

<a id="sym-199131"></a>

## ULidarPointCloudBlueprintLibrary::LineTraceMulti

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1779 · function

```
bool ULidarPointCloudBlueprintLibrary::LineTraceMulti(UObject * WorldContextObject,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly,TArray<FLidarPointCloudTraceHit> & Hits)
```

AST · строки 1779–1794

```
1781 Вызывает Hits.Reset()
1782 Объявляет — const FLidarPointCloudRay Ray((FVector3f)Origin, (FVector3f)Direction);
1784 Вызывает ITERATE_CLOUDS({ FLidarPointCloudTraceHit Hit(Actor, Component); if (Component->LineTraceMulti(Ray, Radius, bVisibleOnly, true, Hit.Points)) { Hits.Add(Hit); return true; } })
1793 Возвращает Hits.Num() > 0
```

<a id="sym-199132"></a>

## ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1796 · function

```
void ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsInSphere(UObject * WorldContextObject,bool bNewVisibility,FVector Center,float Radius)
```

AST · строки 1796–1799

```
1798 Вызывает ITERATE_CLOUDS({ Component->SetVisibilityOfPointsInSphere(bNewVisibility, Center, Radius); })
```

<a id="sym-199133"></a>

## ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1801 · function

```
void ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsInBox(UObject * WorldContextObject,bool bNewVisibility,FVector Center,FVector Extent)
```

AST · строки 1801–1804

```
1803 Вызывает ITERATE_CLOUDS({ Component->SetVisibilityOfPointsInBox(bNewVisibility, Center, Extent); })
```

<a id="sym-199134"></a>

## ULidarPointCloudBlueprintLibrary::SetVisibilityOfFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1806 · function

```
void ULidarPointCloudBlueprintLibrary::SetVisibilityOfFirstPointByRay(UObject * WorldContextObject,bool bNewVisibility,FVector Origin,FVector Direction,float Radius)
```

AST · строки 1806–1829

```
1808 Объявляет — float MinDistance = FLT_MAX;
1809 Объявляет — ULidarPointCloudComponent* ClosestComponent = nullptr;
1811 Объявляет — const FLidarPointCloudRay Ray((FVector3f)Origin, (FVector3f)Direction);
1813 Вызывает ITERATE_CLOUDS({ if (FLidarPointCloudPoint* Point = Component->LineTraceSingle(Ray, Radius, false)) { const float DistanceSq = ((FVector)Point->Location - Origin).SizeSquared(); if (DistanceSq < MinDistance) { MinDistance = DistanceSq; ClosestComponent = Component; } } })
1825 Если (ClosestComponent)
1827   Вызывает ClosestComponent->SetVisibilityOfFirstPointByRay(bNewVisibility, Ray, Radius)
```

<a id="sym-199135"></a>

## ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1831 · function

```
void ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsByRay(UObject * WorldContextObject,bool bNewVisibility,FVector Origin,FVector Direction,float Radius)
```

AST · строки 1831–1834

```
1833 Вызывает ITERATE_CLOUDS({ Component->SetVisibilityOfPointsByRay(bNewVisibility, Origin, Direction, Radius); })
```

<a id="sym-199136"></a>

## ULidarPointCloudBlueprintLibrary::ApplyColorToPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1836 · function

```
void ULidarPointCloudBlueprintLibrary::ApplyColorToPointsInSphere(UObject * WorldContextObject,FColor NewColor,FVector Center,float Radius,bool bVisibleOnly)
```

AST · строки 1836–1839

```
1838 Вызывает ITERATE_CLOUDS({ Component->ApplyColorToPointsInSphere(NewColor, Center, Radius, bVisibleOnly); })
```

<a id="sym-199137"></a>

## ULidarPointCloudBlueprintLibrary::ApplyColorToPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1841 · function

```
void ULidarPointCloudBlueprintLibrary::ApplyColorToPointsInBox(UObject * WorldContextObject,FColor NewColor,FVector Center,FVector Extent,bool bVisibleOnly)
```

AST · строки 1841–1844

```
1843 Вызывает ITERATE_CLOUDS({ Component->ApplyColorToPointsInBox(NewColor, Center, Extent, bVisibleOnly); })
```

<a id="sym-199138"></a>

## ULidarPointCloudBlueprintLibrary::ApplyColorToFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1846 · function

```
void ULidarPointCloudBlueprintLibrary::ApplyColorToFirstPointByRay(UObject * WorldContextObject,FColor NewColor,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 1846–1869

```
1848 Объявляет — float MinDistance = FLT_MAX;
1849 Объявляет — ULidarPointCloudComponent* ClosestComponent = nullptr;
1851 Объявляет — const FLidarPointCloudRay Ray((FVector3f)Origin, (FVector3f)Direction);
1853 Вызывает ITERATE_CLOUDS({ if (FLidarPointCloudPoint* Point = Component->LineTraceSingle(Ray, Radius, bVisibleOnly)) { const float DistanceSq = ((FVector)Point->Location - Origin).SizeSquared(); if (DistanceSq < MinDistance) { MinDistance = DistanceSq; ClosestComponent = Component; } } })
1865 Если (ClosestComponent)
1867   Вызывает ClosestComponent->ApplyColorToFirstPointByRay(NewColor, Ray, Radius, bVisibleOnly)
```

<a id="sym-199139"></a>

## ULidarPointCloudBlueprintLibrary::ApplyColorToPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1871 · function

```
void ULidarPointCloudBlueprintLibrary::ApplyColorToPointsByRay(UObject * WorldContextObject,FColor NewColor,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 1871–1874

```
1873 Вызывает ITERATE_CLOUDS({ Component->ApplyColorToPointsByRay(NewColor, Origin, Direction, Radius, bVisibleOnly); })
```

<a id="sym-199140"></a>

## ULidarPointCloudBlueprintLibrary::RemovePointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1876 · function

```
void ULidarPointCloudBlueprintLibrary::RemovePointsInSphere(UObject * WorldContextObject,FVector Center,float Radius,bool bVisibleOnly)
```

AST · строки 1876–1879

```
1878 Вызывает ITERATE_CLOUDS({ Component->RemovePointsInSphere(Center, Radius, bVisibleOnly); })
```

<a id="sym-199141"></a>

## ULidarPointCloudBlueprintLibrary::RemovePointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1881 · function

```
void ULidarPointCloudBlueprintLibrary::RemovePointsInBox(UObject * WorldContextObject,FVector Center,FVector Extent,bool bVisibleOnly)
```

AST · строки 1881–1884

```
1883 Вызывает ITERATE_CLOUDS({ Component->RemovePointsInBox(Center, Extent, bVisibleOnly); })
```

<a id="sym-199142"></a>

## ULidarPointCloudBlueprintLibrary::RemoveFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1886 · function

```
void ULidarPointCloudBlueprintLibrary::RemoveFirstPointByRay(UObject * WorldContextObject,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 1886–1909

```
1888 Объявляет — float MinDistance = FLT_MAX;
1889 Объявляет — ULidarPointCloudComponent* ClosestComponent = nullptr;
1891 Объявляет — const FLidarPointCloudRay Ray((FVector3f)Origin, (FVector3f)Direction);
1893 Вызывает ITERATE_CLOUDS({ if (FLidarPointCloudPoint* Point = Component->LineTraceSingle(Ray, Radius, bVisibleOnly)) { const float DistanceSq = ((FVector)Point->Location - Origin).SizeSquared(); if (DistanceSq < MinDistance) { MinDistance = DistanceSq; ClosestComponent = Component; } } })
1905 Если (ClosestComponent)
1907   Вызывает ClosestComponent->RemoveFirstPointByRay(Ray, Radius, bVisibleOnly)
```

<a id="sym-199143"></a>

## ULidarPointCloudBlueprintLibrary::RemovePointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1911 · function

```
void ULidarPointCloudBlueprintLibrary::RemovePointsByRay(UObject * WorldContextObject,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 1911–1914

```
1913 Вызывает ITERATE_CLOUDS({ Component->RemovePointsByRay(Origin, Direction, Radius, bVisibleOnly); })
```

<a id="sym-199144"></a>

## ALidarClippingVolume::ALidarClippingVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloud.cpp, строка 1920 · function

```
ALidarClippingVolume::ALidarClippingVolume()
```

AST · строки 1920–1934

```
1921 Инициализирует — : bEnabled(true) , Mode(ELidarClippingVolumeMode::ClipOutside) , Priority(0)
1925 Записывает в bColored значение true
1926 Записывает в BrushColor.R значение 0
1927 Записывает в BrushColor.G значение 128
1928 Записывает в BrushColor.B значение 128
1929 Записывает в BrushColor.A значение 255
1931 Вызывает GetBrushComponent()->SetMobility(EComponentMobility::Movable)
1933 Вызывает SetActorScale3D(FVector(50))
```

<a id="sym-199145"></a>

## ALidarPointCloudActor::ALidarPointCloudActor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudActor.cpp, строка 9 · function

```
ALidarPointCloudActor::ALidarPointCloudActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в RootComponent значение PointCloudComponent = CreateDefaultSubobject<ULidarPointCloudComponent>(TEXT("PointCloudComponent"))
```

<a id="sym-199146"></a>

## ALidarPointCloudActor::GetReferencedContentObjects

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudActor.cpp, строка 16 · function

```
bool ALidarPointCloudActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 16–25

```
18 Вызывает Super::GetReferencedContentObjects(Objects)
20 Если (PointCloudComponent && PointCloudComponent->GetPointCloud())
22   Вызывает Objects.Add(PointCloudComponent->GetPointCloud())
24 Возвращает true
```

<a id="sym-199147"></a>

## ALidarPointCloudActor::GetPointCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudActor.cpp, строка 28 · function

```
ULidarPointCloud * ALidarPointCloudActor::GetPointCloud() const
```

AST · строки 28–31

```
30 Возвращает PointCloudComponent ? PointCloudComponent->GetPointCloud() : nullptr
```

<a id="sym-199148"></a>

## ALidarPointCloudActor::SetPointCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudActor.cpp, строка 33 · function

```
void ALidarPointCloudActor::SetPointCloud(ULidarPointCloud * PointCloud)
```

AST · строки 33–39

```
35 Если (PointCloudComponent)
37   Вызывает PointCloudComponent->SetPointCloud(PointCloud)
```

<a id="sym-199149"></a>

## ULidarPointCloudComponent::ULidarPointCloudComponent

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 20 · function

```
ULidarPointCloudComponent::ULidarPointCloudComponent()
```

AST · строки 20–56

```
21 Инициализирует — : CustomMaterial(nullptr) , PointSize(1.0f) , ScalingMethod(ELidarPointCloudScalingMethod::PerNodeAdaptive) , GapFillingStrength(0) , ColorSource(ELidarPointCloudColorationMode::Data) , PointShape(ELidarPointCloudSpriteShape::Square) , PointOrientation(ELidarPointCloudSpriteOrientation::PreferFacingCamera) , ElevationColorBottom(FLinearColor::Red) , ElevationColorTop(FLinearColor::Green) , PointSizeBias(0.035f) , Saturation(FVector::OneVector) , Contrast(FVector::OneVector) , Gamma(FVector::OneVector) , Gain(FVector::OneVector) , Offset(FVector::ZeroVector) , ColorTint(FLinearColor::White) , IntensityInfluence(0.0f) , bUseFrustumCulling(true) , MinDepth(0) , MaxDepth(-1) , bDrawNodeBounds(false) , Material(nullptr) , OwningViewportClient(nullptr)
45 Записывает в PrimaryComponentTick.bCanEverTick значение false
46 Записывает в Mobility значение EComponentMobility::Movable
48 Записывает в CastShadow значение false
49 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
51 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> M_PointCloud(TEXT("/LidarPointCloud/Materials/M_LidarPointCloud"));
52 Записывает в BaseMaterial значение M_PointCloud.Object
54 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> M_PointCloud_Masked(TEXT("/LidarPointCloud/Materials/M_LidarPointCloud_Masked"));
55 Записывает в BaseMaterialMasked значение M_PointCloud_Masked.Object
```

<a id="sym-199150"></a>

## ULidarPointCloudComponent::CalcBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 58 · function

```
FBoxSphereBounds ULidarPointCloudComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 58–61

```
60 Возвращает PointCloud ? PointCloud->GetBounds().TransformBy(LocalToWorld) : USceneComponent::CalcBounds(LocalToWorld)
```

<a id="sym-199151"></a>

## ULidarPointCloudComponent::UpdateMaterial

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 63 · function

```
void ULidarPointCloudComponent::UpdateMaterial()
```

AST · строки 63–77

```
66 Если (CustomMaterial && (Cast<UMaterialInstanceDynamic>(CustomMaterial) || Cast<UMaterialInstanceConstant>(CustomMaterial)))
68   Записывает в Material значение CustomMaterial
71 Иначе
73   Записывает в Material значение UMaterialInstanceDynamic::Create(CustomMaterial ? CustomMaterial : PointShape != ELidarPointCloudSpriteShape::Square ? BaseMaterialMasked : BaseMaterial, nullptr)
76 Вызывает ApplyRenderingParameters()
```

<a id="sym-199152"></a>

## ULidarPointCloudComponent::AttachPointCloudListener

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 79 · function

```
void ULidarPointCloudComponent::AttachPointCloudListener()
```

AST · строки 79–87

```
81 Если (PointCloud)
83   Вызывает PointCloud->OnPointCloudRebuilt().AddUObject(this, &ULidarPointCloudComponent::OnPointCloudRebuilt)
84   Вызывает PointCloud->OnPointCloudCollisionUpdated().AddUObject(this, &ULidarPointCloudComponent::OnPointCloudCollisionUpdated)
85   Вызывает PointCloud->OnPointCloudNormalsUpdated().AddUObject(this, &ULidarPointCloudComponent::OnPointCloudNormalsUpdated)
```

<a id="sym-199153"></a>

## ULidarPointCloudComponent::RemovePointCloudListener

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 89 · function

```
void ULidarPointCloudComponent::RemovePointCloudListener()
```

AST · строки 89–97

```
91 Если (PointCloud)
93   Вызывает PointCloud->OnPointCloudRebuilt().RemoveAll(this)
94   Вызывает PointCloud->OnPointCloudCollisionUpdated().RemoveAll(this)
95   Вызывает PointCloud->OnPointCloudNormalsUpdated().RemoveAll(this)
```

<a id="sym-199154"></a>

## ULidarPointCloudComponent::OnPointCloudRebuilt

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 99 · function

```
void ULidarPointCloudComponent::OnPointCloudRebuilt()
```

AST · строки 99–115

```
101 Вызывает MarkRenderStateDirty()
102 Вызывает UpdateBounds()
103 Вызывает UpdateMaterial()
105 Если (PointCloud)
107   Если (ClassificationColors.Num() == 0)
109     Перебор — for (uint8& Classification : PointCloud->GetClassificationsImported())
111       Вызывает ClassificationColors.Emplace(Classification, FLinearColor::White)
```

<a id="sym-199155"></a>

## ULidarPointCloudComponent::OnPointCloudCollisionUpdated

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 117 · function

```
void ULidarPointCloudComponent::OnPointCloudCollisionUpdated()
```

AST · строки 117–125

```
119 Если (bPhysicsStateCreated)
121   Вызывает RecreatePhysicsState()
124 Вызывает MarkRenderStateDirty()
```

<a id="sym-199156"></a>

## ULidarPointCloudComponent::OnPointCloudNormalsUpdated

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 127 · function

```
void ULidarPointCloudComponent::OnPointCloudNormalsUpdated()
```

AST · строки 127–131

```
129 Записывает в PointOrientation значение ELidarPointCloudSpriteOrientation::PreferFacingNormal
130 Вызывает MarkRenderStateDirty()
```

<a id="sym-199157"></a>

## ULidarPointCloudComponent::PostPointCloudSet

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 133 · function

```
void ULidarPointCloudComponent::PostPointCloudSet()
```

AST · строки 133–144

```
135 Вызывает AttachPointCloudListener()
137 Если (PointCloud)
139   Перебор — for (uint8& Classification : PointCloud->GetClassificationsImported())
141     Вызывает ClassificationColors.Emplace(Classification, FLinearColor::White)
```

<a id="sym-199158"></a>

## ULidarPointCloudComponent::SelectByConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 147 · function

```
void ULidarPointCloudComponent::SelectByConvexVolume(FConvexVolume ConvexVolume,bool bAdditive,bool bVisibleOnly)
```

AST · строки 147–164

```
149 Если (!PointCloud)
151   Завершает вызов без значения
154 Объявляет — const FMatrix InvTransform = GetComponentTransform().Inverse().ToMatrixNoScale().ConcatTranslation(-PointCloud->LocationOffset);
156 Перебор — for(FPlane& Plane : ConvexVolume.Planes)
158   Записывает в Plane значение Plane.TransformBy(InvTransform)
161 Вызывает ConvexVolume.Init()
163 Вызывает PointCloud->SelectByConvexVolume(ConvexVolume, bAdditive, false, bVisibleOnly)
```

<a id="sym-199159"></a>

## ULidarPointCloudComponent::SelectBySphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 166 · function

```
void ULidarPointCloudComponent::SelectBySphere(FSphere Sphere,bool bAdditive,bool bVisibleOnly)
```

AST · строки 166–176

```
168 Если (!PointCloud)
170   Завершает вызов без значения
173 Объявляет — const FMatrix InvTransform = GetComponentTransform().Inverse().ToMatrixNoScale().ConcatTranslation(-PointCloud->LocationOffset);
175 Вызывает PointCloud->SelectBySphere(Sphere.TransformBy(InvTransform), bAdditive, false, bVisibleOnly)
```

<a id="sym-199160"></a>

## ULidarPointCloudComponent::HideSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 178 · function

```
void ULidarPointCloudComponent::HideSelected()
```

AST · строки 178–184

```
180 Если (PointCloud)
182   Вызывает PointCloud->HideSelected()
```

<a id="sym-199161"></a>

## ULidarPointCloudComponent::DeleteSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 186 · function

```
void ULidarPointCloudComponent::DeleteSelected()
```

AST · строки 186–192

```
188 Если (PointCloud)
190   Вызывает PointCloud->DeleteSelected()
```

<a id="sym-199162"></a>

## ULidarPointCloudComponent::InvertSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 194 · function

```
void ULidarPointCloudComponent::InvertSelection()
```

AST · строки 194–200

```
196 Если (PointCloud)
198   Вызывает PointCloud->InvertSelection()
```

<a id="sym-199163"></a>

## ULidarPointCloudComponent::NumSelectedPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 202 · function

```
int64 ULidarPointCloudComponent::NumSelectedPoints()
```

AST · строки 202–205

```
204 Возвращает PointCloud ? PointCloud->NumSelectedPoints() : 0
```

<a id="sym-199164"></a>

## ULidarPointCloudComponent::ClearSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 207 · function

```
void ULidarPointCloudComponent::ClearSelection()
```

AST · строки 207–213

```
209 Если (PointCloud)
211   Вызывает PointCloud->ClearSelection()
```

<a id="sym-199165"></a>

## ULidarPointCloudComponent::SetPointCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 216 · function

```
void ULidarPointCloudComponent::SetPointCloud(ULidarPointCloud * InPointCloud)
```

AST · строки 216–225

```
218 Если (PointCloud != InPointCloud)
220   Вызывает RemovePointCloudListener()
221   Записывает в PointCloud значение InPointCloud
222   Вызывает PostPointCloudSet()
223   Вызывает OnPointCloudRebuilt()
```

<a id="sym-199166"></a>

## ULidarPointCloudComponent::SetPointShape

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 227 · function

```
void ULidarPointCloudComponent::SetPointShape(ELidarPointCloudSpriteShape NewPointShape)
```

AST · строки 227–231

```
229 Записывает в PointShape значение NewPointShape
230 Вызывает UpdateMaterial()
```

<a id="sym-199167"></a>

## ULidarPointCloudComponent::ApplyRenderingParameters

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 233 · function

```
void ULidarPointCloudComponent::ApplyRenderingParameters()
```

AST · строки 233–240

```
235 Если (UMaterialInstanceDynamic* DynMaterial = Cast<UMaterialInstanceDynamic>(Material))
237   Вызывает DynMaterial->SetVectorParameterValue("PC__Gain", FVector(Gain.X, Gain.Y, Gain.Z) * Gain.W)
238   Вызывает DynMaterial->SetScalarParameterValue("PC__GapFillerFactor", GapFillingStrength)
```

<a id="sym-199168"></a>

## ULidarPointCloudComponent::AddReferencedObjects

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 242 · function

```
void ULidarPointCloudComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 242–246

```
244 Объявляет — ULidarPointCloudComponent* This = CastChecked<ULidarPointCloudComponent>(InThis);
245 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-199169"></a>

## ULidarPointCloudComponent::PostLoad

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 248 · function

```
void ULidarPointCloudComponent::PostLoad()
```

AST · строки 248–253

```
250 Вызывает Super::PostLoad()
251 Вызывает AttachPointCloudListener()
252 Вызывает UpdateMaterial()
```

<a id="sym-199170"></a>

## ULidarPointCloudComponent::SetMaterial

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 255 · function

```
void ULidarPointCloudComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * InMaterial)
```

AST · строки 255–268

```
258 Если (InMaterial && !InMaterial->CheckMaterialUsage(MATUSAGE_LidarPointCloud))
260   Ветка препроцессора — #if WITH_EDITOR
261     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LidarPointCloud", "Error_Material_PointCloud", "Can't use the specified material because it has not been compiled with bUsedWithLidarPointCloud."))
263   Завершает вызов без значения
266 Записывает в CustomMaterial значение InMaterial
267 Вызывает OnPointCloudRebuilt()
```

<a id="sym-199171"></a>

## ULidarPointCloudComponent::GetBodySetup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 270 · function

```
UBodySetup * ULidarPointCloudComponent::GetBodySetup()
```

AST · строки 270–273

```
272 Возвращает PointCloud ? PointCloud->GetBodySetup() : nullptr
```

<a id="sym-199172"></a>

## ULidarPointCloudComponent::PreEditChange

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 276 · function

```
void ULidarPointCloudComponent::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 276–287

```
278 Вызывает Super::PreEditChange(PropertyThatWillChange)
280 Если (PropertyThatWillChange)
282   Если (PropertyThatWillChange->GetName().Equals("PointCloud"))
284     Вызывает RemovePointCloudListener()
```

<a id="sym-199173"></a>

## ULidarPointCloudComponent::PostEditChangeProperty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 289 · function

```
void ULidarPointCloudComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 289–320

```
291 Если (PropertyChangedEvent.MemberProperty)
293   Если (IS_PROPERTY(PointCloud))
295     Вызывает PostPointCloudSet()
298   Если (IS_PROPERTY(CustomMaterial))
300     Вызывает SetMaterial(0, CustomMaterial)
303   Если (IS_PROPERTY(Gain))
305     Вызывает ApplyRenderingParameters()
308   Если (IS_PROPERTY(GapFillingStrength))
310     Вызывает ApplyRenderingParameters()
313   Если (IS_PROPERTY(PointShape))
315     Вызывает SetPointShape(PointShape)
319 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-199174"></a>

## FLidarPointCloudComponentRenderParams::UpdateFromComponent

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudComponent.cpp, строка 323 · function

```
void FLidarPointCloudComponentRenderParams::UpdateFromComponent(ULidarPointCloudComponent * Component)
```

AST · строки 323–371

```
325 Записывает в MinDepth значение Component->MinDepth
326 Записывает в MaxDepth значение Component->MaxDepth
328 Записывает в BoundsScale значение Component->BoundsScale
329 Записывает в BoundsSize значение (FVector3f)Component->GetPointCloud()->GetBounds().GetSize()
332 Записывает в BoundsSize.X значение FMath::Max(BoundsSize.X, 0.001f)
333 Записывает в BoundsSize.Y значение FMath::Max(BoundsSize.Y, 0.001f)
334 Записывает в BoundsSize.Z значение FMath::Max(BoundsSize.Z, 0.001f)
336 Записывает в LocationOffset значение (FVector3f)Component->GetPointCloud()->LocationOffset
337 Записывает в ComponentScale значение Component->GetComponentScale().GetAbsMax()
339 Записывает в PointSize значение Component->PointSize
340 Записывает в PointSizeBias значение Component->PointSizeBias
341 Записывает в GapFillingStrength значение Component->GapFillingStrength
343 Записывает в bOwnedByEditor значение Component->IsOwnedByEditor()
344 Записывает в bDrawNodeBounds значение Component->bDrawNodeBounds
345 Записывает в bShouldRenderFacingNormals значение Component->ShouldRenderFacingNormals()
346 Записывает в bUseFrustumCulling значение Component->bUseFrustumCulling
348 Записывает в ScalingMethod значение Component->ScalingMethod
351 Если (ScalingMethod == ELidarPointCloudScalingMethod::PerPoint && GetDefault<ULidarPointCloudSettings>()->bEnableLidarRayTracing)
353   Записывает в ScalingMethod значение ELidarPointCloudScalingMethod::PerNodeAdaptive
356 Записывает в ColorSource значение Component->ColorSource
357 Записывает в PointShape значение Component->GetPointShape()
359 Записывает в Offset значение (FVector4f)Component->Offset
360 Записывает в Contrast значение (FVector4f)Component->Contrast
361 Записывает в Saturation значение (FVector4f)Component->Saturation
362 Записывает в Gamma значение (FVector4f)Component->Gamma
363 Записывает в ColorTint значение FVector3f(Component->ColorTint)
364 Записывает в IntensityInfluence значение Component->IntensityInfluence
366 Записывает в ClassificationColors значение Component->ClassificationColors
367 Записывает в ElevationColorBottom значение Component->ElevationColorBottom
368 Записывает в ElevationColorTop значение Component->ElevationColorTop
370 Записывает в Material значение Component->GetMaterial(0)
```

<a id="sym-199175"></a>

## FLidarPointCloudViewData::FLidarPointCloudViewData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 74 · function

```
FLidarPointCloudViewData::FLidarPointCloudViewData(bool bCompute)
```

AST · строки 74–87

```
75 Инициализирует — : bValid(false) , ViewOrigin(FVector::ZeroVector) , ViewDirection(FVector::ForwardVector) , ScreenSizeFactor(0) , bSkipMinScreenSize(false) , bPIE(false) , bHasFocus(false)
83 Если (bCompute)
85   Вызывает Compute()
```

<a id="sym-199176"></a>

## FLidarPointCloudViewData::Compute

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 89 · function

```
void FLidarPointCloudViewData::Compute()
```

AST · строки 89–148

```
91 Объявляет — bool bForceSkipLocalPlayer = false;
93 Ветка препроцессора — #if WITH_EDITOR
94   Записывает в bForceSkipLocalPlayer значение GIsEditor && GEditor && GEditor->bIsSimulatingInEditor
98 Если (GEngine && !bForceSkipLocalPlayer)
100   Объявляет — ULocalPlayer* const LP = GEngine->FindFirstLocalPlayerFromControllerId(0);
101   Если (LP && LP->ViewportClient)
103     Объявляет — FSceneViewProjectionData ProjectionData;
104     Если (LP->GetProjectionData(LP->ViewportClient->Viewport, ProjectionData, GEngine->IsStereoscopic3D() ? EStereoscopicEye::eSSE_LEFT_EYE : EStereoscopicEye::eSSE_MONOSCOPIC))
107       Записывает в ViewOrigin значение ProjectionData.ViewOrigin
108       Объявляет — FMatrix ViewRotationMatrix = ProjectionData.ViewRotationMatrix;
109       Если (!ViewRotationMatrix.GetOrigin().IsNearlyZero(0.0f))
111         Обновляет ViewOrigin операцией += с ViewRotationMatrix.InverseTransformPosition(FVector::ZeroVector)
112         Записывает в ViewRotationMatrix значение ViewRotationMatrix.RemoveTranslation()
115       Объявляет — FMatrix ViewMatrix = FTranslationMatrix(-ViewOrigin) * ViewRotationMatrix;
116       Записывает в ViewDirection значение ViewMatrix.GetColumn(2)
117       Объявляет — FMatrix ProjectionMatrix = AdjustProjectionMatrixForRHI(ProjectionData.ProjectionMatrix);
119       Записывает в ScreenSizeFactor значение FMath::Square(FMath::Max(0.5f * ProjectionMatrix.M[0][0], 0.5f * ProjectionMatrix.M[1][1]))
122       Записывает в bSkipMinScreenSize значение (ProjectionMatrix.M[3][3] >= 1.0f) && !LP->GetWorld()->IsGameWorld()
123       Вызывает GetViewFrustumBounds(ViewFrustum, ViewMatrix * ProjectionMatrix, false)
125       Записывает в bHasFocus значение LP->ViewportClient->Viewport->HasFocus()
127       Записывает в bValid значение true
132 Ветка препроцессора — #if WITH_EDITOR
133   Записывает в bPIE значение false
134   Если (GIsEditor && GEditor && GEditor->GetActiveViewport())
136     Записывает в bPIE значение GEditor->GetActiveViewport() == GEditor->GetPIEViewport()
139     Если (!bValid && !bPIE)
141       Вызывает ComputeFromEditorViewportClient(GEditor->GetActiveViewport()->GetClient())
145     Обновляет bPIE операцией |= с GEditor->bIsSimulatingInEditor
```

<a id="sym-199177"></a>

## FLidarPointCloudViewData::ComputeFromEditorViewportClient

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 150 · function

```
bool FLidarPointCloudViewData::ComputeFromEditorViewportClient(FViewportClient * ViewportClient)
```

AST · строки 150–177

```
152 Ветка препроцессора — #if WITH_EDITOR
153   Если (FEditorViewportClient* Client = (FEditorViewportClient*)ViewportClient)
155     Если (Client->Viewport && Client->Viewport->GetSizeXY() != FIntPoint::ZeroValue)
157       Объявляет — FSceneViewFamily::ConstructionValues CVS(nullptr, nullptr, FEngineShowFlags(EShowFlagInitMode::ESFIM_Game));
158       Вызывает CVS.SetTime(FGameTime())
159       Объявляет — FSceneViewFamilyContext ViewFamily(CVS);
160       Объявляет — FSceneView* View = Client->CalcSceneView(&ViewFamily);
162       Объявляет — const FMatrix& ProjectionMatrix = View->ViewMatrices.GetViewToClip();
163       Записывает в ScreenSizeFactor значение FMath::Square(FMath::Max(0.5f * ProjectionMatrix.M[0][0], 0.5f * ProjectionMatrix.M[1][1]))
164       Записывает в ViewOrigin значение View->ViewMatrices.GetViewOrigin()
165       Записывает в ViewDirection значение View->GetViewDirection()
166       Записывает в ViewFrustum значение View->ViewFrustum
167       Записывает в bSkipMinScreenSize значение !View->bIsGameView && !View->IsPerspectiveProjection()
168       Записывает в bHasFocus значение Client->Viewport->HasFocus()
170       Записывает в bValid значение true
172       Возвращает true
176 Возвращает false
```

<a id="sym-199178"></a>

## FLidarPointCloudTraversalOctree::GetVisibleNodes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 179 · function

```
int32 FLidarPointCloudTraversalOctree::GetVisibleNodes(TArray<FLidarPointCloudTraversalOctreeNodeSizeData> & NodeSizeData,const FLidarPointCloudViewData * ViewData,const int32 & ProxyIndex,const FLidarPointCloudNodeSelectionParams & SelectionParams)
```

AST · строки 179–268

```
181 Объявляет — const int32 CurrentNodeCount = NodeSizeData.Num();
184 Если (ViewData->ViewFrustum.IntersectBox(GetCenter(), GetExtent()))
186   Объявляет — const float BoundsScaleSq = SelectionParams.BoundsScale * SelectionParams.BoundsScale;
187   Объявляет — const float BaseLODImportance = FMath::Max(0.0f, CVarBaseLODImportance.GetValueOnAnyThread());
189   Объявляет — TQueue<FLidarPointCloudTraversalOctreeNode*> Nodes;
190   Объявляет — FLidarPointCloudTraversalOctreeNode* CurrentNode = nullptr;
191   Вызывает Nodes.Enqueue(&Root)
192   Цикл с условием — while (Nodes.Dequeue(CurrentNode))
195     Записывает в CurrentNode->bSelected значение false
198     Вызывает CurrentNode->DataNode->UpdateNumVisiblePoints()
200     Объявляет — const FVector3f NodeExtent = Extents[CurrentNode->Depth] * SelectionParams.BoundsScale;
202     Объявляет — bool bFullyContained = true;
204     Если (SelectionParams.bUseFrustumCulling && (CurrentNode->Depth == 0 || !CurrentNode->bFullyContained) && !ViewData->ViewFrustum.IntersectBox((FVector)CurrentNode->Center, (FVector)NodeExtent, bFullyContained))
206       Переходит к следующей итерации — continue;
210     Если (CurrentNode->DataNode->GetNumVisiblePoints() > 0 && CurrentNode->Depth >= SelectionParams.MinDepth)
212       Объявляет — float ScreenSizeSq = 0;
214       Объявляет — FVector3f VectorToNode = CurrentNode->Center - (FVector3f)ViewData->ViewOrigin;
215       Объявляет — const float DistSq = VectorToNode.SizeSquared();
216       Объявляет — const float AdjustedRadiusSq = RadiiSq[CurrentNode->Depth] * BoundsScaleSq;
219       Если (CurrentNode->Depth == SelectionParams.MinDepth)
222         Записывает в ScreenSizeSq значение BaseLODImportance + ViewData->ScreenSizeFactor * AdjustedRadiusSq / FMath::Max(1.0f, DistSq)
224       Иначе
227         Если (DistSq <= AdjustedRadiusSq)
230           Записывает в ScreenSizeSq значение 1000 - CurrentNode->Depth
232         Иначе
234           Записывает в ScreenSizeSq значение ViewData->ScreenSizeFactor * AdjustedRadiusSq / FMath::Max(1.0f, DistSq)
237           Если (!ViewData->bSkipMinScreenSize && ScreenSizeSq < SelectionParams.MinScreenSize)
239             Переходит к следующей итерации — continue;
243           Если (SelectionParams.ScreenCenterImportance > 0)
245             Вызывает VectorToNode.Normalize()
246             Объявляет — float Dot = FVector3f::DotProduct((FVector3f)ViewData->ViewDirection, VectorToNode);
248             Записывает в ScreenSizeSq значение FMath::Lerp(ScreenSizeSq, ScreenSizeSq * Dot, SelectionParams.ScreenCenterImportance)
253       Вызывает NodeSizeData.Emplace(CurrentNode, ScreenSizeSq, ProxyIndex)
256     Если (SelectionParams.MaxDepth < 0 || CurrentNode->Depth < SelectionParams.MaxDepth)
258       Перебор — for (FLidarPointCloudTraversalOctreeNode& Child : CurrentNode->Children)
260         Записывает в Child.bFullyContained значение bFullyContained
261         Вызывает Nodes.Enqueue(&Child)
267 Возвращает NodeSizeData.Num() - CurrentNodeCount
```

<a id="sym-199179"></a>

## GetPointBudget

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 271 · function

```
uint32 GetPointBudget(int64 NumPointsInFrustum)
```

AST · строки 271–370

```
273 Объявляет — constexpr int32 NumFramesToAcumulate = 30;
274 Объявляет — constexpr int32 DeltaBudgetDeadzone = 10000;
276 Объявляет — static int64 CurrentPointBudget = 0;
277 Объявляет — static int64 LastDynamicPointBudget = 0;
278 Объявляет — static bool bLastFrameIncremental = false;
279 Объявляет — static FLidarPointCloudViewData LastViewData;
280 Объявляет — static TArray<float> AcumulatedFrameTime;
281 Объявляет — static double CurrentRealTime = 0;
282 Объявляет — static double LastRealTime = 0;
283 Объявляет — static double RealDeltaTime = 0;
285 Записывает в CurrentRealTime значение FPlatformTime::Seconds()
286 Записывает в RealDeltaTime значение CurrentRealTime - LastRealTime
287 Записывает в LastRealTime значение CurrentRealTime
289 Если (AcumulatedFrameTime.Num() == 0)
291   Вызывает AcumulatedFrameTime.Reserve(NumFramesToAcumulate + 1)
294 Объявляет — const FLidarPointCloudViewData ViewData(true);
296 Если (!LastViewData.bValid)
298   Записывает в LastViewData значение ViewData
301 Объявляет — bool bUseIncrementalBudget = CVarLidarIncrementalBudget.GetValueOnAnyThread();
302 Объявляет — const int32 ManualPointBudget = CVarLidarPointBudget.GetValueOnAnyThread();
304 Если (bUseIncrementalBudget && ViewData.ViewOrigin.Equals(LastViewData.ViewOrigin) && ViewData.ViewDirection.Equals(LastViewData.ViewDirection))
306   Обновляет CurrentPointBudget операцией += с 500000
307   Записывает в bLastFrameIncremental значение true
309 Иначе
312   Если (ManualPointBudget > 0)
314     Записывает в CurrentPointBudget значение ManualPointBudget
316   Иначе
318     Записывает в CurrentPointBudget значение LastDynamicPointBudget
321     Если (!bLastFrameIncremental)
323       Если (AcumulatedFrameTime.Add(RealDeltaTime) == NumFramesToAcumulate)
325         Вызывает AcumulatedFrameTime.RemoveAt(0)
328       Объявляет — const float MaxTickRate = GEngine->GetMaxTickRate(0.001f, false);
329       Объявляет — const float RequestedTargetFPS = CVarTargetFPS.GetValueOnAnyThread();
330       Объявляет — const float TargetFPS = GEngine->bUseFixedFrameRate ? GEngine->FixedFrameRate : (MaxTickRate > 0 ? FMath::Min(RequestedTargetFPS, MaxTickRate) : RequestedTargetFPS);
333       Объявляет — const float AdjustedTargetFPS = FMath::Max(TargetFPS - 0.5f, 1.0f);
335       Объявляет — TArray<float> CurrentFrameTimes = AcumulatedFrameTime;
336       Вызывает CurrentFrameTimes.Sort()
337       Объявляет — const float AvgFrameTime = CurrentFrameTimes[CurrentFrameTimes.Num() / 2];
339       Объявляет — const int32 DeltaBudget = (1 / AdjustedTargetFPS - AvgFrameTime) * 10000000 * (GEngine->bUseFixedFrameRate ? 4 : 1);
339       Операция — ;
342       Если (GEngine->bUseFixedFrameRate || FMath::Abs(DeltaBudget) > DeltaBudgetDeadzone)
345         Если (DeltaBudget < 0 || NumPointsInFrustum >= CurrentPointBudget)
347           Обновляет CurrentPointBudget операцией += с DeltaBudget
353   Записывает в bLastFrameIncremental значение false
357 Если (ManualPointBudget == 0)
359   Записывает в CurrentPointBudget значение FMath::Clamp(CurrentPointBudget, 350000LL, 100000000LL)
362 Если (!bUseIncrementalBudget)
364   Записывает в LastDynamicPointBudget значение CurrentPointBudget
367 Записывает в LastViewData значение ViewData
369 Возвращает CurrentPointBudget
```

<a id="sym-199180"></a>

## FLidarPointCloudLODManager::FLidarPointCloudLODManager

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 372 · function

```
FLidarPointCloudLODManager::FLidarPointCloudLODManager()
```

AST · строки 372–375

```
373 Инициализирует — : NumPointsInFrustum(0)
374 Пустое тело функции.
```

<a id="sym-199181"></a>

## FLidarPointCloudLODManager::Tick

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 377 · function

```
void FLidarPointCloudLODManager::Tick(float DeltaTime)
```

AST · строки 377–400

```
380 Если (bProcessing)
382   Завершает вызов без значения
385 Записывает в bProcessing значение true
387 Обновляет Time операцией += с DeltaTime
389 Записывает в LastPointBudget значение GetPointBudget(NumPointsInFrustum.GetValue())
391 Вызывает SET_DWORD_STAT(STAT_PointBudget, LastPointBudget)
393 Вызывает PrepareProxies()
395 Вызывает Async(EAsyncExecution::ThreadPool, [this, CurrentRegisteredProxies = RegisteredProxies, PointBudget = LastPointBudget, ClippingVolumes = GetClippingVolumes()] { NumPointsInFrustum.Set(ProcessLOD(CurrentRegisteredProxies, Time, PointBudget, ClippingVolumes)); bProcessing = false; })
```

<a id="sym-199182"></a>

## FLidarPointCloudLODManager::Tick::__anon1c1b32840102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 396 · function

```
FLidarPointCloudLODManager::Tick::__anon1c1b32840102
```

Лямбда AST · строки 396–399

```
395 Захват лямбды — [this, CurrentRegisteredProxies = RegisteredProxies, PointBudget = LastPointBudget, ClippingVolumes = GetClippingVolumes()]
397 Вызывает NumPointsInFrustum.Set(ProcessLOD(CurrentRegisteredProxies, Time, PointBudget, ClippingVolumes))
398 Записывает в bProcessing значение false
```

<a id="sym-199183"></a>

## FLidarPointCloudLODManager::GetStatId

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 402 · function

```
TStatId FLidarPointCloudLODManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами LidarPointCloudLODManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(LidarPointCloudLODManager, STATGROUP_Tickables)
```

<a id="sym-199184"></a>

## FLidarPointCloudLODManager::RegisterProxy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 407 · function

```
void FLidarPointCloudLODManager::RegisterProxy(ULidarPointCloudComponent * Component,TWeakPtr<FLidarPointCloudSceneProxyWrapper,ESPMode::ThreadSafe> SceneProxyWrapper)
```

AST · строки 407–420

```
409 Если (IsValid(Component))
411   Объявляет — static FCriticalSection ProxyLock;
413   Если (TSharedPtr<FLidarPointCloudSceneProxyWrapper, ESPMode::ThreadSafe> SceneProxyWrapperShared = SceneProxyWrapper.Pin())
415     Объявляет — FScopeLock Lock(&ProxyLock);
416     Вызывает Get().RegisteredProxies.Emplace(Component, SceneProxyWrapper)
417     Вызывает Get().ForceProcessLOD()
```

<a id="sym-199185"></a>

## FLidarPointCloudLODManager::RefreshLOD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 422 · function

```
void FLidarPointCloudLODManager::RefreshLOD()
```

AST · строки 422–425

```
424 Вызывает Get().ForceProcessLOD()
```

<a id="sym-199186"></a>

## FLidarPointCloudLODManager::ProcessLOD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 427 · function

```
int64 FLidarPointCloudLODManager::ProcessLOD(const TArray<FLidarPointCloudLODManager::FRegisteredProxy> & InRegisteredProxies,const float CurrentTime,const uint32 PointBudget,const TArray<FLidarPointCloudClippingVolumeParams> & ClippingVolumes)
```

AST · строки 427–686

```
429 Операция — struct FSelectionFilterParams { float MinScreenSize; uint32 NumNodes; }
435 Объявляет — static TArray<FSelectionFilterParams> SelectionFilterParams;
437 Объявляет — const int32 DeltaSize = InRegisteredProxies.Num() - SelectionFilterParams.Num();
438 Если (DeltaSize > 0)
440   Вызывает SelectionFilterParams.AddZeroed(DeltaSize)
444 Объявляет — const bool bUseRayTracing = GetDefault<ULidarPointCloudSettings>()->bEnableLidarRayTracing;
446 Объявляет — uint32 TotalPointsSelected = 0;
447 Объявляет — int64 NewNumPointsInFrustum = 0;
449 Объявляет — TArray<TArray<FLidarPointCloudTraversalOctreeNode*>> SelectedNodesData;
453 Вызывает SCOPE_CYCLE_COUNTER(STAT_NodeSelection)
455 Объявляет — const float ScreenCenterImportance = CVarLidarScreenCenterImportance.GetValueOnAnyThread();
456 Объявляет — int32 NumSelectedNodes = 0;
458 Объявляет — TArray<FLidarPointCloudTraversalOctreeNodeSizeData> NodeSizeData;
460 Цикл — for (int32 i = 0; i < InRegisteredProxies.Num(); ++i)
462   Объявляет — const FLidarPointCloudLODManager::FRegisteredProxy& RegisteredProxy = InRegisteredProxies[i];
465   Если (TSharedPtr<FLidarPointCloudSceneProxyWrapper, ESPMode::ThreadSafe> SceneProxyWrapper = RegisteredProxy.SceneProxyWrapper.Pin())
467     Ветка препроцессора — #if WITH_EDITOR
469       Если (RegisteredProxy.bSkip)
471         Переходит к следующей итерации — continue;
476     Объявляет — FScopeTryLock OctreeLock(&RegisteredProxy.Octree->DataLock);
477     Если (OctreeLock.IsLocked() && RegisteredProxy.TraversalOctree->bValid)
479       Объявляет — FLidarPointCloudNodeSelectionParams SelectionParams;
480       Записывает в SelectionParams.MinScreenSize значение SelectionFilterParams[i].MinScreenSize
481       Записывает в SelectionParams.ScreenCenterImportance значение ScreenCenterImportance
482       Записывает в SelectionParams.MinDepth значение RegisteredProxy.ComponentRenderParams.MinDepth
483       Записывает в SelectionParams.MaxDepth значение RegisteredProxy.ComponentRenderParams.MaxDepth
484       Записывает в SelectionParams.BoundsScale значение RegisteredProxy.ComponentRenderParams.BoundsScale
485       Записывает в SelectionParams.bUseFrustumCulling значение RegisteredProxy.ComponentRenderParams.bUseFrustumCulling && !bUseRayTracing
486       Записывает в SelectionParams.ClippingVolumes значение RegisteredProxy.ComponentRenderParams.bOwnedByEditor ? nullptr : &ClippingVolumes
489       Записывает в SelectionFilterParams[i].NumNodes значение RegisteredProxy.TraversalOctree->GetVisibleNodes(NodeSizeData, &RegisteredProxy.ViewData, i, SelectionParams)
495 Вызывает Algo::Sort(NodeSizeData, [](const FLidarPointCloudTraversalOctreeNodeSizeData& A, const FLidarPointCloudTraversalOctreeNodeSizeData& B) { return A.Size > B.Size; })
497 Объявляет — TArray<float> NewMinScreenSizes;
498 Вызывает NewMinScreenSizes.AddZeroed(InRegisteredProxies.Num())
501 Вызывает SelectedNodesData.AddDefaulted(InRegisteredProxies.Num())
502 Перебор — for (FLidarPointCloudTraversalOctreeNodeSizeData& Element : NodeSizeData)
504   Объявляет — const uint32 NumPoints = Element.Node->DataNode->GetNumVisiblePoints();
505   Объявляет — const uint32 NewNumPointsSelected = TotalPointsSelected + NumPoints;
506   Обновляет NewNumPointsInFrustum операцией += с NumPoints
508   Если (NewNumPointsSelected <= PointBudget)
510     Записывает в NewMinScreenSizes[Element.ProxyIndex] значение FMath::Max(Element.Size, 0.0f)
511     Вызывает SelectedNodesData[Element.ProxyIndex].Add(Element.Node)
512     Записывает в TotalPointsSelected значение NewNumPointsSelected
513     Записывает в Element.Node->bSelected значение true
514     Операция — --SelectionFilterParams[Element.ProxyIndex].NumNodes
515     Операция — ++NumSelectedNodes
519 Цикл — for (int32 i = 0; i < InRegisteredProxies.Num(); ++i)
523   Записывает в SelectionFilterParams[i].MinScreenSize значение SelectionFilterParams[i].NumNodes > 0 ? NewMinScreenSizes[i] : (SelectionFilterParams[i].MinScreenSize * 0.9f)
526 Вызывает SET_DWORD_STAT(STAT_PointCount, TotalPointsSelected)
530 Объявляет — TArray<FLidarPointCloudProxyUpdateData> ProxyUpdateData;
533 Объявляет — TMultiMap<FLidarPointCloudOctree*, TArray<FLidarPointCloudOctreeNode*>> OctreeStreamingMap;
537 Вызывает SCOPE_CYCLE_COUNTER(STAT_NodeProcessing)
539 Объявляет — const bool bUseStaticBuffers = GetDefault<ULidarPointCloudSettings>()->bUseFastRendering;
541 Цикл — for (int32 i = 0; i < SelectedNodesData.Num(); ++i)
543   Объявляет — const FLidarPointCloudLODManager::FRegisteredProxy& RegisteredProxy = InRegisteredProxies[i];
546   Объявляет — FScopeTryLock OctreeLock(&RegisteredProxy.Octree->DataLock);
547   Если (OctreeLock.IsLocked() && RegisteredProxy.TraversalOctree->bValid)
549     Объявляет — FLidarPointCloudProxyUpdateData UpdateData;
550     Записывает в UpdateData.SceneProxyWrapper значение RegisteredProxy.SceneProxyWrapper
551     Записывает в UpdateData.NumElements значение 0
552     Записывает в UpdateData.VDMultiplier значение RegisteredProxy.TraversalOctree->ReversedVirtualDepthMultiplier
553     Записывает в UpdateData.RootCellSize значение RegisteredProxy.Octree->GetRootCellSize()
554     Записывает в UpdateData.ClippingVolumes значение ClippingVolumes
555     Записывает в UpdateData.bUseStaticBuffers значение bUseStaticBuffers && !RegisteredProxy.Octree->IsOptimizedForDynamicData()
556     Записывает в UpdateData.bUseRayTracing значение bUseRayTracing
557     Записывает в UpdateData.RenderParams значение RegisteredProxy.ComponentRenderParams
559     Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
560       Объявляет — const bool bDrawNodeBounds = RegisteredProxy.ComponentRenderParams.bDrawNodeBounds;
561       Если (bDrawNodeBounds)
563         Вызывает UpdateData.Bounds.Reset(SelectedNodesData[i].Num())
566     Объявляет — const bool bCalculateVirtualDepth = RegisteredProxy.ComponentRenderParams.PointSize > 0;
568     Объявляет — TArray<float> LocalLevelWeights;
569     Объявляет — TArray<float>* LevelWeightsPtr = &RegisteredProxy.TraversalOctree->LevelWeights;
570     Объявляет — float PointSizeBias = RegisteredProxy.ComponentRenderParams.PointSizeBias;
573     Если (bCalculateVirtualDepth && (RegisteredProxy.ComponentRenderParams.ScalingMethod == ELidarPointCloudScalingMethod::PerNodeAdaptive || RegisteredProxy.ComponentRenderParams.ScalingMethod == ELidarPointCloudScalingMethod::PerPoint))
575       Вызывает RegisteredProxy.TraversalOctree->CalculateLevelWeightsForSelectedNodes(LocalLevelWeights)
576       Записывает в LevelWeightsPtr значение &LocalLevelWeights
577       Записывает в PointSizeBias значение 0
581     Объявляет — TArray<FLidarPointCloudOctreeNode*>& NodesToStream = OctreeStreamingMap.FindOrAdd(RegisteredProxy.Octree);
582     Вызывает NodesToStream.Reserve(NodesToStream.Num() + SelectedNodesData[i].Num())
583     Перебор — for (FLidarPointCloudTraversalOctreeNode* Node : SelectedNodesData[i])
585       Вызывает NodesToStream.Add(Node->DataNode)
587       Если (Node->DataNode->HasData())
590         Если (bCalculateVirtualDepth)
592           Вызывает Node->CalculateVirtualDepth(*LevelWeightsPtr, PointSizeBias)
595         Объявляет — const uint32 NumVisiblePoints = Node->DataNode->GetNumVisiblePoints();
596         Обновляет UpdateData.NumElements операцией += с NumVisiblePoints
597         Вызывает UpdateData.SelectedNodes.Emplace(bCalculateVirtualDepth ? Node->VirtualDepth : 0, NumVisiblePoints, Node->DataNode)
598         Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
599           Если (bDrawNodeBounds)
601             Объявляет — const FVector3f Extent = RegisteredProxy.TraversalOctree->Extents[Node->Depth];
602             Вызывает UpdateData.Bounds.Emplace(Node->Center - Extent, Node->Center + Extent)
609     Если (bCalculateVirtualDepth && RegisteredProxy.ComponentRenderParams.ScalingMethod == ELidarPointCloudScalingMethod::PerPoint)
611       Вызывает RegisteredProxy.TraversalOctree->CalculateVisibilityStructure(UpdateData.TreeStructure)
614     Вызывает ProxyUpdateData.Add(UpdateData)
620 Вызывает Async(EAsyncExecution::ThreadPool, [OctreeStreamingMap = MoveTemp(OctreeStreamingMap), CurrentTime]() mutable { SCOPE_CYCLE_COUNTER(STAT_NodeStreaming); int32 LoadedNodes = 0; for (TPair<FLidarPointCloudOctree*, TArray<FLidarPointCloudOctreeNode*>>& OctreeStreamingData : OctreeStreamingMap) { FScopeTryLock OctreeLock(&OctreeStreamingData.Key->DataLock); if (OctreeLock.IsLocked()) { OctreeStreamingData.Key->StreamNodes(OctreeStreamingData.Value, CurrentTime); LoadedNodes += OctreeStreamingData.Key->GetNumNodesInUse(); } } SET_DWORD_STAT(STAT_LoadedNodes, LoadedNodes); })
639 Если (TotalPointsSelected > 0)
641   Вызывает ENQUEUE_RENDER_COMMAND(ProcessLidarPointCloudLOD)([ProxyUpdateData](FRHICommandListImmediate& RHICmdList) mutable { SCOPE_CYCLE_COUNTER(STAT_UpdateRenderData); uint32 MaxPointsPerNode = 0; const double ProcessingTime = FPlatformTime::Seconds(); const bool bUseRenderDataSmoothing = GetDefault<ULidarPointCloudSettings>()->bUseRenderDataSmoothing; const float RenderDataSmoothingMaxFrametime = GetDefault<ULidarPointCloudSettings>()->RenderDataSmoothingMaxFrametime; // Iterate over proxies and, if valid, update their data for (FLidarPointCloudProxyUpdateData& UpdateData : ProxyUpdateData) { // Check for proxy's validity, in case it has been destroyed since the update was issued if (TSharedPtr<FLidarPointCloudSceneProxyWrapper, ESPMode::ThreadSafe> SceneProxyWrapper = UpdateData.SceneProxyWrapper.Pin()) { if (SceneProxyWrapper->Proxy) { for (FLidarPointCloudProxyUpdateDataNode& Node : UpdateData.SelectedNodes) { if (Node.BuildDataCache(UpdateData.bUseStaticBuffers, UpdateData.bUseRayTracing)) { MaxPointsPerNode = FMath::Max(MaxPointsPerNode, (uint32)Node.NumVisiblePoints); } // Split building render data across multiple frames, to avoid stuttering if (bUseRenderDataSmoothing && (FPlatformTime::Seconds() - ProcessingTime > RenderDataSmoothingMaxFrametime)) { break; } } SceneProxyWrapper->Proxy->UpdateRenderData(UpdateData); } } } if (MaxPointsPerNode > GLidarPointCloudIndexBuffer.GetCapacity()) { GLidarPointCloudIndexBuffer.Resize(MaxPointsPerNode); } })
685 Возвращает NewNumPointsInFrustum
```

<a id="sym-199187"></a>

## FLidarPointCloudLODManager::ProcessLOD::__anon1c1b32840202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 495 · function

```
FLidarPointCloudLODManager::ProcessLOD::__anon1c1b32840202(const FLidarPointCloudTraversalOctreeNodeSizeData& A, const FLidarPointCloudTraversalOctreeNodeSizeData& B)
```

Лямбда AST · строки 495–495

```
495 Захват лямбды — []
495 Возвращает A.Size > B.Size
```

<a id="sym-199188"></a>

## FLidarPointCloudLODManager::ProcessLOD::__anon1c1b32840302

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 621 · function

```
FLidarPointCloudLODManager::ProcessLOD::__anon1c1b32840302()
```

Лямбда AST · строки 621–636

```
620 Захват лямбды — [OctreeStreamingMap = MoveTemp(OctreeStreamingMap), CurrentTime]
622 Вызывает SCOPE_CYCLE_COUNTER(STAT_NodeStreaming)
624 Объявляет — int32 LoadedNodes = 0;
625 Перебор — for (TPair<FLidarPointCloudOctree*, TArray<FLidarPointCloudOctreeNode*>>& OctreeStreamingData : OctreeStreamingMap)
627   Объявляет — FScopeTryLock OctreeLock(&OctreeStreamingData.Key->DataLock);
628   Если (OctreeLock.IsLocked())
630     Вызывает OctreeStreamingData.Key->StreamNodes(OctreeStreamingData.Value, CurrentTime)
631     Обновляет LoadedNodes операцией += с OctreeStreamingData.Key->GetNumNodesInUse()
635 Вызывает SET_DWORD_STAT(STAT_LoadedNodes, LoadedNodes)
```

<a id="sym-199189"></a>

## FLidarPointCloudLODManager::ProcessLOD::__anon1c1b32840402

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 642 · function

```
FLidarPointCloudLODManager::ProcessLOD::__anon1c1b32840402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 642–682

```
641 Захват лямбды — [ProxyUpdateData]
643 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateRenderData)
645 Объявляет — uint32 MaxPointsPerNode = 0;
647 Объявляет — const double ProcessingTime = FPlatformTime::Seconds();
648 Объявляет — const bool bUseRenderDataSmoothing = GetDefault<ULidarPointCloudSettings>()->bUseRenderDataSmoothing;
649 Объявляет — const float RenderDataSmoothingMaxFrametime = GetDefault<ULidarPointCloudSettings>()->RenderDataSmoothingMaxFrametime;
652 Перебор — for (FLidarPointCloudProxyUpdateData& UpdateData : ProxyUpdateData)
655   Если (TSharedPtr<FLidarPointCloudSceneProxyWrapper, ESPMode::ThreadSafe> SceneProxyWrapper = UpdateData.SceneProxyWrapper.Pin())
657     Если (SceneProxyWrapper->Proxy)
659       Перебор — for (FLidarPointCloudProxyUpdateDataNode& Node : UpdateData.SelectedNodes)
661         Если (Node.BuildDataCache(UpdateData.bUseStaticBuffers, UpdateData.bUseRayTracing))
663           Записывает в MaxPointsPerNode значение FMath::Max(MaxPointsPerNode, (uint32)Node.NumVisiblePoints)
667         Если (bUseRenderDataSmoothing && (FPlatformTime::Seconds() - ProcessingTime > RenderDataSmoothingMaxFrametime))
669           Выходит из ближайшего цикла или switch — break;
673       Вызывает SceneProxyWrapper->Proxy->UpdateRenderData(UpdateData)
678 Если (MaxPointsPerNode > GLidarPointCloudIndexBuffer.GetCapacity())
680   Вызывает GLidarPointCloudIndexBuffer.Resize(MaxPointsPerNode)
```

<a id="sym-199190"></a>

## FLidarPointCloudLODManager::ForceProcessLOD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 688 · function

```
void FLidarPointCloudLODManager::ForceProcessLOD()
```

AST · строки 688–695

```
690 Если (IsInGameThread())
692   Вызывает PrepareProxies()
693   Вызывает ProcessLOD(RegisteredProxies, Time, LastPointBudget, GetClippingVolumes())
```

<a id="sym-199191"></a>

## FLidarPointCloudLODManager::PrepareProxies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 697 · function

```
void FLidarPointCloudLODManager::PrepareProxies()
```

AST · строки 697–797

```
699 Объявляет — FLidarPointCloudViewData ViewData(true);
701 Объявляет — const bool bPrioritizeActiveViewport = GetDefault<ULidarPointCloudSettings>()->bPrioritizeActiveViewport;
704 Объявляет — int64 TotalPointCount = 0;
707 Цикл — for (int32 i = 0; i < RegisteredProxies.Num(); ++i)
709   Объявляет — FRegisteredProxy& RegisteredProxy = RegisteredProxies[i];
710   Объявляет — bool bValidProxy = false;
713   Если (TSharedPtr<FLidarPointCloudSceneProxyWrapper, ESPMode::ThreadSafe> SceneProxyWrapper = RegisteredProxy.SceneProxyWrapper.Pin())
715     Если (ULidarPointCloudComponent* Component = RegisteredProxy.Component.Get())
717       Если (ULidarPointCloud* PointCloud = RegisteredProxy.PointCloud.Get())
720         Если (Component->GetPointCloud() == PointCloud)
722           Ветка препроцессора — #if WITH_EDITOR
724             Записывает в RegisteredProxy.bSkip значение ViewData.bPIE && Component->GetWorld() && Component->GetWorld()->WorldType == EWorldType::Type::Editor
728           Объявляет — const FTransform Transform = Component->GetComponentTransform();
729           Если (!RegisteredProxy.LastComponentTransform.Equals(Transform))
731             Записывает в RegisteredProxy.TraversalOctree->bValid значение false
732             Записывает в RegisteredProxy.LastComponentTransform значение Transform
736           Если (!RegisteredProxy.TraversalOctree->bValid)
739             Записывает в RegisteredProxy.PointCloud значение PointCloud
742             Записывает в RegisteredProxy.TraversalOctree значение MakeShareable(new FLidarPointCloudTraversalOctree(&PointCloud->Octree, Component->GetComponentTransform()))
745             Если (!RegisteredProxy.TraversalOctree->bValid)
747               Переходит к следующей итерации — continue;
750             Вызывает RegisteredProxy.PointCloud->Octree.RegisterTraversalOctree(RegisteredProxy.TraversalOctree)
754           Если (TSharedPtr<FViewportClient> Client = Component->GetOwningViewportClient().Pin())
757             Если (!RegisteredProxy.ViewData.ComputeFromEditorViewportClient(Client.Get()))
759               Записывает в RegisteredProxy.ViewData значение ViewData
763           Иначе
765             Записывает в RegisteredProxy.ViewData значение ViewData
769           Если (bPrioritizeActiveViewport && RegisteredProxy.ViewData.bHasFocus)
771             Обновляет RegisteredProxy.ViewData.ScreenSizeFactor операцией *= с 6
775           Если (!RegisteredProxy.bSkip)
777             Обновляет TotalPointCount операцией += с PointCloud->GetNumPoints()
781           Вызывает RegisteredProxy.ComponentRenderParams.UpdateFromComponent(Component)
783           Записывает в bValidProxy значение true
790   Если (!bValidProxy)
792     Вызывает RegisteredProxies.RemoveAtSwap(i--, EAllowShrinking::No)
796 Вызывает SET_DWORD_STAT(STAT_PointCountTotal, TotalPointCount / 1000)
```

<a id="sym-199192"></a>

## FLidarPointCloudLODManager::GetClippingVolumes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 799 · function

```
TArray<FLidarPointCloudClippingVolumeParams> FLidarPointCloudLODManager::GetClippingVolumes() const
```

AST · строки 799–833

```
801 Объявляет — TArray<FLidarPointCloudClippingVolumeParams> ClippingVolumes;
802 Объявляет — TArray<UWorld*> Worlds;
804 Цикл — for (int32 i = 0; i < RegisteredProxies.Num(); ++i)
806   Если (ULidarPointCloudComponent* Component = RegisteredProxies[i].Component.Get())
808     Если (!Component->IsOwnedByEditor())
810       Если (UWorld* World = Component->GetWorld())
812         Вызывает Worlds.AddUnique(World)
818 Перебор — for (UWorld* World : Worlds)
820   Цикл — for (TActorIterator<ALidarClippingVolume> It(World); It; ++It)
822     Объявляет — ALidarClippingVolume* Volume = *It;
823     Если (Volume->bEnabled)
825       Вызывает ClippingVolumes.Emplace(Volume)
830 Вызывает ClippingVolumes.Sort()
832 Возвращает ClippingVolumes
```

<a id="sym-199193"></a>

## FLidarPointCloudLODManager::Get

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 835 · function

```
FLidarPointCloudLODManager & FLidarPointCloudLODManager::Get()
```

Границы Ctags · строки 835–839

```
837 Объявляет — static FLidarPointCloudLODManager Instance;
838 Возвращает Instance
```

<a id="sym-199194"></a>

## FLidarPointCloudLODManager::FRegisteredProxy::FRegisteredProxy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudLODManager.cpp, строка 841 · function

```
FLidarPointCloudLODManager::FRegisteredProxy::FRegisteredProxy(TWeakObjectPtr<ULidarPointCloudComponent> Component,TWeakPtr<FLidarPointCloudSceneProxyWrapper,ESPMode::ThreadSafe> SceneProxyWrapper)
```

Передаёт управление Octree->RegisterTraversalOctree с аргументами TraversalOctree. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 841–851

```
850 Вызывает Octree->RegisterTraversalOctree(TraversalOctree)
```

<a id="sym-199195"></a>

## operator <<

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 18 · function

```
FArchive & operator <<(FArchive & Ar,FLidarPointCloudPoint_Legacy & P)
```

Границы Ctags · строки 18–37

```
20 Операция — Ar << P.Location << P.Color
22 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) > 8)
24   Объявляет — uint8 bVisible = P.bVisible;
25   Операция — Ar << bVisible
26   Записывает в P.bVisible значение bVisible
29 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) > 12)
31   Объявляет — uint8 ClassificationID = P.ClassificationID;
32   Операция — Ar << ClassificationID
33   Записывает в P.ClassificationID значение ClassificationID
36 Возвращает Ar
```

<a id="sym-199196"></a>

## FLidarPointCloudBulkData_Legacy::FLidarPointCloudBulkData_Legacy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 45 · function

```
FLidarPointCloudBulkData_Legacy::FLidarPointCloudBulkData_Legacy(int32 ElementSize)
```

AST · строки 45–45

```
45 Инициализирует — : ElementSize(ElementSize)
45 Пустое тело функции.
```

<a id="sym-199197"></a>

## FLidarPointCloudBulkData_Legacy::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 46 · prototype

```
void FLidarPointCloudBulkData_Legacy::Serialize(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-0200.md#sym-199199)

<a id="sym-199198"></a>

## FLidarPointCloudBulkData_Legacy::GetElementCount

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 47 · prototype

```
int32 FLidarPointCloudBulkData_Legacy::GetElementCount() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199200)

<a id="sym-199199"></a>

## FLidarPointCloudBulkData_Legacy::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 50 · function

```
void FLidarPointCloudBulkData_Legacy::Serialize(FArchive & Ar,UObject * Owner)
```

AST · строки 50–54

```
52 Объявляет — const bool bAttemptFileMapping = false;
53 Вызывает FBulkData::Serialize(Ar, Owner, bAttemptFileMapping, ElementSize, EFileRegionType::None)
```

<a id="sym-199200"></a>

## FLidarPointCloudBulkData_Legacy::GetElementCount

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 56 · function

```
int32 FLidarPointCloudBulkData_Legacy::GetElementCount() const
```

AST · строки 56–59

```
58 Возвращает GetBulkDataSize() / ElementSize
```

<a id="sym-199201"></a>

## FGridAllocation::FGridAllocation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 73 · function

```
FGridAllocation::FGridAllocation()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-199202"></a>

## FGridAllocation::FGridAllocation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 74 · function

```
FGridAllocation::FGridAllocation(const int32 & Index,const FGridAllocation & GridAllocation)
```

AST · строки 74–79

```
75 Инициализирует — : Index(Index) , ChildNodeLocation(GridAllocation.ChildNodeLocation) , DistanceFromCenter(GridAllocation.DistanceFromCenter)
78 Пустое тело функции.
```

<a id="sym-199203"></a>

## CalculateGridCellData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 82 · function

```
FGridAllocation CalculateGridCellData(const FVector3f & Location,const FVector3f & Center,const FLidarPointCloudOctree::FSharedLODData & LODData)
```

AST · строки 82–99

```
84 Объявляет — const FVector3f CenterRelativeLocation = Location - Center;
85 Объявляет — const FVector3f OffsetLocation = CenterRelativeLocation + LODData.Extent;
86 Объявляет — const FVector3f NormalizedGridLocation = OffsetLocation * LODData.NormalizationMultiplier;
89 Объявляет — const int32 GridX = FMath::Min(FLidarPointCloudOctree::NodeGridResolution - 1, (int32)NormalizedGridLocation.X);
90 Объявляет — const int32 GridY = FMath::Min(FLidarPointCloudOctree::NodeGridResolution - 1, (int32)NormalizedGridLocation.Y);
91 Объявляет — const int32 GridZ = FMath::Min(FLidarPointCloudOctree::NodeGridResolution - 1, (int32)NormalizedGridLocation.Z);
93 Объявляет — FGridAllocation Allocation;
94 Записывает в Allocation.Index значение GridX * FLidarPointCloudOctree::NodeGridResolution * FLidarPointCloudOctree::NodeGridResolution + GridY * FLidarPointCloudOctree::NodeGridResolution + GridZ
95 Записывает в Allocation.DistanceFromCenter значение (FVector3f(GridX + 0.5f, GridY + 0.5f, GridZ + 0.5f) * LODData.GridSize3D - OffsetLocation).SizeSquared()
96 Записывает в Allocation.ChildNodeLocation значение (CenterRelativeLocation.X > 0 ? 4 : 0) + (CenterRelativeLocation.Y > 0 ? 2 : 0) + (CenterRelativeLocation.Z > 0)
98 Возвращает Allocation
```

<a id="sym-199204"></a>

## BrightnessFromColor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 101 · function

```
float BrightnessFromColor(const FColor & Color)
```

AST · строки 101–101

```
101 Возвращает 0.2126 * Color.R + 0.7152 * Color.G + 0.0722 * Color.B
```

<a id="sym-199205"></a>

## IsOnBoundsEdge

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 103 · function

```
bool IsOnBoundsEdge(const FBox & Bounds,const FVector3f & Location)
```

AST · строки 103–106

```
105 Возвращает (Location.X == Bounds.Min.X) || (Location.X == Bounds.Max.X) || (Location.Y == Bounds.Min.Y) || (Location.Y == Bounds.Max.Y) || (Location.Z == Bounds.Min.Z) || (Location.Z == Bounds.Max.Z)
```

<a id="sym-199206"></a>

## FLidarPointCloudOctree::FSharedLODData::FSharedLODData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 110 · function

```
FLidarPointCloudOctree::FSharedLODData::FSharedLODData(const FVector3f & InExtent)
```

Границы Ctags · строки 110–121

```
112 Объявляет — const float UniformExtent = InExtent.GetMax();
114 Записывает в Extent значение FVector3f(UniformExtent)
115 Записывает в Radius значение UniformExtent * 1.73205081f
116 Записывает в RadiusSq значение Radius * Radius
117 Записывает в Size значение UniformExtent * 2
118 Записывает в GridSize значение Size / FLidarPointCloudOctree::NodeGridResolution
119 Записывает в GridSize3D значение FVector3f(GridSize)
120 Записывает в NormalizationMultiplier значение FLidarPointCloudOctree::NodeGridResolution / Size
```

<a id="sym-199207"></a>

## FLidarPointCloudOctreeNode::FLidarPointCloudOctreeNode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 125 · function

```
FLidarPointCloudOctreeNode::FLidarPointCloudOctreeNode(FLidarPointCloudOctree * Tree,const uint8 & Depth,const uint8 & LocationInParent,const FVector3f & Center)
```

AST · строки 125–148

```
126 Инициализирует — : BulkDataLifetime(0) , Depth(Depth) , LocationInParent(LocationInParent) , Center(Center) , Tree(Tree) , bVisibilityDirty(false) , bInUse(false) , bHasSelection(false) , NumVisiblePoints(0) , NumPoints(0) , bHasData(false) , DataCache(nullptr) , VertexFactory(nullptr) , RayTracingGeometry(nullptr) , bRenderDataDirty(true) , bHasDataPending(false) , bCanReleaseData(true)
144 Если (Tree)
146   Вызывает Tree->NodeCount[Depth].Increment()
```

<a id="sym-199208"></a>

## FLidarPointCloudOctreeNode::~FLidarPointCloudOctreeNode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 150 · function

```
FLidarPointCloudOctreeNode::~FLidarPointCloudOctreeNode()
```

AST · строки 150–159

```
152 Вызывает ReleaseDataCache()
154 Цикл — for (int32 i = 0; i < Children.Num(); i++)
156   Операция — delete Children[i]
157   Записывает в Children[i] значение nullptr
```

<a id="sym-199209"></a>

## FLidarPointCloudOctreeNode::UpdateNumVisiblePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 161 · function

```
void FLidarPointCloudOctreeNode::UpdateNumVisiblePoints()
```

AST · строки 161–182

```
163 Если (bVisibilityDirty)
166   Вызывает SortVisiblePoints()
169   Записывает в NumVisiblePoints значение 0
170   Вложенное определение — FOR_RO(Point, this)
180   Записывает в bVisibilityDirty значение false
```

<a id="sym-199210"></a>

## FLidarPointCloudOctreeNode::GetData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 184 · function

```
FLidarPointCloudPoint * FLidarPointCloudOctreeNode::GetData() const
```

AST · строки 184–194

```
186 Объявляет — FLidarPointCloudOctreeNode* mutable_this = const_cast<FLidarPointCloudOctreeNode*>(this);
188 Если (!bHasData && NumPoints > 0)
190   Вызывает Tree->StreamNodeData(mutable_this)
193 Возвращает mutable_this->Data.GetData()
```

<a id="sym-199211"></a>

## FLidarPointCloudOctreeNode::GetPersistentData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 196 · function

```
FLidarPointCloudPoint * FLidarPointCloudOctreeNode::GetPersistentData() const
```

AST · строки 196–201

```
198 Объявляет — FLidarPointCloudOctreeNode* mutable_this = const_cast<FLidarPointCloudOctreeNode*>(this);
199 Записывает в mutable_this->bCanReleaseData значение false
200 Возвращает GetData()
```

<a id="sym-199212"></a>

## FLidarPointCloudOctreeNode::BuildDataCache

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 203 · function

```
bool FLidarPointCloudOctreeNode::BuildDataCache(bool bUseStaticBuffers,bool bUseRayTracing)
```

AST · строки 203–282

```
206 Если (HasData() && GetNumVisiblePoints())
209   Если (bUseStaticBuffers)
211     Если (DataCache.IsValid())
213       Вызывает DataCache->ReleaseResource()
214       Вызывает DataCache.Reset()
215       Записывает в bRenderDataDirty значение true
218     Если (!VertexFactory.IsValid())
220       Записывает в VertexFactory значение MakeShareable(new FLidarPointCloudVertexFactory())
221       Записывает в bRenderDataDirty значение true
224   Иначе
226     Если (VertexFactory.IsValid())
228       Вызывает VertexFactory->ReleaseResource()
229       Вызывает VertexFactory.Reset()
230       Записывает в bRenderDataDirty значение true
233     Если (!DataCache.IsValid())
235       Записывает в DataCache значение MakeShareable(new FLidarPointCloudRenderBuffer())
236       Записывает в bRenderDataDirty значение true
240   Если (bUseRayTracing)
242     Если (!RayTracingGeometry.IsValid())
244       Записывает в RayTracingGeometry значение MakeShareable(new FLidarPointCloudRayTracingGeometry())
245       Записывает в bRenderDataDirty значение true
248   Иначе
250     Если (RayTracingGeometry.IsValid())
252       Вызывает RayTracingGeometry->ReleaseResource()
253       Вызывает RayTracingGeometry.Reset()
254       Записывает в bRenderDataDirty значение true
258   Если (bRenderDataDirty)
260     Если (DataCache.IsValid())
262       Вызывает DataCache->Initialize(GetData(), GetNumVisiblePoints())
265     Если (VertexFactory.IsValid())
267       Вызывает VertexFactory->Initialize(GetData(), GetNumVisiblePoints())
270     Если (RayTracingGeometry.IsValid())
272       Вызывает RayTracingGeometry->Initialize(GetNumVisiblePoints())
275     Записывает в bRenderDataDirty значение false
278   Возвращает true
281 Возвращает false
```

<a id="sym-199213"></a>

## FLidarPointCloudOctreeNode::GetBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 284 · function

```
FBox FLidarPointCloudOctreeNode::GetBounds() const
```

Возвращает результат FBox с аргументами Center - Tree->SharedData[Depth].Extent, Center + Tree->SharedData[Depth].Extent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает FBox(Center - Tree->SharedData[Depth].Extent, Center + Tree->SharedData[Depth].Extent)
```

<a id="sym-199214"></a>

## FLidarPointCloudOctreeNode::GetSphereBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 289 · function

```
FSphere FLidarPointCloudOctreeNode::GetSphereBounds() const
```

AST · строки 289–292

```
291 Возвращает FSphere((FVector)Center, Tree->SharedData[Depth].Radius)
```

<a id="sym-199215"></a>

## FLidarPointCloudOctreeNode::GetChildNodeAtLocation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 294 · function

```
FLidarPointCloudOctreeNode * FLidarPointCloudOctreeNode::GetChildNodeAtLocation(const uint8 & Location) const
```

AST · строки 294–305

```
296 Перебор — for (FLidarPointCloudOctreeNode* Child : Children)
298   Если (Child->LocationInParent == Location)
300     Возвращает Child
304 Возвращает nullptr
```

<a id="sym-199216"></a>

## FLidarPointCloudOctreeNode::GetChildrenBitmask

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 307 · function

```
uint8 FLidarPointCloudOctreeNode::GetChildrenBitmask() const
```

AST · строки 307–317

```
309 Объявляет — uint8 Bitmask = 0;
311 Перебор — for (FLidarPointCloudOctreeNode* Child : Children)
313   Обновляет Bitmask операцией |= с 1 << Child->LocationInParent
316 Возвращает Bitmask
```

<a id="sym-199217"></a>

## FLidarPointCloudOctreeNode::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 319 · function

```
void FLidarPointCloudOctreeNode::InsertPoints(const FLidarPointCloudPoint * Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,const FVector3f & Translation)
```

Передаёт управление InsertPoints_Internal с аргументами Points, Count, DuplicateHandling, Translation. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает InsertPoints_Internal(Points, Count, DuplicateHandling, Translation)
```

<a id="sym-199218"></a>

## FLidarPointCloudOctreeNode::InsertPoints_Dynamic

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 324 · function

```
void FLidarPointCloudOctreeNode::InsertPoints_Dynamic(const FLidarPointCloudPoint * Points,const int64 & Count,const FVector3f & Translation)
```

AST · строки 324–337

```
326 Если (Translation.IsNearlyZero())
328   Вызывает Data.Append(Points, Count)
330 Иначе
332   Цикл — for (const FLidarPointCloudPoint* PointsPtr = Points, *DataEnd = PointsPtr + Count; PointsPtr != DataEnd; ++PointsPtr)
334     Вызывает Data.Emplace(PointsPtr->Location + Translation, PointsPtr->Color, !!PointsPtr->bVisible, PointsPtr->ClassificationID, PointsPtr->Normal)
```

<a id="sym-199219"></a>

## FLidarPointCloudOctreeNode::InsertPoints_Static

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 339 · function

```
void FLidarPointCloudOctreeNode::InsertPoints_Static(const FLidarPointCloudPoint * Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,const FVector3f & Translation)
```

AST · строки 339–524

```
341 Объявляет — const FLidarPointCloudOctree::FSharedLODData& LODData = Tree->SharedData[Depth];
344 Объявляет — TArray<FLidarPointCloudPoint> PointBuckets[8];
345 Объявляет — TMultiMap<int32, FGridAllocation> NewGridAllocationMap, CurrentGridAllocationMap;
347 Объявляет — int32 NumPointsAdded = 0;
349 Объявляет — const float MaxDistanceForDuplicate = GetDefault<ULidarPointCloudSettings>()->MaxDistanceForDuplicate;
352 Цикл — for (int32 Index = 0; Index < Count; ++Index)
354   Объявляет — const FVector3f AdjustedLocation = Points[Index].Location + Translation;
355   Объявляет — FGridAllocation InGridData = CalculateGridCellData(AdjustedLocation, Center, LODData);
358   Если (FGridAllocation* GridCell = NewGridAllocationMap.Find(InGridData.Index))
360     Объявляет — bool bStoreInBucket = true;
362     Если (DuplicateHandling != ELidarPointCloudDuplicateHandling::Ignore && Points[GridCell->Index].Location.Equals(Points[Index].Location, MaxDistanceForDuplicate))
364       Если (DuplicateHandling == ELidarPointCloudDuplicateHandling::SelectFirst || BrightnessFromColor(Points[Index].Color) <= BrightnessFromColor(Points[GridCell->Index].Color))
366         Переходит к следующей итерации — continue;
368       Иначе
370         Записывает в bStoreInBucket значение false
374     Если (InGridData.DistanceFromCenter < GridCell->DistanceFromCenter)
376       Если (bStoreInBucket)
378         Объявляет — const FLidarPointCloudPoint& Other = Points[GridCell->Index];
379         Вызывает PointBuckets[GridCell->ChildNodeLocation].Emplace(Other.Location + Translation, Other.Color, !!Other.bVisible, Other.ClassificationID, Other.Normal)
382       Записывает в GridCell->Index значение Index
383       Записывает в GridCell->DistanceFromCenter значение InGridData.DistanceFromCenter
385     Иначе
385       Если (bStoreInBucket)
387         Объявляет — const FLidarPointCloudPoint& Other = Points[Index];
388         Вызывает PointBuckets[InGridData.ChildNodeLocation].Emplace(AdjustedLocation, Other.Color, !!Other.bVisible, Other.ClassificationID, Other.Normal)
391   Иначе
393     Вызывает NewGridAllocationMap.Add(InGridData.Index, FGridAllocation(Index, InGridData))
397 Вызывает GetPersistentData()
401 Объявляет — FScopeLock Lock(&MapLock);
404 Цикл — for (int32 i = 0; i < Data.Num(); ++i)
406   Объявляет — FGridAllocation InGridData = CalculateGridCellData(Data[i].Location, Center, LODData);
409   Если (FGridAllocation* GridCell = CurrentGridAllocationMap.Find(InGridData.Index))
411     Если (InGridData.DistanceFromCenter < GridCell->DistanceFromCenter)
413       Вызывает PointBuckets[GridCell->ChildNodeLocation].Add(Data[GridCell->Index])
414       Записывает в Data[GridCell->Index] значение Data[i]
415       Записывает в GridCell->DistanceFromCenter значение InGridData.DistanceFromCenter
417     Иначе
419       Вызывает PointBuckets[InGridData.ChildNodeLocation].Add(Data[i])
422     Вызывает Data.RemoveAtSwap(i--, EAllowShrinking::No)
423     Операция — --NumPointsAdded
425   Иначе
427     Вызывает CurrentGridAllocationMap.Add(InGridData.Index, FGridAllocation(i, InGridData))
432 Перебор — for (TPair<int32, FGridAllocation>& Element : NewGridAllocationMap)
434   Объявляет — const int32& GridIndex = Element.Key;
435   Объявляет — const FLidarPointCloudPoint& Point = Points[Element.Value.Index];
436   Объявляет — const FVector3f AdjustedLocation = Point.Location + Translation;
439   Если (FGridAllocation* GridCell = CurrentGridAllocationMap.Find(GridIndex))
441     Объявляет — FLidarPointCloudPoint& AllocatedPoint = Data[GridCell->Index];
442     Объявляет — bool bStoreInBucket = true;
444     Если (DuplicateHandling != ELidarPointCloudDuplicateHandling::Ignore && AllocatedPoint.Location.Equals((FVector3f)AdjustedLocation, MaxDistanceForDuplicate))
446       Если (DuplicateHandling == ELidarPointCloudDuplicateHandling::SelectFirst || BrightnessFromColor(Point.Color) <= BrightnessFromColor(AllocatedPoint.Color))
448         Переходит к следующей итерации — continue;
450       Иначе
452         Записывает в bStoreInBucket значение false
457     Если (Element.Value.DistanceFromCenter < GridCell->DistanceFromCenter)
459       Если (bStoreInBucket)
461         Вызывает PointBuckets[GridCell->ChildNodeLocation].Add(AllocatedPoint)
464       Записывает в AllocatedPoint.Location значение (FVector3f)AdjustedLocation
465       Записывает в AllocatedPoint.Color значение Point.Color
466       Записывает в AllocatedPoint.bVisible значение Point.bVisible
467       Записывает в AllocatedPoint.ClassificationID значение Point.ClassificationID
468       Записывает в AllocatedPoint.Normal значение Point.Normal
469       Записывает в GridCell->DistanceFromCenter значение Element.Value.DistanceFromCenter
472     Иначе
472       Если (bStoreInBucket)
474         Вызывает PointBuckets[Element.Value.ChildNodeLocation].Emplace(AdjustedLocation, Point.Color, !!Point.bVisible, Point.ClassificationID, Point.Normal)
477   Иначе
479     Вызывает CurrentGridAllocationMap.Add(GridIndex, FGridAllocation(Data.Emplace(AdjustedLocation, Point.Color, !!Point.bVisible, Point.ClassificationID, Point.Normal), Element.Value))
480     Операция — NumPointsAdded++
484 Цикл — for (uint8 i = 0; i < 8; ++i)
486   Если (!GetChildNodeAtLocation(i))
489     Если (Depth < FLidarPointCloudOctree::MaxNodeDepth && PointBuckets[i].Num() > FLidarPointCloudOctree::MaxBucketSize)
491       Объявляет — const FVector3f ChildNodeCenter = Center + LODData.Extent * (FVector3f(-0.5f) + FVector3f((i & 4) == 4, (i & 2) == 2, (i & 1) == 1));
492       Вызывает Children.Add(new FLidarPointCloudOctreeNode(Tree, Depth + 1, i, ChildNodeCenter))
497     Иначе
499       Вызывает Data.Append(PointBuckets[i])
500       Обновляет NumPointsAdded операцией += с PointBuckets[i].Num()
501       Вызывает PointBuckets[i].Reset()
507 Вызывает Data.Shrink()
509 Записывает в NumPoints значение Data.Num()
510 Записывает в bHasData значение true
511 Записывает в bRenderDataDirty значение true
514 Вызывает AddPointCount(NumPointsAdded)
517 Цикл — for (uint8 i = 0; i < 8; ++i)
519   Если (PointBuckets[i].Num() > 0)
521     Вызывает GetChildNodeAtLocation(i)->InsertPoints_Static(PointBuckets[i].GetData(), PointBuckets[i].Num(), DuplicateHandling, FVector3f::ZeroVector)
```

<a id="sym-199220"></a>

## FLidarPointCloudOctreeNode::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 526 · function

```
void FLidarPointCloudOctreeNode::InsertPoints(FLidarPointCloudPoint ** Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,const FVector3f & Translation)
```

Передаёт управление InsertPoints_Internal с аргументами Points, Count, DuplicateHandling, Translation. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает InsertPoints_Internal(Points, Count, DuplicateHandling, Translation)
```

<a id="sym-199221"></a>

## FLidarPointCloudOctreeNode::InsertPoints_Dynamic

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 531 · function

```
void FLidarPointCloudOctreeNode::InsertPoints_Dynamic(FLidarPointCloudPoint ** Points,const int64 & Count,const FVector3f & Translation)
```

AST · строки 531–548

```
533 Если (Translation.IsNearlyZero())
535   Цикл — for (FLidarPointCloudPoint** PointsPtr = Points, **DataEnd = PointsPtr + Count; PointsPtr != DataEnd; ++PointsPtr)
537     Вызывает Data.Add(**PointsPtr)
540 Иначе
542   Цикл — for (FLidarPointCloudPoint** PointsPtr = Points, **DataEnd = PointsPtr + Count; PointsPtr != DataEnd; ++PointsPtr)
544     Объявляет — const FLidarPointCloudPoint* PointData = *PointsPtr;
545     Вызывает Data.Emplace(PointData->Location + Translation, PointData->Color, !!PointData->bVisible, PointData->ClassificationID, PointData->Normal)
```

<a id="sym-199222"></a>

## FLidarPointCloudOctreeNode::InsertPoints_Static

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 550 · function

```
void FLidarPointCloudOctreeNode::InsertPoints_Static(FLidarPointCloudPoint ** Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,const FVector3f & Translation)
```

AST · строки 550–735

```
552 Объявляет — const FLidarPointCloudOctree::FSharedLODData& LODData = Tree->SharedData[Depth];
555 Объявляет — TArray<FLidarPointCloudPoint> PointBuckets[8];
556 Объявляет — TMultiMap<int32, FGridAllocation> NewGridAllocationMap, CurrentGridAllocationMap;
558 Объявляет — int32 NumPointsAdded = 0;
560 Объявляет — const float MaxDistanceForDuplicate = GetDefault<ULidarPointCloudSettings>()->MaxDistanceForDuplicate;
563 Цикл — for (int32 Index = 0; Index < Count; Index++)
565   Объявляет — const FVector3f AdjustedLocation = Points[Index]->Location + Translation;
566   Объявляет — FGridAllocation InGridData = CalculateGridCellData(AdjustedLocation, Center, LODData);
569   Если (FGridAllocation* GridCell = NewGridAllocationMap.Find(InGridData.Index))
571     Объявляет — bool bStoreInBucket = true;
573     Если (DuplicateHandling != ELidarPointCloudDuplicateHandling::Ignore && Points[GridCell->Index]->Location.Equals(Points[Index]->Location, MaxDistanceForDuplicate))
575       Если (DuplicateHandling == ELidarPointCloudDuplicateHandling::SelectFirst || BrightnessFromColor(Points[Index]->Color) <= BrightnessFromColor(Points[GridCell->Index]->Color))
577         Переходит к следующей итерации — continue;
579       Иначе
581         Записывает в bStoreInBucket значение false
585     Если (InGridData.DistanceFromCenter < GridCell->DistanceFromCenter)
587       Если (bStoreInBucket)
589         Объявляет — const FLidarPointCloudPoint& Other = *Points[GridCell->Index];
590         Вызывает PointBuckets[GridCell->ChildNodeLocation].Emplace(Other.Location + Translation, Other.Color, !!Other.bVisible, Other.ClassificationID, Other.Normal)
593       Записывает в GridCell->Index значение Index
594       Записывает в GridCell->DistanceFromCenter значение InGridData.DistanceFromCenter
596     Иначе
596       Если (bStoreInBucket)
598         Объявляет — const FLidarPointCloudPoint& Other = *Points[Index];
599         Вызывает PointBuckets[InGridData.ChildNodeLocation].Emplace(AdjustedLocation, Other.Color, !!Other.bVisible, Other.ClassificationID, Other.Normal)
602   Иначе
604     Вызывает NewGridAllocationMap.Add(InGridData.Index, FGridAllocation(Index, InGridData))
608 Вызывает GetPersistentData()
612 Объявляет — FScopeLock Lock(&MapLock);
615 Цикл — for (int32 i = 0; i < Data.Num(); ++i)
617   Объявляет — FGridAllocation InGridData = CalculateGridCellData(Data[i].Location, Center, LODData);
620   Если (FGridAllocation* GridCell = CurrentGridAllocationMap.Find(InGridData.Index))
622     Если (InGridData.DistanceFromCenter < GridCell->DistanceFromCenter)
624       Вызывает PointBuckets[GridCell->ChildNodeLocation].Add(Data[GridCell->Index])
625       Записывает в Data[GridCell->Index] значение Data[i]
626       Записывает в GridCell->DistanceFromCenter значение InGridData.DistanceFromCenter
628     Иначе
630       Вызывает PointBuckets[InGridData.ChildNodeLocation].Add(Data[i])
633     Вызывает Data.RemoveAtSwap(i--, EAllowShrinking::No)
634     Операция — --NumPointsAdded
636   Иначе
638     Вызывает CurrentGridAllocationMap.Add(InGridData.Index, FGridAllocation(i, InGridData))
643 Перебор — for (TPair<int32, FGridAllocation>& Element : NewGridAllocationMap)
645   Объявляет — const int32& GridIndex = Element.Key;
646   Объявляет — const FLidarPointCloudPoint& Point = *Points[Element.Value.Index];
647   Объявляет — FVector3f AdjustedLocation = Point.Location + Translation;
650   Если (FGridAllocation* GridCell = CurrentGridAllocationMap.Find(GridIndex))
652     Объявляет — FLidarPointCloudPoint& AllocatedPoint = Data[GridCell->Index];
653     Объявляет — bool bStoreInBucket = true;
655     Если (DuplicateHandling != ELidarPointCloudDuplicateHandling::Ignore && AllocatedPoint.Location.Equals((FVector3f)AdjustedLocation, MaxDistanceForDuplicate))
657       Если (DuplicateHandling == ELidarPointCloudDuplicateHandling::SelectFirst || BrightnessFromColor(Point.Color) <= BrightnessFromColor(AllocatedPoint.Color))
659         Переходит к следующей итерации — continue;
661       Иначе
663         Записывает в bStoreInBucket значение false
668     Если (Element.Value.DistanceFromCenter < GridCell->DistanceFromCenter)
670       Если (bStoreInBucket)
672         Вызывает PointBuckets[GridCell->ChildNodeLocation].Add(AllocatedPoint)
675       Записывает в AllocatedPoint.Location значение (FVector3f)AdjustedLocation
676       Записывает в AllocatedPoint.Color значение Point.Color
677       Записывает в AllocatedPoint.bVisible значение Point.bVisible
678       Записывает в AllocatedPoint.ClassificationID значение Point.ClassificationID
679       Записывает в AllocatedPoint.Normal значение Point.Normal
680       Записывает в GridCell->DistanceFromCenter значение Element.Value.DistanceFromCenter
683     Иначе
683       Если (bStoreInBucket)
685         Вызывает PointBuckets[Element.Value.ChildNodeLocation].Emplace(AdjustedLocation, Point.Color, !!Point.bVisible, Point.ClassificationID, Point.Normal)
688   Иначе
690     Вызывает CurrentGridAllocationMap.Add(GridIndex, FGridAllocation(Data.Emplace(AdjustedLocation, Point.Color, !!Point.bVisible, Point.ClassificationID, Point.Normal), Element.Value))
691     Операция — NumPointsAdded++
695 Цикл — for (uint8 i = 0; i < 8; i++)
697   Если (!GetChildNodeAtLocation(i))
700     Если (Depth < FLidarPointCloudOctree::MaxNodeDepth && PointBuckets[i].Num() > FLidarPointCloudOctree::MaxBucketSize)
702       Объявляет — const FVector3f ChildNodeCenter = Center + LODData.Extent * (FVector3f(-0.5f) + FVector3f((i & 4) == 4, (i & 2) == 2, (i & 1) == 1));
703       Вызывает Children.Add(new FLidarPointCloudOctreeNode(Tree, Depth + 1, i, ChildNodeCenter))
708     Иначе
710       Вызывает Data.Append(PointBuckets[i])
711       Обновляет NumPointsAdded операцией += с PointBuckets[i].Num()
712       Вызывает PointBuckets[i].Reset()
718 Вызывает Data.Shrink()
720 Записывает в NumPoints значение Data.Num()
721 Записывает в bHasData значение true
722 Записывает в bRenderDataDirty значение true
725 Вызывает AddPointCount(NumPointsAdded)
728 Цикл — for (uint8 i = 0; i < 8; i++)
730   Если (PointBuckets[i].Num() > 0)
732     Вызывает GetChildNodeAtLocation(i)->InsertPoints_Static(PointBuckets[i].GetData(), PointBuckets[i].Num(), DuplicateHandling, FVector3f::ZeroVector)
```

<a id="sym-199223"></a>

## FLidarPointCloudOctreeNode::InsertPoints_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 738 · function

```
void FLidarPointCloudOctreeNode::InsertPoints_Internal(T Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,const FVector3f & Translation)
```

AST · строки 738–757

```
740 Если (Tree->IsOptimizedForDynamicData())
742   Вызывает Data.Reserve(NumPoints + Count)
744   Вызывает InsertPoints_Dynamic(Points, Count, Translation)
746   Записывает в NumPoints значение Data.Num()
747   Записывает в bCanReleaseData значение false
748   Записывает в bRenderDataDirty значение true
749   Записывает в bHasData значение true
751   Вызывает AddPointCount(Count)
753 Иначе
755   Вызывает InsertPoints_Static(Points, Count, DuplicateHandling, Translation)
```

<a id="sym-199224"></a>

## FLidarPointCloudOctreeNode::Empty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 759 · function

```
void FLidarPointCloudOctreeNode::Empty(bool bRecursive)
```

AST · строки 759–779

```
761 Если (bHasData)
763   Записывает в bHasData значение false
764   Записывает в bInUse значение false
765   Записывает в NumPoints значение 0
766   Записывает в NumVisiblePoints значение 0
767   Вызывает Data.Empty()
770 Записывает в bRenderDataDirty значение true
772 Если (bRecursive)
774   Цикл — for (int32 i = 0; i < Children.Num(); i++)
776     Вызывает Children[i]->Empty(true)
```

<a id="sym-199225"></a>

## FLidarPointCloudOctreeNode::GetMaxDepth

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 781 · function

```
uint32 FLidarPointCloudOctreeNode::GetMaxDepth() const
```

AST · строки 781–791

```
783 Объявляет — uint32 MaxDepth = Depth;
785 Перебор — for (FLidarPointCloudOctreeNode* Child : Children)
787   Записывает в MaxDepth значение FMath::Max(MaxDepth, Child->GetMaxDepth())
790 Возвращает MaxDepth
```

<a id="sym-199226"></a>

## FLidarPointCloudOctreeNode::GetAllocatedSize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 793 · function

```
int64 FLidarPointCloudOctreeNode::GetAllocatedSize(bool bRecursive,bool bIncludeBulkData) const
```

AST · строки 793–813

```
795 Объявляет — int64 Size = sizeof(FLidarPointCloudOctreeNode);
797 Обновляет Size операцией += с Children.GetAllocatedSize()
799 Если (bIncludeBulkData)
801   Обновляет Size операцией += с sizeof(FLidarPointCloudPoint) * GetNumPoints()
804 Если (bRecursive)
806   Перебор — for (FLidarPointCloudOctreeNode* Child : Children)
808     Обновляет Size операцией += с Child->GetAllocatedSize(true, bIncludeBulkData)
812 Возвращает Size
```

<a id="sym-199227"></a>

## FLidarPointCloudOctreeNode::ReleaseData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 815 · function

```
void FLidarPointCloudOctreeNode::ReleaseData(bool bForce)
```

AST с фрагментами · строки 815–836

```
818 Если ((bCanReleaseData #if WITH_EDITOR && !bHasSelection #endif ) || bForce)
824   Записывает в bHasDataPending значение false
825   Записывает в bCanReleaseData значение true
827   Если (bHasData)
829     Записывает в bHasData значение false
830     Записывает в bInUse значение false
831     Вызывает Data.Empty()
835 Вызывает ReleaseDataCache()
```

<a id="sym-199228"></a>

## FLidarPointCloudOctreeNode::ReleaseDataCache

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 838 · function

```
void FLidarPointCloudOctreeNode::ReleaseDataCache()
```

AST · строки 838–865

```
840 Если (VertexFactory.IsValid() || DataCache.IsValid())
842   Вызывает ENQUEUE_RENDER_COMMAND(LidarPointCloudOctreeNode_ReleaseDataCache)([ DataCache = DataCache, VertexFactory = VertexFactory, RayTracingGeometry = RayTracingGeometry](FRHICommandListImmediate& RHICmdList) { if (DataCache.IsValid()) { DataCache->ReleaseResource(); } if (VertexFactory.IsValid()) { VertexFactory->ReleaseResource(); } if(RayTracingGeometry.IsValid()) { RayTracingGeometry->ReleaseResource(); } })
861   Вызывает DataCache.Reset()
862   Вызывает VertexFactory.Reset()
863   Вызывает RayTracingGeometry.Reset()
```

<a id="sym-199229"></a>

## FLidarPointCloudOctreeNode::ReleaseDataCache::__anond86bac2c0102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 844 · function

```
FLidarPointCloudOctreeNode::ReleaseDataCache::__anond86bac2c0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 844–859

```
842 Захват лямбды — [ DataCache = DataCache, VertexFactory = VertexFactory, RayTracingGeometry = RayTracingGeometry]
845 Если (DataCache.IsValid())
847   Вызывает DataCache->ReleaseResource()
850 Если (VertexFactory.IsValid())
852   Вызывает VertexFactory->ReleaseResource()
855 Если (RayTracingGeometry.IsValid())
857   Вызывает RayTracingGeometry->ReleaseResource()
```

<a id="sym-199230"></a>

## FLidarPointCloudOctreeNode::AddPointCount

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 867 · function

```
void FLidarPointCloudOctreeNode::AddPointCount(int32 PointCount)
```

AST · строки 867–871

```
869 Вызывает Tree->PointCount[Depth].Add(PointCount)
870 Обновляет NumVisiblePoints операцией += с PointCount
```

<a id="sym-199231"></a>

## FLidarPointCloudOctreeNode::SortVisiblePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 873 · function

```
void FLidarPointCloudOctreeNode::SortVisiblePoints()
```

AST · строки 873–882

```
875 Объявляет — TArrayView<FLidarPointCloudPoint> Points(GetData(), Data.Num());
876 Вызывает Algo::Sort(Points, [](const FLidarPointCloudPoint& A, const FLidarPointCloudPoint& B) { return A.bVisible > B.bVisible; })
880 Записывает в bCanReleaseData значение false
881 Записывает в bRenderDataDirty значение true
```

<a id="sym-199232"></a>

## FLidarPointCloudOctreeNode::SortVisiblePoints::__anond86bac2c0202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 877 · function

```
FLidarPointCloudOctreeNode::SortVisiblePoints::__anond86bac2c0202(const FLidarPointCloudPoint& A, const FLidarPointCloudPoint& B)
```

Лямбда AST · строки 877–879

```
876 Захват лямбды — []
878 Возвращает A.bVisible > B.bVisible
```

<a id="sym-199233"></a>

## FLidarPointCloudOctree::FLidarPointCloudOctree

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 886 · function

```
FLidarPointCloudOctree::FLidarPointCloudOctree(ULidarPointCloud * Owner)
```

AST · строки 886–903

```
887 Инициализирует — : Root(new FLidarPointCloudOctreeNode(nullptr, 0)) , Owner(Owner) #if WITH_EDITOR , SavingBulkData(this) #endif , bStreamingBusy(false) , bIsFullyLoaded(false)
895 Вызывает PointCount.AddDefaulted(MaxNodeDepth + 1)
896 Вызывает NodeCount.AddDefaulted(MaxNodeDepth + 1)
897 Вызывает SharedData.AddDefaulted(MaxNodeDepth + 1)
900 Вызывает NodeCount[0].Increment()
902 Записывает в Root->Tree значение this
```

<a id="sym-199234"></a>

## FLidarPointCloudOctree::~FLidarPointCloudOctree

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 905 · function

```
FLidarPointCloudOctree::~FLidarPointCloudOctree()
```

Передаёт управление Empty с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 905–908

```
907 Вызывает Empty(true)
```

<a id="sym-199235"></a>

## FLidarPointCloudOctree::GetNumLODs

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 910 · function

```
int32 FLidarPointCloudOctree::GetNumLODs() const
```

AST · строки 910–923

```
912 Объявляет — int32 LODCount = 0;
914 Цикл — for (; LODCount < NodeCount.Num(); LODCount++)
916   Если (NodeCount[LODCount].GetValue() == 0)
918     Выходит из ближайшего цикла или switch — break;
922 Возвращает LODCount
```

<a id="sym-199236"></a>

## FLidarPointCloudOctree::RefreshBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 925 · function

```
void FLidarPointCloudOctree::RefreshBounds()
```

AST · строки 925–951

```
927 Объявляет — FBox Bounds(EForceInit::ForceInit);
930 Вызывает ITERATE_NODES_CONST({ FOR_RO(Point, CurrentNode) { Bounds += (FVector)Point->Location; } }, true)
932 Записывает в Extent значение (FVector3f)Bounds.GetExtent()
933 Объявляет — const FVector3f Offset = (FVector3f)Bounds.GetCenter();
935 Если (!Offset.IsNearlyZero(0.1f))
937   Обновляет Owner->LocationOffset операцией += с (FVector)Offset
938   Обновляет Owner->OriginalCoordinates операцией += с (FVector)Offset
941   Вызывает ITERATE_NODES( { CurrentNode->Center -= Offset; FOR(Point, CurrentNode) { Point->Location -= Offset; } }, true)
```

<a id="sym-199237"></a>

## FLidarPointCloudOctree::GetNumPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 953 · function

```
int64 FLidarPointCloudOctree::GetNumPoints() const
```

AST · строки 953–972

```
955 Объявляет — int64 TotalPointCount = 0;
957 Цикл — for (int32 i = 0; i < PointCount.Num(); i++)
959   Объявляет — int64 NumPoints = PointCount[i].GetValue();
961   Если (NumPoints > 0)
963     Обновляет TotalPointCount операцией += с NumPoints
965   Иначе
967     Выходит из ближайшего цикла или switch — break;
971 Возвращает TotalPointCount
```

<a id="sym-199238"></a>

## FLidarPointCloudOctree::GetNumVisiblePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 974 · function

```
int64 FLidarPointCloudOctree::GetNumVisiblePoints() const
```

AST · строки 974–981

```
976 Объявляет — int64 NumVisiblePoints = 0;
978 Вызывает ITERATE_NODES_CONST({ NumVisiblePoints += CurrentNode->GetNumVisiblePoints(); }, true)
980 Возвращает NumVisiblePoints
```

<a id="sym-199239"></a>

## FLidarPointCloudOctree::GetNumNodes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 983 · function

```
int32 FLidarPointCloudOctree::GetNumNodes() const
```

AST · строки 983–1001

```
985 Объявляет — int32 TotalNodeCount = 0;
987 Цикл — for (int32 i = 0; i < NodeCount.Num(); i++)
989   Объявляет — int32 NumNodes = NodeCount[i].GetValue();
990   Если (NumNodes > 0)
992     Обновляет TotalNodeCount операцией += с NumNodes
994   Иначе
996     Выходит из ближайшего цикла или switch — break;
1000 Возвращает TotalNodeCount
```

<a id="sym-199240"></a>

## FLidarPointCloudOctree::GetAllocatedSize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1003 · function

```
int64 FLidarPointCloudOctree::GetAllocatedSize() const
```

AST · строки 1003–1012

```
1005 Если (PreviousPointCount != GetNumPoints() || PreviousNodeCount != GetNumNodes())
1007   Объявляет — FLidarPointCloudOctree* mutable_this = const_cast<FLidarPointCloudOctree*>(this);
1008   Вызывает mutable_this->RefreshAllocatedSize()
1011 Возвращает PreviousAllocatedSize
```

<a id="sym-199241"></a>

## FLidarPointCloudOctree::GetAllocatedStructureSize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1014 · function

```
int64 FLidarPointCloudOctree::GetAllocatedStructureSize() const
```

AST · строки 1014–1023

```
1016 Если (PreviousPointCount != GetNumPoints() || PreviousNodeCount != GetNumNodes())
1018   Объявляет — FLidarPointCloudOctree* mutable_this = const_cast<FLidarPointCloudOctree*>(this);
1019   Вызывает mutable_this->RefreshAllocatedSize()
1022 Возвращает PreviousAllocatedStructureSize
```

<a id="sym-199242"></a>

## FLidarPointCloudOctree::GetEstimatedPointSpacing

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1025 · function

```
float FLidarPointCloudOctree::GetEstimatedPointSpacing() const
```

AST · строки 1025–1036

```
1027 Объявляет — float Spacing = 0;
1028 Объявляет — const int64 TotalPointCount = GetNumPoints();
1030 Цикл — for (int32 i = 0; i < PointCount.Num(); ++i)
1032   Обновляет Spacing операцией += с SharedData[i].GridSize * PointCount[i].GetValue() / TotalPointCount
1035 Возвращает Spacing
```

<a id="sym-199243"></a>

## FLidarPointCloudOctree::BuildCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1038 · function

```
void FLidarPointCloudOctree::BuildCollision(const float & Accuracy,const bool & bVisibleOnly)
```

Передаёт управление LidarPointCloudMeshing::BuildCollisionMesh с аргументами this, Accuracy, &CollisionMesh. Сам вызов записан как отдельная инструкция.

AST · строки 1038–1041

```
1040 Вызывает LidarPointCloudMeshing::BuildCollisionMesh(this, Accuracy, &CollisionMesh)
```

<a id="sym-199244"></a>

## FLidarPointCloudOctree::RemoveCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1043 · function

```
void FLidarPointCloudOctree::RemoveCollision()
```

AST · строки 1043–1049

```
1045 Объявляет — FScopeLock Lock(&DataLock);
1047 Вызывает CollisionMesh.~FTriMeshCollisionData()
1048 Операция — new (&CollisionMesh) FTriMeshCollisionData()
```

<a id="sym-199245"></a>

## FLidarPointCloudOctree::BuildStaticMeshBuffers

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1051 · function

```
void FLidarPointCloudOctree::BuildStaticMeshBuffers(float CellSize,LidarPointCloudMeshing::FMeshBuffers * OutMeshBuffers,const FTransform & Transform)
```

AST · строки 1051–1059

```
1053 Если (CellSize == 0)
1055   Записывает в CellSize значение GetEstimatedPointSpacing() * 1.1f
1058 Вызывает LidarPointCloudMeshing::BuildStaticMeshBuffers(this, CellSize, false, OutMeshBuffers, Transform)
```

<a id="sym-199246"></a>

## FLidarPointCloudOctree::GetPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1061 · function

```
void FLidarPointCloudOctree::GetPoints(TArray<FLidarPointCloudPoint * > & SelectedPoints,int64 StartIndex,int64 Count)
```

Передаёт управление GetPoints_Internal с аргументами SelectedPoints, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 1061–1064

```
1063 Вызывает GetPoints_Internal(SelectedPoints, StartIndex, Count)
```

<a id="sym-199247"></a>

## FLidarPointCloudOctree::GetPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1066 · function

```
void FLidarPointCloudOctree::GetPoints(TArray64<FLidarPointCloudPoint * > & SelectedPoints,int64 StartIndex,int64 Count)
```

Передаёт управление GetPoints_Internal с аргументами SelectedPoints, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 1066–1069

```
1068 Вызывает GetPoints_Internal(SelectedPoints, StartIndex, Count)
```

<a id="sym-199248"></a>

## FLidarPointCloudOctree::GetPoints_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1072 · function

```
void FLidarPointCloudOctree::GetPoints_Internal(TArray<FLidarPointCloudPoint *,T> & Points,int64 StartIndex,int64 Count)
```

AST · строки 1072–1145

```
1074 Вызывает check(StartIndex >= 0 && StartIndex < GetNumPoints())
1076 Если (Count < 0)
1078   Записывает в Count значение GetNumPoints()
1081 Записывает в Count значение FMath::Min(Count, GetNumPoints() - StartIndex)
1083 Вызывает Points.Empty(Count)
1085 Объявляет — FScopeLock Lock(&DataLock);
1087 Вызывает ITERATE_NODES( { // If no data is required, quit if (Count == 0) { return; } // Should this node's points be injected? if (StartIndex < CurrentNode->GetNumPoints()) { // If the index is at 0 and the requested count is at least the size of this node, append whole arrays if (StartIndex == 0 && Count >= CurrentNode->GetNumPoints()) { // Expand the array int64 Offset = Points.Num(); Points.AddUninitialized(CurrentNode->GetNumPoints()); FLidarPointCloudPoint** Dest = Points.GetData() + Offset; // Assign pointers to the data FOR(Point, CurrentNode) { *Dest++ = Point; } Count -= CurrentNode->GetNumPoints(); } // ... otherwise iterate over needed data else { int64 NumPointsToCopy = FMath::Max(0LL, FMath::Min((int64)CurrentNode->GetNumPoints(), Count + StartIndex) - StartIndex); if (NumPointsToCopy > 0) { // Expand the array int64 Offset = Points.Num(); Points.AddUninitialized(NumPointsToCopy); // Setup pointers FLidarPointCloudPoint* Src = CurrentNode->GetData() + StartIndex; FLidarPointCloudPoint** Dest = Points.GetData() + Offset; // Assign source pointers to the destination for (int64 i = 0; i < NumPointsToCopy; i++) { *Dest++ = Src++; } StartIndex = FMath::Max(0LL, StartIndex - NumPointsToCopy); Count -= NumPointsToCopy; } } } // ... or skipped completely? else { StartIndex -= CurrentNode->GetNumPoints(); } }, true)
```

<a id="sym-199249"></a>

## FLidarPointCloudOctree::GetPointsInSphere_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1148 · function

```
void FLidarPointCloudOctree::GetPointsInSphere_Internal(TArray<FLidarPointCloudPoint *,T> & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly)
```

AST · строки 1148–1152

```
1150 Вызывает SelectedPoints.Reset()
1151 Вызывает PROCESS_IN_SPHERE({ SelectedPoints.Add(Point); })
```

<a id="sym-199250"></a>

## FLidarPointCloudOctree::GetPointsInBox_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1155 · function

```
void FLidarPointCloudOctree::GetPointsInBox_Internal(TArray<FLidarPointCloudPoint *,T> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 1155–1159

```
1157 Вызывает SelectedPoints.Reset()
1158 Вызывает PROCESS_IN_BOX({ SelectedPoints.Add(Point); })
```

<a id="sym-199251"></a>

## FLidarPointCloudOctree::GetPointsInBox_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1162 · function

```
void FLidarPointCloudOctree::GetPointsInBox_Internal(TArray<const FLidarPointCloudPoint *,T> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly) const
```

AST · строки 1162–1166

```
1164 Вызывает SelectedPoints.Reset()
1165 Вызывает PROCESS_IN_BOX_CONST({ SelectedPoints.Add(Point); })
```

<a id="sym-199252"></a>

## FLidarPointCloudOctree::GetPointsInConvexVolume_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1169 · function

```
void FLidarPointCloudOctree::GetPointsInConvexVolume_Internal(TArray<FLidarPointCloudPoint *,T> & SelectedPoints,const FConvexVolume & ConvexVolume,const bool & bVisibleOnly)
```

AST · строки 1169–1173

```
1171 Вызывает SelectedPoints.Reset()
1172 Вызывает PROCESS_IN_CONVEX_VOLUME({ SelectedPoints.Add(Point); })
```

<a id="sym-199253"></a>

## FLidarPointCloudOctree::GetPointsAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1176 · function

```
void FLidarPointCloudOctree::GetPointsAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & Points,const FTransform * LocalToWorld,int64 StartIndex,int64 Count) const
```

AST · строки 1176–1278

```
1179 Если (GetNumPoints() == 0)
1181   Завершает вызов без значения
1185 Вызывает check(StartIndex >= 0 && StartIndex < GetNumPoints())
1187 Если (Count < 0)
1189   Записывает в Count значение GetNumPoints()
1192 Записывает в Count значение FMath::Min(Count, GetNumPoints() - StartIndex)
1195 Вызывает check(Count <= INT32_MAX)
1197 Вызывает Points.Empty(Count)
1199 Объявляет — FScopeLock Lock(&DataLock);
1201 Если (LocalToWorld)
1203   Объявляет — const FTransform3f Transform = (FTransform3f)*LocalToWorld;
1204   Вызывает ITERATE_NODES_CONST({ // If no data is required, quit if (Count == 0) { return; } // Should this node's points be injected? if (StartIndex < CurrentNode->GetNumPoints()) { const int32 NumPointsToCopy = FMath::Max(0LL, FMath::Min((int64)CurrentNode->GetNumPoints(), Count + StartIndex) - StartIndex); if (NumPointsToCopy > 0) { for (FLidarPointCloudPoint* Point = CurrentNode->GetData() + StartIndex, *DataEnd = Point + StartIndex + NumPointsToCopy; Point != DataEnd; ++Point) { Points.Add(Point->Transform(Transform)); } StartIndex = FMath::Max(0LL, StartIndex - NumPointsToCopy); Count -= NumPointsToCopy; } } // ... or skipped completely? else { StartIndex -= CurrentNode->GetNumPoints(); } }, true)
1233 Иначе
1235   Вызывает ITERATE_NODES_CONST({ // If no data is required, quit if (Count == 0) { return; } // Should this node's points be injected? if (StartIndex < CurrentNode->GetNumPoints()) { // If the index is at 0 and the requested count is at least the size of this node, append whole arrays if (StartIndex == 0 && Count >= CurrentNode->GetNumPoints()) { Points.Append(CurrentNode->GetData(), CurrentNode->GetNumPoints()); Count -= CurrentNode->GetNumPoints(); } // ... otherwise iterate over needed data else { int32 NumPointsToCopy = FMath::Max(0LL, FMath::Min((int64)CurrentNode->GetNumPoints(), Count + StartIndex) - StartIndex); if (NumPointsToCopy > 0) { int32 SrcOffset = StartIndex; int32 DestOffset = Points.Num(); // Expand the array Points.AddUninitialized(NumPointsToCopy); // Copy contents FMemory::Memcpy(Points.GetData() + DestOffset, CurrentNode->GetData() + SrcOffset, NumPointsToCopy * sizeof(FLidarPointCloudPoint)); StartIndex = FMath::Max(0LL, StartIndex - NumPointsToCopy); Count -= NumPointsToCopy; } } } // ... or skipped completely? else { StartIndex -= CurrentNode->GetNumPoints(); } }, true)
```

<a id="sym-199254"></a>

## FLidarPointCloudOctree::GetPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1280 · function

```
void FLidarPointCloudOctree::GetPointsInSphere(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInSphere_Internal с аргументами SelectedPoints, Sphere, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1280–1283

```
1282 Вызывает GetPointsInSphere_Internal(SelectedPoints, Sphere, bVisibleOnly)
```

<a id="sym-199255"></a>

## FLidarPointCloudOctree::GetPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1285 · function

```
void FLidarPointCloudOctree::GetPointsInSphere(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInSphere_Internal с аргументами SelectedPoints, Sphere, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1285–1288

```
1287 Вызывает GetPointsInSphere_Internal(SelectedPoints, Sphere, bVisibleOnly)
```

<a id="sym-199256"></a>

## FLidarPointCloudOctree::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1290 · function

```
void FLidarPointCloudOctree::GetPointsInBox(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInBox_Internal с аргументами SelectedPoints, Box, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1290–1293

```
1292 Вызывает GetPointsInBox_Internal(SelectedPoints, Box, bVisibleOnly)
```

<a id="sym-199257"></a>

## FLidarPointCloudOctree::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1295 · function

```
void FLidarPointCloudOctree::GetPointsInBox(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInBox_Internal с аргументами SelectedPoints, Box, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1295–1298

```
1297 Вызывает GetPointsInBox_Internal(SelectedPoints, Box, bVisibleOnly)
```

<a id="sym-199258"></a>

## FLidarPointCloudOctree::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1300 · function

```
void FLidarPointCloudOctree::GetPointsInBox(TArray64<const FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box,const bool & bVisibleOnly) const
```

Передаёт управление GetPointsInBox_Internal с аргументами SelectedPoints, Box, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1300–1303

```
1302 Вызывает GetPointsInBox_Internal(SelectedPoints, Box, bVisibleOnly)
```

<a id="sym-199259"></a>

## FLidarPointCloudOctree::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1305 · function

```
void FLidarPointCloudOctree::GetPointsInBox(TArray<const FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box,const bool & bVisibleOnly) const
```

Передаёт управление GetPointsInBox_Internal с аргументами SelectedPoints, Box, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1305–1308

```
1307 Вызывает GetPointsInBox_Internal(SelectedPoints, Box, bVisibleOnly)
```

<a id="sym-199260"></a>

## FLidarPointCloudOctree::GetPointsInConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1310 · function

```
void FLidarPointCloudOctree::GetPointsInConvexVolume(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & ConvexVolume,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInConvexVolume_Internal с аргументами SelectedPoints, ConvexVolume, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1310–1313

```
1312 Вызывает GetPointsInConvexVolume_Internal(SelectedPoints, ConvexVolume, bVisibleOnly)
```

<a id="sym-199261"></a>

## FLidarPointCloudOctree::GetPointsInConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1315 · function

```
void FLidarPointCloudOctree::GetPointsInConvexVolume(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & ConvexVolume,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInConvexVolume_Internal с аргументами SelectedPoints, ConvexVolume, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1315–1318

```
1317 Вызывает GetPointsInConvexVolume_Internal(SelectedPoints, ConvexVolume, bVisibleOnly)
```

<a id="sym-199262"></a>

## FLidarPointCloudOctree::GetPointsInFrustum

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1320 · function

```
void FLidarPointCloudOctree::GetPointsInFrustum(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & Frustum,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInConvexVolume_Internal с аргументами SelectedPoints, Frustum, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1320–1323

```
1322 Вызывает GetPointsInConvexVolume_Internal(SelectedPoints, Frustum, bVisibleOnly)
```

<a id="sym-199263"></a>

## FLidarPointCloudOctree::GetPointsInFrustum

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1325 · function

```
void FLidarPointCloudOctree::GetPointsInFrustum(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & Frustum,const bool & bVisibleOnly)
```

Передаёт управление GetPointsInConvexVolume_Internal с аргументами SelectedPoints, Frustum, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 1325–1328

```
1327 Вызывает GetPointsInConvexVolume_Internal(SelectedPoints, Frustum, bVisibleOnly)
```

<a id="sym-199264"></a>

## FLidarPointCloudOctree::GetPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1330 · function

```
void FLidarPointCloudOctree::GetPointsAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FTransform * LocalToWorld,int64 StartIndex,int64 Count) const
```

Передаёт управление GetPointsAsCopies_Internal с аргументами SelectedPoints, LocalToWorld, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 1330–1333

```
1332 Вызывает GetPointsAsCopies_Internal(SelectedPoints, LocalToWorld, StartIndex, Count)
```

<a id="sym-199265"></a>

## FLidarPointCloudOctree::GetPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1335 · function

```
void FLidarPointCloudOctree::GetPointsAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FTransform * LocalToWorld,int64 StartIndex,int64 Count) const
```

Передаёт управление GetPointsAsCopies_Internal с аргументами SelectedPoints, LocalToWorld, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 1335–1338

```
1337 Вызывает GetPointsAsCopies_Internal(SelectedPoints, LocalToWorld, StartIndex, Count)
```

<a id="sym-199266"></a>

## FLidarPointCloudOctree::GetPointsAsCopiesInBatches

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1340 · function

```
void FLidarPointCloudOctree::GetPointsAsCopiesInBatches(TFunction<void (TSharedPtr<TArray64<FLidarPointCloudPoint>>)> Action,const int64 & BatchSize,const bool & bVisibleOnly)
```

AST · строки 1340–1372

```
1342 Объявляет — TSharedPtr<TArray64<FLidarPointCloudPoint>> Points(new TArray64<FLidarPointCloudPoint>());
1343 Вызывает Points->Reserve(BatchSize)
1345 Объявляет — TQueue<FLidarPointCloudOctreeNode*> Nodes;
1346 Объявляет — FLidarPointCloudOctreeNode* CurrentNode = nullptr;
1347 Вызывает Nodes.Enqueue(Root)
1348 Цикл с условием — while (Nodes.Dequeue(CurrentNode))
1350   Вложенное определение — FOR_RO(Point, CurrentNode)
1360   Перебор — for (FLidarPointCloudOctreeNode* Child : CurrentNode->Children)
1362     Вызывает Nodes.Enqueue(Child)
1365   Вызывает CurrentNode->ReleaseData(false)
1368 Если (Points->Num() > 0)
1370   Вызывает Action(Points)
```

<a id="sym-199267"></a>

## FLidarPointCloudOctree::GetPointsInSphereAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1375 · function

```
void FLidarPointCloudOctree::GetPointsInSphereAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly,const FTransform * LocalToWorld) const
```

AST · строки 1375–1387

```
1377 Вызывает SelectedPoints.Reset()
1378 Если (LocalToWorld)
1380   Объявляет — const FTransform3f Transform = (FTransform3f)*LocalToWorld;
1381   Вызывает PROCESS_IN_SPHERE_CONST({ SelectedPoints.Add(Point->Transform(Transform)); })
1383 Иначе
1385   Вызывает PROCESS_IN_SPHERE_CONST({ SelectedPoints.Add(*Point); })
```

<a id="sym-199268"></a>

## FLidarPointCloudOctree::GetPointsInBoxAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1390 · function

```
void FLidarPointCloudOctree::GetPointsInBoxAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,const FTransform * LocalToWorld) const
```

AST · строки 1390–1402

```
1392 Вызывает SelectedPoints.Reset()
1393 Если (LocalToWorld)
1395   Объявляет — const FTransform3f Transform = (FTransform3f)*LocalToWorld;
1396   Вызывает PROCESS_IN_BOX_CONST({ SelectedPoints.Add(Point->Transform(Transform)); })
1398 Иначе
1400   Вызывает PROCESS_IN_BOX_CONST({ SelectedPoints.Add(*Point); })
```

<a id="sym-199269"></a>

## FLidarPointCloudOctree::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1404 · function

```
void FLidarPointCloudOctree::GetPointsInSphereAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly,const FTransform * LocalToWorld) const
```

Передаёт управление GetPointsInSphereAsCopies_Internal с аргументами SelectedPoints, Sphere, bVisibleOnly, LocalToWorld. Сам вызов записан как отдельная инструкция.

AST · строки 1404–1407

```
1406 Вызывает GetPointsInSphereAsCopies_Internal(SelectedPoints, Sphere, bVisibleOnly, LocalToWorld)
```

<a id="sym-199270"></a>

## FLidarPointCloudOctree::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1409 · function

```
void FLidarPointCloudOctree::GetPointsInSphereAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly,const FTransform * LocalToWorld) const
```

Передаёт управление GetPointsInSphereAsCopies_Internal с аргументами SelectedPoints, Sphere, bVisibleOnly, LocalToWorld. Сам вызов записан как отдельная инструкция.

AST · строки 1409–1412

```
1411 Вызывает GetPointsInSphereAsCopies_Internal(SelectedPoints, Sphere, bVisibleOnly, LocalToWorld)
```

<a id="sym-199271"></a>

## FLidarPointCloudOctree::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1414 · function

```
void FLidarPointCloudOctree::GetPointsInBoxAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,const FTransform * LocalToWorld) const
```

Передаёт управление GetPointsInBoxAsCopies_Internal с аргументами SelectedPoints, Box, bVisibleOnly, LocalToWorld. Сам вызов записан как отдельная инструкция.

AST · строки 1414–1417

```
1416 Вызывает GetPointsInBoxAsCopies_Internal(SelectedPoints, Box, bVisibleOnly, LocalToWorld)
```

<a id="sym-199272"></a>

## FLidarPointCloudOctree::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1419 · function

```
void FLidarPointCloudOctree::GetPointsInBoxAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,const FTransform * LocalToWorld) const
```

Передаёт управление GetPointsInBoxAsCopies_Internal с аргументами SelectedPoints, Box, bVisibleOnly, LocalToWorld. Сам вызов записан как отдельная инструкция.

AST · строки 1419–1422

```
1421 Вызывает GetPointsInBoxAsCopies_Internal(SelectedPoints, Box, bVisibleOnly, LocalToWorld)
```

<a id="sym-199273"></a>

## FLidarPointCloudOctree::RaycastSingle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1424 · function

```
FLidarPointCloudPoint * FLidarPointCloudOctree::RaycastSingle(const FLidarPointCloudRay & Ray,const float & Radius,const bool & bVisibleOnly)
```

AST · строки 1424–1428

```
1426 Вызывает PROCESS_BY_RAY({ return Point; })
1427 Возвращает nullptr
```

<a id="sym-199274"></a>

## FLidarPointCloudOctree::RaycastMulti

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1430 · function

```
bool FLidarPointCloudOctree::RaycastMulti(const FLidarPointCloudRay & Ray,const float & Radius,const bool & bVisibleOnly,TArray<FLidarPointCloudPoint * > & OutHits)
```

AST · строки 1430–1435

```
1432 Вызывает OutHits.Reset()
1433 Вызывает PROCESS_BY_RAY({ OutHits.Add(Point); })
1434 Возвращает OutHits.Num() > 0
```

<a id="sym-199275"></a>

## FLidarPointCloudOctree::RaycastMulti

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1437 · function

```
bool FLidarPointCloudOctree::RaycastMulti(const FLidarPointCloudRay & Ray,const float & Radius,const bool & bVisibleOnly,const FTransform * LocalToWorld,TArray<FLidarPointCloudPoint> & OutHits)
```

AST · строки 1437–1450

```
1439 Вызывает OutHits.Reset()
1440 Если (LocalToWorld)
1442   Объявляет — const FTransform3f Transform = (FTransform3f)*LocalToWorld;
1443   Вызывает PROCESS_BY_RAY_CONST({ OutHits.Add(Point->Transform(Transform)); })
1445 Иначе
1447   Вызывает PROCESS_BY_RAY_CONST({ OutHits.Add(*Point); })
1449 Возвращает OutHits.Num() > 0
```

<a id="sym-199276"></a>

## FLidarPointCloudOctree::HasPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1452 · function

```
bool FLidarPointCloudOctree::HasPointsInSphere(const FSphere & Sphere,const bool & bVisibleOnly) const
```

AST · строки 1452–1456

```
1454 Вызывает PROCESS_IN_SPHERE_CONST({ return true; })
1455 Возвращает false
```

<a id="sym-199277"></a>

## FLidarPointCloudOctree::HasPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1458 · function

```
bool FLidarPointCloudOctree::HasPointsInBox(const FBox & Box,const bool & bVisibleOnly) const
```

AST · строки 1458–1462

```
1460 Вызывает PROCESS_IN_BOX_CONST({ return true; })
1461 Возвращает false
```

<a id="sym-199278"></a>

## FLidarPointCloudOctree::HasPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1464 · function

```
bool FLidarPointCloudOctree::HasPointsByRay(const FLidarPointCloudRay & Ray,const float & Radius,const bool & bVisibleOnly) const
```

AST · строки 1464–1468

```
1466 Вызывает PROCESS_BY_RAY_CONST({ return true; })
1467 Возвращает false
```

<a id="sym-199279"></a>

## FLidarPointCloudOctree::SetVisibilityOfPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1470 · function

```
void FLidarPointCloudOctree::SetVisibilityOfPointsInSphere(const bool & bNewVisibility,const FSphere & Sphere)
```

AST · строки 1470–1519

```
1473 Объявляет — const FBox Box(Sphere.Center - FVector(Sphere.W), Sphere.Center + FVector(Sphere.W));
1474 Объявляет — const float RadiusSq = Sphere.W * Sphere.W;
1476 Вызывает ITERATE_NODES({ // Skip node if it already has all points set to the required visibility state bool bSkipNode = (CurrentNode->NumVisiblePoints == CurrentNode->GetNumPoints() && bNewVisibility) || (CurrentNode->NumVisiblePoints == 0 && !bNewVisibility); if (!bSkipNode) { CurrentNode->NumVisiblePoints = 0; // If node fully inside the radius - do not check individual points if (CurrentNode->GetSphereBounds().IsInside(Sphere)) { FOR(Point, CurrentNode) { Point->bVisible = bNewVisibility; } if (bNewVisibility) { CurrentNode->NumVisiblePoints = CurrentNode->GetNumPoints(); } } else { FOR(Point, CurrentNode) { if (Point->bVisible != bNewVisibility && POINT_IN_SPHERE) { Point->bVisible = bNewVisibility; } if (Point->bVisible) { ++CurrentNode->NumVisiblePoints; } } } CurrentNode->bVisibilityDirty = false; // Sort points to speed up rendering CurrentNode->SortVisiblePoints(); CurrentNode->bRenderDataDirty = true; } }, NODE_IN_BOX)
```

<a id="sym-199280"></a>

## FLidarPointCloudOctree::SetVisibilityOfPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1521 · function

```
void FLidarPointCloudOctree::SetVisibilityOfPointsInBox(const bool & bNewVisibility,const FBox & Box)
```

AST · строки 1521–1566

```
1523 Вызывает ITERATE_NODES({ // Skip node if it already has all points set to the required visibility state bool bSkipNode = (CurrentNode->NumVisiblePoints == CurrentNode->GetNumPoints() && bNewVisibility) || (CurrentNode->NumVisiblePoints == 0 && !bNewVisibility); if (!bSkipNode) { CurrentNode->NumVisiblePoints = 0; // If node fully inside the radius - do not check individual points if (Box.IsInsideOrOn((FVector)(CurrentNode->Center - SharedData[CurrentNode->Depth].Extent)) && Box.IsInsideOrOn((FVector)(CurrentNode->Center + SharedData[CurrentNode->Depth].Extent))) { FOR(Point, CurrentNode) { Point->bVisible = bNewVisibility; } if (bNewVisibility) { CurrentNode->NumVisiblePoints = CurrentNode->GetNumPoints(); } } else { FOR(Point, CurrentNode) { if (Point->bVisible != bNewVisibility && POINT_IN_BOX) { Point->bVisible = bNewVisibility; } if (Point->bVisible) { ++CurrentNode->NumVisiblePoints; } } } CurrentNode->bVisibilityDirty = false; // Sort points to speed up rendering CurrentNode->SortVisiblePoints(); CurrentNode->bRenderDataDirty = true; } }, NODE_IN_BOX)
```

<a id="sym-199281"></a>

## FLidarPointCloudOctree::SetVisibilityOfFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1568 · function

```
void FLidarPointCloudOctree::SetVisibilityOfFirstPointByRay(const bool & bNewVisibility,const FLidarPointCloudRay & Ray,const float & Radius)
```

AST · строки 1568–1615

```
1570 Объявляет — bool bPointProcessed = false;
1571 Объявляет — const float RadiusSq = Radius * Radius;
1572 Вызывает ITERATE_NODES({ // Skip node if it already has all points set to the required visibility state bool bSkipNode = (CurrentNode->NumVisiblePoints == CurrentNode->GetNumPoints() && bNewVisibility) || (CurrentNode->NumVisiblePoints == 0 && !bNewVisibility); if (!bSkipNode && Ray.Intersects(CurrentNode->GetBounds())) { CurrentNode->NumVisiblePoints = 0; FOR(Point, CurrentNode) { if (Point->bVisible != bNewVisibility && POINT_BY_RAY) { Point->bVisible = bNewVisibility; bPointProcessed = true; } if (Point->bVisible) { ++CurrentNode->NumVisiblePoints; } if (bPointProcessed) { break; } } CurrentNode->bVisibilityDirty = false; // Sort points to speed up rendering CurrentNode->SortVisiblePoints(); CurrentNode->bRenderDataDirty = true; if (bPointProcessed) { return; } for (FLidarPointCloudOctreeNode*& Child : CurrentNode->Children) { Nodes.Enqueue(Child); } } }, false)
```

<a id="sym-199282"></a>

## FLidarPointCloudOctree::SetVisibilityOfPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1617 · function

```
void FLidarPointCloudOctree::SetVisibilityOfPointsByRay(const bool & bNewVisibility,const FLidarPointCloudRay & Ray,const float & Radius)
```

AST · строки 1617–1652

```
1619 Объявляет — const float RadiusSq = Radius * Radius;
1620 Вызывает ITERATE_NODES({ // Skip node if it already has all points set to the required visibility state bool bSkipNode = (CurrentNode->NumVisiblePoints == CurrentNode->GetNumPoints() && bNewVisibility) || (CurrentNode->NumVisiblePoints == 0 && !bNewVisibility); if (!bSkipNode && Ray.Intersects(CurrentNode->GetBounds())) { CurrentNode->NumVisiblePoints = 0; FOR(Point, CurrentNode) { if (Point->bVisible != bNewVisibility && POINT_BY_RAY) { Point->bVisible = bNewVisibility; } if (Point->bVisible) { ++CurrentNode->NumVisiblePoints; } } CurrentNode->bVisibilityDirty = false; // Sort points to speed up rendering CurrentNode->SortVisiblePoints(); CurrentNode->bRenderDataDirty = true; for (FLidarPointCloudOctreeNode*& Child : CurrentNode->Children) { Nodes.Enqueue(Child); } } }, false)
```

<a id="sym-199283"></a>

## FLidarPointCloudOctree::HideAll

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1654 · function

```
void FLidarPointCloudOctree::HideAll()
```

AST · строки 1654–1669

```
1656 Вызывает ITERATE_NODES({ if (CurrentNode->NumVisiblePoints > 0) { FOR(Point, CurrentNode) { Point->bVisible = false; } CurrentNode->NumVisiblePoints = 0; CurrentNode->bVisibilityDirty = false; CurrentNode->bRenderDataDirty = true; } }, true)
```

<a id="sym-199284"></a>

## FLidarPointCloudOctree::UnhideAll

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1671 · function

```
void FLidarPointCloudOctree::UnhideAll()
```

AST · строки 1671–1686

```
1673 Вызывает ITERATE_NODES({ if (CurrentNode->NumVisiblePoints != CurrentNode->GetNumPoints()) { FOR(Point, CurrentNode) { Point->bVisible = true; } CurrentNode->NumVisiblePoints = CurrentNode->GetNumPoints(); CurrentNode->bVisibilityDirty = false; CurrentNode->bRenderDataDirty = true; } }, true)
```

<a id="sym-199285"></a>

## FLidarPointCloudOctree::ExecuteActionOnAllPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1688 · function

```
void FLidarPointCloudOctree::ExecuteActionOnAllPoints(TFunction<void (FLidarPointCloudPoint *)> Action,const bool & bVisibleOnly)
```

AST · строки 1688–1691

```
1690 Вызывает PROCESS_ALL_EX({ Action(Point); }, { CurrentNode->bRenderDataDirty = true; })
```

<a id="sym-199286"></a>

## FLidarPointCloudOctree::ExecuteActionOnPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1693 · function

```
void FLidarPointCloudOctree::ExecuteActionOnPointsInSphere(TFunction<void (FLidarPointCloudPoint *)> Action,const FSphere & Sphere,const bool & bVisibleOnly)
```

AST · строки 1693–1696

```
1695 Вызывает PROCESS_IN_SPHERE_EX({ Action(Point); }, { CurrentNode->bRenderDataDirty = true; })
```

<a id="sym-199287"></a>

## FLidarPointCloudOctree::ExecuteActionOnPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1698 · function

```
void FLidarPointCloudOctree::ExecuteActionOnPointsInBox(TFunction<void (FLidarPointCloudPoint *)> Action,const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 1698–1701

```
1700 Вызывает PROCESS_IN_BOX_EX({ Action(Point); }, { CurrentNode->bRenderDataDirty = true; })
```

<a id="sym-199288"></a>

## FLidarPointCloudOctree::ExecuteActionOnFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1703 · function

```
void FLidarPointCloudOctree::ExecuteActionOnFirstPointByRay(TFunction<void (FLidarPointCloudPoint *)> Action,const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly)
```

AST · строки 1703–1710

```
1705 Вызывает PROCESS_BY_RAY({ Action(Point); CurrentNode->bRenderDataDirty = true; return; })
```

<a id="sym-199289"></a>

## FLidarPointCloudOctree::ExecuteActionOnPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1712 · function

```
void FLidarPointCloudOctree::ExecuteActionOnPointsByRay(TFunction<void (FLidarPointCloudPoint *)> Action,const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly)
```

AST · строки 1712–1715

```
1714 Вызывает PROCESS_BY_RAY_EX({ Action(Point); }, { CurrentNode->bRenderDataDirty = true; })
```

<a id="sym-199290"></a>

## FLidarPointCloudOctree::ApplyColorToAllPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1717 · function

```
void FLidarPointCloudOctree::ApplyColorToAllPoints(const FColor & NewColor,const bool & bVisibleOnly)
```

Передаёт управление PROCESS_ALL_EX с аргументами { Point->Color = NewColor; }, { CurrentNode->bRenderDataDirty = true; }. Сам вызов записан как отдельная инструкция.

AST · строки 1717–1720

```
1719 Вызывает PROCESS_ALL_EX({ Point->Color = NewColor; }, { CurrentNode->bRenderDataDirty = true; })
```

<a id="sym-199291"></a>

## FLidarPointCloudOctree::ApplyColorToPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1722 · function

```
void FLidarPointCloudOctree::ApplyColorToPointsInSphere(const FColor & NewColor,const FSphere & Sphere,const bool & bVisibleOnly)
```

Передаёт управление PROCESS_IN_SPHERE_EX с аргументами { Point->Color = NewColor; }, { CurrentNode->bRenderDataDirty = true; }. Сам вызов записан как отдельная инструкция.

AST · строки 1722–1725

```
1724 Вызывает PROCESS_IN_SPHERE_EX({ Point->Color = NewColor; }, { CurrentNode->bRenderDataDirty = true; })
```

<a id="sym-199292"></a>

## FLidarPointCloudOctree::ApplyColorToPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1727 · function

```
void FLidarPointCloudOctree::ApplyColorToPointsInBox(const FColor & NewColor,const FBox & Box,const bool & bVisibleOnly)
```

Передаёт управление PROCESS_IN_BOX_EX с аргументами { Point->Color = NewColor; }, { CurrentNode->bRenderDataDirty = true; }. Сам вызов записан как отдельная инструкция.

AST · строки 1727–1730

```
1729 Вызывает PROCESS_IN_BOX_EX({ Point->Color = NewColor; }, { CurrentNode->bRenderDataDirty = true; })
```

<a id="sym-199293"></a>

## FLidarPointCloudOctree::ApplyColorToFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1732 · function

```
void FLidarPointCloudOctree::ApplyColorToFirstPointByRay(const FColor & NewColor,const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly)
```

Передаёт управление PROCESS_BY_RAY с аргументами { Point->Color = NewColor; CurrentNode->bRenderDataDirty = true; return; }. Сам вызов записан как отдельная инструкция.

AST · строки 1732–1739

```
1734 Вызывает PROCESS_BY_RAY({ Point->Color = NewColor; CurrentNode->bRenderDataDirty = true; return; })
```

<a id="sym-199294"></a>

## FLidarPointCloudOctree::ApplyColorToPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1741 · function

```
void FLidarPointCloudOctree::ApplyColorToPointsByRay(const FColor & NewColor,const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly)
```

Передаёт управление PROCESS_BY_RAY_EX с аргументами { Point->Color = NewColor; }, { CurrentNode->bRenderDataDirty = true; }. Сам вызов записан как отдельная инструкция.

AST · строки 1741–1744

```
1743 Вызывает PROCESS_BY_RAY_EX({ Point->Color = NewColor; }, { CurrentNode->bRenderDataDirty = true; })
```

<a id="sym-199295"></a>

## FLidarPointCloudOctree::MarkPointVisibilityDirty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1746 · function

```
void FLidarPointCloudOctree::MarkPointVisibilityDirty()
```

Передаёт управление ITERATE_NODES с аргументами  { CurrentNode->bVisibilityDirty = true; CurrentNode->bRenderDataDirty = true; }, true. Сам вызов записан как отдельная инструкция.

AST · строки 1746–1753

```
1748 Вызывает ITERATE_NODES( { CurrentNode->bVisibilityDirty = true; CurrentNode->bRenderDataDirty = true; }, true)
```

<a id="sym-199296"></a>

## FLidarPointCloudOctree::MarkRenderDataDirty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1755 · function

```
void FLidarPointCloudOctree::MarkRenderDataDirty()
```

Передаёт управление ITERATE_NODES с аргументами { CurrentNode->bRenderDataDirty = true; }, true. Сам вызов записан как отдельная инструкция.

AST · строки 1755–1758

```
1757 Вызывает ITERATE_NODES({ CurrentNode->bRenderDataDirty = true; }, true)
```

<a id="sym-199297"></a>

## FLidarPointCloudOctree::MarkRenderDataInSphereDirty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1760 · function

```
void FLidarPointCloudOctree::MarkRenderDataInSphereDirty(const FSphere & Sphere)
```

AST · строки 1760–1764

```
1762 Объявляет — const FBox Box(Sphere.Center - FVector(Sphere.W), Sphere.Center + FVector(Sphere.W));
1763 Вызывает ITERATE_NODES({ CurrentNode->bRenderDataDirty = true; }, NODE_IN_BOX)
```

<a id="sym-199298"></a>

## FLidarPointCloudOctree::MarkRenderDataInConvexVolumeDirty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1766 · function

```
void FLidarPointCloudOctree::MarkRenderDataInConvexVolumeDirty(const FConvexVolume & ConvexVolume)
```

Передаёт управление ITERATE_NODES с аргументами { CurrentNode->bRenderDataDirty = true; }, NODE_IN_CONVEX_VOLUME. Сам вызов записан как отдельная инструкция.

AST · строки 1766–1769

```
1768 Вызывает ITERATE_NODES({ CurrentNode->bRenderDataDirty = true; }, NODE_IN_CONVEX_VOLUME)
```

<a id="sym-199299"></a>

## FLidarPointCloudOctree::SelectByConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1772 · function

```
void FLidarPointCloudOctree::SelectByConvexVolume(const FConvexVolume & ConvexVolume,bool bAdditive,bool bVisibleOnly)
```

AST с фрагментами · строки 1772–1805

```
1774 Вызывает ITERATE_NODES( { // This will be used to determine if the payload should be released once convex check is complete const bool bHadData = CurrentNode->bHasData; bool bModified = false; // Proactively flag as selected to avoid async release of the node's data
		const bool bHadSelection = CurrentNode->bHasSelection;
		CurrentNode->bHasSelection = true;

		PROCESS_IN_CONVEX_VOLUME_BODY(
		{
			bModified = true;
			Point->bSelected = bAdditive;
		}, _RO)

		if(bModified)
		{
			CurrentNode->bRenderDataDirty = true;
		}
		else
		{
			CurrentNode->bHasSelection = bHadSelection;

			// Only attempt to release payload if the node didn't have any data loaded before if(!bHadData) { CurrentNode->ReleaseData(); } } }, NODE_IN_CONVEX_VOLUME)
```

<a id="sym-199300"></a>

## FLidarPointCloudOctree::SelectBySphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1807 · function

```
void FLidarPointCloudOctree::SelectBySphere(const FSphere & Sphere,bool bAdditive,bool bVisibleOnly)
```

AST с фрагментами · строки 1807–1843

```
1809 Объявляет — const FBox Box(Sphere.Center - FVector(Sphere.W), Sphere.Center + FVector(Sphere.W));
1810 Объявляет — const float RadiusSq = Sphere.W * Sphere.W;
1812 Вызывает ITERATE_NODES( { // This will be used to determine if the payload should be released once convex check is complete const bool bHadData = CurrentNode->bHasData; bool bModified = false; // Proactively flag as selected to avoid async release of the node's data
		const bool bHadSelection = CurrentNode->bHasSelection;
		CurrentNode->bHasSelection = true;

		PROCESS_IN_SPHERE_BODY(
		{
			bModified = true;
			Point->bSelected = bAdditive;
		}, _RO)

		if(bModified)
		{
			CurrentNode->bRenderDataDirty = true;
		}
		else
		{
			CurrentNode->bHasSelection = bHadSelection;

			// Only attempt to release payload if the node didn't have any data loaded before if(!bHadData) { CurrentNode->ReleaseData(); } } }, NODE_IN_BOX)
```

<a id="sym-199301"></a>

## FLidarPointCloudOctree::HideSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1845 · function

```
void FLidarPointCloudOctree::HideSelected()
```

Передаёт управление ITERATE_SELECTED с аргументами { Point->bVisible = false; Point->bSelected = false; }, { CurrentNode->bHasSelection = false; CurrentNode->bCanReleaseData = false; CurrentNode->bRenderDataDirty = true; CurrentNode->bVisibilityDirty = true; }. Сам вызов записан как отдельная инструкция.

AST · строки 1845–1856

```
1847 Вызывает ITERATE_SELECTED({ Point->bVisible = false; Point->bSelected = false; }, { CurrentNode->bHasSelection = false; CurrentNode->bCanReleaseData = false; CurrentNode->bRenderDataDirty = true; CurrentNode->bVisibilityDirty = true; })
```

<a id="sym-199302"></a>

## FLidarPointCloudOctree::DeleteSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1858 · function

```
void FLidarPointCloudOctree::DeleteSelected()
```

AST · строки 1858–1890

```
1860 Вызывает ITERATE_SELECTED_NODES({ const int32 NumElements = CurrentNode->GetNumPoints(); FLidarPointCloudPoint* Start = CurrentNode->GetData(); int64 NumRemoved = 0; for (FLidarPointCloudPoint* P = Start, *DataEnd = Start + NumElements; P != DataEnd; ++P) { if (P->bSelected) { CurrentNode->Data.RemoveAtSwap(P - Start, EAllowShrinking::No); ++NumRemoved; --DataEnd; --P; } } CurrentNode->AddPointCount(-NumRemoved); // Reduce space usage CurrentNode->Data.Shrink(); // Copy the updated array back to the BulkData CurrentNode->NumPoints = CurrentNode->Data.Num(); CurrentNode->bHasSelection = false; CurrentNode->bCanReleaseData = false; CurrentNode->bRenderDataDirty = true; CurrentNode->bVisibilityDirty = true; })
```

<a id="sym-199303"></a>

## FLidarPointCloudOctree::InvertSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1892 · function

```
void FLidarPointCloudOctree::InvertSelection()
```

AST · строки 1892–1917

```
1894 Вызывает ITERATE_NODES( { // This will be used to determine if the payload should be released once invert is complete bool bNewHasSelection = false; FOR_RO(Point, CurrentNode) { Point->bSelected = !Point->bSelected; if(Point->bSelected) { bNewHasSelection = true; } } CurrentNode->bHasSelection = bNewHasSelection; CurrentNode->bRenderDataDirty = true; // Only attempt to release payload if the node isn't also used by rendering if(!bNewHasSelection && !CurrentNode->bInUse) { CurrentNode->ReleaseData(); } }, true)
```

<a id="sym-199304"></a>

## FLidarPointCloudOctree::NumSelectedPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1919 · function

```
int64 FLidarPointCloudOctree::NumSelectedPoints() const
```

AST · строки 1919–1924

```
1921 Объявляет — int64 Count = 0;
1922 Вызывает ITERATE_SELECTED({ ++Count; }, {})
1923 Возвращает Count
```

<a id="sym-199305"></a>

## FLidarPointCloudOctree::HasSelectedPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1926 · function

```
bool FLidarPointCloudOctree::HasSelectedPoints() const
```

AST · строки 1926–1930

```
1928 Вызывает ITERATE_SELECTED({ return true; }, {})
1929 Возвращает false
```

<a id="sym-199306"></a>

## FLidarPointCloudOctree::GetSelectedPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1932 · function

```
void FLidarPointCloudOctree::GetSelectedPoints(TArray64<FLidarPointCloudPoint * > & SelectedPoints) const
```

AST · строки 1932–1935

```
1934 Вызывает ITERATE_SELECTED({ SelectedPoints.Add(Point); }, {})
```

<a id="sym-199307"></a>

## FLidarPointCloudOctree::GetSelectedPointsAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1938 · function

```
void FLidarPointCloudOctree::GetSelectedPointsAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & SelectedPoints,const FTransform & Transform) const
```

AST · строки 1938–1946

```
1940 Объявляет — const FTransform3f Transform3F = (FTransform3f)Transform;
1942 Вызывает ITERATE_SELECTED( { SelectedPoints.Add(Point->Transform(Transform3F)); },{})
```

<a id="sym-199308"></a>

## FLidarPointCloudOctree::GetSelectedPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1948 · function

```
void FLidarPointCloudOctree::GetSelectedPointsAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FTransform & Transform) const
```

Передаёт управление GetSelectedPointsAsCopies_Internal с аргументами SelectedPoints, Transform. Сам вызов записан как отдельная инструкция.

AST · строки 1948–1951

```
1950 Вызывает GetSelectedPointsAsCopies_Internal(SelectedPoints, Transform)
```

<a id="sym-199309"></a>

## FLidarPointCloudOctree::GetSelectedPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1953 · function

```
void FLidarPointCloudOctree::GetSelectedPointsAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FTransform & Transform) const
```

Передаёт управление GetSelectedPointsAsCopies_Internal с аргументами SelectedPoints, Transform. Сам вызов записан как отдельная инструкция.

AST · строки 1953–1956

```
1955 Вызывает GetSelectedPointsAsCopies_Internal(SelectedPoints, Transform)
```

<a id="sym-199310"></a>

## FLidarPointCloudOctree::GetSelectedPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1958 · function

```
void FLidarPointCloudOctree::GetSelectedPointsInBox(TArray64<const FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box) const
```

AST · строки 1958–1969

```
1960 Объявляет — constexpr bool bVisibleOnly = false;
1962 Вызывает SelectedPoints.Reset()
1963 Вызывает PROCESS_IN_BOX({ if(Point->bSelected) { SelectedPoints.Add(Point); } })
```

<a id="sym-199311"></a>

## FLidarPointCloudOctree::ClearSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1971 · function

```
void FLidarPointCloudOctree::ClearSelection()
```

AST · строки 1971–1985

```
1973 Вызывает ITERATE_SELECTED({ Point->bSelected = false; }, { CurrentNode->bRenderDataDirty = true; CurrentNode->bHasSelection = false; // Only attempt to release payload if the node isn't also used by rendering if(!CurrentNode->bInUse) { CurrentNode->ReleaseData(); } })
```

<a id="sym-199312"></a>

## FLidarPointCloudOctree::BuildStaticMeshBuffersForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1987 · function

```
void FLidarPointCloudOctree::BuildStaticMeshBuffersForSelection(float CellSize,LidarPointCloudMeshing::FMeshBuffers * OutMeshBuffers,const FTransform & Transform)
```

AST · строки 1987–1995

```
1989 Если (CellSize == 0)
1991   Записывает в CellSize значение GetEstimatedPointSpacing() * 1.1f
1994 Вызывает LidarPointCloudMeshing::BuildStaticMeshBuffers(this, CellSize, true, OutMeshBuffers, Transform)
```

<a id="sym-199313"></a>

## FLidarPointCloudOctree::MarkRenderDataInFrustumDirty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 1998 · function

```
void FLidarPointCloudOctree::MarkRenderDataInFrustumDirty(const FConvexVolume & Frustum)
```

Передаёт управление MarkRenderDataInConvexVolumeDirty с аргументами Frustum. Сам вызов записан как отдельная инструкция.

AST · строки 1998–2001

```
2000 Вызывает MarkRenderDataInConvexVolumeDirty(Frustum)
```

<a id="sym-199314"></a>

## FLidarPointCloudOctree::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2003 · function

```
void FLidarPointCloudOctree::Initialize(const FVector3f & InExtent)
```

AST · строки 2003–2029

```
2005 Объявляет — const bool bValidExtent = InExtent.X > 0 && InExtent.Y > 0 && InExtent.Z > 0;
2006 Если (!bValidExtent)
2008   Вызывает PC_ERROR("Provided bounds are incorrect: %s", *InExtent.ToString())
2009   Завершает вызов без значения
2012 Записывает в Extent значение InExtent
2013 Объявляет — const FVector3f UniformExtent = FVector3f(InExtent.GetMax());
2015 Записывает в MaxBucketSize значение GetDefault<ULidarPointCloudSettings>()->MaxBucketSize
2016 Записывает в NodeGridResolution значение GetDefault<ULidarPointCloudSettings>()->NodeGridResolution
2019 Цикл — for (int32 i = 0; i < SharedData.Num(); i++)
2021   Записывает в SharedData[i] значение FSharedLODData(UniformExtent / FMath::Pow(2.f, i))
2022   Вызывает NodeCount[i].Reset()
2023   Вызывает PointCount[i].Reset()
2026 Вызывает Empty(true)
2028 Записывает в bIsFullyLoaded значение false
```

<a id="sym-199315"></a>

## FLidarPointCloudOctree::InsertPoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2031 · function

```
void FLidarPointCloudOctree::InsertPoint(const FLidarPointCloudPoint * Point,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector3f & Translation)
```

Передаёт управление InsertPoints_Internal с аргументами Point, 1, DuplicateHandling, bRefreshPointsBounds, Translation. Сам вызов записан как отдельная инструкция.

AST · строки 2031–2034

```
2033 Вызывает InsertPoints_Internal(Point, 1, DuplicateHandling, bRefreshPointsBounds, Translation)
```

<a id="sym-199316"></a>

## FLidarPointCloudOctree::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2036 · function

```
void FLidarPointCloudOctree::InsertPoints(FLidarPointCloudPoint ** Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector3f & Translation)
```

Передаёт управление InsertPoints_Internal с аргументами Points, Count, DuplicateHandling, bRefreshPointsBounds, Translation. Сам вызов записан как отдельная инструкция.

AST · строки 2036–2039

```
2038 Вызывает InsertPoints_Internal(Points, Count, DuplicateHandling, bRefreshPointsBounds, Translation)
```

<a id="sym-199317"></a>

## FLidarPointCloudOctree::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2041 · function

```
void FLidarPointCloudOctree::InsertPoints(const FLidarPointCloudPoint * Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector3f & Translation)
```

Передаёт управление InsertPoints_Internal с аргументами Points, Count, DuplicateHandling, bRefreshPointsBounds, Translation. Сам вызов записан как отдельная инструкция.

AST · строки 2041–2044

```
2043 Вызывает InsertPoints_Internal(Points, Count, DuplicateHandling, bRefreshPointsBounds, Translation)
```

<a id="sym-199318"></a>

## FLidarPointCloudOctree::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2046 · function

```
void FLidarPointCloudOctree::InsertPoints(FLidarPointCloudPoint * Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector3f & Translation)
```

Передаёт управление InsertPoints_Internal с аргументами Points, Count, DuplicateHandling, bRefreshPointsBounds, Translation. Сам вызов записан как отдельная инструкция.

AST · строки 2046–2049

```
2048 Вызывает InsertPoints_Internal(Points, Count, DuplicateHandling, bRefreshPointsBounds, Translation)
```

<a id="sym-199319"></a>

## FLidarPointCloudOctree::RemovePoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2051 · function

```
void FLidarPointCloudOctree::RemovePoint(const FLidarPointCloudPoint * Point)
```

AST с фрагментами · строки 2051–2086

```
2053 Если (!Point)
2055   Завершает вызов без значения
2058 Объявляет — int32 Index = -1;
2059 Объявляет — FLidarPointCloudOctreeNode* CurrentNode = Root;
2060 Цикл с условием — while (CurrentNode)
2062   Объявляет — const FLidarPointCloudPoint* RESTRICT Start = CurrentNode->GetData();
2063   Объявляет — const int32 NumElements = CurrentNode->GetNumPoints();
2064   Цикл — for (const FLidarPointCloudPoint* RESTRICT P = Start, *RESTRICT DataEnd = Start + NumElements; P != DataEnd; ++P)
2066     Если (P == Point)
2068       Записывает в Index значение P - Start
2069       Выходит из ближайшего цикла или switch — break;
2073   Если (Index > INDEX_NONE)
2075     Вызывает RemovePoint_Internal(CurrentNode, Index)
2076     Выходит из ближайшего цикла или switch — break;
2078   Иначе
2080     Объявляет — const FVector3f CenterRelativeLocation = Point->Location - CurrentNode->Center;
2081     Записывает в CurrentNode значение CurrentNode->GetChildNodeAtLocation((CenterRelativeLocation.X > 0 ? 4 : 0) + (CenterRelativeLocation.Y > 0 ? 2 : 0) + (CenterRelativeLocation.Z > 0))
2085 Вызывает RefreshBounds()
```

<a id="sym-199320"></a>

## FLidarPointCloudOctree::RemovePoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2088 · function

```
void FLidarPointCloudOctree::RemovePoint(FLidarPointCloudPoint Point)
```

AST с фрагментами · строки 2088–2118

```
2090 Объявляет — int32 Index = -1;
2091 Объявляет — FLidarPointCloudOctreeNode* CurrentNode = Root;
2092 Цикл с условием — while (CurrentNode)
2094   Объявляет — const FLidarPointCloudPoint* RESTRICT Start = CurrentNode->GetData();
2095   Объявляет — const int32 NumElements = CurrentNode->GetNumPoints();
2096   Цикл — for (const FLidarPointCloudPoint* RESTRICT P = Start, *RESTRICT DataEnd = Start + NumElements; P != DataEnd; ++P)
2098     Если (*P == Point)
2100       Записывает в Index значение P - Start
2101       Выходит из ближайшего цикла или switch — break;
2105   Если (Index != INDEX_NONE)
2107     Вызывает RemovePoint_Internal(CurrentNode, Index)
2108     Выходит из ближайшего цикла или switch — break;
2110   Иначе
2112     Объявляет — const FVector3f CenterRelativeLocation = Point.Location - CurrentNode->Center;
2113     Записывает в CurrentNode значение CurrentNode->GetChildNodeAtLocation((CenterRelativeLocation.X > 0 ? 4 : 0) + (CenterRelativeLocation.Y > 0 ? 2 : 0) + (CenterRelativeLocation.Z > 0))
2117 Вызывает RefreshBounds()
```

<a id="sym-199321"></a>

## FLidarPointCloudOctree::RemovePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2120 · function

```
void FLidarPointCloudOctree::RemovePoints(TArray<FLidarPointCloudPoint * > & Points)
```

Передаёт управление RemovePoints_Internal с аргументами Points. Сам вызов записан как отдельная инструкция.

AST · строки 2120–2123

```
2122 Вызывает RemovePoints_Internal(Points)
```

<a id="sym-199322"></a>

## FLidarPointCloudOctree::RemovePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2125 · function

```
void FLidarPointCloudOctree::RemovePoints(TArray64<FLidarPointCloudPoint * > & Points)
```

Передаёт управление RemovePoints_Internal с аргументами Points. Сам вызов записан как отдельная инструкция.

AST · строки 2125–2128

```
2127 Вызывает RemovePoints_Internal(Points)
```

<a id="sym-199323"></a>

## FLidarPointCloudOctree::RemovePoints_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2131 · function

```
void FLidarPointCloudOctree::RemovePoints_Internal(TArray<FLidarPointCloudPoint *,T> & Points)
```

AST · строки 2131–2192

```
2133 Если (Points.Num() == 0)
2135   Завершает вызов без значения
2138 Цикл — for (FLidarPointCloudPoint** Point = Points.GetData(), ** DataEnd = Point + Points.Num(); Point != DataEnd; ++Point)
2140   Записывает в (*Point)->bMarkedForDeletion значение true
2143 Вызывает ITERATE_NODES( { FLidarPointCloudPoint* Start = CurrentNode->GetData(); const int32 NumElements = CurrentNode->GetNumPoints(); bool bHasPointsToRemove = false; for (FLidarPointCloudPoint* P = Start, *DataEnd = Start + NumElements; P != DataEnd; ++P) { if (P->bMarkedForDeletion) { bHasPointsToRemove = true; break; } } if (bHasPointsToRemove) { int64 NumRemoved = 0; for (FLidarPointCloudPoint* P = Start, *DataEnd = Start + NumElements; P != DataEnd; ++P) { if (P->bMarkedForDeletion) { CurrentNode->Data.RemoveAtSwap(P - Start, EAllowShrinking::No); ++NumRemoved; --DataEnd; --P; } } // #todo: Fetch points from child nodes / padding points to fill the gap CurrentNode->AddPointCount(-NumRemoved); // Reduce space usage CurrentNode->Data.Shrink(); // Copy the updated array back to the BulkData CurrentNode->NumPoints = CurrentNode->Data.Num(); CurrentNode->bCanReleaseData = false; // Sort points to speed up rendering CurrentNode->SortVisiblePoints(); CurrentNode->bRenderDataDirty = true; } }, true)
2191 Вызывает RefreshBounds()
```

<a id="sym-199324"></a>

## FLidarPointCloudOctree::RemovePointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2194 · function

```
void FLidarPointCloudOctree::RemovePointsInSphere(const FSphere & Sphere,const bool & bVisibleOnly)
```

AST · строки 2194–2200

```
2197 Объявляет — TArray<FLidarPointCloudPoint*> SelectedPoints;
2198 Вызывает GetPointsInSphere(SelectedPoints, Sphere, bVisibleOnly)
2199 Вызывает RemovePoints(SelectedPoints)
```

<a id="sym-199325"></a>

## FLidarPointCloudOctree::RemovePointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2202 · function

```
void FLidarPointCloudOctree::RemovePointsInBox(const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 2202–2208

```
2205 Объявляет — TArray<FLidarPointCloudPoint*> SelectedPoints;
2206 Вызывает GetPointsInBox(SelectedPoints, Box, bVisibleOnly)
2207 Вызывает RemovePoints(SelectedPoints)
```

<a id="sym-199326"></a>

## FLidarPointCloudOctree::RemoveFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2210 · function

```
void FLidarPointCloudOctree::RemoveFirstPointByRay(const FLidarPointCloudRay & Ray,const float & Radius,const bool & bVisibleOnly)
```

AST · строки 2210–2213

```
2212 Вызывает RemovePoint(RaycastSingle(Ray, Radius, bVisibleOnly))
```

<a id="sym-199327"></a>

## FLidarPointCloudOctree::RemovePointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2215 · function

```
void FLidarPointCloudOctree::RemovePointsByRay(const FLidarPointCloudRay & Ray,const float & Radius,const bool & bVisibleOnly)
```

AST · строки 2215–2221

```
2218 Объявляет — TArray<FLidarPointCloudPoint*> SelectedPoints;
2219 Вызывает RaycastMulti(Ray, Radius, bVisibleOnly, SelectedPoints)
2220 Вызывает RemovePoints(SelectedPoints)
```

<a id="sym-199328"></a>

## FLidarPointCloudOctree::RemoveHiddenPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2223 · function

```
void FLidarPointCloudOctree::RemoveHiddenPoints()
```

AST · строки 2223–2275

```
2225 Вызывает ITERATE_NODES( { FLidarPointCloudPoint* Start = CurrentNode->GetData(); const int32 NumElements = CurrentNode->GetNumPoints(); bool bHasPointsToRemove = false; for (FLidarPointCloudPoint* P = Start, *DataEnd = Start + NumElements; P != DataEnd; ++P) { if (!P->bVisible) { bHasPointsToRemove = true; break; } } if (bHasPointsToRemove) { int64 NumRemoved = 0; for (FLidarPointCloudPoint* P = Start, *DataEnd = Start + NumElements; P != DataEnd; ++P) { if (!P->bVisible) { CurrentNode->Data.RemoveAtSwap(P - Start, EAllowShrinking::No); ++NumRemoved; --DataEnd; --P; } } // #todo: Fetch points from child nodes / padding points to fill the gap CurrentNode->AddPointCount(-NumRemoved); // Reduce space usage CurrentNode->Data.Shrink(); // Copy the updated array back to the BulkData CurrentNode->NumPoints = CurrentNode->Data.Num(); CurrentNode->bCanReleaseData = false; // Set visibility data CurrentNode->NumVisiblePoints = CurrentNode->GetNumPoints(); CurrentNode->bVisibilityDirty = false; CurrentNode->bRenderDataDirty = true; } }, true)
2274 Вызывает RefreshBounds()
```

<a id="sym-199329"></a>

## FLidarPointCloudOctree::ResetNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2277 · function

```
void FLidarPointCloudOctree::ResetNormals()
```

AST · строки 2277–2287

```
2279 Вызывает ITERATE_NODES({ FOR(Point, CurrentNode) { Point->Normal.Reset(); } CurrentNode->bRenderDataDirty = true; }, true)
```

<a id="sym-199330"></a>

## FLidarPointCloudOctree::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2289 · function

```
void FLidarPointCloudOctree::CalculateNormals(FThreadSafeBool * bCancelled,int32 Quality,float Tolerance,TArray64<FLidarPointCloudPoint * > * InPointSelection)
```

AST · строки 2289–2310

```
2291 Объявляет — FScopeBenchmarkTimer Timer("Calculate Normals");
2293 Объявляет — TArray64<FLidarPointCloudPoint*> EmptyArray;
2295 Если (InPointSelection)
2297   Цикл — for (FLidarPointCloudPoint** Point = InPointSelection->GetData(), **DataEnd = Point + InPointSelection->Num(); Point != DataEnd; ++Point)
2299     Вызывает (*Point)->Normal.Reset()
2302   Вызывает MarkRenderDataDirty()
2304 Иначе
2306   Вызывает ResetNormals()
2309 Вызывает LidarPointCloudMeshing::CalculateNormals(this, bCancelled, Quality, Tolerance, InPointSelection ? *InPointSelection : EmptyArray)
```

<a id="sym-199331"></a>

## FLidarPointCloudOctree::Empty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2312 · function

```
void FLidarPointCloudOctree::Empty(bool bDestroyNodes)
```

AST · строки 2312–2346

```
2314 Объявляет — FScopeLock OctreeLock(&DataLock);
2315 Вызывает MarkTraversalOctreesForInvalidation()
2317 Если (bDestroyNodes)
2320   Перебор — for (FThreadSafeCounter& Count : NodeCount)
2322     Вызывает Count.Reset()
2326   Вызывает ENQUEUE_RENDER_COMMAND(LidarPointCloudOctreeNode_DeleteOldData)([OldRoot = Root](FRHICommandListImmediate& RHICmdList) { delete OldRoot; })
2331   Записывает в Root значение new FLidarPointCloudOctreeNode(this, 0)
2333   Вызывает QueuedNodes.Empty()
2334   Вызывает NodesInUse.Reset()
2336 Иначе
2338   Вызывает Root->Empty(true)
2342 Перебор — for (FThreadSafeCounter64& Count : PointCount)
2344   Вызывает Count.Reset()
```

<a id="sym-199332"></a>

## FLidarPointCloudOctree::Empty::__anond86bac2c0302

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2327 · function

```
FLidarPointCloudOctree::Empty::__anond86bac2c0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2327–2329

```
2326 Захват лямбды — [OldRoot = Root]
2328 Операция — delete OldRoot
```

<a id="sym-199333"></a>

## FLidarPointCloudOctree::UnregisterTraversalOctree

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2348 · function

```
void FLidarPointCloudOctree::UnregisterTraversalOctree(FLidarPointCloudTraversalOctree * TraversalOctree)
```

AST · строки 2348–2378

```
2350 Если (TraversalOctree)
2352   Объявляет — bool bRemoved = false;
2354   Цикл — for (int32 i = 0; i < LinkedTraversalOctrees.Num(); ++i)
2356     Если (TSharedPtr<FLidarPointCloudTraversalOctree, ESPMode::ThreadSafe> TO = LinkedTraversalOctrees[i].Pin())
2358       Если (TO.Get() == TraversalOctree)
2360         Вызывает LinkedTraversalOctrees.RemoveAtSwap(i--)
2361         Записывает в bRemoved значение true
2365     Иначе
2367       Вызывает LinkedTraversalOctrees.RemoveAtSwap(i--)
2372   Если (bRemoved && LinkedTraversalOctrees.Num() == 0)
2374     Объявляет — FScopeLock Lock(&DataLock);
2375     Вызывает ReleaseAllNodes(false)
```

<a id="sym-199334"></a>

## FLidarPointCloudOctree::StreamNodes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2380 · function

```
void FLidarPointCloudOctree::StreamNodes(TArray<FLidarPointCloudOctreeNode * > & Nodes,const float & CurrentTime)
```

AST · строки 2380–2447

```
2382 Объявляет — const float BulkDataLifetime = CurrentTime + GetDefault<ULidarPointCloudSettings>()->CachedNodeLifetime;
2384 Перебор — for (FLidarPointCloudOctreeNode* Node : Nodes)
2387   Записывает в Node->BulkDataLifetime значение BulkDataLifetime
2390   Вызывает QueuedNodes.Enqueue(Node)
2394 Если (!bStreamingBusy)
2396   Записывает в bStreamingBusy значение true
2399   Объявляет — FLidarPointCloudOctreeNode* QueuedNode;
2400   Цикл с условием — while (QueuedNodes.Dequeue(QueuedNode))
2402     Если (!QueuedNode->bInUse)
2404       Вызывает NodesInUse.Add(QueuedNode)
2411   Объявляет — FScopeTryLock ReleaseLock(&DataReleaseLock);
2412   Если (ReleaseLock.IsLocked())
2414     Цикл — for (int32 i = 0; i < NodesInUse.Num(); ++i)
2416       Объявляет — FLidarPointCloudOctreeNode* Node = NodesInUse[i];
2419       Записывает в Node->bInUse значение Node->BulkDataLifetime >= CurrentTime
2422       Если (Node->bInUse)
2424         Вызывает Node->GetData()
2427       Иначе
2429         Вызывает Node->ReleaseData()
2430         Вызывает NodesInUse.RemoveAtSwap(i--, EAllowShrinking::No)
2434   Иначе
2436     Перебор — for (FLidarPointCloudOctreeNode* Node : NodesInUse)
2438       Если (Node->BulkDataLifetime >= CurrentTime)
2440         Вызывает Node->GetData()
2445   Записывает в bStreamingBusy значение false
```

<a id="sym-199335"></a>

## FLidarPointCloudOctree::LoadAllNodes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2449 · function

```
void FLidarPointCloudOctree::LoadAllNodes(bool bLoadPersistently)
```

AST · строки 2449–2460

```
2451 Если (bLoadPersistently)
2453   Вызывает ITERATE_NODES({ CurrentNode->GetPersistentData(); }, true)
2454   Записывает в bIsFullyLoaded значение true
2456 Иначе
2458   Вызывает ITERATE_NODES({ CurrentNode->GetData(); }, true)
```

<a id="sym-199336"></a>

## FLidarPointCloudOctree::ReleaseAllNodes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2462 · function

```
void FLidarPointCloudOctree::ReleaseAllNodes(bool bIncludePersistent)
```

AST · строки 2462–2470

```
2464 Вызывает ITERATE_NODES({ CurrentNode->ReleaseData(bIncludePersistent); }, true)
2466 Если (bIncludePersistent)
2468   Записывает в bIsFullyLoaded значение false
```

<a id="sym-199337"></a>

## FLidarPointCloudOctree::IsOptimizedForDynamicData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2472 · function

```
bool FLidarPointCloudOctree::IsOptimizedForDynamicData() const
```

AST · строки 2472–2475

```
2474 Возвращает Owner && Owner->IsOptimizedForDynamicData()
```

<a id="sym-199338"></a>

## FLidarPointCloudOctree::OptimizeForDynamicData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2477 · function

```
void FLidarPointCloudOctree::OptimizeForDynamicData()
```

AST · строки 2477–2499

```
2479 Если (!IsOptimizedForDynamicData())
2482   Объявляет — TArray<FLidarPointCloudPoint> SourceData;
2483   Вызывает SourceData.Reserve(GetNumPoints())
2485   Вызывает ITERATE_NODES( { SourceData.Append(CurrentNode->Data); CurrentNode->Data.Empty(); }, true)
2492   Вызывает Empty(true)
2494   Записывает в bIsFullyLoaded значение true
2497   Вызывает InsertPoints_Internal(SourceData.GetData(), SourceData.Num(), ELidarPointCloudDuplicateHandling::Ignore, false, FVector3f::ZeroVector)
```

<a id="sym-199339"></a>

## FLidarPointCloudOctree::OptimizeForStaticData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2501 · function

```
void FLidarPointCloudOctree::OptimizeForStaticData()
```

AST · строки 2501–2516

```
2503 Если (IsOptimizedForDynamicData())
2506   Объявляет — TArray<FLidarPointCloudPoint> SourceData = MoveTemp(Root->Data);
2509   Вызывает Empty(true)
2511   Записывает в bIsFullyLoaded значение true
2514   Вызывает InsertPoints_Internal(SourceData.GetData(), SourceData.Num(), ELidarPointCloudDuplicateHandling::Ignore, false, FVector3f::ZeroVector)
```

<a id="sym-199340"></a>

## FLidarPointCloudOctree::RefreshAllocatedSize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2518 · function

```
void FLidarPointCloudOctree::RefreshAllocatedSize()
```

AST · строки 2518–2536

```
2520 Объявляет — FScopeTryLock Lock(&DataLock);
2521 Если (!Lock.IsLocked())
2523   Завершает вызов без значения
2526 Записывает в PreviousPointCount значение GetNumPoints()
2527 Записывает в PreviousNodeCount значение GetNumNodes()
2529 Записывает в PreviousAllocatedStructureSize значение sizeof(FLidarPointCloudOctree)
2531 Обновляет PreviousAllocatedStructureSize операцией += с SharedData.GetAllocatedSize()
2532 Обновляет PreviousAllocatedStructureSize операцией += с PointCount.GetAllocatedSize()
2534 Записывает в PreviousAllocatedSize значение PreviousAllocatedStructureSize + Root->GetAllocatedSize(true, true)
2535 Обновляет PreviousAllocatedStructureSize операцией += с Root->GetAllocatedSize(true, false)
```

<a id="sym-199341"></a>

## FLidarPointCloudOctree::InsertPoints_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2539 · function

```
void FLidarPointCloudOctree::InsertPoints_Internal(T Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector3f & Translation)
```

AST · строки 2539–2547

```
2541 Вызывает Root->InsertPoints(Points, Count, DuplicateHandling, Translation)
2542 Вызывает MarkTraversalOctreesForInvalidation()
2543 Если (bRefreshPointsBounds)
2545   Вызывает RefreshBounds()
```

<a id="sym-199342"></a>

## FLidarPointCloudOctree::RemovePoint_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2549 · function

```
void FLidarPointCloudOctree::RemovePoint_Internal(FLidarPointCloudOctreeNode * Node,int32 Index)
```

AST · строки 2549–2558

```
2551 Вызывает Node->GetPersistentData()
2552 Вызывает Node->AddPointCount(-1)
2553 Записывает в Node->bRenderDataDirty значение true
2554 Вызывает Node->Data.RemoveAt(Index)
2555 Записывает в Node->NumPoints значение Node->Data.Num()
```

<a id="sym-199343"></a>

## FLidarPointCloudOctree::MarkTraversalOctreesForInvalidation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2560 · function

```
void FLidarPointCloudOctree::MarkTraversalOctreesForInvalidation()
```

AST · строки 2560–2574

```
2562 Цикл — for (int32 i = 0; i < LinkedTraversalOctrees.Num(); ++i)
2564   Если (TSharedPtr<FLidarPointCloudTraversalOctree, ESPMode::ThreadSafe> TraversalOctree = LinkedTraversalOctrees[i].Pin())
2566     Записывает в TraversalOctree->bValid значение false
2569   Иначе
2571     Вызывает LinkedTraversalOctrees.RemoveAtSwap(i--)
```

<a id="sym-199344"></a>

## FLidarPointCloudOctree::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2576 · function

```
void FLidarPointCloudOctree::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 2576–2814

```
2580 Объявляет — FVector3f NodesExtent = SharedData[0].Extent;
2582 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) > 16)
2584   Операция — Ar << NodesExtent
2586 Иначе
2588   Объявляет — FBox Bounds;
2589   Операция — Ar << Bounds
2590   Записывает в NodesExtent значение (FVector3f)Bounds.GetExtent()
2593 Если (Ar.IsLoading())
2595   Вызывает Initialize(NodesExtent)
2598 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) >= 20)
2600   Операция — Ar << Extent
2605 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) > 13)
2607   Объявляет — FTriMeshCollisionData Dummy;
2608   Объявляет — FTriMeshCollisionData* CollisionMeshPtr = Ar.IsCooking() ? &Dummy : &CollisionMesh;
2610   Операция — Ar << CollisionMeshPtr->Vertices
2612   Объявляет — int32 NumIndices = CollisionMeshPtr->Indices.Num();
2613   Операция — Ar << NumIndices
2615   Если (Ar.IsLoading())
2617     Вызывает CollisionMeshPtr->Indices.AddUninitialized(NumIndices)
2620   Вызывает Ar.Serialize(CollisionMeshPtr->Indices.GetData(), NumIndices * sizeof(FTriIndices))
2624 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) < 16)
2626   Объявляет — TArray<FLidarPointCloudPoint_Legacy> DataArray;
2628   Объявляет — TArray<FLidarPointCloudOctreeNode*> Nodes;
2629   Вызывает Nodes.Add(Root)
2630   Цикл с условием — while (Nodes.Num())
2632     Объявляет — FLidarPointCloudOctreeNode* CurrentNode = Nodes.Pop(EAllowShrinking::No);
2634     Операция — Ar << CurrentNode->LocationInParent << CurrentNode->Center
2636     Вызывает CurrentNode->Data.Empty()
2637     Операция — Ar << DataArray
2638     Вызывает CurrentNode->Data.Append(DataArray)
2639     Операция — Ar << DataArray
2640     Вызывает CurrentNode->Data.Append(DataArray)
2642     Записывает в CurrentNode->bHasData значение true
2643     Записывает в CurrentNode->bCanReleaseData значение false
2645     Объявляет — int32 NumChildren = CurrentNode->Children.Num();
2646     Операция — Ar << NumChildren
2648     Вызывает PointCount[CurrentNode->Depth].Add(CurrentNode->NumPoints)
2649     Записывает в CurrentNode->NumVisiblePoints значение CurrentNode->NumPoints
2651     Вызывает CurrentNode->Children.AddUninitialized(NumChildren)
2652     Цикл — for (int32 i = 0; i < NumChildren; ++i)
2654       Записывает в CurrentNode->Children[i] значение new FLidarPointCloudOctreeNode(this, CurrentNode->Depth + 1)
2657     Цикл — for (int32 i = NumChildren - 1; i >= 0; --i)
2659       Вызывает Nodes.Add(CurrentNode->Children[i])
2664 Иначе
2664   Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) < 20)
2666     Вызывает ITERATE_NODES({ // Pre-normals if (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) < 19) { FLidarPointCloudBulkData_Legacy LegacyBulkData(sizeof(FLidarPointCloudPoint_Legacy)); // Get the legacy data void* TempData = nullptr; LegacyBulkData.Serialize(Ar, Owner); LegacyBulkData.GetCopy(&TempData); // Allocate the data buffer CurrentNode->NumPoints = LegacyBulkData.GetElementCount(); CurrentNode->Data.SetNumUninitialized(CurrentNode->NumPoints); FLidarPointCloudPoint* DataPtr = CurrentNode->Data.GetData(); // Copy the legacy data for (FLidarPointCloudPoint_Legacy* Data = (FLidarPointCloudPoint_Legacy*)TempData, *DataEnd = Data + CurrentNode->NumPoints; Data != DataEnd; ++Data, ++DataPtr) { *DataPtr = *Data; } // Release the legacy data FMemory::Free(TempData); } else { FLidarPointCloudBulkData_Legacy LegacyBulkData(sizeof(FLidarPointCloudPoint)); LegacyBulkData.Serialize(Ar, Owner); CurrentNode->NumPoints = LegacyBulkData.GetElementCount(); CurrentNode->Data.SetNumUninitialized(CurrentNode->NumPoints); void* DataPtr = CurrentNode->Data.GetData(); LegacyBulkData.GetCopy(&DataPtr); } CurrentNode->bHasData = true; CurrentNode->bCanReleaseData = false; int32 NumChildren = CurrentNode->Children.Num(); Ar << CurrentNode->LocationInParent << CurrentNode->Center << NumChildren; PointCount[CurrentNode->Depth].Add(CurrentNode->NumPoints); CurrentNode->NumVisiblePoints = CurrentNode->NumPoints; CurrentNode->Children.AddUninitialized(NumChildren); for (int32 i = 0; i < NumChildren; i++) { CurrentNode->Children[i] = new FLidarPointCloudOctreeNode(this, CurrentNode->Depth + 1); } }, true)
2718   Иначе
2721     Если (Ar.IsSaving())
2723       Вызывает LoadAllNodes(true)
2724       Вызывает CloseReadHandle()
2727     Объявляет — int64 BulkDataOffset = 0;
2729     Вызывает ITERATE_NODES({ int32 NumChildren = CurrentNode->Children.Num(); Ar << CurrentNode->LocationInParent << CurrentNode->Center << NumChildren << CurrentNode->NumPoints; CurrentNode->BulkDataSize = CurrentNode->NumPoints * sizeof(FLidarPointCloudPoint); CurrentNode->BulkDataOffset = BulkDataOffset; BulkDataOffset += CurrentNode->BulkDataSize; Ar << CurrentNode->BulkDataSize << CurrentNode->BulkDataOffset; if (Ar.IsSaving()) { // Make sure the points are in optimized order before saving CurrentNode->SortVisiblePoints(); } else { PointCount[CurrentNode->Depth].Add(CurrentNode->NumPoints); CurrentNode->NumVisiblePoints = CurrentNode->NumPoints; // Build sub-nodes CurrentNode->Children.AddUninitialized(NumChildren); for (int32 i = 0; i < NumChildren; i++) { CurrentNode->Children[i] = new FLidarPointCloudOctreeNode(this, CurrentNode->Depth + 1); } } }, true)
2757     Ветка препроцессора — #if WITH_EDITOR
2758       Если (Ar.HasAnyPortFlags(PPF_Duplicate))
2760         Если (Ar.IsLoading())
2762           Вызывает ITERATE_NODES({ CurrentNode->Data.SetNumUninitialized(CurrentNode->NumPoints); Ar.Serialize(CurrentNode->Data.GetData(), CurrentNode->BulkDataSize); CurrentNode->bCanReleaseData = false; CurrentNode->bRenderDataDirty = true; CurrentNode->bHasData = true; }, true)
2770         Иначе
2772           Вызывает ITERATE_NODES({ Ar.Serialize(CurrentNode->Data.GetData(), CurrentNode->BulkDataSize); }, true)
2777       Иначе
2777         Если (Ar.IsSaving())
2779           Вызывает SavingBulkData.Serialize(Ar, Owner)
2781       Фрагмент с неоднозначным синтаксисом — else
2784     Вызывает BulkData.Serialize(Ar, Owner)
2790 Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) < 17)
2792   Объявляет — FBox PointsBounds;
2794   Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) > 14)
2796     Операция — Ar << PointsBounds
2799   Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) > 15)
2801     Записывает в Extent значение (FVector3f)PointsBounds.GetExtent()
2802     Записывает в Owner->LocationOffset значение PointsBounds.GetCenter()
2804   Иначе
2806     Вызывает RefreshBounds()
2809 Иначе
2809   Если (Ar.CustomVer(ULidarPointCloud::PointCloudFileGUID) < 20)
2811     Операция — Ar << Extent
```

<a id="sym-199345"></a>

## FLidarPointCloudOctree::SerializeBulkData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2816 · function

```
void FLidarPointCloudOctree::SerializeBulkData(FArchive & Ar)
```

AST · строки 2816–2830

```
2818 Если (Ar.IsSaving())
2820   Объявляет — const bool bReleaseData = !!Owner->GetPackage()->GetLinker();
2822   Вызывает ITERATE_NODES({ Ar.Serialize(CurrentNode->Data.GetData(), CurrentNode->BulkDataSize); if(bReleaseData) { CurrentNode->ReleaseData(true); } }, true)
```

<a id="sym-199346"></a>

## FLidarPointCloudOctree::GetReadHandle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2832 · function

```
IAsyncReadFileHandle * FLidarPointCloudOctree::GetReadHandle()
```

AST · строки 2832–2840

```
2834 Если (!ReadHandle)
2836   Записывает в ReadHandle значение BulkData.OpenAsyncReadHandle()
2839 Возвращает ReadHandle
```

<a id="sym-199347"></a>

## FLidarPointCloudOctree::CloseReadHandle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2842 · function

```
void FLidarPointCloudOctree::CloseReadHandle()
```

AST · строки 2842–2849

```
2844 Если (ReadHandle)
2846   Операция — delete ReadHandle
2847   Записывает в ReadHandle значение nullptr
```

<a id="sym-199348"></a>

## FLidarPointCloudOctree::StreamNodeData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2851 · function

```
void FLidarPointCloudOctree::StreamNodeData(FLidarPointCloudOctreeNode * Node)
```

AST · строки 2851–2871

```
2853 Если (GetReadHandle())
2855   Вызывает Node->Data.SetNumUninitialized(Node->NumPoints)
2856   Объявляет — IAsyncReadRequest* ReadRequest = ReadHandle->ReadRequest( BulkData.GetBulkDataOffsetInFile() + Node->BulkDataOffset, Node->BulkDataSize, AIOP_Normal, nullptr, (uint8*)Node->Data.GetData());
2862   Вызывает ReadRequest->WaitCompletion()
2863   Операция — delete ReadRequest
2864   Записывает в Node->bHasData значение true
2866 Иначе
2868   Записывает в Node->bHasData значение false
2869   Вызывает Node->Data.Empty()
```

<a id="sym-199349"></a>

## FLidarPointCloudOctree::FLidarPointCloudBulkData::FLidarPointCloudBulkData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2876 · function

```
FLidarPointCloudOctree::FLidarPointCloudBulkData::FLidarPointCloudBulkData(FLidarPointCloudOctree * Octree)
```

Границы Ctags · строки 2876–2887

```
2878 Записывает в SerializeElementsCallback значение [Octree](FArchive& Ar, void*, int64, EBulkDataFlags) { Octree->SerializeBulkData(Ar); }
2882 Ветка препроцессора — #if !USE_RUNTIME_BULKDATA
2883   Записывает в SerializeBulkDataElements значение &SerializeElementsCallback
2886 Вызывает SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload | BULKDATA_Size64Bit)
```

<a id="sym-199350"></a>

## FLidarPointCloudOctree::FLidarPointCloudBulkData::FLidarPointCloudBulkData::__anond86bac2c0402

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2879 · function

```
FLidarPointCloudOctree::FLidarPointCloudBulkData::FLidarPointCloudBulkData::__anond86bac2c0402(FArchive& Ar, void*, int64, EBulkDataFlags)
```

Лямбда AST · строки 2879–2881

```
2878 Захват лямбды — [Octree]
2880 Вызывает Octree->SerializeBulkData(Ar)
```

<a id="sym-199351"></a>

## FLidarPointCloudOctree::FLidarPointCloudBulkData::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2889 · function

```
void FLidarPointCloudOctree::FLidarPointCloudBulkData::Serialize(FArchive & Ar,UObject * InOwner)
```

Границы Ctags · строки 2889–2897

```
2891 Вызывает Lock(LOCK_READ_WRITE)
2892 Вызывает Realloc(1,1)
2893 Вызывает Unlock()
2894 Вызывает SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload | BULKDATA_Size64Bit)
2896 Вызывает FBulkData::Serialize(Ar, InOwner, false, 1, EFileRegionType::None)
```

<a id="sym-199352"></a>

## FLidarPointCloudTraversalOctreeNode::FLidarPointCloudTraversalOctreeNode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2901 · function

```
FLidarPointCloudTraversalOctreeNode::FLidarPointCloudTraversalOctreeNode()
```

AST · строки 2901–2907

```
2902 Инициализирует — : DataNode(nullptr) , Parent(nullptr) , bFullyContained(false)
2905 Пустое тело функции.
```

<a id="sym-199353"></a>

## FLidarPointCloudTraversalOctreeNode::Build

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2909 · function

```
void FLidarPointCloudTraversalOctreeNode::Build(FLidarPointCloudTraversalOctree * TraversalOctree,FLidarPointCloudOctreeNode * Node,const FTransform & LocalToWorld,const FVector3f & LocationOffset)
```

AST · строки 2909–2925

```
2911 Записывает в Octree значение TraversalOctree
2912 Записывает в DataNode значение Node
2913 Записывает в Center значение (FVector3f)LocalToWorld.TransformPosition((FVector)(Node->Center + LocationOffset))
2914 Записывает в Depth значение Node->Depth
2916 Вызывает Children.AddZeroed(Node->Children.Num())
2917 Цикл — for (int32 i = 0; i < Children.Num(); i++)
2919   Если (Node->Children[i])
2921     Вызывает Children[i].Build(Octree, Node->Children[i], LocalToWorld, LocationOffset)
2922     Записывает в Children[i].Parent значение this
```

<a id="sym-199354"></a>

## FLidarPointCloudTraversalOctreeNode::CalculateVirtualDepth

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2927 · function

```
void FLidarPointCloudTraversalOctreeNode::CalculateVirtualDepth(const TArray<float> & LevelWeights,const float & PointSizeBias)
```

AST · строки 2927–2981

```
2929 Если (!IsAvailable())
2931   Записывает в VirtualDepth значение 255
2932   Завершает вызов без значения
2935 Объявляет — const float& VDMultiplier = Octree->VirtualDepthMultiplier;
2937 Объявляет — TQueue<const FLidarPointCloudTraversalOctreeNode*> Nodes;
2938 Объявляет — const FLidarPointCloudTraversalOctreeNode* CurrentNode = nullptr;
2941 Объявляет — float VDFactor = 0;
2942 Вызывает Nodes.Enqueue(this)
2943 Цикл с условием — while (Nodes.Dequeue(CurrentNode))
2945   Перебор — for (const FLidarPointCloudTraversalOctreeNode& Child : CurrentNode->Children)
2947     Если (Child.IsAvailable())
2949       Вызывает Nodes.Enqueue(&Child)
2953   Объявляет — float LocalVDFactor = CurrentNode->Depth * CurrentNode->DataNode->GetNumVisiblePoints() * LevelWeights[CurrentNode->Depth];
2955   Если (CurrentNode != this && PointSizeBias > 0)
2957     Обновляет LocalVDFactor операцией /= с (CurrentNode->Parent->Children.Num() - 1) * PointSizeBias + 1
2960   Обновляет VDFactor операцией += с LocalVDFactor
2964 Объявляет — float NumPoints = 0;
2965 Вызывает Nodes.Enqueue(this)
2966 Цикл с условием — while (Nodes.Dequeue(CurrentNode))
2968   Перебор — for (const FLidarPointCloudTraversalOctreeNode& Child : CurrentNode->Children)
2970     Если (Child.IsAvailable())
2972       Вызывает Nodes.Enqueue(&Child)
2976   Обновляет NumPoints операцией += с CurrentNode->DataNode->GetNumVisiblePoints() * LevelWeights[CurrentNode->Depth]
2980 Записывает в VirtualDepth значение VDFactor / NumPoints * VDMultiplier
```

<a id="sym-199355"></a>

## FLidarPointCloudTraversalOctreeNodeSizeData::FLidarPointCloudTraversalOctreeNodeSizeData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2985 · function

```
FLidarPointCloudTraversalOctreeNodeSizeData::FLidarPointCloudTraversalOctreeNodeSizeData(FLidarPointCloudTraversalOctreeNode * Node,const float & Size,const int32 & ProxyIndex)
```

AST · строки 2985–2990

```
2986 Инициализирует — : Node(Node) , Size(Size) , ProxyIndex(ProxyIndex)
2989 Пустое тело функции.
```

<a id="sym-199356"></a>

## FLidarPointCloudTraversalOctree::FLidarPointCloudTraversalOctree

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 2994 · function

```
FLidarPointCloudTraversalOctree::FLidarPointCloudTraversalOctree(FLidarPointCloudOctree * Octree,const FTransform & LocalToWorld)
```

AST · строки 2994–3037

```
2995 Инициализирует — : Octree(Octree) , bValid(false)
2999 Вызывает Extents.Empty()
3000 Вызывает RadiiSq.Empty()
3001 Вызывает Root.~FLidarPointCloudTraversalOctreeNode()
3002 Операция — new (&Root) FLidarPointCloudTraversalOctreeNode()
3005 Записывает в NumLODs значение Octree->GetNumLODs()
3007 Записывает в VirtualDepthMultiplier значение 255.0f / NumLODs
3008 Записывает в ReversedVirtualDepthMultiplier значение NumLODs / 255.0f
3010 Объявляет — const FVector3f Extent = Octree->SharedData[0].Extent;
3012 Объявляет — const FBox WorldBounds = FBox(-Extent, Extent).TransformBy(LocalToWorld);
3013 Цикл — for (int32 i = 0; i < NumLODs; i++)
3015   Вызывает Extents.Emplace(i == 0 ? (FVector3f)WorldBounds.GetExtent() : Extents.Last() * 0.5f)
3016   Вызывает RadiiSq.Emplace(FMath::Square(Extents.Last().Size()))
3019 Объявляет — int64 NumPoints = 0;
3020 Объявляет — TArray<int64> PointCount;
3021 Перебор — for (FThreadSafeCounter64& Count : Octree->PointCount)
3023   Вызывает PointCount.Add(Count.GetValue())
3024   Обновляет NumPoints операцией += с Count.GetValue()
3027 Вызывает LevelWeights.AddZeroed(NumLODs)
3028 Цикл — for (int32 i = 0; i < LevelWeights.Num(); i++)
3030   Записывает в LevelWeights[i] значение (float)PointCount[i] / NumPoints
3034 Вызывает Root.Build(this, Octree->Root, LocalToWorld, (FVector3f)Octree->Owner->LocationOffset)
3036 Записывает в bValid значение NumLODs > 0
```

<a id="sym-199357"></a>

## FLidarPointCloudTraversalOctree::CalculateVisibilityStructure

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 3039 · function

```
void FLidarPointCloudTraversalOctree::CalculateVisibilityStructure(TArray<uint32> & OutData)
```

AST · строки 3039–3066

```
3041 Объявляет — FLidarPointCloudTraversalOctreeNode* CurrentNode = nullptr;
3042 Объявляет — TQueue<FLidarPointCloudTraversalOctreeNode*> Nodes;
3043 Вызывает Nodes.Enqueue(&Root)
3045 Объявляет — uint16 NumNodesInQueue = 1;
3047 Цикл с условием — while (Nodes.Dequeue(CurrentNode))
3049   Объявляет — uint32& Data = OutData[OutData.AddZeroed()];
3050   Обновляет Data операцией |= с (0x00FFFF00 & (NumNodesInQueue-- << 8))
3051   Обновляет Data операцией |= с 0xFF000000 & (CurrentNode->VirtualDepth << 24)
3053   Цикл — for (uint8 i = 0; i < 8; ++i)
3055     Перебор — for (FLidarPointCloudTraversalOctreeNode& Child : CurrentNode->Children)
3057       Если (Child.bSelected && Child.DataNode->LocationInParent == i)
3059         Вызывает Nodes.Enqueue(&Child)
3060         Обновляет Data операцией |= с 1 << i
3061         Операция — ++NumNodesInQueue
```

<a id="sym-199358"></a>

## FLidarPointCloudTraversalOctree::CalculateLevelWeightsForSelectedNodes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 3068 · function

```
void FLidarPointCloudTraversalOctree::CalculateLevelWeightsForSelectedNodes(TArray<float> & OutLevelWeights)
```

AST · строки 3068–3099

```
3070 Объявляет — FLidarPointCloudTraversalOctreeNode* CurrentNode = nullptr;
3071 Объявляет — TQueue<FLidarPointCloudTraversalOctreeNode*> Nodes;
3072 Вызывает Nodes.Enqueue(&Root)
3074 Вызывает OutLevelWeights.Empty()
3075 Вызывает OutLevelWeights.AddZeroed(NumLODs)
3076 Объявляет — TArray<int64> PointCount;
3077 Вызывает PointCount.AddZeroed(NumLODs)
3078 Объявляет — int64 NumPoints = 0;
3080 Цикл с условием — while (Nodes.Dequeue(CurrentNode))
3082   Перебор — for (FLidarPointCloudTraversalOctreeNode& Child : CurrentNode->Children)
3084     Если (Child.bSelected)
3086       Вызывает Nodes.Enqueue(&Child)
3090   Объявляет — const int32 NumPointsInNode = CurrentNode->DataNode->GetNumVisiblePoints();
3091   Обновляет PointCount[CurrentNode->Depth] операцией += с NumPointsInNode
3092   Обновляет NumPoints операцией += с NumPointsInNode
3095 Цикл — for (int32 i = 0; i < OutLevelWeights.Num(); i++)
3097   Записывает в OutLevelWeights[i] значение NumPoints > 0 ? (float)PointCount[i] / NumPoints : 0
```

<a id="sym-199359"></a>

## FLidarPointCloudTraversalOctree::~FLidarPointCloudTraversalOctree

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudOctree.cpp, строка 3101 · function

```
FLidarPointCloudTraversalOctree::~FLidarPointCloudTraversalOctree()
```

AST · строки 3101–3107

```
3103 Если (bValid)
3105   Вызывает Octree->UnregisterTraversalOctree(this)
```

<a id="sym-199360"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudRuntimeModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogLidarPointCloud)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-199361"></a>

## FLidarPointCloudRuntimeModule::StartupModule

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudRuntimeModule.cpp, строка 14 · function

```
void FLidarPointCloudRuntimeModule::StartupModule()
```

AST · строки 14–17

```
16 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/LidarPointCloud"), FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("LidarPointCloud"))->GetBaseDir(), TEXT("Shaders")))
```

<a id="sym-199362"></a>

## FLidarPointCloudRuntimeModule::ShutdownModule

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudRuntimeModule.cpp, строка 18 · function

```
void FLidarPointCloudRuntimeModule::ShutdownModule()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-199363"></a>

## ULidarPointCloudSettings::ULidarPointCloudSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudSettings.cpp, строка 6 · function

```
ULidarPointCloudSettings::ULidarPointCloudSettings()
```

AST · строки 6–27

```
7 Инициализирует — : DuplicateHandling(ELidarPointCloudDuplicateHandling::SelectBrighter) , MaxDistanceForDuplicate(KINDA_SMALL_NUMBER) , MaxBucketSize(200) , NodeGridResolution(96) , MultithreadingInsertionBatchSize(500000) , bUseAsyncImport(true) , bPrioritizeActiveViewport(true) , CachedNodeLifetime(5.0f) , bReleaseAssetAfterSaving(true) , bReleaseAssetAfterCooking(true) , bUseRenderDataSmoothing(true) , RenderDataSmoothingMaxFrametime(0.01f) , bUseFastRendering(true) , MeshingBatchSize(128) , bAutoCenterOnImport(true) , bAutoCalculateNormalsOnImport(false) , bAutoBuildCollisionOnImport(false) , ImportScale(100) , ExportScale(0.01f)
26 Пустое тело функции.
```

<a id="sym-199364"></a>

## FLidarPointCloudDataBuffer::MarkAsFree

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudShared.cpp, строка 8 · function

```
void FLidarPointCloudDataBuffer::MarkAsFree()
```

AST · строки 8–17

```
10 Если (PendingSize > 0)
12   Вызывает Resize(PendingSize, true)
13   Записывает в PendingSize значение 0
16 Записывает в bInUse значение false
```

<a id="sym-199365"></a>

## FLidarPointCloudDataBuffer::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudShared.cpp, строка 19 · function

```
void FLidarPointCloudDataBuffer::Initialize(const int32 & Size)
```

Передаёт управление Data.AddUninitialized с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Data.AddUninitialized(Size)
```

<a id="sym-199366"></a>

## FLidarPointCloudDataBuffer::Resize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudShared.cpp, строка 24 · function

```
void FLidarPointCloudDataBuffer::Resize(const int32 & NewBufferSize,bool bForce)
```

AST · строки 24–47

```
26 Если (bInUse && !bForce)
30   Записывает в PendingSize значение NewBufferSize
32 Иначе
34   Объявляет — int32 Delta = NewBufferSize - Data.Num();
37   Если (Delta > 0)
39     Вызывает Data.AddUninitialized(Delta)
42   Иначе
44     Вызывает Data.RemoveAtSwap(0, -Delta, EAllowShrinking::Yes)
```

<a id="sym-199367"></a>

## FLidarPointCloudDataBufferManager::FLidarPointCloudDataBufferManager

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudShared.cpp, строка 49 · function

```
FLidarPointCloudDataBufferManager::FLidarPointCloudDataBufferManager(const int32 & BufferSize,const int32 & MaxNumberOfBuffers)
```

AST · строки 49–57

```
50 Инициализирует — : BufferSize(BufferSize) , MaxNumberOfBuffers(MaxNumberOfBuffers) , NumBuffersCreated(1) , Head(FLidarPointCloudDataBuffer()) , Tail(&Head)
56 Вызывает Head.Element.Initialize(BufferSize)
```

<a id="sym-199368"></a>

## FLidarPointCloudDataBufferManager::~FLidarPointCloudDataBufferManager

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudShared.cpp, строка 59 · function

```
FLidarPointCloudDataBufferManager::~FLidarPointCloudDataBufferManager()
```

AST · строки 59–75

```
61 Объявляет — TList<FLidarPointCloudDataBuffer>* Iterator = &Head;
62 Цикл с условием — while (Iterator)
64   Если (Iterator != &Head)
66     Объявляет — TList<FLidarPointCloudDataBuffer>* Tmp = Iterator;
67     Записывает в Iterator значение Iterator->Next
68     Операция — delete Tmp
70   Иначе
72     Записывает в Iterator значение Iterator->Next
```

<a id="sym-199369"></a>

## FLidarPointCloudDataBufferManager::GetFreeBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudShared.cpp, строка 77 · function

```
FLidarPointCloudDataBuffer * FLidarPointCloudDataBufferManager::GetFreeBuffer()
```

AST · строки 77–110

```
79 Объявляет — FLidarPointCloudDataBuffer* OutBuffer = nullptr;
82 Тело цикла — do
84   Объявляет — TList<FLidarPointCloudDataBuffer>* Iterator = &Head;
85   Цикл с условием — while (Iterator)
87     Если (!Iterator->Element.bInUse)
89       Записывает в OutBuffer значение &Iterator->Element
90       Выходит из ближайшего цикла или switch — break;
93     Записывает в Iterator значение Iterator->Next
82 Условие продолжения — (!OutBuffer && MaxNumberOfBuffers > 0 && NumBuffersCreated >= MaxNumberOfBuffers)
98 Если (!OutBuffer)
100   Записывает в Tail->Next значение new TList<FLidarPointCloudDataBuffer>(FLidarPointCloudDataBuffer())
101   Записывает в Tail значение Tail->Next
102   Записывает в OutBuffer значение &Tail->Element
103   Вызывает OutBuffer->Initialize(BufferSize)
104   Операция — ++NumBuffersCreated
107 Записывает в OutBuffer->bInUse значение true
109 Возвращает OutBuffer
```

<a id="sym-199370"></a>

## FLidarPointCloudDataBufferManager::Resize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudShared.cpp, строка 112 · function

```
void FLidarPointCloudDataBufferManager::Resize(const int32 & NewBufferSize)
```

AST · строки 112–128

```
115 Если (BufferSize == NewBufferSize)
117   Завершает вызов без значения
120 Записывает в BufferSize значение NewBufferSize
122 Объявляет — TList<FLidarPointCloudDataBuffer>* Iterator = &Head;
123 Цикл с условием — while (Iterator)
125   Вызывает Iterator->Element.Resize(NewBufferSize)
126   Записывает в Iterator значение Iterator->Next
```

<a id="sym-199371"></a>

## FLidarPointCloudClippingVolumeParams::FLidarPointCloudClippingVolumeParams

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/LidarPointCloudShared.cpp, строка 130 · function

```
FLidarPointCloudClippingVolumeParams::FLidarPointCloudClippingVolumeParams(const ALidarClippingVolume * ClippingVolume)
```

AST · строки 130–140

```
131 Инициализирует — : Mode(ClippingVolume->Mode) , Priority(ClippingVolume->Priority) , Bounds(ClippingVolume->GetBounds().GetBox())
135 Объявляет — const FVector Extent = ClippingVolume->GetActorScale3D() * 100;
136 Записывает в PackedShaderData значение FMatrix( FPlane(ClippingVolume->GetActorLocation(), Mode == ELidarClippingVolumeMode::ClipInside), FPlane(ClippingVolume->GetActorForwardVector(), Extent.X), FPlane(ClippingVolume->GetActorRightVector(), Extent.Y), FPlane(ClippingVolume->GetActorUpVector(), Extent.Z))
```

<a id="sym-199372"></a>

## __anon3d2e304f0111::CalculateNumPermutations

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 12 · function

```
uint64 __anon3d2e304f0111::CalculateNumPermutations(int32 NumPoints)
```

AST · строки 12–15

```
14 Возвращает NumPoints > 4000000 ? UINT64_MAX : NumPoints * (NumPoints - 1) * (NumPoints - 2) / 6
```

<a id="sym-199373"></a>

## __anon3d2e304f0111::MarchingCubes::BuildScaledVertexTable

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 303 · function

```
TArray<uint8> __anon3d2e304f0111::MarchingCubes::BuildScaledVertexTable(float CellSize)
```

AST · строки 303–333

```
305 Объявляет — TArray<uint8> VertexData;
306 Вызывает VertexData.AddUninitialized(NumCombinations * MaxCombinationSize)
308 Объявляет — TArray<FVector3f> TempArray;
309 Объявляет — uint8* VertexDataPtr = VertexData.GetData();
310 Цикл — for (int32 i = 0; i < NumCombinations; ++i)
312   Объявляет — const int8* VertexList = TriangleTable[i];
313   Вызывает TempArray.Reset()
315   Цикл — for (int32 t = 0; t < 16; t += 3)
317     Если (VertexList[t] == -1)
319       Выходит из ближайшего цикла или switch — break;
322     Вызывает TempArray.Add(VertexOffsetTable[VertexList[t + 2]] * CellSize)
323     Вызывает TempArray.Add(VertexOffsetTable[VertexList[t + 1]] * CellSize)
324     Вызывает TempArray.Add(VertexOffsetTable[VertexList[t]] * CellSize)
327   Записывает в *VertexDataPtr++ значение TempArray.Num()
328   Вызывает FMemory::Memcpy(VertexDataPtr, TempArray.GetData(), TempArray.Num() * 12)
329   Обновляет VertexDataPtr операцией += с MaxCombinationSize - 1
332 Возвращает VertexData
```

<a id="sym-199374"></a>

## __anon3d2e304f0111::MarchingCubes::GetNormalsTable

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 336 · function

```
TArray<TArray<FVector3f>> * __anon3d2e304f0111::MarchingCubes::GetNormalsTable()
```

AST · строки 336–376

```
338 Объявляет — static TArray<TArray<FVector3f>> NormalsTable;
340 Если (NormalsTable.Num() == 0)
342   Вызывает NormalsTable.AddDefaulted(NumCombinations)
343   Цикл — for(int32 i = 0; i < NumCombinations; ++i)
345     Объявляет — TArray<FVector3f>& Normals = NormalsTable[i];
346     Вызывает Normals.Reserve(15)
348     Цикл — for(int32 j = 0; j < 15; j += 3)
350       Объявляет — const int8 A = TriangleTable[i][j];
351       Объявляет — const int8 B = TriangleTable[i][j+1];
352       Объявляет — const int8 C = TriangleTable[i][j+2];
354       Если (A > -1)
356         Объявляет — const FVector3f P1 = VertexOffsetTable[A];
357         Объявляет — const FVector3f P2 = VertexOffsetTable[B];
358         Объявляет — const FVector3f P3 = VertexOffsetTable[C];
360         Объявляет — const FVector3f V1 = (P3 - P2).GetSafeNormal();
361         Объявляет — const FVector3f V2 = (P1 - P2).GetSafeNormal();
363         Объявляет — const FVector3f Normal = FVector3f::CrossProduct(V1, V2).GetSafeNormal();
364         Вызывает Normals.Append({Normal, Normal, Normal})
366       Иначе
368         Объявляет — static TArray<FVector3f> EmptyNormal({ FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f::ZeroVector });
369         Вызывает Normals.Append(EmptyNormal)
375 Возвращает &NormalsTable
```

<a id="sym-199375"></a>

## __anon3d2e304f0111::MarchingCubes::CalculateColorLookupTable

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 379 · function

```
void __anon3d2e304f0111::MarchingCubes::CalculateColorLookupTable(int32 GridDimension,TArray<TArray<uint32>> & OutColorTable)
```

AST · строки 379–452

```
381 Объявляет — static TArray<TArray<FIntVector>> MasterColorOffsetTable;
383 Если (MasterColorOffsetTable.Num() == 0)
385   Объявляет — TArray<TArray<FVector3f>>* NormalsTable = GetNormalsTable();
387   Вызывает MasterColorOffsetTable.AddDefaulted(NumCombinations)
388   Цикл — for(int32 i = 0; i < NumCombinations; ++i)
390     Объявляет — TArray<FIntVector>& ColorOffsets = MasterColorOffsetTable[i];
391     Вызывает ColorOffsets.Reserve(15)
393     Цикл — for(int32 j = 0; j < 15; ++j)
395       Объявляет — const int8 Idx = TriangleTable[i][j];
396       Если (Idx > -1)
398         Объявляет — const static FVector3f Corners[8] = { FVector3f(0, 0, 0), FVector3f(1, 0, 0), FVector3f(0, 1, 0), FVector3f(1, 1, 0), FVector3f(0, 0, 1), FVector3f(1, 0, 1), FVector3f(0, 1, 1), FVector3f(1, 1, 1) };
410         Объявляет — const FVector3f P = VertexOffsetTable[Idx];
411         Объявляет — const FVector3f N = -(*NormalsTable)[i][j];
413         Объявляет — float MinDist = FLT_MAX;
414         Объявляет — int32 MinC = 0;
416         Цикл — for(int32 c = 0; c < 8; c++)
418           Объявляет — const FVector3f V = Corners[c] - P;
419           Если (FVector3f::DotProduct(N, V) > 0)
421             Объявляет — const float Dist = V.SizeSquared();
423             Если (Dist < MinDist)
425               Записывает в MinDist значение Dist
426               Записывает в MinC значение c
431         Вызывает ColorOffsets.Emplace((FVector)Corners[MinC])
437 Объявляет — const int32 GridDimensionSq = GridDimension * GridDimension;
439 Вызывает OutColorTable.SetNum(NumCombinations)
440 Цикл — for(int32 i = 0; i < NumCombinations; ++i)
442   Объявляет — TArray<FIntVector>& MasterOffsets = MasterColorOffsetTable[i];
443   Объявляет — TArray<uint32>& ColorOffsets = OutColorTable[i];
444   Вызывает ColorOffsets.SetNumZeroed(MasterOffsets.Num())
446   Цикл — for(int32 j = 0; j < ColorOffsets.Num(); ++j)
448     Объявляет — const FIntVector& MasterOffset = MasterOffsets[j];
449     Записывает в ColorOffsets[j] значение MasterOffset.Z * GridDimensionSq + MasterOffset.Y * GridDimension + MasterOffset.X
```

<a id="sym-199376"></a>

## __anon3d2e304f0111::MarchingCubes::ProcessGrid

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 455 · function

```
void __anon3d2e304f0111::MarchingCubes::ProcessGrid(uint8 * VoxelizedGrid,uint8 * VertexData,FColor * ColorGrid,TArray<TArray<uint32>> & ColorLookupTable,int32 GridDimension,float CellSize,FVector3f VertexOffset,TArray<FVector3f> & OutVertices,TArray<FVector3f> * OutNormals,TArray<FColor> * OutColors)
```

AST · строки 455–542

```
458 Объявляет — TArray<TArray<FVector3f>>* NormalsTable = GetNormalsTable();
460 Объявляет — FVector3f Coords;
461 Объявляет — uint8* Vertices = nullptr;
463 Объявляет — const int32 GridDimensionSq = GridDimension * GridDimension;
465 Объявляет — uint8* Grid = VoxelizedGrid;
466 Объявляет — uint8* GridUp = Grid + GridDimensionSq;
468 Цикл — for (int32 sZ = 0; sZ < GridDimension - 1; ++sZ)
470   Записывает в Coords.Z значение VertexOffset.Z + (sZ + 0.5f) * CellSize
472   Записывает в Grid значение VoxelizedGrid + sZ * GridDimensionSq
473   Записывает в GridUp значение Grid + GridDimensionSq
474   Объявляет — int32 BaseIndex = 0;
476   Цикл — for (int32 sY = 0; sY < GridDimension - 1; ++sY)
478     Записывает в Coords.Y значение VertexOffset.Y + (sY + 0.5f) * CellSize
480     Цикл — for (int32 sX = 0; sX < GridDimension - 1; ++sX, ++BaseIndex)
482       Записывает в Coords.X значение VertexOffset.X + (sX + 0.5f) * CellSize
485       Объявляет — uint8 CubeVariation = 0;
486       Если (Grid[BaseIndex] == 0)
486         Обновляет CubeVariation операцией |= с 1
487       Если (Grid[BaseIndex + 1] == 0)
487         Обновляет CubeVariation операцией |= с 2
488       Если (Grid[BaseIndex + GridDimension + 1] == 0)
488         Обновляет CubeVariation операцией |= с 4
489       Если (Grid[BaseIndex + GridDimension] == 0)
489         Обновляет CubeVariation операцией |= с 8
490       Если (GridUp[BaseIndex] == 0)
490         Обновляет CubeVariation операцией |= с 16
491       Если (GridUp[BaseIndex + 1] == 0)
491         Обновляет CubeVariation операцией |= с 32
492       Если (GridUp[BaseIndex + GridDimension + 1] == 0)
492         Обновляет CubeVariation операцией |= с 64
493       Если (GridUp[BaseIndex + GridDimension] == 0)
493         Обновляет CubeVariation операцией |= с 128
496       Если (CubeVariation == 0 || CubeVariation == 255)
498         Переходит к следующей итерации — continue;
501       Записывает в Vertices значение &VertexData[CubeVariation * MaxCombinationSize]
502       Объявляет — const uint8 NumVertices = Vertices[0];
504       Если (NumVertices == 0)
506         Переходит к следующей итерации — continue;
511       Объявляет — const int32 Offset = OutVertices.AddUninitialized(NumVertices);
512       Цикл — for (FVector3f* Vertex = OutVertices.GetData() + Offset, *SourceData = (FVector3f*)(Vertices + 1), *DataEnd = Vertex + NumVertices; Vertex != DataEnd; ++Vertex, ++SourceData)
514         Записывает в *Vertex значение Coords + *SourceData
519       Если (OutNormals)
521         Объявляет — const int32 Offset = OutNormals->AddUninitialized(NumVertices);
522         Вызывает FMemory::Memcpy(OutNormals->GetData() + Offset, (*NormalsTable)[CubeVariation].GetData(), NumVertices * sizeof(FVector3f))
526       Если (OutColors)
528         Объявляет — const uint32 BaseColorIndex = sZ * GridDimensionSq + BaseIndex;
529         Объявляет — const uint32* LookupTablePtr = ColorLookupTable[CubeVariation].GetData();
530         Объявляет — const int32 Offset = OutColors->AddUninitialized(NumVertices);
531         Объявляет — FColor* ColorsPtr = OutColors->GetData() + Offset;
532         Цикл — for(int32 v = 0; v < NumVertices; ++v)
534           Записывает в *ColorsPtr++ значение ColorGrid[BaseColorIndex + *LookupTablePtr++]
539     Операция — ++BaseIndex
```

<a id="sym-199377"></a>

## __anon3d2e304f0111::MarchingCubes::Run

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 544 · function

```
void __anon3d2e304f0111::MarchingCubes::Run(FLidarPointCloudOctree * Octree,const float & CellSize,bool bUseSelection,TArray<FVector3f> & OutVertices,TArray<FVector3f> * OutNormals,TArray<FColor> * OutColors)
```

AST с фрагментами · строки 544–693

```
546 Объявляет — FScopeBenchmarkTimer Timer("Marching Cubes");
549 Объявляет — const FBox Bounds = Octree->GetBounds().ExpandBy(FVector::OneVector * CellSize, FVector::OneVector * CellSize);
550 Объявляет — const FVector3f BoundsSize = (FVector3f)Bounds.GetSize();
551 Объявляет — const FVector3f LocationOffset = (FVector3f)Octree->GetOwner()->LocationOffset;
554 Объявляет — const int32 BatchSize = GetDefault<ULidarPointCloudSettings>()->MeshingBatchSize;
557 Объявляет — const FIntVector NumSamples((FVector)BoundsSize / ((BatchSize - 1) * CellSize) + 1);
558 Объявляет — const int32 TotalNumSamples = NumSamples.X * NumSamples.Y * NumSamples.Z;
561 Объявляет — const float InversedCellSize = 1 / CellSize;
562 Объявляет — const FBox BaseSamplingBounds(Bounds.Min, Bounds.Min + BatchSize * CellSize);
563 Объявляет — TArray<TArray<uint32>> ColorLookupTable;
564 Вызывает CalculateColorLookupTable(BatchSize, ColorLookupTable)
567 Объявляет — const int32 MaxNumThreads = FMath::Min(FPlatformMisc::NumberOfCoresIncludingHyperthreads() - 1, TotalNumSamples);
568 Объявляет — TArray<TFuture<void>> ThreadResults;
569 Объявляет — FThreadSafeCounter SampleIndex = 0;
572 Объявляет — FCriticalSection VertexLock;
573 Вызывает OutVertices.Empty()
575 Объявляет — TArray<uint8> VertexData = BuildScaledVertexTable(CellSize);
576 Объявляет — uint8* VertexDataPtr = VertexData.GetData();
579 Объявляет — FScopeLock ReleaseLock(&Octree->DataReleaseLock);
581 Вызывает Octree->LoadAllNodes(false)
583 Объявляет — const FLidarPointCloudOctree* OctreeConst = Octree;
586 Цикл — for (int32 t = 0; t < MaxNumThreads && SampleIndex.GetValue() < TotalNumSamples; t++)
588   Вызывает ThreadResults.Add(Async(EAsyncExecution::TaskGraph, [&SampleIndex, bUseSelection, &OutVertices, &VertexLock, VertexDataPtr, BatchSize, OutNormals, OutColors, &ColorLookupTable, TotalNumSamples, NumSamples, BaseSamplingBounds, CellSize, OctreeConst, InversedCellSize, LocationOffset] { // Local caching arrays to reduce number of syncs required TArray<FVector3f> _Vertices; TArray<FVector3f> _Normals; TArray<FVector3f>* _NormalsPtr = OutNormals ? &_Normals : nullptr; TArray<FColor> _Colors; TArray<FColor>* _ColorsPtr = OutColors ? &_Colors : nullptr; const int32 NumCellsSq = BatchSize * BatchSize; const int32 NumCellsCu = NumCellsSq * BatchSize; uint8* VoxelizedGrid = new uint8[NumCellsCu]; FColor* ColorGrid = nullptr; if(OutColors) { ColorGrid = new FColor[NumCellsCu]; } const float OffsetMultiplier = (BatchSize - 1) * CellSize; TArray64<const FLidarPointCloudPoint*> Selection; int32 Index; while ((Index = SampleIndex.Add(1)) < TotalNumSamples) { const int32 W = Index % (NumSamples.X * NumSamples.Y); const FBox SamplingBounds = BaseSamplingBounds.ShiftBy(FVector(W % NumSamples.X, W / NumSamples.X, Index / (NumSamples.X * NumSamples.Y)) * OffsetMultiplier); // Sample the data using the calculated bounds #if WITH_EDITOR if(bUseSelection) { OctreeConst->GetSelectedPointsInBox(Selection, SamplingBounds); } else #endif { OctreeConst->GetPointsInBox(Selection, SamplingBounds, true); } // Skip if no points in selection if (Selection.Num() == 0) { continue; } // Clear existing grids FMemory::Memzero(VoxelizedGrid, NumCellsCu); if(ColorGrid) { FMemory::Memzero(ColorGrid, NumCellsCu * sizeof(FColor)); } // Calculate voxelized grids for (const FLidarPointCloudPoint** Point = Selection.GetData(), **DataEnd = Selection.GetData() + Selection.Num(); Point != DataEnd; ++Point) { // Calculate location relative to sampling bounds const FVector3f Location = (*Point)->Location - (FVector3f)SamplingBounds.Min; // Calculate grid coordinates const FIntVector Grid(FMath::Min(BatchSize - 1, (int32)(Location.X * InversedCellSize)), FMath::Min(BatchSize - 1, (int32)(Location.Y * InversedCellSize)), FMath::Min(BatchSize - 1, (int32)(Location.Z * InversedCellSize))); const int32 GridIndex = Grid.Z * NumCellsSq + Grid.Y * BatchSize + Grid.X; VoxelizedGrid[GridIndex] = 1; if(ColorGrid) { ColorGrid[GridIndex] = (*Point)->Color; } } ProcessGrid(VoxelizedGrid, VertexDataPtr, ColorGrid, ColorLookupTable, BatchSize, CellSize, (FVector3f)SamplingBounds.Min + LocationOffset, _Vertices, _NormalsPtr, _ColorsPtr); } // Clean up delete[] VoxelizedGrid; if(ColorGrid) { delete[] ColorGrid; } // Sync FScopeLock Lock(&VertexLock); OutVertices.Append(_Vertices); if(OutNormals) { OutNormals->Append(_Normals); } if(OutColors) { OutColors->Append(_Colors); } }))
687 Перебор — for (const TFuture<void>& ThreadResult : ThreadResults)
689   Вызывает ThreadResult.Get()
692 Вызывает Octree->ReleaseAllNodes(false)
```

<a id="sym-199378"></a>

## __anon3d2e304f0111::MarchingCubes::Run::__anon3d2e304f0202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 590 · function

```
__anon3d2e304f0111::MarchingCubes::Run::__anon3d2e304f0202
```

Лямбда AST с фрагментами · строки 590–683

```
588 Захват лямбды — [&SampleIndex, bUseSelection, &OutVertices, &VertexLock, VertexDataPtr, BatchSize, OutNormals, OutColors, &ColorLookupTable, TotalNumSamples, NumSamples, BaseSamplingBounds, CellSize, OctreeConst, InversedCellSize, LocationOffset]
592 Объявляет — TArray<FVector3f> _Vertices;
593 Объявляет — TArray<FVector3f> _Normals;
594 Объявляет — TArray<FVector3f>* _NormalsPtr = OutNormals ? &_Normals : nullptr;
595 Объявляет — TArray<FColor> _Colors;
596 Объявляет — TArray<FColor>* _ColorsPtr = OutColors ? &_Colors : nullptr;
598 Объявляет — const int32 NumCellsSq = BatchSize * BatchSize;
599 Объявляет — const int32 NumCellsCu = NumCellsSq * BatchSize;
601 Объявляет — uint8* VoxelizedGrid = new uint8[NumCellsCu];
602 Объявляет — FColor* ColorGrid = nullptr;
603 Если (OutColors)
605   Записывает в ColorGrid значение new FColor[NumCellsCu]
608 Объявляет — const float OffsetMultiplier = (BatchSize - 1) * CellSize;
610 Объявляет — TArray64<const FLidarPointCloudPoint*> Selection;
612 Объявляет — int32 Index;
613 Цикл с условием — while ((Index = SampleIndex.Add(1)) < TotalNumSamples)
615   Объявляет — const int32 W = Index % (NumSamples.X * NumSamples.Y);
616   Объявляет — const FBox SamplingBounds = BaseSamplingBounds.ShiftBy(FVector(W % NumSamples.X, W / NumSamples.X, Index / (NumSamples.X * NumSamples.Y)) * OffsetMultiplier);
619   Ветка препроцессора — #if WITH_EDITOR
620     Если (bUseSelection)
622       Вызывает OctreeConst->GetSelectedPointsInBox(Selection, SamplingBounds)
624     Фрагмент с неоднозначным синтаксисом — else
627   Вызывает OctreeConst->GetPointsInBox(Selection, SamplingBounds, true)
631   Если (Selection.Num() == 0)
633     Переходит к следующей итерации — continue;
637   Вызывает FMemory::Memzero(VoxelizedGrid, NumCellsCu)
638   Если (ColorGrid)
640     Вызывает FMemory::Memzero(ColorGrid, NumCellsCu * sizeof(FColor))
644   Цикл — for (const FLidarPointCloudPoint** Point = Selection.GetData(), **DataEnd = Selection.GetData() + Selection.Num(); Point != DataEnd; ++Point)
647     Объявляет — const FVector3f Location = (*Point)->Location - (FVector3f)SamplingBounds.Min;
650     Объявляет — const FIntVector Grid(FMath::Min(BatchSize - 1, (int32)(Location.X * InversedCellSize)), FMath::Min(BatchSize - 1, (int32)(Location.Y * InversedCellSize)), FMath::Min(BatchSize - 1, (int32)(Location.Z * InversedCellSize)));
652     Объявляет — const int32 GridIndex = Grid.Z * NumCellsSq + Grid.Y * BatchSize + Grid.X;
654     Записывает в VoxelizedGrid[GridIndex] значение 1
656     Если (ColorGrid)
658       Записывает в ColorGrid[GridIndex] значение (*Point)->Color
662   Вызывает ProcessGrid(VoxelizedGrid, VertexDataPtr, ColorGrid, ColorLookupTable, BatchSize, CellSize, (FVector3f)SamplingBounds.Min + LocationOffset, _Vertices, _NormalsPtr, _ColorsPtr)
666 Операция — delete[] VoxelizedGrid
667 Если (ColorGrid)
669   Операция — delete[] ColorGrid
673 Объявляет — FScopeLock Lock(&VertexLock);
674 Вызывает OutVertices.Append(_Vertices)
675 Если (OutNormals)
677   Вызывает OutNormals->Append(_Normals)
679 Если (OutColors)
681   Вызывает OutColors->Append(_Colors)
```

<a id="sym-199379"></a>

## LidarPointCloudMeshing::FMeshBuffers::Init

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 697 · function

```
void LidarPointCloudMeshing::FMeshBuffers::Init(uint32 Capacity,bool bExpandIfNotEmpty,uint32 & OutIndexOffset,uint32 & OutVertexOffset)
```

Границы Ctags · строки 697–712

```
699 Если ((Indices.IsEmpty() && Vertices.IsEmpty()) || !bExpandIfNotEmpty)
701   Записывает в OutIndexOffset значение OutVertexOffset = 0
702   Вызывает Indices.SetNumUninitialized(Capacity)
703   Вызывает Vertices.Reserve(Capacity)
704   Записывает в Bounds значение FBoxSphereBounds(EForceInit::ForceInit)
706 Иначе
708   Записывает в OutIndexOffset значение Indices.AddUninitialized(Capacity)
709   Записывает в OutVertexOffset значение Vertices.Num()
710   Вызывает Vertices.Reserve(Vertices.Num() + Capacity)
```

<a id="sym-199380"></a>

## LidarPointCloudMeshing::FMeshBuffers::ExpandBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 714 · function

```
void LidarPointCloudMeshing::FMeshBuffers::ExpandBounds(const FBox & NewBounds)
```

Границы Ctags · строки 714–718

```
716 Объявляет — const FBoxSphereBounds ConvertedNewBounds(NewBounds);
717 Записывает в Bounds значение Bounds.BoxExtent == FVector::ZeroVector ? ConvertedNewBounds : Bounds + ConvertedNewBounds
```

<a id="sym-199381"></a>

## LidarPointCloudMeshing::FMeshBuffers::NormalizeNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 720 · function

```
void LidarPointCloudMeshing::FMeshBuffers::NormalizeNormals()
```

Границы Ctags · строки 720–726

```
722 Цикл — for (FVertexData *Vertex = Vertices.GetData(), *DataEnd = Vertex + Vertices.Num(); Vertex != DataEnd; ++Vertex)
724   Вызывает Vertex->Normal.Normalize()
```

<a id="sym-199382"></a>

## LidarPointCloudMeshing::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 728 · function

```
void LidarPointCloudMeshing::CalculateNormals(FLidarPointCloudOctree * Octree,FThreadSafeBool * bCancelled,int32 Quality,float Tolerance,TArray64<FLidarPointCloudPoint * > & InPointSelection)
```

AST с фрагментами · строки 728–980

```
731 Операция — struct FSamplingUnit { FVector3f Center; FVector3f Extent; TArray64<FLidarPointCloudPoint*> Points; FLidarPointCloudOctreeNode* Node; FSamplingUnit(const FVector3f& Center, const FVector3f& Extent, FLidarPointCloudOctreeNode* Node) : Center(Center) , Extent(Extent) , Node(Node) { } FSamplingUnit* ConstructChildAtLocation(int32 i) { return new FSamplingUnit(Center + Extent * (FVector3f(-0.5f) + FVector3f((i & 4) == 4, (i & 2) == 2, (i & 1) == 1)), Extent / 2, Node ? Node->GetChildNodeAtLocation(i) : nullptr); } }
751 Объявляет — int32 DesiredNumIterations = Quality;
753 Объявляет — const FLidarPointCloudNormal UpNormal = FVector3f::UpVector;
755 Объявляет — TArray64<int32> Indices;
757 Объявляет — TQueue<FSamplingUnit*> Q;
759 Объявляет — FSamplingUnit* Root = new FSamplingUnit(FVector3f::ZeroVector, Octree->SharedData[0].Extent, Octree->Root);
760 Если (InPointSelection.Num() == 0)
762   Вызывает Octree->GetPoints(Root->Points)
764 Иначе
766   Записывает в Root->Points значение InPointSelection
768 Вызывает Q.Enqueue(Root)
770 Объявляет — FSamplingUnit* SamplingUnit;
771 Цикл с условием — while ((!bCancelled || !*bCancelled) && Q.Dequeue(SamplingUnit))
773   Цикл с условием — while (SamplingUnit->Points.Num() >= 3)
776     Объявляет — FPlane BestPlane(EForceInit::ForceInit);
778     Объявляет — TArray64<FLidarPointCloudPoint*>* Points;
779     Объявляет — bool bDestroyArray = false;
782     Если (SamplingUnit->Node)
784       Записывает в Points значение new TArray64<FLidarPointCloudPoint*>()
785       Вызывает Points->Reserve(SamplingUnit->Node->GetNumPoints())
786       Вызывает FOR(Point, SamplingUnit->Node)
788       Если (!Point->Normal.IsValid())
790         Вызывает Points->Add(Point)
795       Записывает в bDestroyArray значение true
798     Иначе
800       Записывает в Points значение &SamplingUnit->Points
803     Объявляет — TMap<FIntVector, uint32> PlaneModels;
804     Объявляет — FIntVector CurrentModel;
806     Объявляет — TArray64<FLidarPointCloudPoint*>& SelectedPoints = *Points;
808     Объявляет — const int32 NumPoints = SelectedPoints.Num();
809     Объявляет — const int32 MaxPointIndex = NumPoints - 1;
810     Объявляет — const uint32 ConfidenceThreshold = NumPoints * 0.8f;
811     Объявляет — const uint32 ValidThreshold = NumPoints / 2;
813     Вызывает Indices.Reset(Points->Num())
814     Цикл — for (int32 i = 0; i < NumPoints; ++i)
816       Вызывает Indices.Add(i)
819     Объявляет — const int32 NumIterations = FMath::Min((uint64)DesiredNumIterations, CalculateNumPermutations(NumPoints));
820     Цикл — for (int32 i = 0; i < NumIterations; ++i)
823       Тело цикла — do
825         Объявляет — int32 A = FMath::RandRange(0, MaxPointIndex);
826         Объявляет — int32 B = FMath::RandRange(0, MaxPointIndex - 1);
827         Объявляет — int32 C = FMath::RandRange(0, MaxPointIndex - 2);
828         Объявляет — int32 X = Indices[A];
829         Вызывает Indices.RemoveAtSwap(A, EAllowShrinking::No)
830         Объявляет — int32 Y = Indices[B];
831         Вызывает Indices.RemoveAtSwap(B, EAllowShrinking::No)
832         Объявляет — int32 Z = Indices[C];
833         Вызывает Indices.Add(X)
834         Вызывает Indices.Add(Y)
836         Если (X > Y)
838           Если (X > Z)
840             Записывает в CurrentModel.X значение X
841             Записывает в CurrentModel.Y значение Y > Z ? Y : Z
842             Записывает в CurrentModel.Z значение Y > Z ? Z : Y
844           Иначе
846             Записывает в CurrentModel.X значение Z
847             Записывает в CurrentModel.Y значение X
848             Записывает в CurrentModel.Z значение Y
851         Иначе
853           Если (Y > Z)
855             Записывает в CurrentModel.X значение Y
856             Записывает в CurrentModel.Y значение X > Z ? X : Z
857             Записывает в CurrentModel.Z значение X > Z ? Z : X
859           Иначе
861             Записывает в CurrentModel.X значение Z
862             Записывает в CurrentModel.Y значение Y
863             Записывает в CurrentModel.Z значение X
823       Условие продолжения — (PlaneModels.Find(CurrentModel))
868       Объявляет — const FPlane Plane((FVector)SelectedPoints[CurrentModel.X]->Location, (FVector)SelectedPoints[CurrentModel.Y]->Location, (FVector)SelectedPoints[CurrentModel.Z]->Location);
871       Объявляет — uint32 NumInnerPoints = 0;
872       Цикл — for (FLidarPointCloudPoint** Point = SelectedPoints.GetData(), **DataEnd = Point + NumPoints; Point != DataEnd; ++Point)
874         Если (FMath::Abs(Plane.PlaneDot((FVector)(*Point)->Location)) <= Tolerance)
876           Операция — ++NumInnerPoints
881       Если (NumInnerPoints >= ConfidenceThreshold)
883         Записывает в BestPlane значение Plane
884         Выходит из ближайшего цикла или switch — break;
887       Вызывает PlaneModels.Emplace(CurrentModel, NumInnerPoints)
891     Если (BestPlane.W == 0)
893       Записывает в CurrentModel значение FIntVector::NoneValue
896       Объявляет — uint32 NumInnerPoints = ValidThreshold;
897       Перебор — for (TPair<FIntVector, uint32>& Model : PlaneModels)
899         Если (Model.Value > NumInnerPoints)
901           Записывает в CurrentModel значение Model.Key
902           Записывает в NumInnerPoints значение Model.Value
906       Записывает в BestPlane значение CurrentModel != FIntVector::NoneValue ? FPlane((FVector)SelectedPoints[CurrentModel.X]->Location, (FVector)SelectedPoints[CurrentModel.Y]->Location, (FVector)SelectedPoints[CurrentModel.Z]->Location) : FPlane(EForceInit::ForceInit)
910     Если (bDestroyArray)
912       Операция — delete Points
913       Записывает в Points значение nullptr
917     Объявляет — bool bSuccess = false;
919     Если (BestPlane.W != 0)
921       Объявляет — const FLidarPointCloudNormal Normal = BestPlane;
923       Объявляет — int32 PointCount = SamplingUnit->Points.Num();
926       Цикл — for (FLidarPointCloudPoint** DataStart = SamplingUnit->Points.GetData(), **Point = DataStart, **DataEnd = Point + SamplingUnit->Points.Num(); Point != DataEnd; ++Point)
928         Если (FMath::Abs(BestPlane.PlaneDot((FVector)(*Point)->Location)) <= Tolerance)
930           Записывает в (*Point)->Normal значение Normal
931           Операция — --DataEnd
932           Вызывает SamplingUnit->Points.RemoveAtSwap(Point-- - DataStart, EAllowShrinking::No)
936       Записывает в bSuccess значение PointCount - SamplingUnit->Points.Num() > 0
939     Если (!bSuccess)
941       Объявляет — FSamplingUnit* Sublevels[8];
942       Цикл — for (int32 i = 0; i < 8; ++i)
944         Записывает в Sublevels[i] значение SamplingUnit->ConstructChildAtLocation(i)
948       Цикл — for (FLidarPointCloudPoint** Point = SamplingUnit->Points.GetData(), **DataEnd = Point + SamplingUnit->Points.Num(); Point != DataEnd; ++Point)
950         Вызывает Sublevels[((*Point)->Location.X > SamplingUnit->Center.X ? 4 : 0) + ((*Point)->Location.Y > SamplingUnit->Center.Y ? 2 : 0) + ((*Point)->Location.Z > SamplingUnit->Center.Z)]->Points.Add(*Point)
953       Вызывает SamplingUnit->Points.Empty()
956       Цикл — for (int32 i = 0; i < 8; ++i)
958         Если (Sublevels[i]->Points.Num() > 0)
960           Вызывает Q.Enqueue(Sublevels[i])
962         Иначе
964           Операция — delete Sublevels[i]
971   Перебор — for (FLidarPointCloudPoint* P : SamplingUnit->Points)
973     Записывает в P->Normal значение UpNormal
977   Операция — delete SamplingUnit
978   Записывает в SamplingUnit значение nullptr
```

<a id="sym-199383"></a>

## LidarPointCloudMeshing::CalculateNormals::FSamplingUnit::FSamplingUnit

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 738 · function

```
LidarPointCloudMeshing::CalculateNormals::FSamplingUnit::FSamplingUnit(const FVector3f & Center,const FVector3f & Extent,FLidarPointCloudOctreeNode * Node)
```

AST · строки 738–743

```
739 Инициализирует — : Center(Center) , Extent(Extent) , Node(Node)
742 Пустое тело функции.
```

<a id="sym-199384"></a>

## LidarPointCloudMeshing::CalculateNormals::FSamplingUnit::ConstructChildAtLocation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 745 · function

```
FSamplingUnit * LidarPointCloudMeshing::CalculateNormals::FSamplingUnit::ConstructChildAtLocation(int32 i)
```

AST · строки 745–748

```
747 Возвращает new FSamplingUnit(Center + Extent * (FVector3f(-0.5f) + FVector3f((i & 4) == 4, (i & 2) == 2, (i & 1) == 1)), Extent / 2, Node ? Node->GetChildNodeAtLocation(i) : nullptr)
```

<a id="sym-199385"></a>

## LidarPointCloudMeshing::BuildCollisionMesh

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 982 · function

```
void LidarPointCloudMeshing::BuildCollisionMesh(FLidarPointCloudOctree * Octree,const float & CellSize,FTriMeshCollisionData * CollisionMesh)
```

AST · строки 982–1012

```
984 Если (!CollisionMesh)
986   Завершает вызов без значения
989 Объявляет — TArray<FVector3f> Vertices;
990 Вызывает MarchingCubes::Run(Octree, CellSize, false, Vertices, nullptr, nullptr)
992 Объявляет — FScopeBenchmarkTimer Timer("Exporting Collision Data");
994 Вызывает CollisionMesh->Vertices.Empty(Vertices.Num())
995 Вызывает CollisionMesh->Indices.Empty(Vertices.Num() / 3)
996 Вызывает CollisionMesh->Indices.AddUninitialized(Vertices.Num() / 3)
998 Объявляет — bool bInSet = false;
999 Объявляет — TSet<FVector3f> TmpVertexData;
1000 Вызывает TmpVertexData.Reserve(Vertices.Num())
1001 Объявляет — uint32* IndicesPtr = (uint32*)CollisionMesh->Indices.GetData();
1002 Цикл — for (FVector3f *Vertex = Vertices.GetData(), *DataEnd = Vertex + Vertices.Num(); Vertex != DataEnd; ++Vertex, ++IndicesPtr)
1004   Записывает в *IndicesPtr значение TmpVertexData.Add(*Vertex, &bInSet).AsInteger()
1005   Если (!bInSet)
1007     Вызывает CollisionMesh->Vertices.Add(*Vertex)
1011 Вызывает CollisionMesh->Vertices.Shrink()
```

<a id="sym-199386"></a>

## LidarPointCloudMeshing::BuildStaticMeshBuffers

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Meshing/LidarPointCloudMeshing.cpp, строка 1014 · function

```
void LidarPointCloudMeshing::BuildStaticMeshBuffers(FLidarPointCloudOctree * Octree,const float & CellSize,bool bUseSelection,FMeshBuffers * OutMeshBuffers,const FTransform & Transform)
```

AST · строки 1014–1059

```
1016 Если (OutMeshBuffers == nullptr)
1018   Завершает вызов без значения
1021 Объявляет — TArray<FVector3f> Vertices;
1022 Объявляет — TArray<FVector3f> Normals;
1023 Объявляет — TArray<FColor> Colors;
1024 Вызывает MarchingCubes::Run(Octree, CellSize, bUseSelection, Vertices, &Normals, &Colors)
1026 Объявляет — FScopeBenchmarkTimer Timer("Building Static Mesh Buffers");
1028 Объявляет — FBox Bounds(EForceInit::ForceInit);
1029 Объявляет — uint32 IndexOffset;
1030 Объявляет — uint32 VertexOffset;
1031 Вызывает OutMeshBuffers->Init(Vertices.Num(), true, IndexOffset, VertexOffset)
1034 Объявляет — const FTransform3f Transform3f = (FTransform3f)Transform;
1036 Объявляет — bool bInSet = false;
1037 Объявляет — TSet<FIntVector3> TmpVertexData;
1038 Вызывает TmpVertexData.Reserve(Vertices.Num())
1039 Объявляет — uint32* IndicesPtr = OutMeshBuffers->Indices.GetData() + IndexOffset;
1040 Объявляет — FVector3f* NormalsPtr = Normals.GetData();
1041 Объявляет — FColor* ColorsPtr = Colors.GetData();
1042 Цикл — for (FVector3f *Vertex = Vertices.GetData(), *DataEnd = Vertex + Vertices.Num(); Vertex != DataEnd; ++Vertex, ++IndicesPtr, ++NormalsPtr, ++ColorsPtr)
1044   Записывает в *IndicesPtr значение TmpVertexData.Add(FIntVector3((FVector)(*Vertex * 100)), &bInSet).AsInteger() + VertexOffset
1045   Если (bInSet)
1047     Обновляет OutMeshBuffers->Vertices[*IndicesPtr].Normal операцией += с *NormalsPtr
1049   Иначе
1051     Объявляет — const FVector3f Location = Transform3f.TransformPosition(*Vertex);
1052     Вызывает OutMeshBuffers->Vertices.Emplace(Location, *NormalsPtr, *ColorsPtr)
1053     Обновляет Bounds операцией += с (FVector)Location
1055 Операция — ;
1057 Вызывает OutMeshBuffers->ExpandBounds(Bounds)
1058 Вызывает OutMeshBuffers->NormalizeNormals()
```

<a id="sym-199387"></a>

## FLidarPointCloudIndexBuffer::Resize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 32 · function

```
void FLidarPointCloudIndexBuffer::Resize(const uint32 & RequestedCapacity)
```

AST · строки 32–43

```
35 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
37 Если (Capacity != RequestedCapacity)
39   Вызывает ReleaseResource()
40   Записывает в Capacity значение RequestedCapacity
41   Вызывает InitResource(RHICmdList)
```

<a id="sym-199388"></a>

## FLidarPointCloudIndexBuffer::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 45 · function

```
void FLidarPointCloudIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 45–74

```
47 Записывает в PointOffset значение Capacity * 6
49 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex<uint32>(TEXT("FLidarPointCloudIndexBuffer"), Capacity * 7) .AddUsage(EBufferUsageFlags::Dynamic) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
55 Объявляет — TRHIBufferInitializer<uint32> Data = RHICmdList.CreateBufferInitializer(CreateDesc);
57 Цикл — for (uint32 i = 0, idx = 0; i < Capacity; i++)
59   Объявляет — const uint32 v = i * 4;
62   Записывает в Data[idx++] значение v
63   Записывает в Data[idx++] значение v + 1
64   Записывает в Data[idx++] значение v + 2
65   Записывает в Data[idx++] значение v
66   Записывает в Data[idx++] значение v + 2
67   Записывает в Data[idx++] значение v + 3
70   Записывает в Data[PointOffset + i] значение v
73 Записывает в IndexBufferRHI значение Data.Finalize()
```

<a id="sym-199389"></a>

## FLidarPointCloudRenderBuffer::Resize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 78 · function

```
void FLidarPointCloudRenderBuffer::Resize(const uint32 & RequestedCapacity)
```

AST · строки 78–93

```
81 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
83 Если (Capacity != RequestedCapacity)
85   Вызывает ReleaseResource()
86   Записывает в Capacity значение RequestedCapacity
87   Вызывает InitResource(RHICmdList)
89 Иначе
89   Если (!IsInitialized())
91     Вызывает InitResource(RHICmdList)
```

<a id="sym-199390"></a>

## FLidarPointCloudRenderBuffer::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 95 · function

```
void FLidarPointCloudRenderBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 95–112

```
97 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint32>(TEXT("FLidarPointCloudRenderBuffer"), Capacity) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic) .DetermineInitialState();
102 Записывает в Buffer значение RHICmdList.CreateBuffer(CreateDesc)
103 Записывает в SRV значение RHICmdList.CreateShaderResourceView( Buffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
109 Объявляет — FLidarPointCloudVertexFactoryUniformShaderParameters UniformParameters;
110 Записывает в UniformParameters.VertexFetch_Buffer значение SRV
111 Записывает в UniformBuffer значение TUniformBufferRef<FLidarPointCloudVertexFactoryUniformShaderParameters>::CreateUniformBufferImmediate(UniformParameters, UniformBuffer_MultiFrame)
```

<a id="sym-199391"></a>

## FLidarPointCloudRenderBuffer::ReleaseRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 114 · function

```
void FLidarPointCloudRenderBuffer::ReleaseRHI()
```

AST · строки 114–130

```
117 Вызывает check(IsInRenderingThread())
119 Если (UniformBuffer.IsValid())
121   Вызывает UniformBuffer.SafeRelease()
124 Если (Buffer)
126   Вызывает Buffer.SafeRelease()
129 Вызывает SRV.SafeRelease()
```

<a id="sym-199392"></a>

## FLidarPointCloudRenderBuffer::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 132 · function

```
void FLidarPointCloudRenderBuffer::Initialize(FLidarPointCloudPoint * Data,int32 NumPoints)
```

AST · строки 132–145

```
134 Вызывает Resize(NumPoints * 5)
136 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
138 Объявляет — uint8* StructuredBuffer = (uint8*)RHICmdList.LockBuffer(Buffer, 0, NumPoints * sizeof(FLidarPointCloudPoint), RLM_WriteOnly);
139 Цикл — for (FLidarPointCloudPoint* P = Data, *DataEnd = P + NumPoints; P != DataEnd; ++P)
141   Вызывает FMemory::Memcpy(StructuredBuffer, P, sizeof(FLidarPointCloudPoint))
142   Обновляет StructuredBuffer операцией += с sizeof(FLidarPointCloudPoint)
144 Вызывает RHICmdList.UnlockBuffer(Buffer)
```

<a id="sym-199393"></a>

## FLidarPointCloudRayTracingGeometry::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 149 · function

```
void FLidarPointCloudRayTracingGeometry::Initialize(int32 NumPoints)
```

AST · строки 149–177

```
151 Ветка препроцессора — #if RHI_RAYTRACING
152   Если (IsInitialized())
154     Вызывает ReleaseResource()
157   Записывает в NumPrimitives значение NumPoints * 2
158   Записывает в NumVertices значение NumPoints * 4
160   Объявляет — FRayTracingGeometryInitializer NewInitializer;
161   Записывает в NewInitializer.IndexBuffer значение GLidarPointCloudIndexBuffer.IndexBufferRHI
162   Записывает в NewInitializer.TotalPrimitiveCount значение NumPrimitives
163   Записывает в NewInitializer.GeometryType значение RTGT_Triangles
164   Записывает в NewInitializer.bFastBuild значение true
165   Записывает в NewInitializer.bAllowUpdate значение true
167   Объявляет — FRayTracingGeometrySegment Segment;
168   Записывает в Segment.VertexBuffer значение nullptr
169   Записывает в Segment.NumPrimitives значение NumPrimitives
170   Записывает в Segment.MaxVertices значение NumVertices
171   Вызывает NewInitializer.Segments.Add(Segment)
173   Вызывает SetInitializer(MoveTemp(NewInitializer))
175   Вызывает InitResource(FRHICommandListImmediate::Get())
```

<a id="sym-199394"></a>

## FLidarPointCloudBatchElementUserData::FLidarPointCloudBatchElementUserData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 181 · function

```
FLidarPointCloudBatchElementUserData::FLidarPointCloudBatchElementUserData()
```

AST · строки 181–197

```
182 Инициализирует — : SelectionColor(FVector::OneVector) , NumClippingVolumes(0) , bStartClipped(false)
186 Цикл — for (int32 i = 0; i < 16; ++i)
188   Записывает в ClippingVolume[i] значение FMatrix44f(FPlane4f(FVector3f::ZeroVector, 0), FPlane4f(FVector3f::ForwardVector, FLT_MAX), FPlane4f(FVector3f::RightVector, FLT_MAX), FPlane4f(FVector3f::UpVector, FLT_MAX))
194 Ветка препроцессора — #if WITH_EDITOR
195   Записывает в SelectionColor значение FVector3f(GetDefault<UEditorStyleSettings>()->SelectionColor.ToFColor(true))
```

<a id="sym-199395"></a>

## FLidarPointCloudBatchElementUserData::SetClassificationColors

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 199 · function

```
void FLidarPointCloudBatchElementUserData::SetClassificationColors(const TMap<int32,FLinearColor> & InClassificationColors)
```

AST · строки 199–206

```
201 Цикл — for (int32 i = 0; i < 32; ++i)
203   Объявляет — const FLinearColor* Color = InClassificationColors.Find(i);
204   Записывает в ClassificationColors[i] значение Color ? FVector4f(*Color) : FVector4f(1, 1, 1)
```

<a id="sym-199396"></a>

## FLidarPointCloudVertexFactoryShaderParameters::Bind

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 210 · function

```
void FLidarPointCloudVertexFactoryShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 210–245

```
212 Вызывает BINDPARAM(TreeBuffer)
213 Вызывает BINDPARAM(bEditorView)
214 Вызывает BINDPARAM(SelectionColor)
215 Вызывает BINDPARAM(LocationOffset)
216 Вызывает BINDPARAM(RootCellSize)
217 Вызывает BINDPARAM(RootExtent)
218 Вызывает BINDPARAM(bUsePerPointScaling)
219 Вызывает BINDPARAM(VirtualDepth)
220 Вызывает BINDPARAM(SpriteSizeMultiplier)
221 Вызывает BINDPARAM(ReversedVirtualDepthMultiplier)
222 Вызывает BINDPARAM(ViewRightVector)
223 Вызывает BINDPARAM(ViewUpVector)
224 Вызывает BINDPARAM(bUseCameraFacing)
225 Вызывает BINDPARAM(bUseScreenSizeScaling)
226 Вызывает BINDPARAM(bUseStaticBuffers)
227 Вызывает BINDPARAM(BoundsSize)
228 Вызывает BINDPARAM(ElevationColorBottom)
229 Вызывает BINDPARAM(ElevationColorTop)
230 Вызывает BINDPARAM(bUseCircle)
231 Вызывает BINDPARAM(bUseColorOverride)
232 Вызывает BINDPARAM(bUseElevationColor)
233 Вызывает BINDPARAM(Offset)
234 Вызывает BINDPARAM(Contrast)
235 Вызывает BINDPARAM(Saturation)
236 Вызывает BINDPARAM(Gamma)
237 Вызывает BINDPARAM(Tint)
238 Вызывает BINDPARAM(IntensityInfluence)
239 Вызывает BINDPARAM(bUseClassification)
240 Вызывает BINDPARAM(bUseClassificationAlpha)
241 Вызывает BINDPARAM(ClassificationColors)
242 Вызывает BINDPARAM(ClippingVolume)
243 Вызывает BINDPARAM(NumClippingVolumes)
244 Вызывает BINDPARAM(bStartClipped)
```

<a id="sym-199397"></a>

## FLidarPointCloudVertexFactoryShaderParameters::GetElementShaderBindings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 247 · function

```
void FLidarPointCloudVertexFactoryShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 247–292

```
250 Объявляет — FRHIUniformBuffer* VertexFactoryUniformBuffer = static_cast<FRHIUniformBuffer*>(BatchElement.VertexFactoryUserData);
251 Объявляет — FLidarPointCloudBatchElementUserData* UserData = (FLidarPointCloudBatchElementUserData*)BatchElement.UserData;
253 Вызывает SETSRVPARAM(TreeBuffer)
255 Если (VertexFactoryUniformBuffer)
257   Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FLidarPointCloudVertexFactoryUniformShaderParameters>(), VertexFactoryUniformBuffer)
260 Вызывает SETPARAM(bEditorView)
261 Вызывает SETPARAM(SelectionColor)
262 Вызывает SETPARAM(LocationOffset)
263 Вызывает SETPARAM(RootCellSize)
264 Вызывает SETPARAM(RootExtent)
265 Вызывает SETPARAM(bUsePerPointScaling)
266 Вызывает SETPARAM(VirtualDepth)
267 Вызывает SETPARAM(SpriteSizeMultiplier)
268 Вызывает SETPARAM(ReversedVirtualDepthMultiplier)
269 Вызывает SETPARAM(ViewRightVector)
270 Вызывает SETPARAM(ViewUpVector)
271 Вызывает SETPARAM(bUseCameraFacing)
272 Вызывает SETPARAM(bUseScreenSizeScaling)
273 Вызывает SETPARAM(bUseStaticBuffers)
274 Вызывает SETPARAM(BoundsSize)
275 Вызывает SETPARAM(ElevationColorBottom)
276 Вызывает SETPARAM(ElevationColorTop)
277 Вызывает SETPARAM(bUseCircle)
278 Вызывает SETPARAM(bUseColorOverride)
279 Вызывает SETPARAM(bUseElevationColor)
280 Вызывает SETPARAM(Offset)
281 Вызывает SETPARAM(Contrast)
282 Вызывает SETPARAM(Saturation)
283 Вызывает SETPARAM(Gamma)
284 Вызывает SETPARAM(Tint)
285 Вызывает SETPARAM(IntensityInfluence)
286 Вызывает SETPARAM(bUseClassification)
287 Вызывает SETPARAM(bUseClassificationAlpha)
288 Вызывает SETPARAM(ClassificationColors)
289 Вызывает SETPARAM(ClippingVolume)
290 Вызывает SETPARAM(NumClippingVolumes)
291 Вызывает SETPARAM(bStartClipped)
```

<a id="sym-199398"></a>

## FLidarPointCloudVertexFactoryBase::ShouldCompilePermutation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 294 · function

```
bool FLidarPointCloudVertexFactoryBase::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 294–298

```
296 Возвращает (IsPCPlatform(Parameters.Platform) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && Parameters.MaterialParameters.MaterialDomain == MD_Surface && Parameters.MaterialParameters.bIsUsedWithLidarPointCloud) || Parameters.MaterialParameters.bIsSpecialEngineMaterial
```

<a id="sym-199399"></a>

## FLidarPointCloudVertexFactoryBase::ModifyCompilationEnvironment

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 300 · function

```
void FLidarPointCloudVertexFactoryBase::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 300–304

```
303 Вызывает OutEnvironment.SetDefine(TEXT("RAY_TRACING_DYNAMIC_MESH_IN_LOCAL_SPACE"), TEXT("1"))
```

<a id="sym-199400"></a>

## FLidarPointCloudVertexFactoryBase::GetVertexBufferSRV

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 306 · function

```
FShaderResourceViewRHIRef FLidarPointCloudVertexFactoryBase::GetVertexBufferSRV()
```

AST · строки 306–309

```
308 Возвращает GDummyLidarPointCloudRenderBuffer.SRV
```

<a id="sym-199401"></a>

## FLidarPointCloudVertexFactoryBase::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 311 · function

```
void FLidarPointCloudVertexFactoryBase::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 311–319

```
313 Объявляет — FLidarPointCloudVertexFactoryUniformShaderParameters UniformParameters;
314 Записывает в UniformParameters.VertexFetch_Buffer значение GetVertexBufferSRV()
315 Если (UniformParameters.VertexFetch_Buffer)
317   Записывает в UniformBuffer значение TUniformBufferRef<FLidarPointCloudVertexFactoryUniformShaderParameters>::CreateUniformBufferImmediate(UniformParameters, UniformBuffer_MultiFrame)
```

<a id="sym-199402"></a>

## FLidarPointCloudVertexFactoryBase::ReleaseRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 321 · function

```
void FLidarPointCloudVertexFactoryBase::ReleaseRHI()
```

AST · строки 321–325

```
323 Вызывает UniformBuffer.SafeRelease()
324 Вызывает FVertexFactory::ReleaseRHI()
```

<a id="sym-199403"></a>

## FLidarPointCloudVertexFactory::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 327 · function

```
void FLidarPointCloudVertexFactory::Initialize(FLidarPointCloudPoint * Data,int32 NumPoints)
```

AST · строки 327–338

```
329 Если (IsInitialized())
331   Вызывает ReleaseResource()
334 Записывает в VertexBuffer.Data значение Data
335 Записывает в VertexBuffer.NumPoints значение NumPoints
337 Вызывает InitResource(FRHICommandListImmediate::Get())
```

<a id="sym-199404"></a>

## FLidarPointCloudVertexFactory::FPointCloudVertexBuffer::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 340 · function

```
void FLidarPointCloudVertexFactory::FPointCloudVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

Границы Ctags · строки 340–367

```
342 Объявляет — const uint32 BufferSize = NumPoints * 4 * sizeof(FLidarPointCloudPoint);
344 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("FPointCloudVertexBuffer"), BufferSize, sizeof(FLidarPointCloudPoint), EBufferUsageFlags::VertexBuffer) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
350 Объявляет — TRHIBufferInitializer<FLidarPointCloudPoint> InitialData = RHICmdList.CreateBufferInitializer(CreateDesc);
352 Объявляет — FLidarPointCloudPoint* Dest = InitialData.GetWritableData();
353 Цикл — for (int32 i = 0; i < NumPoints; ++i, ++Data)
355   Вызывает FMemory::Memcpy(Dest, Data, sizeof(FLidarPointCloudPoint))
355   Операция — Dest++
356   Вызывает FMemory::Memcpy(Dest, Data, sizeof(FLidarPointCloudPoint))
356   Операция — Dest++
357   Вызывает FMemory::Memcpy(Dest, Data, sizeof(FLidarPointCloudPoint))
357   Операция — Dest++
358   Вызывает FMemory::Memcpy(Dest, Data, sizeof(FLidarPointCloudPoint))
358   Операция — Dest++
361 Записывает в VertexBufferRHI значение InitialData.Finalize()
362 Записывает в VertexBufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
```

<a id="sym-199405"></a>

## FLidarPointCloudVertexFactory::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 369 · function

```
void FLidarPointCloudVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 369–380

```
371 Вызывает VertexBuffer.InitResource(RHICmdList)
373 Объявляет — FVertexDeclarationElementList Elements;
374 Вызывает Elements.Add(AccessStreamComponent(FVertexStreamComponent(&VertexBuffer, 0, sizeof(FLidarPointCloudPoint), VET_Float3), 0))
375 Вызывает Elements.Add(AccessStreamComponent(FVertexStreamComponent(&VertexBuffer, 12, sizeof(FLidarPointCloudPoint), VET_Color), 1))
376 Вызывает Elements.Add(AccessStreamComponent(FVertexStreamComponent(&VertexBuffer, 16, sizeof(FLidarPointCloudPoint), VET_UInt), 2))
377 Вызывает InitDeclaration(Elements)
379 Вызывает FLidarPointCloudVertexFactoryBase::InitRHI(RHICmdList)
```

<a id="sym-199406"></a>

## FLidarPointCloudVertexFactory::ReleaseRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 382 · function

```
void FLidarPointCloudVertexFactory::ReleaseRHI()
```

AST · строки 382–386

```
384 Вызывает FLidarPointCloudVertexFactoryBase::ReleaseRHI()
385 Вызывает VertexBuffer.ReleaseResource()
```

<a id="sym-199407"></a>

## FLidarPointCloudSharedVertexFactory::FPointCloudVertexBuffer::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 388 · function

```
void FLidarPointCloudSharedVertexFactory::FPointCloudVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

Границы Ctags · строки 388–397

```
390 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FPointCloudVertexBuffer"), sizeof(FVector)) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionZeroData();
396 Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-199408"></a>

## FLidarPointCloudSharedVertexFactory::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 399 · function

```
void FLidarPointCloudSharedVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 399–410

```
401 Вызывает VertexBuffer.InitResource(RHICmdList)
403 Объявляет — FVertexDeclarationElementList Elements;
404 Вызывает Elements.Add(AccessStreamComponent(FVertexStreamComponent(&VertexBuffer, 0, 0, VET_Float3), 0))
405 Вызывает Elements.Add(AccessStreamComponent(FVertexStreamComponent(&VertexBuffer, 0, 0, VET_Color), 1))
406 Вызывает Elements.Add(AccessStreamComponent(FVertexStreamComponent(&VertexBuffer, 0, 0, VET_Color), 2))
407 Вызывает InitDeclaration(Elements)
409 Вызывает FLidarPointCloudVertexFactoryBase::InitRHI(RHICmdList)
```

<a id="sym-199409"></a>

## FLidarPointCloudSharedVertexFactory::ReleaseRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 412 · function

```
void FLidarPointCloudSharedVertexFactory::ReleaseRHI()
```

AST · строки 412–416

```
414 Вызывает FLidarPointCloudVertexFactoryBase::ReleaseRHI()
415 Вызывает VertexBuffer.ReleaseResource()
```

<a id="sym-199410"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 418 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FLidarPointCloudVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-199411"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 420 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FLidarPointCloudVertexFactoryBase,SF_Vertex,FLidarPointCloudVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-199412"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 422 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FLidarPointCloudVertexFactoryBase,SF_Compute,FLidarPointCloudVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-199413"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.cpp, строка 423 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FLidarPointCloudVertexFactoryBase,SF_RayHitGroup,FLidarPointCloudVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-199414"></a>

## FLidarPointCloudBuffer::FLidarPointCloudBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 26 · function

```
FLidarPointCloudBuffer::FLidarPointCloudBuffer()
```

AST · строки 26–26

```
26 Инициализирует — : FLidarPointCloudBuffer(100000)
26 Пустое тело функции.
```

<a id="sym-199415"></a>

## FLidarPointCloudBuffer::FLidarPointCloudBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 27 · function

```
FLidarPointCloudBuffer::FLidarPointCloudBuffer(uint32 Capacity)
```

AST · строки 27–27

```
27 Инициализирует — : Capacity(Capacity)
27 Пустое тело функции.
```

<a id="sym-199416"></a>

## FLidarPointCloudBuffer::Resize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 30 · prototype

```
void FLidarPointCloudBuffer::Resize(const uint32 & RequestedCapacity)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-199417"></a>

## FLidarPointCloudBuffer::GetCapacity

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 32 · function

```
uint32 FLidarPointCloudBuffer::GetCapacity() const
```

AST · строки 32–32

```
32 Возвращает Capacity
```

<a id="sym-199418"></a>

## FLidarPointCloudIndexBuffer::FLidarPointCloudIndexBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 44 · function

```
FLidarPointCloudIndexBuffer::FLidarPointCloudIndexBuffer()
```

AST · строки 44–44

```
44 Инициализирует — : FLidarPointCloudBuffer(100000)
44 Пустое тело функции.
```

<a id="sym-199419"></a>

## FLidarPointCloudIndexBuffer::Resize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 48 · prototype

```
void FLidarPointCloudIndexBuffer::Resize(const uint32 & RequestedCapacity)
```

[Разбор связанной реализации](symbols-0200.md#sym-199387)

<a id="sym-199420"></a>

## FLidarPointCloudIndexBuffer::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 49 · prototype

```
void FLidarPointCloudIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0200.md#sym-199388)

<a id="sym-199421"></a>

## FLidarPointCloudRenderBuffer::FLidarPointCloudRenderBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 58 · function

```
FLidarPointCloudRenderBuffer::FLidarPointCloudRenderBuffer()
```

AST · строки 58–58

```
58 Инициализирует — : FLidarPointCloudBuffer()
58 Пустое тело функции.
```

<a id="sym-199422"></a>

## FLidarPointCloudRenderBuffer::FLidarPointCloudRenderBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 59 · function

```
FLidarPointCloudRenderBuffer::FLidarPointCloudRenderBuffer(uint32 Capacity)
```

AST · строки 59–59

```
59 Инициализирует — : FLidarPointCloudBuffer(Capacity)
59 Пустое тело функции.
```

<a id="sym-199423"></a>

## FLidarPointCloudRenderBuffer::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 61 · prototype

```
void FLidarPointCloudRenderBuffer::Initialize(FLidarPointCloudPoint * Data,int32 NumPoints)
```

[Разбор связанной реализации](symbols-0200.md#sym-199392)

<a id="sym-199424"></a>

## FLidarPointCloudRenderBuffer::GetUniformBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 63 · function

```
FRHIUniformBuffer * FLidarPointCloudRenderBuffer::GetUniformBuffer() const
```

Возвращает результат UniformBuffer.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает UniformBuffer.GetReference()
```

<a id="sym-199425"></a>

## FLidarPointCloudRenderBuffer::Resize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 70 · prototype

```
void FLidarPointCloudRenderBuffer::Resize(const uint32 & RequestedCapacity)
```

[Разбор связанной реализации](symbols-0200.md#sym-199389)

<a id="sym-199426"></a>

## FLidarPointCloudRenderBuffer::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 71 · prototype

```
void FLidarPointCloudRenderBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0200.md#sym-199390)

<a id="sym-199427"></a>

## FLidarPointCloudRenderBuffer::ReleaseRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 72 · prototype

```
void FLidarPointCloudRenderBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0200.md#sym-199391)

<a id="sym-199428"></a>

## FLidarPointCloudRayTracingGeometry::FLidarPointCloudRayTracingGeometry

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 81 · function

```
FLidarPointCloudRayTracingGeometry::FLidarPointCloudRayTracingGeometry()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-199429"></a>

## FLidarPointCloudRayTracingGeometry::~FLidarPointCloudRayTracingGeometry

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 82 · function

```
FLidarPointCloudRayTracingGeometry::~FLidarPointCloudRayTracingGeometry()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-199430"></a>

## FLidarPointCloudRayTracingGeometry::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 84 · prototype

```
void FLidarPointCloudRayTracingGeometry::Initialize(int32 NumPoints)
```

[Разбор связанной реализации](symbols-0200.md#sym-199393)

<a id="sym-199431"></a>

## FLidarPointCloudRayTracingGeometry::GetNumVertices

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 86 · function

```
uint32 FLidarPointCloudRayTracingGeometry::GetNumVertices() const
```

AST · строки 86–86

```
86 Возвращает NumVertices
```

<a id="sym-199432"></a>

## FLidarPointCloudRayTracingGeometry::GetNumPrimitives

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 87 · function

```
uint32 FLidarPointCloudRayTracingGeometry::GetNumPrimitives() const
```

AST · строки 87–87

```
87 Возвращает NumPrimitives
```

<a id="sym-199433"></a>

## FLidarPointCloudRayTracingGeometry::GetBufferSize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 88 · function

```
uint32 FLidarPointCloudRayTracingGeometry::GetBufferSize() const
```

AST · строки 88–88

```
88 Возвращает NumVertices * sizeof(FLidarPointCloudPoint)
```

<a id="sym-199434"></a>

## FLidarPointCloudBatchElementUserData::FLidarPointCloudBatchElementUserData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 134 · prototype

```
FLidarPointCloudBatchElementUserData::FLidarPointCloudBatchElementUserData()
```

[Разбор связанной реализации](symbols-0200.md#sym-199394)

<a id="sym-199435"></a>

## FLidarPointCloudBatchElementUserData::SetClassificationColors

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 136 · prototype

```
void FLidarPointCloudBatchElementUserData::SetClassificationColors(const TMap<int32,FLinearColor> & InClassificationColors)
```

[Разбор связанной реализации](symbols-0200.md#sym-199395)

<a id="sym-199436"></a>

## FLidarPointCloudVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 144 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(FLidarPointCloudVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-199437"></a>

## FLidarPointCloudVertexFactoryShaderParameters::Bind

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 147 · prototype

```
void FLidarPointCloudVertexFactoryShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

[Разбор связанной реализации](symbols-0200.md#sym-199396)

<a id="sym-199438"></a>

## FLidarPointCloudVertexFactoryShaderParameters::GetElementShaderBindings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 148 · prototype

```
void FLidarPointCloudVertexFactoryShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199397)

<a id="sym-199439"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 151 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderResourceParameter,TreeBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199440"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 152 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bEditorView)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199441"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 153 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,SelectionColor)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199442"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 154 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,LocationOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199443"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 155 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,RootCellSize)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199444"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 156 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,RootExtent)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199445"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 157 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bUsePerPointScaling)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199446"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 158 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,VirtualDepth)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199447"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 159 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,SpriteSizeMultiplier)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199448"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 160 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,ReversedVirtualDepthMultiplier)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199449"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 161 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,ViewRightVector)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199450"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 162 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,ViewUpVector)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199451"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 163 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bUseCameraFacing)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199452"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 164 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bUseScreenSizeScaling)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199453"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 165 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bUseStaticBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199454"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 166 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,BoundsSize)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199455"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 167 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,ElevationColorBottom)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199456"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 168 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,ElevationColorTop)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199457"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 169 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bUseCircle)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199458"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 170 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bUseColorOverride)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199459"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 171 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bUseElevationColor)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199460"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 172 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,Offset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199461"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 173 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,Contrast)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199462"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 174 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,Saturation)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199463"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 175 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,Gamma)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199464"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 176 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,Tint)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199465"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 177 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,IntensityInfluence)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199466"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 178 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bUseClassification)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199467"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 179 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bUseClassificationAlpha)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199468"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 180 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,ClassificationColors)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199469"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 181 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,ClippingVolume)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199470"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 182 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,NumClippingVolumes)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199471"></a>

## FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 183 · prototype

```
FLidarPointCloudVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,bStartClipped)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-199472"></a>

## FLidarPointCloudVertexFactoryBase::DECLARE_VERTEX_FACTORY_TYPE

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 188 · prototype

```
FLidarPointCloudVertexFactoryBase::DECLARE_VERTEX_FACTORY_TYPE(FLidarPointCloudVertexFactoryBase)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-199473"></a>

## FLidarPointCloudVertexFactoryBase::ShouldCache

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 191 · function

```
bool FLidarPointCloudVertexFactoryBase::ShouldCache(const FVertexFactoryShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-199474"></a>

## FLidarPointCloudVertexFactoryBase::ShouldCompilePermutation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 192 · prototype

```
bool FLidarPointCloudVertexFactoryBase::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0200.md#sym-199398)

<a id="sym-199475"></a>

## FLidarPointCloudVertexFactoryBase::ModifyCompilationEnvironment

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 193 · prototype

```
void FLidarPointCloudVertexFactoryBase::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0200.md#sym-199399)

<a id="sym-199476"></a>

## FLidarPointCloudVertexFactoryBase::FLidarPointCloudVertexFactoryBase

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 195 · function

```
FLidarPointCloudVertexFactoryBase::FLidarPointCloudVertexFactoryBase()
```

AST · строки 195–195

```
195 Инициализирует — : FVertexFactory(ERHIFeatureLevel::SM5)
195 Пустое тело функции.
```

<a id="sym-199477"></a>

## FLidarPointCloudVertexFactoryBase::GetVertexBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 197 · function

```
FVertexBuffer * FLidarPointCloudVertexFactoryBase::GetVertexBuffer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 197–197

```
197 Возвращает nullptr
```

<a id="sym-199478"></a>

## FLidarPointCloudVertexFactoryBase::GetVertexBufferRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 198 · function

```
FBufferRHIRef FLidarPointCloudVertexFactoryBase::GetVertexBufferRHI()
```

AST · строки 198–198

```
198 Возвращает GetVertexBuffer() ? GetVertexBuffer()->VertexBufferRHI : nullptr
```

<a id="sym-199479"></a>

## FLidarPointCloudVertexFactoryBase::GetVertexBufferSRV

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 199 · prototype

```
FShaderResourceViewRHIRef FLidarPointCloudVertexFactoryBase::GetVertexBufferSRV()
```

[Разбор связанной реализации](symbols-0200.md#sym-199400)

<a id="sym-199480"></a>

## FLidarPointCloudVertexFactoryBase::GetUniformBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 200 · function

```
FRHIUniformBuffer * FLidarPointCloudVertexFactoryBase::GetUniformBuffer() const
```

Возвращает результат UniformBuffer.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает UniformBuffer.GetReference()
```

<a id="sym-199481"></a>

## FLidarPointCloudVertexFactoryBase::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 202 · prototype

```
void FLidarPointCloudVertexFactoryBase::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0200.md#sym-199401)

<a id="sym-199482"></a>

## FLidarPointCloudVertexFactoryBase::ReleaseRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 203 · prototype

```
void FLidarPointCloudVertexFactoryBase::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0200.md#sym-199402)

<a id="sym-199483"></a>

## FLidarPointCloudVertexFactory::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 212 · prototype

```
void FLidarPointCloudVertexFactory::Initialize(FLidarPointCloudPoint * Data,int32 NumPoints)
```

[Разбор связанной реализации](symbols-0200.md#sym-199403)

<a id="sym-199484"></a>

## FLidarPointCloudVertexFactory::GetVertexBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 214 · function

```
FVertexBuffer * FLidarPointCloudVertexFactory::GetVertexBuffer()
```

Применяет унарный оператор & к VertexBuffer и возвращает результат.

AST · строки 214–214

```
214 Возвращает &VertexBuffer
```

<a id="sym-199485"></a>

## FLidarPointCloudVertexFactory::GetVertexBufferSRV

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 215 · function

```
FShaderResourceViewRHIRef FLidarPointCloudVertexFactory::GetVertexBufferSRV()
```

AST · строки 215–215

```
215 Возвращает VertexBuffer.VertexBufferSRV
```

<a id="sym-199486"></a>

## FLidarPointCloudVertexFactory::FPointCloudVertexBuffer::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 225 · prototype

```
void FLidarPointCloudVertexFactory::FPointCloudVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0200.md#sym-199404)

<a id="sym-199487"></a>

## FLidarPointCloudVertexFactory::FPointCloudVertexBuffer::GetFriendlyName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 226 · function

```
FString FLidarPointCloudVertexFactory::FPointCloudVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FPointCloudVertexBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает TEXT("FPointCloudVertexBuffer")
```

<a id="sym-199488"></a>

## FLidarPointCloudVertexFactory::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 230 · prototype

```
void FLidarPointCloudVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0200.md#sym-199405)

<a id="sym-199489"></a>

## FLidarPointCloudVertexFactory::ReleaseRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 231 · prototype

```
void FLidarPointCloudVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0200.md#sym-199406)

<a id="sym-199490"></a>

## FLidarPointCloudSharedVertexFactory::GetVertexBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 240 · function

```
FVertexBuffer * FLidarPointCloudSharedVertexFactory::GetVertexBuffer()
```

Применяет унарный оператор & к VertexBuffer и возвращает результат.

AST · строки 240–240

```
240 Возвращает &VertexBuffer
```

<a id="sym-199491"></a>

## FLidarPointCloudSharedVertexFactory::FPointCloudVertexBuffer::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 248 · prototype

```
void FLidarPointCloudSharedVertexFactory::FPointCloudVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0200.md#sym-199407)

<a id="sym-199492"></a>

## FLidarPointCloudSharedVertexFactory::FPointCloudVertexBuffer::GetFriendlyName

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 249 · function

```
FString FLidarPointCloudSharedVertexFactory::FPointCloudVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FPointCloudVertexBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает TEXT("FPointCloudVertexBuffer")
```

<a id="sym-199493"></a>

## FLidarPointCloudSharedVertexFactory::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 252 · prototype

```
void FLidarPointCloudSharedVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0200.md#sym-199408)

<a id="sym-199494"></a>

## FLidarPointCloudSharedVertexFactory::ReleaseRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRenderBuffers.h, строка 253 · prototype

```
void FLidarPointCloudSharedVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0200.md#sym-199409)

<a id="sym-199495"></a>

## FLidarPointCloudProxyUpdateDataNode::BuildDataCache

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 26 · function

```
DECLARE_DWORD_COUNTER_STAT (TEXT ("Draw Calls"),STAT_DrawCallCount,STATGROUP_LidarPointCloud)bool FLidarPointCloudProxyUpdateDataNode::BuildDataCache(bool bUseStaticBuffers,bool bUseRayTracing)
```

AST · строки 26–38

```
28 Если (DataNode && DataNode->BuildDataCache(bUseStaticBuffers, bUseRayTracing))
30   Записывает в VertexFactory значение DataNode->GetVertexFactory()
31   Записывает в DataCache значение DataNode->GetDataCache()
32   Записывает в RayTracingGeometry значение DataNode->GetRayTracingGeometry()
33   Записывает в DataNode значение nullptr
34   Возвращает true
37 Возвращает false
```

<a id="sym-199496"></a>

## FLidarPointCloudProxyUpdateData::FLidarPointCloudProxyUpdateData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 40 · function

```
FLidarPointCloudProxyUpdateData::FLidarPointCloudProxyUpdateData()
```

AST · строки 40–45

```
41 Инициализирует — : NumElements(0) , VDMultiplier(1) , RootCellSize(1)
44 Пустое тело функции.
```

<a id="sym-199497"></a>

## FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionRendering

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 50 · function

```
FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionRendering()
```

AST · строки 50–54

```
51 Инициализирует — : NumPrimitives(0) , MaxVertexIndex(0)
53 Пустое тело функции.
```

<a id="sym-199498"></a>

## FLidarPointCloudCollisionRendering::~FLidarPointCloudCollisionRendering

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 55 · function

```
FLidarPointCloudCollisionRendering::~FLidarPointCloudCollisionRendering()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Release()
```

<a id="sym-199499"></a>

## FLidarPointCloudCollisionRendering::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 60 · function

```
void FLidarPointCloudCollisionRendering::Initialize(FLidarPointCloudOctree * Octree)
```

AST · строки 60–75

```
63 Если (Octree->HasCollisionData())
65   Объявляет — const FTriMeshCollisionData* CollisionData = Octree->GetCollisionData();
68   Вызывает VertexBuffer.Initialize(CollisionData->Vertices.GetData(), CollisionData->Vertices.Num())
69   Вызывает VertexFactory.Initialize(&VertexBuffer)
70   Вызывает IndexBuffer.Initialize((int32*)CollisionData->Indices.GetData(), CollisionData->Indices.Num() * 3)
72   Записывает в NumPrimitives значение CollisionData->Indices.Num()
73   Записывает в MaxVertexIndex значение CollisionData->Vertices.Num() - 1
```

<a id="sym-199500"></a>

## FLidarPointCloudCollisionRendering::Release

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 76 · function

```
void FLidarPointCloudCollisionRendering::Release()
```

AST · строки 76–81

```
78 Вызывает VertexFactory.ReleaseResource()
79 Вызывает VertexBuffer.ReleaseResource()
80 Вызывает IndexBuffer.ReleaseResource()
```

<a id="sym-199501"></a>

## FLidarPointCloudCollisionRendering::GetVertexFactory

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 83 · function

```
const FVertexFactory * FLidarPointCloudCollisionRendering::GetVertexFactory() const
```

Применяет унарный оператор & к VertexFactory и возвращает результат.

AST · строки 83–83

```
83 Возвращает &VertexFactory
```

<a id="sym-199502"></a>

## FLidarPointCloudCollisionRendering::GetIndexBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 84 · function

```
const FIndexBuffer * FLidarPointCloudCollisionRendering::GetIndexBuffer() const
```

Применяет унарный оператор & к IndexBuffer и возвращает результат.

AST · строки 84–84

```
84 Возвращает &IndexBuffer
```

<a id="sym-199503"></a>

## FLidarPointCloudCollisionRendering::GetNumPrimitives

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 85 · function

```
const int32 FLidarPointCloudCollisionRendering::GetNumPrimitives() const
```

AST · строки 85–85

```
85 Возвращает NumPrimitives
```

<a id="sym-199504"></a>

## FLidarPointCloudCollisionRendering::GetMaxVertexIndex

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 86 · function

```
const int32 FLidarPointCloudCollisionRendering::GetMaxVertexIndex() const
```

AST · строки 86–86

```
86 Возвращает MaxVertexIndex
```

<a id="sym-199505"></a>

## FLidarPointCloudCollisionRendering::ShouldRenderCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 88 · function

```
bool FLidarPointCloudCollisionRendering::ShouldRenderCollision() const
```

AST · строки 88–91

```
90 Возвращает NumPrimitives > 0 && VertexFactory.IsInitialized()
```

<a id="sym-199506"></a>

## FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionVertexFactory::FLidarPointCloudCollisionVertexFactory

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 97 · function

```
FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionVertexFactory::FLidarPointCloudCollisionVertexFactory()
```

AST · строки 97–97

```
97 Инициализирует — : FLocalVertexFactory(ERHIFeatureLevel::SM5, "")
97 Пустое тело функции.
```

<a id="sym-199507"></a>

## FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionVertexFactory::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 99 · function

```
void FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionVertexFactory::Initialize(FVertexBuffer * InVertexBuffer)
```

AST · строки 99–123

```
101 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
103 Объявляет — FDataType NewData;
104 Записывает в NewData.PositionComponent значение FVertexStreamComponent(InVertexBuffer, 0, 12, VET_Float3)
105 Записывает в NewData.ColorComponent значение FVertexStreamComponent(&GNullColorVertexBuffer, 0, 0, VET_Color, EVertexStreamUsage::ManualFetch)
106 Записывает в NewData.TangentBasisComponents[0] значение FVertexStreamComponent(&GNullColorVertexBuffer, 0, 0, VET_PackedNormal, EVertexStreamUsage::ManualFetch)
107 Записывает в NewData.TangentBasisComponents[1] значение FVertexStreamComponent(&GNullColorVertexBuffer, 0, 0, VET_PackedNormal, EVertexStreamUsage::ManualFetch)
109 Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
111   Записывает в NewData.PositionComponentSRV значение RHICmdList.CreateShaderResourceView( InVertexBuffer->VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
116   Записывает в NewData.ColorComponentsSRV значение GNullColorVertexBuffer.VertexBufferSRV
117   Записывает в NewData.TangentsSRV значение GNullColorVertexBuffer.VertexBufferSRV
118   Записывает в NewData.TextureCoordinatesSRV значение GNullColorVertexBuffer.VertexBufferSRV
121 Записывает в Data значение NewData
122 Вызывает InitResource(RHICmdList)
```

<a id="sym-199508"></a>

## FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionVertexBuffer::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 131 · function

```
void FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionVertexBuffer::Initialize(const FVector3f * InData,int32 InDataLength)
```

AST · строки 131–137

```
133 Записывает в Data значение InData
134 Записывает в DataLength значение InDataLength
136 Вызывает InitResource(FRHICommandListImmediate::Get())
```

<a id="sym-199509"></a>

## FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionVertexBuffer::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 139 · function

```
void FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 139–153

```
141 Объявляет — const uint32 Size = DataLength * sizeof(FVector3f);
143 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FLidarPointCloudCollisionVertexBuffer"), Size) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask) .SetInitActionInitializer();
149 Объявляет — FRHIBufferInitializer InitialData = RHICmdList.CreateBufferInitializer(CreateDesc);
150 Вызывает InitialData.WriteData(Data, Size)
152 Записывает в VertexBufferRHI значение InitialData.Finalize()
```

<a id="sym-199510"></a>

## FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionIndexBuffer::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 161 · function

```
void FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionIndexBuffer::Initialize(const int32 * InData,int32 InDataLength)
```

AST · строки 161–167

```
163 Записывает в Data значение InData
164 Записывает в DataLength значение InDataLength
166 Вызывает InitResource(FRHICommandListImmediate::Get())
```

<a id="sym-199511"></a>

## FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionIndexBuffer::InitRHI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 169 · function

```
void FLidarPointCloudCollisionRendering::FLidarPointCloudCollisionIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 169–183

```
171 Объявляет — const uint32 Size = DataLength * sizeof(uint32);
173 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex(TEXT("FLidarPointCloudCollisionIndexBuffer"), Size, sizeof(uint32)) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
179 Объявляет — FRHIBufferInitializer InitialData = RHICmdList.CreateBufferInitializer(CreateDesc);
180 Вызывает InitialData.WriteData(Data, Size)
182 Записывает в IndexBufferRHI значение InitialData.Finalize()
```

<a id="sym-199512"></a>

## FLidarOneFrameResource::~FLidarOneFrameResource

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 194 · function

```
FLidarOneFrameResource::~FLidarOneFrameResource()
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-199513"></a>

## FLidarPointCloudSceneProxy::FLidarPointCloudSceneProxy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 200 · function

```
FLidarPointCloudSceneProxy::FLidarPointCloudSceneProxy(ULidarPointCloudComponent * Component)
```

AST · строки 200–213

```
201 Инициализирует — : FPrimitiveSceneProxy(Component) , ProxyWrapper(MakeShared<FLidarPointCloudSceneProxyWrapper, ESPMode::ThreadSafe>(this)) , bCompatiblePlatform(GetScene().GetFeatureLevel() >= ERHIFeatureLevel::SM5) , Owner(Component->GetOwner()) , CollisionRenderingPtr(&Component->GetPointCloud()->CollisionRendering)
208 Записывает в bVerifyUsedMaterials значение false
210 Записывает в TreeBuffer значение new FLidarPointCloudRenderBuffer()
212 Записывает в MaterialRelevance значение Component->GetMaterialRelevance(GetScene().GetShaderPlatform())
```

<a id="sym-199514"></a>

## FLidarPointCloudSceneProxy::~FLidarPointCloudSceneProxy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 214 · function

```
FLidarPointCloudSceneProxy::~FLidarPointCloudSceneProxy()
```

Выполняет присваивание ProxyWrapper->Proxy из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–218

```
217 Записывает в ProxyWrapper->Proxy значение nullptr
```

<a id="sym-199515"></a>

## FLidarPointCloudSceneProxy::GetDynamicMeshElements

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 220 · function

```
void FLidarPointCloudSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 220–305

```
222 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PointCloudSceneProxy_GetDynamicMeshElements)
224 Если (!CanBeRendered() || !RenderData.RenderParams.Material)
226   Завершает вызов без значения
229 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
231   Объявляет — const FSceneView* View = Views[ViewIndex];
233   Если (IsShown(View) && (VisibilityMap & (1 << ViewIndex)))
236     Если (RenderData.NumElements)
238       Объявляет — TArray<FLidarPointCloudBatchElementUserData>& UserData = Collector.AllocateOneFrameResource<FLidarOneFrameResource>().Payload;
239       Вызывает UserData.Reserve(RenderData.SelectedNodes.Num())
241       Перебор — for (const FLidarPointCloudProxyUpdateDataNode& Node : RenderData.SelectedNodes)
243         Если ((RenderData.bUseStaticBuffers && Node.VertexFactory.IsValid() && Node.VertexFactory->IsInitialized()) || (!RenderData.bUseStaticBuffers && Node.DataCache.IsValid()))
246           Объявляет — FMeshBatch& MeshBatch = Collector.AllocateMesh();
248           Вызывает SetupMeshBatch(MeshBatch, Node, &UserData[UserData.Add(BuildUserDataElement(View, Node))])
250           Вызывает Collector.AddMesh(ViewIndex, MeshBatch)
252           Вызывает INC_DWORD_STAT(STAT_DrawCallCount)
257     Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
258       Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
261       Если (RenderData.RenderParams.bDrawNodeBounds)
263         Перебор — for (const FBox& Node : RenderData.Bounds)
265           Вызывает DrawWireBox(PDI, Node, FColor(72, 72, 255), SDPG_World)
270       Если (ViewFamily.EngineShowFlags.Bounds)
272         Вызывает RenderBounds(PDI, ViewFamily.EngineShowFlags, GetBounds(), !Owner || IsSelected())
276       Объявляет — FLidarPointCloudCollisionRendering* CollisionRendering = *CollisionRenderingPtr;
277       Если (ViewFamily.EngineShowFlags.Collision && IsCollisionEnabled() && CollisionRendering && CollisionRendering->ShouldRenderCollision())
280         Объявляет — FColoredMaterialRenderProxy* CollisionMaterialInstance;
281         Записывает в CollisionMaterialInstance значение new FColoredMaterialRenderProxy(GEngine->WireframeMaterial->GetRenderProxy(), FColor(0, 255, 255, 255))
282         Вызывает Collector.RegisterOneFrameMaterialProxy(CollisionMaterialInstance)
284         Объявляет — FMeshBatch& MeshBatch = Collector.AllocateMesh();
285         Записывает в MeshBatch.Type значение PT_TriangleList
286         Записывает в MeshBatch.VertexFactory значение CollisionRendering->GetVertexFactory()
287         Записывает в MeshBatch.bWireframe значение true
288         Записывает в MeshBatch.MaterialRenderProxy значение CollisionMaterialInstance
289         Записывает в MeshBatch.ReverseCulling значение !IsLocalToWorldDeterminantNegative()
290         Записывает в MeshBatch.DepthPriorityGroup значение SDPG_World
291         Записывает в MeshBatch.CastShadow значение false
293         Объявляет — FMeshBatchElement& BatchElement = MeshBatch.Elements[0];
294         Записывает в BatchElement.IndexBuffer значение CollisionRendering->GetIndexBuffer()
295         Записывает в BatchElement.FirstIndex значение 0
296         Записывает в BatchElement.NumPrimitives значение CollisionRendering->GetNumPrimitives()
297         Записывает в BatchElement.MinVertexIndex значение 0
298         Записывает в BatchElement.MaxVertexIndex значение CollisionRendering->GetMaxVertexIndex()
300         Вызывает Collector.AddMesh(ViewIndex, MeshBatch)
```

<a id="sym-199516"></a>

## FLidarPointCloudSceneProxy::GetViewRelevance

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 307 · function

```
FPrimitiveViewRelevance FLidarPointCloudSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 307–325

```
309 Объявляет — FPrimitiveViewRelevance Result;
311 Если (CanBeRendered())
313   Записывает в Result.bDrawRelevance значение IsShown(View)
314   Записывает в Result.bShadowRelevance значение IsShadowCast(View)
315   Записывает в Result.bDynamicRelevance значение true
316   Записывает в Result.bStaticRelevance значение false
317   Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
318   Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
319   Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
320   Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
321   Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
324 Возвращает Result
```

<a id="sym-199517"></a>

## FLidarPointCloudSceneProxy::BuildUserDataElement

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 328 · function

```
FLidarPointCloudBatchElementUserData FLidarPointCloudSceneProxy::BuildUserDataElement(const FSceneView * InView,const FLidarPointCloudProxyUpdateDataNode & Node) const
```

AST · строки 328–379

```
330 Объявляет — FLidarPointCloudBatchElementUserData UserDataElement;
332 Объявляет — const bool bUsesSprites = RenderData.RenderParams.PointSize > 0;
335 Записывает в UserDataElement.bEditorView значение RenderData.RenderParams.bOwnedByEditor
336 Записывает в UserDataElement.ReversedVirtualDepthMultiplier значение RenderData.VDMultiplier
337 Записывает в UserDataElement.VirtualDepth значение RenderData.VDMultiplier * Node.VirtualDepth
338 Записывает в UserDataElement.SpriteSizeMultiplier значение bUsesSprites ? (RenderData.RenderParams.PointSize + RenderData.RenderParams.GapFillingStrength * 0.005f) * RenderData.RenderParams.ComponentScale : 0
339 Записывает в UserDataElement.bUseScreenSizeScaling значение RenderData.RenderParams.ScalingMethod == ELidarPointCloudScalingMethod::FixedScreenSize
339 Операция — ;
340 Записывает в UserDataElement.bUsePerPointScaling значение RenderData.RenderParams.ScalingMethod == ELidarPointCloudScalingMethod::PerPoint
341 Записывает в UserDataElement.bUseStaticBuffers значение RenderData.bUseStaticBuffers
342 Записывает в UserDataElement.RootCellSize значение RenderData.RootCellSize
343 Записывает в UserDataElement.RootExtent значение FVector3f(RenderData.RenderParams.BoundsSize.GetAbsMax() * 0.5f)
345 Записывает в UserDataElement.LocationOffset значение RenderData.RenderParams.LocationOffset
346 Записывает в UserDataElement.ViewRightVector значение InView ? (FVector3f)InView->GetViewRight() : FVector3f::RightVector
347 Записывает в UserDataElement.ViewUpVector значение InView ? (FVector3f)InView->GetViewUp() : FVector3f::ForwardVector
348 Записывает в UserDataElement.bUseCameraFacing значение !RenderData.RenderParams.bShouldRenderFacingNormals
349 Записывает в UserDataElement.BoundsSize значение RenderData.RenderParams.BoundsSize
350 Записывает в UserDataElement.ElevationColorBottom значение FVector3f(RenderData.RenderParams.ColorSource == ELidarPointCloudColorationMode::None ? FColor::White : RenderData.RenderParams.ElevationColorBottom)
351 Записывает в UserDataElement.ElevationColorTop значение FVector3f(RenderData.RenderParams.ColorSource == ELidarPointCloudColorationMode::None ? FColor::White : RenderData.RenderParams.ElevationColorTop)
352 Записывает в UserDataElement.bUseCircle значение bUsesSprites && RenderData.RenderParams.PointShape == ELidarPointCloudSpriteShape::Circle
353 Записывает в UserDataElement.bUseColorOverride значение RenderData.RenderParams.ColorSource != ELidarPointCloudColorationMode::Data && RenderData.RenderParams.ColorSource != ELidarPointCloudColorationMode::DataWithClassificationAlpha
354 Записывает в UserDataElement.bUseElevationColor значение RenderData.RenderParams.ColorSource == ELidarPointCloudColorationMode::Elevation || RenderData.RenderParams.ColorSource == ELidarPointCloudColorationMode::None
355 Записывает в UserDataElement.Offset значение RenderData.RenderParams.Offset
356 Записывает в UserDataElement.Contrast значение RenderData.RenderParams.Contrast
357 Записывает в UserDataElement.Saturation значение RenderData.RenderParams.Saturation
358 Записывает в UserDataElement.Gamma значение RenderData.RenderParams.Gamma
359 Записывает в UserDataElement.Tint значение RenderData.RenderParams.ColorTint
360 Записывает в UserDataElement.IntensityInfluence значение RenderData.RenderParams.IntensityInfluence
362 Записывает в UserDataElement.bUseClassification значение RenderData.RenderParams.ColorSource == ELidarPointCloudColorationMode::Classification
363 Записывает в UserDataElement.bUseClassificationAlpha значение RenderData.RenderParams.ColorSource == ELidarPointCloudColorationMode::DataWithClassificationAlpha
364 Вызывает UserDataElement.SetClassificationColors(RenderData.RenderParams.ClassificationColors)
366 Записывает в UserDataElement.NumClippingVolumes значение FMath::Min(RenderData.ClippingVolumes.Num(), 16)
368 Цикл — for (uint32 i = 0; i < UserDataElement.NumClippingVolumes; ++i)
370   Объявляет — const FLidarPointCloudClippingVolumeParams& ClippingVolume = RenderData.ClippingVolumes[i];
372   Записывает в UserDataElement.ClippingVolume[i] значение FMatrix44f(ClippingVolume.PackedShaderData)
373   Обновляет UserDataElement.bStartClipped операцией |= с ClippingVolume.Mode == ELidarClippingVolumeMode::ClipOutside
376 Записывает в UserDataElement.TreeBuffer значение TreeBuffer->SRV
378 Возвращает UserDataElement
```

<a id="sym-199518"></a>

## FLidarPointCloudSceneProxy::CanBeOccluded

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 381 · function

```
bool FLidarPointCloudSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 381–381

```
381 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-199519"></a>

## FLidarPointCloudSceneProxy::GetMemoryFootprint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 382 · function

```
uint32 FLidarPointCloudSceneProxy::GetMemoryFootprint() const
```

AST · строки 382–382

```
382 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-199520"></a>

## FLidarPointCloudSceneProxy::GetAllocatedSize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 383 · function

```
uint32 FLidarPointCloudSceneProxy::GetAllocatedSize() const
```

AST · строки 383–383

```
383 Возвращает (FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-199521"></a>

## FLidarPointCloudSceneProxy::CanBeRendered

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 384 · function

```
bool FLidarPointCloudSceneProxy::CanBeRendered() const
```

AST · строки 384–384

```
384 Возвращает bCompatiblePlatform
```

<a id="sym-199522"></a>

## FLidarPointCloudSceneProxy::GetTypeHash

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 386 · function

```
SIZE_T FLidarPointCloudSceneProxy::GetTypeHash() const
```

AST · строки 386–390

```
388 Объявляет — static size_t UniquePointer;
389 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-199523"></a>

## FLidarPointCloudSceneProxy::UpdateRenderData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 392 · function

```
void FLidarPointCloudSceneProxy::UpdateRenderData(const FLidarPointCloudProxyUpdateData & InRenderData)
```

AST · строки 392–406

```
394 Записывает в RenderData значение InRenderData
395 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
397 Объявляет — const int32 NumTreeStructure = RenderData.TreeStructure.Num() > 0 ? RenderData.TreeStructure.Num() : 16;
398 Вызывает TreeBuffer->Resize(NumTreeStructure)
399 Объявляет — uint8* DataPtr = (uint8*)RHICmdList.LockBuffer(TreeBuffer->Buffer, 0, NumTreeStructure * sizeof(uint32), RLM_WriteOnly);
400 Вызывает FMemory::Memzero(DataPtr, NumTreeStructure * sizeof(uint32))
401 Если (RenderData.TreeStructure.Num() > 0)
403   Вызывает FMemory::Memcpy(DataPtr, RenderData.TreeStructure.GetData(), NumTreeStructure * sizeof(uint32))
405 Вызывает RHICmdList.UnlockBuffer(TreeBuffer->Buffer)
```

<a id="sym-199524"></a>

## FLidarPointCloudSceneProxy::SetupMeshBatch

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 408 · function

```
void FLidarPointCloudSceneProxy::SetupMeshBatch(FMeshBatch & MeshBatch,const FLidarPointCloudProxyUpdateDataNode & Node,const FLidarPointCloudBatchElementUserData * UserData) const
```

AST · строки 408–430

```
410 Объявляет — const bool bUsesSprites = RenderData.RenderParams.PointSize > 0;
412 Записывает в MeshBatch.Type значение bUsesSprites ? PT_TriangleList : PT_PointList
413 Записывает в MeshBatch.LODIndex значение 0
414 Записывает в MeshBatch.VertexFactory значение RenderData.bUseStaticBuffers ? Node.VertexFactory.Get() : (FVertexFactory*)&GLidarPointCloudSharedVertexFactory
415 Записывает в MeshBatch.bWireframe значение false
416 Записывает в MeshBatch.MaterialRenderProxy значение RenderData.RenderParams.Material->GetRenderProxy()
417 Записывает в MeshBatch.ReverseCulling значение IsLocalToWorldDeterminantNegative()
418 Записывает в MeshBatch.DepthPriorityGroup значение SDPG_World
419 Записывает в MeshBatch.bCanApplyViewModeOverrides значение true
421 Объявляет — FMeshBatchElement& BatchElement = MeshBatch.Elements[0];
422 Записывает в BatchElement.PrimitiveUniformBuffer значение GetUniformBuffer()
423 Записывает в BatchElement.IndexBuffer значение &GLidarPointCloudIndexBuffer
424 Записывает в BatchElement.FirstIndex значение bUsesSprites ? 0 : GLidarPointCloudIndexBuffer.PointOffset
425 Записывает в BatchElement.MinVertexIndex значение 0
426 Записывает в BatchElement.NumPrimitives значение Node.NumVisiblePoints * (bUsesSprites ? 2 : 1)
427 Записывает в BatchElement.MaxVertexIndex значение Node.NumVisiblePoints * (bUsesSprites ? 4 : 1)
428 Записывает в BatchElement.UserData значение UserData
429 Записывает в BatchElement.VertexFactoryUserData значение RenderData.bUseStaticBuffers ? Node.VertexFactory->GetUniformBuffer() : Node.DataCache->GetUniformBuffer()
```

<a id="sym-199525"></a>

## FLidarPointCloudSceneProxy::IsRayTracingRelevant

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 433 · function

```
bool FLidarPointCloudSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 433–433

```
433 Возвращает true
```

<a id="sym-199526"></a>

## FLidarPointCloudSceneProxy::HasRayTracingRepresentation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 434 · function

```
bool FLidarPointCloudSceneProxy::HasRayTracingRepresentation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 434–434

```
434 Возвращает true
```

<a id="sym-199527"></a>

## FLidarPointCloudSceneProxy::GetDynamicRayTracingInstances

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 436 · function

```
void FLidarPointCloudSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 436–496

```
438 Если (RenderData.NumElements)
440   Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
441   Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
445   Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
446   Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
448   Объявляет — const FSceneView* FirstActiveView = Views[FirstActiveViewIndex];
450   Объявляет — TArray<FLidarPointCloudBatchElementUserData>& UserData = Collector.AllocateOneFrameResource<FLidarOneFrameResource>().Payload;
451   Вызывает UserData.Reserve(RenderData.SelectedNodes.Num())
453   Вызывает CachedRayTracingMaterials.Reset()
454   Объявляет — const FMatrix& ThisLocalToWorld = GetLocalToWorld();
456   Перебор — for (const FLidarPointCloudProxyUpdateDataNode& Node : RenderData.SelectedNodes)
458     Если (Node.RayTracingGeometry.IsValid() && Node.RayTracingGeometry->IsInitialized())
460       Объявляет — TArray<FMeshBatch> &NodeRayTracingMaterials = CachedRayTracingMaterials.AddDefaulted_GetRef();
461       Объявляет — FMeshBatch &MeshBatch = NodeRayTracingMaterials.AddDefaulted_GetRef();
462       Вызывает SetupMeshBatch(MeshBatch, Node, &UserData[UserData.Add(BuildUserDataElement(nullptr, Node))])
463       Записывает в MeshBatch.SegmentIndex значение 0
464       Записывает в MeshBatch.CastRayTracedShadow значение IsShadowCast(FirstActiveView)
466       Объявляет — FLidarPointCloudRayTracingGeometry* Geometry = Node.RayTracingGeometry.Get();
468       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
470         Если ((VisibilityMap & (1 << ViewIndex)) == 0)
472           Переходит к следующей итерации — continue;
475         Объявляет — FRayTracingInstance RayTracingInstance;
476         Записывает в RayTracingInstance.Geometry значение Geometry
477         Записывает в RayTracingInstance.InstanceTransformsView значение MakeArrayView(&ThisLocalToWorld, 1)
478         Записывает в RayTracingInstance.MaterialsView значение MakeArrayView(NodeRayTracingMaterials)
480         Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
484       Объявляет — FRayTracingDynamicGeometryUpdateParams UpdateParams;
485       Записывает в UpdateParams.MeshBatchesView значение NodeRayTracingMaterials
486       Записывает в UpdateParams.NumVertices значение Geometry->GetNumVertices()
487       Записывает в UpdateParams.VertexBufferSize значение Geometry->GetBufferSize()
488       Записывает в UpdateParams.NumTriangles значение Geometry->GetNumPrimitives()
489       Записывает в UpdateParams.Geometry значение Geometry
491       Вызывает Collector.AddRayTracingGeometryUpdate(FirstActiveViewIndex, MoveTemp(UpdateParams))
```

<a id="sym-199528"></a>

## ULidarPointCloudComponent::CreateSceneProxy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 517 · function

```
FPrimitiveSceneProxy * ULidarPointCloudComponent::CreateSceneProxy()
```

AST · строки 517–530

```
519 Объявляет — FLidarPointCloudSceneProxy* Proxy = nullptr;
520 Если (PointCloud)
522   Записывает в Proxy значение new FLidarPointCloudSceneProxy(this)
524   Если (Proxy->CanBeRendered())
526     Вызывает FLidarPointCloudLODManager::RegisterProxy(this, Proxy->ProxyWrapper)
529 Возвращает Proxy
```

<a id="sym-199529"></a>

## ULidarPointCloud::InitializeCollisionRendering

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 532 · function

```
void ULidarPointCloud::InitializeCollisionRendering()
```

AST · строки 532–559

```
535 Если (!FApp::CanEverRender())
537   Завершает вызов без значения
540 Если (IsInRenderingThread())
542   Объявляет — FScopeLock Lock(&Octree.DataLock);
544   Если (!CollisionRendering)
546     Записывает в CollisionRendering значение new FLidarPointCloudCollisionRendering()
549   Вызывает CollisionRendering->Initialize(&Octree)
551 Иначе
553   Вызывает ENQUEUE_RENDER_COMMAND(InitializeCollisionRendering)( [this](FRHICommandListImmediate& RHICmdList) { InitializeCollisionRendering(); })
```

<a id="sym-199530"></a>

## ULidarPointCloud::InitializeCollisionRendering::__anonc143b2950102

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 555 · function

```
ULidarPointCloud::InitializeCollisionRendering::__anonc143b2950102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 555–557

```
554 Захват лямбды — [this]
556 Вызывает InitializeCollisionRendering()
```

<a id="sym-199531"></a>

## ULidarPointCloud::ReleaseCollisionRendering

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 561 · function

```
void ULidarPointCloud::ReleaseCollisionRendering(bool bDestroyAfterRelease)
```

AST · строки 561–592

```
564 Если (!FApp::CanEverRender())
566   Завершает вызов без значения
569 Если (IsInRenderingThread())
571   Если (CollisionRendering)
573     Если (bDestroyAfterRelease)
575       Операция — delete CollisionRendering
576       Записывает в CollisionRendering значение nullptr
578     Иначе
580       Вызывает CollisionRendering->Release()
584 Иначе
586   Вызывает ENQUEUE_RENDER_COMMAND(ReleaseCollisionRendering)( [this, bDestroyAfterRelease](FRHICommandListImmediate& RHICmdList) { ReleaseCollisionRendering(bDestroyAfterRelease); })
```

<a id="sym-199532"></a>

## ULidarPointCloud::ReleaseCollisionRendering::__anonc143b2950202

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Private/Rendering/LidarPointCloudRendering.cpp, строка 588 · function

```
ULidarPointCloud::ReleaseCollisionRendering::__anonc143b2950202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 588–590

```
587 Захват лямбды — [this, bDestroyAfterRelease]
589 Вызывает ReleaseCollisionRendering(bDestroyAfterRelease)
```

<a id="sym-199533"></a>

## ILidarPointCloudRuntimeModule::Get

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/ILidarPointCloudRuntimeModule.h, строка 22 · function

```
ILidarPointCloudRuntimeModule & ILidarPointCloudRuntimeModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<ILidarPointCloudRuntimeModule>("LidarPointCloudRuntime")
```

<a id="sym-199534"></a>

## ILidarPointCloudRuntimeModule::IsAvailable

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/ILidarPointCloudRuntimeModule.h, строка 32 · function

```
bool ILidarPointCloudRuntimeModule::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("LidarPointCloudRuntime")
```

<a id="sym-199535"></a>

## FLidarPointCloudImportSettings::FLidarPointCloudImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 25 · function

```
FLidarPointCloudImportSettings::FLidarPointCloudImportSettings(const FString & Filename)
```

AST · строки 25–29

```
26 Инициализирует — : bImportAll(false) , Filename(Filename)
28 Пустое тело функции.
```

<a id="sym-199536"></a>

## FLidarPointCloudImportSettings::~FLidarPointCloudImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 30 · function

```
FLidarPointCloudImportSettings::~FLidarPointCloudImportSettings()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-199537"></a>

## FLidarPointCloudImportSettings::IsFileCompatible

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 36 · function

```
bool FLidarPointCloudImportSettings::IsFileCompatible(const FString & InFilename) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-199538"></a>

## FLidarPointCloudImportSettings::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 42 · prototype

```
void FLidarPointCloudImportSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0199.md#sym-198884)

Комментарий исходника

```
Links the FLidarPointCloudImportSettings with FArchive serialization
No need to manually serialize Filename - it is handled by ULidarPointCloudFileIO::SerializeImportSettings
```

<a id="sym-199539"></a>

## FLidarPointCloudImportSettings::GetFilename

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 44 · function

```
FString FLidarPointCloudImportSettings::GetFilename() const
```

AST · строки 44–44

```
44 Возвращает Filename
```

<a id="sym-199540"></a>

## FLidarPointCloudImportSettings::IsGeneric

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 47 · function

```
bool FLidarPointCloudImportSettings::IsGeneric() const
```

AST · строки 47–47

```
47 Возвращает GetUID().Equals(FLidarPointCloudImportSettings("").GetUID())
```

<a id="sym-199541"></a>

## FLidarPointCloudImportSettings::SetNewFilename

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 49 · function

```
void FLidarPointCloudImportSettings::SetNewFilename(const FString & NewFilename)
```

Выполняет присваивание Filename из NewFilename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в Filename значение NewFilename
```

<a id="sym-199542"></a>

## FLidarPointCloudImportSettings::GetUID

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 55 · function

```
FString FLidarPointCloudImportSettings::GetUID() const
```

AST · строки 55–55

```
55 Возвращает "FLidarPointCloudImportSettings"
```

<a id="sym-199543"></a>

## FLidarPointCloudImportSettings::Clone

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 61 · function

```
TSharedPtr<FLidarPointCloudImportSettings> FLidarPointCloudImportSettings::Clone(const FString & NewFilename="")
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 61–61

```
61 Возвращает nullptr
```

<a id="sym-199544"></a>

## FLidarPointCloudImportSettings::MakeGeneric

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 63 · function

```
TSharedPtr<FLidarPointCloudImportSettings> FLidarPointCloudImportSettings::MakeGeneric(const FString & Filename)
```

AST · строки 63–66

```
65 Возвращает TSharedPtr<FLidarPointCloudImportSettings>(new FLidarPointCloudImportSettings(Filename))
```

<a id="sym-199545"></a>

## FLidarPointCloudImportSettings::GetWidget

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 70 · function

```
TSharedPtr<SWidget> FLidarPointCloudImportSettings::GetWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 70–70

```
70 Возвращает nullptr
```

<a id="sym-199546"></a>

## FLidarPointCloudImportSettings::HasImportUI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 73 · function

```
bool FLidarPointCloudImportSettings::HasImportUI() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-199547"></a>

## FLidarPointCloudImportResults::FLidarPointCloudImportResults

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 103 · prototype

```
FLidarPointCloudImportResults::FLidarPointCloudImportResults(FThreadSafeBool * bInCancelled=nullptr,TFunction<void (float)> InProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0199.md#sym-198885)

<a id="sym-199548"></a>

## FLidarPointCloudImportResults::FLidarPointCloudImportResults

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 104 · prototype

```
FLidarPointCloudImportResults::FLidarPointCloudImportResults(FThreadSafeBool * bInCancelled,TFunction<void (float)> InProgressCallback,TFunction<void (const FBox & Bounds,FVector)> InInitCallback,TFunction<void (TArray64<FLidarPointCloudPoint> *)> InBufferCallback)
```

[Разбор связанной реализации](symbols-0199.md#sym-198886)

<a id="sym-199549"></a>

## FLidarPointCloudImportResults::InitializeOctree

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 106 · prototype

```
void FLidarPointCloudImportResults::InitializeOctree(const FBox & InBounds)
```

[Разбор связанной реализации](symbols-0199.md#sym-198887)

<a id="sym-199550"></a>

## FLidarPointCloudImportResults::ProcessBuffer

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 108 · prototype

```
void FLidarPointCloudImportResults::ProcessBuffer(TArray64<FLidarPointCloudPoint> * InPoints)
```

[Разбор связанной реализации](symbols-0199.md#sym-198888)

<a id="sym-199551"></a>

## FLidarPointCloudImportResults::SetPointCount

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 110 · prototype

```
void FLidarPointCloudImportResults::SetPointCount(const uint64 & InTotalPointCount)
```

[Разбор связанной реализации](symbols-0199.md#sym-198889)

<a id="sym-199552"></a>

## FLidarPointCloudImportResults::AddPoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 112 · function

```
void FLidarPointCloudImportResults::AddPoint(const FVector & Location,const float & R,const float & G,const float & B,const float & A=1.0f)
```

Передаёт управление AddPoint с аргументами Location.X, Location.Y, Location.Z, R, G, B, A. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает AddPoint(Location.X, Location.Y, Location.Z, R, G, B, A)
```

<a id="sym-199553"></a>

## FLidarPointCloudImportResults::AddPoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 117 · prototype

```
void FLidarPointCloudImportResults::AddPoint(const float & X,const float & Y,const float & Z,const float & R,const float & G,const float & B,const float & A=1.0f)
```

[Разбор связанной реализации](symbols-0199.md#sym-198890)

<a id="sym-199554"></a>

## FLidarPointCloudImportResults::AddPoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 119 · prototype

```
void FLidarPointCloudImportResults::AddPoint(const float & X,const float & Y,const float & Z,const float & R,const float & G,const float & B,const float & A,const float & NX,const float & NY,const float & NZ)
```

[Разбор связанной реализации](symbols-0199.md#sym-198891)

<a id="sym-199555"></a>

## FLidarPointCloudImportResults::AddPointsBulk

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 121 · prototype

```
void FLidarPointCloudImportResults::AddPointsBulk(TArray64<FLidarPointCloudPoint> & InPoints)
```

[Разбор связанной реализации](symbols-0199.md#sym-198892)

<a id="sym-199556"></a>

## FLidarPointCloudImportResults::CenterPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 123 · prototype

```
void FLidarPointCloudImportResults::CenterPoints()
```

[Разбор связанной реализации](symbols-0199.md#sym-198893)

<a id="sym-199557"></a>

## FLidarPointCloudImportResults::IsCancelled

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 125 · function

```
bool FLidarPointCloudImportResults::IsCancelled() const
```

AST · строки 125–128

```
127 Возвращает bCancelled && *bCancelled
```

<a id="sym-199558"></a>

## FLidarPointCloudImportResults::SetMaxProgressCounter

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 130 · prototype

```
void FLidarPointCloudImportResults::SetMaxProgressCounter(uint64 MaxCounter)
```

[Разбор связанной реализации](symbols-0199.md#sym-198894)

<a id="sym-199559"></a>

## FLidarPointCloudImportResults::IncrementProgressCounter

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 132 · prototype

```
void FLidarPointCloudImportResults::IncrementProgressCounter(uint64 Increment)
```

[Разбор связанной реализации](symbols-0199.md#sym-198895)

<a id="sym-199560"></a>

## FLidarPointCloudFileIOHandler::PrepareImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 145 · prototype

```
void FLidarPointCloudFileIOHandler::PrepareImport()
```

[Разбор связанной реализации](symbols-0199.md#sym-198896)

Комментарий исходника

```
Called before importing to prepare the data.
```

<a id="sym-199561"></a>

## FLidarPointCloudFileIOHandler::SupportsImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 148 · function

```
bool FLidarPointCloudFileIOHandler::SupportsImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 148–148

```
148 Возвращает false
```

<a id="sym-199562"></a>

## FLidarPointCloudFileIOHandler::SupportsExport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 151 · function

```
bool FLidarPointCloudFileIOHandler::SupportsExport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-199563"></a>

## FLidarPointCloudFileIOHandler::HandleImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 154 · function

```
bool FLidarPointCloudFileIOHandler::HandleImport(const FString & Filename,TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,FLidarPointCloudImportResults & OutImportResults)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 154–154

```
154 Возвращает false
```

<a id="sym-199564"></a>

## FLidarPointCloudFileIOHandler::HandleExport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 157 · function

```
bool FLidarPointCloudFileIOHandler::HandleExport(const FString & Filename,class ULidarPointCloud * PointCloud)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–157

```
157 Возвращает false
```

<a id="sym-199565"></a>

## FLidarPointCloudFileIOHandler::GetImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 160 · function

```
TSharedPtr<FLidarPointCloudImportSettings> FLidarPointCloudFileIOHandler::GetImportSettings(const FString & Filename) const
```

AST · строки 160–160

```
160 Возвращает TSharedPtr<FLidarPointCloudImportSettings>(new FLidarPointCloudImportSettings(Filename))
```

<a id="sym-199566"></a>

## FLidarPointCloudFileIOHandler::SupportsConcurrentInsertion

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 166 · function

```
bool FLidarPointCloudFileIOHandler::SupportsConcurrentInsertion(const FString & Filename) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-199567"></a>

## FLidarPointCloudFileIOHandler::IsSettingsUIDSupported

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 172 · function

```
bool FLidarPointCloudFileIOHandler::IsSettingsUIDSupported(const FString & UID)
```

AST · строки 172–172

```
172 Возвращает UID.Equals(GetImportSettings("")->GetUID())
```

<a id="sym-199568"></a>

## FLidarPointCloudFileIOHandler::ValidateImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 178 · prototype

```
bool FLidarPointCloudFileIOHandler::ValidateImportSettings(TSharedPtr<FLidarPointCloudImportSettings> & ImportSettings,const FString & Filename)
```

[Разбор связанной реализации](symbols-0199.md#sym-198897)

Комментарий исходника

```
Performs validation checks and corrections on the provided ImportSettings object using the given Filename.
Returns true if the resulting object is valid.
```

<a id="sym-199569"></a>

## ULidarPointCloudFileIO::Import

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 198 · prototype

```
bool ULidarPointCloudFileIO::Import(const FString & Filename,TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,FLidarPointCloudImportResults & OutImportResults)
```

[Разбор связанной реализации](symbols-0199.md#sym-198898)

Комментарий исходника

```
Automatically detects correct format and performs the import.
Returns true if the import was successful.
```

<a id="sym-199570"></a>

## ULidarPointCloudFileIO::Export

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 200 · prototype

```
bool ULidarPointCloudFileIO::Export(const FString & Filename,class ULidarPointCloud * AssetToExport)
```

[Разбор связанной реализации](symbols-0199.md#sym-198899)

<a id="sym-199571"></a>

## ULidarPointCloudFileIO::GetImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 205 · prototype

```
TSharedPtr<FLidarPointCloudImportSettings> ULidarPointCloudFileIO::GetImportSettings(const FString & Filename)
```

[Разбор связанной реализации](symbols-0199.md#sym-198900)

Комментарий исходника

```
Returns the import settings instance depending on the format provided
```

<a id="sym-199572"></a>

## ULidarPointCloudFileIO::GetSupportedImportExtensions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 208 · prototype

```
TArray<FString> ULidarPointCloudFileIO::GetSupportedImportExtensions()
```

[Разбор связанной реализации](symbols-0199.md#sym-198901)

Комментарий исходника

```
Returns the list of all registered import extensions
```

<a id="sym-199573"></a>

## ULidarPointCloudFileIO::GetSupportedExportExtensions

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 211 · prototype

```
TArray<FString> ULidarPointCloudFileIO::GetSupportedExportExtensions()
```

[Разбор связанной реализации](symbols-0199.md#sym-198902)

Комментарий исходника

```
Returns the list of all registered export extensions
```

<a id="sym-199574"></a>

## ULidarPointCloudFileIO::RegisterHandler

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 214 · prototype

```
void ULidarPointCloudFileIO::RegisterHandler(FLidarPointCloudFileIOHandler * Handler,const TArray<FString> & Extensions)
```

[Разбор связанной реализации](symbols-0199.md#sym-198903)

Комментарий исходника

```
Called to register an handler for the supported formats list
```

<a id="sym-199575"></a>

## ULidarPointCloudFileIO::FindHandlerByFilename

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 217 · function

```
FLidarPointCloudFileIOHandler * ULidarPointCloudFileIO::FindHandlerByFilename(const FString & Filename)
```

AST · строки 217–217

```
217 Возвращает FindHandlerByType(FPaths::GetExtension(Filename))
```

<a id="sym-199576"></a>

## ULidarPointCloudFileIO::FindHandlerByType

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 218 · prototype

```
FLidarPointCloudFileIOHandler * ULidarPointCloudFileIO::FindHandlerByType(const FString & Type)
```

[Разбор связанной реализации](symbols-0199.md#sym-198904)

<a id="sym-199577"></a>

## ULidarPointCloudFileIO::SerializeImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 221 · prototype

```
void ULidarPointCloudFileIO::SerializeImportSettings(FArchive & Ar,TSharedPtr<FLidarPointCloudImportSettings> & ImportSettings)
```

[Разбор связанной реализации](symbols-0199.md#sym-198905)

Комментарий исходника

```
Responsible for serialization using correct serializer for the given format.
```

<a id="sym-199578"></a>

## ULidarPointCloudFileIO::FileSupportsConcurrentInsertion

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 227 · prototype

```
bool ULidarPointCloudFileIO::FileSupportsConcurrentInsertion(const FString & Filename)
```

[Разбор связанной реализации](symbols-0199.md#sym-198906)

Комментарий исходника

```
Returns true if the given file supports importing and building an octree concurrently.
False if the data needs caching first.
```

<a id="sym-199579"></a>

## ULidarPointCloudFileIO::SupportsObject

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 231 · prototype

```
bool ULidarPointCloudFileIO::SupportsObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0199.md#sym-198908)

Комментарий исходника

```
Begin UExporter Interface
```

<a id="sym-199580"></a>

## ULidarPointCloudFileIO::ExportBinary

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO.h, строка 232 · prototype

```
bool ULidarPointCloudFileIO::ExportBinary(UObject * Object,const TCHAR * Type,FArchive & Ar,FFeedbackContext * Warn,int32 FileIndex=0,uint32 PortFlags=0)
```

[Разбор связанной реализации](symbols-0199.md#sym-198909)

<a id="sym-199581"></a>

## FLidarPointCloudImportSettings_ASCII_Columns::FLidarPointCloudImportSettings_ASCII_Columns

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 71 · function

```
FLidarPointCloudImportSettings_ASCII_Columns::FLidarPointCloudImportSettings_ASCII_Columns()
```

AST · строки 71–83

```
73 Записывает в LocationX значение 0
74 Записывает в LocationY значение 1
75 Записывает в LocationZ значение 2
76 Записывает в Red значение 3
77 Записывает в Green значение 4
78 Записывает в Blue значение 5
79 Записывает в Intensity значение 6
80 Записывает в NormalX значение -1
81 Записывает в NormalY значение -1
82 Записывает в NormalZ значение -1
```

<a id="sym-199582"></a>

## FLidarPointCloudImportSettings_ASCII::FLidarPointCloudImportSettings_ASCII

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 96 · prototype

```
FLidarPointCloudImportSettings_ASCII::FLidarPointCloudImportSettings_ASCII(const FString & Filename)
```

[Разбор связанной реализации](symbols-0199.md#sym-198916)

<a id="sym-199583"></a>

## FLidarPointCloudImportSettings_ASCII::IsFileCompatible

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 97 · prototype

```
bool FLidarPointCloudImportSettings_ASCII::IsFileCompatible(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-0199.md#sym-198917)

<a id="sym-199584"></a>

## FLidarPointCloudImportSettings_ASCII::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 100 · prototype

```
void FLidarPointCloudImportSettings_ASCII::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0199.md#sym-198918)

Комментарий исходника

```
Links the FLidarPointCloudImportSettings_ASCII with FArchive serialization
```

<a id="sym-199585"></a>

## FLidarPointCloudImportSettings_ASCII::GetUID

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 102 · function

```
FString FLidarPointCloudImportSettings_ASCII::GetUID() const
```

AST · строки 102–102

```
102 Возвращает "FLidarPointCloudImportSettings_ASCII"
```

<a id="sym-199586"></a>

## FLidarPointCloudImportSettings_ASCII::SetNewFilename

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 104 · function

```
void FLidarPointCloudImportSettings_ASCII::SetNewFilename(const FString & NewFilename)
```

AST · строки 104–119

```
106 Вызывает FLidarPointCloudImportSettings::SetNewFilename(NewFilename)
108 Объявляет — int32 OldLinesToSkip = LinesToSkip;
109 Объявляет — int32 OldColumnCount = Columns.Num();
110 Объявляет — auto OldSelectedColumns = SelectedColumns;
112 Вызывает ReadFileHeader(NewFilename)
115 Если ((LinesToSkip == OldLinesToSkip) && (Columns.Num() == OldColumnCount))
117   Записывает в SelectedColumns значение OldSelectedColumns
```

<a id="sym-199587"></a>

## FLidarPointCloudImportSettings_ASCII::Clone

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 121 · function

```
TSharedPtr<FLidarPointCloudImportSettings> FLidarPointCloudImportSettings_ASCII::Clone(const FString & NewFilename="")
```

AST · строки 121–130

```
123 Объявляет — TSharedPtr<FLidarPointCloudImportSettings_ASCII> NewSettings(new FLidarPointCloudImportSettings_ASCII(NewFilename.IsEmpty() ? Filename : NewFilename));
125 Записывает в NewSettings->bImportAll значение bImportAll
126 Записывает в NewSettings->SelectedColumns значение SelectedColumns
127 Записывает в NewSettings->RGBRange значение RGBRange
129 Возвращает NewSettings
```

<a id="sym-199588"></a>

## FLidarPointCloudImportSettings_ASCII::HasValidData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 132 · function

```
bool FLidarPointCloudImportSettings_ASCII::HasValidData()
```

AST · строки 132–132

```
132 Возвращает !Delimiter.IsEmpty() && Columns.Num() > 0
```

<a id="sym-199589"></a>

## FLidarPointCloudImportSettings_ASCII::ReadFileHeader

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 136 · prototype

```
void FLidarPointCloudImportSettings_ASCII::ReadFileHeader(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0199.md#sym-198919)

Комментарий исходника

```
Reads and parses header information about the given file.
```

<a id="sym-199590"></a>

## FLidarPointCloudImportSettings_ASCII::ReadFileMinMaxColumns

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 142 · prototype

```
FVector2D FLidarPointCloudImportSettings_ASCII::ReadFileMinMaxColumns(TArray<int32> ColumnsToScan,bool bBestMatch)
```

[Разбор связанной реализации](symbols-0199.md#sym-198920)

Комментарий исходника

```
Scans the given file and searches for Min and Max values within the given columns.
Optionally, attempts to find the best color range match for the given MinMax pair
```

<a id="sym-199591"></a>

## FLidarPointCloudImportSettings_ASCII::GetWidget

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 153 · prototype

```
TSharedPtr<SWidget> FLidarPointCloudImportSettings_ASCII::GetWidget()
```

[Разбор связанной реализации](symbols-0199.md#sym-198921)

<a id="sym-199592"></a>

## FLidarPointCloudImportSettings_ASCII::HasImportUI

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 155 · function

```
bool FLidarPointCloudImportSettings_ASCII::HasImportUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 155–155

```
155 Возвращает true
```

<a id="sym-199593"></a>

## FLidarPointCloudImportSettings_ASCII::HandleGenerateWidget

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 158 · prototype

```
TSharedRef<SWidget> FLidarPointCloudImportSettings_ASCII::HandleGenerateWidget(FString Item) const
```

[Разбор связанной реализации](symbols-0199.md#sym-198926)

<a id="sym-199594"></a>

## ULidarPointCloudFileIO_ASCII::SupportsImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 171 · function

```
bool ULidarPointCloudFileIO_ASCII::SupportsImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–171

```
171 Возвращает true
```

<a id="sym-199595"></a>

## ULidarPointCloudFileIO_ASCII::SupportsExport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 172 · function

```
bool ULidarPointCloudFileIO_ASCII::SupportsExport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–172

```
172 Возвращает true
```

<a id="sym-199596"></a>

## ULidarPointCloudFileIO_ASCII::CreatePointCloudFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 175 · prototype

```
void ULidarPointCloudFileIO_ASCII::CreatePointCloudFromFile(UObject * WorldContextObject,const FString & Filename,bool bUseAsync,FVector2D RGBRange,FLidarPointCloudImportSettings_ASCII_Columns Columns,FLatentActionInfo LatentInfo,ELidarPointCloudAsyncMode & AsyncMode,float & Progress,ULidarPointCloud * & PointCloud)
```

[Разбор связанной реализации](symbols-0199.md#sym-198914)

<a id="sym-199597"></a>

## ULidarPointCloudFileIO_ASCII::CreatePointCloudFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 176 · prototype

```
ULidarPointCloud * ULidarPointCloudFileIO_ASCII::CreatePointCloudFromFile(const FString & Filename,const FLidarPointCloudAsyncParameters & AsyncParameters,const FVector2D & RGBRange,const FLidarPointCloudImportSettings_ASCII_Columns & Columns)
```

[Разбор связанной реализации](symbols-0199.md#sym-198915)

<a id="sym-199598"></a>

## ULidarPointCloudFileIO_ASCII::HandleImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 178 · prototype

```
bool ULidarPointCloudFileIO_ASCII::HandleImport(const FString & Filename,TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,FLidarPointCloudImportResults & OutImportResults)
```

[Разбор связанной реализации](symbols-0199.md#sym-198911)

<a id="sym-199599"></a>

## ULidarPointCloudFileIO_ASCII::GetImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 179 · function

```
TSharedPtr<FLidarPointCloudImportSettings> ULidarPointCloudFileIO_ASCII::GetImportSettings(const FString & Filename) const
```

AST · строки 179–179

```
179 Возвращает TSharedPtr<FLidarPointCloudImportSettings>(new FLidarPointCloudImportSettings_ASCII(Filename))
```

<a id="sym-199600"></a>

## ULidarPointCloudFileIO_ASCII::HandleExport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 181 · prototype

```
bool ULidarPointCloudFileIO_ASCII::HandleExport(const FString & Filename,class ULidarPointCloud * PointCloud)
```

[Разбор связанной реализации](symbols-0199.md#sym-198912)

<a id="sym-199601"></a>

## ULidarPointCloudFileIO_ASCII::SupportsConcurrentInsertion

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 183 · function

```
bool ULidarPointCloudFileIO_ASCII::SupportsConcurrentInsertion(const FString & Filename) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 183–183

```
183 Возвращает false
```

<a id="sym-199602"></a>

## ULidarPointCloudFileIO_ASCII::ULidarPointCloudFileIO_ASCII

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_ASCII.h, строка 185 · function

```
ULidarPointCloudFileIO_ASCII::ULidarPointCloudFileIO_ASCII()
```

Передаёт управление ULidarPointCloudFileIO::RegisterHandler с аргументами this, { "TXT", "XYZ", "PTS" }. Сам вызов записан как отдельная инструкция.

AST · строки 185–185

```
185 Вызывает ULidarPointCloudFileIO::RegisterHandler(this, { "TXT", "XYZ", "PTS" })
```

<a id="sym-199603"></a>

## FLidarPointCloudImportSettings_E57::FLidarPointCloudImportSettings_E57

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 13 · function

```
FLidarPointCloudImportSettings_E57::FLidarPointCloudImportSettings_E57(const FString & Filename)
```

AST · строки 13–13

```
13 Инициализирует — : FLidarPointCloudImportSettings(Filename)
13 Пустое тело функции.
```

<a id="sym-199604"></a>

## FLidarPointCloudImportSettings_E57::IsFileCompatible

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 14 · function

```
bool FLidarPointCloudImportSettings_E57::IsFileCompatible(const FString & InFilename) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-199605"></a>

## FLidarPointCloudImportSettings_E57::GetUID

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 15 · function

```
FString FLidarPointCloudImportSettings_E57::GetUID() const
```

AST · строки 15–15

```
15 Возвращает "FLidarPointCloudImportSettings_E57"
```

<a id="sym-199606"></a>

## FLidarPointCloudImportSettings_E57::Clone

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 16 · function

```
TSharedPtr<FLidarPointCloudImportSettings> FLidarPointCloudImportSettings_E57::Clone(const FString & NewFilename="")
```

AST · строки 16–21

```
18 Объявляет — TSharedPtr<FLidarPointCloudImportSettings_E57> NewSettings(new FLidarPointCloudImportSettings_E57(NewFilename.IsEmpty() ? Filename : NewFilename));
19 Записывает в NewSettings->bImportAll значение bImportAll
20 Возвращает NewSettings
```

<a id="sym-199607"></a>

## ULidarPointCloudFileIO_E57::SupportsImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 32 · function

```
bool ULidarPointCloudFileIO_E57::SupportsImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-199608"></a>

## ULidarPointCloudFileIO_E57::SupportsExport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 33 · function

```
bool ULidarPointCloudFileIO_E57::SupportsExport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-199609"></a>

## ULidarPointCloudFileIO_E57::HandleImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 35 · prototype

```
bool ULidarPointCloudFileIO_E57::HandleImport(const FString & Filename,TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,FLidarPointCloudImportResults & OutImportResults)
```

[Разбор связанной реализации](symbols-0199.md#sym-198940)

<a id="sym-199610"></a>

## ULidarPointCloudFileIO_E57::HandleExport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 36 · function

```
bool ULidarPointCloudFileIO_E57::HandleExport(const FString & Filename,class ULidarPointCloud * PointCloud)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-199611"></a>

## ULidarPointCloudFileIO_E57::GetImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 38 · function

```
TSharedPtr<FLidarPointCloudImportSettings> ULidarPointCloudFileIO_E57::GetImportSettings(const FString & Filename) const
```

AST · строки 38–38

```
38 Возвращает TSharedPtr<FLidarPointCloudImportSettings>(new FLidarPointCloudImportSettings_E57(Filename))
```

<a id="sym-199612"></a>

## ULidarPointCloudFileIO_E57::SupportsConcurrentInsertion

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 40 · function

```
bool ULidarPointCloudFileIO_E57::SupportsConcurrentInsertion(const FString & Filename) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-199613"></a>

## ULidarPointCloudFileIO_E57::ULidarPointCloudFileIO_E57

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_E57.h, строка 43 · function

```
ULidarPointCloudFileIO_E57::ULidarPointCloudFileIO_E57()
```

AST · строки 43–48

```
45 Ветка препроцессора — #if LIBE57SUPPORTED
46   Вызывает ULidarPointCloudFileIO::RegisterHandler(this, { "E57" })
```

<a id="sym-199614"></a>

## FLidarPointCloudImportSettings_LAS::FLidarPointCloudImportSettings_LAS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 14 · function

```
FLidarPointCloudImportSettings_LAS::FLidarPointCloudImportSettings_LAS(const FString & Filename)
```

AST · строки 14–14

```
14 Инициализирует — : FLidarPointCloudImportSettings(Filename)
14 Пустое тело функции.
```

<a id="sym-199615"></a>

## FLidarPointCloudImportSettings_LAS::IsFileCompatible

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 15 · function

```
bool FLidarPointCloudImportSettings_LAS::IsFileCompatible(const FString & InFilename) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-199616"></a>

## FLidarPointCloudImportSettings_LAS::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 16 · prototype

```
void FLidarPointCloudImportSettings_LAS::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0199.md#sym-198975)

<a id="sym-199617"></a>

## FLidarPointCloudImportSettings_LAS::GetUID

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 17 · function

```
FString FLidarPointCloudImportSettings_LAS::GetUID() const
```

AST · строки 17–17

```
17 Возвращает "FLidarPointCloudImportSettings_LAS"
```

<a id="sym-199618"></a>

## FLidarPointCloudImportSettings_LAS::Clone

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 18 · function

```
TSharedPtr<FLidarPointCloudImportSettings> FLidarPointCloudImportSettings_LAS::Clone(const FString & NewFilename="")
```

AST · строки 18–23

```
20 Объявляет — TSharedPtr<FLidarPointCloudImportSettings_LAS> NewSettings(new FLidarPointCloudImportSettings_LAS(NewFilename.IsEmpty() ? Filename : NewFilename));
21 Записывает в NewSettings->bImportAll значение bImportAll
22 Возвращает NewSettings
```

<a id="sym-199619"></a>

## ULidarPointCloudFileIO_LAS::SupportsImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 32 · function

```
bool ULidarPointCloudFileIO_LAS::SupportsImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-199620"></a>

## ULidarPointCloudFileIO_LAS::SupportsExport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 33 · function

```
bool ULidarPointCloudFileIO_LAS::SupportsExport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-199621"></a>

## ULidarPointCloudFileIO_LAS::GetImportSettings

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 35 · function

```
TSharedPtr<FLidarPointCloudImportSettings> ULidarPointCloudFileIO_LAS::GetImportSettings(const FString & Filename) const
```

AST · строки 35–35

```
35 Возвращает TSharedPtr<FLidarPointCloudImportSettings>(new FLidarPointCloudImportSettings_LAS(Filename))
```

<a id="sym-199622"></a>

## ULidarPointCloudFileIO_LAS::HandleImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 37 · prototype

```
bool ULidarPointCloudFileIO_LAS::HandleImport(const FString & Filename,TSharedPtr<FLidarPointCloudImportSettings> ImportSettings,FLidarPointCloudImportResults & OutImportResults)
```

[Разбор связанной реализации](symbols-0199.md#sym-198964)

<a id="sym-199623"></a>

## ULidarPointCloudFileIO_LAS::HandleExport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 38 · prototype

```
bool ULidarPointCloudFileIO_LAS::HandleExport(const FString & Filename,ULidarPointCloud * PointCloud)
```

[Разбор связанной реализации](symbols-0199.md#sym-198969)

<a id="sym-199624"></a>

## ULidarPointCloudFileIO_LAS::SupportsConcurrentInsertion

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 40 · prototype

```
bool ULidarPointCloudFileIO_LAS::SupportsConcurrentInsertion(const FString & Filename) const
```

[Разбор связанной реализации](symbols-0199.md#sym-198974)

<a id="sym-199625"></a>

## ULidarPointCloudFileIO_LAS::ULidarPointCloudFileIO_LAS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 42 · function

```
ULidarPointCloudFileIO_LAS::ULidarPointCloudFileIO_LAS()
```

AST · строки 42–48

```
44 Вызывает ULidarPointCloudFileIO::RegisterHandler(this, { "LAS" })
45 Ветка препроцессора — #if LASZIPSUPPORTED
46   Вызывает ULidarPointCloudFileIO::RegisterHandler(this, { "LAZ" })
```

<a id="sym-199626"></a>

## ULidarPointCloudFileIO_LAS::HandleImportLAS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 51 · prototype

```
bool ULidarPointCloudFileIO_LAS::HandleImportLAS(const FString & Filename,FLidarPointCloudImportResults & OutImportResults)
```

[Разбор связанной реализации](symbols-0199.md#sym-198965)

<a id="sym-199627"></a>

## ULidarPointCloudFileIO_LAS::HandleExportLAS

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 52 · prototype

```
bool ULidarPointCloudFileIO_LAS::HandleExportLAS(const FString & Filename,ULidarPointCloud * PointCloud)
```

[Разбор связанной реализации](symbols-0199.md#sym-198970)

<a id="sym-199628"></a>

## ULidarPointCloudFileIO_LAS::HandleImportLAZ

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 55 · prototype

```
bool ULidarPointCloudFileIO_LAS::HandleImportLAZ(const FString & Filename,FLidarPointCloudImportResults & OutImportResults)
```

[Разбор связанной реализации](symbols-0199.md#sym-198967)

<a id="sym-199629"></a>

## ULidarPointCloudFileIO_LAS::HandleExportLAZ

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/IO/LidarPointCloudFileIO_LAS.h, строка 56 · prototype

```
bool ULidarPointCloudFileIO_LAS::HandleExportLAZ(const FString & Filename,ULidarPointCloud * PointCloud)
```

[Разбор связанной реализации](symbols-0199.md#sym-198972)

<a id="sym-199630"></a>

## FLidarPointCloudAsyncParameters::FLidarPointCloudAsyncParameters

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 50 · function

```
FLidarPointCloudAsyncParameters::FLidarPointCloudAsyncParameters(bool bUseAsync,TFunction<void (float)> ProgressCallback=nullptr,TFunction<void (bool)> CompletionCallback=nullptr)
```

AST · строки 50–55

```
51 Инициализирует — : bUseAsync(bUseAsync) , ProgressCallback(MoveTemp(ProgressCallback)) , CompletionCallback(MoveTemp(CompletionCallback))
54 Пустое тело функции.
```

<a id="sym-199631"></a>

## DECLARE_EVENT

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 59 · prototype

```
DECLARE_EVENT(ULidarPointCloud,FOnPointCloudChanged)
```

Явное объявление · строки 59–59

```
Объявляет событие. Аргументы объявления — (ULidarPointCloud,FOnPointCloudChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-199632"></a>

## ULidarPointCloud::FLidarPointCloudNotificationManager::FLidarPointCloudNotificationManager

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 151 · function

```
ULidarPointCloud::FLidarPointCloudNotificationManager::FLidarPointCloudNotificationManager()
```

AST · строки 151–151

```
151 Инициализирует — : FLidarPointCloudNotificationManager(nullptr)
151 Пустое тело функции.
```

<a id="sym-199633"></a>

## ULidarPointCloud::FLidarPointCloudNotificationManager::FLidarPointCloudNotificationManager

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 152 · function

```
ULidarPointCloud::FLidarPointCloudNotificationManager::FLidarPointCloudNotificationManager(TWeakObjectPtr<ULidarPointCloud> Owner)
```

AST · строки 152–152

```
152 Инициализирует — : Owner(Owner)
152 Пустое тело функции.
```

<a id="sym-199634"></a>

## ULidarPointCloud::FLidarPointCloudNotificationManager::Create

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 153 · prototype

```
TSharedRef<FLidarPointCloudNotification,ESPMode::ThreadSafe> ULidarPointCloud::FLidarPointCloudNotificationManager::Create(const FString & Text,FThreadSafeBool * bCancelPtr=nullptr,const FString & Icon="ClassIcon32.LidarPointCloud")
```

[Разбор связанной реализации](symbols-0199.md#sym-198997)

<a id="sym-199635"></a>

## ULidarPointCloud::FLidarPointCloudNotificationManager::CloseAll

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 154 · prototype

```
void ULidarPointCloud::FLidarPointCloudNotificationManager::CloseAll()
```

[Разбор связанной реализации](symbols-0199.md#sym-198998)

<a id="sym-199636"></a>

## ULidarPointCloud::ULidarPointCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 172 · prototype

```
ULidarPointCloud::ULidarPointCloud()
```

[Разбор связанной реализации](symbols-0199.md#sym-198999)

<a id="sym-199637"></a>

## ULidarPointCloud::OnPointCloudRebuilt

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 174 · function

```
FOnPointCloudChanged & ULidarPointCloud::OnPointCloudRebuilt()
```

Границы Ctags · строки 174–174

```
174 Возвращает OnPointCloudRebuiltEvent
```

<a id="sym-199638"></a>

## ULidarPointCloud::OnPointCloudCollisionUpdated

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 175 · function

```
FOnPointCloudChanged & ULidarPointCloud::OnPointCloudCollisionUpdated()
```

Границы Ctags · строки 175–175

```
175 Возвращает OnPointCloudUpdateCollisionEvent
```

<a id="sym-199639"></a>

## ULidarPointCloud::OnPointCloudNormalsUpdated

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 176 · function

```
FOnPointCloudChanged & ULidarPointCloud::OnPointCloudNormalsUpdated()
```

Границы Ctags · строки 176–176

```
176 Возвращает OnPointCloudNormalsUpdatedEvent
```

<a id="sym-199640"></a>

## ULidarPointCloud::OnPreSaveCleanup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 177 · function

```
FOnPointCloudChanged & ULidarPointCloud::OnPreSaveCleanup()
```

Границы Ctags · строки 177–177

```
177 Возвращает OnPreSaveCleanupEvent
```

<a id="sym-199641"></a>

## ULidarPointCloud::Serialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 180 · prototype

```
void ULidarPointCloud::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0199.md#sym-199000)

Комментарий исходника

```
Begin UObject Interface.
```

<a id="sym-199642"></a>

## ULidarPointCloud::PostLoad

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 181 · prototype

```
void ULidarPointCloud::PostLoad()
```

[Разбор связанной реализации](symbols-0200.md#sym-199001)

<a id="sym-199643"></a>

## ULidarPointCloud::GetAssetRegistryTags

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 182 · prototype

```
void ULidarPointCloud::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199003)

<a id="sym-199644"></a>

## ULidarPointCloud::GetAssetRegistryTags

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 184 · prototype

```
void ULidarPointCloud::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199002)

<a id="sym-199645"></a>

## ULidarPointCloud::BeginDestroy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 185 · prototype

```
void ULidarPointCloud::BeginDestroy()
```

[Разбор связанной реализации](symbols-0200.md#sym-199004)

<a id="sym-199646"></a>

## ULidarPointCloud::PreSave

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 186 · prototype

```
void ULidarPointCloud::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0200.md#sym-199005)

<a id="sym-199647"></a>

## ULidarPointCloud::ClearAllCachedCookedPlatformData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 188 · prototype

```
void ULidarPointCloud::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-0200.md#sym-199006)

<a id="sym-199648"></a>

## ULidarPointCloud::PostEditChangeProperty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 189 · prototype

```
void ULidarPointCloud::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0200.md#sym-199007)

<a id="sym-199649"></a>

## ULidarPointCloud::GetNumLODs

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 194 · function

```
int32 ULidarPointCloud::GetNumLODs() const
```

Возвращает результат Octree.GetNumLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает Octree.GetNumLODs()
```

<a id="sym-199650"></a>

## ULidarPointCloud::GetNumPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 197 · function

```
int64 ULidarPointCloud::GetNumPoints() const
```

Возвращает результат Octree.GetNumPoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает Octree.GetNumPoints()
```

<a id="sym-199651"></a>

## ULidarPointCloud::GetNumVisiblePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 200 · function

```
int64 ULidarPointCloud::GetNumVisiblePoints() const
```

Возвращает результат Octree.GetNumVisiblePoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает Octree.GetNumVisiblePoints()
```

<a id="sym-199652"></a>

## ULidarPointCloud::GetNumNodes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 203 · function

```
int32 ULidarPointCloud::GetNumNodes() const
```

Возвращает результат Octree.GetNumNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает Octree.GetNumNodes()
```

<a id="sym-199653"></a>

## ULidarPointCloud::GetEstimatedPointSpacing

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 206 · function

```
float ULidarPointCloud::GetEstimatedPointSpacing() const
```

Возвращает результат Octree.GetEstimatedPointSpacing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает Octree.GetEstimatedPointSpacing()
```

<a id="sym-199654"></a>

## ULidarPointCloud::GetDataSize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 210 · prototype

```
int32 ULidarPointCloud::GetDataSize() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199008)

Комментарий исходника

```
Returns the amount of memory in MB used to store the point cloud.
```

<a id="sym-199655"></a>

## ULidarPointCloud::GetSourcePath

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 213 · function

```
FString ULidarPointCloud::GetSourcePath() const
```

AST · строки 213–213

```
213 Возвращает SourcePath.FilePath
```

<a id="sym-199656"></a>

## ULidarPointCloud::IsOptimizedForDynamicData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 216 · function

```
bool ULidarPointCloud::IsOptimizedForDynamicData() const
```

AST · строки 216–216

```
216 Возвращает bOptimizedForDynamicData
```

<a id="sym-199657"></a>

## ULidarPointCloud::GetBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 219 · function

```
FBox ULidarPointCloud::GetBounds(bool bUseOriginalCoordinates=false) const
```

AST · строки 219–219

```
219 Возвращает Octree.GetBounds().ShiftBy(bUseOriginalCoordinates ? OriginalCoordinates : LocationOffset)
```

<a id="sym-199658"></a>

## ULidarPointCloud::RefreshBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 223 · prototype

```
void ULidarPointCloud::RefreshBounds()
```

[Разбор связанной реализации](symbols-0200.md#sym-199009)

Комментарий исходника

```
Recalculates and updates points bounds.
```

<a id="sym-199659"></a>

## ULidarPointCloud::HasCollisionData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 227 · prototype

```
bool ULidarPointCloud::HasCollisionData() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199010)

Комментарий исходника

```
Returns true, if the Octree has collision built
```

<a id="sym-199660"></a>

## ULidarPointCloud::GetColliderPolys

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 231 · prototype

```
int32 ULidarPointCloud::GetColliderPolys() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199011)

Комментарий исходника

```
Returns the number of polygons in the collider or 0 if no collider is built
```

<a id="sym-199661"></a>

## ULidarPointCloud::RefreshRendering

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 234 · prototype

```
void ULidarPointCloud::RefreshRendering()
```

[Разбор связанной реализации](symbols-0200.md#sym-199012)

<a id="sym-199662"></a>

## ULidarPointCloud::GetClassificationsImported

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 236 · function

```
TArray<uint8> ULidarPointCloud::GetClassificationsImported()
```

AST · строки 236–236

```
236 Возвращает ClassificationsImported
```

<a id="sym-199663"></a>

## ULidarPointCloud::HasPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 240 · function

```
bool ULidarPointCloud::HasPointsInSphere(FVector Center,float Radius,bool bVisibleOnly) const
```

AST · строки 240–243

```
242 Возвращает HasPointsInSphere(FSphere(Center, Radius), bVisibleOnly)
```

<a id="sym-199664"></a>

## ULidarPointCloud::HasPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 244 · function

```
bool ULidarPointCloud::HasPointsInSphere(const FSphere & Sphere,bool bVisibleOnly) const
```

AST · строки 244–247

```
246 Возвращает Octree.HasPointsInSphere(FSphere(Sphere.Center - LocationOffset, Sphere.W), bVisibleOnly)
```

<a id="sym-199665"></a>

## ULidarPointCloud::HasPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 251 · function

```
bool ULidarPointCloud::HasPointsInBox(FVector Center,FVector Extent,bool bVisibleOnly) const
```

AST · строки 251–254

```
253 Возвращает HasPointsInBox(FBox(Center - Extent, Center + Extent), bVisibleOnly)
```

<a id="sym-199666"></a>

## ULidarPointCloud::HasPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 255 · function

```
bool ULidarPointCloud::HasPointsInBox(const FBox & Box,bool bVisibleOnly) const
```

AST · строки 255–258

```
257 Возвращает Octree.HasPointsInBox(Box.ShiftBy(-LocationOffset), bVisibleOnly)
```

<a id="sym-199667"></a>

## ULidarPointCloud::HasPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 262 · function

```
bool ULidarPointCloud::HasPointsByRay(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly) const
```

AST · строки 262–265

```
264 Возвращает HasPointsByRay(FLidarPointCloudRay(Origin, Direction), Radius, bVisibleOnly)
```

<a id="sym-199668"></a>

## ULidarPointCloud::HasPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 266 · function

```
bool ULidarPointCloud::HasPointsByRay(const FLidarPointCloudRay & Ray,float Radius,bool bVisibleOnly) const
```

AST · строки 266–269

```
268 Возвращает Octree.HasPointsByRay(Ray.ShiftBy(-LocationOffset), Radius, bVisibleOnly)
```

<a id="sym-199669"></a>

## ULidarPointCloud::GetPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 272 · prototype

```
void ULidarPointCloud::GetPoints(TArray<FLidarPointCloudPoint * > & Points,int64 StartIndex=0,int64 Count=-1)
```

[Разбор связанной реализации](symbols-0200.md#sym-199014)

Комментарий исходника

```
Populates the given array with points from the tree
```

<a id="sym-199670"></a>

## ULidarPointCloud::GetPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 273 · prototype

```
void ULidarPointCloud::GetPoints(TArray64<FLidarPointCloudPoint * > & Points,int64 StartIndex=0,int64 Count=-1)
```

[Разбор связанной реализации](symbols-0200.md#sym-199013)

<a id="sym-199671"></a>

## ULidarPointCloud::GetPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 276 · prototype

```
void ULidarPointCloud::GetPointsInSphere(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199016)

Комментарий исходника

```
Populates the array with the list of points within the given sphere.
```

<a id="sym-199672"></a>

## ULidarPointCloud::GetPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 277 · prototype

```
void ULidarPointCloud::GetPointsInSphere(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199015)

<a id="sym-199673"></a>

## ULidarPointCloud::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 280 · prototype

```
void ULidarPointCloud::GetPointsInBox(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199018)

Комментарий исходника

```
Populates the array with the list of points within the given box.
```

<a id="sym-199674"></a>

## ULidarPointCloud::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 281 · prototype

```
void ULidarPointCloud::GetPointsInBox(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199017)

<a id="sym-199675"></a>

## ULidarPointCloud::GetPointsInConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 287 · prototype

```
void ULidarPointCloud::GetPointsInConvexVolume(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & ConvexVolume,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199020)

Комментарий исходника

```
Populates the array with the list of points within the given convex volume.
The volume is assumed to include the LocationOffset of the asset
```

<a id="sym-199676"></a>

## ULidarPointCloud::GetPointsInConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 288 · prototype

```
void ULidarPointCloud::GetPointsInConvexVolume(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & ConvexVolume,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199019)

<a id="sym-199677"></a>

## ULidarPointCloud::GetPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 295 · prototype

```
TArray<FLidarPointCloudPoint> ULidarPointCloud::GetPointsAsCopies(bool bReturnWorldSpace,int32 StartIndex=0,int32 Count=-1) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199023)

Комментарий исходника

```
Returns an array with copies of points from the tree
If ReturnWorldSpace is selected, the points' locations will be converted into absolute value, otherwise they will be relative to the center of the cloud.
```

<a id="sym-199678"></a>

## ULidarPointCloud::GetPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 296 · prototype

```
void ULidarPointCloud::GetPointsAsCopies(TArray<FLidarPointCloudPoint> & Points,bool bReturnWorldSpace,int64 StartIndex=0,int64 Count=-1) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199025)

<a id="sym-199679"></a>

## ULidarPointCloud::GetPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 297 · prototype

```
void ULidarPointCloud::GetPointsAsCopies(TArray64<FLidarPointCloudPoint> & Points,bool bReturnWorldSpace,int64 StartIndex=0,int64 Count=-1) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199024)

<a id="sym-199680"></a>

## ULidarPointCloud::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 304 · prototype

```
TArray<FLidarPointCloudPoint> ULidarPointCloud::GetPointsInSphereAsCopies(FVector Center,float Radius,bool bVisibleOnly,bool bReturnWorldSpace)
```

[Разбор связанной реализации](symbols-0200.md#sym-199026)

Комментарий исходника

```
Returns an array with copies of points within the given sphere
If ReturnWorldSpace is selected, the points' locations will be converted into absolute value, otherwise they will be relative to the center of the cloud.
```

<a id="sym-199681"></a>

## ULidarPointCloud::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 305 · prototype

```
void ULidarPointCloud::GetPointsInSphereAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199028)

<a id="sym-199682"></a>

## ULidarPointCloud::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 306 · prototype

```
void ULidarPointCloud::GetPointsInSphereAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199027)

<a id="sym-199683"></a>

## ULidarPointCloud::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 313 · prototype

```
TArray<FLidarPointCloudPoint> ULidarPointCloud::GetPointsInBoxAsCopies(FVector Center,FVector Extent,bool bVisibleOnly,bool bReturnWorldSpace)
```

[Разбор связанной реализации](symbols-0200.md#sym-199029)

Комментарий исходника

```
Returns an array with copies of points within the given box
If ReturnWorldSpace is selected, the points' locations will be converted into absolute value, otherwise they will be relative to the center of the cloud.
```

<a id="sym-199684"></a>

## ULidarPointCloud::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 314 · prototype

```
void ULidarPointCloud::GetPointsInBoxAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199031)

<a id="sym-199685"></a>

## ULidarPointCloud::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 315 · prototype

```
void ULidarPointCloud::GetPointsInBoxAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199030)

<a id="sym-199686"></a>

## ULidarPointCloud::LineTraceSingle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 319 · prototype

```
bool ULidarPointCloud::LineTraceSingle(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly,FLidarPointCloudPoint & PointHit)
```

[Разбор связанной реализации](symbols-0200.md#sym-199032)

Комментарий исходника

```
Performs a raycast test against the point cloud. Returns the pointer if hit or nullptr otherwise.
```

<a id="sym-199687"></a>

## ULidarPointCloud::LineTraceSingle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 320 · function

```
FLidarPointCloudPoint * ULidarPointCloud::LineTraceSingle(const FLidarPointCloudRay & Ray,const float & Radius,const bool & bVisibleOnly)
```

AST · строки 320–320

```
320 Возвращает Octree.RaycastSingle(Ray.ShiftBy(-LocationOffset), Radius, bVisibleOnly)
```

<a id="sym-199688"></a>

## ULidarPointCloud::LineTraceMulti

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 329 · function

```
bool ULidarPointCloud::LineTraceMulti(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly,bool bReturnWorldSpace,TArray<FLidarPointCloudPoint> & OutHits)
```

AST · строки 329–329

```
329 Возвращает LineTraceMulti(FLidarPointCloudRay(Origin, Direction), Radius, bVisibleOnly, bReturnWorldSpace, OutHits)
```

<a id="sym-199689"></a>

## ULidarPointCloud::LineTraceMulti

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 330 · function

```
bool ULidarPointCloud::LineTraceMulti(const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly,bool bReturnWorldSpace,TArray<FLidarPointCloudPoint> & OutHits)
```

AST · строки 330–334

```
332 Объявляет — FTransform LocalToWorld(LocationOffset);
333 Возвращает Octree.RaycastMulti(Ray.ShiftBy(-LocationOffset), Radius, bVisibleOnly, bReturnWorldSpace ? &LocalToWorld : nullptr, OutHits)
```

<a id="sym-199690"></a>

## ULidarPointCloud::LineTraceMulti

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 335 · function

```
bool ULidarPointCloud::LineTraceMulti(const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly,TArray<FLidarPointCloudPoint * > & OutHits)
```

AST · строки 335–335

```
335 Возвращает Octree.RaycastMulti(Ray.ShiftBy(-LocationOffset), Radius, bVisibleOnly, OutHits)
```

<a id="sym-199691"></a>

## ULidarPointCloud::SetVisibilityOfPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 339 · function

```
void ULidarPointCloud::SetVisibilityOfPointsInSphere(bool bNewVisibility,FVector Center,float Radius)
```

AST · строки 339–339

```
339 Вызывает SetVisibilityOfPointsInSphere(bNewVisibility, FSphere(Center, Radius))
```

<a id="sym-199692"></a>

## ULidarPointCloud::SetVisibilityOfPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 340 · function

```
void ULidarPointCloud::SetVisibilityOfPointsInSphere(const bool & bNewVisibility,FSphere Sphere)
```

AST · строки 340–344

```
342 Обновляет Sphere.Center операцией -= с LocationOffset
343 Вызывает Octree.SetVisibilityOfPointsInSphere(bNewVisibility, Sphere)
```

<a id="sym-199693"></a>

## ULidarPointCloud::SetVisibilityOfPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 348 · function

```
void ULidarPointCloud::SetVisibilityOfPointsInBox(bool bNewVisibility,FVector Center,FVector Extent)
```

AST · строки 348–348

```
348 Вызывает SetVisibilityOfPointsInBox(bNewVisibility, FBox(Center - Extent, Center + Extent))
```

<a id="sym-199694"></a>

## ULidarPointCloud::SetVisibilityOfPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 349 · function

```
void ULidarPointCloud::SetVisibilityOfPointsInBox(const bool & bNewVisibility,const FBox & Box)
```

AST · строки 349–349

```
349 Вызывает Octree.SetVisibilityOfPointsInBox(bNewVisibility, Box.ShiftBy(-LocationOffset))
```

<a id="sym-199695"></a>

## ULidarPointCloud::SetVisibilityOfFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 353 · function

```
void ULidarPointCloud::SetVisibilityOfFirstPointByRay(bool bNewVisibility,FVector Origin,FVector Direction,float Radius)
```

AST · строки 353–353

```
353 Вызывает SetVisibilityOfFirstPointByRay(bNewVisibility, FLidarPointCloudRay(Origin, Direction), Radius)
```

<a id="sym-199696"></a>

## ULidarPointCloud::SetVisibilityOfFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 354 · function

```
void ULidarPointCloud::SetVisibilityOfFirstPointByRay(const bool & bNewVisibility,const FLidarPointCloudRay & Ray,const float & Radius)
```

AST · строки 354–354

```
354 Вызывает Octree.SetVisibilityOfFirstPointByRay(bNewVisibility, Ray.ShiftBy(-LocationOffset), Radius)
```

<a id="sym-199697"></a>

## ULidarPointCloud::SetVisibilityOfPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 358 · function

```
void ULidarPointCloud::SetVisibilityOfPointsByRay(bool bNewVisibility,FVector Origin,FVector Direction,float Radius)
```

AST · строки 358–358

```
358 Вызывает SetVisibilityOfPointsByRay(bNewVisibility, FLidarPointCloudRay(Origin, Direction), Radius)
```

<a id="sym-199698"></a>

## ULidarPointCloud::SetVisibilityOfPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 359 · function

```
void ULidarPointCloud::SetVisibilityOfPointsByRay(const bool & bNewVisibility,const FLidarPointCloudRay & Ray,const float & Radius)
```

AST · строки 359–359

```
359 Вызывает Octree.SetVisibilityOfPointsByRay(bNewVisibility, Ray.ShiftBy(-LocationOffset), Radius)
```

<a id="sym-199699"></a>

## ULidarPointCloud::HideAll

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 363 · function

```
void ULidarPointCloud::HideAll()
```

Передаёт управление Octree.HideAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 363–363

```
363 Вызывает Octree.HideAll()
```

<a id="sym-199700"></a>

## ULidarPointCloud::UnhideAll

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 367 · function

```
void ULidarPointCloud::UnhideAll()
```

Передаёт управление Octree.UnhideAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 367–367

```
367 Вызывает Octree.UnhideAll()
```

<a id="sym-199701"></a>

## ULidarPointCloud::ExecuteActionOnAllPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 370 · function

```
void ULidarPointCloud::ExecuteActionOnAllPoints(TFunction<void (FLidarPointCloudPoint *)> Action,const bool & bVisibleOnly)
```

AST · строки 370–370

```
370 Вызывает Octree.ExecuteActionOnAllPoints(MoveTemp(Action), bVisibleOnly)
```

<a id="sym-199702"></a>

## ULidarPointCloud::ExecuteActionOnPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 373 · function

```
void ULidarPointCloud::ExecuteActionOnPointsInSphere(TFunction<void (FLidarPointCloudPoint *)> Action,const FVector & Center,const float & Radius,const bool & bVisibleOnly)
```

AST · строки 373–373

```
373 Вызывает ExecuteActionOnPointsInSphere(MoveTemp(Action), FSphere(Center, Radius), bVisibleOnly)
```

<a id="sym-199703"></a>

## ULidarPointCloud::ExecuteActionOnPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 374 · function

```
void ULidarPointCloud::ExecuteActionOnPointsInSphere(TFunction<void (FLidarPointCloudPoint *)> Action,FSphere Sphere,const bool & bVisibleOnly)
```

AST · строки 374–378

```
376 Обновляет Sphere.Center операцией -= с LocationOffset
377 Вызывает Octree.ExecuteActionOnPointsInSphere(MoveTemp(Action), Sphere, bVisibleOnly)
```

<a id="sym-199704"></a>

## ULidarPointCloud::ExecuteActionOnPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 381 · function

```
void ULidarPointCloud::ExecuteActionOnPointsInBox(TFunction<void (FLidarPointCloudPoint *)> Action,const FVector & Center,const FVector & Extent,const bool & bVisibleOnly)
```

AST · строки 381–381

```
381 Вызывает ExecuteActionOnPointsInBox(MoveTemp(Action), FBox(Center - Extent, Center + Extent), bVisibleOnly)
```

<a id="sym-199705"></a>

## ULidarPointCloud::ExecuteActionOnPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 382 · function

```
void ULidarPointCloud::ExecuteActionOnPointsInBox(TFunction<void (FLidarPointCloudPoint *)> Action,const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 382–382

```
382 Вызывает Octree.ExecuteActionOnPointsInBox(MoveTemp(Action), Box.ShiftBy(-LocationOffset), bVisibleOnly)
```

<a id="sym-199706"></a>

## ULidarPointCloud::ExecuteActionOnFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 385 · function

```
void ULidarPointCloud::ExecuteActionOnFirstPointByRay(TFunction<void (FLidarPointCloudPoint *)> Action,const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly)
```

AST · строки 385–385

```
385 Вызывает Octree.ExecuteActionOnFirstPointByRay(MoveTemp(Action), Ray.ShiftBy(-LocationOffset), Radius, bVisibleOnly)
```

<a id="sym-199707"></a>

## ULidarPointCloud::ExecuteActionOnPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 388 · function

```
void ULidarPointCloud::ExecuteActionOnPointsByRay(TFunction<void (FLidarPointCloudPoint *)> Action,const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly)
```

AST · строки 388–388

```
388 Вызывает Octree.ExecuteActionOnPointsByRay(MoveTemp(Action), Ray.ShiftBy(-LocationOffset), Radius, bVisibleOnly)
```

<a id="sym-199708"></a>

## ULidarPointCloud::ApplyColorToAllPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 392 · function

```
void ULidarPointCloud::ApplyColorToAllPoints(const FColor & NewColor,const bool & bVisibleOnly)
```

Передаёт управление Octree.ApplyColorToAllPoints с аргументами NewColor, bVisibleOnly. Сам вызов записан как отдельная инструкция.

AST · строки 392–392

```
392 Вызывает Octree.ApplyColorToAllPoints(NewColor, bVisibleOnly)
```

<a id="sym-199709"></a>

## ULidarPointCloud::ApplyColorToPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 396 · function

```
void ULidarPointCloud::ApplyColorToPointsInSphere(FColor NewColor,FVector Center,float Radius,bool bVisibleOnly)
```

AST · строки 396–396

```
396 Вызывает ApplyColorToPointsInSphere(NewColor, FSphere(Center, Radius), bVisibleOnly)
```

<a id="sym-199710"></a>

## ULidarPointCloud::ApplyColorToPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 397 · function

```
void ULidarPointCloud::ApplyColorToPointsInSphere(const FColor & NewColor,FSphere Sphere,const bool & bVisibleOnly)
```

AST · строки 397–401

```
399 Обновляет Sphere.Center операцией -= с LocationOffset
400 Вызывает Octree.ApplyColorToPointsInSphere(NewColor, Sphere, bVisibleOnly)
```

<a id="sym-199711"></a>

## ULidarPointCloud::ApplyColorToPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 405 · function

```
void ULidarPointCloud::ApplyColorToPointsInBox(FColor NewColor,FVector Center,FVector Extent,bool bVisibleOnly)
```

AST · строки 405–405

```
405 Вызывает ApplyColorToPointsInBox(NewColor, FBox(Center - Extent, Center + Extent), bVisibleOnly)
```

<a id="sym-199712"></a>

## ULidarPointCloud::ApplyColorToPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 406 · function

```
void ULidarPointCloud::ApplyColorToPointsInBox(const FColor & NewColor,const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 406–406

```
406 Вызывает Octree.ApplyColorToPointsInBox(NewColor, Box.ShiftBy(-LocationOffset), bVisibleOnly)
```

<a id="sym-199713"></a>

## ULidarPointCloud::ApplyColorToFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 410 · function

```
void ULidarPointCloud::ApplyColorToFirstPointByRay(FColor NewColor,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 410–410

```
410 Вызывает ApplyColorToFirstPointByRay(NewColor, FLidarPointCloudRay(Origin, Direction), Radius, bVisibleOnly)
```

<a id="sym-199714"></a>

## ULidarPointCloud::ApplyColorToFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 411 · function

```
void ULidarPointCloud::ApplyColorToFirstPointByRay(const FColor & NewColor,const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly)
```

AST · строки 411–411

```
411 Вызывает Octree.ApplyColorToFirstPointByRay(NewColor, Ray.ShiftBy(-LocationOffset), Radius, bVisibleOnly)
```

<a id="sym-199715"></a>

## ULidarPointCloud::ApplyColorToPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 415 · function

```
void ULidarPointCloud::ApplyColorToPointsByRay(FColor NewColor,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 415–415

```
415 Вызывает ApplyColorToPointsByRay(NewColor, FLidarPointCloudRay(Origin, Direction), Radius, bVisibleOnly)
```

<a id="sym-199716"></a>

## ULidarPointCloud::ApplyColorToPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 416 · function

```
void ULidarPointCloud::ApplyColorToPointsByRay(const FColor & NewColor,const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly)
```

AST · строки 416–416

```
416 Вызывает Octree.ApplyColorToPointsByRay(NewColor, Ray.ShiftBy(-LocationOffset), Radius, bVisibleOnly)
```

<a id="sym-199717"></a>

## ULidarPointCloud::MarkPointVisibilityDirty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 423 · function

```
void ULidarPointCloud::MarkPointVisibilityDirty()
```

Передаёт управление Octree.MarkPointVisibilityDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 423–423

```
423 Вызывает Octree.MarkPointVisibilityDirty()
```

<a id="sym-199718"></a>

## ULidarPointCloud::SelectByConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 427 · prototype

```
void ULidarPointCloud::SelectByConvexVolume(FConvexVolume ConvexVolume,bool bAdditive,bool bApplyLocationOffset,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199033)

Комментарий исходника

```
Set of editor helper functions
```

<a id="sym-199719"></a>

## ULidarPointCloud::SelectBySphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 428 · prototype

```
void ULidarPointCloud::SelectBySphere(FSphere Sphere,bool bAdditive,bool bApplyLocationOffset,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199034)

<a id="sym-199720"></a>

## ULidarPointCloud::HideSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 429 · prototype

```
void ULidarPointCloud::HideSelected()
```

[Разбор связанной реализации](symbols-0200.md#sym-199035)

<a id="sym-199721"></a>

## ULidarPointCloud::DeleteSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 430 · prototype

```
void ULidarPointCloud::DeleteSelected()
```

[Разбор связанной реализации](symbols-0200.md#sym-199036)

<a id="sym-199722"></a>

## ULidarPointCloud::InvertSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 431 · prototype

```
void ULidarPointCloud::InvertSelection()
```

[Разбор связанной реализации](symbols-0200.md#sym-199037)

<a id="sym-199723"></a>

## ULidarPointCloud::NumSelectedPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 432 · prototype

```
int64 ULidarPointCloud::NumSelectedPoints() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199038)

<a id="sym-199724"></a>

## ULidarPointCloud::HasSelectedPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 433 · prototype

```
bool ULidarPointCloud::HasSelectedPoints() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199039)

<a id="sym-199725"></a>

## ULidarPointCloud::GetSelectedPointsAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 435 · prototype

```
void ULidarPointCloud::GetSelectedPointsAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & SelectedPoints,FTransform Transform) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199040)

<a id="sym-199726"></a>

## ULidarPointCloud::GetSelectedPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 436 · prototype

```
void ULidarPointCloud::GetSelectedPointsAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199041)

<a id="sym-199727"></a>

## ULidarPointCloud::GetSelectedPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 437 · prototype

```
void ULidarPointCloud::GetSelectedPointsAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199042)

<a id="sym-199728"></a>

## ULidarPointCloud::CalculateNormalsForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 438 · prototype

```
void ULidarPointCloud::CalculateNormalsForSelection()
```

[Разбор связанной реализации](symbols-0200.md#sym-199043)

<a id="sym-199729"></a>

## ULidarPointCloud::ClearSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 439 · prototype

```
void ULidarPointCloud::ClearSelection()
```

[Разбор связанной реализации](symbols-0200.md#sym-199045)

<a id="sym-199730"></a>

## ULidarPointCloud::BuildStaticMeshBuffersForSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 440 · prototype

```
void ULidarPointCloud::BuildStaticMeshBuffersForSelection(float CellSize,LidarPointCloudMeshing::FMeshBuffers * OutMeshBuffers,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0200.md#sym-199046)

<a id="sym-199731"></a>

## ULidarPointCloud::SetSourcePath

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 444 · prototype

```
void ULidarPointCloud::SetSourcePath(const FString & NewSourcePath)
```

[Разбор связанной реализации](symbols-0200.md#sym-199047)

<a id="sym-199732"></a>

## ULidarPointCloud::SetOptimizedForDynamicData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 447 · prototype

```
void ULidarPointCloud::SetOptimizedForDynamicData(bool bNewOptimizedForDynamicData)
```

[Разбор связанной реализации](symbols-0200.md#sym-199048)

<a id="sym-199733"></a>

## ULidarPointCloud::Initialize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 454 · function

```
void ULidarPointCloud::Initialize(const FBox & NewBounds)
```

AST · строки 454–458

```
456 Записывает в LocationOffset значение OriginalCoordinates = NewBounds.GetCenter()
457 Вызывает Octree.Initialize((FVector3f)NewBounds.GetExtent())
```

<a id="sym-199734"></a>

## ULidarPointCloud::SetOptimalCollisionError

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 461 · prototype

```
void ULidarPointCloud::SetOptimalCollisionError()
```

[Разбор связанной реализации](symbols-0200.md#sym-199049)

<a id="sym-199735"></a>

## ULidarPointCloud::BuildCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 465 · function

```
void ULidarPointCloud::BuildCollision()
```

Передаёт управление BuildCollision с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 465–465

```
465 Вызывает BuildCollision(nullptr)
```

<a id="sym-199736"></a>

## ULidarPointCloud::BuildCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 466 · prototype

```
void ULidarPointCloud::BuildCollision(TFunction<void (bool)> CompletionCallback)
```

[Разбор связанной реализации](symbols-0200.md#sym-199052)

<a id="sym-199737"></a>

## ULidarPointCloud::BuildCollisionWithCallback

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 469 · prototype

```
void ULidarPointCloud::BuildCollisionWithCallback(UObject * WorldContextObject,FLatentActionInfo LatentInfo,bool & bSuccess)
```

[Разбор связанной реализации](symbols-0200.md#sym-199050)

<a id="sym-199738"></a>

## ULidarPointCloud::RemoveCollision

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 473 · prototype

```
void ULidarPointCloud::RemoveCollision()
```

[Разбор связанной реализации](symbols-0200.md#sym-199055)

Комментарий исходника

```
Removes collision mesh from the cloud.
```

<a id="sym-199739"></a>

## ULidarPointCloud::BuildStaticMeshBuffers

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 476 · prototype

```
void ULidarPointCloud::BuildStaticMeshBuffers(float CellSize,LidarPointCloudMeshing::FMeshBuffers * OutMeshBuffers,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0200.md#sym-199056)

Комментарий исходника

```
Constructs and returns the MeshBuffers struct from the data
```

<a id="sym-199740"></a>

## ULidarPointCloud::IsFullyLoaded

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 480 · function

```
bool ULidarPointCloud::IsFullyLoaded() const
```

Возвращает результат Octree.IsFullyLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–480

```
480 Возвращает Octree.IsFullyLoaded()
```

<a id="sym-199741"></a>

## ULidarPointCloud::LoadAllNodes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 484 · function

```
void ULidarPointCloud::LoadAllNodes()
```

Передаёт управление Octree.LoadAllNodes с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 484–484

```
484 Вызывает Octree.LoadAllNodes(true)
```

<a id="sym-199742"></a>

## ULidarPointCloud::SetLocationOffset

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 488 · prototype

```
void ULidarPointCloud::SetLocationOffset(FVector Offset)
```

[Разбор связанной реализации](symbols-0200.md#sym-199057)

Комментарий исходника

```
Applies given offset to this point cloud.
```

<a id="sym-199743"></a>

## ULidarPointCloud::CenterPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 492 · function

```
void ULidarPointCloud::CenterPoints()
```

Передаёт управление SetLocationOffset с аргументами FVector::ZeroVector. Сам вызов записан как отдельная инструкция.

AST · строки 492–492

```
492 Вызывает SetLocationOffset(FVector::ZeroVector)
```

<a id="sym-199744"></a>

## ULidarPointCloud::RestoreOriginalCoordinates

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 496 · function

```
void ULidarPointCloud::RestoreOriginalCoordinates()
```

Передаёт управление SetLocationOffset с аргументами OriginalCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 496–496

```
496 Вызывает SetLocationOffset(OriginalCoordinates)
```

<a id="sym-199745"></a>

## ULidarPointCloud::IsCentered

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 500 · function

```
bool ULidarPointCloud::IsCentered() const
```

Возвращает результат LocationOffset.IsNearlyZero с аргументами 0.1f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–500

```
500 Возвращает LocationOffset.IsNearlyZero(0.1f)
```

<a id="sym-199746"></a>

## ULidarPointCloud::Reimport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 504 · prototype

```
void ULidarPointCloud::Reimport(UObject * WorldContextObject,bool bUseAsync,FLatentActionInfo LatentInfo,ELidarPointCloudAsyncMode & AsyncMode,float & Progress)
```

[Разбор связанной реализации](symbols-0200.md#sym-199066)

Комментарий исходника

```
Re-imports the cloud from it's original source file, overwriting any current point information.
```

<a id="sym-199747"></a>

## ULidarPointCloud::Reimport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 505 · prototype

```
void ULidarPointCloud::Reimport(const FLidarPointCloudAsyncParameters & AsyncParameters)
```

[Разбор связанной реализации](symbols-0200.md#sym-199058)

<a id="sym-199748"></a>

## ULidarPointCloud::Export

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 513 · prototype

```
bool ULidarPointCloud::Export(const FString & Filename)
```

[Разбор связанной реализации](symbols-0200.md#sym-199069)

Комментарий исходника

```
Exports this Point Cloud to the given filename.
Consult supported export formats.
Returns true if successful
```

<a id="sym-199749"></a>

## ULidarPointCloud::InsertPoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 520 · prototype

```
void ULidarPointCloud::InsertPoint(const FLidarPointCloudPoint & Point,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation)
```

[Разбор связанной реализации](symbols-0200.md#sym-199070)

Комментарий исходника

```
Inserts the given point into the Octree structure.
If bRefreshPointsBounds is set to false, make sure you call RefreshBounds() manually or cloud centering may not work correctly.
```

<a id="sym-199750"></a>

## ULidarPointCloud::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 527 · function

```
void ULidarPointCloud::InsertPoints(const TArray<FLidarPointCloudPoint> & Points,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation)
```

AST · строки 527–527

```
527 Вызывает InsertPoints(Points.GetData(), Points.Num(), DuplicateHandling, bRefreshPointsBounds, Translation)
```

<a id="sym-199751"></a>

## ULidarPointCloud::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 536 · prototype

```
bool ULidarPointCloud::InsertPoints(FLidarPointCloudPoint * InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled=nullptr,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199071)

Комментарий исходника

```
Inserts group of points into the Octree structure, multi-threaded.
If bRefreshPointsBounds is set to false, make sure you call RefreshBounds() manually or cloud centering may not work correctly.
Can be optionally passed a cancellation pointer - if it ever becomes non-null with value of true, process will be canceled.
May also provide progress callback, called approximately every 1% of progress.
Returns false if canceled.
```

<a id="sym-199752"></a>

## ULidarPointCloud::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 537 · prototype

```
bool ULidarPointCloud::InsertPoints(const FLidarPointCloudPoint * InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled=nullptr,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199072)

<a id="sym-199753"></a>

## ULidarPointCloud::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 538 · prototype

```
bool ULidarPointCloud::InsertPoints(FLidarPointCloudPoint ** InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled=nullptr,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199073)

<a id="sym-199754"></a>

## ULidarPointCloud::InsertPoints_NoLock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 539 · prototype

```
bool ULidarPointCloud::InsertPoints_NoLock(FLidarPointCloudPoint * InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled=nullptr,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199074)

<a id="sym-199755"></a>

## ULidarPointCloud::InsertPoints_NoLock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 540 · prototype

```
bool ULidarPointCloud::InsertPoints_NoLock(const FLidarPointCloudPoint * InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled=nullptr,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199075)

<a id="sym-199756"></a>

## ULidarPointCloud::InsertPoints_NoLock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 541 · prototype

```
bool ULidarPointCloud::InsertPoints_NoLock(FLidarPointCloudPoint ** InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled=nullptr,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199076)

<a id="sym-199757"></a>

## ULidarPointCloud::RemovePoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 545 · function

```
void ULidarPointCloud::RemovePoint(FLidarPointCloudPoint Point)
```

AST · строки 545–549

```
547 Объявляет — FScopeLock Lock(&Octree.DataLock);
548 Вызывает Octree.RemovePoint(Point)
```

<a id="sym-199758"></a>

## ULidarPointCloud::RemovePoint_NoLock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 550 · function

```
void ULidarPointCloud::RemovePoint_NoLock(FLidarPointCloudPoint Point)
```

Передаёт управление Octree.RemovePoint с аргументами Point. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает Octree.RemovePoint(Point)
```

<a id="sym-199759"></a>

## ULidarPointCloud::RemovePoint

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 554 · function

```
void ULidarPointCloud::RemovePoint(const FLidarPointCloudPoint * Point)
```

AST · строки 554–558

```
556 Объявляет — FScopeLock Lock(&Octree.DataLock);
557 Вызывает RemovePoint_NoLock(Point)
```

<a id="sym-199760"></a>

## ULidarPointCloud::RemovePoint_NoLock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 559 · function

```
void ULidarPointCloud::RemovePoint_NoLock(const FLidarPointCloudPoint * Point)
```

Передаёт управление Octree.RemovePoint с аргументами Point. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает Octree.RemovePoint(Point)
```

<a id="sym-199761"></a>

## ULidarPointCloud::RemovePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 565 · function

```
void ULidarPointCloud::RemovePoints(TArray<FLidarPointCloudPoint * > & Points)
```

AST · строки 565–569

```
567 Объявляет — FScopeLock Lock(&Octree.DataLock);
568 Вызывает RemovePoints_NoLock(Points)
```

<a id="sym-199762"></a>

## ULidarPointCloud::RemovePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 570 · function

```
void ULidarPointCloud::RemovePoints(TArray64<FLidarPointCloudPoint * > & Points)
```

AST · строки 570–574

```
572 Объявляет — FScopeLock Lock(&Octree.DataLock);
573 Вызывает RemovePoints_NoLock(Points)
```

<a id="sym-199763"></a>

## ULidarPointCloud::RemovePoints_NoLock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 575 · function

```
void ULidarPointCloud::RemovePoints_NoLock(TArray<FLidarPointCloudPoint * > & Points)
```

Передаёт управление Octree.RemovePoints с аргументами Points. Сам вызов записан как отдельная инструкция.

AST · строки 575–575

```
575 Вызывает Octree.RemovePoints(Points)
```

<a id="sym-199764"></a>

## ULidarPointCloud::RemovePoints_NoLock

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 576 · function

```
void ULidarPointCloud::RemovePoints_NoLock(TArray64<FLidarPointCloudPoint * > & Points)
```

Передаёт управление Octree.RemovePoints с аргументами Points. Сам вызов записан как отдельная инструкция.

AST · строки 576–576

```
576 Вызывает Octree.RemovePoints(Points)
```

<a id="sym-199765"></a>

## ULidarPointCloud::RemovePointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 580 · function

```
void ULidarPointCloud::RemovePointsInSphere(FVector Center,float Radius,bool bVisibleOnly)
```

AST · строки 580–580

```
580 Вызывает RemovePointsInSphere(FSphere(Center, Radius), bVisibleOnly)
```

<a id="sym-199766"></a>

## ULidarPointCloud::RemovePointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 581 · function

```
void ULidarPointCloud::RemovePointsInSphere(FSphere Sphere,const bool & bVisibleOnly)
```

AST · строки 581–585

```
583 Обновляет Sphere.Center операцией -= с LocationOffset
584 Вызывает Octree.RemovePointsInSphere(Sphere, bVisibleOnly)
```

<a id="sym-199767"></a>

## ULidarPointCloud::RemovePointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 589 · function

```
void ULidarPointCloud::RemovePointsInBox(FVector Center,FVector Extent,bool bVisibleOnly)
```

AST · строки 589–589

```
589 Вызывает RemovePointsInBox(FBox(Center - Extent, Center + Extent), bVisibleOnly)
```

<a id="sym-199768"></a>

## ULidarPointCloud::RemovePointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 590 · function

```
void ULidarPointCloud::RemovePointsInBox(const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 590–590

```
590 Вызывает Octree.RemovePointsInBox(Box.ShiftBy(-LocationOffset), bVisibleOnly)
```

<a id="sym-199769"></a>

## ULidarPointCloud::RemoveFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 594 · function

```
void ULidarPointCloud::RemoveFirstPointByRay(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 594–594

```
594 Вызывает RemoveFirstPointByRay(FLidarPointCloudRay(Origin, Direction), Radius, bVisibleOnly)
```

<a id="sym-199770"></a>

## ULidarPointCloud::RemoveFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 595 · function

```
void ULidarPointCloud::RemoveFirstPointByRay(const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly)
```

AST · строки 595–595

```
595 Вызывает Octree.RemoveFirstPointByRay(Ray.ShiftBy(-LocationOffset), Radius, bVisibleOnly)
```

<a id="sym-199771"></a>

## ULidarPointCloud::RemovePointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 599 · function

```
void ULidarPointCloud::RemovePointsByRay(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 599–599

```
599 Вызывает RemovePointsByRay(FLidarPointCloudRay(Origin, Direction), Radius, bVisibleOnly)
```

<a id="sym-199772"></a>

## ULidarPointCloud::RemovePointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 600 · function

```
void ULidarPointCloud::RemovePointsByRay(const FLidarPointCloudRay & Ray,const float & Radius,const bool & bVisibleOnly)
```

AST · строки 600–600

```
600 Вызывает Octree.RemovePointsByRay(Ray.ShiftBy(-LocationOffset), Radius, bVisibleOnly)
```

<a id="sym-199773"></a>

## ULidarPointCloud::RemoveHiddenPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 604 · function

```
void ULidarPointCloud::RemoveHiddenPoints()
```

Передаёт управление Octree.RemoveHiddenPoints без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 604–604

```
604 Вызывает Octree.RemoveHiddenPoints()
```

<a id="sym-199774"></a>

## ULidarPointCloud::SetData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 608 · function

```
bool ULidarPointCloud::SetData(const TArray<FLidarPointCloudPoint> & Points)
```

AST · строки 608–608

```
608 Возвращает SetData(Points.GetData(), Points.Num())
```

<a id="sym-199775"></a>

## ULidarPointCloud::SetData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 609 · function

```
bool ULidarPointCloud::SetData(TArray<FLidarPointCloudPoint * > & Points)
```

AST · строки 609–609

```
609 Возвращает SetData(Points.GetData(), Points.Num())
```

<a id="sym-199776"></a>

## ULidarPointCloud::SetData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 610 · function

```
bool ULidarPointCloud::SetData(const TArray64<FLidarPointCloudPoint> & Points)
```

AST · строки 610–610

```
610 Возвращает SetData(Points.GetData(), Points.Num())
```

<a id="sym-199777"></a>

## ULidarPointCloud::SetData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 611 · function

```
bool ULidarPointCloud::SetData(TArray64<FLidarPointCloudPoint * > & Points)
```

AST · строки 611–611

```
611 Возвращает SetData(Points.GetData(), Points.Num())
```

<a id="sym-199778"></a>

## ULidarPointCloud::SetData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 612 · prototype

```
bool ULidarPointCloud::SetData(const FLidarPointCloudPoint * Points,const int64 & Count,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199081)

<a id="sym-199779"></a>

## ULidarPointCloud::SetData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 613 · prototype

```
bool ULidarPointCloud::SetData(FLidarPointCloudPoint ** Points,const int64 & Count,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199082)

<a id="sym-199780"></a>

## ULidarPointCloud::Merge

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 617 · function

```
void ULidarPointCloud::Merge(TArray<ULidarPointCloud * > PointCloudsToMerge)
```

Передаёт управление Merge с аргументами PointCloudsToMerge, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 617–617

```
617 Вызывает Merge(PointCloudsToMerge, nullptr)
```

<a id="sym-199781"></a>

## ULidarPointCloud::Merge

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 618 · prototype

```
void ULidarPointCloud::Merge(TArray<ULidarPointCloud * > PointCloudsToMerge,TFunction<void (void)> ProgressCallback)
```

[Разбор связанной реализации](symbols-0200.md#sym-199083)

<a id="sym-199782"></a>

## ULidarPointCloud::MergeSingle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 622 · function

```
void ULidarPointCloud::MergeSingle(ULidarPointCloud * PointCloudToMerge)
```

AST · строки 622–622

```
622 Вызывает Merge(TArray<ULidarPointCloud*>({ PointCloudToMerge }))
```

<a id="sym-199783"></a>

## ULidarPointCloud::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 626 · prototype

```
void ULidarPointCloud::CalculateNormals(FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-0200.md#sym-199086)

Комментарий исходника

```
Calculates Normals for this point cloud
```

<a id="sym-199784"></a>

## ULidarPointCloud::CalculateNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 632 · prototype

```
void ULidarPointCloud::CalculateNormals(TArray64<FLidarPointCloudPoint * > * Points,TFunction<void (void)> CompletionCallback)
```

[Разбор связанной реализации](symbols-0200.md#sym-199088)

Комментарий исходника

```
Calculates Normals for the provided points
If a nullptr is passed as Points, the calculation will be executed on the whole cloud.
```

<a id="sym-199785"></a>

## ULidarPointCloud::GetPhysicsTriMeshData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 635 · prototype

```
bool ULidarPointCloud::GetPhysicsTriMeshData(FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-0200.md#sym-199093)

Комментарий исходника

```
~ Begin Interface_CollisionDataProvider Interface
```

<a id="sym-199786"></a>

## ULidarPointCloud::GetTriMeshSizeEstimates

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 636 · prototype

```
bool ULidarPointCloud::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199092)

<a id="sym-199787"></a>

## ULidarPointCloud::ContainsPhysicsTriMeshData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 637 · function

```
bool ULidarPointCloud::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

Возвращает результат HasCollisionData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–637

```
637 Возвращает HasCollisionData()
```

<a id="sym-199788"></a>

## ULidarPointCloud::WantsNegXTriMesh

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 638 · function

```
bool ULidarPointCloud::WantsNegXTriMesh()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 638–638

```
638 Возвращает false
```

<a id="sym-199789"></a>

## ULidarPointCloud::GetBodySetup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 641 · prototype

```
UBodySetup * ULidarPointCloud::GetBodySetup()
```

[Разбор связанной реализации](symbols-0200.md#sym-199094)

<a id="sym-199790"></a>

## ULidarPointCloud::GetPointsInFrustum

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 645 · prototype

```
void ULidarPointCloud::GetPointsInFrustum(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & Frustum,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199022)

Комментарий исходника

```
~ Begin Deprecated
```

<a id="sym-199791"></a>

## ULidarPointCloud::GetPointsInFrustum

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 647 · prototype

```
void ULidarPointCloud::GetPointsInFrustum(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FConvexVolume & Frustum,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199021)

<a id="sym-199792"></a>

## ULidarPointCloud::AlignClouds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 652 · prototype

```
void ULidarPointCloud::AlignClouds(TArray<ULidarPointCloud * > PointCloudsToAlign)
```

[Разбор связанной реализации](symbols-0200.md#sym-199095)

Комментарий исходника

```
Aligns provided clouds based on the relative offset between their Original Coordinates. Retains overall centering of the group.
```

<a id="sym-199793"></a>

## ULidarPointCloud::CreateFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 658 · function

```
ULidarPointCloud * ULidarPointCloud::CreateFromFile(const FString & Filename,TSharedPtr<struct FLidarPointCloudImportSettings> ImportSettings=nullptr,UObject * InParent=(UObject *)GetTransientPackage (),FName InName=NAME_None,EObjectFlags Flags=RF_NoFlags)
```

AST · строки 658–661

```
660 Возвращает CreateFromFile(Filename, FLidarPointCloudAsyncParameters(GetDefault<ULidarPointCloudSettings>()->bUseAsyncImport), ImportSettings, InParent, InName, Flags)
```

<a id="sym-199794"></a>

## ULidarPointCloud::CreateFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 662 · prototype

```
ULidarPointCloud * ULidarPointCloud::CreateFromFile(const FString & Filename,const FLidarPointCloudAsyncParameters & AsyncParameters,TSharedPtr<struct FLidarPointCloudImportSettings> ImportSettings=nullptr,UObject * InParent=(UObject *)GetTransientPackage (),FName InName=NAME_None,EObjectFlags Flags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-0200.md#sym-199096)

<a id="sym-199795"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 669 · prototype

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(T Points,const int64 & Count,const FLidarPointCloudAsyncParameters & AsyncParameters)
```

[Разбор связанной реализации](symbols-0200.md#sym-199097)

Комментарий исходника

```
Returns new Point Cloud object created from the data provided.
Warning: If using Async, make sure the data does not get invalidated during processing!
```

<a id="sym-199796"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 670 · prototype

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(const TArray<FLidarPointCloudPoint> & Points,const bool & bUseAsync)
```

[Разбор связанной реализации](symbols-0200.md#sym-199099)

<a id="sym-199797"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 671 · prototype

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(const TArray64<FLidarPointCloudPoint> & Points,const bool & bUseAsync)
```

[Разбор связанной реализации](symbols-0200.md#sym-199100)

<a id="sym-199798"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 672 · prototype

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(const TArray<FLidarPointCloudPoint> & Points,const FLidarPointCloudAsyncParameters & AsyncParameters)
```

[Разбор связанной реализации](symbols-0200.md#sym-199101)

<a id="sym-199799"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 673 · prototype

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(const TArray64<FLidarPointCloudPoint> & Points,const FLidarPointCloudAsyncParameters & AsyncParameters)
```

[Разбор связанной реализации](symbols-0200.md#sym-199102)

<a id="sym-199800"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 674 · prototype

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(TArray<FLidarPointCloudPoint * > & Points,const bool & bUseAsync)
```

[Разбор связанной реализации](symbols-0200.md#sym-199103)

<a id="sym-199801"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 675 · prototype

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(TArray64<FLidarPointCloudPoint * > & Points,const bool & bUseAsync)
```

[Разбор связанной реализации](symbols-0200.md#sym-199104)

<a id="sym-199802"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 676 · prototype

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(TArray<FLidarPointCloudPoint * > & Points,const FLidarPointCloudAsyncParameters & AsyncParameters)
```

[Разбор связанной реализации](symbols-0200.md#sym-199105)

<a id="sym-199803"></a>

## ULidarPointCloud::CreateFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 677 · prototype

```
ULidarPointCloud * ULidarPointCloud::CreateFromData(TArray64<FLidarPointCloudPoint * > & Points,const FLidarPointCloudAsyncParameters & AsyncParameters)
```

[Разбор связанной реализации](symbols-0200.md#sym-199106)

<a id="sym-199804"></a>

## ULidarPointCloud::CalculateBoundsFromPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 680 · prototype

```
FBox ULidarPointCloud::CalculateBoundsFromPoints(const FLidarPointCloudPoint * Points,const int64 & Count)
```

[Разбор связанной реализации](symbols-0200.md#sym-199107)

Комментарий исходника

```
Returns bounds fitting the given list of points
```

<a id="sym-199805"></a>

## ULidarPointCloud::CalculateBoundsFromPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 681 · prototype

```
FBox ULidarPointCloud::CalculateBoundsFromPoints(FLidarPointCloudPoint ** Points,const int64 & Count)
```

[Разбор связанной реализации](symbols-0200.md#sym-199108)

<a id="sym-199806"></a>

## ULidarPointCloud::FinishPhysicsAsyncCook

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 685 · function

```
void ULidarPointCloud::FinishPhysicsAsyncCook(TSharedRef<FLidarPointCloudNotification,ESPMode::ThreadSafe> Notification)
```

Передаёт управление FinishPhysicsAsyncCook с аргументами true, Notification. Сам вызов записан как отдельная инструкция.

AST · строки 685–685

```
685 Вызывает FinishPhysicsAsyncCook(true, Notification)
```

<a id="sym-199807"></a>

## ULidarPointCloud::FinishPhysicsAsyncCook

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 686 · prototype

```
void ULidarPointCloud::FinishPhysicsAsyncCook(bool bSuccess,TSharedRef<FLidarPointCloudNotification,ESPMode::ThreadSafe> Notification)
```

[Разбор связанной реализации](symbols-0200.md#sym-199109)

<a id="sym-199808"></a>

## ULidarPointCloud::InitializeCollisionRendering

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 688 · prototype

```
void ULidarPointCloud::InitializeCollisionRendering()
```

[Разбор связанной реализации](symbols-0200.md#sym-199529)

<a id="sym-199809"></a>

## ULidarPointCloud::ReleaseCollisionRendering

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 689 · prototype

```
void ULidarPointCloud::ReleaseCollisionRendering(bool bDestroyAfterRelease)
```

[Разбор связанной реализации](symbols-0200.md#sym-199531)

<a id="sym-199810"></a>

## ULidarPointCloud::GetPoints_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 692 · prototype

```
void ULidarPointCloud::GetPoints_Internal(TArray<FLidarPointCloudPoint *,T> & Points,int64 StartIndex=0,int64 Count=-1)
```

[Разбор связанной реализации](symbols-0200.md#sym-199110)

<a id="sym-199811"></a>

## ULidarPointCloud::GetPointsInSphere_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 694 · prototype

```
void ULidarPointCloud::GetPointsInSphere_Internal(TArray<FLidarPointCloudPoint *,T> & SelectedPoints,FSphere Sphere,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199111)

<a id="sym-199812"></a>

## ULidarPointCloud::GetPointsInBox_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 696 · prototype

```
void ULidarPointCloud::GetPointsInBox_Internal(TArray<FLidarPointCloudPoint *,T> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199112)

<a id="sym-199813"></a>

## ULidarPointCloud::GetPointsInConvexVolume_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 698 · prototype

```
void ULidarPointCloud::GetPointsInConvexVolume_Internal(TArray<FLidarPointCloudPoint *,T> & SelectedPoints,const FConvexVolume & ConvexVolume,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199113)

<a id="sym-199814"></a>

## ULidarPointCloud::GetPointsAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 700 · prototype

```
void ULidarPointCloud::GetPointsAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & Points,bool bReturnWorldSpace,int64 StartIndex=0,int64 Count=-1) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199114)

<a id="sym-199815"></a>

## ULidarPointCloud::GetPointsInSphereAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 702 · prototype

```
void ULidarPointCloud::GetPointsInSphereAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & SelectedPoints,FSphere Sphere,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199115)

<a id="sym-199816"></a>

## ULidarPointCloud::GetPointsInBoxAsCopies_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 704 · prototype

```
void ULidarPointCloud::GetPointsInBoxAsCopies_Internal(TArray<FLidarPointCloudPoint,T> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,bool bReturnWorldSpace) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199116)

<a id="sym-199817"></a>

## ULidarPointCloud::InsertPoints_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 707 · prototype

```
bool ULidarPointCloud::InsertPoints_Internal(T InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled=nullptr,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199117)

<a id="sym-199818"></a>

## ULidarPointCloud::InsertPoints_NoLock_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 709 · prototype

```
bool ULidarPointCloud::InsertPoints_NoLock_Internal(T InPoints,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,bool bRefreshPointsBounds,const FVector & Translation,FThreadSafeBool * bCanceled=nullptr,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199077)

<a id="sym-199819"></a>

## ULidarPointCloud::SetData_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 712 · prototype

```
bool ULidarPointCloud::SetData_Internal(T Points,const int64 & Count,TFunction<void (float)> ProgressCallback=TFunction<void (float)> ())
```

[Разбор связанной реализации](symbols-0200.md#sym-199079)

<a id="sym-199820"></a>

## FLidarPointCloudTraceHit::FLidarPointCloudTraceHit

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 730 · function

```
FLidarPointCloudTraceHit::FLidarPointCloudTraceHit()
```

AST · строки 730–730

```
730 Пустое тело функции.
```

<a id="sym-199821"></a>

## FLidarPointCloudTraceHit::FLidarPointCloudTraceHit

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 732 · function

```
FLidarPointCloudTraceHit::FLidarPointCloudTraceHit(ALidarPointCloudActor * Actor,ULidarPointCloudComponent * Component)
```

AST · строки 732–736

```
733 Инициализирует — : Actor(Actor) , Component(Component)
735 Пустое тело функции.
```

<a id="sym-199822"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudEmpty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 750 · function

```
ULidarPointCloud * ULidarPointCloudBlueprintLibrary::CreatePointCloudEmpty()
```

AST · строки 750–750

```
750 Возвращает NewObject<ULidarPointCloud>()
```

<a id="sym-199823"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 757 · prototype

```
void ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile(UObject * WorldContextObject,const FString & Filename,bool bUseAsync,FLatentActionInfo LatentInfo,ELidarPointCloudAsyncMode & AsyncMode,float & Progress,ULidarPointCloud * & PointCloud)
```

[Разбор связанной реализации](symbols-0200.md#sym-199118)

Комментарий исходника

```
Returns new Point Cloud object imported using default settings.
If using Async, the process runs in the background without blocking the game thread.
```

<a id="sym-199824"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 758 · prototype

```
void ULidarPointCloudBlueprintLibrary::CreatePointCloudFromFile(UObject * WorldContextObject,const FString & Filename,bool bUseAsync,FLatentActionInfo LatentInfo,TSharedPtr<struct FLidarPointCloudImportSettings> ImportSettings,ELidarPointCloudAsyncMode & AsyncMode,float & Progress,ULidarPointCloud * & PointCloud)
```

[Разбор связанной реализации](symbols-0200.md#sym-199119)

<a id="sym-199825"></a>

## ULidarPointCloudBlueprintLibrary::CreatePointCloudFromData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 765 · prototype

```
void ULidarPointCloudBlueprintLibrary::CreatePointCloudFromData(UObject * WorldContextObject,const TArray<FLidarPointCloudPoint> & Points,bool bUseAsync,FLatentActionInfo LatentInfo,ELidarPointCloudAsyncMode & AsyncMode,float & Progress,ULidarPointCloud * & PointCloud)
```

[Разбор связанной реализации](symbols-0200.md#sym-199122)

Комментарий исходника

```
Returns new Point Cloud object created from the data provided.
Warning: If using Async, make sure the data does not get invalidated during processing!
```

<a id="sym-199826"></a>

## ULidarPointCloudBlueprintLibrary::ExportPointCloudToFile

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 773 · function

```
bool ULidarPointCloudBlueprintLibrary::ExportPointCloudToFile(ULidarPointCloud * PointCloud,const FString & Filename)
```

AST · строки 773–773

```
773 Возвращает PointCloud && PointCloud->Export(Filename)
```

<a id="sym-199827"></a>

## ULidarPointCloudBlueprintLibrary::AlignClouds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 777 · function

```
void ULidarPointCloudBlueprintLibrary::AlignClouds(TArray<ULidarPointCloud * > PointCloudsToAlign)
```

Передаёт управление ULidarPointCloud::AlignClouds с аргументами PointCloudsToAlign. Сам вызов записан как отдельная инструкция.

AST · строки 777–777

```
777 Вызывает ULidarPointCloud::AlignClouds(PointCloudsToAlign)
```

<a id="sym-199828"></a>

## ULidarPointCloudBlueprintLibrary::ArePointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 781 · prototype

```
bool ULidarPointCloudBlueprintLibrary::ArePointsInSphere(UObject * WorldContextObject,FVector Center,float Radius,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199125)

Комментарий исходника

```
Returns true if there are any points within the given sphere.
```

<a id="sym-199829"></a>

## ULidarPointCloudBlueprintLibrary::ArePointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 785 · prototype

```
bool ULidarPointCloudBlueprintLibrary::ArePointsInBox(UObject * WorldContextObject,FVector Center,FVector Extent,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199126)

Комментарий исходника

```
Returns true if there are any points within the given box.
```

<a id="sym-199830"></a>

## ULidarPointCloudBlueprintLibrary::ArePointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 789 · prototype

```
bool ULidarPointCloudBlueprintLibrary::ArePointsByRay(UObject * WorldContextObject,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199127)

Комментарий исходника

```
Returns true if there are any points hit by the given ray.
```

<a id="sym-199831"></a>

## ULidarPointCloudBlueprintLibrary::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 793 · prototype

```
void ULidarPointCloudBlueprintLibrary::GetPointsInSphereAsCopies(UObject * WorldContextObject,TArray<FLidarPointCloudPoint> & SelectedPoints,FVector Center,float Radius,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199128)

Комментарий исходника

```
Returns an array with copies of points within the given sphere
```

<a id="sym-199832"></a>

## ULidarPointCloudBlueprintLibrary::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 797 · prototype

```
void ULidarPointCloudBlueprintLibrary::GetPointsInBoxAsCopies(UObject * WorldContextObject,TArray<FLidarPointCloudPoint> & SelectedPoints,FVector Center,FVector Extent,const bool & bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199129)

Комментарий исходника

```
Returns an array with copies of points within the given box
```

<a id="sym-199833"></a>

## ULidarPointCloudBlueprintLibrary::LineTraceSingle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 801 · prototype

```
bool ULidarPointCloudBlueprintLibrary::LineTraceSingle(UObject * WorldContextObject,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly,FLidarPointCloudTraceHit & Hit)
```

[Разбор связанной реализации](symbols-0200.md#sym-199130)

Комментарий исходника

```
Does a collision trace along the given line and returns the first blocking hit encountered.
```

<a id="sym-199834"></a>

## ULidarPointCloudBlueprintLibrary::LineTraceMulti

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 805 · prototype

```
bool ULidarPointCloudBlueprintLibrary::LineTraceMulti(UObject * WorldContextObject,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly,TArray<FLidarPointCloudTraceHit> & Hits)
```

[Разбор связанной реализации](symbols-0200.md#sym-199131)

Комментарий исходника

```
Does a collision trace along the given line and returns all hits encountered up to and including the first blocking hit.
```

<a id="sym-199835"></a>

## ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 809 · prototype

```
void ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsInSphere(UObject * WorldContextObject,bool bNewVisibility,FVector Center,float Radius)
```

[Разбор связанной реализации](symbols-0200.md#sym-199132)

Комментарий исходника

```
Sets visibility of points within the given sphere.
```

<a id="sym-199836"></a>

## ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 813 · prototype

```
void ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsInBox(UObject * WorldContextObject,bool bNewVisibility,FVector Center,FVector Extent)
```

[Разбор связанной реализации](symbols-0200.md#sym-199133)

Комментарий исходника

```
Sets visibility of points within the given box.
```

<a id="sym-199837"></a>

## ULidarPointCloudBlueprintLibrary::SetVisibilityOfFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 817 · prototype

```
void ULidarPointCloudBlueprintLibrary::SetVisibilityOfFirstPointByRay(UObject * WorldContextObject,bool bNewVisibility,FVector Origin,FVector Direction,float Radius)
```

[Разбор связанной реализации](symbols-0200.md#sym-199134)

Комментарий исходника

```
Sets visibility of the first point hit by the given ray.
```

<a id="sym-199838"></a>

## ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 821 · prototype

```
void ULidarPointCloudBlueprintLibrary::SetVisibilityOfPointsByRay(UObject * WorldContextObject,bool bNewVisibility,FVector Origin,FVector Direction,float Radius)
```

[Разбор связанной реализации](symbols-0200.md#sym-199135)

Комментарий исходника

```
Sets visibility of points hit by the given ray.
```

<a id="sym-199839"></a>

## ULidarPointCloudBlueprintLibrary::ApplyColorToPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 825 · prototype

```
void ULidarPointCloudBlueprintLibrary::ApplyColorToPointsInSphere(UObject * WorldContextObject,FColor NewColor,FVector Center,float Radius,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199136)

Комментарий исходника

```
Applies the given color to all points within the sphere
```

<a id="sym-199840"></a>

## ULidarPointCloudBlueprintLibrary::ApplyColorToPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 829 · prototype

```
void ULidarPointCloudBlueprintLibrary::ApplyColorToPointsInBox(UObject * WorldContextObject,FColor NewColor,FVector Center,FVector Extent,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199137)

Комментарий исходника

```
Applies the given color to all points within the box
```

<a id="sym-199841"></a>

## ULidarPointCloudBlueprintLibrary::ApplyColorToFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 833 · prototype

```
void ULidarPointCloudBlueprintLibrary::ApplyColorToFirstPointByRay(UObject * WorldContextObject,FColor NewColor,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199138)

Комментарий исходника

```
Applies the given color to the first point hit by the given ray
```

<a id="sym-199842"></a>

## ULidarPointCloudBlueprintLibrary::ApplyColorToPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 837 · prototype

```
void ULidarPointCloudBlueprintLibrary::ApplyColorToPointsByRay(UObject * WorldContextObject,FColor NewColor,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199139)

Комментарий исходника

```
Applies the given color to all points hit by the given ray
```

<a id="sym-199843"></a>

## ULidarPointCloudBlueprintLibrary::RemovePointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 841 · prototype

```
void ULidarPointCloudBlueprintLibrary::RemovePointsInSphere(UObject * WorldContextObject,FVector Center,float Radius,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199140)

Комментарий исходника

```
Removes all points within the given sphere
```

<a id="sym-199844"></a>

## ULidarPointCloudBlueprintLibrary::RemovePointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 845 · prototype

```
void ULidarPointCloudBlueprintLibrary::RemovePointsInBox(UObject * WorldContextObject,FVector Center,FVector Extent,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199141)

Комментарий исходника

```
Removes all points within the given box
```

<a id="sym-199845"></a>

## ULidarPointCloudBlueprintLibrary::RemoveFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 849 · prototype

```
void ULidarPointCloudBlueprintLibrary::RemoveFirstPointByRay(UObject * WorldContextObject,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199142)

Комментарий исходника

```
Removes the first point hit by the given ray
```

<a id="sym-199846"></a>

## ULidarPointCloudBlueprintLibrary::RemovePointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 853 · prototype

```
void ULidarPointCloudBlueprintLibrary::RemovePointsByRay(UObject * WorldContextObject,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199143)

Комментарий исходника

```
Removes all points hit by the given ray
```

<a id="sym-199847"></a>

## ULidarPointCloudBlueprintLibrary::NormalFromVector

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 857 · function

```
void ULidarPointCloudBlueprintLibrary::NormalFromVector(FLidarPointCloudNormal & Normal,FVector Vector)
```

AST · строки 857–857

```
857 Вызывает Normal.SetFromVector((FVector3f)Vector)
```

<a id="sym-199848"></a>

## ULidarPointCloudBlueprintLibrary::Conv_LidarPointCloudNormalToVector

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 861 · function

```
FVector ULidarPointCloudBlueprintLibrary::Conv_LidarPointCloudNormalToVector(const FLidarPointCloudNormal & Normal)
```

AST · строки 861–861

```
861 Возвращает (FVector)Normal.ToVector()
```

<a id="sym-199849"></a>

## ULidarPointCloudBlueprintLibrary::Conv_VectorToLidarPointCloudNormal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 865 · function

```
FLidarPointCloudNormal ULidarPointCloudBlueprintLibrary::Conv_VectorToLidarPointCloudNormal(const FVector & Vector)
```

AST · строки 865–865

```
865 Возвращает FLidarPointCloudNormal((FVector3f)Vector)
```

<a id="sym-199850"></a>

## ALidarClippingVolume::ALidarClippingVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloud.h, строка 888 · prototype

```
ALidarClippingVolume::ALidarClippingVolume()
```

[Разбор связанной реализации](symbols-0200.md#sym-199144)

<a id="sym-199851"></a>

## ALidarPointCloudActor::GetReferencedContentObjects

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudActor.h, строка 22 · prototype

```
bool ALidarPointCloudActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199146)

<a id="sym-199852"></a>

## ALidarPointCloudActor::GetPointCloudComponent

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudActor.h, строка 27 · function

```
ULidarPointCloudComponent * ALidarPointCloudActor::GetPointCloudComponent() const
```

AST · строки 27–27

```
27 Возвращает PointCloudComponent
```

<a id="sym-199853"></a>

## ALidarPointCloudActor::GetPointCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudActor.h, строка 30 · prototype

```
ULidarPointCloud * ALidarPointCloudActor::GetPointCloud() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199147)

<a id="sym-199854"></a>

## ALidarPointCloudActor::SetPointCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudActor.h, строка 33 · prototype

```
void ALidarPointCloudActor::SetPointCloud(ULidarPointCloud * InPointCloud)
```

[Разбор связанной реализации](symbols-0200.md#sym-199148)

<a id="sym-199855"></a>

## ULidarPointCloudComponent::ULidarPointCloudComponent

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 158 · prototype

```
ULidarPointCloudComponent::ULidarPointCloudComponent()
```

[Разбор связанной реализации](symbols-0200.md#sym-199149)

<a id="sym-199856"></a>

## ULidarPointCloudComponent::GetPointCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 161 · function

```
ULidarPointCloud * ULidarPointCloudComponent::GetPointCloud() const
```

AST · строки 161–161

```
161 Возвращает PointCloud
```

<a id="sym-199857"></a>

## ULidarPointCloudComponent::GetOwningViewportClient

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 163 · function

```
TWeakPtr<FViewportClient> ULidarPointCloudComponent::GetOwningViewportClient() const
```

AST · строки 163–163

```
163 Возвращает OwningViewportClient
```

<a id="sym-199858"></a>

## ULidarPointCloudComponent::IsOwnedByEditor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 164 · function

```
bool ULidarPointCloudComponent::IsOwnedByEditor() const
```

Возвращает результат OwningViewportClient.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает OwningViewportClient.IsValid()
```

<a id="sym-199859"></a>

## ULidarPointCloudComponent::HasPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 168 · function

```
bool ULidarPointCloudComponent::HasPointsInSphere(FVector Center,float Radius,bool bVisibleOnly) const
```

AST · строки 168–171

```
170 Возвращает HasPointsInSphere(FSphere(Center, Radius), bVisibleOnly)
```

<a id="sym-199860"></a>

## ULidarPointCloudComponent::HasPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 172 · function

```
bool ULidarPointCloudComponent::HasPointsInSphere(const FSphere & Sphere,bool bVisibleOnly) const
```

AST · строки 172–175

```
174 Возвращает PointCloud && PointCloud->HasPointsInSphere(Sphere.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199861"></a>

## ULidarPointCloudComponent::HasPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 179 · function

```
bool ULidarPointCloudComponent::HasPointsInBox(FVector Center,FVector Extent,bool bVisibleOnly) const
```

AST · строки 179–182

```
181 Возвращает HasPointsInBox(FBox(Center - Extent, Center + Extent), bVisibleOnly)
```

<a id="sym-199862"></a>

## ULidarPointCloudComponent::HasPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 183 · function

```
bool ULidarPointCloudComponent::HasPointsInBox(const FBox & Box,bool bVisibleOnly) const
```

AST · строки 183–186

```
185 Возвращает PointCloud && PointCloud->HasPointsInBox(Box.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199863"></a>

## ULidarPointCloudComponent::HasPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 190 · function

```
bool ULidarPointCloudComponent::HasPointsByRay(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly) const
```

AST · строки 190–193

```
192 Возвращает HasPointsByRay(FLidarPointCloudRay((FVector3f)Origin, (FVector3f)Direction), Radius, bVisibleOnly)
```

<a id="sym-199864"></a>

## ULidarPointCloudComponent::HasPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 194 · function

```
bool ULidarPointCloudComponent::HasPointsByRay(const FLidarPointCloudRay & Ray,float Radius,bool bVisibleOnly) const
```

AST · строки 194–197

```
196 Возвращает PointCloud && PointCloud->HasPointsByRay(Ray.TransformBy(GetComponentTransform().Inverse()), Radius, bVisibleOnly)
```

<a id="sym-199865"></a>

## ULidarPointCloudComponent::GetSelectedPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 200 · function

```
TArray<FLidarPointCloudPoint> ULidarPointCloudComponent::GetSelectedPointsAsCopies(bool bReturnWorldSpace) const
```

AST · строки 200–207

```
202 Объявляет — TArray<FLidarPointCloudPoint> Points;
203 Ветка препроцессора — #if WITH_EDITOR
204   Вызывает GetSelectedPointsAsCopies(Points, bReturnWorldSpace)
206 Возвращает Points
```

<a id="sym-199866"></a>

## ULidarPointCloudComponent::GetSelectedPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 209 · function

```
void ULidarPointCloudComponent::GetSelectedPointsAsCopies(TArray<FLidarPointCloudPoint> & Points,bool bReturnWorldSpace) const
```

AST · строки 209–215

```
211 Если (PointCloud)
213   Вызывает PointCloud->GetSelectedPointsAsCopies(Points, bReturnWorldSpace ? GetComponentTransform() : FTransform())
```

<a id="sym-199867"></a>

## ULidarPointCloudComponent::GetSelectedPointsAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 216 · function

```
void ULidarPointCloudComponent::GetSelectedPointsAsCopies(TArray64<FLidarPointCloudPoint> & Points,bool bReturnWorldSpace) const
```

AST · строки 216–222

```
218 Если (PointCloud)
220   Вызывает PointCloud->GetSelectedPointsAsCopies(Points, bReturnWorldSpace ? GetComponentTransform() : FTransform())
```

<a id="sym-199868"></a>

## ULidarPointCloudComponent::GetPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 226 · function

```
void ULidarPointCloudComponent::GetPointsInSphere(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FVector & Center,const float & Radius,const bool & bVisibleOnly)
```

AST · строки 226–226

```
226 Вызывает GetPointsInSphere(SelectedPoints, FSphere(Center, Radius), bVisibleOnly)
```

<a id="sym-199869"></a>

## ULidarPointCloudComponent::GetPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 227 · function

```
void ULidarPointCloudComponent::GetPointsInSphere(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FVector & Center,const float & Radius,const bool & bVisibleOnly)
```

AST · строки 227–227

```
227 Вызывает GetPointsInSphere(SelectedPoints, FSphere(Center, Radius), bVisibleOnly)
```

<a id="sym-199870"></a>

## ULidarPointCloudComponent::GetPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 228 · function

```
void ULidarPointCloudComponent::GetPointsInSphere(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly)
```

AST · строки 228–234

```
230 Если (PointCloud)
232   Вызывает PointCloud->GetPointsInSphere(SelectedPoints, Sphere.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199871"></a>

## ULidarPointCloudComponent::GetPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 235 · function

```
void ULidarPointCloudComponent::GetPointsInSphere(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly)
```

AST · строки 235–241

```
237 Если (PointCloud)
239   Вызывает PointCloud->GetPointsInSphere(SelectedPoints, Sphere.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199872"></a>

## ULidarPointCloudComponent::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 244 · function

```
void ULidarPointCloudComponent::GetPointsInBox(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FVector & Center,const FVector & Extent,const bool & bVisibleOnly)
```

AST · строки 244–244

```
244 Вызывает GetPointsInBox(SelectedPoints, FBox(Center - Extent, Center + Extent), bVisibleOnly)
```

<a id="sym-199873"></a>

## ULidarPointCloudComponent::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 245 · function

```
void ULidarPointCloudComponent::GetPointsInBox(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FVector & Center,const FVector & Extent,const bool & bVisibleOnly)
```

AST · строки 245–245

```
245 Вызывает GetPointsInBox(SelectedPoints, FBox(Center - Extent, Center + Extent), bVisibleOnly)
```

<a id="sym-199874"></a>

## ULidarPointCloudComponent::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 246 · function

```
void ULidarPointCloudComponent::GetPointsInBox(TArray<FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 246–252

```
248 Если (PointCloud)
250   Вызывает PointCloud->GetPointsInBox(SelectedPoints, Box.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199875"></a>

## ULidarPointCloudComponent::GetPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 253 · function

```
void ULidarPointCloudComponent::GetPointsInBox(TArray64<FLidarPointCloudPoint * > & SelectedPoints,const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 253–259

```
255 Если (PointCloud)
257   Вызывает PointCloud->GetPointsInBox(SelectedPoints, Box.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199876"></a>

## ULidarPointCloudComponent::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 266 · function

```
TArray<FLidarPointCloudPoint> ULidarPointCloudComponent::GetPointsInSphereAsCopies(FVector Center,float Radius,bool bVisibleOnly,bool bReturnWorldSpace)
```

AST · строки 266–271

```
268 Объявляет — TArray<FLidarPointCloudPoint> Points;
269 Вызывает GetPointsInSphereAsCopies(Points, FSphere(Center, Radius), bVisibleOnly, bReturnWorldSpace)
270 Возвращает Points
```

<a id="sym-199877"></a>

## ULidarPointCloudComponent::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 273 · function

```
void ULidarPointCloudComponent::GetPointsInSphereAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly,const bool & bReturnWorldSpace)
```

AST · строки 273–280

```
275 Если (PointCloud)
277   Объявляет — FTransform LocalToWorld = GetLocalToWorld();
278   Вызывает PointCloud->Octree.GetPointsInSphereAsCopies(SelectedPoints, Sphere.TransformBy(LocalToWorld.Inverse()), bVisibleOnly, bReturnWorldSpace ? &LocalToWorld : nullptr)
```

<a id="sym-199878"></a>

## ULidarPointCloudComponent::GetPointsInSphereAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 281 · function

```
void ULidarPointCloudComponent::GetPointsInSphereAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FSphere & Sphere,const bool & bVisibleOnly,const bool & bReturnWorldSpace)
```

AST · строки 281–288

```
283 Если (PointCloud)
285   Объявляет — FTransform LocalToWorld = GetLocalToWorld();
286   Вызывает PointCloud->Octree.GetPointsInSphereAsCopies(SelectedPoints, Sphere.TransformBy(LocalToWorld.Inverse()), bVisibleOnly, bReturnWorldSpace ? &LocalToWorld : nullptr)
```

<a id="sym-199879"></a>

## ULidarPointCloudComponent::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 295 · function

```
TArray<FLidarPointCloudPoint> ULidarPointCloudComponent::GetPointsInBoxAsCopies(FVector Center,FVector Extent,bool bVisibleOnly,bool bReturnWorldSpace)
```

AST · строки 295–300

```
297 Объявляет — TArray<FLidarPointCloudPoint> Points;
298 Вызывает GetPointsInBoxAsCopies(Points, FBox(Center - Extent, Center + Extent), bVisibleOnly, bReturnWorldSpace)
299 Возвращает Points
```

<a id="sym-199880"></a>

## ULidarPointCloudComponent::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 301 · function

```
void ULidarPointCloudComponent::GetPointsInBoxAsCopies(TArray<FLidarPointCloudPoint> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,const bool & bReturnWorldSpace)
```

AST · строки 301–308

```
303 Если (PointCloud)
305   Объявляет — FTransform LocalToWorld = GetLocalToWorld();
306   Вызывает PointCloud->Octree.GetPointsInBoxAsCopies(SelectedPoints, Box.TransformBy(LocalToWorld.Inverse()), bVisibleOnly, bReturnWorldSpace ? &LocalToWorld : nullptr)
```

<a id="sym-199881"></a>

## ULidarPointCloudComponent::GetPointsInBoxAsCopies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 309 · function

```
void ULidarPointCloudComponent::GetPointsInBoxAsCopies(TArray64<FLidarPointCloudPoint> & SelectedPoints,const FBox & Box,const bool & bVisibleOnly,const bool & bReturnWorldSpace)
```

AST · строки 309–316

```
311 Если (PointCloud)
313   Объявляет — FTransform LocalToWorld = GetLocalToWorld();
314   Вызывает PointCloud->Octree.GetPointsInBoxAsCopies(SelectedPoints, Box.TransformBy(LocalToWorld.Inverse()), bVisibleOnly, bReturnWorldSpace ? &LocalToWorld : nullptr)
```

<a id="sym-199882"></a>

## ULidarPointCloudComponent::LineTraceSingle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 320 · function

```
bool ULidarPointCloudComponent::LineTraceSingle(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly,FLidarPointCloudPoint & PointHit)
```

AST · строки 320–330

```
322 Объявляет — FLidarPointCloudPoint* Point = LineTraceSingle(FLidarPointCloudRay((FVector3f)Origin, (FVector3f)Direction), Radius, bVisibleOnly);
323 Если (Point)
325   Записывает в PointHit значение *Point
326   Возвращает true
329 Возвращает false
```

<a id="sym-199883"></a>

## ULidarPointCloudComponent::LineTraceSingle

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 331 · function

```
FLidarPointCloudPoint * ULidarPointCloudComponent::LineTraceSingle(FLidarPointCloudRay Ray,float Radius,bool bVisibleOnly)
```

AST · строки 331–334

```
333 Возвращает PointCloud ? PointCloud->LineTraceSingle(Ray.TransformBy(GetComponentTransform().Inverse()), Radius, bVisibleOnly) : nullptr
```

<a id="sym-199884"></a>

## ULidarPointCloudComponent::LineTraceMulti

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 343 · function

```
bool ULidarPointCloudComponent::LineTraceMulti(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly,bool bReturnWorldSpace,TArray<FLidarPointCloudPoint> & OutHits)
```

AST · строки 343–346

```
345 Возвращает LineTraceMulti(FLidarPointCloudRay((FVector3f)Origin, (FVector3f)Direction).TransformBy(GetComponentTransform().Inverse()), Radius, bVisibleOnly, bReturnWorldSpace, OutHits)
```

<a id="sym-199885"></a>

## ULidarPointCloudComponent::LineTraceMulti

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 347 · function

```
bool ULidarPointCloudComponent::LineTraceMulti(FLidarPointCloudRay Ray,float Radius,bool bVisibleOnly,bool bReturnWorldSpace,TArray<FLidarPointCloudPoint> & OutHits)
```

AST · строки 347–356

```
349 Если (PointCloud)
351   Объявляет — FTransform LocalToWorld = GetLocalToWorld();
352   Возвращает PointCloud->Octree.RaycastMulti(Ray.TransformBy(LocalToWorld.Inverse()), Radius, bVisibleOnly, bReturnWorldSpace ? &LocalToWorld : nullptr, OutHits)
355 Возвращает false
```

<a id="sym-199886"></a>

## ULidarPointCloudComponent::LineTraceMulti

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 357 · function

```
bool ULidarPointCloudComponent::LineTraceMulti(FLidarPointCloudRay Ray,float Radius,bool bVisibleOnly,TArray<FLidarPointCloudPoint * > & OutHits)
```

AST · строки 357–360

```
359 Возвращает PointCloud ? PointCloud->LineTraceMulti(Ray.TransformBy(GetComponentTransform().Inverse()), Radius, bVisibleOnly, OutHits) : false
```

<a id="sym-199887"></a>

## ULidarPointCloudComponent::SetVisibilityOfPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 364 · function

```
void ULidarPointCloudComponent::SetVisibilityOfPointsInSphere(bool bNewVisibility,FVector Center,float Radius)
```

AST · строки 364–364

```
364 Вызывает SetVisibilityOfPointsInSphere(bNewVisibility, FSphere(Center, Radius))
```

<a id="sym-199888"></a>

## ULidarPointCloudComponent::SetVisibilityOfPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 365 · function

```
void ULidarPointCloudComponent::SetVisibilityOfPointsInSphere(const bool & bNewVisibility,const FSphere & Sphere)
```

AST · строки 365–371

```
367 Если (PointCloud)
369   Вызывает PointCloud->SetVisibilityOfPointsInSphere(bNewVisibility, Sphere.TransformBy(GetComponentTransform().Inverse()))
```

<a id="sym-199889"></a>

## ULidarPointCloudComponent::SetVisibilityOfPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 375 · function

```
void ULidarPointCloudComponent::SetVisibilityOfPointsInBox(bool bNewVisibility,FVector Center,FVector Extent)
```

AST · строки 375–375

```
375 Вызывает SetVisibilityOfPointsInBox(bNewVisibility, FBox(Center - Extent, Center + Extent))
```

<a id="sym-199890"></a>

## ULidarPointCloudComponent::SetVisibilityOfPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 376 · function

```
void ULidarPointCloudComponent::SetVisibilityOfPointsInBox(const bool & bNewVisibility,const FBox & Box)
```

AST · строки 376–382

```
378 Если (PointCloud)
380   Вызывает PointCloud->SetVisibilityOfPointsInBox(bNewVisibility, Box.TransformBy(GetComponentTransform().Inverse()))
```

<a id="sym-199891"></a>

## ULidarPointCloudComponent::SetVisibilityOfFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 386 · function

```
void ULidarPointCloudComponent::SetVisibilityOfFirstPointByRay(bool bNewVisibility,FVector Origin,FVector Direction,float Radius)
```

AST · строки 386–386

```
386 Вызывает SetVisibilityOfFirstPointByRay(bNewVisibility, FLidarPointCloudRay((FVector3f)Origin, (FVector3f)Direction), Radius)
```

<a id="sym-199892"></a>

## ULidarPointCloudComponent::SetVisibilityOfFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 387 · function

```
void ULidarPointCloudComponent::SetVisibilityOfFirstPointByRay(bool bNewVisibility,FLidarPointCloudRay Ray,float Radius)
```

AST · строки 387–393

```
389 Если (PointCloud)
391   Вызывает PointCloud->SetVisibilityOfFirstPointByRay(bNewVisibility, Ray.TransformBy(GetComponentTransform().Inverse()), Radius)
```

<a id="sym-199893"></a>

## ULidarPointCloudComponent::SetVisibilityOfPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 397 · function

```
void ULidarPointCloudComponent::SetVisibilityOfPointsByRay(bool bNewVisibility,FVector Origin,FVector Direction,float Radius)
```

AST · строки 397–397

```
397 Вызывает SetVisibilityOfPointsByRay(bNewVisibility, FLidarPointCloudRay((FVector3f)Origin, (FVector3f)Direction), Radius)
```

<a id="sym-199894"></a>

## ULidarPointCloudComponent::SetVisibilityOfPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 398 · function

```
void ULidarPointCloudComponent::SetVisibilityOfPointsByRay(bool bNewVisibility,FLidarPointCloudRay Ray,float Radius)
```

AST · строки 398–404

```
400 Если (PointCloud)
402   Вызывает PointCloud->SetVisibilityOfPointsByRay(bNewVisibility, Ray.TransformBy(GetComponentTransform().Inverse()), Radius)
```

<a id="sym-199895"></a>

## ULidarPointCloudComponent::ExecuteActionOnPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 407 · function

```
void ULidarPointCloudComponent::ExecuteActionOnPointsInSphere(TFunction<void (FLidarPointCloudPoint *)> Action,const FVector & Center,const float & Radius,const bool & bVisibleOnly)
```

AST · строки 407–407

```
407 Вызывает ExecuteActionOnPointsInSphere(MoveTemp(Action), FSphere(Center, Radius), bVisibleOnly)
```

<a id="sym-199896"></a>

## ULidarPointCloudComponent::ExecuteActionOnPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 408 · function

```
void ULidarPointCloudComponent::ExecuteActionOnPointsInSphere(TFunction<void (FLidarPointCloudPoint *)> Action,const FSphere & Sphere,const bool & bVisibleOnly)
```

AST · строки 408–414

```
410 Если (PointCloud)
412   Вызывает PointCloud->ExecuteActionOnPointsInSphere(MoveTemp(Action), Sphere.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199897"></a>

## ULidarPointCloudComponent::ExecuteActionOnPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 417 · function

```
void ULidarPointCloudComponent::ExecuteActionOnPointsInBox(TFunction<void (FLidarPointCloudPoint *)> Action,const FVector & Center,const FVector & Extent,const bool & bVisibleOnly)
```

AST · строки 417–417

```
417 Вызывает ExecuteActionOnPointsInBox(MoveTemp(Action), FBox(Center - Extent, Center + Extent), bVisibleOnly)
```

<a id="sym-199898"></a>

## ULidarPointCloudComponent::ExecuteActionOnPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 418 · function

```
void ULidarPointCloudComponent::ExecuteActionOnPointsInBox(TFunction<void (FLidarPointCloudPoint *)> Action,const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 418–424

```
420 Если (PointCloud)
422   Вызывает PointCloud->ExecuteActionOnPointsInBox(MoveTemp(Action), Box.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199899"></a>

## ULidarPointCloudComponent::ExecuteActionOnFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 427 · function

```
void ULidarPointCloudComponent::ExecuteActionOnFirstPointByRay(TFunction<void (FLidarPointCloudPoint *)> Action,FLidarPointCloudRay Ray,float Radius,bool bVisibleOnly)
```

AST · строки 427–433

```
429 Если (PointCloud)
431   Вызывает PointCloud->ExecuteActionOnFirstPointByRay(MoveTemp(Action), Ray.TransformBy(GetComponentTransform().Inverse()), Radius, bVisibleOnly)
```

<a id="sym-199900"></a>

## ULidarPointCloudComponent::ExecuteActionOnPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 436 · function

```
void ULidarPointCloudComponent::ExecuteActionOnPointsByRay(TFunction<void (FLidarPointCloudPoint *)> Action,FLidarPointCloudRay Ray,float Radius,bool bVisibleOnly)
```

AST · строки 436–442

```
438 Если (PointCloud)
440   Вызывает PointCloud->ExecuteActionOnPointsByRay(MoveTemp(Action), Ray.TransformBy(GetComponentTransform().Inverse()), Radius, bVisibleOnly)
```

<a id="sym-199901"></a>

## ULidarPointCloudComponent::ApplyColorToPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 446 · function

```
void ULidarPointCloudComponent::ApplyColorToPointsInSphere(FColor NewColor,FVector Center,float Radius,bool bVisibleOnly)
```

AST · строки 446–446

```
446 Вызывает ApplyColorToPointsInSphere(NewColor, FSphere(Center, Radius), bVisibleOnly)
```

<a id="sym-199902"></a>

## ULidarPointCloudComponent::ApplyColorToPointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 447 · function

```
void ULidarPointCloudComponent::ApplyColorToPointsInSphere(const FColor & NewColor,const FSphere & Sphere,const bool & bVisibleOnly)
```

AST · строки 447–453

```
449 Если (PointCloud)
451   Вызывает PointCloud->ApplyColorToPointsInSphere(NewColor, Sphere.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199903"></a>

## ULidarPointCloudComponent::ApplyColorToPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 457 · function

```
void ULidarPointCloudComponent::ApplyColorToPointsInBox(FColor NewColor,FVector Center,FVector Extent,bool bVisibleOnly)
```

AST · строки 457–457

```
457 Вызывает ApplyColorToPointsInBox(NewColor, FBox(Center - Extent, Center + Extent), bVisibleOnly)
```

<a id="sym-199904"></a>

## ULidarPointCloudComponent::ApplyColorToPointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 458 · function

```
void ULidarPointCloudComponent::ApplyColorToPointsInBox(const FColor & NewColor,const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 458–464

```
460 Если (PointCloud)
462   Вызывает PointCloud->ApplyColorToPointsInBox(NewColor, Box.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199905"></a>

## ULidarPointCloudComponent::ApplyColorToFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 468 · function

```
void ULidarPointCloudComponent::ApplyColorToFirstPointByRay(FColor NewColor,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 468–468

```
468 Вызывает ApplyColorToFirstPointByRay(NewColor, FLidarPointCloudRay((FVector3f)Origin, (FVector3f)Direction), Radius, bVisibleOnly)
```

<a id="sym-199906"></a>

## ULidarPointCloudComponent::ApplyColorToFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 469 · function

```
void ULidarPointCloudComponent::ApplyColorToFirstPointByRay(const FColor & NewColor,FLidarPointCloudRay Ray,float Radius,bool bVisibleOnly)
```

AST · строки 469–475

```
471 Если (PointCloud)
473   Вызывает PointCloud->ApplyColorToFirstPointByRay(NewColor, Ray.TransformBy(GetComponentTransform().Inverse()), Radius, bVisibleOnly)
```

<a id="sym-199907"></a>

## ULidarPointCloudComponent::ApplyColorToPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 479 · function

```
void ULidarPointCloudComponent::ApplyColorToPointsByRay(FColor NewColor,FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 479–479

```
479 Вызывает ApplyColorToPointsByRay(NewColor, FLidarPointCloudRay((FVector3f)Origin, (FVector3f)Direction), Radius, bVisibleOnly)
```

<a id="sym-199908"></a>

## ULidarPointCloudComponent::ApplyColorToPointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 480 · function

```
void ULidarPointCloudComponent::ApplyColorToPointsByRay(const FColor & NewColor,FLidarPointCloudRay Ray,float Radius,bool bVisibleOnly)
```

AST · строки 480–486

```
482 Если (PointCloud)
484   Вызывает PointCloud->ApplyColorToPointsByRay(NewColor, Ray.TransformBy(GetComponentTransform().Inverse()), Radius, bVisibleOnly)
```

<a id="sym-199909"></a>

## ULidarPointCloudComponent::RemovePointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 490 · function

```
void ULidarPointCloudComponent::RemovePointsInSphere(FVector Center,float Radius,bool bVisibleOnly)
```

AST · строки 490–490

```
490 Вызывает RemovePointsInSphere(FSphere(Center, Radius), bVisibleOnly)
```

<a id="sym-199910"></a>

## ULidarPointCloudComponent::RemovePointsInSphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 491 · function

```
void ULidarPointCloudComponent::RemovePointsInSphere(const FSphere & Sphere,const bool & bVisibleOnly)
```

AST · строки 491–497

```
493 Если (PointCloud)
495   Вызывает PointCloud->RemovePointsInSphere(Sphere.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199911"></a>

## ULidarPointCloudComponent::RemovePointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 501 · function

```
void ULidarPointCloudComponent::RemovePointsInBox(FVector Center,FVector Extent,bool bVisibleOnly)
```

AST · строки 501–501

```
501 Вызывает RemovePointsInBox(FBox(Center - Extent, Center + Extent), bVisibleOnly)
```

<a id="sym-199912"></a>

## ULidarPointCloudComponent::RemovePointsInBox

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 502 · function

```
void ULidarPointCloudComponent::RemovePointsInBox(const FBox & Box,const bool & bVisibleOnly)
```

AST · строки 502–508

```
504 Если (PointCloud)
506   Вызывает PointCloud->RemovePointsInBox(Box.TransformBy(GetComponentTransform().Inverse()), bVisibleOnly)
```

<a id="sym-199913"></a>

## ULidarPointCloudComponent::RemoveFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 512 · function

```
void ULidarPointCloudComponent::RemoveFirstPointByRay(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 512–512

```
512 Вызывает RemoveFirstPointByRay(FLidarPointCloudRay((FVector3f)Origin, (FVector3f)Direction), Radius, bVisibleOnly)
```

<a id="sym-199914"></a>

## ULidarPointCloudComponent::RemoveFirstPointByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 513 · function

```
void ULidarPointCloudComponent::RemoveFirstPointByRay(const FLidarPointCloudRay & Ray,const float & Radius,bool bVisibleOnly)
```

AST · строки 513–519

```
515 Если (PointCloud)
517   Вызывает PointCloud->RemoveFirstPointByRay(Ray.TransformBy(GetComponentTransform().Inverse()), Radius, bVisibleOnly)
```

<a id="sym-199915"></a>

## ULidarPointCloudComponent::RemovePointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 523 · function

```
void ULidarPointCloudComponent::RemovePointsByRay(FVector Origin,FVector Direction,float Radius,bool bVisibleOnly)
```

AST · строки 523–523

```
523 Вызывает RemovePointsByRay(FLidarPointCloudRay((FVector3f)Origin, (FVector3f)Direction), Radius, bVisibleOnly)
```

<a id="sym-199916"></a>

## ULidarPointCloudComponent::RemovePointsByRay

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 524 · function

```
void ULidarPointCloudComponent::RemovePointsByRay(FLidarPointCloudRay Ray,float Radius,const bool & bVisibleOnly)
```

AST · строки 524–530

```
526 Если (PointCloud)
528   Вызывает PointCloud->RemovePointsByRay(Ray.TransformBy(GetComponentTransform().Inverse()), Radius, bVisibleOnly)
```

<a id="sym-199917"></a>

## ULidarPointCloudComponent::SelectByConvexVolume

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 533 · prototype

```
void ULidarPointCloudComponent::SelectByConvexVolume(FConvexVolume ConvexVolume,bool bAdditive,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199158)

<a id="sym-199918"></a>

## ULidarPointCloudComponent::SelectBySphere

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 534 · prototype

```
void ULidarPointCloudComponent::SelectBySphere(FSphere Sphere,bool bAdditive,bool bVisibleOnly)
```

[Разбор связанной реализации](symbols-0200.md#sym-199159)

<a id="sym-199919"></a>

## ULidarPointCloudComponent::HideSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 535 · prototype

```
void ULidarPointCloudComponent::HideSelected()
```

[Разбор связанной реализации](symbols-0200.md#sym-199160)

<a id="sym-199920"></a>

## ULidarPointCloudComponent::DeleteSelected

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 536 · prototype

```
void ULidarPointCloudComponent::DeleteSelected()
```

[Разбор связанной реализации](symbols-0200.md#sym-199161)

<a id="sym-199921"></a>

## ULidarPointCloudComponent::InvertSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 537 · prototype

```
void ULidarPointCloudComponent::InvertSelection()
```

[Разбор связанной реализации](symbols-0200.md#sym-199162)

<a id="sym-199922"></a>

## ULidarPointCloudComponent::NumSelectedPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 538 · prototype

```
int64 ULidarPointCloudComponent::NumSelectedPoints()
```

[Разбор связанной реализации](symbols-0200.md#sym-199163)

<a id="sym-199923"></a>

## ULidarPointCloudComponent::ClearSelection

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 539 · prototype

```
void ULidarPointCloudComponent::ClearSelection()
```

[Разбор связанной реализации](symbols-0200.md#sym-199164)

<a id="sym-199924"></a>

## ULidarPointCloudComponent::SetPointCloud

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 544 · prototype

```
void ULidarPointCloudComponent::SetPointCloud(ULidarPointCloud * InPointCloud)
```

[Разбор связанной реализации](symbols-0200.md#sym-199165)

<a id="sym-199925"></a>

## ULidarPointCloudComponent::GetPointShape

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 548 · function

```
ELidarPointCloudSpriteShape ULidarPointCloudComponent::GetPointShape() const
```

AST · строки 548–548

```
548 Возвращает PointShape
```

<a id="sym-199926"></a>

## ULidarPointCloudComponent::SetPointShape

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 552 · prototype

```
void ULidarPointCloudComponent::SetPointShape(ELidarPointCloudSpriteShape NewPointShape)
```

[Разбор связанной реализации](symbols-0200.md#sym-199166)

Комментарий исходника

```
Sets new Point Shape
```

<a id="sym-199927"></a>

## ULidarPointCloudComponent::ApplyRenderingParameters

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 556 · prototype

```
void ULidarPointCloudComponent::ApplyRenderingParameters()
```

[Разбор связанной реализации](symbols-0200.md#sym-199167)

Комментарий исходника

```
Applies specified rendering parameters (Brightness, Saturation, etc) to the selected material
```

<a id="sym-199928"></a>

## ULidarPointCloudComponent::AddReferencedObjects

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 560 · prototype

```
void ULidarPointCloudComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0200.md#sym-199168)

Комментарий исходника

```
Begin UObject Interface.
```

<a id="sym-199929"></a>

## ULidarPointCloudComponent::PostLoad

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 561 · prototype

```
void ULidarPointCloudComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0200.md#sym-199169)

<a id="sym-199930"></a>

## ULidarPointCloudComponent::GetNumMaterials

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 565 · function

```
int32 ULidarPointCloudComponent::GetNumMaterials() const
```

AST · строки 565–565

```
565 Возвращает 1
```

<a id="sym-199931"></a>

## ULidarPointCloudComponent::GetMaterial

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 566 · function

```
UMaterialInterface * ULidarPointCloudComponent::GetMaterial(int32 ElementIndex) const
```

AST · строки 566–566

```
566 Возвращает Material
```

<a id="sym-199932"></a>

## ULidarPointCloudComponent::SetMaterial

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 567 · prototype

```
void ULidarPointCloudComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0200.md#sym-199170)

<a id="sym-199933"></a>

## ULidarPointCloudComponent::PreEditChange

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 571 · prototype

```
void ULidarPointCloudComponent::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0200.md#sym-199172)

<a id="sym-199934"></a>

## ULidarPointCloudComponent::PostEditChangeProperty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 572 · prototype

```
void ULidarPointCloudComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0200.md#sym-199173)

<a id="sym-199935"></a>

## ULidarPointCloudComponent::PostEditImport

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 573 · function

```
void ULidarPointCloudComponent::PostEditImport()
```

AST · строки 573–579

```
575 Вызывает Super::PostEditImport()
578 Вызывает UpdateMaterial()
```

<a id="sym-199936"></a>

## ULidarPointCloudComponent::GetBodySetup

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 582 · prototype

```
UBodySetup * ULidarPointCloudComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0200.md#sym-199171)

<a id="sym-199937"></a>

## ULidarPointCloudComponent::ShouldRenderFacingNormals

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 585 · function

```
bool ULidarPointCloudComponent::ShouldRenderFacingNormals() const
```

AST · строки 585–585

```
585 Возвращает PointOrientation == ELidarPointCloudSpriteOrientation::PreferFacingNormal && PointSize > 0
```

<a id="sym-199938"></a>

## ULidarPointCloudComponent::CreateSceneProxy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 589 · prototype

```
FPrimitiveSceneProxy * ULidarPointCloudComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0200.md#sym-199528)

Комментарий исходника

```
Begin UPrimitiveComponent Interface
```

<a id="sym-199939"></a>

## ULidarPointCloudComponent::CalcBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 593 · prototype

```
FBoxSphereBounds ULidarPointCloudComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199150)

Комментарий исходника

```
Begin USceneComponent Interface
```

<a id="sym-199940"></a>

## ULidarPointCloudComponent::GetLocalToWorld

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 596 · function

```
FTransform ULidarPointCloudComponent::GetLocalToWorld()
```

AST · строки 596–604

```
598 Объявляет — FTransform LocalToWorld = GetComponentTransform();
599 Если (PointCloud)
601   Вызывает LocalToWorld.AddToTranslation(PointCloud->LocationOffset)
603 Возвращает LocalToWorld
```

<a id="sym-199941"></a>

## ULidarPointCloudComponent::UpdateMaterial

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 606 · prototype

```
void ULidarPointCloudComponent::UpdateMaterial()
```

[Разбор связанной реализации](symbols-0200.md#sym-199151)

<a id="sym-199942"></a>

## ULidarPointCloudComponent::AttachPointCloudListener

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 608 · prototype

```
void ULidarPointCloudComponent::AttachPointCloudListener()
```

[Разбор связанной реализации](symbols-0200.md#sym-199152)

<a id="sym-199943"></a>

## ULidarPointCloudComponent::RemovePointCloudListener

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 609 · prototype

```
void ULidarPointCloudComponent::RemovePointCloudListener()
```

[Разбор связанной реализации](symbols-0200.md#sym-199153)

<a id="sym-199944"></a>

## ULidarPointCloudComponent::OnPointCloudRebuilt

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 610 · prototype

```
void ULidarPointCloudComponent::OnPointCloudRebuilt()
```

[Разбор связанной реализации](symbols-0200.md#sym-199154)

<a id="sym-199945"></a>

## ULidarPointCloudComponent::OnPointCloudCollisionUpdated

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 611 · prototype

```
void ULidarPointCloudComponent::OnPointCloudCollisionUpdated()
```

[Разбор связанной реализации](symbols-0200.md#sym-199155)

<a id="sym-199946"></a>

## ULidarPointCloudComponent::OnPointCloudNormalsUpdated

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 612 · prototype

```
void ULidarPointCloudComponent::OnPointCloudNormalsUpdated()
```

[Разбор связанной реализации](symbols-0200.md#sym-199156)

<a id="sym-199947"></a>

## ULidarPointCloudComponent::PostPointCloudSet

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudComponent.h, строка 614 · prototype

```
void ULidarPointCloudComponent::PostPointCloudSet()
```

[Разбор связанной реализации](symbols-0200.md#sym-199157)

<a id="sym-199948"></a>

## FLidarPointCloudViewData::FLidarPointCloudViewData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 30 · prototype

```
FLidarPointCloudViewData::FLidarPointCloudViewData(bool bCompute=false)
```

[Разбор связанной реализации](symbols-0200.md#sym-199175)

<a id="sym-199949"></a>

## FLidarPointCloudViewData::Compute

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 32 · prototype

```
void FLidarPointCloudViewData::Compute()
```

[Разбор связанной реализации](symbols-0200.md#sym-199176)

<a id="sym-199950"></a>

## FLidarPointCloudViewData::ComputeFromEditorViewportClient

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 33 · prototype

```
bool FLidarPointCloudViewData::ComputeFromEditorViewportClient(class FViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-0200.md#sym-199177)

<a id="sym-199951"></a>

## FLidarPointCloudLODManager::FRegisteredProxy::FRegisteredProxy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 51 · prototype

```
FLidarPointCloudLODManager::FRegisteredProxy::FRegisteredProxy(TWeakObjectPtr<ULidarPointCloudComponent> Component,TWeakPtr<FLidarPointCloudSceneProxyWrapper,ESPMode::ThreadSafe> SceneProxyWrapper)
```

[Разбор связанной реализации](symbols-0200.md#sym-199194)

<a id="sym-199952"></a>

## FLidarPointCloudLODManager::FLidarPointCloudLODManager

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 78 · prototype

```
FLidarPointCloudLODManager::FLidarPointCloudLODManager()
```

[Разбор связанной реализации](symbols-0200.md#sym-199180)

<a id="sym-199953"></a>

## FLidarPointCloudLODManager::Tick

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 80 · prototype

```
void FLidarPointCloudLODManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0200.md#sym-199181)

<a id="sym-199954"></a>

## FLidarPointCloudLODManager::GetStatId

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 82 · prototype

```
TStatId FLidarPointCloudLODManager::GetStatId() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199183)

<a id="sym-199955"></a>

## FLidarPointCloudLODManager::GetTickableTickType

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 84 · function

```
ETickableTickType FLidarPointCloudLODManager::GetTickableTickType() const
```

AST · строки 84–84

```
84 Возвращает ETickableTickType::Always
```

<a id="sym-199956"></a>

## FLidarPointCloudLODManager::IsTickableInEditor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 86 · function

```
bool FLidarPointCloudLODManager::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-199957"></a>

## FLidarPointCloudLODManager::RegisterProxy

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 88 · prototype

```
void FLidarPointCloudLODManager::RegisterProxy(ULidarPointCloudComponent * Component,TWeakPtr<FLidarPointCloudSceneProxyWrapper,ESPMode::ThreadSafe> SceneProxyWrapper)
```

[Разбор связанной реализации](symbols-0200.md#sym-199184)

<a id="sym-199958"></a>

## FLidarPointCloudLODManager::RefreshLOD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 90 · prototype

```
void FLidarPointCloudLODManager::RefreshLOD()
```

[Разбор связанной реализации](symbols-0200.md#sym-199185)

<a id="sym-199959"></a>

## FLidarPointCloudLODManager::ProcessLOD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 101 · prototype

```
int64 FLidarPointCloudLODManager::ProcessLOD(const TArray<FRegisteredProxy> & RegisteredProxies,const float CurrentTime,const uint32 PointBudget,const TArray<FLidarPointCloudClippingVolumeParams> & ClippingVolumes)
```

Комментарий исходника

```
This function:
- Resizes the global IndexBuffer and StructuredBuffer to fit the required GlobalPointBudget
- Iterates over all registered proxies and selects the best set of nodes within the point budget
- Generates the data for the StructuredBuffer and passes it to the Render Thread for an update

Returns the number of points in visible frustum
```

<a id="sym-199960"></a>

## FLidarPointCloudLODManager::ForceProcessLOD

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 104 · prototype

```
void FLidarPointCloudLODManager::ForceProcessLOD()
```

[Разбор связанной реализации](symbols-0200.md#sym-199190)

Комментарий исходника

```
Forces a refresh of the LOD processing. Must be called from a GT
```

<a id="sym-199961"></a>

## FLidarPointCloudLODManager::PrepareProxies

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 107 · prototype

```
void FLidarPointCloudLODManager::PrepareProxies()
```

[Разбор связанной реализации](symbols-0200.md#sym-199191)

Комментарий исходника

```
Called to prepare the proxies for processing
```

<a id="sym-199962"></a>

## FLidarPointCloudLODManager::GetClippingVolumes

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 110 · prototype

```
TArray<FLidarPointCloudClippingVolumeParams> FLidarPointCloudLODManager::GetClippingVolumes() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199192)

Комментарий исходника

```
Compiles a list of all clipping volumes affecting any of the registered proxies
```

<a id="sym-199963"></a>

## FLidarPointCloudLODManager::Get

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudLODManager.h, строка 112 · prototype

```
FLidarPointCloudLODManager & FLidarPointCloudLODManager::Get()
```

[Разбор связанной реализации](symbols-0200.md#sym-199193)

<a id="sym-199964"></a>

## FLidarPointCloudOctreeNode::FLidarPointCloudOctreeNode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 119 · function

```
FLidarPointCloudOctreeNode::FLidarPointCloudOctreeNode(FLidarPointCloudOctree * Tree,const uint8 & Depth)
```

AST · строки 119–119

```
119 Инициализирует — : FLidarPointCloudOctreeNode(Tree, Depth, 0, FVector3f::ZeroVector)
119 Пустое тело функции.
```

<a id="sym-199965"></a>

## FLidarPointCloudOctreeNode::FLidarPointCloudOctreeNode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 120 · prototype

```
FLidarPointCloudOctreeNode::FLidarPointCloudOctreeNode(FLidarPointCloudOctree * Tree,const uint8 & Depth,const uint8 & LocationInParent,const FVector3f & Center)
```

[Разбор связанной реализации](symbols-0200.md#sym-199207)

<a id="sym-199966"></a>

## FLidarPointCloudOctreeNode::~FLidarPointCloudOctreeNode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 121 · prototype

```
FLidarPointCloudOctreeNode::~FLidarPointCloudOctreeNode()
```

[Разбор связанной реализации](symbols-0200.md#sym-199208)

<a id="sym-199967"></a>

## FLidarPointCloudOctreeNode::FLidarPointCloudOctreeNode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 122 · prototype

```
FLidarPointCloudOctreeNode::FLidarPointCloudOctreeNode(const FLidarPointCloudOctreeNode &)
```

Явное объявление · строки 122–122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-199968"></a>

## FLidarPointCloudOctreeNode::FLidarPointCloudOctreeNode

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 123 · prototype

```
FLidarPointCloudOctreeNode::FLidarPointCloudOctreeNode(FLidarPointCloudOctreeNode &&)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-199969"></a>

## FLidarPointCloudOctreeNode::operator =

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 124 · prototype

```
FLidarPointCloudOctreeNode & FLidarPointCloudOctreeNode::operator =(const FLidarPointCloudOctreeNode &)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-199970"></a>

## FLidarPointCloudOctreeNode::operator =

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 125 · prototype

```
FLidarPointCloudOctreeNode & FLidarPointCloudOctreeNode::operator =(FLidarPointCloudOctreeNode &&)
```

Явное объявление · строки 125–125

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-199971"></a>

## FLidarPointCloudOctreeNode::GetData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 128 · prototype

```
FLidarPointCloudPoint * FLidarPointCloudOctreeNode::GetData() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199210)

Комментарий исходника

```
Returns a pointer to the point data
```

<a id="sym-199972"></a>

## FLidarPointCloudOctreeNode::GetPersistentData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 131 · prototype

```
FLidarPointCloudPoint * FLidarPointCloudOctreeNode::GetPersistentData() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199211)

Комментарий исходника

```
Returns a pointer to the point data and prevents it from being released
```

<a id="sym-199973"></a>

## FLidarPointCloudOctreeNode::GetDataCache

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 134 · function

```
TSharedPtr<FLidarPointCloudRenderBuffer> FLidarPointCloudOctreeNode::GetDataCache()
```

AST · строки 134–134

```
134 Возвращает DataCache
```

<a id="sym-199974"></a>

## FLidarPointCloudOctreeNode::GetVertexFactory

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 137 · function

```
TSharedPtr<FLidarPointCloudVertexFactory> FLidarPointCloudOctreeNode::GetVertexFactory()
```

AST · строки 137–137

```
137 Возвращает VertexFactory
```

<a id="sym-199975"></a>

## FLidarPointCloudOctreeNode::GetRayTracingGeometry

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 140 · function

```
TSharedPtr<FLidarPointCloudRayTracingGeometry> FLidarPointCloudOctreeNode::GetRayTracingGeometry()
```

AST · строки 140–140

```
140 Возвращает RayTracingGeometry
```

<a id="sym-199976"></a>

## FLidarPointCloudOctreeNode::BuildDataCache

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 146 · prototype

```
bool FLidarPointCloudOctreeNode::BuildDataCache(bool bUseStaticBuffers,bool bUseRayTracing)
```

[Разбор связанной реализации](symbols-0200.md#sym-199212)

Комментарий исходника

```
Builds and updates the necessary render data buffers
Returns true if successful
```

<a id="sym-199977"></a>

## FLidarPointCloudOctreeNode::GetNumPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 149 · function

```
uint32 FLidarPointCloudOctreeNode::GetNumPoints() const
```

AST · строки 149–149

```
149 Возвращает NumPoints
```

<a id="sym-199978"></a>

## FLidarPointCloudOctreeNode::GetNumVisiblePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 152 · function

```
uint32 FLidarPointCloudOctreeNode::GetNumVisiblePoints() const
```

AST · строки 152–152

```
152 Возвращает NumVisiblePoints
```

<a id="sym-199979"></a>

## FLidarPointCloudOctreeNode::GetBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 155 · prototype

```
FBox FLidarPointCloudOctreeNode::GetBounds() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199213)

Комментарий исходника

```
Calculates and returns the bounds of this node
```

<a id="sym-199980"></a>

## FLidarPointCloudOctreeNode::GetSphereBounds

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 158 · prototype

```
FSphere FLidarPointCloudOctreeNode::GetSphereBounds() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199214)

Комментарий исходника

```
Calculates and returns the sphere bounds of this node
```

<a id="sym-199981"></a>

## FLidarPointCloudOctreeNode::GetChildNodeAtLocation

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 161 · prototype

```
FLidarPointCloudOctreeNode * FLidarPointCloudOctreeNode::GetChildNodeAtLocation(const uint8 & Location) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199215)

Комментарий исходника

```
Returns a pointer to the node at the given location, or null if one doesn't exist yet.
```

<a id="sym-199982"></a>

## FLidarPointCloudOctreeNode::GetChildrenBitmask

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 163 · prototype

```
uint8 FLidarPointCloudOctreeNode::GetChildrenBitmask() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199216)

<a id="sym-199983"></a>

## FLidarPointCloudOctreeNode::UpdateNumVisiblePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 165 · prototype

```
void FLidarPointCloudOctreeNode::UpdateNumVisiblePoints()
```

[Разбор связанной реализации](symbols-0200.md#sym-199209)

<a id="sym-199984"></a>

## FLidarPointCloudOctreeNode::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 168 · prototype

```
void FLidarPointCloudOctreeNode::InsertPoints(const FLidarPointCloudPoint * Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,const FVector3f & Translation)
```

[Разбор связанной реализации](symbols-0200.md#sym-199217)

Комментарий исходника

```
Attempts to insert given points to this node or passes it to the children, otherwise.
```

<a id="sym-199985"></a>

## FLidarPointCloudOctreeNode::InsertPoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 169 · prototype

```
void FLidarPointCloudOctreeNode::InsertPoints(FLidarPointCloudPoint ** Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,const FVector3f & Translation)
```

[Разбор связанной реализации](symbols-0200.md#sym-199220)

<a id="sym-199986"></a>

## FLidarPointCloudOctreeNode::Empty

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 172 · prototype

```
void FLidarPointCloudOctreeNode::Empty(bool bRecursive=true)
```

[Разбор связанной реализации](symbols-0200.md#sym-199224)

Комментарий исходника

```
Removes all points.
```

<a id="sym-199987"></a>

## FLidarPointCloudOctreeNode::GetMaxDepth

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 175 · prototype

```
uint32 FLidarPointCloudOctreeNode::GetMaxDepth() const
```

[Разбор связанной реализации](symbols-0200.md#sym-199225)

Комментарий исходника

```
Returns the maximum depth of any children of this node .
```

<a id="sym-199988"></a>

## FLidarPointCloudOctreeNode::GetAllocatedSize

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 178 · prototype

```
int64 FLidarPointCloudOctreeNode::GetAllocatedSize(bool bRecursive,bool bIncludeBulkData) const
```

[Разбор связанной реализации](symbols-0200.md#sym-199226)

Комментарий исходника

```
Returns the amount of memory used by this node
```

<a id="sym-199989"></a>

## FLidarPointCloudOctreeNode::HasData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 181 · function

```
bool FLidarPointCloudOctreeNode::HasData() const
```

AST · строки 181–181

```
181 Возвращает bHasData
```

<a id="sym-199990"></a>

## FLidarPointCloudOctreeNode::HasRenderData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 184 · function

```
bool FLidarPointCloudOctreeNode::HasRenderData() const
```

AST · строки 184–184

```
184 Возвращает DataCache.IsValid() || VertexFactory.IsValid()
```

<a id="sym-199991"></a>

## FLidarPointCloudOctreeNode::ReleaseData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 190 · prototype

```
void FLidarPointCloudOctreeNode::ReleaseData(bool bForce=false)
```

[Разбор связанной реализации](symbols-0200.md#sym-199227)

Комментарий исходника

```
Releases the BulkData
If forced, the node will be released even if persistent
```

<a id="sym-199992"></a>

## FLidarPointCloudOctreeNode::ReleaseDataCache

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 193 · prototype

```
void FLidarPointCloudOctreeNode::ReleaseDataCache()
```

[Разбор связанной реализации](symbols-0200.md#sym-199228)

Комментарий исходника

```
Releases and removes the render data cache
```

<a id="sym-199993"></a>

## FLidarPointCloudOctreeNode::AddPointCount

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 196 · prototype

```
void FLidarPointCloudOctreeNode::AddPointCount(int32 PointCount)
```

[Разбор связанной реализации](symbols-0200.md#sym-199230)

Комментарий исходника

```
Convenience function, to add point statistics to the Tree table.
```

<a id="sym-199994"></a>

## FLidarPointCloudOctreeNode::SortVisiblePoints

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 199 · prototype

```
void FLidarPointCloudOctreeNode::SortVisiblePoints()
```

[Разбор связанной реализации](symbols-0200.md#sym-199231)

Комментарий исходника

```
Sorts the points by visibility (visible first) to optimize data processing and rendering
```

<a id="sym-199995"></a>

## FLidarPointCloudOctreeNode::InsertPoints_Internal

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 203 · prototype

```
void FLidarPointCloudOctreeNode::InsertPoints_Internal(T Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,const FVector3f & Translation)
```

[Разбор связанной реализации](symbols-0200.md#sym-199223)

<a id="sym-199996"></a>

## FLidarPointCloudOctreeNode::InsertPoints_Dynamic

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 204 · prototype

```
void FLidarPointCloudOctreeNode::InsertPoints_Dynamic(const FLidarPointCloudPoint * Points,const int64 & Count,const FVector3f & Translation)
```

[Разбор связанной реализации](symbols-0200.md#sym-199218)

<a id="sym-199997"></a>

## FLidarPointCloudOctreeNode::InsertPoints_Static

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 205 · prototype

```
void FLidarPointCloudOctreeNode::InsertPoints_Static(const FLidarPointCloudPoint * Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,const FVector3f & Translation)
```

[Разбор связанной реализации](symbols-0200.md#sym-199219)

<a id="sym-199998"></a>

## FLidarPointCloudOctreeNode::InsertPoints_Dynamic

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 206 · prototype

```
void FLidarPointCloudOctreeNode::InsertPoints_Dynamic(FLidarPointCloudPoint ** Points,const int64 & Count,const FVector3f & Translation)
```

[Разбор связанной реализации](symbols-0200.md#sym-199221)

<a id="sym-199999"></a>

## FLidarPointCloudOctreeNode::InsertPoints_Static

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 207 · prototype

```
void FLidarPointCloudOctreeNode::InsertPoints_Static(FLidarPointCloudPoint ** Points,const int64 & Count,ELidarPointCloudDuplicateHandling DuplicateHandling,const FVector3f & Translation)
```

[Разбор связанной реализации](symbols-0200.md#sym-199222)

<a id="sym-200000"></a>

## FLidarPointCloudOctree::FSharedLODData::FSharedLODData

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/Public/LidarPointCloudOctree.h, строка 232 · function

```
FLidarPointCloudOctree::FSharedLODData::FSharedLODData()
```

AST · строки 232–232

```
232 Пустое тело функции.
```

