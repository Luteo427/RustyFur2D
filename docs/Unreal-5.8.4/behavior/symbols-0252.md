# Записи 251001–252000

[По модулям](README.md) · [Предыдущий том](symbols-0251.md) · [Следующий том](symbols-0253.md)

<a id="sym-251001"></a>

## UGroomToMeshTool::RecalculateMesh

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 243 · function

```
void UGroomToMeshTool::RecalculateMesh()
```

AST · строки 243–283

```
245 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> CurrentResult = UpdateVoxelization();
248 Объявляет — auto SelectValidMesh = [](TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InCurrentMesh, TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InNewMesh) { if (InNewMesh->TriangleCount() > 0) { return InNewMesh; } return InCurrentMesh; };
257 Если (Settings->bApplyMorphology && CurrentResult->TriangleCount() > 0)
259   Записывает в CurrentResult значение SelectValidMesh(CurrentResult, UpdateMorphology(CurrentResult))
262 Если (Settings->bClipToHead && CurrentResult->TriangleCount() > 0)
264   Записывает в CurrentResult значение SelectValidMesh(CurrentResult, UpdateClipMesh(CurrentResult))
267 Если (Settings->bSmooth && CurrentResult->TriangleCount() > 0)
269   Записывает в CurrentResult значение SelectValidMesh(CurrentResult, UpdateSmoothing(CurrentResult))
272 Если (Settings->bSimplify && CurrentResult->TriangleCount() > 0)
274   Записывает в CurrentResult значение SelectValidMesh(CurrentResult, UpdateSimplification(CurrentResult))
277 Если (CurrentResult->TriangleCount() > 0)
279   Записывает в CurrentResult значение SelectValidMesh(CurrentResult, UpdatePostprocessing(CurrentResult))
282 Вызывает UpdatePreview(CurrentResult)
```

<a id="sym-251002"></a>

## UGroomToMeshTool::RecalculateMesh::__anonfa3342781202

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 249 · function

```
UGroomToMeshTool::RecalculateMesh::__anonfa3342781202(TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InCurrentMesh, TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InNewMesh)
```

Лямбда AST · строки 249–255

```
248 Захват лямбды — []
250 Если (InNewMesh->TriangleCount() > 0)
252   Возвращает InNewMesh
254 Возвращает InCurrentMesh
```

<a id="sym-251003"></a>

## ProcessHairCurvePoints

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 292 · function

```
void ProcessHairCurvePoints(AGroomActor * GroomActor,bool bUseGuides,TFunctionRef<void (const TArray<FVector3f> & Positions,const TArray<float> & Radii)> HairCurvePointsFunc)
```

AST · строки 292–331

```
296 Вызывает check(GroomActor->GetGroomComponent())
297 Вызывает check(GroomActor->GetGroomComponent()->GroomAsset)
298 Объявляет — UGroomAsset* Asset = GroomActor->GetGroomComponent()->GroomAsset;
300 Объявляет — int32 NumHairGroups = Asset->GetHairGroupsInfo().Num();
301 Цикл — for (int32 GroupIdx = 0; GroupIdx < NumHairGroups; ++GroupIdx)
303   Объявляет — const FHairGroupInfo& GroupInfo = Asset->GetHairGroupsInfo()[GroupIdx];
304   Объявляет — const FHairGroupPlatformData& GroupData = Asset->GetHairGroupsPlatformData()[GroupIdx];
310   Объявляет — FHairStrandsDatas StrandsData;
311   Объявляет — FHairStrandsDatas GuidesData;
312   Вызывает Asset->GetHairStrandsDatas(GroupIdx, StrandsData, GuidesData)
313   Объявляет — const FHairStrandsDatas& GroupStrandData = (bUseGuides) ? GuidesData : StrandsData;
315   Объявляет — const FHairStrandsPoints& GroupStrandPoints = GroupStrandData.StrandsPoints;
316   Объявляет — const TArray<FVector3f>& Positions = GroupStrandPoints.PointsPosition;
317   Объявляет — const TArray<float>& Radii = GroupStrandPoints.PointsRadius;
319   Вызывает HairCurvePointsFunc(GroupStrandPoints.PointsPosition, GroupStrandPoints.PointsRadius)
```

<a id="sym-251004"></a>

## ProcessHairCurves

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 338 · function

```
void ProcessHairCurves(AGroomActor * GroomActor,bool bUseGuides,TFunctionRef<void (const TArrayView<FVector3f> & Positions,const TArrayView<float> & Radii)> HairCurveFunc)
```

AST · строки 338–401

```
342 Вызывает check(GroomActor->GetGroomComponent())
343 Вызывает check(GroomActor->GetGroomComponent()->GroomAsset)
344 Объявляет — UGroomAsset* Asset = GroomActor->GetGroomComponent()->GroomAsset;
346 Объявляет — int32 NumHairGroups = Asset->GetHairGroupsInfo().Num();
347 Цикл — for (int32 GroupIdx = 0; GroupIdx < NumHairGroups; ++GroupIdx)
349   Объявляет — const FHairGroupInfo& GroupInfo = Asset->GetHairGroupsInfo()[GroupIdx];
350   Объявляет — const FHairGroupPlatformData& GroupData = Asset->GetHairGroupsPlatformData()[GroupIdx];
355   Объявляет — FHairStrandsDatas StrandsData;
356   Объявляет — FHairStrandsDatas GuidesData;
357   Вызывает Asset->GetHairStrandsDatas(GroupIdx, StrandsData, GuidesData)
359   Объявляет — const FHairStrandsDatas& GroupStrandData = (bUseGuides) ? GuidesData : StrandsData;
361   Объявляет — const FHairStrandsPoints& GroupStrandPoints = GroupStrandData.StrandsPoints;
362   Объявляет — const TArray<FVector3f>& Positions = GroupStrandPoints.PointsPosition;
363   Объявляет — const TArray<float>& Radii = GroupStrandPoints.PointsRadius;
365   Объявляет — const FHairStrandsCurves& GroupStrandCurves = GroupStrandData.StrandsCurves;
366   Объявляет — const TArray<uint16>& CurvesCounts = GroupStrandCurves.CurvesCount;
367   Объявляет — const TArray<uint32>& CurvesOffsets = GroupStrandCurves.CurvesOffset;
369   Объявляет — int32 NumCurves = CurvesCounts.Num();
370   Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
372     Объявляет — int32 Count = (int32)CurvesCounts[CurveIndex];
373     Объявляет — int32 Offset = (int32)CurvesOffsets[CurveIndex];
375     Объявляет — TArrayView<FVector3f> CurvePositions = TArrayView<FVector3f>( (FVector3f*)&Positions[Offset], Count );
376     Объявляет — TArrayView<float> CurveRadii = TArrayView<float>((float*)&Radii[Offset], Count);
378     Вызывает HairCurveFunc(CurvePositions, CurveRadii)
```

<a id="sym-251005"></a>

## UGroomToMeshTool::UpdateVoxelization

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 407 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateVoxelization()
```

AST · строки 407–515

```
409 Объявляет — FVoxelizeSettings NewSettings;
410 Записывает в NewSettings.VoxelCount значение Settings->VoxelCount
411 Записывает в NewSettings.BlendPower значение Settings->BlendPower
412 Записывает в NewSettings.RadiusScale значение Settings->RadiusScale
413 Если (CachedVoxelizeSettings == NewSettings)
415   Возвращает CurrentVoxelizeResult
418 Вызывает check(TargetGroom.IsValid())
419 Объявляет — AGroomActor* GroomActor = TargetGroom.Get();
421 Объявляет — TUniquePtr<FDynamicPointSet3d> Points = MakeUnique<FDynamicPointSet3d>();
422 Объявляет — TUniquePtr<FHairPointSetAttributes> PointAttribs = MakeUnique<FHairPointSetAttributes>();
423 Вызывает PointAttribs->Initialize(Points.Get())
424 Вызывает Points->SetExternallyManagedAttributes(PointAttribs.Get())
426 Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
427 Вызывает ProcessHairCurvePoints(GroomActor, true, [&](const TArray<FVector3f>& Positions, const TArray<float>& Radii) { int32 NumPoints = Positions.Num(); for (int32 k = 0; k < NumPoints; ++k) { FVector3d Position(Positions[k]); Bounds.Contain(Position); int32 NewVID = Points->AppendVertex(Position); PointAttribs->Radius->SetNewValue(NewVID, &Radii[k]); } })
444 Объявляет — double BlendPower = NewSettings.BlendPower;
445 Объявляет — int32 TargetVoxelCount = NewSettings.VoxelCount;
446 Объявляет — double MaxRadius = 0.0;
447 Объявляет — double RadiusScale = NewSettings.RadiusScale;
449 Объявляет — TArray<FSkeletalImplicitLine3d> Lines;
451 Вызывает ProcessHairCurves(GroomActor, true, [&](const TArrayView<FVector3f>& Positions, const TArrayView<float>& Radii) { int32 Count = Positions.Num() - 1; for (int32 k = 0; k < Count; ++k) { FSkeletalImplicitLine3d Line; Line.Segment = FSegment3d(FVector3d(Positions[k]), FVector3d(Positions[k + 1])); Line.SetScaleFromRadius(RadiusScale * Radii[k]); Lines.Add(Line); } })
463 Объявляет — TSkeletalRicciNaryBlend3<FSkeletalImplicitLine3d, double> Blend;
464 Записывает в Blend.BlendPower значение BlendPower
465 Вызывает Blend.Children.Reserve(Lines.Num())
466 Цикл — for (int32 k = 0; k < Lines.Num(); k++)
468   Вызывает Blend.Children.Add(&Lines[k])
469   Записывает в MaxRadius значение FMathd::Max(Lines[k].GetRadius(), MaxRadius)
472 Объявляет — FAxisAlignedBox3d UseBounds = Blend.Bounds();
473 Объявляет — FVector3d BoxDims = UseBounds.Diagonal();
474 Объявляет — double MaxDimension = UseBounds.MaxDim();
477 Объявляет — double MeshCellSize = (UseBounds.MaxDim() + 2.0 * MaxRadius) / double(TargetVoxelCount);
480 Объявляет — FMarchingCubes MarchingCubes;
483 Записывает в MarchingCubes.CubeSize значение MeshCellSize
484 Записывает в MarchingCubes.IsoValue значение 0.5f
485 Записывает в MarchingCubes.Bounds значение UseBounds
486 Вызывает MarchingCubes.Bounds.Expand(2.0 * MaxRadius)
488 Записывает в MarchingCubes.RootMode значение ERootfindingModes::LerpSteps
490 Записывает в MarchingCubes.RootModeSteps значение 4
492 Объявляет — TArray<FVector3d> Seeds;
493 Цикл — for (int32 k = 0; k < Lines.Num(); ++k)
495   Вызывает Seeds.Add( Lines[k].Segment.EndPoint() + Lines[k].GetRadius()*Lines[k].Segment.Direction )
496   Вызывает Seeds.Add( Lines[k].Segment.StartPoint() - Lines[k].GetRadius()*Lines[k].Segment.Direction )
499 Записывает в MarchingCubes.Implicit значение [&Blend](const FVector3d& Pt) { return Blend.Value(Pt); }
501 Вызывает MarchingCubes.GenerateContinuation(Seeds)
504 Если (MarchingCubes.Triangles.Num() == 0)
506   Вызывает MarchingCubes.Generate()
510 Записывает в MarchingCubes.Implicit значение nullptr
512 Записывает в CurrentVoxelizeResult значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(&MarchingCubes)
513 Записывает в CachedVoxelizeSettings значение NewSettings
514 Возвращает CurrentVoxelizeResult
```

<a id="sym-251006"></a>

## UGroomToMeshTool::UpdateVoxelization::__anonfa3342781302

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 428 · function

```
UGroomToMeshTool::UpdateVoxelization::__anonfa3342781302(const TArray<FVector3f>& Positions, const TArray<float>& Radii)
```

Лямбда AST · строки 428–437

```
427 Захват лямбды — [&]
429 Объявляет — int32 NumPoints = Positions.Num();
430 Цикл — for (int32 k = 0; k < NumPoints; ++k)
432   Объявляет — FVector3d Position(Positions[k]);
433   Вызывает Bounds.Contain(Position)
434   Объявляет — int32 NewVID = Points->AppendVertex(Position);
435   Вызывает PointAttribs->Radius->SetNewValue(NewVID, &Radii[k])
```

<a id="sym-251007"></a>

## UGroomToMeshTool::UpdateVoxelization::__anonfa3342781402

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 452 · function

```
UGroomToMeshTool::UpdateVoxelization::__anonfa3342781402(const TArrayView<FVector3f>& Positions, const TArrayView<float>& Radii)
```

Лямбда AST · строки 452–461

```
451 Захват лямбды — [&]
453 Объявляет — int32 Count = Positions.Num() - 1;
454 Цикл — for (int32 k = 0; k < Count; ++k)
456   Объявляет — FSkeletalImplicitLine3d Line;
457   Записывает в Line.Segment значение FSegment3d(FVector3d(Positions[k]), FVector3d(Positions[k + 1]))
458   Вызывает Line.SetScaleFromRadius(RadiusScale * Radii[k])
459   Вызывает Lines.Add(Line)
```

<a id="sym-251008"></a>

## UGroomToMeshTool::UpdateVoxelization::__anonfa3342781502

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 499 · function

```
UGroomToMeshTool::UpdateVoxelization::__anonfa3342781502(const FVector3d& Pt)
```

Лямбда AST · строки 499–499

```
499 Захват лямбды — [&Blend]
499 Возвращает Blend.Value(Pt)
```

<a id="sym-251009"></a>

## UGroomToMeshTool::UpdateMorphology

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 520 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateMorphology(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

AST · строки 520–569

```
522 Объявляет — FMorphologySettings NewSettings;
523 Записывает в NewSettings.InputMesh значение InputMesh
524 Записывает в NewSettings.VoxelCount значение Settings->VoxelCount
525 Записывает в NewSettings.OpenDist значение Settings->OpeningDist
526 Записывает в NewSettings.CloseDist значение Settings->ClosingDist
527 Если (CachedMorphologySettings == NewSettings)
529   Возвращает CachedMorphologyResult
532 Записывает в CachedMorphologyResult значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*InputMesh)
534 Если (NewSettings.CloseDist > 0 && CachedMorphologyResult->TriangleCount() > 0)
536   Объявляет — TImplicitMorphology<FDynamicMesh3> ImplicitMorphology;
537   Записывает в ImplicitMorphology.MorphologyOp значение TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Close
538   Записывает в ImplicitMorphology.Source значение CachedMorphologyResult.Get()
539   Объявляет — FDynamicMeshAABBTree3 Spatial(ImplicitMorphology.Source, true);
540   Записывает в ImplicitMorphology.SourceSpatial значение &Spatial
541   Вызывает ImplicitMorphology.SetCellSizesAndDistance(CachedMorphologyResult->GetBounds(true), NewSettings.CloseDist, NewSettings.VoxelCount, NewSettings.VoxelCount)
543   Записывает в CachedMorphologyResult значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(&ImplicitMorphology.Generate())
544   Если (CachedMorphologyResult->TriangleCount() == 0)
546     Записывает в CachedPostprocessResult значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*InputMesh)
551 Если (NewSettings.OpenDist > 0 && CachedMorphologyResult->TriangleCount() > 0)
553   Объявляет — TImplicitMorphology<FDynamicMesh3> ImplicitMorphology;
554   Записывает в ImplicitMorphology.MorphologyOp значение TImplicitMorphology<FDynamicMesh3>::EMorphologyOp::Open
555   Записывает в ImplicitMorphology.Source значение CachedMorphologyResult.Get()
556   Объявляет — FDynamicMeshAABBTree3 Spatial(ImplicitMorphology.Source, true);
557   Записывает в ImplicitMorphology.SourceSpatial значение &Spatial
558   Вызывает ImplicitMorphology.SetCellSizesAndDistance(CachedMorphologyResult->GetBounds(true), NewSettings.OpenDist, NewSettings.VoxelCount, NewSettings.VoxelCount)
560   Записывает в CachedMorphologyResult значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(&ImplicitMorphology.Generate())
561   Если (CachedMorphologyResult->TriangleCount() == 0)
563     Записывает в CachedPostprocessResult значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*InputMesh)
567 Записывает в CachedMorphologySettings значение NewSettings
568 Возвращает CachedMorphologyResult
```

<a id="sym-251010"></a>

## FTargetSpace::FTargetSpace

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 594 · function

```
FTargetSpace::FTargetSpace()
```

AST · строки 594–594

```
594 Пустое тело функции.
```

<a id="sym-251011"></a>

## FTargetSpace::FTargetSpace

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 596 · function

```
FTargetSpace::FTargetSpace(AActor * TargetActorIn)
```

AST · строки 596–600

```
598 Записывает в TargetSpace значение ETargetSpaceType::Actor
599 Записывает в TargetActor значение TargetActorIn
```

<a id="sym-251012"></a>

## FTargetSpace::FTargetSpace

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 602 · function

```
FTargetSpace::FTargetSpace(USceneComponent * TargetComponentIn)
```

AST · строки 602–606

```
604 Записывает в TargetSpace значение ETargetSpaceType::Component
605 Записывает в TargetComponent значение TargetComponentIn
```

<a id="sym-251013"></a>

## FTargetSpace::FTargetSpace

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 608 · function

```
FTargetSpace::FTargetSpace(const FFrame3d & FrameIn)
```

AST · строки 608–612

```
610 Записывает в TargetSpace значение ETargetSpaceType::Frame
611 Записывает в TargetFrame значение FrameIn
```

<a id="sym-251014"></a>

## FTargetSpace::FTargetSpace

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 614 · function

```
FTargetSpace::FTargetSpace(const FTransformSRT3d & TransformIn)
```

AST · строки 614–618

```
616 Записывает в TargetSpace значение ETargetSpaceType::Transform
617 Записывает в TargetTransform значение TransformIn
```

<a id="sym-251015"></a>

## FTargetSpace::World

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 620 · function

```
FTargetSpace FTargetSpace::World()
```

AST · строки 620–625

```
622 Объявляет — FTargetSpace Space;
623 Записывает в Space.TargetSpace значение ETargetSpaceType::World
624 Возвращает Space
```

<a id="sym-251016"></a>

## TransformToSpace

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 631 · function

```
void TransformToSpace(FDynamicMesh3 * Mesh,UPrimitiveComponent * SourceComponent,const FTargetSpace & TargetSpace)
```

AST · строки 631–669

```
637 Объявляет — FTransformSRT3d ToWorld(SourceComponent->GetComponentTransform());
638 Вызывает MeshTransforms::ApplyTransform(*Mesh, ToWorld)
640 Если (TargetSpace.TargetSpace == ETargetSpaceType::Actor)
642   Вызывает check(TargetSpace.TargetActor)
643   Объявляет — FTransformSRT3d ActorTransform(TargetSpace.TargetActor->GetActorTransform());
644   Вызывает MeshTransforms::ApplyTransformInverse(*Mesh, ActorTransform)
647 Иначе
647   Если (TargetSpace.TargetSpace == ETargetSpaceType::Component)
649     Вызывает check(TargetSpace.TargetComponent)
650     Объявляет — FTransformSRT3d ComponentTransform(TargetSpace.TargetComponent->GetComponentTransform());
651     Вызывает MeshTransforms::ApplyTransformInverse(*Mesh, ComponentTransform)
653   Иначе
653     Если (TargetSpace.TargetSpace == ETargetSpaceType::Frame)
655       Вызывает MeshTransforms::WorldToFrameCoords(*Mesh, TargetSpace.TargetFrame)
657     Иначе
657       Если (TargetSpace.TargetSpace == ETargetSpaceType::Transform)
659         Вызывает MeshTransforms::ApplyTransform(*Mesh, TargetSpace.TargetTransform)
661       Иначе
661         Если (TargetSpace.TargetSpace == ETargetSpaceType::World)
665         Иначе
667           Вызывает check(false)
```

<a id="sym-251017"></a>

## ExtractStaticMesh

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 674 · function

```
bool ExtractStaticMesh(UPrimitiveComponent * Component,int32 LODIndex,const FTargetSpace & TargetSpace,FDynamicMesh3 & OutputMesh,bool bWantAttributes=true)
```

AST · строки 674–705

```
676 Если (ensure(Component) == false)
676   Возвращает false
678 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component);
679 Если (StaticMeshComponent)
681   Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
682   Если (ensure(StaticMesh))
684     Объявляет — const FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LODIndex);
685     Если (ensure(MeshDescription))
687       Объявляет — FMeshDescriptionToDynamicMesh Converter;
688       Записывает в Converter.bCalculateMaps значение false
689       Записывает в Converter.bDisableAttributes значение (bWantAttributes == false)
690       Записывает в Converter.bEnableOutputGroups значение bWantAttributes
692       Вызывает OutputMesh.Clear()
693       Вызывает Converter.Convert(MeshDescription, OutputMesh)
695       Вызывает TransformToSpace(&OutputMesh, StaticMeshComponent, TargetSpace)
697       Возвращает true
700   Возвращает false
703 Вызывает ensure(false)
704 Возвращает false
```

<a id="sym-251018"></a>

## ExtractStaticMesh

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 709 · function

```
bool ExtractStaticMesh(AActor * Actor,int32 LODIndex,const FTargetSpace & TargetSpace,FDynamicMesh3 & OutputMesh,bool bWantAttributes=true)
```

AST · строки 709–720

```
711 Если (ensure(Actor) == false)
711   Возвращает false
713 Объявляет — AStaticMeshActor* StaticMeshActor = Cast<AStaticMeshActor>(Actor);
714 Если (StaticMeshActor)
716   Возвращает ExtractStaticMesh(StaticMeshActor->GetStaticMeshComponent(), LODIndex, TargetSpace, OutputMesh, bWantAttributes)
719 Возвращает false
```

<a id="sym-251019"></a>

## FLoopProcessor::FLoopProcessor

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 739 · function

```
FLoopProcessor::FLoopProcessor()
```

AST · строки 739–741

```
740 Пустое тело функции.
```

<a id="sym-251020"></a>

## FLoopProcessor::FLoopProcessor

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 743 · function

```
FLoopProcessor::FLoopProcessor(FDynamicMesh3 * MeshIn,const FEdgeLoop & LoopIn)
```

Передаёт управление Initialize с аргументами MeshIn, LoopIn. Сам вызов записан как отдельная инструкция.

AST · строки 743–746

```
745 Вызывает Initialize(MeshIn, LoopIn)
```

<a id="sym-251021"></a>

## FLoopProcessor::Initialize

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 748 · function

```
void FLoopProcessor::Initialize(FDynamicMesh3 * MeshIn,const FEdgeLoop & LoopIn)
```

AST · строки 748–753

```
750 Записывает в Mesh значение MeshIn
751 Записывает в InitialLoop значение LoopIn
752 Записывает в CurrentLoop значение InitialLoop
```

<a id="sym-251022"></a>

## FLoopProcessor::ApplyPasses

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 756 · function

```
void FLoopProcessor::ApplyPasses(int32 NumPasses,TFunctionRef<FVector3d (int32,const FVector3d &)> UpdatePositionFunc)
```

AST · строки 756–762

```
758 Цикл — for (int32 k = 0; k < NumPasses; ++k)
760   Вызывает ApplyPass(UpdatePositionFunc)
```

<a id="sym-251023"></a>

## FLoopProcessor::ApplyPass

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 765 · function

```
void FLoopProcessor::ApplyPass(TFunctionRef<FVector3d (int32,const FVector3d &)> UpdatePositionFunc)
```

AST · строки 765–797

```
767 Объявляет — int32 NumV = CurrentLoop.GetVertexCount();
768 Вызывает PassBuffer.SetNumUninitialized(NumV)
770 Цикл — for (int32 k = 0; k < NumV; ++k)
772   Объявляет — int32 NextK = (k + 1) % NumV;
773   Объявляет — int32 PrevK = (k == 0) ? (NumV-1) : (k-1);
775   Объявляет — int32 vid = CurrentLoop.Vertices[k];
776   Объявляет — FVector3d Pos = Mesh->GetVertex(vid);
777   Объявляет — FVector3d NextPos = Mesh->GetVertex(CurrentLoop.Vertices[NextK]);
778   Объявляет — FVector3d PrevPos = Mesh->GetVertex(CurrentLoop.Vertices[PrevK]);
780   Если (bApplySmoothingPerPass)
782     Объявляет — FVector3d Centroid = (NextPos + PrevPos) * 0.5;
783     Записывает в Pos значение UE::Geometry::Lerp(Pos, Centroid, SmoothingAlpha)
786   Записывает в Pos значение UpdatePositionFunc(vid, Pos)
788   Записывает в PassBuffer[k] значение Pos
791 Цикл — for (int32 k = 0; k < NumV; ++k)
793   Объявляет — FVector3d NewPos = PassBuffer[k];
794   Объявляет — int32 vid = CurrentLoop.Vertices[k];
795   Вызывает Mesh->SetVertex(vid, NewPos)
```

<a id="sym-251024"></a>

## UGroomToMeshTool::UpdateClipMesh

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 806 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateClipMesh(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

AST · строки 806–874

```
808 Объявляет — FClipMeshSettings NewSettings;
809 Записывает в NewSettings.InputMesh значение InputMesh
810 Записывает в NewSettings.ClipSource значение Settings->ClipMeshActor.Get()
811 Если (CachedClipMeshSettings == NewSettings)
813   Возвращает CachedClipMeshResult
816 Записывает в CachedClipMeshResult значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*InputMesh)
817 Объявляет — FDynamicMesh3* EditMesh = CachedClipMeshResult.Get();
820 Объявляет — double AvgEdgeLen = TMeshQueries<FDynamicMesh3>::AverageEdgeLength(*EditMesh);
821 Объявляет — FQEMSimplification Simplifier(EditMesh);
822 Вызывает Simplifier.SimplifyToEdgeLength(AvgEdgeLen * 0.75)
825 Если (NewSettings.ClipSource != nullptr)
827   Объявляет — FDynamicMesh3 ClipMesh;
828   Если (ExtractStaticMesh(NewSettings.ClipSource, 0, FTargetSpace(TargetGroom.Get()), ClipMesh, false))
830     Объявляет — FDynamicMeshAABBTree3 BVTree(&ClipMesh, true);
831     Объявляет — TFastWindingTree<FDynamicMesh3> WindingTree(&BVTree);
833     Объявляет — FMeshVertexSelection SelectedVerts(EditMesh);
834     Вызывает SelectedVerts.SelectByPosition([&](const FVector3d& Position) { return WindingTree.IsInside(Position); })
836     Объявляет — FMeshFaceSelection SelectedFaces(EditMesh, SelectedVerts, 1);
838     Вызывает SelectedFaces.LocalOptimize(true, true)
840     Объявляет — FDynamicMeshEditor Editor(EditMesh);
841     Вызывает Editor.RemoveTriangles(SelectedFaces.AsArray(), true)
843     Объявляет — FMeshBoundaryLoops BoundaryLoops(EditMesh, true);
844     Перебор — for (FEdgeLoop& Loop : BoundaryLoops.Loops)
846       Объявляет — double ProjectionSpeed = 0.3;
847       Объявляет — double TuneSpeed = 0.9;
848       Объявляет — double SmoothSpeed = 0.25;
850       Объявляет — FLoopProcessor Processor(EditMesh, Loop);
851       Записывает в Processor.bApplySmoothingPerPass значение true
852       Записывает в Processor.SmoothingAlpha значение SmoothSpeed
853       Вызывает Processor.ApplyPasses(10, [&](int32 vid, const FVector3d& Pos) { FVector3d NearestPos = BVTree.FindNearestPoint(EditMesh->GetVertex(vid)); return UE::Geometry::Lerp(Pos, NearestPos, ProjectionSpeed); })
859       Вызывает Processor.ApplyPasses(10, [&](int32 vid, const FVector3d& Pos) { FVector3d NearestPos = BVTree.FindNearestPoint(EditMesh->GetVertex(vid)); return UE::Geometry::Lerp(Pos, NearestPos, TuneSpeed); })
871 Вызывает CachedClipMeshResult->CompactInPlace()
872 Записывает в CachedClipMeshSettings значение NewSettings
873 Возвращает CachedClipMeshResult
```

<a id="sym-251025"></a>

## UGroomToMeshTool::UpdateClipMesh::__anonfa3342781602

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 834 · function

```
UGroomToMeshTool::UpdateClipMesh::__anonfa3342781602(const FVector3d& Position)
```

Лямбда AST · строки 834–834

```
834 Захват лямбды — [&]
834 Возвращает WindingTree.IsInside(Position)
```

<a id="sym-251026"></a>

## UGroomToMeshTool::UpdateClipMesh::__anonfa3342781702

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 854 · function

```
UGroomToMeshTool::UpdateClipMesh::__anonfa3342781702(int32 vid, const FVector3d& Pos)
```

Лямбда AST · строки 854–857

```
853 Захват лямбды — [&]
855 Объявляет — FVector3d NearestPos = BVTree.FindNearestPoint(EditMesh->GetVertex(vid));
856 Возвращает UE::Geometry::Lerp(Pos, NearestPos, ProjectionSpeed)
```

<a id="sym-251027"></a>

## UGroomToMeshTool::UpdateClipMesh::__anonfa3342781802

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 860 · function

```
UGroomToMeshTool::UpdateClipMesh::__anonfa3342781802(int32 vid, const FVector3d& Pos)
```

Лямбда AST · строки 860–863

```
859 Захват лямбды — [&]
861 Объявляет — FVector3d NearestPos = BVTree.FindNearestPoint(EditMesh->GetVertex(vid));
862 Возвращает UE::Geometry::Lerp(Pos, NearestPos, TuneSpeed)
```

<a id="sym-251028"></a>

## UGroomToMeshTool::UpdateSmoothing

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 878 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateSmoothing(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

AST · строки 878–943

```
880 Объявляет — FSmoothingSettings NewSettings;
881 Записывает в NewSettings.InputMesh значение InputMesh
882 Записывает в NewSettings.Smoothness значение Settings->Smoothness
883 Записывает в NewSettings.VolumeCorrection значение Settings->VolumeCorrection
884 Если (CachedSmoothSettings == NewSettings)
886   Возвращает CachedSmoothResult
889 Записывает в CachedSmoothResult значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*InputMesh)
891 Если (NewSettings.Smoothness > 0)
893   Объявляет — TSharedPtr<FMeshNormals> VtxNormals = MakeShared<FMeshNormals>(InputMesh.Get());
894   Если (NewSettings.VolumeCorrection != 0)
896     Вызывает VtxNormals->ComputeVertexNormals()
899   Объявляет — FDynamicMesh3* EditMesh = CachedSmoothResult.Get();
903   Объявляет — FVector2d VolArea = TMeshQueries<FDynamicMesh3>::GetVolumeArea(*EditMesh);
904   Объявляет — double UnitScalingMeasure = FMathd::Max(0.01, FMathd::Sqrt(VolArea.Y / 6.0));
905   Объявляет — FAxisAlignedBox3d Bounds = InputMesh->GetBounds(true);
906   Объявляет — FVector3d SrcTranslate = Bounds.Center();
907   Вызывает MeshTransforms::Translate(*EditMesh, -SrcTranslate)
908   Объявляет — double SrcScale = UnitScalingMeasure;
909   Вызывает MeshTransforms::Scale(*EditMesh, (1.0 / SrcScale) * FVector3d::One(), FVector3d::Zero())
911   Объявляет — FSmoothingOpBase::FOptions Options;
912   Записывает в Options.BaseNormals значение VtxNormals
913   Записывает в Options.SmoothAlpha значение NewSettings.Smoothness
914   Записывает в Options.BoundarySmoothAlpha значение 0.0
915   Объявляет — double NonlinearT = FMathd::Pow(NewSettings.Smoothness, 2.0);
917   Объявляет — double ScaledPower = (NonlinearT / 50.0) * EditMesh->VertexCount();
918   Записывает в Options.SmoothPower значение ScaledPower
919   Записывает в Options.bUniform значение false
920   Записывает в Options.bUseImplicit значение true
921   Записывает в Options.NormalOffset значение NewSettings.VolumeCorrection / 10.0
928   Объявляет — TUniquePtr<FCotanSmoothingOp> MeshOp = MakeUnique<FCotanSmoothingOp>(EditMesh, Options);
929   Вызывает MeshOp->CalculateResult(nullptr)
931   Объявляет — TUniquePtr<FDynamicMesh3> NewMesh = MeshOp->ExtractResult();
934   Вызывает MeshTransforms::Scale(*NewMesh, FVector3d(SrcScale, SrcScale, SrcScale), FVector3d::Zero())
935   Вызывает MeshTransforms::Translate(*NewMesh, SrcTranslate)
937   Записывает в CachedSmoothResult значение TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe>(NewMesh.Release())
941 Записывает в CachedSmoothSettings значение NewSettings
942 Возвращает CachedSmoothResult
```

<a id="sym-251029"></a>

## UGroomToMeshTool::UpdateSimplification

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 949 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateSimplification(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

AST · строки 949–967

```
951 Объявляет — FSimplifySettings NewSettings;
952 Записывает в NewSettings.InputMesh значение InputMesh
953 Записывает в NewSettings.TargetCount значение Settings->VertexCount
954 Если (CachedSimplifySettings == NewSettings)
956   Возвращает CachedSimplifyResult
959 Записывает в CachedSimplifyResult значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*InputMesh)
961 Объявляет — FQEMSimplification Simplifier(CachedSimplifyResult.Get());
962 Вызывает Simplifier.SimplifyToVertexCount(NewSettings.TargetCount)
963 Вызывает CachedSimplifyResult->CompactInPlace()
965 Записывает в CachedSimplifySettings значение NewSettings
966 Возвращает CachedSimplifyResult
```

<a id="sym-251030"></a>

## UGroomToMeshTool::UpdatePostprocessing

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 971 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdatePostprocessing(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

AST · строки 971–989

```
973 Объявляет — FPostprocessSettings NewSettings;
974 Записывает в NewSettings.InputMesh значение InputMesh
975 Записывает в NewSettings.UVGenMode значение Settings->UVMode
976 Если (CachedPostprocessSettings == NewSettings)
978   Возвращает CachedPostprocessResult
981 Записывает в CachedPostprocessResult значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*InputMesh)
983 Вызывает FMeshNormals::InitializeMeshToPerTriangleNormals(CachedPostprocessResult.Get())
985 Записывает в CachedPostprocessResult значение UpdateUVs(CachedPostprocessResult, NewSettings.UVGenMode)
987 Записывает в CachedPostprocessSettings значение NewSettings
988 Возвращает CachedPostprocessResult
```

<a id="sym-251031"></a>

## PartitionIndices

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 995 · function

```
void PartitionIndices(EnumerableType Enumerable,TFunctionRef<FVector3d (int32)> GetPositionForIndexFunc,FLine3d Line,FInterval1d CenterRange,TArray<int32> & BelowOut,TArray<int32> & CenterOut,TArray<int32> & AboveOut)
```

AST · строки 995–1017

```
1000 Перебор — for (int32 vid : Enumerable)
1002   Объявляет — FVector3d Position = GetPositionForIndexFunc(vid);
1003   Объявляет — double T = Line.Project(Position);
1004   Если (CenterRange.Contains(T))
1006     Вызывает CenterOut.Add(vid)
1008   Иначе
1008     Если (T < CenterRange.Min)
1010       Вызывает BelowOut.Add(vid)
1012     Иначе
1014       Вызывает AboveOut.Add(vid)
```

<a id="sym-251032"></a>

## UGroomToMeshTool::UpdateUVs

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1021 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateUVs(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh,EGroomToMeshUVMode UVMode)
```

AST · строки 1021–1067

```
1023 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> Result;
1025 Если (InputMesh->IsClosed())
1027   Записывает в Result значение UpdateUVs_ExpMapPlaneSplits(InputMesh, true)
1028   Возвращает Result
1031 Выбор ветви — switch (UVMode)
1033   Ветка default
1034   Ветка EGroomToMeshUVMode::PlanarSplitting
1035     Записывает в Result значение UpdateUVs_ExpMapPlaneSplits(InputMesh, false)
1036     Выходит из ближайшего цикла или switch — break;
1037   Ветка EGroomToMeshUVMode::MinimalConformal
1038     Записывает в Result значение UpdateUVs_MinimalConformal(InputMesh)
1039     Выходит из ближайшего цикла или switch — break;
1040   Ветка EGroomToMeshUVMode::PlanarSplitConformal
1041     Записывает в Result значение UpdateUVs_ExpMapPlaneSplits(InputMesh, true)
1042     Выходит из ближайшего цикла или switch — break;
1046 Объявляет — bool bAllUVsValid = true;
1047 Объявляет — auto AttribSet = Result->Attributes()->PrimaryUV();
1048 Перебор — for (int32 TriangleID : Result->TriangleIndicesItr())
1050   Записывает в bAllUVsValid значение bAllUVsValid && AttribSet->IsSetTriangle(TriangleID)
1052 Если (!bAllUVsValid)
1054   Возвращает Result
1058 Объявляет — FUVLayoutOp UVLayout;
1059 Записывает в UVLayout.OriginalMesh значение Result
1060 Записывает в UVLayout.UVLayoutMode значение EUVLayoutOpLayoutModes::RepackToUnitRect
1061 Записывает в UVLayout.TextureResolution значение 64
1062 Записывает в UVLayout.UVScaleFactor значение 1.0
1063 Вызывает UVLayout.CalculateResult(nullptr)
1064 Записывает в *Result значение MoveTemp(*UVLayout.ExtractResult())
1066 Возвращает Result
```

<a id="sym-251033"></a>

## GenerateUVTiling

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1071 · function

```
void GenerateUVTiling(int32 NumTiles,TArray<FAxisAlignedBox2d> & BoxesOut,double UVSpaceGutterWidth)
```

AST · строки 1071–1102

```
1073 Если (NumTiles == 1)
1075   Объявляет — FAxisAlignedBox2d FullBox(FVector2d::Zero(), FVector2d::One());
1076   Вызывает FullBox.Expand(-UVSpaceGutterWidth)
1077   Вызывает BoxesOut.Add(FullBox)
1078   Завершает вызов без значения
1081 Объявляет — int32 Columns = (int)FMathd::Ceil(FMathd::Sqrt((double)NumTiles));
1082 Объявляет — int32 Rows = Columns;
1084 Объявляет — double W = 1.0 / (double)Columns;
1086 Цикл — for (int32 ri = 0; ri < Rows; ++ri)
1088   Объявляет — double y = (double)ri * W;
1089   Цикл — for (int32 ci = 0; ci < Columns; ++ci)
1091     Объявляет — double x = (double)ci * W;
1093     Объявляет — FAxisAlignedBox2d Box(FVector2d(x, y), FVector2d(x + W, y + W));
1094     Вызывает Box.Expand(-UVSpaceGutterWidth)
1095     Вызывает BoxesOut.Add(Box)
1096     Если (BoxesOut.Num() == NumTiles)
1098       Завершает вызов без значения
```

<a id="sym-251034"></a>

## UGroomToMeshTool::UpdateUVs_MinimalConformal

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1106 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateUVs_MinimalConformal(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

AST · строки 1106–1138

```
1108 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> Result = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*InputMesh);
1109 Объявляет — FDynamicMesh3* EditMesh = Result.Get();
1111 Объявляет — FDynamicMeshUVEditor UVEditor(EditMesh, 0, true);
1113 Объявляет — FMeshConnectedComponents MeshComponents(EditMesh);
1114 Вызывает MeshComponents.FindConnectedTriangles()
1115 Объявляет — TArray<FAxisAlignedBox2d> TilingBoxes;
1116 Вызывает GenerateUVTiling(MeshComponents.Num(), TilingBoxes, 0.01)
1117 Цикл — for (int32 k = 0; k < MeshComponents.Num(); ++k)
1119   Объявляет — FMeshConnectedComponents::FComponent& Component = MeshComponents.GetComponent(k);
1120   Объявляет — FUVEditResult EditResult;
1121   Вызывает check(Component.Indices.Num() > 1)
1122   Если ( UVEditor.SetTriangleUVsFromFreeBoundaryConformal(Component.Indices, &EditResult) == false )
1125     Записывает в EditResult значение FUVEditResult()
1126     Если ( UVEditor.SetTriangleUVsFromExpMap(Component.Indices) == false )
1129       Вызывает UVEditor.SetTriangleUVsFromProjection(Component.Indices, FFrame3d())
1137 Возвращает Result
```

<a id="sym-251035"></a>

## UGroomToMeshTool::UpdateUVs_ExpMapPlaneSplits

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1143 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateUVs_ExpMapPlaneSplits(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh,bool bRecalcAsConformal)
```

AST · строки 1143–1274

```
1145 Объявляет — int32 SplitAxisIndex1 = 0;
1146 Объявляет — int32 SplitAxisIndex2 = 1;
1147 Объявляет — double MiddleFraction1 = 0.6;
1148 Объявляет — double MiddleFraction2 = 0.6;
1150 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> Result = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*InputMesh);
1151 Объявляет — FDynamicMesh3* EditMesh = Result.Get();
1153 Объявляет — FDynamicMeshAABBTree3 BVTree(EditMesh, true);
1155 Объявляет — FAxisAlignedBox3d Bounds = EditMesh->GetBounds(true);
1156 Объявляет — FVector3d Center = Bounds.Center();
1157 Объявляет — FVector3d Extents = Bounds.Extents();
1161 Объявляет — FVector3d SplitAxis1 = FVector3d::Zero();
1162 Записывает в SplitAxis1[SplitAxisIndex1] значение 1.0
1163 Объявляет — FInterval1d AxisInterval1(-Extents[SplitAxisIndex1]*MiddleFraction1, Extents[SplitAxisIndex1]*MiddleFraction1);
1165 Объявляет — TArray<int32> LeftT, RightT, MiddleT;
1166 Вызывает PartitionIndices(EditMesh->TriangleIndicesItr(), [&](int32 tid) { return EditMesh->GetTriCentroid(tid); }, FLine3d(Center, SplitAxis1), AxisInterval1, LeftT, MiddleT, RightT)
1169 Объявляет — int32 LeftGID = EditMesh->AllocateTriangleGroup();
1170 Объявляет — int32 RightGID = EditMesh->AllocateTriangleGroup();
1172 Объявляет — FMeshFaceSelection MiddleFaces(EditMesh);
1173 Вызывает MiddleFaces.Select(MiddleT)
1174 Вызывает MiddleFaces.LocalOptimize(true, true)
1176 Объявляет — FMeshFaceSelection LeftFaces(EditMesh);
1177 Вызывает LeftFaces.Select(LeftT)
1178 Вызывает LeftFaces.ExpandToOneRingNeighbours()
1179 Вызывает LeftFaces.ExpandToOneRingNeighbours()
1180 Вызывает LeftFaces.Deselect(MiddleFaces)
1181 Перебор — for (int32 tid : LeftFaces)
1183   Вызывает EditMesh->SetTriangleGroup(tid, LeftGID)
1186 Объявляет — FMeshFaceSelection RightFaces(EditMesh);
1187 Вызывает RightFaces.Select(RightT)
1188 Вызывает RightFaces.ExpandToOneRingNeighbours()
1189 Вызывает RightFaces.ExpandToOneRingNeighbours()
1190 Вызывает RightFaces.Deselect(MiddleFaces)
1191 Перебор — for (int32 tid : RightFaces)
1193   Вызывает EditMesh->SetTriangleGroup(tid, RightGID)
1199 Объявляет — FVector3d SplitAxis2 = FVector3d::Zero();
1200 Записывает в SplitAxis2[SplitAxisIndex2] значение 1.0
1201 Объявляет — FInterval1d AxisInterval2(-Extents[SplitAxisIndex2] * MiddleFraction2, Extents[SplitAxisIndex2] * MiddleFraction2);
1203 Вызывает MiddleT.Reset()
1204 Объявляет — TArray<int32> FrontT, BackT;
1205 Вызывает PartitionIndices(MiddleFaces, [&](int32 tid) { return EditMesh->GetTriCentroid(tid); }, FLine3d(Center, SplitAxis2), AxisInterval2, FrontT, MiddleT, BackT)
1208 Объявляет — int32 FrontGID = EditMesh->AllocateTriangleGroup();
1209 Объявляет — int32 MiddleGID = EditMesh->AllocateTriangleGroup();
1210 Объявляет — int32 BackGID = EditMesh->AllocateTriangleGroup();
1212 Записывает в MiddleFaces значение FMeshFaceSelection(EditMesh)
1213 Вызывает MiddleFaces.Select(MiddleT)
1214 Вызывает MiddleFaces.LocalOptimize(true, true)
1215 Перебор — for (int32 tid : MiddleFaces)
1217   Вызывает EditMesh->SetTriangleGroup(tid, MiddleGID)
1220 Объявляет — FMeshFaceSelection FrontFaces(EditMesh);
1221 Вызывает FrontFaces.Select(FrontT)
1222 Вызывает FrontFaces.ExpandToOneRingNeighbours()
1223 Вызывает FrontFaces.ExpandToOneRingNeighbours()
1224 Вызывает FrontFaces.Deselect(MiddleFaces)
1225 Перебор — for (int32 tid : FrontFaces)
1227   Вызывает EditMesh->SetTriangleGroup(tid, FrontGID)
1230 Объявляет — FMeshFaceSelection BackFaces(EditMesh);
1231 Вызывает BackFaces.Select(BackT)
1232 Вызывает BackFaces.ExpandToOneRingNeighbours()
1233 Вызывает BackFaces.ExpandToOneRingNeighbours()
1234 Вызывает BackFaces.Deselect(MiddleFaces)
1235 Перебор — for (int32 tid : BackFaces)
1237   Вызывает EditMesh->SetTriangleGroup(tid, BackGID)
1243 Объявляет — FDynamicMeshUVEditor UVEditor(EditMesh, 0, true);
1245 Объявляет — FMeshConnectedComponents GroupComponents(EditMesh);
1246 Вызывает GroupComponents.FindConnectedTriangles([EditMesh](int32 Triangle0, int32 Triangle1) { return EditMesh->GetTriangleGroup(Triangle0) == EditMesh->GetTriangleGroup(Triangle1); })
1250 Объявляет — TArray<FAxisAlignedBox2d> TilingBoxes;
1251 Вызывает GenerateUVTiling(GroupComponents.Num(), TilingBoxes, 0.01)
1252 Цикл — for ( int32 k = 0; k < GroupComponents.Num(); ++k )
1254   Объявляет — FMeshConnectedComponents::FComponent& Component = GroupComponents.GetComponent(k);
1255   Если (bRecalcAsConformal && Component.Indices.Num() > 1)
1257     Если (UVEditor.SetTriangleUVsFromFreeBoundaryConformal(Component.Indices) == false)
1260       Если (UVEditor.SetTriangleUVsFromExpMap(Component.Indices) == false)
1263         Вызывает UVEditor.SetTriangleUVsFromProjection(Component.Indices, FFrame3d())
1267   Иначе
1269     Вызывает UVEditor.SetTriangleUVsFromExpMap(Component.Indices)
1273 Возвращает Result
```

<a id="sym-251036"></a>

## UGroomToMeshTool::UpdateUVs_ExpMapPlaneSplits::__anonfa3342781902

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1166 · function

```
UGroomToMeshTool::UpdateUVs_ExpMapPlaneSplits::__anonfa3342781902(int32 tid)
```

Лямбда AST · строки 1166–1166

```
1166 Захват лямбды — [&]
1166 Возвращает EditMesh->GetTriCentroid(tid)
```

<a id="sym-251037"></a>

## UGroomToMeshTool::UpdateUVs_ExpMapPlaneSplits::__anonfa3342781a02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1205 · function

```
UGroomToMeshTool::UpdateUVs_ExpMapPlaneSplits::__anonfa3342781a02(int32 tid)
```

Лямбда AST · строки 1205–1205

```
1205 Захват лямбды — [&]
1205 Возвращает EditMesh->GetTriCentroid(tid)
```

<a id="sym-251038"></a>

## UGroomToMeshTool::UpdateUVs_ExpMapPlaneSplits::__anonfa3342781b02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1246 · function

```
UGroomToMeshTool::UpdateUVs_ExpMapPlaneSplits::__anonfa3342781b02(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 1246–1248

```
1246 Захват лямбды — [EditMesh]
1247 Возвращает EditMesh->GetTriangleGroup(Triangle0) == EditMesh->GetTriangleGroup(Triangle1)
```

<a id="sym-251039"></a>

## UGroomToMeshTool::UpdateLineSet

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1278 · function

```
void UGroomToMeshTool::UpdateLineSet()
```

AST · строки 1278–1301

```
1280 Объявляет — FString GuideCurvesName = TEXT("HAIRSTRANDS_CURVES");
1281 Если (Settings->bShowGuides)
1283   Вызывает check(TargetGroom.IsValid())
1284   Объявляет — AGroomActor* GroomActor = TargetGroom.Get();
1285   Вызывает PreviewGeom->CreateOrUpdateLineSet(GuideCurvesName, 1, [&](int32 CurveIndex, TArray<FRenderableLine>& LinesOut) { ProcessHairCurves(GroomActor, true, [&](const TArrayView<FVector3f>& Positions, const TArrayView<float>& Radii) { int32 Count = Positions.Num() - 1; for (int32 k = 0; k < Count; ++k) { LinesOut.Add(FRenderableLine((FVector)Positions[k], (FVector)Positions[k + 1], FColor::Red, 0.1f)); } }); })
1297 Иначе
1299   Вызывает PreviewGeom->RemoveLineSet(GuideCurvesName)
```

<a id="sym-251040"></a>

## UGroomToMeshTool::UpdateLineSet::__anonfa3342781c02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1286 · function

```
UGroomToMeshTool::UpdateLineSet::__anonfa3342781c02(int32 CurveIndex, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 1286–1295

```
1285 Захват лямбды — [&]
1287 Вызывает ProcessHairCurves(GroomActor, true, [&](const TArrayView<FVector3f>& Positions, const TArrayView<float>& Radii) { int32 Count = Positions.Num() - 1; for (int32 k = 0; k < Count; ++k) { LinesOut.Add(FRenderableLine((FVector)Positions[k], (FVector)Positions[k + 1], FColor::Red, 0.1f)); } })
```

<a id="sym-251041"></a>

## UGroomToMeshTool::UpdateLineSet::__anonfa3342781c02::__anonfa3342781d02

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1288 · function

```
UGroomToMeshTool::UpdateLineSet::__anonfa3342781c02::__anonfa3342781d02(const TArrayView<FVector3f>& Positions, const TArrayView<float>& Radii)
```

Лямбда AST · строки 1288–1294

```
1287 Захват лямбды — [&]
1289 Объявляет — int32 Count = Positions.Num() - 1;
1290 Цикл — for (int32 k = 0; k < Count; ++k)
1292   Вызывает LinesOut.Add(FRenderableLine((FVector)Positions[k], (FVector)Positions[k + 1], FColor::Red, 0.1f))
```

<a id="sym-251042"></a>

## UGroomToMeshTool::UpdatePreview

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/GroomToMeshTool.cpp, строка 1306 · function

```
void UGroomToMeshTool::UpdatePreview(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> ResultMesh)
```

AST · строки 1306–1336

```
1308 Записывает в CurrentMesh значение FDynamicMesh3(*ResultMesh)
1311 Если (CurrentMesh.TriangleCount() == 0)
1313   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("NoTrianglesWarning", "The Output Mesh does not contain any triangles with the current settings"), EToolMessageLevel::UserWarning)
1314   Вызывает PreviewMesh->UpdatePreview(&CurrentMesh)
1316 Иначе
1318   Вызывает GetToolManager()->DisplayMessage({}, EToolMessageLevel::UserWarning)
1320   Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(CurrentMesh.Attributes()->PrimaryNormals(), false)
1322   Если (Settings->bShowSideBySide)
1324     Объявляет — FAxisAlignedBox3d Bounds = CurrentMesh.GetBounds();
1325     Объявляет — FDynamicMesh3 TmpMesh(CurrentMesh);
1326     Вызывает MeshTransforms::Translate(TmpMesh, Bounds.Width() * FVector3d::UnitX())
1327     Вызывает PreviewMesh->UpdatePreview(&TmpMesh)
1329   Иначе
1331     Вызывает PreviewMesh->UpdatePreview(&CurrentMesh)
1335 Вызывает UpdateLineSet()
```

<a id="sym-251043"></a>

## FHairModelingToolCommands::FHairModelingToolCommands

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolCommands.cpp, строка 12 · function

```
FHairModelingToolCommands::FHairModelingToolCommands()
```

AST · строки 12–20

```
12 Инициализирует — : TCommands<FHairModelingToolCommands>( "HairModelingToolCommands", // Context name for fast lookup NSLOCTEXT("Contexts", "HairModelingToolCommands", "Hair Modeling Tools"), // Localized context name for displaying NAME_None, // Parent FHairModelingToolsStyle::Get()->GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-251044"></a>

## FHairModelingToolCommands::RegisterCommands

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolCommands.cpp, строка 23 · function

```
void FHairModelingToolCommands::RegisterCommands()
```

AST · строки 23–30

```
25 Вызывает UI_COMMAND(HairToolsTabButton, "Groom", "Groom Modeling Toolset", EUserInterfaceActionType::RadioButton, FInputChord())
27 Вызывает UI_COMMAND(BeginGroomToMeshTool, "Helmet", "Generate Helmet Mesh for Selected Groom", EUserInterfaceActionType::ToggleButton, FInputChord())
28 Вызывает UI_COMMAND(BeginGenerateLODMeshesTool, "HlmLOD", "Generate LODS for Hair Helmet", EUserInterfaceActionType::ToggleButton, FInputChord())
29 Вызывает UI_COMMAND(BeginGroomCardsEditorTool, "CardsEd", "Edit Hair Cards", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-251045"></a>

## FHairModelingToolsStyle::InContent

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsStyle.cpp, строка 15 · function

```
FString FHairModelingToolsStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 15–19

```
17 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("HairModelingTools"))->GetContentDir();
18 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-251046"></a>

## FHairModelingToolsStyle::Get

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsStyle.cpp, строка 22 · function

```
TSharedPtr<class ISlateStyle> FHairModelingToolsStyle::Get()
```

AST · строки 22–22

```
22 Возвращает StyleSet
```

<a id="sym-251047"></a>

## FHairModelingToolsStyle::GetStyleSetName

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsStyle.cpp, строка 24 · function

```
FName FHairModelingToolsStyle::GetStyleSetName()
```

AST · строки 24–28

```
26 Объявляет — static FName ModelingToolsStyleName(TEXT("HairModelingToolsStyle"));
27 Возвращает ModelingToolsStyleName
```

<a id="sym-251048"></a>

## FHairModelingToolsStyle::Initialize

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsStyle.cpp, строка 32 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FHairModelingToolsStyle::Initialize()
```

AST · строки 32–61

```
35 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
38 Если (StyleSet.IsValid())
40   Завершает вызов без значения
43 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
44 Вызывает StyleSet->SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("HairModelingToolset"))->GetContentDir())
45 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
48 Вызывает StyleSet->Set("HairModelingToolCommands.HairToolsTabButton", new IMAGE_BRUSH_SVG("Icons/HairHelmet", Icon20x20))
49 Вызывает StyleSet->Set("HairModelingToolCommands.HairToolsTabButton.Small", new IMAGE_BRUSH_SVG("Icons/HairHelmet", Icon20x20))
51 Вызывает StyleSet->Set("HairModelingToolCommands.BeginGroomCardsEditorTool", new IMAGE_BRUSH_SVG("Icons/CardsEditor", Icon20x20))
52 Вызывает StyleSet->Set("HairModelingToolCommands.BeginGroomCardsEditorTool.Small", new IMAGE_BRUSH_SVG("Icons/CardsEditor", Icon20x20))
53 Вызывает StyleSet->Set("HairModelingToolCommands.BeginGenerateLODMeshesTool", new IMAGE_BRUSH_SVG("Icons/GenLODs", Icon20x20))
54 Вызывает StyleSet->Set("HairModelingToolCommands.BeginGenerateLODMeshesTool.Small", new IMAGE_BRUSH_SVG("Icons/GenLODs", Icon20x20))
55 Вызывает StyleSet->Set("HairModelingToolCommands.BeginGroomToMeshTool", new IMAGE_BRUSH_SVG("Icons/HairHelmet", Icon20x20))
56 Вызывает StyleSet->Set("HairModelingToolCommands.BeginGroomToMeshTool.Small", new IMAGE_BRUSH_SVG("Icons/HairHelmet", Icon20x20))
60 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-251049"></a>

## FHairModelingToolsStyle::Shutdown

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsStyle.cpp, строка 68 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FHairModelingToolsStyle::Shutdown()
```

AST · строки 68–76

```
70 Если (StyleSet.IsValid())
72   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
73   Вызывает ensure(StyleSet.IsUnique())
74   Вызывает StyleSet.Reset()
```

<a id="sym-251050"></a>

## FHairModelingToolsetModule::StartupModule

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsetModule.cpp, строка 15 · function

```
void FHairModelingToolsetModule::StartupModule()
```

AST · строки 15–21

```
17 Вызывает FHairModelingToolsStyle::Initialize()
18 Вызывает FHairModelingToolCommands::Register()
20 Вызывает IModularFeatures::Get().RegisterModularFeature(IModelingModeToolExtension::GetModularFeatureName(), this)
```

<a id="sym-251051"></a>

## FHairModelingToolsetModule::ShutdownModule

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsetModule.cpp, строка 23 · function

```
void FHairModelingToolsetModule::ShutdownModule()
```

AST · строки 23–29

```
25 Вызывает IModularFeatures::Get().UnregisterModularFeature(IModelingModeToolExtension::GetModularFeatureName(), this)
27 Вызывает FHairModelingToolCommands::Unregister()
28 Вызывает FHairModelingToolsStyle::Shutdown()
```

<a id="sym-251052"></a>

## FHairModelingToolsetModule::GetExtensionName

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsetModule.cpp, строка 32 · function

```
FText FHairModelingToolsetModule::GetExtensionName()
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "HairTools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("ExtensionName", "HairTools")
```

<a id="sym-251053"></a>

## FHairModelingToolsetModule::GetToolSectionName

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsetModule.cpp, строка 37 · function

```
FText FHairModelingToolsetModule::GetToolSectionName()
```

Возвращает результат LOCTEXT с аргументами "SectionName", "Hair". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("SectionName", "Hair")
```

<a id="sym-251054"></a>

## FHairModelingToolsetModule::GetExtensionTools

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsetModule.cpp, строка 42 · function

```
void FHairModelingToolsetModule::GetExtensionTools(const FExtensionToolQueryInfo & QueryInfo,TArray<FExtensionToolDescription> & ToolsOut)
```

AST · строки 42–61

```
44 Объявляет — FExtensionToolDescription GroomToMeshToolInfo;
45 Записывает в GroomToMeshToolInfo.ToolName значение LOCTEXT("HairGroomToMeshTool", "Groom To Mesh")
46 Записывает в GroomToMeshToolInfo.ToolCommand значение FHairModelingToolCommands::Get().BeginGroomToMeshTool
47 Записывает в GroomToMeshToolInfo.ToolBuilder значение NewObject<UGroomToMeshToolBuilder>()
48 Вызывает ToolsOut.Add(GroomToMeshToolInfo)
50 Объявляет — FExtensionToolDescription GenerateHairLODMeshesToolInfo;
51 Записывает в GenerateHairLODMeshesToolInfo.ToolName значение LOCTEXT("HairLODMeshesTool", "Hair LODs")
52 Записывает в GenerateHairLODMeshesToolInfo.ToolCommand значение FHairModelingToolCommands::Get().BeginGenerateLODMeshesTool
53 Записывает в GenerateHairLODMeshesToolInfo.ToolBuilder значение NewObject<UGenerateLODMeshesToolBuilder>()
54 Вызывает ToolsOut.Add(GenerateHairLODMeshesToolInfo)
56 Объявляет — FExtensionToolDescription GroomCardsEditorToolInfo;
57 Записывает в GroomCardsEditorToolInfo.ToolName значение LOCTEXT("GroomCardsEditorTool", "Cards Editor")
58 Записывает в GroomCardsEditorToolInfo.ToolCommand значение FHairModelingToolCommands::Get().BeginGroomCardsEditorTool
59 Записывает в GroomCardsEditorToolInfo.ToolBuilder значение NewObject<UGroomCardsEditorToolBuilder>()
60 Вызывает ToolsOut.Add(GroomCardsEditorToolInfo)
```

<a id="sym-251055"></a>

## FHairModelingToolsetModule::GetExtensionExtendedInfo

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Private/HairModelingToolsetModule.cpp, строка 63 · function

```
bool FHairModelingToolsetModule::GetExtensionExtendedInfo(FModelingModeExtensionExtendedInfo & InfoOut)
```

AST · строки 63–68

```
65 Записывает в InfoOut.ExtensionCommand значение FHairModelingToolCommands::Get().HairToolsTabButton
66 Записывает в InfoOut.ToolPaletteButtonTooltip значение LOCTEXT("HairExtensionTooltip", "Tools for working with Groom meshes and cards")
67 Возвращает true
```

<a id="sym-251056"></a>

## UGenerateLODMeshesToolBuilder::CreateNewTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 26 · prototype

```
USingleSelectionMeshEditingTool * UGenerateLODMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250865)

<a id="sym-251057"></a>

## FLODLevelGenerateSettings::operator !=

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 59 · function

```
bool FLODLevelGenerateSettings::operator !=(const FLODLevelGenerateSettings & Other)
```

AST · строки 59–62

```
61 Возвращает SimplifierType != Other.SimplifierType || TargetMode != Other.TargetMode || TargetPercentage != Other.TargetPercentage || TargetCount != Other.TargetCount || bReproject != Other.bReproject
```

<a id="sym-251058"></a>

## UGenerateLODMeshesToolProperties::UGenerateLODMeshesToolProperties

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 75 · prototype

```
UGenerateLODMeshesToolProperties::UGenerateLODMeshesToolProperties()
```

[Разбор связанной реализации](symbols-0251.md#sym-250866)

<a id="sym-251059"></a>

## FGenerateLODOperatorFactory::MakeNewOperator

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 140 · prototype

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> FGenerateLODOperatorFactory::MakeNewOperator()
```

[Разбор связанной реализации](symbols-0251.md#sym-250884)

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-251060"></a>

## UGenerateLODMeshesTool::Setup

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 154 · prototype

```
void UGenerateLODMeshesTool::Setup()
```

[Разбор связанной реализации](symbols-0251.md#sym-250867)

<a id="sym-251061"></a>

## UGenerateLODMeshesTool::OnShutdown

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 155 · prototype

```
void UGenerateLODMeshesTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0251.md#sym-250878)

<a id="sym-251062"></a>

## UGenerateLODMeshesTool::OnTick

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 157 · prototype

```
void UGenerateLODMeshesTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0251.md#sym-250879)

<a id="sym-251063"></a>

## UGenerateLODMeshesTool::Render

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 158 · prototype

```
void UGenerateLODMeshesTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0251.md#sym-250885)

<a id="sym-251064"></a>

## UGenerateLODMeshesTool::HasCancel

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 160 · function

```
bool UGenerateLODMeshesTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–160

```
160 Возвращает true
```

<a id="sym-251065"></a>

## UGenerateLODMeshesTool::HasAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 161 · function

```
bool UGenerateLODMeshesTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–161

```
161 Возвращает true
```

<a id="sym-251066"></a>

## UGenerateLODMeshesTool::CanAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 162 · prototype

```
bool UGenerateLODMeshesTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250887)

<a id="sym-251067"></a>

## UGenerateLODMeshesTool::UpdateNumPreviews

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 176 · prototype

```
void UGenerateLODMeshesTool::UpdateNumPreviews()
```

[Разбор связанной реализации](symbols-0251.md#sym-250880)

<a id="sym-251068"></a>

## UGenerateLODMeshesTool::InvalidateAllPreviews

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 177 · prototype

```
void UGenerateLODMeshesTool::InvalidateAllPreviews()
```

[Разбор связанной реализации](symbols-0251.md#sym-250882)

<a id="sym-251069"></a>

## UGenerateLODMeshesTool::GenerateAssets

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 188 · prototype

```
void UGenerateLODMeshesTool::GenerateAssets()
```

[Разбор связанной реализации](symbols-0251.md#sym-250888)

<a id="sym-251070"></a>

## UGenerateLODMeshesTool::UpdateVisualization

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 189 · prototype

```
void UGenerateLODMeshesTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0251.md#sym-250886)

<a id="sym-251071"></a>

## UGenerateLODMeshesTool::OnPreviewUpdated

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GenerateLODMeshesTool.h, строка 191 · prototype

```
void UGenerateLODMeshesTool::OnPreviewUpdated(UMeshOpPreviewWithBackgroundCompute *)
```

[Разбор связанной реализации](symbols-0251.md#sym-250883)

<a id="sym-251072"></a>

## UGroomCardsEditorToolBuilder::CreateNewTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 38 · prototype

```
UMeshSurfacePointTool * UGroomCardsEditorToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250889)

<a id="sym-251073"></a>

## UEditGroomCardsToolActionPropertySet::Initialize

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 66 · function

```
void UEditGroomCardsToolActionPropertySet::Initialize(UGroomCardsEditorTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-251074"></a>

## UEditGroomCardsToolActionPropertySet::PostAction

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 68 · prototype

```
void UEditGroomCardsToolActionPropertySet::PostAction(EEditGroomCardsToolActions Action)
```

[Разбор связанной реализации](symbols-0251.md#sym-250890)

<a id="sym-251075"></a>

## USelectGroomCardsToolActions::Clear

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 79 · function

```
void USelectGroomCardsToolActions::Clear()
```

Передаёт управление PostAction с аргументами EEditGroomCardsToolActions::SelectionClear. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает PostAction(EEditGroomCardsToolActions::SelectionClear)
```

<a id="sym-251076"></a>

## USelectGroomCardsToolActions::Fill

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 83 · function

```
void USelectGroomCardsToolActions::Fill()
```

Передаёт управление PostAction с аргументами EEditGroomCardsToolActions::SelectionFill. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает PostAction(EEditGroomCardsToolActions::SelectionFill)
```

<a id="sym-251077"></a>

## USelectGroomCardsToolActions::AddNext

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 87 · function

```
void USelectGroomCardsToolActions::AddNext()
```

Передаёт управление PostAction с аргументами EEditGroomCardsToolActions::SelectionAddNext. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает PostAction(EEditGroomCardsToolActions::SelectionAddNext)
```

<a id="sym-251078"></a>

## USelectGroomCardsToolActions::AddPrevious

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 91 · function

```
void USelectGroomCardsToolActions::AddPrevious()
```

Передаёт управление PostAction с аргументами EEditGroomCardsToolActions::SelectionAddPrevious. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает PostAction(EEditGroomCardsToolActions::SelectionAddPrevious)
```

<a id="sym-251079"></a>

## USelectGroomCardsToolActions::ToEnd

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 95 · function

```
void USelectGroomCardsToolActions::ToEnd()
```

Передаёт управление PostAction с аргументами EEditGroomCardsToolActions::SelectionAddToEnd. Сам вызов записан как отдельная инструкция.

AST · строки 95–95

```
95 Вызывает PostAction(EEditGroomCardsToolActions::SelectionAddToEnd)
```

<a id="sym-251080"></a>

## USelectGroomCardsToolActions::ToStart

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 99 · function

```
void USelectGroomCardsToolActions::ToStart()
```

Передаёт управление PostAction с аргументами EEditGroomCardsToolActions::SelectionAddToStart. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает PostAction(EEditGroomCardsToolActions::SelectionAddToStart)
```

<a id="sym-251081"></a>

## UEditGroomCardsToolActions::Delete

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 112 · function

```
void UEditGroomCardsToolActions::Delete()
```

Передаёт управление PostAction с аргументами EEditGroomCardsToolActions::Delete. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает PostAction(EEditGroomCardsToolActions::Delete)
```

<a id="sym-251082"></a>

## UGroomCardsEditorTool::UGroomCardsEditorTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 151 · prototype

```
UGroomCardsEditorTool::UGroomCardsEditorTool()
```

[Разбор связанной реализации](symbols-0251.md#sym-250891)

<a id="sym-251083"></a>

## UGroomCardsEditorTool::SetWorld

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 153 · function

```
void UGroomCardsEditorTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–153

```
153 Записывает в this->TargetWorld значение World
```

<a id="sym-251084"></a>

## UGroomCardsEditorTool::Setup

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 155 · prototype

```
void UGroomCardsEditorTool::Setup()
```

[Разбор связанной реализации](symbols-0251.md#sym-250892)

<a id="sym-251085"></a>

## UGroomCardsEditorTool::Shutdown

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 156 · prototype

```
void UGroomCardsEditorTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0251.md#sym-250895)

<a id="sym-251086"></a>

## UGroomCardsEditorTool::Render

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 158 · prototype

```
void UGroomCardsEditorTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0251.md#sym-250931)

<a id="sym-251087"></a>

## UGroomCardsEditorTool::OnTick

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 159 · prototype

```
void UGroomCardsEditorTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0251.md#sym-250897)

<a id="sym-251088"></a>

## UGroomCardsEditorTool::HasCancel

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 161 · function

```
bool UGroomCardsEditorTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–161

```
161 Возвращает true
```

<a id="sym-251089"></a>

## UGroomCardsEditorTool::HasAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 162 · prototype

```
bool UGroomCardsEditorTool::HasAccept() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250898)

<a id="sym-251090"></a>

## UGroomCardsEditorTool::CanAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 163 · prototype

```
bool UGroomCardsEditorTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250899)

<a id="sym-251091"></a>

## UGroomCardsEditorTool::HitTest

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 167 · prototype

```
bool UGroomCardsEditorTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0251.md#sym-250900)

Комментарий исходника

```
UMeshSurfacePointTool API
```

<a id="sym-251092"></a>

## UGroomCardsEditorTool::OnBeginDrag

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 168 · prototype

```
void UGroomCardsEditorTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0251.md#sym-250903)

<a id="sym-251093"></a>

## UGroomCardsEditorTool::OnUpdateDrag

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 169 · prototype

```
void UGroomCardsEditorTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0251.md#sym-250904)

<a id="sym-251094"></a>

## UGroomCardsEditorTool::OnEndDrag

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 170 · prototype

```
void UGroomCardsEditorTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0251.md#sym-250905)

<a id="sym-251095"></a>

## UGroomCardsEditorTool::OnCancelDrag

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 171 · prototype

```
void UGroomCardsEditorTool::OnCancelDrag()
```

[Разбор связанной реализации](symbols-0251.md#sym-250906)

<a id="sym-251096"></a>

## UGroomCardsEditorTool::OnUpdateHover

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 172 · prototype

```
bool UGroomCardsEditorTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0251.md#sym-250907)

<a id="sym-251097"></a>

## UGroomCardsEditorTool::OnEndHover

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 173 · prototype

```
void UGroomCardsEditorTool::OnEndHover()
```

[Разбор связанной реализации](symbols-0251.md#sym-250908)

<a id="sym-251098"></a>

## UGroomCardsEditorTool::CanBeginClickDragSequence

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 176 · prototype

```
FInputRayHit UGroomCardsEditorTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0251.md#sym-250902)

Комментарий исходника

```
IClickDragBehaviorTarget API
```

<a id="sym-251099"></a>

## UGroomCardsEditorTool::IsHitByClick

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 179 · prototype

```
FInputRayHit UGroomCardsEditorTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0251.md#sym-250901)

Комментарий исходника

```
IClickBehaviorTarget API
```

<a id="sym-251100"></a>

## UGroomCardsEditorTool::OnClicked

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 180 · prototype

```
void UGroomCardsEditorTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0251.md#sym-250914)

<a id="sym-251101"></a>

## UGroomCardsEditorTool::RequestAction

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 184 · prototype

```
void UGroomCardsEditorTool::RequestAction(EEditGroomCardsToolActions ActionType)
```

[Разбор связанной реализации](symbols-0251.md#sym-250935)

Комментарий исходника

```
actions API
```

<a id="sym-251102"></a>

## UGroomCardsEditorTool::OnSelectionModifiedEvent

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 223 · prototype

```
void UGroomCardsEditorTool::OnSelectionModifiedEvent()
```

[Разбор связанной реализации](symbols-0251.md#sym-250928)

<a id="sym-251103"></a>

## UGroomCardsEditorTool::BeginCardEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 231 · prototype

```
void UGroomCardsEditorTool::BeginCardEdit(int32 CardGroupID)
```

[Разбор связанной реализации](symbols-0251.md#sym-250916)

<a id="sym-251104"></a>

## UGroomCardsEditorTool::RestoreCardEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 232 · prototype

```
void UGroomCardsEditorTool::RestoreCardEdit(const FGroomCardEdit * RestoreEdit)
```

[Разбор связанной реализации](symbols-0251.md#sym-250920)

<a id="sym-251105"></a>

## UGroomCardsEditorTool::EndCardEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 233 · prototype

```
void UGroomCardsEditorTool::EndCardEdit()
```

[Разбор связанной реализации](symbols-0251.md#sym-250924)

<a id="sym-251106"></a>

## UGroomCardsEditorTool::CompleteActiveCardEditAndEmitChanges

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 234 · prototype

```
void UGroomCardsEditorTool::CompleteActiveCardEditAndEmitChanges()
```

[Разбор связанной реализации](symbols-0251.md#sym-250915)

<a id="sym-251107"></a>

## UGroomCardsEditorTool::UpdateOnCurveEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 240 · prototype

```
void UGroomCardsEditorTool::UpdateOnCurveEdit()
```

[Разбор связанной реализации](symbols-0251.md#sym-250925)

<a id="sym-251108"></a>

## UGroomCardsEditorTool::BeginMoveChange

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 243 · prototype

```
void UGroomCardsEditorTool::BeginMoveChange()
```

[Разбор связанной реализации](symbols-0251.md#sym-250929)

<a id="sym-251109"></a>

## UGroomCardsEditorTool::EndMoveChange

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 244 · prototype

```
void UGroomCardsEditorTool::EndMoveChange()
```

[Разбор связанной реализации](symbols-0251.md#sym-250930)

<a id="sym-251110"></a>

## UGroomCardsEditorTool::UpdateLineSet

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 249 · prototype

```
void UGroomCardsEditorTool::UpdateLineSet()
```

[Разбор связанной реализации](symbols-0251.md#sym-250933)

<a id="sym-251111"></a>

## UGroomCardsEditorTool::InitializeMesh

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 254 · prototype

```
void UGroomCardsEditorTool::InitializeMesh()
```

[Разбор связанной реализации](symbols-0251.md#sym-250934)

<a id="sym-251112"></a>

## UGroomCardsEditorTool::RecomputeTopology

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 257 · prototype

```
void UGroomCardsEditorTool::RecomputeTopology()
```

[Разбор связанной реализации](symbols-0251.md#sym-250938)

<a id="sym-251113"></a>

## UGroomCardsEditorTool::OnPreviewMeshChanged

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 259 · prototype

```
void UGroomCardsEditorTool::OnPreviewMeshChanged()
```

[Разбор связанной реализации](symbols-0251.md#sym-250940)

<a id="sym-251114"></a>

## UGroomCardsEditorTool::CheckInOperation

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 268 · function

```
bool UGroomCardsEditorTool::CheckInOperation(int32 Timestamp) const
```

Результат определяет оператор == для левого операнда CurrentOperationTimestamp и правого операнда Timestamp.

AST · строки 268–268

```
268 Возвращает CurrentOperationTimestamp == Timestamp
```

<a id="sym-251115"></a>

## UGroomCardsEditorTool::CompleteMeshEditChange

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 270 · prototype

```
void UGroomCardsEditorTool::CompleteMeshEditChange(const FText & TransactionLabel,TUniquePtr<FToolCommandChange> EditChange,const FGroupTopologySelection & OutputSelection)
```

[Разбор связанной реализации](symbols-0251.md#sym-250942)

<a id="sym-251116"></a>

## UGroomCardsEditorTool::AfterTopologyEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 272 · prototype

```
void UGroomCardsEditorTool::AfterTopologyEdit()
```

[Разбор связанной реализации](symbols-0251.md#sym-250941)

<a id="sym-251117"></a>

## UGroomCardsEditorTool::ApplyDeleteAction

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 276 · prototype

```
void UGroomCardsEditorTool::ApplyDeleteAction()
```

[Разбор связанной реализации](symbols-0251.md#sym-250936)

<a id="sym-251118"></a>

## UGroomCardsEditorTool::ApplyGroomCardEdit

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 285 · prototype

```
void UGroomCardsEditorTool::ApplyGroomCardEdit(const FGroomCardEdit & Edit,bool bIsRevert)
```

[Разбор связанной реализации](symbols-0251.md#sym-250927)

<a id="sym-251119"></a>

## FEditGroomCardsTopologyPreEditChange::Apply

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 293 · prototype

```
void FEditGroomCardsTopologyPreEditChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0251.md#sym-250943)

<a id="sym-251120"></a>

## FEditGroomCardsTopologyPreEditChange::Revert

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 294 · prototype

```
void FEditGroomCardsTopologyPreEditChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0251.md#sym-250944)

<a id="sym-251121"></a>

## FEditGroomCardsTopologyPreEditChange::ToString

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 295 · prototype

```
FString FEditGroomCardsTopologyPreEditChange::ToString() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250945)

<a id="sym-251122"></a>

## FEditGroomCardsTopologyPostEditChange::Apply

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 301 · prototype

```
void FEditGroomCardsTopologyPostEditChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0251.md#sym-250946)

<a id="sym-251123"></a>

## FEditGroomCardsTopologyPostEditChange::Revert

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 302 · prototype

```
void FEditGroomCardsTopologyPostEditChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0251.md#sym-250947)

<a id="sym-251124"></a>

## FEditGroomCardsTopologyPostEditChange::ToString

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 303 · prototype

```
FString FEditGroomCardsTopologyPostEditChange::ToString() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250948)

<a id="sym-251125"></a>

## FBeginGroomCardsEditChange::FBeginGroomCardsEditChange

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 311 · function

```
FBeginGroomCardsEditChange::FBeginGroomCardsEditChange(int32 GroupID=0)
```

Выполняет присваивание CardGroupID из GroupID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–311

```
311 Записывает в CardGroupID значение GroupID
```

<a id="sym-251126"></a>

## FBeginGroomCardsEditChange::Apply

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 313 · prototype

```
void FBeginGroomCardsEditChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0251.md#sym-250949)

<a id="sym-251127"></a>

## FBeginGroomCardsEditChange::Revert

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 314 · prototype

```
void FBeginGroomCardsEditChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0251.md#sym-250950)

<a id="sym-251128"></a>

## FBeginGroomCardsEditChange::ToString

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 315 · prototype

```
FString FBeginGroomCardsEditChange::ToString() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250951)

<a id="sym-251129"></a>

## FEndGroomCardsEditChange::Apply

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 324 · prototype

```
void FEndGroomCardsEditChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0251.md#sym-250952)

<a id="sym-251130"></a>

## FEndGroomCardsEditChange::Revert

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 325 · prototype

```
void FEndGroomCardsEditChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0251.md#sym-250953)

<a id="sym-251131"></a>

## FEndGroomCardsEditChange::ToString

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomCardsEditorTool.h, строка 326 · prototype

```
FString FEndGroomCardsEditChange::ToString() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250954)

<a id="sym-251132"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 16 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-251133"></a>

## UGroomToMeshToolBuilder::CanBuildTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 26 · prototype

```
bool UGroomToMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250973)

<a id="sym-251134"></a>

## UGroomToMeshToolBuilder::BuildTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 27 · prototype

```
UInteractiveTool * UGroomToMeshToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0251.md#sym-250974)

<a id="sym-251135"></a>

## UGroomToMeshTool::UGroomToMeshTool

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 123 · prototype

```
UGroomToMeshTool::UGroomToMeshTool()
```

[Разбор связанной реализации](symbols-0251.md#sym-250975)

<a id="sym-251136"></a>

## UGroomToMeshTool::SetWorld

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 125 · function

```
void UGroomToMeshTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в this->TargetWorld значение World
```

<a id="sym-251137"></a>

## UGroomToMeshTool::SetSelection

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 126 · prototype

```
void UGroomToMeshTool::SetSelection(AGroomActor * Groom)
```

[Разбор связанной реализации](symbols-0251.md#sym-250976)

<a id="sym-251138"></a>

## UGroomToMeshTool::Setup

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 128 · prototype

```
void UGroomToMeshTool::Setup()
```

[Разбор связанной реализации](symbols-0251.md#sym-250977)

<a id="sym-251139"></a>

## UGroomToMeshTool::Shutdown

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 129 · prototype

```
void UGroomToMeshTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0251.md#sym-250995)

<a id="sym-251140"></a>

## UGroomToMeshTool::Render

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 131 · prototype

```
void UGroomToMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0251.md#sym-250997)

<a id="sym-251141"></a>

## UGroomToMeshTool::OnTick

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 132 · prototype

```
void UGroomToMeshTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0251.md#sym-250996)

<a id="sym-251142"></a>

## UGroomToMeshTool::HasCancel

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 134 · function

```
bool UGroomToMeshTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–134

```
134 Возвращает true
```

<a id="sym-251143"></a>

## UGroomToMeshTool::HasAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 135 · prototype

```
bool UGroomToMeshTool::HasAccept() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250998)

<a id="sym-251144"></a>

## UGroomToMeshTool::CanAccept

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 136 · prototype

```
bool UGroomToMeshTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0251.md#sym-250999)

<a id="sym-251145"></a>

## UGroomToMeshTool::RecalculateMesh

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 163 · prototype

```
void UGroomToMeshTool::RecalculateMesh()
```

[Разбор связанной реализации](symbols-0252.md#sym-251001)

<a id="sym-251146"></a>

## UGroomToMeshTool::UpdateLineSet

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 165 · prototype

```
void UGroomToMeshTool::UpdateLineSet()
```

[Разбор связанной реализации](symbols-0252.md#sym-251039)

<a id="sym-251147"></a>

## UGroomToMeshTool::FVoxelizeSettings::operator ==

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 176 · function

```
bool UGroomToMeshTool::FVoxelizeSettings::operator ==(const FVoxelizeSettings & Other) const
```

AST · строки 176–179

```
178 Возвращает VoxelCount == Other.VoxelCount && BlendPower == Other.BlendPower && RadiusScale == Other.RadiusScale
```

<a id="sym-251148"></a>

## UGroomToMeshTool::UpdateVoxelization

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 183 · prototype

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateVoxelization()
```

[Разбор связанной реализации](symbols-0252.md#sym-251005)

<a id="sym-251149"></a>

## UGroomToMeshTool::FMorphologySettings::operator ==

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 194 · function

```
bool UGroomToMeshTool::FMorphologySettings::operator ==(const FMorphologySettings & Other) const
```

AST · строки 194–197

```
196 Возвращает InputMesh.Get() == Other.InputMesh.Get() && VoxelCount == Other.VoxelCount && OpenDist == Other.OpenDist && CloseDist == Other.CloseDist
```

<a id="sym-251150"></a>

## UGroomToMeshTool::UpdateMorphology

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 201 · prototype

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateMorphology(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

[Разбор связанной реализации](symbols-0252.md#sym-251009)

<a id="sym-251151"></a>

## UGroomToMeshTool::FClipMeshSettings::operator ==

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 209 · function

```
bool UGroomToMeshTool::FClipMeshSettings::operator ==(const FClipMeshSettings & Other) const
```

AST · строки 209–212

```
211 Возвращает InputMesh.Get() == Other.InputMesh.Get() && ClipSource == Other.ClipSource
```

<a id="sym-251152"></a>

## UGroomToMeshTool::UpdateClipMesh

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 216 · prototype

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateClipMesh(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

[Разбор связанной реализации](symbols-0252.md#sym-251024)

<a id="sym-251153"></a>

## UGroomToMeshTool::FSmoothingSettings::operator ==

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 225 · function

```
bool UGroomToMeshTool::FSmoothingSettings::operator ==(const FSmoothingSettings & Other) const
```

AST · строки 225–228

```
227 Возвращает InputMesh.Get() == Other.InputMesh.Get() && Smoothness == Other.Smoothness && VolumeCorrection == Other.VolumeCorrection
```

<a id="sym-251154"></a>

## UGroomToMeshTool::UpdateSmoothing

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 232 · prototype

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateSmoothing(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

[Разбор связанной реализации](symbols-0252.md#sym-251028)

<a id="sym-251155"></a>

## UGroomToMeshTool::FSimplifySettings::operator ==

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 240 · function

```
bool UGroomToMeshTool::FSimplifySettings::operator ==(const FSimplifySettings & Other) const
```

AST · строки 240–243

```
242 Возвращает TargetCount == Other.TargetCount && InputMesh.Get() == Other.InputMesh.Get()
```

<a id="sym-251156"></a>

## UGroomToMeshTool::UpdateSimplification

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 247 · prototype

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateSimplification(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

[Разбор связанной реализации](symbols-0252.md#sym-251029)

<a id="sym-251157"></a>

## UGroomToMeshTool::FPostprocessSettings::operator ==

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 255 · function

```
bool UGroomToMeshTool::FPostprocessSettings::operator ==(const FPostprocessSettings & Other) const
```

AST · строки 255–258

```
257 Возвращает InputMesh.Get() == Other.InputMesh.Get() && UVGenMode == Other.UVGenMode
```

<a id="sym-251158"></a>

## UGroomToMeshTool::UpdatePostprocessing

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 262 · prototype

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdatePostprocessing(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

[Разбор связанной реализации](symbols-0252.md#sym-251030)

<a id="sym-251159"></a>

## UGroomToMeshTool::UpdateUVs

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 265 · prototype

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateUVs(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh,EGroomToMeshUVMode UVMode)
```

[Разбор связанной реализации](symbols-0252.md#sym-251032)

<a id="sym-251160"></a>

## UGroomToMeshTool::UpdateUVs_ExpMapPlaneSplits

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 267 · prototype

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateUVs_ExpMapPlaneSplits(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh,bool bRecalcAsConformal)
```

[Разбор связанной реализации](symbols-0252.md#sym-251035)

<a id="sym-251161"></a>

## UGroomToMeshTool::UpdateUVs_MinimalConformal

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 268 · prototype

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> UGroomToMeshTool::UpdateUVs_MinimalConformal(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> InputMesh)
```

[Разбор связанной реализации](symbols-0252.md#sym-251034)

<a id="sym-251162"></a>

## UGroomToMeshTool::UpdatePreview

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/GroomToMeshTool.h, строка 270 · prototype

```
void UGroomToMeshTool::UpdatePreview(TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> ResultMesh)
```

[Разбор связанной реализации](symbols-0252.md#sym-251042)

<a id="sym-251163"></a>

## FHairModelingToolCommands::FHairModelingToolCommands

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolCommands.h, строка 14 · prototype

```
FHairModelingToolCommands::FHairModelingToolCommands()
```

[Разбор связанной реализации](symbols-0252.md#sym-251043)

<a id="sym-251164"></a>

## FHairModelingToolCommands::RegisterCommands

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolCommands.h, строка 25 · prototype

```
void FHairModelingToolCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0252.md#sym-251044)

Комментарий исходника

```
Initialize commands
```

<a id="sym-251165"></a>

## FHairModelingToolsStyle::Initialize

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsStyle.h, строка 12 · prototype

```
void FHairModelingToolsStyle::Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 17](symbols-0252.md#sym-251050)

<a id="sym-251166"></a>

## FHairModelingToolsStyle::Shutdown

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsStyle.h, строка 14 · prototype

```
void FHairModelingToolsStyle::Shutdown()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 28](symbols-0252.md#sym-251051)

<a id="sym-251167"></a>

## FHairModelingToolsStyle::Get

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsStyle.h, строка 16 · prototype

```
TSharedPtr<class ISlateStyle> FHairModelingToolsStyle::Get()
```

[Разбор связанной реализации](symbols-0252.md#sym-251046)

<a id="sym-251168"></a>

## FHairModelingToolsStyle::GetStyleSetName

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsStyle.h, строка 18 · prototype

```
FName FHairModelingToolsStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0252.md#sym-251047)

<a id="sym-251169"></a>

## FHairModelingToolsStyle::InContent

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsStyle.h, строка 20 · prototype

```
FString FHairModelingToolsStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0252.md#sym-251045)

<a id="sym-251170"></a>

## FHairModelingToolsetModule::StartupModule

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsetModule.h, строка 14 · prototype

```
void FHairModelingToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251050)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-251171"></a>

## FHairModelingToolsetModule::ShutdownModule

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsetModule.h, строка 15 · prototype

```
void FHairModelingToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251051)

<a id="sym-251172"></a>

## FHairModelingToolsetModule::GetExtensionName

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsetModule.h, строка 18 · prototype

```
FText FHairModelingToolsetModule::GetExtensionName()
```

[Разбор связанной реализации](symbols-0252.md#sym-251052)

Комментарий исходника

```
IModelingModeToolExtension implementation
```

<a id="sym-251173"></a>

## FHairModelingToolsetModule::GetToolSectionName

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsetModule.h, строка 19 · prototype

```
FText FHairModelingToolsetModule::GetToolSectionName()
```

[Разбор связанной реализации](symbols-0252.md#sym-251053)

<a id="sym-251174"></a>

## FHairModelingToolsetModule::GetExtensionTools

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsetModule.h, строка 20 · prototype

```
void FHairModelingToolsetModule::GetExtensionTools(const FExtensionToolQueryInfo & QueryInfo,TArray<FExtensionToolDescription> & ToolsOut)
```

[Разбор связанной реализации](symbols-0252.md#sym-251054)

<a id="sym-251175"></a>

## FHairModelingToolsetModule::GetExtensionExtendedInfo

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/Public/HairModelingToolsetModule.h, строка 21 · prototype

```
bool FHairModelingToolsetModule::GetExtensionExtendedInfo(FModelingModeExtensionExtendedInfo & InfoOut)
```

[Разбор связанной реализации](symbols-0252.md#sym-251055)

<a id="sym-251176"></a>

## UHairStrandsMutableExtension::GetPinTypes

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Private/HairStrandsMutableExtension.cpp, строка 21 · function

```
TArray<FCustomizableObjectPinType> UHairStrandsMutableExtension::GetPinTypes() const
```

AST · строки 21–31

```
23 Объявляет — TArray<FCustomizableObjectPinType> Result;
25 Объявляет — FCustomizableObjectPinType& GroomType = Result.AddDefaulted_GetRef();
26 Записывает в GroomType.Name значение GroomPinType
27 Записывает в GroomType.DisplayName значение FText::FromString(TEXT("Groom"))
28 Записывает в GroomType.Color значение FLinearColor::Red
30 Возвращает Result
```

<a id="sym-251177"></a>

## UHairStrandsMutableExtension::GetAdditionalObjectNodePins

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Private/HairStrandsMutableExtension.cpp, строка 33 · function

```
TArray<FObjectNodeInputPin> UHairStrandsMutableExtension::GetAdditionalObjectNodePins() const
```

AST · строки 33–44

```
35 Объявляет — TArray<FObjectNodeInputPin> Result;
37 Объявляет — FObjectNodeInputPin& GroomInputPin = Result.AddDefaulted_GetRef();
38 Записывает в GroomInputPin.PinType значение GroomPinType
39 Записывает в GroomInputPin.PinName значение GroomsBaseNodePinName
40 Записывает в GroomInputPin.DisplayName значение FText::FromString(TEXT("Groom"))
41 Записывает в GroomInputPin.bIsArray значение true
43 Возвращает Result
```

<a id="sym-251178"></a>

## UHairStrandsMutableExtension::OnCustomizableObjectInstanceUsageUpdated

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Private/HairStrandsMutableExtension.cpp, строка 46 · function

```
void UHairStrandsMutableExtension::OnCustomizableObjectInstanceUsageUpdated(UCustomizableObjectInstanceUsage & InstanceUsage,TArray<TObjectPtr<const UObject>> & ExtensionData) const
```

AST · строки 46–145

```
48 Вызывает Super::OnCustomizableObjectInstanceUsageUpdated(InstanceUsage, ExtensionData)
50 Объявляет — UCustomizableObjectInstance* Instance = InstanceUsage.GetCustomizableObjectInstance();
51 Если (!Instance)
53   Завершает вызов без значения
56 Объявляет — USkeletalMeshComponent* AttachedParent = InstanceUsage.GetAttachParent();
57 Если (!AttachedParent)
59   Завершает вызов без значения
62 Объявляет — USceneComponent* AttachParent = InstanceUsage.GetAttachParent();
64 Объявляет — TArray<UGroomComponent*> UpdateGroomComponents;
66 Перебор — for (const UObject* Extension : ExtensionData)
68   Объявляет — const UGroomCompiledData* GroomData = Cast<UGroomCompiledData>(Extension);
69   Если (!GroomData)
71     Переходит к следующей итерации — continue;
74   Если (GroomData->ComponentName != InstanceUsage.GetComponentName())
76     Переходит к следующей итерации — continue;
79   Объявляет — bool bAlreadyExists = false;
81   Перебор — for (USceneComponent* Component : AttachParent->GetAttachChildren())
83     Объявляет — UGroomComponent* GroomComponent = Cast<UGroomComponent>(Component);
84     Если (!GroomComponent)
86       Переходит к следующей итерации — continue;
89     Если (GroomComponent->GroomAsset == GroomData->GroomAsset && GroomComponent->GroomCache == GroomData->GroomCache && GroomComponent->BindingAsset == GroomData->BindingAsset && GroomComponent->PhysicsAsset == GroomData->PhysicsAsset && GroomComponent->AttachmentName == GroomData->AttachmentName && GroomComponent->OverrideMaterials == GroomData->OverrideMaterials)
96       Вызывает UpdateGroomComponents.Add(GroomComponent)
97       Записывает в bAlreadyExists значение true
98       Выходит из ближайшего цикла или switch — break;
102   Если (bAlreadyExists)
104     Переходит к следующей итерации — continue;
107   Объявляет — UGroomComponent* GroomComponent = NewObject<UGroomComponent>(AttachParent, GroomData->GroomComponentName);
108   Записывает в GroomComponent->GroomAsset значение GroomData->GroomAsset
109   Записывает в GroomComponent->GroomCache значение GroomData->GroomCache
110   Записывает в GroomComponent->BindingAsset значение GroomData->BindingAsset
111   Записывает в GroomComponent->PhysicsAsset значение GroomData->PhysicsAsset
112   Записывает в GroomComponent->AttachmentName значение GroomData->AttachmentName
113   Записывает в GroomComponent->OverrideMaterials значение GroomData->OverrideMaterials
116   Записывает в GroomComponent->CreationMethod значение EComponentCreationMethod::Instance
118   Вызывает GroomComponent->ComponentTags.Add(GroomComponentTag)
120   Вызывает GroomComponent->AttachToComponent(AttachParent, FAttachmentTransformRules::KeepRelativeTransform)
121   Вызывает GroomComponent->PrecachePSOs()
123   Объявляет — AActor* MyOwner = GroomComponent->GetOwner();
124   Объявляет — UWorld* MyOwnerWorld = (MyOwner ? MyOwner->GetWorld() : nullptr);
125   Если (MyOwnerWorld)
127     Вызывает GroomComponent->RegisterComponent()
130   Вызывает UpdateGroomComponents.Add(GroomComponent)
134 Объявляет — TArray<USceneComponent*> Children;
135 Вызывает AttachParent->GetChildrenComponents(false, Children)
136 Перебор — for (USceneComponent* Child : Children)
138   Если (Child->IsA(UGroomComponent::StaticClass()) && Child->ComponentTags.Contains(GroomComponentTag) && !UpdateGroomComponents.Contains(Child))
142     Вызывает Child->DestroyComponent()
```

<a id="sym-251179"></a>

## UHairStrandsMutableExtension::OnCustomizableObjectInstanceUsageDiscarded

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Private/HairStrandsMutableExtension.cpp, строка 148 · function

```
void UHairStrandsMutableExtension::OnCustomizableObjectInstanceUsageDiscarded(UCustomizableObjectInstanceUsage & InstanceUsage) const
```

AST · строки 148–168

```
150 Вызывает Super::OnCustomizableObjectInstanceUsageDiscarded(InstanceUsage)
152 Объявляет — USceneComponent* AttachParent = InstanceUsage.GetAttachParent();
153 Если (!AttachParent)
155   Завершает вызов без значения
158 Объявляет — TArray<USceneComponent*> Children;
159 Вызывает AttachParent->GetChildrenComponents(false, Children)
160 Перебор — for (USceneComponent* Child : Children)
162   Если (Child->IsA(UGroomComponent::StaticClass()) && Child->ComponentTags.Contains(GroomComponentTag))
165     Вызывает Child->DestroyComponent()
```

<a id="sym-251180"></a>

## FHairStrandsMutableModule::StartupModule

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Private/HairStrandsMutableModule.cpp, строка 10 · function

```
void FHairStrandsMutableModule::StartupModule()
```

AST · строки 10–14

```
12 Записывает в Extension значение TWeakObjectPtr<const UHairStrandsMutableExtension>(GetDefault<UHairStrandsMutableExtension>())
13 Вызывает ICustomizableObjectModule::Get().RegisterExtension(Extension.Get())
```

<a id="sym-251181"></a>

## FHairStrandsMutableModule::ShutdownModule

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Private/HairStrandsMutableModule.cpp, строка 16 · function

```
void FHairStrandsMutableModule::ShutdownModule()
```

AST · строки 16–23

```
18 Если (ICustomizableObjectModule::IsAvailable() && Extension.IsValid())
21   Вызывает ICustomizableObjectModule::Get().UnregisterExtension(Extension.Get())
```

<a id="sym-251182"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Private/HairStrandsMutableModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FHairStrandsMutableModule,HairStrandsMutable)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-251183"></a>

## UHairStrandsMutableExtension::GetPinTypes

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Public/HairStrandsMutableExtension.h, строка 106 · prototype

```
TArray<FCustomizableObjectPinType> UHairStrandsMutableExtension::GetPinTypes() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251176)

Комментарий исходника

```
UCustomizableObjectExtension interface
```

<a id="sym-251184"></a>

## UHairStrandsMutableExtension::GetAdditionalObjectNodePins

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Public/HairStrandsMutableExtension.h, строка 107 · prototype

```
TArray<FObjectNodeInputPin> UHairStrandsMutableExtension::GetAdditionalObjectNodePins() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251177)

<a id="sym-251185"></a>

## UHairStrandsMutableExtension::OnCustomizableObjectInstanceUsageUpdated

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Public/HairStrandsMutableExtension.h, строка 108 · prototype

```
void UHairStrandsMutableExtension::OnCustomizableObjectInstanceUsageUpdated(UCustomizableObjectInstanceUsage & Usage,TArray<TObjectPtr<const UObject>> & ExtensionData) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251178)

<a id="sym-251186"></a>

## UHairStrandsMutableExtension::OnCustomizableObjectInstanceUsageDiscarded

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/Public/HairStrandsMutableExtension.h, строка 109 · prototype

```
void UHairStrandsMutableExtension::OnCustomizableObjectInstanceUsageDiscarded(UCustomizableObjectInstanceUsage & Usage) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251179)

<a id="sym-251187"></a>

## UCustomizableObjectNodeGroomConstant::UCustomizableObjectNodeGroomConstant

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 16 · function

```
UCustomizableObjectNodeGroomConstant::UCustomizableObjectNodeGroomConstant()
```

AST · строки 16–19

```
18 Записывает в CompiledData значение CreateDefaultSubobject<UGroomCompiledData>(FName("GroomData"))
```

<a id="sym-251188"></a>

## UCustomizableObjectNodeGroomConstant::GetNodeTitle

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 22 · function

```
FText UCustomizableObjectNodeGroomConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Groom_Constant", "Groom Constant". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("Groom_Constant", "Groom Constant")
```

<a id="sym-251189"></a>

## UCustomizableObjectNodeGroomConstant::GetNodeTitleColor

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 28 · function

```
FLinearColor UCustomizableObjectNodeGroomConstant::GetNodeTitleColor() const
```

AST · строки 28–32

```
30 Объявляет — const UEdGraphSchema_CustomizableObject* Schema = GetDefault<UEdGraphSchema_CustomizableObject>();
31 Возвращает Schema->GetPinTypeColor(UHairStrandsMutableExtension::GroomPinType)
```

<a id="sym-251190"></a>

## UCustomizableObjectNodeGroomConstant::GetTooltipText

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 34 · function

```
FText UCustomizableObjectNodeGroomConstant::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Groom_Constant_Tooltip", "Imports a Groom". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("Groom_Constant_Tooltip", "Imports a Groom")
```

<a id="sym-251191"></a>

## UCustomizableObjectNodeGroomConstant::PostLoad

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 39 · function

```
void UCustomizableObjectNodeGroomConstant::PostLoad()
```

AST · строки 39–44

```
41 Вызывает Super::PostLoad()
43 Вызывает CopyCompiledData()
```

<a id="sym-251192"></a>

## UCustomizableObjectNodeGroomConstant::PostEditChangeProperty

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 46 · function

```
void UCustomizableObjectNodeGroomConstant::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 46–54

```
48 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
50 Если (PropertyChangedEvent.MemberProperty)
52   Вызывает CopyCompiledData()
```

<a id="sym-251193"></a>

## UCustomizableObjectNodeGroomConstant::AllocateDefaultPins

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 56 · function

```
void UCustomizableObjectNodeGroomConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

Передаёт управление CustomCreatePin с аргументами EGPD_Output, UHairStrandsMutableExtension::GroomPinType, UHairStrandsMutableExtension::GroomsBaseNodePinName, UHairStrandsMutableExtension::GroomNodeCategory. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает CustomCreatePin(EGPD_Output, UHairStrandsMutableExtension::GroomPinType, UHairStrandsMutableExtension::GroomsBaseNodePinName, UHairStrandsMutableExtension::GroomNodeCategory)
```

<a id="sym-251194"></a>

## UCustomizableObjectNodeGroomConstant::ShouldAddToContextMenu

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 61 · function

```
bool UCustomizableObjectNodeGroomConstant::ShouldAddToContextMenu(FText & OutCategory) const
```

AST · строки 61–65

```
63 Записывает в OutCategory значение UEdGraphSchema_CustomizableObject::NC_Experimental
64 Возвращает true
```

<a id="sym-251195"></a>

## UCustomizableObjectNodeGroomConstant::IsExperimental

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 67 · function

```
bool UCustomizableObjectNodeGroomConstant::IsExperimental() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-251196"></a>

## UCustomizableObjectNodeGroomConstant::GenerateMutableNode

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 72 · function

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeExtensionData> UCustomizableObjectNodeGroomConstant::GenerateMutableNode(FExtensionDataCompilerInterface & CompilerInterface) const
```

AST · строки 72–81

```
74 Вызывает check(IsInGameThread())
75 Вызывает check(CompiledData)
77 Объявляет — UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeExtensionDataConstant> Result = new UE::Mutable::Private::NodeExtensionDataConstant();
78 Записывает в Result->ExtensionDataId значение CompilerInterface.MakeExtensionData(*CompiledData, true)
80 Возвращает Result
```

<a id="sym-251197"></a>

## UCustomizableObjectNodeGroomConstant::CopyCompiledData

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/CustomizableObjectNodeGroomConstant.cpp, строка 83 · function

```
void UCustomizableObjectNodeGroomConstant::CopyCompiledData()
```

AST · строки 83–94

```
85 Вызывает check(CompiledData)
86 Записывает в CompiledData->ComponentName значение GroomData.ComponentName
87 Записывает в CompiledData->GroomAsset значение GroomData.GroomAsset
88 Записывает в CompiledData->GroomCache значение GroomData.GroomCache
89 Записывает в CompiledData->BindingAsset значение GroomData.BindingAsset
90 Записывает в CompiledData->PhysicsAsset значение GroomData.PhysicsAsset
91 Записывает в CompiledData->AttachmentName значение GroomData.AttachmentName
92 Записывает в CompiledData->GroomComponentName значение GroomData.GroomComponentName
93 Записывает в CompiledData->OverrideMaterials значение GroomData.OverrideMaterials
```

<a id="sym-251198"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Private/HairStrandsMutableEditorModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,HairStrandsMutableEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-251199"></a>

## UCustomizableObjectNodeGroomConstant::UCustomizableObjectNodeGroomConstant

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 18 · prototype

```
UCustomizableObjectNodeGroomConstant::UCustomizableObjectNodeGroomConstant()
```

[Разбор связанной реализации](symbols-0252.md#sym-251187)

<a id="sym-251200"></a>

## UCustomizableObjectNodeGroomConstant::GetNodeTitle

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 21 · prototype

```
FText UCustomizableObjectNodeGroomConstant::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251188)

Комментарий исходника

```
EdGraphNode interface
```

<a id="sym-251201"></a>

## UCustomizableObjectNodeGroomConstant::GetNodeTitleColor

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 22 · prototype

```
FLinearColor UCustomizableObjectNodeGroomConstant::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251189)

<a id="sym-251202"></a>

## UCustomizableObjectNodeGroomConstant::GetTooltipText

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 23 · prototype

```
FText UCustomizableObjectNodeGroomConstant::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251190)

<a id="sym-251203"></a>

## UCustomizableObjectNodeGroomConstant::PostLoad

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 24 · prototype

```
void UCustomizableObjectNodeGroomConstant::PostLoad()
```

[Разбор связанной реализации](symbols-0252.md#sym-251191)

<a id="sym-251204"></a>

## UCustomizableObjectNodeGroomConstant::PostEditChangeProperty

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 25 · prototype

```
void UCustomizableObjectNodeGroomConstant::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0252.md#sym-251192)

<a id="sym-251205"></a>

## UCustomizableObjectNodeGroomConstant::AllocateDefaultPins

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 28 · prototype

```
void UCustomizableObjectNodeGroomConstant::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

[Разбор связанной реализации](symbols-0252.md#sym-251193)

Комментарий исходника

```
UCustomizableObjectNode interface
```

<a id="sym-251206"></a>

## UCustomizableObjectNodeGroomConstant::ShouldAddToContextMenu

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 29 · prototype

```
bool UCustomizableObjectNodeGroomConstant::ShouldAddToContextMenu(FText & OutCategory) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251194)

<a id="sym-251207"></a>

## UCustomizableObjectNodeGroomConstant::IsExperimental

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 30 · prototype

```
bool UCustomizableObjectNodeGroomConstant::IsExperimental() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251195)

<a id="sym-251208"></a>

## UCustomizableObjectNodeGroomConstant::GenerateMutableNode

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 33 · prototype

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeExtensionData> UCustomizableObjectNodeGroomConstant::GenerateMutableNode(FExtensionDataCompilerInterface & CompilerInterface) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251196)

Комментарий исходника

```
ICustomizableObjectExtensionNode interface
```

<a id="sym-251209"></a>

## UCustomizableObjectNodeGroomConstant::CopyCompiledData

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/Public/CustomizableObjectNodeGroomConstant.h, строка 37 · prototype

```
void UCustomizableObjectNodeGroomConstant::CopyCompiledData()
```

[Разбор связанной реализации](symbols-0252.md#sym-251197)

Комментарий исходника

```
Own interface
```

<a id="sym-251210"></a>

## UE::HttpInsights::FHttpAnalyzer::FHttpAnalyzer

Plugins/Experimental/HttpInsights/Source/Private/Analyzer.cpp, строка 31 · function

```
UE::HttpInsights::FHttpAnalyzer::FHttpAnalyzer(IAnalysisSession & InSession,IHttpLogModel & InLogModel)
```

AST · строки 31–34

```
32 Инициализирует — : Session(InSession) , LogModel(InLogModel)
34 Пустое тело функции.
```

<a id="sym-251211"></a>

## UE::HttpInsights::FHttpAnalyzer::OnAnalysisBegin

Plugins/Experimental/HttpInsights/Source/Private/Analyzer.cpp, строка 36 · prototype

```
void UE::HttpInsights::FHttpAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0252.md#sym-251213)

<a id="sym-251212"></a>

## UE::HttpInsights::FHttpAnalyzer::OnEvent

Plugins/Experimental/HttpInsights/Source/Private/Analyzer.cpp, строка 37 · prototype

```
bool UE::HttpInsights::FHttpAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0252.md#sym-251214)

<a id="sym-251213"></a>

## UE::HttpInsights::FHttpAnalyzer::OnAnalysisBegin

Plugins/Experimental/HttpInsights/Source/Private/Analyzer.cpp, строка 45 · function

```
void UE::HttpInsights::FHttpAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 45–54

```
47 Объявляет — Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
48 Вызывает Builder.RouteEvent(uint16(EHttpTraceEventId::DispatcherCreated), "Http", "DispatcherCreated")
49 Вызывает Builder.RouteEvent(uint16(EHttpTraceEventId::CategoryCreated), "Http", "CategoryCreated")
50 Вызывает Builder.RouteEvent(uint16(EHttpTraceEventId::RequestStarted), "Http", "RequestStarted")
51 Вызывает Builder.RouteEvent(uint16(EHttpTraceEventId::ChunkRangeAdded), "Http", "ChunkRangeAdded")
52 Вызывает Builder.RouteEvent(uint16(EHttpTraceEventId::RequestCompleted), "Http", "RequestCompleted")
53 Вызывает Builder.RouteEvent(uint16(EHttpTraceEventId::PackageIdMapped), "Package", "PackageMapping")
```

<a id="sym-251214"></a>

## UE::HttpInsights::FHttpAnalyzer::OnEvent

Plugins/Experimental/HttpInsights/Source/Private/Analyzer.cpp, строка 56 · function

```
bool UE::HttpInsights::FHttpAnalyzer::OnEvent(uint16 EventIdValue,EStyle Style,const FOnEventContext & Context)
```

AST · строки 56–164

```
58 Объявляет — const auto& EventData = Context.EventData;
59 Объявляет — const EHttpTraceEventId EventId = static_cast<EHttpTraceEventId>(EventIdValue);
61 Выбор ветви — switch(EventId)
63   Ветка EHttpTraceEventId::DispatcherCreated
65     Объявляет — FAnsiStringView Name;
66     Вызывает EventData.GetString("Name", Name)
67     Вызывает LogModel.ProcesEvent(FHttpDispatcherCreated { .Dispatcher = EventData.GetValue<uint64>("Dispatcher"), .Name = FAnsiString(Name) })
73     Выходит из ближайшего цикла или switch — break;
75   Ветка EHttpTraceEventId::CategoryCreated
77     Объявляет — FAnsiStringView Name;
78     Вызывает EventData.GetString("Name", Name)
79     Вызывает LogModel.ProcesEvent(FHttpCategoryCreated { .Category = EventData.GetValue<uint8>("Category"), .Name = FAnsiString(Name) })
85     Выходит из ближайшего цикла или switch — break;
87   Ветка EHttpTraceEventId::RequestStarted
89     Объявляет — const uint64 Cycles = EventData.GetValue<uint64>("StartTime");
90     Объявляет — FAnsiStringView Url;
91     Вызывает EventData.GetString("Url", Url)
93     Вызывает LogModel.ProcesEvent(FHttpRequestStarted { .Dispatcher = EventData.GetValue<uint64>("Dispatcher"), .Request = EventData.GetValue<uint64>("Request"), .StartTime = Context.EventTime.AsSeconds(Cycles), .Priority = EventData.GetValue<int32>("Priority"), .Category = EventData.GetValue<uint32>("Category"), .Url = FAnsiString(Url) })
103     Выходит из ближайшего цикла или switch — break;
105   Ветка EHttpTraceEventId::ChunkRangeAdded
107     Объявляет — FHttpChunkRangeAdded ChunkRangeAdded = FHttpChunkRangeAdded { .Request = EventData.GetValue<uint64>("Request"), .Start = EventData.GetValue<uint32>("Start"), .End = EventData.GetValue<uint32>("End") };
114     Объявляет — const uint32 ChunkIdSize = uint32(sizeof(FIoChunkId));
115     Объявляет — const TArrayReader<uint8>& Reader = EventData.GetArray<uint8>("ChunkId");
116     Если (Reader.Num() == ChunkIdSize)
118       Вызывает FMemory::Memcpy(&ChunkRangeAdded.ChunkId, Reader.GetData(), ChunkIdSize)
120     Вызывает LogModel.ProcesEvent(MoveTemp(ChunkRangeAdded))
122     Выходит из ближайшего цикла или switch — break;
124   Ветка EHttpTraceEventId::RequestCompleted
126     Объявляет — const uint64 Cycles = EventData.GetValue<uint64>("CompletionTime");
127     Объявляет — FAnsiStringView Host;
128     Вызывает EventData.GetString("Host", Host)
130     Вызывает LogModel.ProcesEvent(FHttpRequestCompleted { .Request = EventData.GetValue<uint64>("Request"), .CompletionTime = Context.EventTime.AsSeconds(Cycles), .StatusCode = EventData.GetValue<uint32>("StatusCode"), .ContentLength = EventData.GetValue<uint32>("ContentLength"), .Host = FAnsiString(Host) })
139     Выходит из ближайшего цикла или switch — break;
141   Ветка EHttpTraceEventId::PackageIdMapped
143     Если (const IDefinitionProvider* DefinitionProvider = TraceServices::ReadDefinitionProvider(Session))
145       Объявляет — FPackageId PackageId = FPackageId::FromValue(EventData.GetValue<uint64>("Id"));
146       Объявляет — const auto PackageNameRef = EventData.GetReferenceValue<uint32>("Package");
147       Объявляет — const auto PackageName = DefinitionProvider->Get<FStringDefinition>(PackageNameRef);
149       Если (PackageName && *PackageName->Display != '\0')
151         Вызывает LogModel.ProcesEvent(FPackageIdMapped { .PackageId = PackageId, .PackageName = PackageName->Display })
159     Выходит из ближайшего цикла или switch — break;
163 Возвращает true
```

<a id="sym-251215"></a>

## UE::HttpInsights::MakeHttpAnalyzer

Plugins/Experimental/HttpInsights/Source/Private/Analyzer.cpp, строка 167 · function

```
TUniquePtr<UE::Trace::IAnalyzer> UE::HttpInsights::MakeHttpAnalyzer(IAnalysisSession & Session,IHttpLogModel & LogModel)
```

AST · строки 167–170

```
169 Возвращает MakeUnique<FHttpAnalyzer>(Session, LogModel)
```

<a id="sym-251216"></a>

## UE::HttpInsights::GetPackageId

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 18 · function

```
FPackageId UE::HttpInsights::GetPackageId(const FIoChunkId & ChunkId)
```

AST · строки 18–23

```
20 Объявляет — FPackageId Out;
21 Вызывает FMemory::Memcpy(&Out, &ChunkId, sizeof(FPackageId))
22 Возвращает Out
```

<a id="sym-251217"></a>

## UE::HttpInsights::FPackageNameCache::Put

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 31 · function

```
void UE::HttpInsights::FPackageNameCache::Put(const FPackageId & PackageId,const TCHAR * PackageName)
```

AST · строки 31–35

```
33 Объявляет — TUniqueLock Lock(Mutex);
34 Вызывает Lookup.Add(PackageId, PackageName)
```

<a id="sym-251218"></a>

## UE::HttpInsights::FPackageNameCache::Get

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 37 · function

```
const TCHAR * UE::HttpInsights::FPackageNameCache::Get(const FIoChunkId & ChunkId) const
```

AST · строки 37–42

```
39 Объявляет — const FPackageId PackageId = GetPackageId(ChunkId);
40 Объявляет — TUniqueLock Lock(Mutex);
41 Возвращает Lookup.FindRef(PackageId)
```

<a id="sym-251219"></a>

## UE::HttpInsights::FHttpLogModel::FHttpLogModel

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 64 · prototype

```
UE::HttpInsights::FHttpLogModel::FHttpLogModel(IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0252.md#sym-251230)

<a id="sym-251220"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 66 · prototype

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FHttpDispatcherCreated && Event)
```

[Разбор связанной реализации](symbols-0252.md#sym-251231)

Комментарий исходника

```
Writer
```

<a id="sym-251221"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 67 · prototype

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FHttpCategoryCreated &&)
```

[Разбор связанной реализации](symbols-0252.md#sym-251232)

<a id="sym-251222"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 68 · prototype

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FHttpRequestStarted && Event)
```

[Разбор связанной реализации](symbols-0252.md#sym-251233)

<a id="sym-251223"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 69 · prototype

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FHttpChunkRangeAdded && Event)
```

[Разбор связанной реализации](symbols-0252.md#sym-251234)

<a id="sym-251224"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 70 · prototype

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FHttpRequestCompleted && Event)
```

[Разбор связанной реализации](symbols-0252.md#sym-251235)

<a id="sym-251225"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 71 · prototype

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FPackageIdMapped &&)
```

[Разбор связанной реализации](symbols-0252.md#sym-251236)

<a id="sym-251226"></a>

## UE::HttpInsights::FHttpLogModel::IterateLog

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 73 · prototype

```
int32 UE::HttpInsights::FHttpLogModel::IterateLog(int32 StartIndex,IHttpLogModel::FReadLogFunc &&) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251237)

Комментарий исходника

```
Reader
```

<a id="sym-251227"></a>

## UE::HttpInsights::FHttpLogModel::GetPackageName

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 74 · prototype

```
const TCHAR * UE::HttpInsights::FHttpLogModel::GetPackageName(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251240)

<a id="sym-251228"></a>

## UE::HttpInsights::FHttpLogModel::FindDispatcher

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 77 · prototype

```
const FHttpDispatcher & UE::HttpInsights::FHttpLogModel::FindDispatcher(uint64 Handle)
```

[Разбор связанной реализации](symbols-0252.md#sym-251238)

<a id="sym-251229"></a>

## UE::HttpInsights::FHttpLogModel::FindCategory

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 78 · prototype

```
const FCategory & UE::HttpInsights::FHttpLogModel::FindCategory(uint8 CategoryValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-251230"></a>

## UE::HttpInsights::FHttpLogModel::FHttpLogModel

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 92 · function

```
UE::HttpInsights::FHttpLogModel::FHttpLogModel(IAnalysisSession & InSession)
```

AST · строки 92–106

```
93 Инициализирует — : Session(InSession)
95 Вызывает Dispatchers.Add(FHttpDispatcher { .Handle = MAX_uint64, .Name = TEXT("Unknown") })
101 Вызывает Categories.Add(FCategory { .Name = TEXT("Unknown"), .Value = MAX_uint8 })
```

<a id="sym-251231"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 108 · function

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FHttpDispatcherCreated && Event)
```

AST · строки 108–115

```
110 Вызывает Dispatchers.Add(FHttpDispatcher { .Handle = Event.Dispatcher, .Name = FString(Event.Name) })
```

<a id="sym-251232"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 117 · function

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FHttpCategoryCreated && Event)
```

AST · строки 117–124

```
119 Вызывает Categories.Add(FCategory { .Name = FString(Event.Name), .Value = Event.Category })
```

<a id="sym-251233"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 126 · function

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FHttpRequestStarted && Event)
```

AST · строки 126–136

```
128 Если (FHttpRequestStarted* Pending = PendingRequests.Find(Event.Request); Pending == nullptr)
130   Вызывает PendingRequests.Add(Event.Request, MoveTemp(Event))
132 Иначе
134   Вызывает UE_LOGF(LogHttpInsights, Warning, "Request already pending")
```

<a id="sym-251234"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 138 · function

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FHttpChunkRangeAdded && Event)
```

AST · строки 138–155

```
140 Если (FHttpRequestStarted* Pending = PendingRequests.Find(Event.Request); Pending != nullptr)
142   Объявляет — FHttpChunkRange* Next = Pending->ChunkRanges;
143   Записывает в Pending->ChunkRanges значение &ChunkRanges.Add_GetRef(FHttpChunkRange { .Next = Next, .ChunkId = Event.ChunkId, .Start = Event.Start, .End = Event.End })
151 Иначе
153   Вызывает UE_LOGF(LogHttpInsights, Warning, "Failed to append chunk range info to pending request")
```

<a id="sym-251235"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 157 · function

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FHttpRequestCompleted && Event)
```

AST · строки 157–186

```
159 Если (FHttpRequestStarted* Pending = PendingRequests.Find(Event.Request); Pending != nullptr)
161   Объявляет — const uint8 CategoryValue = static_cast<uint8>(Pending->Category);
162   Объявляет — const FCategory& Category = FindCategory(CategoryValue);
164   Объявляет — TUniqueLock Lock(Mutex);
165   Вызывает Requests.Add(FHttpRequest { .Dispatcher = FindDispatcher(Pending->Dispatcher), .StartTime = Pending->StartTime, .CompletionTime = Event.CompletionTime, .StatusCode = Event.StatusCode, .ContentLength = Event.ContentLength, .SeqNo = ++SeqNo, .ChunkRanges = MoveTemp(Pending->ChunkRanges), .Host = FString(Event.Host), .Url = FString(Pending->Url), .CategoryName = &Category.Name, .Category = CategoryValue })
180   Вызывает PendingRequests.Remove(Event.Request)
182 Иначе
184   Вызывает UE_LOGF(LogHttpInsights, Warning, "Unknown completed request")
```

<a id="sym-251236"></a>

## UE::HttpInsights::FHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 188 · function

```
void UE::HttpInsights::FHttpLogModel::ProcesEvent(FPackageIdMapped && Event)
```

Передаёт управление PackageNameCache.Put с аргументами Event.PackageId, Event.PackageName. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает PackageNameCache.Put(Event.PackageId, Event.PackageName)
```

<a id="sym-251237"></a>

## UE::HttpInsights::FHttpLogModel::IterateLog

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 193 · function

```
int32 UE::HttpInsights::FHttpLogModel::IterateLog(int32 StartIndex,IHttpLogModel::FReadLogFunc && Read) const
```

AST · строки 193–210

```
195 Объявляет — int32 Index = StartIndex < 0 ? 0 : StartIndex;
197 Объявляет — TSharedLock Lock(Mutex);
199 Если (Requests.IsEmpty())
201   Возвращает INDEX_NONE
204 Цикл — for (int32 Num = Requests.Num(); Index < Num; ++Index)
206   Вызывает Read(Requests[Index])
209 Возвращает Index
```

<a id="sym-251238"></a>

## UE::HttpInsights::FHttpLogModel::FindDispatcher

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 212 · function

```
const FHttpDispatcher & UE::HttpInsights::FHttpLogModel::FindDispatcher(uint64 Handle)
```

Границы Ctags · строки 212–223

```
214 Перебор — for (const FHttpDispatcher& Dispatcher : Dispatchers)
216   Если (Dispatcher.Handle == Handle)
218     Возвращает Dispatcher
222 Возвращает Dispatchers[0]
```

<a id="sym-251239"></a>

## UE::HttpInsights::FHttpLogModel::FindCategory

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 225 · function

```
const FHttpLogModel::FCategory & UE::HttpInsights::FHttpLogModel::FindCategory(uint8 CategoryValue) const
```

Границы Ctags · строки 225–236

```
227 Перебор — for (const FCategory& Category : Categories)
229   Если (Category.Value == CategoryValue)
231     Возвращает Category
235 Возвращает Categories[0]
```

<a id="sym-251240"></a>

## UE::HttpInsights::FHttpLogModel::GetPackageName

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 238 · function

```
const TCHAR * UE::HttpInsights::FHttpLogModel::GetPackageName(const FIoChunkId & ChunkId) const
```

Возвращает результат PackageNameCache.Get с аргументами ChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает PackageNameCache.Get(ChunkId)
```

<a id="sym-251241"></a>

## UE::HttpInsights::MakeHttpLogModel

Plugins/Experimental/HttpInsights/Source/Private/Model.cpp, строка 244 · function

```
TSharedPtr<IHttpLogModel> UE::HttpInsights::MakeHttpLogModel(IAnalysisSession & Session)
```

AST · строки 244–247

```
246 Возвращает MakeShared<FHttpLogModel>(Session)
```

<a id="sym-251242"></a>

## UE::HttpInsights::IHttpLogModel::~IHttpLogModel

Plugins/Experimental/HttpInsights/Source/Private/Model.h, строка 107 · prototype

```
UE::HttpInsights::IHttpLogModel::~IHttpLogModel()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-251243"></a>

## UE::HttpInsights::IHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.h, строка 108 · prototype

```
void UE::HttpInsights::IHttpLogModel::ProcesEvent(FHttpDispatcherCreated &&)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251244"></a>

## UE::HttpInsights::IHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.h, строка 109 · prototype

```
void UE::HttpInsights::IHttpLogModel::ProcesEvent(FHttpCategoryCreated &&)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251245"></a>

## UE::HttpInsights::IHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.h, строка 110 · prototype

```
void UE::HttpInsights::IHttpLogModel::ProcesEvent(FHttpRequestStarted &&)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251246"></a>

## UE::HttpInsights::IHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.h, строка 111 · prototype

```
void UE::HttpInsights::IHttpLogModel::ProcesEvent(FHttpChunkRangeAdded &&)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251247"></a>

## UE::HttpInsights::IHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.h, строка 112 · prototype

```
void UE::HttpInsights::IHttpLogModel::ProcesEvent(FHttpRequestCompleted &&)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251248"></a>

## UE::HttpInsights::IHttpLogModel::ProcesEvent

Plugins/Experimental/HttpInsights/Source/Private/Model.h, строка 113 · prototype

```
void UE::HttpInsights::IHttpLogModel::ProcesEvent(FPackageIdMapped &&)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251249"></a>

## UE::HttpInsights::IHttpLogModel::IterateLog

Plugins/Experimental/HttpInsights/Source/Private/Model.h, строка 114 · prototype

```
int32 UE::HttpInsights::IHttpLogModel::IterateLog(int32 StartIndex,FReadLogFunc &&) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251250"></a>

## UE::HttpInsights::IHttpLogModel::GetPackageName

Plugins/Experimental/HttpInsights/Source/Private/Model.h, строка 115 · prototype

```
const TCHAR * UE::HttpInsights::IHttpLogModel::GetPackageName(const FIoChunkId &) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251251"></a>

## UE::HttpInsights::MakeHttpLogModel

Plugins/Experimental/HttpInsights/Source/Private/Model.h, строка 119 · prototype

```
TSharedPtr<IHttpLogModel> UE::HttpInsights::MakeHttpLogModel(TraceServices::IAnalysisSession & Session)
```

Реализация для этой записи пока не установлена.

<a id="sym-251252"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogHttpInsights)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-251253"></a>

## UE::HttpInsights::View::RegisterTimingProfilerExtensions

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 25 · prototype

```
void UE::HttpInsights::View::RegisterTimingProfilerExtensions(FInsightsMajorTabExtender & InOutExtender,Insights::Timing::ITimingViewExtender * TimingViewExtender)
```

[Разбор связанной реализации](symbols-0252.md#sym-251349)

<a id="sym-251254"></a>

## UE::HttpInsights::View::MakeTimingViewExtender

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 30 · prototype

```
TUniquePtr<Insights::Timing::ITimingViewExtender> UE::HttpInsights::View::MakeTimingViewExtender()
```

[Разбор связанной реализации](symbols-0252.md#sym-251351)

<a id="sym-251255"></a>

## UE::HttpInsights::MakeHttpAnalyzer

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 35 · prototype

```
TUniquePtr<UE::Trace::IAnalyzer> UE::HttpInsights::MakeHttpAnalyzer(TraceServices::IAnalysisSession & Session,class IHttpLogModel & LogModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-251256"></a>

## UE::HttpInsights::FTraceModule::~FTraceModule

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 46 · prototype

```
UE::HttpInsights::FTraceModule::~FTraceModule()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-251257"></a>

## UE::HttpInsights::FTraceModule::GetModuleInfo

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 47 · prototype

```
void UE::HttpInsights::FTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0252.md#sym-251263)

<a id="sym-251258"></a>

## UE::HttpInsights::FTraceModule::GetLoggers

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 48 · prototype

```
void UE::HttpInsights::FTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0252.md#sym-251264)

<a id="sym-251259"></a>

## UE::HttpInsights::FTraceModule::ShouldBeEnabledByDefault

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 49 · function

```
bool UE::HttpInsights::FTraceModule::ShouldBeEnabledByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-251260"></a>

## UE::HttpInsights::FTraceModule::GetCommandLineArgument

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 50 · function

```
const TCHAR * UE::HttpInsights::FTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "http". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает TEXT("http")
```

<a id="sym-251261"></a>

## UE::HttpInsights::FTraceModule::OnAnalysisBegin

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 51 · prototype

```
void UE::HttpInsights::FTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0252.md#sym-251265)

<a id="sym-251262"></a>

## UE::HttpInsights::FTraceModule::GenerateReports

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 52 · prototype

```
void UE::HttpInsights::FTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0252.md#sym-251266)

<a id="sym-251263"></a>

## UE::HttpInsights::FTraceModule::GetModuleInfo

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 61 · function

```
void UE::HttpInsights::FTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 61–65

```
63 Записывает в OutModuleInfo.Name значение ModuleName
64 Записывает в OutModuleInfo.DisplayName значение TEXT("Http")
```

<a id="sym-251264"></a>

## UE::HttpInsights::FTraceModule::GetLoggers

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 67 · function

```
void UE::HttpInsights::FTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 67–70

```
69 Вызывает OutLoggers.Add(TEXT("Http"))
```

<a id="sym-251265"></a>

## UE::HttpInsights::FTraceModule::OnAnalysisBegin

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 72 · function

```
void UE::HttpInsights::FTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

AST · строки 72–79

```
74 Объявляет — TSharedPtr<IHttpLogModel> LogModel = MakeHttpLogModel(Session);
75 Объявляет — TUniquePtr<UE::Trace::IAnalyzer> Analyzer = MakeHttpAnalyzer(Session, *LogModel);
77 Вызывает Session.AddProvider(IHttpLogModel::ProviderName, LogModel)
78 Вызывает Session.AddAnalyzer(Analyzer.Release())
```

<a id="sym-251266"></a>

## UE::HttpInsights::FTraceModule::GenerateReports

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 81 · function

```
void UE::HttpInsights::FTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 81–86

```
85 Пустое тело функции.
```

<a id="sym-251267"></a>

## UE::HttpInsights::FHttpInsightsModule::StartupModule

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 93 · prototype

```
void UE::HttpInsights::FHttpInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251270)

<a id="sym-251268"></a>

## UE::HttpInsights::FHttpInsightsModule::ShutdownModule

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 94 · prototype

```
void UE::HttpInsights::FHttpInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251271)

<a id="sym-251269"></a>

## UE::HttpInsights::FHttpInsightsModule::RegisterTimingProfilerExtensions

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 97 · prototype

```
void UE::HttpInsights::FHttpInsightsModule::RegisterTimingProfilerExtensions(FInsightsMajorTabExtender & InOutExtender)
```

[Разбор связанной реализации](symbols-0252.md#sym-251272)

<a id="sym-251270"></a>

## UE::HttpInsights::FHttpInsightsModule::StartupModule

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 104 · function

```
void UE::HttpInsights::FHttpInsightsModule::StartupModule()
```

AST · строки 104–114

```
106 Записывает в TraceModule значение MakeUnique<FTraceModule>()
107 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, TraceModule.Get())
108 Записывает в TimingViewExtender значение View::MakeTimingViewExtender()
109 Вызывает IModularFeatures::Get().RegisterModularFeature(Insights::Timing::TimingViewExtenderFeatureName, TimingViewExtender.Get())
111 Объявляет — IUnrealInsightsModule& Insights = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
112 Вызывает Insights.OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId) .AddRaw(this, &FHttpInsightsModule::RegisterTimingProfilerExtensions)
```

<a id="sym-251271"></a>

## UE::HttpInsights::FHttpInsightsModule::ShutdownModule

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 116 · function

```
void UE::HttpInsights::FHttpInsightsModule::ShutdownModule()
```

AST · строки 116–126

```
118 Если (IUnrealInsightsModule* Insights = FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights"))
120   Вызывает Insights->OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId) .RemoveAll(this)
124 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, TraceModule.Get())
125 Вызывает IModularFeatures::Get().UnregisterModularFeature(Insights::Timing::TimingViewExtenderFeatureName, TimingViewExtender.Get())
```

<a id="sym-251272"></a>

## UE::HttpInsights::FHttpInsightsModule::RegisterTimingProfilerExtensions

Plugins/Experimental/HttpInsights/Source/Private/Module.cpp, строка 128 · function

```
void UE::HttpInsights::FHttpInsightsModule::RegisterTimingProfilerExtensions(FInsightsMajorTabExtender & InOutExtender)
```

AST · строки 128–131

```
130 Вызывает View::RegisterTimingProfilerExtensions(InOutExtender, TimingViewExtender.Get())
```

<a id="sym-251273"></a>

## UE::HttpInsights::View::FHttpTimingViewSession::FHttpTimingViewSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 37 · prototype

```
UE::HttpInsights::View::FHttpTimingViewSession::FHttpTimingViewSession()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-251274"></a>

## UE::HttpInsights::View::FHttpTimingViewSession::IsValid

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 38 · function

```
bool UE::HttpInsights::View::FHttpTimingViewSession::IsValid() const
```

AST · строки 38–38

```
38 Возвращает TimingSession != nullptr && AnalysisSession != nullptr
```

<a id="sym-251275"></a>

## UE::HttpInsights::View::FHttpTimingViewSession::GetTimingViewSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 39 · function

```
ITimingViewSession & UE::HttpInsights::View::FHttpTimingViewSession::GetTimingViewSession() const
```

Границы Ctags · строки 39–39

```
39 Возвращает *TimingSession
```

<a id="sym-251276"></a>

## UE::HttpInsights::View::FHttpTimingViewSession::GetAnalysisSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 40 · function

```
const IAnalysisSession & UE::HttpInsights::View::FHttpTimingViewSession::GetAnalysisSession() const
```

Границы Ctags · строки 40–40

```
40 Возвращает *AnalysisSession
```

<a id="sym-251277"></a>

## UE::HttpInsights::View::IHttpTimingView::OnBeginSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 53 · prototype

```
void UE::HttpInsights::View::IHttpTimingView::OnBeginSession(FHttpTimingViewSession & Session)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251278"></a>

## UE::HttpInsights::View::IHttpTimingView::OnEndSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 54 · prototype

```
void UE::HttpInsights::View::IHttpTimingView::OnEndSession(FHttpTimingViewSession & Session)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251279"></a>

## UE::HttpInsights::View::IHttpTimingView::OnTickSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 55 · prototype

```
void UE::HttpInsights::View::IHttpTimingView::OnTickSession(FHttpTimingViewSession &)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251280"></a>

## UE::HttpInsights::View::FHttpTimingViewExtender::OnBeginSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 63 · prototype

```
void UE::HttpInsights::View::FHttpTimingViewExtender::OnBeginSession(ITimingViewSession & TimingViewSession)
```

[Разбор связанной реализации](symbols-0252.md#sym-251285)

<a id="sym-251281"></a>

## UE::HttpInsights::View::FHttpTimingViewExtender::OnEndSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 64 · prototype

```
void UE::HttpInsights::View::FHttpTimingViewExtender::OnEndSession(ITimingViewSession & TimingViewSession)
```

[Разбор связанной реализации](symbols-0252.md#sym-251286)

<a id="sym-251282"></a>

## UE::HttpInsights::View::FHttpTimingViewExtender::Tick

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 65 · prototype

```
void UE::HttpInsights::View::FHttpTimingViewExtender::Tick(ITimingViewSession & TimingViewSession,const IAnalysisSession & AnalysisSession)
```

[Разбор связанной реализации](symbols-0252.md#sym-251287)

<a id="sym-251283"></a>

## UE::HttpInsights::View::FHttpTimingViewExtender::AddView

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 66 · prototype

```
void UE::HttpInsights::View::FHttpTimingViewExtender::AddView(IHttpTimingView * View)
```

[Разбор связанной реализации](symbols-0252.md#sym-251288)

<a id="sym-251284"></a>

## UE::HttpInsights::View::FHttpTimingViewExtender::RemoveView

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 67 · prototype

```
void UE::HttpInsights::View::FHttpTimingViewExtender::RemoveView(IHttpTimingView * View)
```

[Разбор связанной реализации](symbols-0252.md#sym-251289)

<a id="sym-251285"></a>

## UE::HttpInsights::View::FHttpTimingViewExtender::OnBeginSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 75 · function

```
void UE::HttpInsights::View::FHttpTimingViewExtender::OnBeginSession(ITimingViewSession & TimingViewSession)
```

AST · строки 75–85

```
77 Если (TimingViewSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
79   Завершает вызов без значения
82 Вызывает check(CurrentSession.TimingSession == nullptr)
83 Вызывает check(CurrentSession.AnalysisSession == nullptr)
84 Записывает в CurrentSession.TimingSession значение &TimingViewSession
```

<a id="sym-251286"></a>

## UE::HttpInsights::View::FHttpTimingViewExtender::OnEndSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 87 · function

```
void UE::HttpInsights::View::FHttpTimingViewExtender::OnEndSession(ITimingViewSession & TimingViewSession)
```

AST · строки 87–108

```
89 Если (TimingViewSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
91   Завершает вызов без значения
94 Если (CurrentSession.TimingSession != &TimingViewSession)
96   Завершает вызов без значения
99 Если (CurrentSession.IsValid())
101   Перебор — for (IHttpTimingView* View : Views)
103     Вызывает View->OnEndSession(CurrentSession)
107 Записывает в CurrentSession значение FHttpTimingViewSession()
```

<a id="sym-251287"></a>

## UE::HttpInsights::View::FHttpTimingViewExtender::Tick

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 110 · function

```
void UE::HttpInsights::View::FHttpTimingViewExtender::Tick(ITimingViewSession & TimingViewSession,const IAnalysisSession & AnalysisSession)
```

AST · строки 110–135

```
112 Если (TimingViewSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
114   Завершает вызов без значения
117 Если (CurrentSession.TimingSession != &TimingViewSession)
119   Завершает вызов без значения
122 Если (CurrentSession.AnalysisSession == nullptr)
124   Записывает в CurrentSession.AnalysisSession значение &AnalysisSession
125   Перебор — for (IHttpTimingView* View : Views)
127     Вызывает View->OnBeginSession(CurrentSession)
131 Перебор — for (IHttpTimingView* View : Views)
133   Вызывает View->OnTickSession(CurrentSession)
```

<a id="sym-251288"></a>

## UE::HttpInsights::View::FHttpTimingViewExtender::AddView

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 137 · function

```
void UE::HttpInsights::View::FHttpTimingViewExtender::AddView(IHttpTimingView * View)
```

AST · строки 137–144

```
139 Вызывает Views.Add(View)
140 Если (CurrentSession.IsValid())
142   Вызывает View->OnBeginSession(CurrentSession)
```

<a id="sym-251289"></a>

## UE::HttpInsights::View::FHttpTimingViewExtender::RemoveView

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 146 · function

```
void UE::HttpInsights::View::FHttpTimingViewExtender::RemoveView(IHttpTimingView * View)
```

Передаёт управление Views.Remove с аргументами View. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает Views.Remove(View)
```

<a id="sym-251290"></a>

## UE::HttpInsights::View::FHttpRequestViewModelData::FHttpRequestViewModelData

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 154 · function

```
UE::HttpInsights::View::FHttpRequestViewModelData::FHttpRequestViewModelData(const IHttpLogModel & InModel,const FHttpRequest & InRequest)
```

AST · строки 154–169

```
155 Инициализирует — : Model(InModel) , Request(InRequest) , FullUrl(InRequest.Host / InRequest.Url)
159 Записывает в StatusColor значение Request.StatusCode > 199 && Request.StatusCode < 300 ? FLinearColor::Green : FLinearColor::Red
164 Записывает в CategoryColor значение InRequest.Category == 0 ? FLinearColor(1.0f, 0.0f, 1.0f) : InRequest.Category == 1 ? FLinearColor(0.0f, 1.0f, 1.0f) : FLinearColor::Gray
```

<a id="sym-251291"></a>

## UE::HttpInsights::View::FHttpRequestViewModelData::HasChunkRanges

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 171 · function

```
bool UE::HttpInsights::View::FHttpRequestViewModelData::HasChunkRanges() const
```

Результат определяет оператор != для левого операнда Request.ChunkRanges и правого операнда nullptr.

AST · строки 171–171

```
171 Возвращает Request.ChunkRanges != nullptr
```

<a id="sym-251292"></a>

## UE::HttpInsights::View::FHttpRequestViewModelData::MatchesText

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 172 · prototype

```
bool UE::HttpInsights::View::FHttpRequestViewModelData::MatchesText(const FString & SearchText)
```

[Разбор связанной реализации](symbols-0252.md#sym-251294)

<a id="sym-251293"></a>

## UE::HttpInsights::View::FHttpRequestViewModelData::GetChunkRangeText

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 173 · prototype

```
FText UE::HttpInsights::View::FHttpRequestViewModelData::GetChunkRangeText(const FHttpChunkRange & ChunkRange) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251295)

<a id="sym-251294"></a>

## UE::HttpInsights::View::FHttpRequestViewModelData::MatchesText

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 184 · function

```
bool UE::HttpInsights::View::FHttpRequestViewModelData::MatchesText(const FString & SearchText)
```

AST · строки 184–200

```
186 Цикл — for (FHttpChunkRange* It = Request.ChunkRanges; It != nullptr; It = It->Next)
188   Если (const TCHAR* PackageName = Model.GetPackageName(It->ChunkId))
191     Объявляет — FString Tmp(PackageName);
192     Если (Tmp.Contains(SearchText))
194       Возвращает true
199 Возвращает false
```

<a id="sym-251295"></a>

## UE::HttpInsights::View::FHttpRequestViewModelData::GetChunkRangeText

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 202 · function

```
FText UE::HttpInsights::View::FHttpRequestViewModelData::GetChunkRangeText(const FHttpChunkRange & ChunkRange) const
```

AST · строки 202–222

```
204 Если (const TCHAR* PackageName = Model.GetPackageName(ChunkRange.ChunkId))
206   Возвращает FText::FromString( FString::Printf(TEXT("%s [%s] [%u - %u] %s"), PackageName, *LexToString(ChunkRange.ChunkId.GetChunkType()), ChunkRange.Start, ChunkRange.End, *FText::AsMemory(ChunkRange.End - ChunkRange.Start).ToString()))
213 Иначе
215   Возвращает FText::FromString( FString::Printf(TEXT("%s [%s] [%u - %u] %s"), *LexToString(ChunkRange.ChunkId), *LexToString(ChunkRange.ChunkId.GetChunkType()), ChunkRange.Start, ChunkRange.End, *FText::AsMemory(ChunkRange.End - ChunkRange.Start).ToString()))
```

<a id="sym-251296"></a>

## UE::HttpInsights::View::SHttpRequestTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 238 · function

```
UE::HttpInsights::View::SHttpRequestTableRow::SLATE_BEGIN_ARGS(SHttpRequestTableRow)
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-251297"></a>

## UE::HttpInsights::View::SHttpRequestTableRow::SLATE_END_ARGS

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 239 · function

```
UE::HttpInsights::View::SHttpRequestTableRow::SLATE_END_ARGS()
```

Границы Ctags · строки 239–248

```
246 Записывает в ViewModel значение InViewModel
247 Вызывает Super::Construct(Super::FArguments().Padding(1.0f), OwnerTable)
```

<a id="sym-251298"></a>

## UE::HttpInsights::View::SHttpRequestTableRow::CreateHeaderRow

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 250 · prototype

```
TSharedPtr<SHeaderRow> UE::HttpInsights::View::SHttpRequestTableRow::CreateHeaderRow()
```

[Разбор связанной реализации](symbols-0252.md#sym-251300)

<a id="sym-251299"></a>

## UE::HttpInsights::View::SHttpRequestTableRow::GenerateWidgetForColumn

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 252 · prototype

```
TSharedRef<SWidget> UE::HttpInsights::View::SHttpRequestTableRow::GenerateWidgetForColumn(const FName & Column)
```

[Разбор связанной реализации](symbols-0252.md#sym-251301)

<a id="sym-251300"></a>

## UE::HttpInsights::View::SHttpRequestTableRow::CreateHeaderRow

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 257 · function

```
TSharedPtr<SHeaderRow> UE::HttpInsights::View::SHttpRequestTableRow::CreateHeaderRow()
```

AST · строки 257–282

```
259 Возвращает SNew(SHeaderRow) +SHeaderRow::Column(TimeColumn) .DefaultLabel(FText::FromString("Time")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FixedWidth(64) +SHeaderRow::Column(StatusColumn) .DefaultLabel(LOCTEXT("StatusColumnName", "Status")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FixedWidth(64) +SHeaderRow::Column(DurationColumn) .DefaultLabel(LOCTEXT("DurationColumnName", "Duration")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FixedWidth(72) +SHeaderRow::Column(ContentLengthColumn) .DefaultLabel(LOCTEXT("ContentLengthColumnName", "Content-Length")) .HAlignHeader(EHorizontalAlignment::HAlign_Left) .FixedWidth(128) +SHeaderRow::Column(UrlColumn) .DefaultLabel(LOCTEXT("UrlColumnName", "Url")) .HAlignHeader(EHorizontalAlignment::HAlign_Left) +SHeaderRow::Column(CategoryColumn) .DefaultLabel(LOCTEXT("CategoryColumnName", "Category")) .HAlignHeader(EHorizontalAlignment::HAlign_Center)
```

<a id="sym-251301"></a>

## UE::HttpInsights::View::SHttpRequestTableRow::GenerateWidgetForColumn

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 285 · function

```
TSharedRef<SWidget> UE::HttpInsights::View::SHttpRequestTableRow::GenerateWidgetForColumn(const FName & Column)
```

AST · строки 285–370

```
287 Объявляет — const float PaddingLeft = 12.0f;
289 Если (Column == TimeColumn)
291   Возвращает SNew(SBox) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FText::AsTimespan(FTimespan::FromSeconds(ViewModel->Request.CompletionTime))) ]
298 Иначе
298   Если (Column == StatusColumn)
300     Возвращает SNew(SBox) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FText::AsNumber(ViewModel->Request.StatusCode)) .ColorAndOpacity(ViewModel->StatusColor) ]
308   Иначе
308     Если (Column == DurationColumn)
310       Возвращает SNew(SBox) .HAlign(HAlign_Left) .Padding(PaddingLeft, 0, 0, 0) [ SNew(STextBlock) .Text(FText::AsNumber(ViewModel->Request.CompletionTime - ViewModel->Request.StartTime)) ]
318     Иначе
318       Если (Column == ContentLengthColumn)
320         Возвращает SNew(SBox) .HAlign(HAlign_Left) .Padding(PaddingLeft, 0, 0, 0) [ SNew(STextBlock) .Text(FText::AsMemory(ViewModel->Request.ContentLength)) ]
328       Иначе
328         Если (Column == UrlColumn)
330           Если (ViewModel->HasChunkRanges())
332             Объявляет — TSharedRef<SVerticalBox> Vertical = SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString(ViewModel->FullUrl)) ];
339             Цикл — for (FHttpChunkRange* It = ViewModel->Request.ChunkRanges; It != nullptr; It = It->Next)
341               Операция — Vertical->AddSlot() [ SNew(STextBlock) .Text(ViewModel->GetChunkRangeText(*It)) ]
348             Возвращает SNew(SBox).Padding(PaddingLeft, 0, 0, 0)[Vertical]
351           Возвращает SNew(SBox) .Padding(PaddingLeft, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromString(ViewModel->FullUrl)) ]
358         Иначе
358           Если (Column == CategoryColumn)
360             Возвращает SNew(SBox) .Padding(PaddingLeft, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromString(*ViewModel->Request.CategoryName)) .ColorAndOpacity(ViewModel->CategoryColor) ]
369 Возвращает SNullWidget::NullWidget
```

<a id="sym-251302"></a>

## UE::HttpInsights::View::SHttpRequestTableView::SLATE_BEGIN_ARGS

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 379 · function

```
UE::HttpInsights::View::SHttpRequestTableView::SLATE_BEGIN_ARGS(SHttpRequestTableView)
```

AST · строки 379–379

```
379 Пустое тело функции.
```

<a id="sym-251303"></a>

## UE::HttpInsights::View::SHttpRequestTableView::SLATE_ARGUMENT

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 380 · prototype

```
UE::HttpInsights::View::SHttpRequestTableView::SLATE_ARGUMENT(TArray<FHttpRequestViewModel> *,ListItemsSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-251304"></a>

## UE::HttpInsights::View::SHttpRequestTableView::Refresh

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 384 · prototype

```
void UE::HttpInsights::View::SHttpRequestTableView::Refresh()
```

[Разбор связанной реализации](symbols-0252.md#sym-251310)

<a id="sym-251305"></a>

## UE::HttpInsights::View::SHttpRequestTableView::OnMouseWheel

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 387 · prototype

```
FReply UE::HttpInsights::View::SHttpRequestTableView::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0252.md#sym-251311)

<a id="sym-251306"></a>

## UE::HttpInsights::View::SHttpRequestTableView::OnKeyDown

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 388 · prototype

```
FReply UE::HttpInsights::View::SHttpRequestTableView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0252.md#sym-251312)

<a id="sym-251307"></a>

## UE::HttpInsights::View::SHttpRequestTableView::HandleUserScrolled

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 389 · prototype

```
void UE::HttpInsights::View::SHttpRequestTableView::HandleUserScrolled(double Offset)
```

[Разбор связанной реализации](symbols-0252.md#sym-251313)

<a id="sym-251308"></a>

## UE::HttpInsights::View::SHttpRequestTableView::OnGenerateRow

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 390 · function

```
TSharedRef<ITableRow> UE::HttpInsights::View::SHttpRequestTableView::OnGenerateRow(FHttpRequestViewModel ViewModel,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SHttpRequestTableRow, OwnerTable, ViewModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает SNew(SHttpRequestTableRow, OwnerTable, ViewModel)
```

<a id="sym-251309"></a>

## UE::HttpInsights::View::SHttpRequestTableView::Construct

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 399 · function

```
void UE::HttpInsights::View::SHttpRequestTableView::Construct(const FArguments & InArgs)
```

AST · строки 399–410

```
401 Вызывает Super::Construct ( Super::FArguments() .ScrollbarVisibility(EVisibility::Visible) .ListItemsSource(InArgs._ListItemsSource) .OnGenerateRow(this, &SHttpRequestTableView::OnGenerateRow) .HeaderRow(SHttpRequestTableRow::CreateHeaderRow()) .OnListViewScrolled(this, &SHttpRequestTableView::HandleUserScrolled) )
```

<a id="sym-251310"></a>

## UE::HttpInsights::View::SHttpRequestTableView::Refresh

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 412 · function

```
void UE::HttpInsights::View::SHttpRequestTableView::Refresh()
```

AST · строки 412–419

```
414 Вызывает Super::RequestListRefresh()
415 Если (bAutoScroll)
417   Вызывает Super::ScrollToBottom()
```

<a id="sym-251311"></a>

## UE::HttpInsights::View::SHttpRequestTableView::OnMouseWheel

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 421 · function

```
FReply UE::HttpInsights::View::SHttpRequestTableView::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 421–425

```
423 Записывает в bAutoScroll значение false
424 Возвращает Super::OnMouseWheel(InGeometry, InMouseEvent)
```

<a id="sym-251312"></a>

## UE::HttpInsights::View::SHttpRequestTableView::OnKeyDown

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 427 · function

```
FReply UE::HttpInsights::View::SHttpRequestTableView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 427–434

```
429 Если (bAutoScroll == false)
431   Записывает в bAutoScroll значение InKeyEvent.GetKey() == EKeys::PageDown
433 Возвращает Super::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-251313"></a>

## UE::HttpInsights::View::SHttpRequestTableView::HandleUserScrolled

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 436 · function

```
void UE::HttpInsights::View::SHttpRequestTableView::HandleUserScrolled(double Offset)
```

AST · строки 436–442

```
438 Если (bAutoScroll && IsUserScrolling())
440   Записывает в bAutoScroll значение false
```

<a id="sym-251314"></a>

## UE::HttpInsights::View::SHttpFilterBar::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 459 · prototype

```
UE::HttpInsights::View::SHttpFilterBar::DECLARE_MULTICAST_DELEGATE(FFilterChangedDelegate)
```

Явное объявление · строки 459–459

```
Объявляет многоадресный делегат. Аргументы объявления — (FFilterChangedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-251315"></a>

## UE::HttpInsights::View::SHttpFilterBar::SLATE_BEGIN_ARGS

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 461 · function

```
UE::HttpInsights::View::SHttpFilterBar::SLATE_BEGIN_ARGS(SHttpFilterBar)
```

AST · строки 461–461

```
461 Пустое тело функции.
```

<a id="sym-251316"></a>

## UE::HttpInsights::View::SHttpFilterBar::SLATE_END_ARGS

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 462 · prototype

```
UE::HttpInsights::View::SHttpFilterBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-251317"></a>

## UE::HttpInsights::View::SHttpFilterBar::SetSelectedTimeRange

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 464 · prototype

```
void UE::HttpInsights::View::SHttpFilterBar::SetSelectedTimeRange(FDoubleInterval TimeRange)
```

[Разбор связанной реализации](symbols-0252.md#sym-251325)

<a id="sym-251318"></a>

## UE::HttpInsights::View::SHttpFilterBar::ShouldFilter

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 465 · prototype

```
bool UE::HttpInsights::View::SHttpFilterBar::ShouldFilter(const FHttpRequestViewModel & Vm) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251326)

<a id="sym-251319"></a>

## UE::HttpInsights::View::SHttpFilterBar::OnFilterChanged

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 466 · function

```
FFilterChangedDelegate & UE::HttpInsights::View::SHttpFilterBar::OnFilterChanged()
```

Границы Ctags · строки 466–466

```
466 Возвращает FilterChanged
```

<a id="sym-251320"></a>

## UE::HttpInsights::View::SHttpFilterBar::UpdateCategoryFilter

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 469 · prototype

```
void UE::HttpInsights::View::SHttpFilterBar::UpdateCategoryFilter(EHttpCategoryFilter Filter)
```

[Разбор связанной реализации](symbols-0252.md#sym-251328)

<a id="sym-251321"></a>

## UE::HttpInsights::View::SHttpFilterBar::IsCategoryFilterEnabled

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 470 · prototype

```
bool UE::HttpInsights::View::SHttpFilterBar::IsCategoryFilterEnabled(EHttpCategoryFilter Filer)
```

[Разбор связанной реализации](symbols-0252.md#sym-251329)

<a id="sym-251322"></a>

## UE::HttpInsights::View::SHttpFilterBar::HandleSearchTextChanged

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 471 · prototype

```
void UE::HttpInsights::View::SHttpFilterBar::HandleSearchTextChanged(const FText & NewSearchText)
```

[Разбор связанной реализации](symbols-0252.md#sym-251330)

<a id="sym-251323"></a>

## UE::HttpInsights::View::SHttpFilterBar::MakeCategoryMenu

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 472 · prototype

```
TSharedRef<SWidget> UE::HttpInsights::View::SHttpFilterBar::MakeCategoryMenu()
```

[Разбор связанной реализации](symbols-0252.md#sym-251327)

<a id="sym-251324"></a>

## UE::HttpInsights::View::SHttpFilterBar::Construct

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 481 · function

```
void UE::HttpInsights::View::SHttpFilterBar::Construct(const FArguments & Args)
```

AST · строки 481–519

```
483 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
484 Вызывает ToolbarBuilder.BeginSection("Filters")
486 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SHttpFilterBar::MakeCategoryMenu), LOCTEXT("HttpCategoryText", "Category Filter"), LOCTEXT("HttpThresholdToolTip", "Filter HTTP request by category."), FSlateIcon(), false )
495 Вызывает ToolbarBuilder.EndSection()
497 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ToolbarBuilder.MakeWidget() ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SBox) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(FMargin(11.0f, 0.0f)) [ SAssignNew(SearchTextBox, SEditableTextBox) .HintText(NSLOCTEXT("HttpRequestSearchBox", "Search", "Search...")) .SelectAllTextWhenFocused(true) .OnTextChanged(this, &SHttpFilterBar::HandleSearchTextChanged) ] ] ]
```

<a id="sym-251325"></a>

## UE::HttpInsights::View::SHttpFilterBar::SetSelectedTimeRange

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 521 · function

```
void UE::HttpInsights::View::SHttpFilterBar::SetSelectedTimeRange(FDoubleInterval TimeRange)
```

AST · строки 521–525

```
523 Записывает в CurrentTimeRange значение TimeRange
524 Вызывает FilterChanged.Broadcast()
```

<a id="sym-251326"></a>

## UE::HttpInsights::View::SHttpFilterBar::ShouldFilter

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 527 · function

```
bool UE::HttpInsights::View::SHttpFilterBar::ShouldFilter(const FHttpRequestViewModel & Vm) const
```

AST · строки 527–559

```
530 Если (!EnumHasAnyFlags(CurrentCategoryFilter, EHttpCategoryFilter::Streaming) && Vm->Request.Category == 0)
532   Возвращает true
535 Если (!EnumHasAnyFlags(CurrentCategoryFilter, EHttpCategoryFilter::Install) && Vm->Request.Category == 1)
537   Возвращает true
540 Если (CurrentTimeRange.IsValid())
542   Если (CurrentTimeRange.Contains(Vm->Request.CompletionTime) == false)
544     Возвращает true
548 Объявляет — const FText SearchText = SearchTextBox->GetText();
549 Если (SearchText.IsEmpty() == false)
551   Объявляет — const FString Text = SearchText.ToString();
552   Если (Vm->MatchesText(Text) == false)
554     Возвращает true
558 Возвращает false
```

<a id="sym-251327"></a>

## UE::HttpInsights::View::SHttpFilterBar::MakeCategoryMenu

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 561 · function

```
TSharedRef<SWidget> UE::HttpInsights::View::SHttpFilterBar::MakeCategoryMenu()
```

AST · строки 561–607

```
563 Операция — struct FCategoryFilter { EHttpCategoryFilter Value; FText Label; FText ToolTip; }
570 Объявляет — const FCategoryFilter Filters[] { { EHttpCategoryFilter::Streaming, LOCTEXT("HttpCategoryMenuStreaming", "Streaming"), LOCTEXT("HttpCategoryStreaming_Tooltip", "Filter HTTP requests by Streaming category.") }, { EHttpCategoryFilter::Install, LOCTEXT("HttpCategoryMenuInstall", "Install"), LOCTEXT("HttpCategoryInstall_Tooltip", "Filter HTTP requests by Install category.") } };
584 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, false, &FCoreStyle::Get(), false);
585 Вызывает MenuBuilder.BeginSection("HttpCategory")
586 Цикл — for (int32 Idx = 0, Count = UE_ARRAY_COUNT(Filters); Idx < Count; ++Idx)
588   Объявляет — const FCategoryFilter& Filter = Filters[Idx];
589   Объявляет — const TSharedRef<SWidget> TextBlock = SNew(STextBlock) .Text(Filter.Label);
593   Вызывает MenuBuilder.AddMenuEntry( FUIAction( FExecuteAction::CreateSP(this, &SHttpFilterBar::UpdateCategoryFilter, Filter.Value), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SHttpFilterBar::IsCategoryFilterEnabled, Filter.Value)), TextBlock, NAME_None, Filter.ToolTip, EUserInterfaceActionType::Check )
604 Вызывает MenuBuilder.EndSection()
606 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-251328"></a>

## UE::HttpInsights::View::SHttpFilterBar::UpdateCategoryFilter

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 609 · function

```
void UE::HttpInsights::View::SHttpFilterBar::UpdateCategoryFilter(EHttpCategoryFilter Filter)
```

AST · строки 609–621

```
611 Если (EnumHasAnyFlags(CurrentCategoryFilter, Filter))
613   Вызывает EnumRemoveFlags(CurrentCategoryFilter, Filter)
615 Иначе
617   Вызывает EnumAddFlags(CurrentCategoryFilter, Filter)
620 Вызывает FilterChanged.Broadcast()
```

<a id="sym-251329"></a>

## UE::HttpInsights::View::SHttpFilterBar::IsCategoryFilterEnabled

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 623 · function

```
bool UE::HttpInsights::View::SHttpFilterBar::IsCategoryFilterEnabled(EHttpCategoryFilter Filter)
```

Возвращает результат EnumHasAnyFlags с аргументами CurrentCategoryFilter, Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает EnumHasAnyFlags(CurrentCategoryFilter, Filter)
```

<a id="sym-251330"></a>

## UE::HttpInsights::View::SHttpFilterBar::HandleSearchTextChanged

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 628 · function

```
void UE::HttpInsights::View::SHttpFilterBar::HandleSearchTextChanged(const FText & NewSearchText)
```

Передаёт управление FilterChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 628–631

```
630 Вызывает FilterChanged.Broadcast()
```

<a id="sym-251331"></a>

## UE::HttpInsights::View::SHttpInsightsTab::SLATE_BEGIN_ARGS

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 641 · function

```
UE::HttpInsights::View::SHttpInsightsTab::SLATE_BEGIN_ARGS(SHttpInsightsTab)
```

AST · строки 641–641

```
641 Пустое тело функции.
```

<a id="sym-251332"></a>

## UE::HttpInsights::View::SHttpInsightsTab::SLATE_ARGUMENT

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 642 · prototype

```
UE::HttpInsights::View::SHttpInsightsTab::SLATE_ARGUMENT(FHttpTimingViewExtender *,TimingViewExtender)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-251333"></a>

## UE::HttpInsights::View::SHttpInsightsTab::Construct

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 645 · prototype

```
void UE::HttpInsights::View::SHttpInsightsTab::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0252.md#sym-251341)

<a id="sym-251334"></a>

## UE::HttpInsights::View::SHttpInsightsTab::OnBeginSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 647 · prototype

```
void UE::HttpInsights::View::SHttpInsightsTab::OnBeginSession(FHttpTimingViewSession & Session)
```

[Разбор связанной реализации](symbols-0252.md#sym-251343)

<a id="sym-251335"></a>

## UE::HttpInsights::View::SHttpInsightsTab::OnEndSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 648 · prototype

```
void UE::HttpInsights::View::SHttpInsightsTab::OnEndSession(FHttpTimingViewSession & Session)
```

[Разбор связанной реализации](symbols-0252.md#sym-251344)

<a id="sym-251336"></a>

## UE::HttpInsights::View::SHttpInsightsTab::OnTickSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 649 · function

```
void UE::HttpInsights::View::SHttpInsightsTab::OnTickSession(FHttpTimingViewSession & Session)
```

AST · строки 649–649

```
649 Пустое тело функции.
```

<a id="sym-251337"></a>

## UE::HttpInsights::View::SHttpInsightsTab::Tick

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 650 · prototype

```
void UE::HttpInsights::View::SHttpInsightsTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0252.md#sym-251345)

<a id="sym-251338"></a>

## UE::HttpInsights::View::SHttpInsightsTab::OnTimeMarkerChanged

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 653 · prototype

```
void UE::HttpInsights::View::SHttpInsightsTab::OnTimeMarkerChanged(ETimeChangedFlags Flags,double TimeMarker)
```

[Разбор связанной реализации](symbols-0252.md#sym-251347)

<a id="sym-251339"></a>

## UE::HttpInsights::View::SHttpInsightsTab::OnTimeSelectionChanged

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 654 · prototype

```
void UE::HttpInsights::View::SHttpInsightsTab::OnTimeSelectionChanged(ETimeChangedFlags Flags,double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0252.md#sym-251348)

<a id="sym-251340"></a>

## UE::HttpInsights::View::SHttpInsightsTab::~SHttpInsightsTab

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 668 · function

```
UE::HttpInsights::View::SHttpInsightsTab::~SHttpInsightsTab()
```

AST · строки 668–682

```
670 Если (CurrentSession != nullptr)
672   Вызывает CurrentSession->GetTimingViewSession() .OnTimeMarkerChanged().RemoveAll(this)
674   Вызывает CurrentSession->GetTimingViewSession() .OnSelectionChanged().RemoveAll(this)
678 Если (TimingViewExtender != nullptr)
680   Вызывает TimingViewExtender->RemoveView(this)
```

<a id="sym-251341"></a>

## UE::HttpInsights::View::SHttpInsightsTab::Construct

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 684 · function

```
void UE::HttpInsights::View::SHttpInsightsTab::Construct(const FArguments & InArgs)
```

AST · строки 684–709

```
686 Записывает в TimingViewExtender значение InArgs._TimingViewExtender
687 Вызывает check(TimingViewExtender != nullptr)
689 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FilterBar, SHttpFilterBar) ] +SVerticalBox::Slot() [ SAssignNew(RequestTable, SHttpRequestTableView) .ListItemsSource(&HttpRequests) ] ]
704 Вызывает TimingViewExtender->AddView(this)
705 Вызывает FilterBar->OnFilterChanged().AddLambda([this] { bFilterChanged = true; })
```

<a id="sym-251342"></a>

## UE::HttpInsights::View::SHttpInsightsTab::Construct::__anonedcfd4c10102

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 706 · function

```
UE::HttpInsights::View::SHttpInsightsTab::Construct::__anonedcfd4c10102
```

Лямбда AST · строки 706–708

```
705 Захват лямбды — [this]
707 Записывает в bFilterChanged значение true
```

<a id="sym-251343"></a>

## UE::HttpInsights::View::SHttpInsightsTab::OnBeginSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 711 · function

```
void UE::HttpInsights::View::SHttpInsightsTab::OnBeginSession(FHttpTimingViewSession & Session)
```

AST · строки 711–719

```
713 Вызывает check(CurrentSession == nullptr)
714 Записывает в CurrentSession значение &Session
715 Вызывает CurrentSession->GetTimingViewSession() .OnTimeMarkerChanged().AddRaw(this, &SHttpInsightsTab::OnTimeMarkerChanged)
717 Вызывает CurrentSession->GetTimingViewSession() .OnSelectionChanged().AddRaw(this, &SHttpInsightsTab::OnTimeSelectionChanged)
```

<a id="sym-251344"></a>

## UE::HttpInsights::View::SHttpInsightsTab::OnEndSession

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 721 · function

```
void UE::HttpInsights::View::SHttpInsightsTab::OnEndSession(FHttpTimingViewSession & Session)
```

AST · строки 721–733

```
723 Если (CurrentSession == &Session)
725   Вызывает CurrentSession->GetTimingViewSession() .OnTimeMarkerChanged().RemoveAll(this)
727   Вызывает CurrentSession->GetTimingViewSession() .OnSelectionChanged().RemoveAll(this)
729   Записывает в CurrentSession значение nullptr
730   Вызывает HttpRequests.Empty()
731   Вызывает AllHttpRequests.Empty()
```

<a id="sym-251345"></a>

## UE::HttpInsights::View::SHttpInsightsTab::Tick

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 735 · function

```
void UE::HttpInsights::View::SHttpInsightsTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 735–781

```
737 Если (CurrentSession == nullptr)
739   Вызывает HttpRequests.Empty()
740   Завершает вызов без значения
743 Объявляет — const IHttpLogModel* HttpLog = CurrentSession->GetAnalysisSession().ReadProvider<IHttpLogModel>(IHttpLogModel::ProviderName);
744 Если (HttpLog == nullptr)
746   Вызывает HttpRequests.Empty()
747   Завершает вызов без значения
750 Объявляет — const int32 Num = AllHttpRequests.Num();
751 Объявляет — const int32 NewNum = HttpLog->IterateLog(Num, [this, HttpLog](const FHttpRequest& Request) { FHttpRequestViewModel Vm = MakeShared<FHttpRequestViewModelData>(*HttpLog, Request); AllHttpRequests.Add(Vm); if (!bFilterChanged && FilterBar->ShouldFilter(Vm) == false) { HttpRequests.Add(Vm); } });
762 Объявляет — const bool bRefresh = bFilterChanged || (Num != NewNum);
764 Если (bFilterChanged)
766   Записывает в bFilterChanged значение false
767   Вызывает HttpRequests.Empty(AllHttpRequests.Num())
768   Перебор — for (const FHttpRequestViewModel& Request : AllHttpRequests)
770     Если (FilterBar->ShouldFilter(Request) == false)
772       Вызывает HttpRequests.Add(Request)
777 Если (bRefresh)
779   Вызывает RequestTable->Refresh()
```

<a id="sym-251346"></a>

## UE::HttpInsights::View::SHttpInsightsTab::Tick::__anonedcfd4c10202

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 752 · function

```
UE::HttpInsights::View::SHttpInsightsTab::Tick::__anonedcfd4c10202(const FHttpRequest& Request)
```

Лямбда AST · строки 752–760

```
751 Захват лямбды — [this, HttpLog]
753 Объявляет — FHttpRequestViewModel Vm = MakeShared<FHttpRequestViewModelData>(*HttpLog, Request);
754 Вызывает AllHttpRequests.Add(Vm)
756 Если (!bFilterChanged && FilterBar->ShouldFilter(Vm) == false)
758   Вызывает HttpRequests.Add(Vm)
```

<a id="sym-251347"></a>

## UE::HttpInsights::View::SHttpInsightsTab::OnTimeMarkerChanged

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 783 · function

```
void UE::HttpInsights::View::SHttpInsightsTab::OnTimeMarkerChanged(ETimeChangedFlags Flags,double TimeMarker)
```

AST · строки 783–786

```
784 Пустое тело функции.
```

<a id="sym-251348"></a>

## UE::HttpInsights::View::SHttpInsightsTab::OnTimeSelectionChanged

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 788 · function

```
void UE::HttpInsights::View::SHttpInsightsTab::OnTimeSelectionChanged(ETimeChangedFlags Flags,double StartTime,double EndTime)
```

AST · строки 788–795

```
790 Если (Flags == UE::Insights::Timing::ETimeChangedFlags::None)
792   Объявляет — const bool bValidRange = (EndTime > StartTime) && !FMath::IsNearlyEqual(StartTime, EndTime);
793   Вызывает FilterBar->SetSelectedTimeRange(bValidRange ? FDoubleInterval(StartTime, EndTime) : FDoubleInterval())
```

<a id="sym-251349"></a>

## UE::HttpInsights::View::RegisterTimingProfilerExtensions

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 798 · function

```
void UE::HttpInsights::View::RegisterTimingProfilerExtensions(FInsightsMajorTabExtender & InOutExtender,Insights::Timing::ITimingViewExtender * TimingViewExtender)
```

AST · строки 798–819

```
802 Объявляет — FMinorTabConfig& MinorTabConfig = InOutExtender.AddMinorTabConfig();
804 Записывает в MinorTabConfig.TabId значение SHttpInsightsTab::TabId
805 Записывает в MinorTabConfig.TabLabel значение LOCTEXT("HttpInsightsTabTitle", "HTTP Insights")
806 Записывает в MinorTabConfig.TabTooltip значение LOCTEXT("HttpInsightsTabTitleTooltip", "View and diagnose HTTP traffic.")
807 Записывает в MinorTabConfig.TabIcon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Plugin.TreeItem")
808 Записывает в MinorTabConfig.WorkspaceGroup значение InOutExtender.GetWorkspaceGroup()
809 Записывает в MinorTabConfig.OnSpawnTab значение FOnSpawnTab::CreateLambda([TimingViewExtender](const FSpawnTabArgs& Args) { return SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SNew(SHttpInsightsTab) .TimingViewExtender(reinterpret_cast<FHttpTimingViewExtender*>(TimingViewExtender)) ]; })
```

<a id="sym-251350"></a>

## UE::HttpInsights::View::RegisterTimingProfilerExtensions::__anonedcfd4c10302

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 810 · function

```
UE::HttpInsights::View::RegisterTimingProfilerExtensions::__anonedcfd4c10302(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 810–818

```
809 Захват лямбды — [TimingViewExtender]
811 Возвращает SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SNew(SHttpInsightsTab) .TimingViewExtender(reinterpret_cast<FHttpTimingViewExtender*>(TimingViewExtender)) ]
```

<a id="sym-251351"></a>

## UE::HttpInsights::View::MakeTimingViewExtender

Plugins/Experimental/HttpInsights/Source/Private/View.cpp, строка 822 · function

```
TUniquePtr<Insights::Timing::ITimingViewExtender> UE::HttpInsights::View::MakeTimingViewExtender()
```

AST · строки 822–825

```
824 Возвращает MakeUnique<FHttpTimingViewExtender>()
```

<a id="sym-251352"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/HttpInsights/Source/Public/HttpInsights/ModuleInterface.h, строка 11 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogHttpInsights,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-251353"></a>

## AImagePlate::AImagePlate

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlate.cpp, строка 8 · function

```
AImagePlate::AImagePlate(const FObjectInitializer & Init)
```

AST · строки 8–13

```
9 Инициализирует — : Super(Init)
11 Записывает в ImagePlate значение Init.CreateDefaultSubobject<UImagePlateComponent>(this, "ImagePlateComponent")
12 Записывает в RootComponent значение ImagePlate
```

<a id="sym-251354"></a>

## __anon0b5f192a0111::FImagePlateIndexBuffer::InitRHI

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 42 · function

```
void __anon0b5f192a0111::FImagePlateIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 42–45

```
44 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FImagePlateIndexBuffer"), EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource, MakeConstArrayView(Indices))
```

<a id="sym-251355"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::GetTypeHash

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 52 · function

```
SIZE_T __anon0b5f192a0111::FImagePlateSceneProxy::GetTypeHash() const
```

AST · строки 52–56

```
54 Объявляет — static size_t UniquePointer;
55 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-251356"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::FImagePlateSceneProxy

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 59 · function

```
__anon0b5f192a0111::FImagePlateSceneProxy::FImagePlateSceneProxy(UImagePlateComponent * InComponent)
```

AST · строки 59–72

```
60 Инициализирует — : FPrimitiveSceneProxy(InComponent) , VertexFactory(GetScene().GetFeatureLevel(), "FImagePlateSceneProxy")
63 Записывает в Material значение InComponent->GetPlate().DynamicMaterial ? InComponent->GetPlate().DynamicMaterial : InComponent->GetPlate().Material
64 Если (Material)
66   Обновляет MaterialRelevance операцией |= с Material->GetRelevance_Concurrent(GetScene().GetShaderPlatform())
69 Ветка препроцессора — #if RHI_RAYTRACING
70   Записывает в bHasRayTracingRepresentation значение (Material != nullptr) && IsRayTracingEnabled()
```

<a id="sym-251357"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::~FImagePlateSceneProxy

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 74 · function

```
__anon0b5f192a0111::FImagePlateSceneProxy::~FImagePlateSceneProxy()
```

AST · строки 74–84

```
76 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
77 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
78 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
79 Вызывает IndexBuffer.ReleaseResource()
80 Вызывает VertexFactory.ReleaseResource()
81 Ветка препроцессора — #if RHI_RAYTRACING
82   Вызывает RayTracingGeometry.ReleaseResource()
```

<a id="sym-251358"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::CreateRenderThreadResources

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 86 · function

```
void __anon0b5f192a0111::FImagePlateSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 86–113

```
88 Вызывает BuildMesh(RHICmdList)
89 Вызывает IndexBuffer.InitResource(RHICmdList)
91 Ветка препроцессора — #if RHI_RAYTRACING
92   Если (bHasRayTracingRepresentation)
94     Объявляет — FRayTracingGeometryInitializer Initializer;
95     Записывает в Initializer.DebugName значение GetOwnerName()
96     Записывает в Initializer.IndexBuffer значение IndexBuffer.IndexBufferRHI
97     Записывает в Initializer.TotalPrimitiveCount значение IndexBuffer.Indices.Num() / 3
98     Записывает в Initializer.GeometryType значение RTGT_Triangles
99     Записывает в Initializer.bFastBuild значение true
100     Записывает в Initializer.bAllowUpdate значение false
102     Объявляет — FRayTracingGeometrySegment Segment;
103     Записывает в Segment.VertexBuffer значение VertexBuffers.PositionVertexBuffer.VertexBufferRHI
104     Записывает в Segment.MaxVertices значение VertexBuffers.PositionVertexBuffer.GetNumVertices()
105     Записывает в Segment.NumPrimitives значение Initializer.TotalPrimitiveCount
107     Вызывает Initializer.Segments.Add(Segment)
109     Вызывает RayTracingGeometry.SetInitializer(Initializer)
110     Вызывает RayTracingGeometry.InitResource(RHICmdList)
```

<a id="sym-251359"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::BuildMesh

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 115 · function

```
void __anon0b5f192a0111::FImagePlateSceneProxy::BuildMesh(FRHICommandListBase & RHICmdList)
```

AST · строки 115–143

```
117 Объявляет — TArray<FDynamicMeshVertex> Vertices;
118 Вызывает Vertices.Empty(4)
119 Вызывает Vertices.AddUninitialized(4)
122 Записывает в Vertices[0].Position значение FVector3f(0, -1.f, 1.f)
123 Записывает в Vertices[1].Position значение FVector3f(0, -1.f, -1.f)
124 Записывает в Vertices[2].Position значение FVector3f(0, 1.f, 1.f)
125 Записывает в Vertices[3].Position значение FVector3f(0, 1.f, -1.f)
127 Записывает в Vertices[0].TextureCoordinate[0] значение FVector2f(0,0)
128 Записывает в Vertices[1].TextureCoordinate[0] значение FVector2f(0,1)
129 Записывает в Vertices[2].TextureCoordinate[0] значение FVector2f(1,0)
130 Записывает в Vertices[3].TextureCoordinate[0] значение FVector2f(1,1)
132 Вызывает VertexBuffers.InitFromDynamicVertex(RHICmdList, &VertexFactory, Vertices)
134 Вызывает IndexBuffer.Indices.Empty(6)
135 Вызывает IndexBuffer.Indices.AddUninitialized(6)
137 Записывает в IndexBuffer.Indices[0] значение 0
138 Записывает в IndexBuffer.Indices[1] значение 1
139 Записывает в IndexBuffer.Indices[2] значение 2
140 Записывает в IndexBuffer.Indices[3] значение 1
141 Записывает в IndexBuffer.Indices[4] значение 2
142 Записывает в IndexBuffer.Indices[5] значение 3
```

<a id="sym-251360"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::DrawStaticElements

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 145 · function

```
void __anon0b5f192a0111::FImagePlateSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 145–170

```
147 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_ImagePlateSceneProxy_DrawStaticElements )
149 Если (Material)
151   Объявляет — FMeshBatch Mesh;
152   Записывает в Mesh.VertexFactory значение &VertexFactory
153   Записывает в Mesh.MaterialRenderProxy значение Material->GetRenderProxy()
154   Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
155   Записывает в Mesh.CastShadow значение false
156   Записывает в Mesh.DepthPriorityGroup значение SDPG_World
157   Записывает в Mesh.Type значение PT_TriangleList
158   Записывает в Mesh.bDisableBackfaceCulling значение true
159   Записывает в Mesh.LODIndex значение 0
161   Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
162   Записывает в BatchElement.IndexBuffer значение &IndexBuffer
163   Записывает в BatchElement.FirstIndex значение 0
164   Записывает в BatchElement.MinVertexIndex значение 0
165   Записывает в BatchElement.MaxVertexIndex значение 3
166   Записывает в BatchElement.NumPrimitives значение 2
168   Вызывает PDI->DrawMesh(Mesh, 1.f)
```

<a id="sym-251361"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::GetDynamicMeshElements

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 172 · function

```
void __anon0b5f192a0111::FImagePlateSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 172–214

```
174 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_ImagePlateSceneProxy_GetDynamicMeshElements )
176 Если (!Material)
178   Завершает вызов без значения
181 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
183   Если (!(VisibilityMap & (1 << ViewIndex)))
185     Переходит к следующей итерации — continue;
188   Объявляет — const FSceneView* View = Views[ViewIndex];
191   Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
192   Записывает в Mesh.VertexFactory значение &VertexFactory
193   Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
194   Записывает в Mesh.CastShadow значение false
195   Записывает в Mesh.bDisableBackfaceCulling значение false
196   Записывает в Mesh.Type значение PT_TriangleList
197   Записывает в Mesh.DepthPriorityGroup значение (ESceneDepthPriorityGroup)GetDepthPriorityGroup(View)
198   Записывает в Mesh.bCanApplyViewModeOverrides значение true
199   Записывает в Mesh.MaterialRenderProxy значение Material->GetRenderProxy()
201   Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
202   Записывает в BatchElement.IndexBuffer значение &IndexBuffer
203   Записывает в BatchElement.FirstIndex значение 0
204   Записывает в BatchElement.MinVertexIndex значение 0
205   Записывает в BatchElement.MaxVertexIndex значение 3
206   Записывает в BatchElement.NumPrimitives значение 2
208   Вызывает Collector.AddMesh(ViewIndex, Mesh)
210   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
211     Вызывает RenderBounds(Collector.GetPDI(ViewIndex), View->Family->EngineShowFlags, GetBounds(), IsSelected())
```

<a id="sym-251362"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::GetViewRelevance

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 216 · function

```
FPrimitiveViewRelevance __anon0b5f192a0111::FImagePlateSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 216–244

```
218 Объявляет — FPrimitiveViewRelevance Result;
219 Записывает в Result.bDrawRelevance значение IsShown(View)
220 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
221 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
222 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
223 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
225 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
226 Если ( IsRichView(*View->Family) || View->Family->EngineShowFlags.Bounds || View->Family->EngineShowFlags.Collision || IsSelected() || IsHovered())
232   Записывает в Result.bDynamicRelevance значение true
234 Иначе
236   Записывает в Result.bStaticRelevance значение true
239 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
241 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
243 Возвращает Result
```

<a id="sym-251363"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::CanBeOccluded

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 245 · function

```
bool __anon0b5f192a0111::FImagePlateSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 245–245

```
245 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-251364"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::GetMemoryFootprint

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 246 · function

```
uint32 __anon0b5f192a0111::FImagePlateSceneProxy::GetMemoryFootprint() const
```

AST · строки 246–246

```
246 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-251365"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::GetAllocatedSize

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 247 · function

```
uint32 __anon0b5f192a0111::FImagePlateSceneProxy::GetAllocatedSize() const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-251366"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::IsRayTracingRelevant

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 250 · function

```
bool __anon0b5f192a0111::FImagePlateSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-251367"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::HasRayTracingRepresentation

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 252 · function

```
bool __anon0b5f192a0111::FImagePlateSceneProxy::HasRayTracingRepresentation() const
```

AST · строки 252–252

```
252 Возвращает bHasRayTracingRepresentation
```

<a id="sym-251368"></a>

## __anon0b5f192a0111::FImagePlateSceneProxy::GetDynamicRayTracingInstances

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 254 · function

```
void __anon0b5f192a0111::FImagePlateSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 254–320

```
256 Если (!CVarRayTracingImagePlate.GetValueOnRenderThread())
258   Завершает вызов без значения
261 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
262 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
266 Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
267 Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
269 Объявляет — const FSceneView* FirstActiveView = Views[FirstActiveViewIndex];
271 Объявляет — FMaterialRenderProxy* MaterialProxy = Material->GetRenderProxy();
273 Если (RayTracingGeometry.IsValid())
275   Вызывает check(RayTracingGeometry.GetInitializer().IndexBuffer.IsValid())
277   Объявляет — FRayTracingInstance RayTracingInstance;
278   Записывает в RayTracingInstance.Geometry значение &RayTracingGeometry
279   Вызывает RayTracingInstance.InstanceTransforms.Add(GetLocalToWorld())
281   Объявляет — uint32 SectionIdx = 0;
282   Объявляет — FMeshBatch MeshBatch;
284   Записывает в MeshBatch.VertexFactory значение &VertexFactory
285   Записывает в MeshBatch.SegmentIndex значение 0
286   Записывает в MeshBatch.MaterialRenderProxy значение MaterialProxy
287   Записывает в MeshBatch.ReverseCulling значение IsLocalToWorldDeterminantNegative()
288   Записывает в MeshBatch.Type значение PT_TriangleList
289   Записывает в MeshBatch.DepthPriorityGroup значение SDPG_World
290   Записывает в MeshBatch.bCanApplyViewModeOverrides значение false
291   Записывает в MeshBatch.CastRayTracedShadow значение IsShadowCast(FirstActiveView)
293   Объявляет — FMeshBatchElement& BatchElement = MeshBatch.Elements[0];
294   Записывает в BatchElement.IndexBuffer значение &IndexBuffer
296   Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
297   Объявляет — FPrimitiveUniformShaderParametersBuilder Builder;
298   Вызывает BuildUniformShaderParameters(Builder)
299   Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), Builder)
301   Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
303   Записывает в BatchElement.FirstIndex значение 0
304   Записывает в BatchElement.NumPrimitives значение IndexBuffer.Indices.Num() / 3
305   Записывает в BatchElement.MinVertexIndex значение 0
306   Записывает в BatchElement.MaxVertexIndex значение VertexBuffers.PositionVertexBuffer.GetNumVertices() - 1
308   Вызывает RayTracingInstance.Materials.Add(MeshBatch)
310   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
312     Если ((VisibilityMap & (1 << ViewIndex)) == 0)
314       Переходит к следующей итерации — continue;
317     Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
```

<a id="sym-251369"></a>

## FImagePlateParameters::FImagePlateParameters

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 336 · function

```
FImagePlateParameters::FImagePlateParameters()
```

AST · строки 336–345

```
337 Инициализирует — : Material(nullptr) , TextureParameterName("InputTexture") , bFillScreen(true) , FillScreenAmount(100, 100) , FixedSize(100,100) , RenderTexture(nullptr) , DynamicMaterial(nullptr)
344 Пустое тело функции.
```

<a id="sym-251370"></a>

## UImagePlateComponent::UImagePlateComponent

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 347 · function

```
UImagePlateComponent::UImagePlateComponent(const FObjectInitializer & Init)
```

AST · строки 347–358

```
348 Инициализирует — : Super(Init)
350 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DefaultImagePlateMaterial(TEXT("/ImagePlate/DefaultImagePlateMaterial"));
351 Записывает в Plate.Material значение DefaultImagePlateMaterial.Object
353 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
354 Записывает в bUseAsOccluder значение false
355 Записывает в bTickInEditor значение true
356 Записывает в PrimaryComponentTick.bCanEverTick значение true
357 Записывает в bReenetrantTranformChange значение false
```

<a id="sym-251371"></a>

## UImagePlateComponent::OnRegister

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 360 · function

```
void UImagePlateComponent::OnRegister()
```

AST · строки 360–379

```
362 Вызывает Super::OnRegister()
363 Вызывает UpdateMaterialParametersForMedia()
364 Вызывает UpdateTransformScale()
366 Ветка препроцессора — #if WITH_EDITORONLY_DATA
367   Если (AActor* ComponentOwner = GetOwner())
369     Если (!EditorFrustum)
371       Записывает в EditorFrustum значение NewObject<UImagePlateFrustumComponent>(ComponentOwner, NAME_None, RF_Transactional | RF_TextExportTransient)
372       Вызывает EditorFrustum->SetupAttachment(this)
374       Записывает в EditorFrustum->CreationMethod значение CreationMethod
375       Вызывает EditorFrustum->RegisterComponentWithWorld(GetWorld())
```

<a id="sym-251372"></a>

## UImagePlateComponent::TickComponent

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 381 · function

```
void UImagePlateComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 381–385

```
383 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
384 Вызывает UpdateTransformScale()
```

<a id="sym-251373"></a>

## UImagePlateComponent::OnUpdateTransform

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 387 · function

```
void UImagePlateComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 387–397

```
389 Вызывает Super::OnUpdateTransform(UpdateTransformFlags, Teleport)
391 Если (!bReenetrantTranformChange)
393   Записывает в bReenetrantTranformChange значение true
394   Вызывает UpdateTransformScale()
395   Записывает в bReenetrantTranformChange значение false
```

<a id="sym-251374"></a>

## UImagePlateComponent::SetImagePlate

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 399 · function

```
void UImagePlateComponent::SetImagePlate(FImagePlateParameters NewPlate)
```

AST · строки 399–410

```
401 Записывает в Plate значение NewPlate
404 Если (!Plate.Material)
406   Записывает в Plate.Material значение GetDefault<UImagePlateComponent>()->Plate.Material
409 Вызывает UpdateMaterialParametersForMedia()
```

<a id="sym-251375"></a>

## UImagePlateComponent::OnRenderTextureChanged

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 412 · function

```
void UImagePlateComponent::OnRenderTextureChanged()
```

Передаёт управление UpdateMaterialParametersForMedia без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает UpdateMaterialParametersForMedia()
```

<a id="sym-251376"></a>

## UImagePlateComponent::UpdateTransformScale

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 417 · function

```
void UImagePlateComponent::UpdateTransformScale()
```

AST · строки 417–451

```
420 Объявляет — AActor* ViewTarget = FindViewTarget();
421 Если (ViewTarget && Plate.bFillScreen)
423   Объявляет — FMatrix ViewMatrix;
424   Объявляет — FMatrix ProjectionMatrix;
425   Вызывает UGameplayStatics::CalculateViewProjectionMatricesFromViewTarget(ViewTarget, ViewMatrix, ProjectionMatrix, ViewProjectionMatrix)
426   Записывает в InvViewProjectionMatrix значение ViewProjectionMatrix.Inverse()
428   Объявляет — const FMatrix LocalToWorld = GetComponentTransform().ToMatrixNoScale();
429   Объявляет — const FMatrix WorldToLocal = LocalToWorld.Inverse();
430   Объявляет — const FMatrix ScreenToLocalSpace = ViewProjectionMatrix.Inverse() * WorldToLocal;
434   Объявляет — FVector4 HGLocalPosition = (LocalToWorld * ViewProjectionMatrix).TransformPosition(FVector::ZeroVector);
435   Объявляет — FVector ScreenSpaceLocalPosition = HGLocalPosition;
436   Если (HGLocalPosition.W != 0.0f)
438     Обновляет ScreenSpaceLocalPosition операцией /= с HGLocalPosition.W
441   Объявляет — FVector HorizontalScale = UImagePlateComponent::TransfromFromProjection(ScreenToLocalSpace, FVector4(Plate.FillScreenAmount.X/100.f, 0.f, ScreenSpaceLocalPosition.Z, 1.0f));
442   Объявляет — FVector VerticalScale = UImagePlateComponent::TransfromFromProjection(ScreenToLocalSpace, FVector4(0.f, Plate.FillScreenAmount.Y/100.f, ScreenSpaceLocalPosition.Z, 1.0f));
444   Вызывает SetRelativeScale3D(FVector(GetRelativeScale3D().X, HorizontalScale.Size(), VerticalScale.Size()))
445   Вызывает SetRelativeLocation(FVector(GetRelativeLocation().X, 0.f, 0.f))
447 Иначе
449   Вызывает SetRelativeScale3D(FVector(GetRelativeScale3D().X, Plate.FixedSize.X*.5f, Plate.FixedSize.Y*.5f))
```

<a id="sym-251377"></a>

## UImagePlateComponent::UpdateMaterialParametersForMedia

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 453 · function

```
void UImagePlateComponent::UpdateMaterialParametersForMedia()
```

AST · строки 453–478

```
455 Если (!Plate.TextureParameterName.IsNone() && Plate.Material && Plate.RenderTexture)
457   Если (!Plate.DynamicMaterial)
459     Записывает в Plate.DynamicMaterial значение UMaterialInstanceDynamic::Create(Plate.Material, this)
460     Вызывает Plate.DynamicMaterial->SetFlags(RF_Transient)
463   Вызывает Plate.DynamicMaterial->SetTextureParameterValue(Plate.TextureParameterName, Plate.RenderTexture)
465 Иначе
467   Записывает в Plate.DynamicMaterial значение nullptr
470 Вызывает MarkRenderStateDirty()
472 Ветка препроцессора — #if WITH_EDITORONLY_DATA
473   Если (EditorFrustum)
475     Вызывает EditorFrustum->MarkRenderStateDirty()
```

<a id="sym-251378"></a>

## UImagePlateComponent::CreateSceneProxy

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 480 · function

```
FPrimitiveSceneProxy * UImagePlateComponent::CreateSceneProxy()
```

AST · строки 480–483

```
482 Возвращает new FImagePlateSceneProxy(this)
```

<a id="sym-251379"></a>

## UImagePlateComponent::GetMaterial

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 485 · function

```
UMaterialInterface * UImagePlateComponent::GetMaterial(int32 Index) const
```

AST · строки 485–492

```
487 Если (Index == 0)
489   Возвращает Plate.Material
491 Возвращает nullptr
```

<a id="sym-251380"></a>

## UImagePlateComponent::SetMaterial

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 494 · function

```
void UImagePlateComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * NewMaterial)
```

AST · строки 494–501

```
496 Если (ElementIndex == 0)
498   Записывает в Plate.Material значение NewMaterial
499   Вызывает UpdateMaterialParametersForMedia()
```

<a id="sym-251381"></a>

## UImagePlateComponent::GetUsedMaterials

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 503 · function

```
void UImagePlateComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

Передаёт управление OutMaterials.AddUnique с аргументами Plate.DynamicMaterial ? Plate.DynamicMaterial : Plate.Material. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает OutMaterials.AddUnique(Plate.DynamicMaterial ? Plate.DynamicMaterial : Plate.Material)
```

<a id="sym-251382"></a>

## UImagePlateComponent::CalcBounds

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 508 · function

```
FBoxSphereBounds UImagePlateComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 508–511

```
510 Возвращает FBoxSphereBounds(FVector(0,0,0), FVector(1, 1, 1), 1.73205f).TransformBy(LocalToWorld)
```

<a id="sym-251383"></a>

## UImagePlateComponent::FindViewTarget

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 513 · function

```
AActor * UImagePlateComponent::FindViewTarget() const
```

AST · строки 513–526

```
515 Объявляет — AActor* Actor = GetOwner();
516 Цикл с условием — while(Actor)
518   Если (Actor->HasActiveCameraComponent() || Actor->FindComponentByClass<USceneCaptureComponent2D>())
520     Возвращает Actor
522   Записывает в Actor значение Actor->GetAttachParentActor()
525 Возвращает nullptr
```

<a id="sym-251384"></a>

## UImagePlateComponent::PostEditChangeProperty

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 529 · function

```
void UImagePlateComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 529–534

```
531 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
532 Вызывает UpdateMaterialParametersForMedia()
533 Вызывает UpdateTransformScale()
```

<a id="sym-251385"></a>

## UImagePlateComponent::PostEditUndo

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 536 · function

```
void UImagePlateComponent::PostEditUndo()
```

AST · строки 536–540

```
538 Вызывает Super::PostEditUndo()
539 Вызывает UpdateMaterialParametersForMedia()
```

<a id="sym-251386"></a>

## UImagePlateComponent::GetImagePlateProperty

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponent.cpp, строка 542 · function

```
FStructProperty * UImagePlateComponent::GetImagePlateProperty()
```

AST · строки 542–545

```
544 Возвращает FindFProperty<FStructProperty>(StaticClass(), GET_MEMBER_NAME_CHECKED(UImagePlateComponent, Plate))
```

<a id="sym-251387"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateComponents.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ImagePlate)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-251388"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogImagePlateFileSequence,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-251389"></a>

## UImagePlateFileSequence::UImagePlateFileSequence

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 21 · function

```
UImagePlateFileSequence::UImagePlateFileSequence(const FObjectInitializer & Init)
```

AST · строки 21–31

```
22 Инициализирует — : Super(Init)
24 Записывает в FileWildcard значение TEXT("*.exr")
25 Записывает в Framerate значение 24
27 Если (!HasAnyFlags(RF_ClassDefaultObject))
29   Вызывает FModuleManager::LoadModuleChecked<IImageWrapperModule>("ImageWrapper")
```

<a id="sym-251390"></a>

## UImagePlateFileSequence::GetAsyncCache

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 33 · function

```
FImagePlateAsyncCache UImagePlateFileSequence::GetAsyncCache()
```

AST · строки 33–52

```
35 Объявляет — FString Path;
36 Если (!FPackageName::TryConvertLongPackageNameToFilename(SequencePath.Path, Path))
38   Вызывает UE_LOGF(LogImagePlateFileSequence, Warning, "Sequence path is not a long package name. This path is not portable, and may not work in a packaged build.")
39   Записывает в Path значение SequencePath.Path
42 Если (GetDefault<UImagePlateSettings>()->ProxyName.Len() != 0)
44   Объявляет — FString ProxyPath = Path / GetDefault<UImagePlateSettings>()->ProxyName;
45   Если (FPaths::DirectoryExists(ProxyPath))
47     Записывает в Path значение MoveTemp(ProxyPath)
51 Возвращает FImagePlateAsyncCache::MakeCache(Path, FileWildcard, Framerate)
```

<a id="sym-251391"></a>

## FImagePlateSourceFrame::FImagePlateSourceFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 54 · function

```
FImagePlateSourceFrame::FImagePlateSourceFrame()
```

AST · строки 54–56

```
55 Инициализирует — : Width(0), Height(0), BitDepth(0), Pitch(0)
56 Пустое тело функции.
```

<a id="sym-251392"></a>

## FImagePlateSourceFrame::FImagePlateSourceFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 58 · function

```
FImagePlateSourceFrame::FImagePlateSourceFrame(const TArray64<uint8> & InData,uint32 InWidth,uint32 InHeight,uint32 InBitDepth)
```

AST · строки 58–67

```
59 Инициализирует — : Width(InWidth), Height(InHeight), BitDepth(InBitDepth), Pitch(Width * BitDepth / 8 * 4)
61 Если (InData.Num())
64   Записывает в Buffer значение MakeShareable(new uint8[InData.Num()])
65   Вызывает FMemory::Memcpy(Buffer.Get(), InData.GetData(), InData.Num())
```

<a id="sym-251393"></a>

## FImagePlateSourceFrame::IsValid

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 69 · function

```
bool FImagePlateSourceFrame::IsValid() const
```

Возвращает результат Buffer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Buffer.IsValid()
```

<a id="sym-251394"></a>

## FImagePlateSourceFrame::EnsureTextureMetrics

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 74 · function

```
bool FImagePlateSourceFrame::EnsureTextureMetrics(UTexture * DestinationTexture) const
```

AST · строки 74–168

```
76 Если (BitDepth != 16 && BitDepth != 8)
78   Вызывает UE_LOGF(LogImagePlateFileSequence, Warning, "Unsupported source image bitdepth: %u. Only float 16 and fixed 8 bitdepths are supported", BitDepth)
79   Возвращает false
83 Объявляет — bool bNeedsUpdate = false;
85 Если (auto* Texture2DDynamic = Cast<UTexture2DDynamic>(DestinationTexture))
87   Если (Width > 0 && Texture2DDynamic->SizeX != Width)
89     Записывает в Texture2DDynamic->SizeX значение Width
90     Записывает в bNeedsUpdate значение true
93   Если (Height > 0 && Texture2DDynamic->SizeY != Height)
95     Записывает в Texture2DDynamic->SizeY значение Height
96     Записывает в bNeedsUpdate значение true
99   Объявляет — uint32 DestBitDepth = GPixelFormats[Texture2DDynamic->Format].BlockBytes * 8 / GPixelFormats[Texture2DDynamic->Format].NumComponents;
100   Если (DestBitDepth != BitDepth)
102     Записывает в bNeedsUpdate значение true
103     Выбор ветви — switch (BitDepth)
105       Ветка 16
105         Записывает в Texture2DDynamic->Format значение PF_FloatRGBA
105         Выходит из ближайшего цикла или switch — break;
106       Ветка 8
106         Записывает в Texture2DDynamic->Format значение PF_R8G8B8A8
106         Выходит из ближайшего цикла или switch — break;
110 Иначе
110   Если (auto* TextureRenderTarget2D = Cast<UTextureRenderTarget2D>(DestinationTexture))
112     Если (Width > 0 && TextureRenderTarget2D->SizeX != Width)
114       Записывает в TextureRenderTarget2D->SizeX значение Width
115       Записывает в bNeedsUpdate значение true
118     Если (Height > 0 && TextureRenderTarget2D->SizeY != Height)
120       Записывает в TextureRenderTarget2D->SizeY значение Height
121       Записывает в bNeedsUpdate значение true
124     Объявляет — EPixelFormat PF = GetPixelFormatFromRenderTargetFormat(TextureRenderTarget2D->RenderTargetFormat);
125     Объявляет — uint32 DestBitDepth = GPixelFormats[PF].BlockBytes * 8 / GPixelFormats[PF].NumComponents;
126     Если (DestBitDepth != BitDepth)
128       Записывает в bNeedsUpdate значение true
129       Выбор ветви — switch (BitDepth)
131         Ветка 16
131           Записывает в TextureRenderTarget2D->RenderTargetFormat значение RTF_RGBA16f
131           Выходит из ближайшего цикла или switch — break;
132         Ветка 8
132           Записывает в TextureRenderTarget2D->RenderTargetFormat значение RTF_RGBA8
132           Выходит из ближайшего цикла или switch — break;
136   Иначе
136     Если (DestinationTexture->GetResource())
139       Если (!DestinationTexture->GetResource()->TextureRHI)
141         Вызывает DestinationTexture->UpdateResource()
142         Вызывает FlushRenderingCommands()
145       Объявляет — FTextureRHIRef Texture2DRHI = DestinationTexture->GetResource()->TextureRHI ? DestinationTexture->GetResource()->TextureRHI->GetTexture2D() : nullptr;
146       Если (!Texture2DRHI)
148         Вызывает UE_LOGF(LogImagePlateFileSequence, Warning, "Unsupported texture type encountered: Unable to update texture to fit source frame size or bitdepth.")
149         Возвращает false
151       Иначе
154         Объявляет — uint32 DestBitDepth = GPixelFormats[Texture2DRHI->GetFormat()].BlockBytes * 8 / GPixelFormats[Texture2DRHI->GetFormat()].NumComponents;
155         Если (DestBitDepth != BitDepth)
157           Вызывает UE_LOGF(LogImagePlateFileSequence, Warning, "Invalid destination texture bitdepth. Expected %u, encountered %u.", BitDepth, DestBitDepth)
158           Возвращает false
163 Если (bNeedsUpdate)
165   Вызывает DestinationTexture->UpdateResource()
167 Возвращает true
```

<a id="sym-251395"></a>

## FImagePlateSourceFrame::CopyTo

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 171 · function

```
TFuture<void> FImagePlateSourceFrame::CopyTo(UTexture * DestinationTexture)
```

AST · строки 171–243

```
174 Операция — struct FRenderCommandData { TPromise<void> Promise; bool bClearTexture; FImagePlateSourceFrame SourceFrame; UTexture* DestinationTexture; }
183 Операция — typedef TSharedPtr<FRenderCommandData, ESPMode::ThreadSafe> FCommandDataPtr;
184 Объявляет — FCommandDataPtr CommandData = MakeShared<FRenderCommandData, ESPMode::ThreadSafe>();
186 Объявляет — TFuture<void> CompletionFuture = CommandData->Promise.GetFuture();
188 Записывает в CommandData->bClearTexture значение !Buffer.IsValid() || !EnsureTextureMetrics(DestinationTexture)
189 Записывает в CommandData->SourceFrame значение *this
190 Записывает в CommandData->DestinationTexture значение DestinationTexture
192 Вызывает ENQUEUE_RENDER_COMMAND(CopySourceBufferToTexture)( [CommandData](FRHICommandListImmediate& RHICmdList) { if (!CommandData->DestinationTexture->GetResource() || !CommandData->DestinationTexture->GetResource()->TextureRHI) { return; } FTextureRHIRef Texture2DRHI = CommandData->DestinationTexture->GetResource()->TextureRHI->GetTexture2D(); if (!Texture2DRHI) { return; } uint32 DestPitch = 0; uint8* DestinationBuffer = (uint8*)RHICmdList.LockTexture2D(Texture2DRHI, 0, RLM_WriteOnly, DestPitch, false); if (!DestinationBuffer) { UE_LOGF(LogImagePlateFileSequence, Warning, "Unable to lock texture for write"); return; } if (CommandData->bClearTexture) { FMemory::Memzero(DestinationBuffer, DestPitch * Texture2DRHI->GetSizeY()); } else { const uint8* SourceBuffer = CommandData->SourceFrame.Buffer.Get(); const int32 MaxRow = FMath::Min(Texture2DRHI->GetSizeY(), CommandData->SourceFrame.Height); if (DestPitch == CommandData->SourceFrame.Pitch) { FMemory::Memcpy(DestinationBuffer, SourceBuffer, DestPitch * MaxRow); } else for (int32 Row = 0; Row < MaxRow; ++Row) { FMemory::Memcpy(DestinationBuffer, SourceBuffer, FMath::Min(CommandData->SourceFrame.Pitch, DestPitch)); DestinationBuffer += DestPitch; SourceBuffer += CommandData->SourceFrame.Pitch; } } RHICmdList.UnlockTexture2D(Texture2DRHI, 0, false); CommandData->Promise.SetValue(); } )
242 Возвращает CompletionFuture
```

<a id="sym-251396"></a>

## FImagePlateSourceFrame::CopyTo::__anonb83839100102

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 194 · function

```
FImagePlateSourceFrame::CopyTo::__anonb83839100102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 194–239

```
193 Захват лямбды — [CommandData]
195 Если (!CommandData->DestinationTexture->GetResource() || !CommandData->DestinationTexture->GetResource()->TextureRHI)
197   Завершает вызов без значения
200 Объявляет — FTextureRHIRef Texture2DRHI = CommandData->DestinationTexture->GetResource()->TextureRHI->GetTexture2D();
201 Если (!Texture2DRHI)
203   Завершает вызов без значения
206 Объявляет — uint32 DestPitch = 0;
207 Объявляет — uint8* DestinationBuffer = (uint8*)RHICmdList.LockTexture2D(Texture2DRHI, 0, RLM_WriteOnly, DestPitch, false);
208 Если (!DestinationBuffer)
210   Вызывает UE_LOGF(LogImagePlateFileSequence, Warning, "Unable to lock texture for write")
211   Завершает вызов без значения
214 Если (CommandData->bClearTexture)
216   Вызывает FMemory::Memzero(DestinationBuffer, DestPitch * Texture2DRHI->GetSizeY())
218 Иначе
220   Объявляет — const uint8* SourceBuffer = CommandData->SourceFrame.Buffer.Get();
221   Объявляет — const int32 MaxRow = FMath::Min(Texture2DRHI->GetSizeY(), CommandData->SourceFrame.Height);
223   Если (DestPitch == CommandData->SourceFrame.Pitch)
225     Вызывает FMemory::Memcpy(DestinationBuffer, SourceBuffer, DestPitch * MaxRow)
227   Иначе
227     Цикл — for (int32 Row = 0; Row < MaxRow; ++Row)
229       Вызывает FMemory::Memcpy(DestinationBuffer, SourceBuffer, FMath::Min(CommandData->SourceFrame.Pitch, DestPitch))
231       Обновляет DestinationBuffer операцией += с DestPitch
232       Обновляет SourceBuffer операцией += с CommandData->SourceFrame.Pitch
236 Вызывает RHICmdList.UnlockTexture2D(Texture2DRHI, 0, false)
238 Вызывает CommandData->Promise.SetValue()
```

<a id="sym-251397"></a>

## FImagePlateSourceFrame::AsSlateTexture

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 245 · function

```
TSharedRef<FSlateTextureData,ESPMode::ThreadSafe> FImagePlateSourceFrame::AsSlateTexture() const
```

AST · строки 245–265

```
247 Объявляет — uint32 BytesPerPixel = (BitDepth * 4) / 8;
248 Объявляет — TSharedRef<FSlateTextureData, ESPMode::ThreadSafe> TextureData = MakeShared<FSlateTextureData, ESPMode::ThreadSafe>(nullptr, Width, Height, BytesPerPixel);
250 Объявляет — const uint8* SourceBuffer = Buffer.Get();
251 Объявляет — uint8* DestinationBuffer = TextureData->GetRawBytesPtr();
252 Если (Pitch == Width * BytesPerPixel)
254   Вызывает FMemory::Memcpy(DestinationBuffer, SourceBuffer, Width*Height*BytesPerPixel)
256 Иначе
256   Цикл — for (uint32 Row = 0; Row < Height; ++Row)
258     Вызывает FMemory::Memcpy(DestinationBuffer, SourceBuffer, FMath::Min(Width*BytesPerPixel, Pitch))
260     Обновляет DestinationBuffer операцией += с Pitch
261     Обновляет SourceBuffer операцией += с (Width*BytesPerPixel)
264 Возвращает TextureData
```

<a id="sym-251398"></a>

## ImagePlateFrameCache::FCachedFrame::FCachedFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 280 · function

```
ImagePlateFrameCache::FCachedFrame::FCachedFrame(int32 InFrameNumber)
```

AST · строки 280–280

```
280 Инициализирует — : FrameNumber(InFrameNumber)
280 Пустое тело функции.
```

<a id="sym-251399"></a>

## ImagePlateFrameCache::FCachedFrame::~FCachedFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 282 · function

```
ImagePlateFrameCache::FCachedFrame::~FCachedFrame()
```

AST · строки 282–289

```
285 Если (Future.IsValid() && !Future.IsReady())
287   Вызывает FrameData->SetValue(FImagePlateSourceFrame())
```

<a id="sym-251400"></a>

## ImagePlateFrameCache::FCachedFrame::FCachedFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 292 · prototype

```
ImagePlateFrameCache::FCachedFrame::FCachedFrame(const FCachedFrame &)
```

Явное объявление · строки 292–292

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-251401"></a>

## ImagePlateFrameCache::FCachedFrame::operator =

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 293 · prototype

```
FCachedFrame & ImagePlateFrameCache::FCachedFrame::operator =(const FCachedFrame &)
```

Явное объявление · строки 293–293

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-251402"></a>

## ImagePlateFrameCache::FCachedFrame::FCachedFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 296 · prototype

```
ImagePlateFrameCache::FCachedFrame::FCachedFrame(FCachedFrame &&)
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-251403"></a>

## ImagePlateFrameCache::FCachedFrame::operator =

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 297 · prototype

```
FCachedFrame & ImagePlateFrameCache::FCachedFrame::operator =(FCachedFrame &&)
```

Явное объявление · строки 297–297

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-251404"></a>

## ImagePlateFrameCache::FCachedFrame::GetFrameData

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 300 · function

```
TSharedFuture<FImagePlateSourceFrame> ImagePlateFrameCache::FCachedFrame::GetFrameData()
```

AST · строки 300–308

```
302 Если (!FrameData.IsSet())
304   Вызывает FrameData.Emplace()
305   Записывает в Future значение FrameData->GetFuture().Share()
307 Возвращает Future
```

<a id="sym-251405"></a>

## ImagePlateFrameCache::FCachedFrame::SetFrameData

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 311 · function

```
void ImagePlateFrameCache::FCachedFrame::SetFrameData(FImagePlateSourceFrame In)
```

AST · строки 311–323

```
313 Если (!FrameData.IsSet())
315   Вызывает FrameData.Emplace()
316   Записывает в Future значение FrameData->GetFuture().Share()
319 Если (ensureAlways(!Future.IsReady()))
321   Вызывает FrameData->SetValue(In)
```

<a id="sym-251406"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::FImagePlateSequenceCache

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 329 · prototype

```
ImagePlateFrameCache::FImagePlateSequenceCache::FImagePlateSequenceCache(const FString & InSequencePath,const FString & InWildcard,float Framerate)
```

[Разбор связанной реализации](symbols-0252.md#sym-251412)

<a id="sym-251407"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::GetPrecachedFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 332 · prototype

```
TSharedFuture<FImagePlateSourceFrame> ImagePlateFrameCache::FImagePlateSequenceCache::GetPrecachedFrame(float Time,int32 LeadingPrecacheFrames,int32 TrailingPrecacheFrames)
```

[Разбор связанной реализации](symbols-0252.md#sym-251413)

Комментарий исходника

```
Set the current cached frame range, and return a future to the current frame's data
```

<a id="sym-251408"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::SetFrameData

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 335 · prototype

```
void ImagePlateFrameCache::FImagePlateSequenceCache::SetFrameData(int32 FrameNumber,FImagePlateSourceFrame SourceData)
```

[Разбор связанной реализации](symbols-0252.md#sym-251414)

Комментарий исходника

```
Set the frame data for the specified frame number
```

<a id="sym-251409"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::GetUncachedFrames

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 338 · prototype

```
void ImagePlateFrameCache::FImagePlateSequenceCache::GetUncachedFrames(TArray<FPendingFrame> & OutFrames,int32 MaxToAdd)
```

[Разбор связанной реализации](symbols-0252.md#sym-251415)

Комментарий исходника

```
Query for uncached frames that need to be loaded
```

<a id="sym-251410"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::GetNumFrames

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 341 · prototype

```
int32 ImagePlateFrameCache::FImagePlateSequenceCache::GetNumFrames() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251416)

Комментарий исходника

```
Return how many total frames there are in the sequence
```

<a id="sym-251411"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::OnPreloadFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 344 · prototype

```
void ImagePlateFrameCache::FImagePlateSequenceCache::OnPreloadFrame(int32 FrameNumber)
```

[Разбор связанной реализации](symbols-0252.md#sym-251417)

Комментарий исходника

```
Specify that the supplied frame number is going to be loaded
```

<a id="sym-251412"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::FImagePlateSequenceCache

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 396 · function

```
ImagePlateFrameCache::FImagePlateSequenceCache::FImagePlateSequenceCache(const FString & InSequencePath,const FString & InWildcard,float InFramerate)
```

AST · строки 396–416

```
397 Инициализирует — : CurrentFrameNumber(-1), MinCacheRange(-1), MaxCacheRange(-1), Framerate(InFramerate)
399 Объявляет — FString SequenceFolder = InSequencePath;
401 Вызывает IFileManager::Get().FindFiles(FrameFilenames, *SequenceFolder, *InWildcard)
402 Если (FrameFilenames.Num() == 0)
404   Вызывает UE_LOGF(LogImagePlateFileSequence, Warning, "The directory '%ls' does not contain any image files that match the wildcard '%ls'", *SequenceFolder, *InWildcard)
406 Иначе
408   Вызывает UE_LOGF(LogImagePlateFileSequence, Verbose, "Found %i image files in '%ls' with the wildcard '%ls'", FrameFilenames.Num(), *SequenceFolder, *InWildcard)
409   Вызывает FrameFilenames.Sort()
412 Перебор — for (FString& Filename : FrameFilenames)
414   Записывает в Filename значение SequenceFolder / Filename
```

<a id="sym-251413"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::GetPrecachedFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 418 · function

```
TSharedFuture<FImagePlateSourceFrame> ImagePlateFrameCache::FImagePlateSequenceCache::GetPrecachedFrame(float Time,int32 LeadingPrecacheFrames,int32 TrailingPrecacheFrames)
```

AST · строки 418–476

```
421 Объявляет — FScopeLock Lock(&CriticalSection);
424 Объявляет — const int32 NewFrameNumber = FMath::RoundToInt(Time * Framerate);
425 Если (!FrameFilenames.IsValidIndex(NewFrameNumber))
427   Объявляет — TPromise<FImagePlateSourceFrame> Promise;
428   Вызывает Promise.SetValue(FImagePlateSourceFrame())
429   Возвращает Promise.GetFuture().Share()
432 Записывает в CurrentFrameNumber значение NewFrameNumber
434 Объявляет — const int32 PrevMinCacheRange = MinCacheRange;
435 Объявляет — const int32 PrevMaxCacheRange = MaxCacheRange;
437 Записывает в MinCacheRange значение FMath::Max(0, CurrentFrameNumber - TrailingPrecacheFrames)
438 Записывает в MaxCacheRange значение FMath::Min(FrameFilenames.Num()-1, CurrentFrameNumber + LeadingPrecacheFrames)
440 Если (PrevMaxCacheRange == -1 || MaxCacheRange < PrevMinCacheRange || MinCacheRange > PrevMaxCacheRange)
443   Вызывает CachedFrames.Reset()
444   Цикл — for (int32 FrameNumber = MinCacheRange; FrameNumber <= MaxCacheRange; ++FrameNumber)
446     Вызывает CachedFrames.Add(FCachedFrame(FrameNumber))
449 Иначе
452   Объявляет — int32 FrontDifference = MinCacheRange - PrevMinCacheRange;
453   Объявляет — int32 BackDifference = MaxCacheRange - PrevMaxCacheRange;
455   Если (FrontDifference > 0)
457     Вызывает CachedFrames.RemoveAt(0, FrontDifference)
459   Иначе
459     Цикл — for (int32 FrameNumber = PrevMinCacheRange - 1; FrameNumber >= MinCacheRange; --FrameNumber)
461       Вызывает CachedFrames.Insert(FCachedFrame(FrameNumber), 0)
464   Если (BackDifference < 0)
466     Вызывает CachedFrames.RemoveAt(CachedFrames.Num() + BackDifference, FMath::Abs(BackDifference))
468   Иначе
468     Цикл — for (int32 FrameNumber = PrevMaxCacheRange+1; FrameNumber <= MaxCacheRange; ++FrameNumber)
470       Вызывает CachedFrames.Add(FCachedFrame(FrameNumber))
475 Возвращает CachedFrames[CurrentFrameNumber - MinCacheRange].GetFrameData()
```

<a id="sym-251414"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::SetFrameData

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 478 · function

```
void ImagePlateFrameCache::FImagePlateSequenceCache::SetFrameData(int32 FrameNumber,FImagePlateSourceFrame SourceData)
```

AST · строки 478–489

```
481 Объявляет — FScopeLock Lock(&CriticalSection);
483 Объявляет — int32 FrameIndex = FrameNumber - MinCacheRange;
484 Если (CachedFrames.IsValidIndex(FrameIndex))
486   Вызывает CachedFrames[FrameIndex].SetFrameData(MoveTemp(SourceData))
488 Вызывает OutstandingFrameNumbers.Remove(FrameNumber)
```

<a id="sym-251415"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::GetUncachedFrames

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 491 · function

```
void ImagePlateFrameCache::FImagePlateSequenceCache::GetUncachedFrames(TArray<FPendingFrame> & OutFrames,int32 MaxToAdd)
```

AST · строки 491–536

```
494 Объявляет — FScopeLock Lock(&CriticalSection);
495 Если (MinCacheRange == -1 || MaxCacheRange == -1)
497   Завершает вызов без значения
500 Объявляет — const int32 CurrentFrameIndex = CurrentFrameNumber - MinCacheRange;
503 Объявляет — int32 ForwardIndex = CurrentFrameIndex;
504 Объявляет — int32 BackwardIndex = CurrentFrameIndex;
505 Объявляет — int32 NumCachedFrames = CachedFrames.Num();
507 Объявляет — int32 NumAdded = 0;
508 Цикл с условием — while (NumAdded <= MaxToAdd && (ForwardIndex < NumCachedFrames || BackwardIndex >= 0))
511   Если (ForwardIndex < NumCachedFrames)
514     Объявляет — const FCachedFrame& Frame = CachedFrames[ForwardIndex];
515     Если (!OutstandingFrameNumbers.Contains(Frame.FrameNumber) && !Frame.Future.IsReady())
517       Вызывает OutFrames.Add(FPendingFrame{ Frame.FrameNumber, FMath::Abs(Frame.FrameNumber - CurrentFrameIndex), *FrameFilenames[Frame.FrameNumber], AsShared() })
518       Операция — ++NumAdded
523   Если (BackwardIndex != CurrentFrameIndex && BackwardIndex >= 0)
525     Объявляет — const FCachedFrame& Frame = CachedFrames[BackwardIndex];
526     Если (!OutstandingFrameNumbers.Contains(Frame.FrameNumber) && !Frame.Future.IsReady())
528       Вызывает OutFrames.Add(FPendingFrame{ Frame.FrameNumber, FMath::Abs(Frame.FrameNumber - CurrentFrameIndex), *FrameFilenames[Frame.FrameNumber], AsShared() })
529       Операция — ++NumAdded
533   Операция — ++ForwardIndex
534   Операция — --BackwardIndex
```

<a id="sym-251416"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::GetNumFrames

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 538 · function

```
int32 ImagePlateFrameCache::FImagePlateSequenceCache::GetNumFrames() const
```

Возвращает результат FrameFilenames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает FrameFilenames.Num()
```

<a id="sym-251417"></a>

## ImagePlateFrameCache::FImagePlateSequenceCache::OnPreloadFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 543 · function

```
void ImagePlateFrameCache::FImagePlateSequenceCache::OnPreloadFrame(int32 FrameNumber)
```

Передаёт управление OutstandingFrameNumbers.AddUnique с аргументами FrameNumber. Сам вызов записан как отдельная инструкция.

AST · строки 543–546

```
545 Вызывает OutstandingFrameNumbers.AddUnique(FrameNumber)
```

<a id="sym-251418"></a>

## ImagePlateFrameCache::LoadFileData

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 549 · function

```
FImagePlateSourceFrame ImagePlateFrameCache::LoadFileData(FString FilenameToLoad,int32 FrameNumber)
```

AST · строки 549–583

```
551 Объявляет — FImage Image;
552 Если ( ! FImageUtils::LoadImage(*FilenameToLoad,Image) )
554   Вызывает UE_LOGF(LogImagePlateFileSequence, Warning, "Failed to load file data from '%ls'", *FilenameToLoad)
555   Возвращает FImagePlateSourceFrame()
561 Объявляет — int BitDepth;
563 Если ( ERawImageFormat::IsHDR(Image.Format) )
565   Вызывает Image.ChangeFormat(ERawImageFormat::RGBA16F,EGammaSpace::Linear)
566   Записывает в BitDepth значение 16
568 Иначе
570   Вызывает Image.ChangeFormat(ERawImageFormat::BGRA8,EGammaSpace::sRGB)
573   Вызывает FImageCore::TransposeImageRGBABGRA(Image)
575   Записывает в BitDepth значение 8
578 Возвращает FImagePlateSourceFrame( MoveTemp(Image.RawData), Image.SizeX, Image.SizeY, BitDepth)
```

<a id="sym-251419"></a>

## ImagePlateFrameCache::FFrameLoadingThread::FFrameLoadingThread

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 588 · function

```
ImagePlateFrameCache::FFrameLoadingThread::FFrameLoadingThread()
```

AST · строки 588–591

```
590 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FFrameLoadingThread"), 4 * 1024, TPri_AboveNormal)
```

<a id="sym-251420"></a>

## ImagePlateFrameCache::FFrameLoadingThread::InitializeLoader

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 593 · function

```
TSharedRef<FImagePlateSequenceCache,ESPMode::ThreadSafe> ImagePlateFrameCache::FFrameLoadingThread::InitializeLoader(const FString & SequenceFolder,const FString & Wildcard,float Framerate)
```

AST · строки 593–599

```
595 Объявляет — FScopeLock Lock(&CacheArrayCriticalSection);
596 Объявляет — TSharedRef<FImagePlateSequenceCache, ESPMode::ThreadSafe> NewImpl = MakeShared<FImagePlateSequenceCache, ESPMode::ThreadSafe>(SequenceFolder, Wildcard, Framerate);
597 Вызывает ActiveCaches.Add(NewImpl)
598 Возвращает NewImpl
```

<a id="sym-251421"></a>

## ImagePlateFrameCache::FFrameLoadingThread::ProcessCompletedRequests

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 604 · function

```
void ImagePlateFrameCache::FFrameLoadingThread::ProcessCompletedRequests(const TArray<FImagePlateSequenceCacheRef> & Caches,TArray<FOngoingRequest> & Requests)
```

AST · строки 604–620

```
606 Цикл — for (int32 Index = Requests.Num() - 1; Index >= 0; --Index)
608   Объявляет — FOngoingRequest& Request = Requests[Index];
609   Если (Requests[Index].Future.IsReady())
611     Объявляет — FImagePlateSequenceCachePtr Cache = Request.Cache.Pin();
612     Если (Cache.IsValid())
614       Вызывает Cache->SetFrameData(Requests[Index].FrameNumber, Requests[Index].Future.Get())
617     Вызывает Requests.RemoveAtSwap(Index, EAllowShrinking::No)
```

<a id="sym-251422"></a>

## ImagePlateFrameCache::FFrameLoadingThread::RemoveStaleCaches

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 623 · function

```
void ImagePlateFrameCache::FFrameLoadingThread::RemoveStaleCaches()
```

AST · строки 623–633

```
625 Объявляет — FScopeLock Lock(&CacheArrayCriticalSection);
626 Цикл — for (int32 Index = ActiveCaches.Num() - 1; Index >= 0; --Index)
628   Если (!ActiveCaches[Index].Pin().IsValid())
630     Вызывает ActiveCaches.RemoveAtSwap(Index, EAllowShrinking::No)
```

<a id="sym-251423"></a>

## ImagePlateFrameCache::FFrameLoadingThread::GetAllActiveCaches

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 636 · function

```
void ImagePlateFrameCache::FFrameLoadingThread::GetAllActiveCaches(TArray<FImagePlateSequenceCacheRef> & OutCaches) const
```

AST · строки 636–649

```
638 Объявляет — TArray<FImagePlateSequenceCacheRef> AllCaches;
640 Объявляет — FScopeLock Lock(&CacheArrayCriticalSection);
641 Перебор — for (auto& WeakCache : ActiveCaches)
643   Объявляет — TSharedPtr<FImagePlateSequenceCache, ESPMode::ThreadSafe> Cache = WeakCache.Pin();
644   Если (Cache.IsValid())
646     Вызывает OutCaches.Add(Cache.ToSharedRef())
```

<a id="sym-251424"></a>

## ImagePlateFrameCache::FFrameLoadingThread::Run

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 652 · function

```
uint32 ImagePlateFrameCache::FFrameLoadingThread::Run()
```

AST · строки 652–714

```
654 Объявляет — static int32 MaxConcurrentLoads = 3;
656 Объявляет — TArray<FOngoingRequest> Requests;
657 Объявляет — TArray<FImagePlateSequenceCacheRef> AllCaches;
659 Цикл — for (;;)
662   Вызывает AllCaches.Reset()
665   Вызывает RemoveStaleCaches()
668   Вызывает GetAllActiveCaches(AllCaches)
671   Вызывает ProcessCompletedRequests(AllCaches, Requests)
674   Объявляет — const uint32 NumToAdd = MaxConcurrentLoads - Requests.Num();
675   Если (!NumToAdd)
677     Вызывает FPlatformProcess::Sleep(0.f)
678     Переходит к следующей итерации — continue;
682   Объявляет — TArray<FPendingFrame> UncachedFrames;
683   Перебор — for (FImagePlateSequenceCacheRef& Cache : AllCaches)
685     Вызывает Cache->GetUncachedFrames(UncachedFrames, NumToAdd)
689   Вызывает Algo::SortBy(UncachedFrames, &FPendingFrame::Offset)
692   Перебор — for (const FPendingFrame& UncachedFrame : UncachedFrames)
694     Объявляет — int32 FrameNumber = UncachedFrame.FrameNumber;
695     Объявляет — FString FilenameToLoad = UncachedFrame.Filename;
697     Вызывает UncachedFrame.Cache->OnPreloadFrame(UncachedFrame.FrameNumber)
699     Объявляет — TFuture<FImagePlateSourceFrame> Future = Async( EAsyncExecution::ThreadPool, [FilenameToLoad, FrameNumber] { return LoadFileData(FilenameToLoad, FrameNumber); } );
707     Вызывает Requests.Add(FOngoingRequest{ UncachedFrame.FrameNumber, MoveTemp(Future), UncachedFrame.Cache })
708     Если (Requests.Num() >= MaxConcurrentLoads)
710       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-251425"></a>

## ImagePlateFrameCache::FFrameLoadingThread::Run::__anonb83839100202

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 702 · function

```
ImagePlateFrameCache::FFrameLoadingThread::Run::__anonb83839100202
```

Лямбда AST · строки 702–704

```
701 Захват лямбды — [FilenameToLoad, FrameNumber]
703 Возвращает LoadFileData(FilenameToLoad, FrameNumber)
```

<a id="sym-251426"></a>

## ImagePlateFrameCache::GetFrameLoader

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 725 · function

```
FFrameLoadingThread & ImagePlateFrameCache::GetFrameLoader()
```

Границы Ctags · строки 725–729

```
727 Объявляет — static FFrameLoadingThread Thread;
728 Возвращает Thread
```

<a id="sym-251427"></a>

## FImagePlateAsyncCache::MakeCache

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 733 · function

```
FImagePlateAsyncCache FImagePlateAsyncCache::MakeCache(const FString & InSequencePath,const FString & InWildcard,float Framerate)
```

AST · строки 733–738

```
735 Объявляет — FImagePlateAsyncCache NewCache;
736 Записывает в NewCache.Impl значение ImagePlateFrameCache::GetFrameLoader().InitializeLoader(InSequencePath, InWildcard, Framerate)
737 Возвращает NewCache
```

<a id="sym-251428"></a>

## FImagePlateAsyncCache::RequestFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 740 · function

```
TSharedFuture<FImagePlateSourceFrame> FImagePlateAsyncCache::RequestFrame(float Time,int32 LeadingPrecacheFrames,int32 TrailingPrecacheFrames)
```

Возвращает результат Impl->GetPrecachedFrame с аргументами Time, LeadingPrecacheFrames, TrailingPrecacheFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–743

```
742 Возвращает Impl->GetPrecachedFrame(Time, LeadingPrecacheFrames, TrailingPrecacheFrames)
```

<a id="sym-251429"></a>

## FImagePlateAsyncCache::Length

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFileSequence.cpp, строка 745 · function

```
int32 FImagePlateAsyncCache::Length() const
```

Возвращает результат Impl->GetNumFrames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–748

```
747 Возвращает Impl->GetNumFrames()
```

<a id="sym-251430"></a>

## FImagePlateFrustumSceneProxy::GetTypeHash

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.cpp, строка 23 · function

```
SIZE_T FImagePlateFrustumSceneProxy::GetTypeHash() const
```

AST · строки 23–27

```
25 Объявляет — static size_t UniquePointer;
26 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-251431"></a>

## FImagePlateFrustumSceneProxy::FImagePlateFrustumSceneProxy

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.cpp, строка 29 · function

```
FImagePlateFrustumSceneProxy::FImagePlateFrustumSceneProxy(const UImagePlateFrustumComponent * InComponent)
```

AST · строки 29–43

```
30 Инициализирует — : FPrimitiveSceneProxy(InComponent)
32 Записывает в bWillEverBeLit значение false
34 Объявляет — UImagePlateComponent* Parent = Cast<UImagePlateComponent>(InComponent->GetAttachParent());
35 Если (Parent && Parent->GetPlate().bFillScreen)
37   Если (AActor* ViewTarget = Parent->FindViewTarget())
39     Записывает в ViewTargetID значение ViewTarget->GetUniqueID()
41   Записывает в InvViewProjectionMatrix значение Parent->GetCachedInvViewProjectionMatrix()
```

<a id="sym-251432"></a>

## FImagePlateFrustumSceneProxy::GetDynamicMeshElements

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.cpp, строка 45 · function

```
void FImagePlateFrustumSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 45–88

```
47 Если (!ViewTargetID)
49   Завершает вызов без значения
52 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
54   Если (!(VisibilityMap & (1 << ViewIndex)))
56     Переходит к следующей итерации — continue;
59   Объявляет — const FSceneView* View = Views[ViewIndex];
62   Если (View->ViewActor.ActorUniqueId == ViewTargetID)
64     Переходит к следующей итерации — continue;
68   Объявляет — const float NearPlaneZ = 1.f;
69   Объявляет — FVector NearPlaneTopLeft = UImagePlateComponent::TransfromFromProjection(InvViewProjectionMatrix, FVector4(-1.f, -1.f, NearPlaneZ, 1.0f));
70   Объявляет — FVector NearPlaneTopRight = UImagePlateComponent::TransfromFromProjection(InvViewProjectionMatrix, FVector4( 1.f, -1.f, NearPlaneZ, 1.0f));
71   Объявляет — FVector NearPlaneBottomLeft = UImagePlateComponent::TransfromFromProjection(InvViewProjectionMatrix, FVector4(-1.f, 1.f, NearPlaneZ, 1.0f));
72   Объявляет — FVector NearPlaneBottomRight = UImagePlateComponent::TransfromFromProjection(InvViewProjectionMatrix, FVector4( 1.f, 1.f, NearPlaneZ, 1.0f));
74   Объявляет — FVector DestinationTopLeft = GetLocalToWorld().TransformPosition(FVector(0.f, -1.f, -1.f));
75   Объявляет — FVector DestinationTopRight = GetLocalToWorld().TransformPosition(FVector(0.f, 1.f, -1.f));
76   Объявляет — FVector DestinationBottomLeft = GetLocalToWorld().TransformPosition(FVector(0.f, -1.f, 1.f));
77   Объявляет — FVector DestinationBottomRight = GetLocalToWorld().TransformPosition(FVector(0.f, 1.f, 1.f));
79   Объявляет — FColor LineColor(255, 0, 255, 128);
81   Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
82   Объявляет — const uint8 DepthPriorityGroup = GetDepthPriorityGroup(View);
83   Вызывает PDI->DrawLine(NearPlaneTopLeft, DestinationTopLeft, LineColor, DepthPriorityGroup )
84   Вызывает PDI->DrawLine(NearPlaneTopRight, DestinationTopRight, LineColor, DepthPriorityGroup )
85   Вызывает PDI->DrawLine(NearPlaneBottomLeft, DestinationBottomLeft, LineColor, DepthPriorityGroup )
86   Вызывает PDI->DrawLine(NearPlaneBottomRight, DestinationBottomRight, LineColor, DepthPriorityGroup )
```

<a id="sym-251433"></a>

## FImagePlateFrustumSceneProxy::GetViewRelevance

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.cpp, строка 90 · function

```
FPrimitiveViewRelevance FImagePlateFrustumSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 90–98

```
92 Объявляет — FPrimitiveViewRelevance Result;
93 Записывает в Result.bDrawRelevance значение IsShown(View)
94 Записывает в Result.bDynamicRelevance значение true
95 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
96 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
97 Возвращает Result
```

<a id="sym-251434"></a>

## FImagePlateFrustumSceneProxy::GetMemoryFootprint

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.cpp, строка 100 · function

```
uint32 FImagePlateFrustumSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 100–100

```
100 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-251435"></a>

## FImagePlateFrustumSceneProxy::GetAllocatedSize

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.cpp, строка 101 · function

```
uint32 FImagePlateFrustumSceneProxy::GetAllocatedSize(void) const
```

AST · строки 101–101

```
101 Возвращает ( FPrimitiveSceneProxy::GetAllocatedSize() )
```

<a id="sym-251436"></a>

## UImagePlateFrustumComponent::UImagePlateFrustumComponent

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.cpp, строка 108 · function

```
UImagePlateFrustumComponent::UImagePlateFrustumComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 108–115

```
109 Инициализирует — : Super(ObjectInitializer)
111 Записывает в bUseEditorCompositing значение true
112 Записывает в bHiddenInGame значение true
113 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
114 Вызывает SetGenerateOverlapEvents(false)
```

<a id="sym-251437"></a>

## UImagePlateFrustumComponent::CreateSceneProxy

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.cpp, строка 117 · function

```
FPrimitiveSceneProxy * UImagePlateFrustumComponent::CreateSceneProxy()
```

AST · строки 117–120

```
119 Возвращает new FImagePlateFrustumSceneProxy(this)
```

<a id="sym-251438"></a>

## UImagePlateFrustumComponent::CalcBounds

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.cpp, строка 122 · function

```
FBoxSphereBounds UImagePlateFrustumComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 122–146

```
124 Объявляет — UImagePlateComponent* Parent = Cast<UImagePlateComponent>(GetAttachParent());
126 Объявляет — FBox MaxBox(TArray<FVector>{ FVector(0, 1, 1), FVector(0, -1, 1), FVector(0, 1, -1), FVector(0, -1, -1), });
133 Записывает в MaxBox значение MaxBox.TransformBy(LocalToWorld)
136 Если (Parent && Parent->GetPlate().bFillScreen)
138   Объявляет — const FMatrix& InvViewProjectionMatrix = Parent->GetCachedInvViewProjectionMatrix();
141   Объявляет — const float NearPlaneZ = 1.f;
142   Обновляет MaxBox операцией += с UImagePlateComponent::TransfromFromProjection(InvViewProjectionMatrix, FVector4(0.f, 0.f, NearPlaneZ, 1.0f))
145 Возвращает FBoxSphereBounds(MaxBox)
```

<a id="sym-251439"></a>

## UImagePlateFrustumComponent::UImagePlateFrustumComponent

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.h, строка 18 · prototype

```
UImagePlateFrustumComponent::UImagePlateFrustumComponent(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0252.md#sym-251436)

<a id="sym-251440"></a>

## UImagePlateFrustumComponent::CreateSceneProxy

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.h, строка 21 · prototype

```
FPrimitiveSceneProxy * UImagePlateFrustumComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0252.md#sym-251437)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-251441"></a>

## UImagePlateFrustumComponent::CalcBounds

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.h, строка 22 · prototype

```
FBoxSphereBounds UImagePlateFrustumComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251438)

<a id="sym-251442"></a>

## UImagePlateFrustumComponent::ShouldRecreateProxyOnUpdateTransform

Plugins/Experimental/ImagePlate/Source/ImagePlate/Private/ImagePlateFrustumComponent.h, строка 23 · function

```
bool UImagePlateFrustumComponent::ShouldRecreateProxyOnUpdateTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-251443"></a>

## AImagePlate::AImagePlate

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlate.h, строка 18 · prototype

```
UE_API AImagePlate::AImagePlate(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0252.md#sym-251353)

<a id="sym-251444"></a>

## AImagePlate::GetImagePlateComponent

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlate.h, строка 20 · function

```
UImagePlateComponent * AImagePlate::GetImagePlateComponent() const
```

AST · строки 20–23

```
22 Возвращает ImagePlate
```

<a id="sym-251445"></a>

## FImagePlateParameters::FImagePlateParameters

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 23 · prototype

```
UE_API FImagePlateParameters::FImagePlateParameters()
```

[Разбор связанной реализации](symbols-0252.md#sym-251369)

<a id="sym-251446"></a>

## UImagePlateComponent::UImagePlateComponent

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 63 · prototype

```
UE_API UImagePlateComponent::UImagePlateComponent(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0252.md#sym-251370)

<a id="sym-251447"></a>

## UImagePlateComponent::TransfromFromProjection

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 65 · function

```
FVector UImagePlateComponent::TransfromFromProjection(const FMatrix & Matrix,const FVector4 & InVector)
```

AST · строки 65–75

```
67 Объявляет — FVector4 HomogenousVector = Matrix.TransformFVector4(InVector);
68 Объявляет — FVector ReturnVector = HomogenousVector;
69 Если (HomogenousVector.W != 0.0f)
71   Обновляет ReturnVector операцией /= с HomogenousVector.W
74 Возвращает ReturnVector
```

<a id="sym-251448"></a>

## UImagePlateComponent::SetImagePlate

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 79 · prototype

```
UE_API void UImagePlateComponent::SetImagePlate(FImagePlateParameters Plate)
```

[Разбор связанной реализации](symbols-0252.md#sym-251374)

Комментарий исходника

```
Add an image plate to this actor
```

<a id="sym-251449"></a>

## UImagePlateComponent::GetPlate

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 83 · function

```
FImagePlateParameters UImagePlateComponent::GetPlate() const
```

AST · строки 83–86

```
85 Возвращает Plate
```

<a id="sym-251450"></a>

## UImagePlateComponent::OnRenderTextureChanged

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 90 · prototype

```
UE_API void UImagePlateComponent::OnRenderTextureChanged()
```

[Разбор связанной реализации](symbols-0252.md#sym-251375)

Комментарий исходника

```
Called by sequencer if a texture is changed
```

<a id="sym-251451"></a>

## UImagePlateComponent::GetCachedViewProjectionMatrix

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 93 · function

```
const FMatrix & UImagePlateComponent::GetCachedViewProjectionMatrix() const
```

Границы Ctags · строки 93–96

```
95 Возвращает ViewProjectionMatrix
```

<a id="sym-251452"></a>

## UImagePlateComponent::GetCachedInvViewProjectionMatrix

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 99 · function

```
const FMatrix & UImagePlateComponent::GetCachedInvViewProjectionMatrix() const
```

Границы Ctags · строки 99–102

```
101 Возвращает InvViewProjectionMatrix
```

<a id="sym-251453"></a>

## UImagePlateComponent::TickComponent

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 105 · prototype

```
UE_API void UImagePlateComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0252.md#sym-251372)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-251454"></a>

## UImagePlateComponent::CreateSceneProxy

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 106 · prototype

```
UE_API FPrimitiveSceneProxy * UImagePlateComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0252.md#sym-251378)

<a id="sym-251455"></a>

## UImagePlateComponent::OnUpdateTransform

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 107 · prototype

```
UE_API void UImagePlateComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0252.md#sym-251373)

<a id="sym-251456"></a>

## UImagePlateComponent::CalcBounds

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 108 · prototype

```
UE_API FBoxSphereBounds UImagePlateComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251382)

<a id="sym-251457"></a>

## UImagePlateComponent::GetMaterial

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 109 · prototype

```
UE_API UMaterialInterface * UImagePlateComponent::GetMaterial(int32 Index) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251379)

<a id="sym-251458"></a>

## UImagePlateComponent::GetUsedMaterials

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 110 · prototype

```
UE_API void UImagePlateComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251381)

<a id="sym-251459"></a>

## UImagePlateComponent::SetMaterial

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 111 · prototype

```
UE_API void UImagePlateComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0252.md#sym-251380)

<a id="sym-251460"></a>

## UImagePlateComponent::OnRegister

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 112 · prototype

```
UE_API void UImagePlateComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0252.md#sym-251371)

<a id="sym-251461"></a>

## UImagePlateComponent::PostEditChangeProperty

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 114 · prototype

```
UE_API void UImagePlateComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0252.md#sym-251384)

<a id="sym-251462"></a>

## UImagePlateComponent::PostEditUndo

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 115 · prototype

```
UE_API void UImagePlateComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0252.md#sym-251385)

<a id="sym-251463"></a>

## UImagePlateComponent::GetImagePlateProperty

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 120 · prototype

```
UE_API FStructProperty * UImagePlateComponent::GetImagePlateProperty()
```

[Разбор связанной реализации](symbols-0252.md#sym-251386)

Комментарий исходника

```
Access the property relating to this component's image plate
```

<a id="sym-251464"></a>

## UImagePlateComponent::FindViewTarget

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 126 · prototype

```
UE_API AActor * UImagePlateComponent::FindViewTarget() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251383)

Комментарий исходника

```
Finds a view target that this image plate is presenting to
```

<a id="sym-251465"></a>

## UImagePlateComponent::UpdateMaterialParametersForMedia

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 130 · prototype

```
UE_API void UImagePlateComponent::UpdateMaterialParametersForMedia()
```

[Разбор связанной реализации](symbols-0252.md#sym-251377)

<a id="sym-251466"></a>

## UImagePlateComponent::UpdateTransformScale

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateComponent.h, строка 132 · prototype

```
UE_API void UImagePlateComponent::UpdateTransformScale()
```

[Разбор связанной реализации](symbols-0252.md#sym-251376)

<a id="sym-251467"></a>

## UImagePlateFileSequence::UImagePlateFileSequence

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 39 · prototype

```
UE_API UImagePlateFileSequence::UImagePlateFileSequence(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0252.md#sym-251389)

<a id="sym-251468"></a>

## UImagePlateFileSequence::GetAsyncCache

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 56 · prototype

```
UE_API FImagePlateAsyncCache UImagePlateFileSequence::GetAsyncCache()
```

[Разбор связанной реализации](symbols-0252.md#sym-251390)

Комментарий исходника

```
Create a new image cache for this sequence
```

<a id="sym-251469"></a>

## FImagePlateSourceFrame::FImagePlateSourceFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 63 · prototype

```
UE_API FImagePlateSourceFrame::FImagePlateSourceFrame()
```

[Разбор связанной реализации](symbols-0252.md#sym-251391)

Комментарий исходника

```
Default constructor
```

<a id="sym-251470"></a>

## FImagePlateSourceFrame::FImagePlateSourceFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 65 · prototype

```
UE_API FImagePlateSourceFrame::FImagePlateSourceFrame(const TArray64<uint8> & InData,uint32 InWidth,uint32 InHeight,uint32 InBitDepth)
```

[Разбор связанной реализации](symbols-0252.md#sym-251392)

Комментарий исходника

```
Construction from an array of data, and a given width/height/bitdepth
```

<a id="sym-251471"></a>

## FImagePlateSourceFrame::IsValid

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 68 · prototype

```
UE_API bool FImagePlateSourceFrame::IsValid() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251393)

Комментарий исходника

```
Check whether this source frame has valid data
```

<a id="sym-251472"></a>

## FImagePlateSourceFrame::CopyTo

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 71 · prototype

```
UE_API TFuture<void> FImagePlateSourceFrame::CopyTo(UTexture * DestinationTexture)
```

[Разбор связанной реализации](symbols-0252.md#sym-251395)

Комментарий исходника

```
Copy the contents of this frame to the specified texture
```

<a id="sym-251473"></a>

## FImagePlateSourceFrame::AsSlateTexture

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 74 · prototype

```
UE_API TSharedRef<FSlateTextureData,ESPMode::ThreadSafe> FImagePlateSourceFrame::AsSlateTexture() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251397)

Комментарий исходника

```
Copy this source frame into a slate texture data format
```

<a id="sym-251474"></a>

## FImagePlateSourceFrame::EnsureTextureMetrics

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 79 · prototype

```
bool FImagePlateSourceFrame::EnsureTextureMetrics(UTexture * DestinationTexture) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251394)

Комментарий исходника

```
Ensure the specified texture metrics match this frame
```

<a id="sym-251475"></a>

## FImagePlateAsyncCache::MakeCache

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 92 · prototype

```
UE_API FImagePlateAsyncCache FImagePlateAsyncCache::MakeCache(const FString & InSequencePath,const FString & InWildcard,float Framerate)
```

[Разбор связанной реализации](symbols-0252.md#sym-251427)

Комментарий исходника

```
Make a new cache for the specified folder, wildcard and framerate
```

<a id="sym-251476"></a>

## FImagePlateAsyncCache::RequestFrame

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 96 · prototype

```
UE_API TSharedFuture<FImagePlateSourceFrame> FImagePlateAsyncCache::RequestFrame(float Time,int32 LeadingPrecacheFrames,int32 TrailingPrecacheFrames)
```

[Разбор связанной реализации](symbols-0252.md#sym-251428)

Комментарий исходника

```
@todo: sequencer-timecode: frame accuracy
```

<a id="sym-251477"></a>

## FImagePlateAsyncCache::Length

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 99 · prototype

```
UE_API int32 FImagePlateAsyncCache::Length() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251429)

Комментарий исходника

```
Get the length of the sequence in frames
```

<a id="sym-251478"></a>

## FImagePlateAsyncCache::FImagePlateAsyncCache

Plugins/Experimental/ImagePlate/Source/ImagePlate/Public/ImagePlateFileSequence.h, строка 102 · function

```
FImagePlateAsyncCache::FImagePlateAsyncCache()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-251479"></a>

## UAssetDefinition_ImagePlateFileSequence::GetAssetDisplayName

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/AssetDefinition_ImagePlateFileSequence.h, строка 17 · function

```
FText UAssetDefinition_ImagePlateFileSequence::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ImagePlateFileSequence", "Image Plate File Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ImagePlateFileSequence", "Image Plate File Sequence")
```

<a id="sym-251480"></a>

## UAssetDefinition_ImagePlateFileSequence::GetAssetColor

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/AssetDefinition_ImagePlateFileSequence.h, строка 18 · function

```
FLinearColor UAssetDefinition_ImagePlateFileSequence::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(105, 0, 60))
```

<a id="sym-251481"></a>

## UAssetDefinition_ImagePlateFileSequence::GetAssetClass

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/AssetDefinition_ImagePlateFileSequence.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ImagePlateFileSequence::GetAssetClass() const
```

Возвращает результат UImagePlateFileSequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UImagePlateFileSequence::StaticClass()
```

<a id="sym-251482"></a>

## UAssetDefinition_ImagePlateFileSequence::GetAssetCategories

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/AssetDefinition_ImagePlateFileSequence.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ImagePlateFileSequence::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_ImagePlateFileSequenceSubMenu", "Other"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-251483"></a>

## FImagePlateEditorStyle::FImagePlateEditorStyle

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateEditor.cpp, строка 17 · function

```
FImagePlateEditorStyle::FImagePlateEditorStyle()
```

AST · строки 17–31

```
17 Инициализирует — : FSlateStyleSet("ImagePlateEditorStyle")
19 Объявляет — const FVector2D Icon16x16(16.f, 16.f);
20 Объявляет — const FVector2D Icon64x64(64.f, 64.f);
22 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/ImagePlate/Resources/Icons"))
24 Вызывает Set("ClassIcon.ImagePlate", new FSlateImageBrush(RootToContentDir(TEXT("ImagePlate_16x.png")), Icon16x16))
25 Вызывает Set("ClassThumbnail.ImagePlate", new FSlateImageBrush(RootToContentDir(TEXT("ImagePlate_64x.png")), Icon64x64))
27 Вызывает Set("ClassIcon.ImagePlateComponent", new FSlateImageBrush(RootToContentDir(TEXT("ImagePlate_16x.png")), Icon16x16))
28 Вызывает Set("ClassThumbnail.ImagePlateComponent", new FSlateImageBrush(RootToContentDir(TEXT("ImagePlate_64x.png")), Icon64x64))
30 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-251484"></a>

## FImagePlateEditorStyle::~FImagePlateEditorStyle

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateEditor.cpp, строка 33 · function

```
FImagePlateEditorStyle::~FImagePlateEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-251485"></a>

## FImagePlateEditorStyle::Get

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateEditor.cpp, строка 40 · function

```
FImagePlateEditorStyle & FImagePlateEditorStyle::Get()
```

Границы Ctags · строки 40–47

```
42 Если (!Singleton.IsSet())
44   Вызывает Singleton.Emplace()
46 Возвращает Singleton.GetValue()
```

<a id="sym-251486"></a>

## FImagePlateEditorStyle::Destroy

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateEditor.cpp, строка 49 · function

```
void FImagePlateEditorStyle::Destroy()
```

Передаёт управление Singleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Singleton.Reset()
```

<a id="sym-251487"></a>

## FImagePlateEditorModule::StartupModule

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateEditor.cpp, строка 64 · function

```
void FImagePlateEditorModule::StartupModule()
```

AST · строки 64–74

```
66 Вызывает FImagePlateEditorStyle::Get()
68 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
69 Вызывает SettingsModule.RegisterSettings("Project", "Plugins", "ImagePlate", LOCTEXT("ImagePlateEditorSettingsName", "Image Plate"), LOCTEXT("ImagePlateEditorSettingsDescription", "Configure settings for the Image Plate plugin."), GetMutableDefault<UImagePlateSettings>() )
```

<a id="sym-251488"></a>

## FImagePlateEditorModule::ShutdownModule

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateEditor.cpp, строка 76 · function

```
void FImagePlateEditorModule::ShutdownModule()
```

AST · строки 76–85

```
78 Вызывает FImagePlateEditorStyle::Destroy()
80 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
81 Если (SettingsModule)
83   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "ImagePlate")
```

<a id="sym-251489"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateEditor.cpp, строка 88 · prototype

```
IMPLEMENT_MODULE(FImagePlateEditorModule,ImagePlateEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-251490"></a>

## UImagePlateFileSequenceFactory::UImagePlateFileSequenceFactory

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateFileSequenceFactory.cpp, строка 10 · function

```
UImagePlateFileSequenceFactory::UImagePlateFileSequenceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bCreateNew значение true
14 Записывает в SupportedClass значение UImagePlateFileSequence::StaticClass()
```

<a id="sym-251491"></a>

## UImagePlateFileSequenceFactory::GetDisplayName

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateFileSequenceFactory.cpp, строка 17 · function

```
FText UImagePlateFileSequenceFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ImagePlateFileSequenceFactoryDescription", "Image Plate File Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("ImagePlateFileSequenceFactoryDescription", "Image Plate File Sequence")
```

<a id="sym-251492"></a>

## UImagePlateFileSequenceFactory::FactoryCreateNew

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateFileSequenceFactory.cpp, строка 22 · function

```
UObject * UImagePlateFileSequenceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–25

```
24 Возвращает NewObject<UImagePlateFileSequence>(InParent, Name, Flags)
```

<a id="sym-251493"></a>

## UImagePlateFileSequenceFactory::UImagePlateFileSequenceFactory

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateFileSequenceFactory.h, строка 13 · prototype

```
UImagePlateFileSequenceFactory::UImagePlateFileSequenceFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0252.md#sym-251490)

<a id="sym-251494"></a>

## UImagePlateFileSequenceFactory::GetDisplayName

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateFileSequenceFactory.h, строка 15 · prototype

```
FText UImagePlateFileSequenceFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251491)

<a id="sym-251495"></a>

## UImagePlateFileSequenceFactory::FactoryCreateNew

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/Private/ImagePlateFileSequenceFactory.h, строка 16 · prototype

```
UObject * UImagePlateFileSequenceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0252.md#sym-251492)

<a id="sym-251496"></a>

## FCommandsStyle::Initialize

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/CommandsStyle.cpp, строка 16 · function

```
void FCommandsStyle::Initialize()
```

AST · строки 16–23

```
18 Если (!StyleInstance.IsValid())
20   Записывает в StyleInstance значение Create()
21   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-251497"></a>

## FCommandsStyle::Shutdown

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/CommandsStyle.cpp, строка 25 · function

```
void FCommandsStyle::Shutdown()
```

AST · строки 25–30

```
27 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
28 Вызывает ensure(StyleInstance.IsUnique())
29 Вызывает StyleInstance.Reset()
```

<a id="sym-251498"></a>

## FCommandsStyle::ReloadTextures

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/CommandsStyle.cpp, строка 32 · function

```
void FCommandsStyle::ReloadTextures()
```

AST · строки 32–38

```
34 Если (FSlateApplication::IsInitialized())
36   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-251499"></a>

## FCommandsStyle::Get

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/CommandsStyle.cpp, строка 40 · function

```
const ISlateStyle & FCommandsStyle::Get()
```

Границы Ctags · строки 40–44

```
43 Возвращает *StyleInstance
```

<a id="sym-251500"></a>

## FCommandsStyle::GetStyleSetName

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/CommandsStyle.cpp, строка 46 · function

```
FName FCommandsStyle::GetStyleSetName()
```

AST · строки 46–50

```
48 Объявляет — static FName StyleSetName(TEXT("CommandsStyle"));
49 Возвращает StyleSetName
```

<a id="sym-251501"></a>

## FCommandsStyle::Create

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/CommandsStyle.cpp, строка 56 · function

```
TSharedRef<class FSlateStyleSet> FCommandsStyle::Create()
```

AST · строки 56–65

```
58 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShareable(new FSlateStyleSet("CommandsStyle"));
59 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("InEditorDocumentation")->GetBaseDir() / TEXT("Resources"))
61 Вызывает Style->Set("InEditorDocumentation.OpenTutorial", new IMAGE_BRUSH(TEXT("EditorTutorial_64x"), Icon64x64))
62 Вызывает Style->Set("InEditorDocumentation.OpenSearch", new IMAGE_BRUSH(TEXT("Search_40x"), SearchIcon40x40))
64 Возвращает Style
```

<a id="sym-251502"></a>

## FDocumentationCommands::RegisterCommands

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/DocumentationCommands.cpp, строка 8 · function

```
void FDocumentationCommands::RegisterCommands()
```

AST · строки 8–15

```
11 Вызывает UI_COMMAND(OpenTutorial, "Open Tutorial", "Open Tutorial", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(OpenSearch, "Search Epic Developer Community", "Search the Epic Developer Community", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-251503"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogDocumentation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-251504"></a>

## FInEditorDocumentationModule::StartupModule

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 37 · function

```
void FInEditorDocumentationModule::StartupModule()
```

AST · строки 37–101

```
42 Вызывает FCommandsStyle::Initialize()
43 Вызывает FCommandsStyle::ReloadTextures()
46 Вызывает FDocumentationCommands::Register()
49 Записывает в PluginCommands значение MakeShareable(new FUICommandList)
51 Вызывает check(PluginCommands.IsValid())
54 Вызывает PluginCommands->MapAction( FDocumentationCommands::Get().OpenTutorial, FExecuteAction::CreateRaw(this, &FInEditorDocumentationModule::OnToggleTutorialClicked) )
60 Вызывает PluginCommands->MapAction( FDocumentationCommands::Get().OpenSearch, FExecuteAction::CreateRaw(this, &FInEditorDocumentationModule::OnSearchClicked) )
66 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>(TEXT("Settings"));
69 Записывает в ModuleConfigSettings значение SettingsModule.RegisterSettings( SettingsContainerName, SettingsCategoryName, SettingsSectionName, DisplayName, Description, GetMutableDefault<UInEditorDocumentationSettings>() )
79 Если (ModuleConfigSettings.IsValid())
81   Вызывает ModuleConfigSettings->OnModified().BindRaw(this, &FInEditorDocumentationModule::HandleSettingsModified)
85 Объявляет — const UInEditorDocumentationSettings* Settings = GetDefault<UInEditorDocumentationSettings>();
86 Если (Settings)
88   Записывает в bShowSearch значение Settings->bEnableEdcSearch
92 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FInEditorDocumentationModule::RegisterMenus))
95 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(SearchTabName, FOnSpawnTab::CreateRaw(this, &FInEditorDocumentationModule::OnSpawnSearchTab)) .SetDisplayName(LOCTEXT("InEditorSearchTabName", "EDC Search")) .SetMenuType(ETabSpawnerMenuType::Hidden)
100 Вызывает ExtendLevelEditorLayout()
```

<a id="sym-251505"></a>

## FInEditorDocumentationModule::ShutdownModule

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 103 · function

```
void FInEditorDocumentationModule::ShutdownModule()
```

AST · строки 103–111

```
109 Объявляет — ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>(TEXT("Settings"));
110 Вызывает SettingsModule.UnregisterSettings(SettingsContainerName, SettingsCategoryName, SettingsSectionName)
```

<a id="sym-251506"></a>

## FInEditorDocumentationModule::OnToggleTutorialClicked

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 113 · function

```
void FInEditorDocumentationModule::OnToggleTutorialClicked()
```

AST · строки 113–136

```
116 Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
119 Объявляет — const TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
122 Объявляет — TSharedPtr<SDockTab> FindTabResult = LevelEditorTabManager->FindExistingLiveTab(TutorialTabName);
124 Если (FindTabResult.IsValid() && TutorialWebBrowser.IsValid())
127   Вызывает FindTabResult->RequestCloseTab()
129   Вызывает TutorialWebBrowser.Reset()
131 Иначе
134   Вызывает LevelEditorTabManager->TryInvokeTab(TutorialTabName)
```

<a id="sym-251507"></a>

## FInEditorDocumentationModule::OnSearchClicked

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 138 · function

```
void FInEditorDocumentationModule::OnSearchClicked()
```

AST · строки 138–155

```
142 Объявляет — TSharedPtr<SDockTab> FindTabResult = FGlobalTabmanager::Get()->FindExistingLiveTab(SearchTabName);
144 Если (FindTabResult.IsValid() && SearchWebBrowser.IsValid())
147   Объявляет — FString Url = ConstructSearchUrl();
148   Вызывает SearchWebBrowser->LoadURL(Url)
150 Иначе
153   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(SearchTabName)
```

<a id="sym-251508"></a>

## FInEditorDocumentationModule::GetFirstSelectedActor

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 157 · function

```
TObjectPtr<AActor> FInEditorDocumentationModule::GetFirstSelectedActor()
```

AST · строки 157–183

```
159 Объявляет — TArray<TObjectPtr<AActor>> SelectedActors;
162 Если (GEditor)
165   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
168     Объявляет — TObjectPtr<AActor> AsActor = Cast<AActor>(*It);
169     Если (AsActor != nullptr)
171       Вызывает SelectedActors.Add(AsActor)
177 Если (SelectedActors.Num() > 0)
179   Возвращает SelectedActors[0]
182 Возвращает nullptr
```

<a id="sym-251509"></a>

## FInEditorDocumentationModule::RegisterMenus

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 185 · function

```
void FInEditorDocumentationModule::RegisterMenus()
```

AST · строки 185–214

```
188 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
191 Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.PlayToolBar");
194 Объявляет — FToolMenuSection& Section = ToolbarMenu->FindOrAddSection("PluginTools");
197 Объявляет — FToolMenuEntry& OpenDocEntry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(FDocumentationCommands::Get().OpenTutorial));
198 Вызывает OpenDocEntry.SetCommandList(PluginCommands)
201 Объявляет — const FToolMenuEntry& Entry = FToolMenuEntry::InitMenuEntryWithCommandList(FDocumentationCommands::Get().OpenSearch, PluginCommands, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), NAME_None, TOptional<FName>(FName("SearchEdc")));
202 Объявляет — FToolMenuEntry& SearchEdcEntry = Section.AddEntry(Entry);
205 Записывает в SearchEdcEntry.Visibility значение TAttribute<EVisibility>::CreateLambda([this]() { return bShowSearch ? EVisibility::Visible : EVisibility::Hidden; })
210 Записывает в SearchEntry значение &SearchEdcEntry
```

<a id="sym-251510"></a>

## FInEditorDocumentationModule::RegisterMenus::__anon1e2c58140102

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 206 · function

```
FInEditorDocumentationModule::RegisterMenus::__anon1e2c58140102()
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [this]
207 Возвращает bShowSearch ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-251511"></a>

## FInEditorDocumentationModule::ExtendLevelEditorLayout

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 216 · function

```
void FInEditorDocumentationModule::ExtendLevelEditorLayout()
```

AST · строки 216–254

```
219 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
221 Вызывает LevelEditorModule.OnRegisterTabs().AddLambda([this](TSharedPtr<FTabManager> TabManager) { // Register the tutorial tab spawner TabManager->RegisterTabSpawner(TutorialTabName, FOnSpawnTab::CreateRaw(this, &FInEditorDocumentationModule::OnSpawnTutorialTab)) .SetDisplayName(LOCTEXT("InEditorTutorialTabName", "Tutorial")) .SetMenuType(ETabSpawnerMenuType::Hidden); })
230 Вызывает LevelEditorModule.OnRegisterLayoutExtensions().AddLambda([](FLayoutExtender& Extender) { Extender.ExtendLayout(LevelEditorTabIds::LevelEditorViewport, ELayoutExtensionPosition::Above, FTabManager::FTab(TutorialTabName, ETabState::OpenedTab)); })
236 Вызывает LevelEditorModule.OnLevelEditorCreated().AddLambda([this](TSharedPtr<ILevelEditor> LevelEditorInstance) { float ReloadDelay = 3.5f; LevelEditorInstance->GetTabManager()->TryInvokeTab(TutorialTabName); FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([this](float) { if (this->TutorialWebBrowser.IsValid()) { FString TutorialUrl = this->GetTutorialUrl(); UE_LOGF(LogDocumentation, Display, "Force tutorial url reload after delay: %ls", *TutorialUrl); this->TutorialWebBrowser->LoadURL(TutorialUrl); } return false; }), ReloadDelay ); })
```

<a id="sym-251512"></a>

## FInEditorDocumentationModule::ExtendLevelEditorLayout::__anon1e2c58140202

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 222 · function

```
FInEditorDocumentationModule::ExtendLevelEditorLayout::__anon1e2c58140202(TSharedPtr<FTabManager> TabManager)
```

Лямбда AST · строки 222–227

```
221 Захват лямбды — [this]
224 Вызывает TabManager->RegisterTabSpawner(TutorialTabName, FOnSpawnTab::CreateRaw(this, &FInEditorDocumentationModule::OnSpawnTutorialTab)) .SetDisplayName(LOCTEXT("InEditorTutorialTabName", "Tutorial")) .SetMenuType(ETabSpawnerMenuType::Hidden)
```

<a id="sym-251513"></a>

## FInEditorDocumentationModule::ExtendLevelEditorLayout::__anon1e2c58140302

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 231 · function

```
FInEditorDocumentationModule::ExtendLevelEditorLayout::__anon1e2c58140302(FLayoutExtender& Extender)
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — []
232 Вызывает Extender.ExtendLayout(LevelEditorTabIds::LevelEditorViewport, ELayoutExtensionPosition::Above, FTabManager::FTab(TutorialTabName, ETabState::OpenedTab))
```

<a id="sym-251514"></a>

## FInEditorDocumentationModule::ExtendLevelEditorLayout::__anon1e2c58140402

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 237 · function

```
FInEditorDocumentationModule::ExtendLevelEditorLayout::__anon1e2c58140402(TSharedPtr<ILevelEditor> LevelEditorInstance)
```

Лямбда AST · строки 237–253

```
236 Захват лямбды — [this]
238 Объявляет — float ReloadDelay = 3.5f;
239 Вызывает LevelEditorInstance->GetTabManager()->TryInvokeTab(TutorialTabName)
240 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([this](float) { if (this->TutorialWebBrowser.IsValid()) { FString TutorialUrl = this->GetTutorialUrl(); UE_LOGF(LogDocumentation, Display, "Force tutorial url reload after delay: %ls", *TutorialUrl); this->TutorialWebBrowser->LoadURL(TutorialUrl); } return false; }), ReloadDelay )
```

<a id="sym-251515"></a>

## FInEditorDocumentationModule::ExtendLevelEditorLayout::__anon1e2c58140402::__anon1e2c58140502

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 242 · function

```
FInEditorDocumentationModule::ExtendLevelEditorLayout::__anon1e2c58140402::__anon1e2c58140502(float)
```

Лямбда AST · строки 242–250

```
241 Захват лямбды — [this]
243 Если (this->TutorialWebBrowser.IsValid())
245   Объявляет — FString TutorialUrl = this->GetTutorialUrl();
246   Вызывает UE_LOGF(LogDocumentation, Display, "Force tutorial url reload after delay: %ls", *TutorialUrl)
247   Вызывает this->TutorialWebBrowser->LoadURL(TutorialUrl)
249 Возвращает false
```

<a id="sym-251516"></a>

## FInEditorDocumentationModule::GetTutorialUrl

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 256 · function

```
FString FInEditorDocumentationModule::GetTutorialUrl()
```

AST · строки 256–282

```
259 Объявляет — FString DefaultUrl = TEXT("https://dev.epicgames.com/documentation/unreal-engine/");
260 Объявляет — FString Url = DefaultUrl;
263 Объявляет — UInEditorDocumentationSettings* AsModuleSettings;
264 Объявляет — TWeakObjectPtr<UObject> ModuleSettings = ModuleConfigSettings->GetSettingsObject();
267 Если (ModuleSettings.IsValid())
269   Записывает в AsModuleSettings значение Cast<UInEditorDocumentationSettings>(ModuleSettings)
270   Если (AsModuleSettings != nullptr)
272     Записывает в Url значение AsModuleSettings->TutorialUrl
276 Если (!Url.StartsWith(TEXT("https://dev.epicgames.com/")))
278   Вызывает UE_LOGF(LogDocumentation, Display, "URL must belong to dev.epicgames.com")
279   Возвращает DefaultUrl
281 Возвращает Url
```

<a id="sym-251517"></a>

## FInEditorDocumentationModule::HandleLoadErrorContent

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 284 · function

```
void FInEditorDocumentationModule::HandleLoadErrorContent()
```

AST с фрагментами · строки 284–294

```
286 Вызывает UE_LOGF(LogDocumentation, Display, "Page load error")
287 Объявляет — FString NotFoundContentPath = FPaths::ProjectDir() / TEXT("Plugins/InEditorDocumentation/Resources/page-not-found.html");
288 Объявляет — FString Content;
289 Если (FFileHelper::LoadFileToString(Content, *NotFoundContentPath) && TutorialWebBrowser.IsValid())
291   Вызывает TutorialWebBrowser->StopLoad()
292   Вызывает TutorialWebBrowser->LoadString(Content, TEXT("404"))
```

<a id="sym-251518"></a>

## FInEditorDocumentationModule::ConstructSearchUrl

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 297 · function

```
FString FInEditorDocumentationModule::ConstructSearchUrl()
```

AST с фрагментами · строки 297–357

```
300 Объявляет — FString DefaultUrl = TEXT("https://dev.epicgames.com/community/search?types=document&application=unreal_engine&page=1&sort_by=relevancy&published_at_range=any_time");
301 Объявляет — FString Url = DefaultUrl;
304 Объявляет — UInEditorDocumentationSettings* AsModuleSettings;
305 Объявляет — TWeakObjectPtr<UObject> ModuleSettings = ModuleConfigSettings->GetSettingsObject();
308 Объявляет — TObjectPtr<AActor> SelectedActor = GetFirstSelectedActor();
311 Если (SelectedActor)
314   Объявляет — TObjectPtr<UClass> FirstActorClass = SelectedActor->GetClass();
315   Объявляет — FString ActorClassName = FirstActorClass->GetName().ToLower();
317   Объявляет — bool bConfigUrlFound = false;
319   Если (ModuleSettings.IsValid())
322     Записывает в AsModuleSettings значение Cast<UInEditorDocumentationSettings>(ModuleSettings)
323     Если (AsModuleSettings != nullptr)
325       Если (AsModuleSettings->DocumentationPages.Contains(ActorClassName))
327         Записывает в Url значение AsModuleSettings->DocumentationPages[ActorClassName]
328         Записывает в bConfigUrlFound значение true
329         Вызывает UE_LOGF(LogDocumentation, Display, "Found class [%ls] with url [%ls]", *ActorClassName, *Url)
335   Если (!bConfigUrlFound)
338     Объявляет — FString BaseUrl = TEXT("https://dev.epicgames.com/community/search");
339     Объявляет — FString Options = TEXT("&types=document&application=unreal_engine&page=1&sort_by=relevancy&published_at_range=any_time");
341     Объявляет — FStringFormatOrderedArguments UrlArguments;
342     Вызывает UrlArguments.Add(*BaseUrl)
343     Вызывает UrlArguments.Add(*ActorClassName)
344     Вызывает UrlArguments.Add(*Options)
346     Записывает в Url значение FString::Format(TEXT("{0}?query={1}{2}"), UrlArguments)
347     Вызывает UE_LOGF(LogDocumentation, Display, "Searching edc for actor [%ls] with url [%ls]", *ActorClassName, *Url)
351 Если (!Url.StartsWith(TEXT("https://dev.epicgames.com/")))
353   Вызывает UE_LOGF(LogDocumentation, Display, "URL must belong to dev.epicgames.com")
354   Возвращает DefaultUrl
356 Возвращает Url
```

<a id="sym-251519"></a>

## FInEditorDocumentationModule::OnSpawnTutorialTab

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 359 · function

```
TSharedRef<class SDockTab> FInEditorDocumentationModule::OnSpawnTutorialTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 359–410

```
361 Объявляет — IWebBrowserModule& WebBrowserModule = IWebBrowserModule::Get();
362 Если (!IWebBrowserModule::IsAvailable() || !WebBrowserModule.IsWebModuleAvailable())
364   Вызывает UE_LOGF(LogDocumentation, Display, "WebBrowserModule isn't available! Can't display Tutorial tab web content.")
365   Возвращает SNew(SDockTab) .TabRole(ETabRole::DocumentTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0, 32, 0, 0)) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Unable to display Tutorial content")) .Justification(ETextJustify::Center) ] ]
389 Объявляет — FString Url = GetTutorialUrl();
392 Вызывает SAssignNew(TutorialWebBrowser, SWebBrowser) .InitialURL(Url) .ShowControls(true) .ShowAddressBar(false) .ShowErrorMessage(true) .SupportsTransparency(true) .PopupMenuMethod(EPopupMethod::UseCurrentWindow) .OnBeforeNavigation(SWebBrowser::FOnBeforeBrowse::CreateRaw(this, &FInEditorDocumentationModule::HandleEdcNavigation)) .OnLoadError(FSimpleDelegate::CreateRaw(this, &FInEditorDocumentationModule::HandleLoadErrorContent)) .OnLoadCompleted(FSimpleDelegate::CreateRaw(this, &FInEditorDocumentationModule::HandleTutorialLoadCompleted))
404 Возвращает SNew(SDockTab) .TabRole(ETabRole::DocumentTab) .OnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FInEditorDocumentationModule::HandleTutorialTabClosed)) [ TutorialWebBrowser.ToSharedRef() ]
```

<a id="sym-251520"></a>

## FInEditorDocumentationModule::OnSpawnSearchTab

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 412 · function

```
TSharedRef<SDockTab> FInEditorDocumentationModule::OnSpawnSearchTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 412–458

```
414 Объявляет — IWebBrowserModule& WebBrowserModule = IWebBrowserModule::Get();
415 Если (!IWebBrowserModule::IsAvailable() || !WebBrowserModule.IsWebModuleAvailable())
417   Вызывает UE_LOGF(LogDocumentation, Display, "WebBrowserModule isn't available! Can't display Search tab web content.")
418   Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0, 32, 0, 0)) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Unable to display Search content")) .Justification(ETextJustify::Center) ] ]
442 Объявляет — FString Url = ConstructSearchUrl();
445 Вызывает SAssignNew(SearchWebBrowser, SWebBrowser) .InitialURL(Url) .ShowControls(true) .ShowAddressBar(false) .PopupMenuMethod(EPopupMethod::UseCurrentWindow) .OnBeforeNavigation(SWebBrowser::FOnBeforeBrowse::CreateRaw(this, &FInEditorDocumentationModule::HandleEdcNavigation)) .OnLoadCompleted(FSimpleDelegate::CreateRaw(this, &FInEditorDocumentationModule::HandleSearchLoadCompleted))
453 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SearchWebBrowser.ToSharedRef() ]
```

<a id="sym-251521"></a>

## FInEditorDocumentationModule::HandleTutorialTabClosed

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 460 · function

```
void FInEditorDocumentationModule::HandleTutorialTabClosed(TSharedRef<SDockTab> ClosedTab)
```

AST · строки 460–468

```
464 Если (!bUserDismissedTutorialNotification && !TutorialToast.IsValid())
466   Вызывает DisplayTutorialToastNotification()
```

<a id="sym-251522"></a>

## FInEditorDocumentationModule::HandleEdcNavigation

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 470 · function

```
bool FInEditorDocumentationModule::HandleEdcNavigation(const FString & NavUrl,const FWebNavigationRequest & Nav)
```

AST · строки 470–483

```
473 Если (NavUrl.StartsWith(TEXT("https://dev.epicgames.com/")))
475   Возвращает false
477 Иначе
480   Вызывает UE_LOGF(LogDocumentation, Display, "URLs external to dev.epicgames.com are disabled")
481   Возвращает true
```

<a id="sym-251523"></a>

## FInEditorDocumentationModule::HandleTutorialLoadCompleted

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 485 · function

```
void FInEditorDocumentationModule::HandleTutorialLoadCompleted()
```

AST с фрагментами · строки 485–508

```
487 Если (this->TutorialWebBrowser.IsValid())
491   Вызывает this->TutorialWebBrowser->ExecuteJavascript(TEXT( // Disable site navigation and TOC "document.querySelectorAll('.site-nav').forEach(function(el) { el.style.display = 'none'; });" // Disable header which also contains search bar "document.querySelectorAll('.site-header').forEach(function(el) { el.style.display = 'none'; });" // Disable breadcrumb menu that appears on each page "document.querySelectorAll('.breadcrumb').forEach(function(el) { el.style.display = 'none'; });" // Disable mobile TOC that only appears when window size is narrow "document.querySelectorAll('.is-table-of-contents').forEach(function(el) { el.style.display = 'none'; });" // Scale down the overall rem size "document.documentElement.style.fontSize = '13px';" // Change page styles for scrollbars and hide link popups "(function() { const styleElement = document.createElement('style');\n\ styleElement.textContent = '::-webkit-scrollbar { width:8px; } ::-webkit-scrollbar-thumb { border-radius:8px;background-color:#575757; } ::-webkit-scrollbar-thumb:hover { background-color:#808080; } .glossary-term-popup-detail-wrapper { display: none; }';\n\ document.head.appendChild(styleElement); })()
505   Фрагмент с неоднозначным синтаксисом — " ))
506   Операция — ;
```

<a id="sym-251524"></a>

## FInEditorDocumentationModule::HandleSearchLoadCompleted

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 510 · function

```
void FInEditorDocumentationModule::HandleSearchLoadCompleted()
```

AST с фрагментами · строки 510–535

```
512 Если (this->SearchWebBrowser.IsValid())
516   Вызывает this->SearchWebBrowser->ExecuteJavascript(TEXT( // Disable site navigation and TOC "document.querySelectorAll('.site-nav').forEach(function(el) { el.style.display = 'none'; });" // Disable header which also contains search bar "document.querySelectorAll('.site-header').forEach(function(el) { el.style.display = 'none'; });" // Disable breadcrumb menu that appears on each page "document.querySelectorAll('.breadcrumb').forEach(function(el) { el.style.display = 'none'; });" // Disable search filtering menu "document.querySelectorAll('.col-filters-wrapper').forEach(function(el) { el.style.display = 'none'; });" // Disable mobile TOC that only appears when window size is narrow "document.querySelectorAll('.is-table-of-contents').forEach(function(el) { el.style.display = 'none'; });" // Scale down the overall rem size "document.documentElement.style.fontSize = '13px';" // Change page styles for scrollbars and hide link popups "(function() { const styleElement = document.createElement('style');\n\ styleElement.textContent = '::-webkit-scrollbar { width:8px; } ::-webkit-scrollbar-thumb { border-radius:8px;background-color:#575757; } ::-webkit-scrollbar-thumb:hover { background-color:#808080; } .glossary-term-popup-detail-wrapper { display: none; }';\n\ document.head.appendChild(styleElement); })()
532   Фрагмент с неоднозначным синтаксисом — " ))
533   Операция — ;
```

<a id="sym-251525"></a>

## FInEditorDocumentationModule::DisplayTutorialToastNotification

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 537 · function

```
void FInEditorDocumentationModule::DisplayTutorialToastNotification()
```

AST · строки 537–561

```
540 Объявляет — FNotificationInfo Notification(FText::FromString(TEXT("Tutorial Closed")));
541 Записывает в Notification.SubText значение FText::FromString(TEXT("To re-open the tutorial, navigate to the Level Editor toolbar and click the Open Tutorial button."))
542 Записывает в Notification.ExpireDuration значение 0.0f
543 Записывает в Notification.bFireAndForget значение false
544 Записывает в Notification.bUseThrobber значение true
545 Записывает в Notification.Image значение FAppStyle::GetBrush("Icons.Warning")
546 Записывает в Notification.CheckBoxText значение FText::FromString(TEXT("Acknowledged"))
547 Вызывает Notification.CheckBoxStateChanged.BindRaw(this, &FInEditorDocumentationModule::HandleTutorialToastCheckboxStateChanged)
550 Записывает в TutorialToast значение FSlateNotificationManager::Get().AddNotification(Notification)
552 Если (TutorialToast.IsValid())
554   Вызывает UE_LOGF(LogDocumentation, Display, "Setting toast completion state to pending")
555   Вызывает TutorialToast.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
557 Иначе
559   Вызывает UE_LOGF(LogDocumentation, Display, "Toast invalid")
```

<a id="sym-251526"></a>

## FInEditorDocumentationModule::HandleTutorialToastCheckboxStateChanged

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 563 · function

```
void FInEditorDocumentationModule::HandleTutorialToastCheckboxStateChanged(ECheckBoxState NewState)
```

AST с фрагментами · строки 563–588

```
565 Если (NewState == ECheckBoxState::Checked)
567   Вызывает UE_LOGF(LogDocumentation, Display, "Checkbox state changed to checked")
570   Записывает в this->bUserDismissedTutorialNotification значение true
573   Если (TutorialToast.IsValid())
575     Вызывает UE_LOGF(LogDocumentation, Display, "Toast valid, attempting to dismiss")
576     Вызывает TutorialToast.Pin()->SetCompletionState(SNotificationItem::CS_Success)
577     Вызывает TutorialToast.Pin()->ExpireAndFadeout()
579   Иначе
581     Вызывает UE_LOGF(LogDocumentation, Display, "Toast invalid")
584 Иначе
586   Вызывает UE_LOGF(LogDocumentation, Display, "Unrecognized checkbox state change")
```

<a id="sym-251527"></a>

## FInEditorDocumentationModule::HandleSettingsModified

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentation.cpp, строка 590 · function

```
bool FInEditorDocumentationModule::HandleSettingsModified()
```

AST с фрагментами · строки 590–635

```
592 Объявляет — const UInEditorDocumentationSettings* Settings = GetDefault<UInEditorDocumentationSettings>();
593 Если (Settings->bEnableEdcSearch)
595   Вызывает UE_LOGF(LogDocumentation, Display, "Edc search enabled")
598   Если (SearchEntry)
600     Записывает в bShowSearch значение true
601     Вызывает UToolMenus::Get()->RefreshMenuWidget(FName(TEXT("SearchEdc")))
604 Иначе
607   Если (SearchEntry)
609     Вызывает UE_LOGF(LogDocumentation, Display, "Found search entry")
610     Записывает в bShowSearch значение false
613     Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
616     Объявляет — const TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
619     Объявляет — TSharedPtr<SDockTab> FindTabResult = LevelEditorTabManager->FindExistingLiveTab(SearchTabName);
622     Если (FindTabResult.IsValid() && FindTabResult->RequestCloseTab())
624       Вызывает UE_LOGF(LogDocumentation, Display, "Closed search tab")
626     Иначе
628       Вызывает UE_LOGF(LogDocumentation, Display, "Could not close search tab")
631     Вызывает UToolMenus::Get()->RefreshMenuWidget(FName(TEXT("SearchEdc")))
634 Возвращает false
```

<a id="sym-251528"></a>

## UInEditorDocumentationSettings::PostEditChangeProperty

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Private/InEditorDocumentationSettings.cpp, строка 7 · function

```
void UInEditorDocumentationSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 7–11

```
9 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
10 Вызывает SaveConfig()
```

<a id="sym-251529"></a>

## FCommandsStyle::Initialize

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/CommandsStyle.h, строка 14 · prototype

```
void FCommandsStyle::Initialize()
```

[Разбор связанной реализации](symbols-0252.md#sym-251496)

<a id="sym-251530"></a>

## FCommandsStyle::Shutdown

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/CommandsStyle.h, строка 16 · prototype

```
void FCommandsStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0252.md#sym-251497)

<a id="sym-251531"></a>

## FCommandsStyle::ReloadTextures

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/CommandsStyle.h, строка 19 · prototype

```
void FCommandsStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0252.md#sym-251498)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-251532"></a>

## FCommandsStyle::Get

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/CommandsStyle.h, строка 22 · prototype

```
const ISlateStyle & FCommandsStyle::Get()
```

[Разбор связанной реализации](symbols-0252.md#sym-251499)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-251533"></a>

## FCommandsStyle::GetStyleSetName

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/CommandsStyle.h, строка 24 · prototype

```
FName FCommandsStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0252.md#sym-251500)

<a id="sym-251534"></a>

## FCommandsStyle::Create

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/CommandsStyle.h, строка 28 · prototype

```
TSharedRef<class FSlateStyleSet> FCommandsStyle::Create()
```

[Разбор связанной реализации](symbols-0252.md#sym-251501)

<a id="sym-251535"></a>

## FDocumentationCommands::FDocumentationCommands

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/DocumentationCommands.h, строка 15 · function

```
FDocumentationCommands::FDocumentationCommands()
```

AST · строки 15–17

```
15 Инициализирует — : TCommands<FDocumentationCommands>(TEXT("InEditorDocumentation"), NSLOCTEXT("Contexts", "InEditorDocumentation", "InEditorDocumentation Plugin"), NAME_None, FCommandsStyle::GetStyleSetName())
16 Пустое тело функции.
```

<a id="sym-251536"></a>

## FDocumentationCommands::RegisterCommands

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/DocumentationCommands.h, строка 20 · prototype

```
void FDocumentationCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0252.md#sym-251502)

Комментарий исходника

```
TCommands<...> implementation
```

<a id="sym-251537"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDocumentation,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-251538"></a>

## FInEditorDocumentationModule::StartupModule

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 29 · prototype

```
void FInEditorDocumentationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251504)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-251539"></a>

## FInEditorDocumentationModule::ShutdownModule

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 30 · prototype

```
void FInEditorDocumentationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251505)

<a id="sym-251540"></a>

## FInEditorDocumentationModule::OnToggleTutorialClicked

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 70 · prototype

```
void FInEditorDocumentationModule::OnToggleTutorialClicked()
```

[Разбор связанной реализации](symbols-0252.md#sym-251506)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to UI_COMMAND(OpenDocumentationWindow,...)
</summary>
```

<a id="sym-251541"></a>

## FInEditorDocumentationModule::OnSearchClicked

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 75 · prototype

```
void FInEditorDocumentationModule::OnSearchClicked()
```

[Разбор связанной реализации](symbols-0252.md#sym-251507)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to UI_COMMAND(SearchEdc,...)
</summary>
```

<a id="sym-251542"></a>

## FInEditorDocumentationModule::GetFirstSelectedActor

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 81 · prototype

```
TObjectPtr<AActor> FInEditorDocumentationModule::GetFirstSelectedActor()
```

[Разбор связанной реализации](symbols-0252.md#sym-251508)

Комментарий исходника

```
<summary>
Get an array of all actors currently selected in the Unreal Editor viewport
</summary>
<returns></returns>
```

<a id="sym-251543"></a>

## FInEditorDocumentationModule::RegisterMenus

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 86 · prototype

```
void FInEditorDocumentationModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0252.md#sym-251509)

Комментарий исходника

```
<summary>
Register UI Menus
</summary>
```

<a id="sym-251544"></a>

## FInEditorDocumentationModule::ExtendLevelEditorLayout

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 91 · prototype

```
void FInEditorDocumentationModule::ExtendLevelEditorLayout()
```

[Разбор связанной реализации](symbols-0252.md#sym-251511)

Комментарий исходника

```
<summary>
Extend the level editor layout
</summary>
```

<a id="sym-251545"></a>

## FInEditorDocumentationModule::GetTutorialUrl

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 97 · prototype

```
FString FInEditorDocumentationModule::GetTutorialUrl()
```

[Разбор связанной реализации](symbols-0252.md#sym-251516)

Комментарий исходника

```
<summary>
Get the url to navigate to
</summary>
<returns></returns>
```

<a id="sym-251546"></a>

## FInEditorDocumentationModule::ConstructSearchUrl

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 103 · prototype

```
FString FInEditorDocumentationModule::ConstructSearchUrl()
```

[Разбор связанной реализации](symbols-0252.md#sym-251518)

Комментарий исходника

```
<summary>
Construct the url for the search edc
</summary>
<returns></returns>
```

<a id="sym-251547"></a>

## FInEditorDocumentationModule::OnSpawnTutorialTab

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 110 · prototype

```
TSharedRef<SDockTab> FInEditorDocumentationModule::OnSpawnTutorialTab(const class FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0252.md#sym-251519)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to TryInvokeTab() for OpenDocumentationWindow
</summary>
<param name="SpawnTabArgs"></param>
<returns></returns>
```

<a id="sym-251548"></a>

## FInEditorDocumentationModule::OnSpawnSearchTab

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 117 · prototype

```
TSharedRef<SDockTab> FInEditorDocumentationModule::OnSpawnSearchTab(const class FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0252.md#sym-251520)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to TryInvokeTab() for SearchEdc
</summary>
<param name="SpawnTabArgs"></param>
<returns></returns>
```

<a id="sym-251549"></a>

## FInEditorDocumentationModule::HandleTutorialTabClosed

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 123 · prototype

```
void FInEditorDocumentationModule::HandleTutorialTabClosed(TSharedRef<SDockTab> ClosedTab)
```

[Разбор связанной реализации](symbols-0252.md#sym-251521)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to RequestCloseTab() for OpenDocumentationWindow
</summary>
<param name="ClosedTab"></param>
```

<a id="sym-251550"></a>

## FInEditorDocumentationModule::HandleLoadErrorContent

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 128 · prototype

```
void FInEditorDocumentationModule::HandleLoadErrorContent()
```

[Разбор связанной реализации](symbols-0252.md#sym-251517)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to SWebBrowser::OnLoadError
</summary>
```

<a id="sym-251551"></a>

## FInEditorDocumentationModule::HandleEdcNavigation

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 136 · prototype

```
bool FInEditorDocumentationModule::HandleEdcNavigation(const FString & NavUrl,const struct FWebNavigationRequest & Nav)
```

[Разбор связанной реализации](symbols-0252.md#sym-251522)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to SWebBrowser::OnBeforeNavigation
</summary>
<param name="NavUrl"></param>
<param name="Nav"></param>
<returns></returns>
```

<a id="sym-251552"></a>

## FInEditorDocumentationModule::HandleTutorialLoadCompleted

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 141 · prototype

```
void FInEditorDocumentationModule::HandleTutorialLoadCompleted()
```

[Разбор связанной реализации](symbols-0252.md#sym-251523)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to SWebBrowser::OnLoadCompleted for the TutorialWebBrowser
</summary>
```

<a id="sym-251553"></a>

## FInEditorDocumentationModule::HandleSearchLoadCompleted

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 146 · prototype

```
void FInEditorDocumentationModule::HandleSearchLoadCompleted()
```

[Разбор связанной реализации](symbols-0252.md#sym-251524)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to SWebBrowser::OnLoadCompleted for the SearchWebBrowser
</summary>
```

<a id="sym-251554"></a>

## FInEditorDocumentationModule::DisplayTutorialToastNotification

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 151 · prototype

```
void FInEditorDocumentationModule::DisplayTutorialToastNotification()
```

[Разбор связанной реализации](symbols-0252.md#sym-251525)

Комментарий исходника

```
<summary>
Show the toast notification
</summary>
```

<a id="sym-251555"></a>

## FInEditorDocumentationModule::HandleTutorialToastCheckboxStateChanged

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 157 · prototype

```
void FInEditorDocumentationModule::HandleTutorialToastCheckboxStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0252.md#sym-251526)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to Taost notification checkbox state changed
</summary>
<param name="NewState"></param>
```

<a id="sym-251556"></a>

## FInEditorDocumentationModule::HandleSettingsModified

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentation.h, строка 163 · prototype

```
bool FInEditorDocumentationModule::HandleSettingsModified()
```

[Разбор связанной реализации](symbols-0252.md#sym-251527)

Комментарий исходника

```
<summary>
Callback - Invoked as a response to module settings modified
</summary>
<returns></returns>
```

<a id="sym-251557"></a>

## UInEditorDocumentationSettings::PostEditChangeProperty

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/Public/InEditorDocumentationSettings.h, строка 37 · prototype

```
void UInEditorDocumentationSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0252.md#sym-251528)

<a id="sym-251558"></a>

## LLM_DEFINE_TAG

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/InlineMaterialInstanceEditorModule.cpp, строка 8 · prototype

```
LLM_DEFINE_TAG(InlineMaterialInstanceEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-251559"></a>

## FInlineMaterialInstanceEditorModule::StartupModule

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/InlineMaterialInstanceEditorModule.cpp, строка 15 · function

```
void FInlineMaterialInstanceEditorModule::StartupModule()
```

AST · строки 15–25

```
17 Вызывает LLM_SCOPE_BYTAG(InlineMaterialInstanceEditor)
20 Вызывает FMaterialList::OnAddMaterialItemViewExtraBottomWidget.AddLambda([](const TSharedRef<FMaterialItemView>& InMaterialItemView, UActorComponent* InCurrentComponent, IDetailLayoutBuilder& InDetailBuilder, TArray<TSharedPtr<SWidget>>& OutExtensions) { LLM_SCOPE_BYTAG(InlineMaterialInstanceEditor); OutExtensions.Add(SNew(SMaterialDynamicView, InMaterialItemView, InCurrentComponent)); })
```

<a id="sym-251560"></a>

## FInlineMaterialInstanceEditorModule::StartupModule::__anon1bdf1b490102

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/InlineMaterialInstanceEditorModule.cpp, строка 21 · function

```
FInlineMaterialInstanceEditorModule::StartupModule::__anon1bdf1b490102(const TSharedRef<FMaterialItemView>& InMaterialItemView, UActorComponent* InCurrentComponent, IDetailLayoutBuilder& InDetailBuilder, TArray<TSharedPtr<SWidget>>& OutExtensions)
```

Лямбда AST · строки 21–24

```
20 Захват лямбды — []
22 Вызывает LLM_SCOPE_BYTAG(InlineMaterialInstanceEditor)
23 Вызывает OutExtensions.Add(SNew(SMaterialDynamicView, InMaterialItemView, InCurrentComponent))
```

<a id="sym-251561"></a>

## FInlineMaterialInstanceEditorModule::ShutdownModule

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/InlineMaterialInstanceEditorModule.cpp, строка 27 · function

```
void FInlineMaterialInstanceEditorModule::ShutdownModule()
```

AST · строки 27–31

```
29 Вызывает LLM_SCOPE_BYTAG(InlineMaterialInstanceEditor)
30 Вызывает FMaterialList::OnAddMaterialItemViewExtraBottomWidget.RemoveAll(this)
```

<a id="sym-251562"></a>

## Utilities::AddParameters

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 66 · function

```
void Utilities::AddParameters(TSharedPtr<IPropertyHandle> InPropertyHandle,const FName InParameterName,TArray<TSharedPtr<IPropertyHandle>> & OutDeferredSearches,TArray<FPropertyUnsortedParamData> & OutUnsortedParameters)
```

AST · строки 66–106

```
68 Если (!InPropertyHandle.IsValid())
70   Завершает вызов без значения
73 Объявляет — TArray<void*> GroupPtrs;
74 Вызывает InPropertyHandle->AccessRawData(GroupPtrs)
75 Объявляет — const auto GroupIt = GroupPtrs.CreateConstIterator();
76 Объявляет — TArray<ParameterValueType>* ParameterGroupArrayPtr = reinterpret_cast<TArray<ParameterValueType>*>(*GroupIt);
77 Если (!ParameterGroupArrayPtr)
79   Завершает вызов без значения
82 Объявляет — const TSharedPtr<IPropertyHandleArray> ParameterValuesArray = InPropertyHandle->AsArray();
84 Объявляет — uint32 NumElements = 0;
85 Вызывает ParameterValuesArray->GetNumElements(NumElements)
86 Цикл — for (uint32 Index = 0; Index < NumElements; ++Index)
88   Объявляет — const ParameterValueType& ParameterValue = (*ParameterGroupArrayPtr)[Index];
89   Если (!ParameterValue.ExpressionGUID.IsValid())
91     Переходит к следующей итерации — continue;
94   Если (const TSharedPtr<IPropertyHandle> ElementPropertyHandle = ParameterValuesArray->GetElement(Index))
96     Объявляет — FPropertyUnsortedParamData NonLayerProperty;
97     Объявляет — TSharedPtr<IPropertyHandle> ParameterValuePropertyHandle = ElementPropertyHandle->GetChildHandle(InParameterName);
99     Записывает в NonLayerProperty.ParameterInfo значение ParameterValue.ParameterInfo
100     Записывает в NonLayerProperty.GroupName значение TEXT("Group")
102     Вызывает OutDeferredSearches.Add(ParameterValuePropertyHandle)
103     Вызывает OutUnsortedParameters.Add(NonLayerProperty)
```

<a id="sym-251563"></a>

## SMaterialDynamicParametersOverviewTree::SLATE_BEGIN_ARGS

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 116 · function

```
SMaterialDynamicParametersOverviewTree::SLATE_BEGIN_ARGS(SMaterialDynamicParametersOverviewTree)
```

AST · строки 116–117

```
117 Пустое тело функции.
```

<a id="sym-251564"></a>

## SMaterialDynamicParametersOverviewTree::SLATE_ARGUMENT

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 119 · prototype

```
SMaterialDynamicParametersOverviewTree::SLATE_ARGUMENT(UMaterialInstance *,InMaterialInstance)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-251565"></a>

## SMaterialDynamicParametersOverviewTree::OnGenerateRowMaterialLayersFunctionsTreeView

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 126 · prototype

```
TSharedRef<ITableRow> SMaterialDynamicParametersOverviewTree::OnGenerateRowMaterialLayersFunctionsTreeView(TSharedPtr<FPropertySortedParamData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0252.md#sym-251589)

<a id="sym-251566"></a>

## SMaterialDynamicParametersOverviewTree::OnGetChildrenMaterialLayersFunctionsTreeView

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 127 · prototype

```
void SMaterialDynamicParametersOverviewTree::OnGetChildrenMaterialLayersFunctionsTreeView(TSharedPtr<FPropertySortedParamData> InParent,TArray<TSharedPtr<FPropertySortedParamData>> & OutChildren)
```

[Разбор связанной реализации](symbols-0252.md#sym-251590)

<a id="sym-251567"></a>

## SMaterialDynamicParametersOverviewTree::OnExpansionChanged

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 128 · prototype

```
void SMaterialDynamicParametersOverviewTree::OnExpansionChanged(TSharedPtr<FPropertySortedParamData> Item,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0252.md#sym-251591)

<a id="sym-251568"></a>

## SMaterialDynamicParametersOverviewTree::SetParentsExpansionState

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 129 · prototype

```
void SMaterialDynamicParametersOverviewTree::SetParentsExpansionState()
```

[Разбор связанной реализации](symbols-0252.md#sym-251592)

<a id="sym-251569"></a>

## SMaterialDynamicParametersOverviewTree::CreateGroupsWidget

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 132 · prototype

```
void SMaterialDynamicParametersOverviewTree::CreateGroupsWidget()
```

[Разбор связанной реализации](symbols-0252.md#sym-251593)

Комментарий исходника

```
Builds the custom parameter groups category
```

<a id="sym-251570"></a>

## SMaterialDynamicParametersOverviewTree::GetOwner

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 134 · function

```
TWeakPtr<SMaterialDynamicParametersPanelWidget> SMaterialDynamicParametersOverviewTree::GetOwner()
```

AST · строки 134–134

```
134 Возвращает Owner
```

<a id="sym-251571"></a>

## SMaterialDynamicParametersOverviewTree::HasAnyParameters

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 135 · function

```
bool SMaterialDynamicParametersOverviewTree::HasAnyParameters() const
```

AST · строки 135–135

```
135 Возвращает bHasAnyParameters
```

<a id="sym-251572"></a>

## SMaterialDynamicParametersOverviewTree::GetColumnSizeData

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 137 · function

```
FDetailColumnSizeData & SMaterialDynamicParametersOverviewTree::GetColumnSizeData()
```

Границы Ctags · строки 137–137

```
137 Возвращает ColumnSizeData
```

<a id="sym-251573"></a>

## SMaterialDynamicParametersOverviewTree::ShowSubParameters

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 141 · prototype

```
void SMaterialDynamicParametersOverviewTree::ShowSubParameters()
```

[Разбор связанной реализации](symbols-0252.md#sym-251594)

<a id="sym-251574"></a>

## SMaterialDynamicParametersOverviewTreeItem::SLATE_BEGIN_ARGS

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 164 · function

```
SMaterialDynamicParametersOverviewTreeItem::SLATE_BEGIN_ARGS(SMaterialDynamicParametersOverviewTreeItem)
```

AST · строки 164–167

```
165 Инициализирует — : _StackParameterData(nullptr), _MaterialInstance(nullptr)
167 Пустое тело функции.
```

<a id="sym-251575"></a>

## SMaterialDynamicParametersOverviewTreeItem::SLATE_ARGUMENT

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 170 · prototype

```
SMaterialDynamicParametersOverviewTreeItem::SLATE_ARGUMENT(TSharedPtr<FPropertySortedParamData>,StackParameterData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item content.
```

<a id="sym-251576"></a>

## SMaterialDynamicParametersOverviewTreeItem::Construct

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 182 · prototype

```
void SMaterialDynamicParametersOverviewTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0252.md#sym-251586)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-251577"></a>

## SMaterialDynamicParametersOverviewTreeItem::GetBorderImage

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 185 · prototype

```
const FSlateBrush * SMaterialDynamicParametersOverviewTreeItem::GetBorderImage() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251580)

<a id="sym-251578"></a>

## SMaterialDynamicParametersOverviewTreeItem::GetOuterBackgroundColor

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 187 · prototype

```
FSlateColor SMaterialDynamicParametersOverviewTreeItem::GetOuterBackgroundColor(TSharedPtr<FPropertySortedParamData> InParamData) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251581)

<a id="sym-251579"></a>

## SMaterialDynamicParametersOverviewTreeItem::GetRowExtensionButtons

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 189 · prototype

```
TSharedRef<SWidget> SMaterialDynamicParametersOverviewTreeItem::GetRowExtensionButtons(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0252.md#sym-251582)

<a id="sym-251580"></a>

## SMaterialDynamicParametersOverviewTreeItem::GetBorderImage

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 210 · function

```
const FSlateBrush * SMaterialDynamicParametersOverviewTreeItem::GetBorderImage() const
```

AST · строки 210–213

```
212 Возвращает FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")
```

<a id="sym-251581"></a>

## SMaterialDynamicParametersOverviewTreeItem::GetOuterBackgroundColor

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 215 · function

```
FSlateColor SMaterialDynamicParametersOverviewTreeItem::GetOuterBackgroundColor(TSharedPtr<FPropertySortedParamData> InParamData) const
```

AST · строки 215–223

```
217 Если (IsHovered() || InParamData->StackDataType == EStackDataType::Group)
219   Возвращает FAppStyle::Get().GetSlateColor("Colors.Header")
222 Возвращает FAppStyle::Get().GetSlateColor("Colors.Panel")
```

<a id="sym-251582"></a>

## SMaterialDynamicParametersOverviewTreeItem::GetRowExtensionButtons

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 225 · function

```
TSharedRef<SWidget> SMaterialDynamicParametersOverviewTreeItem::GetRowExtensionButtons(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 225–296

```
227 Если (!InPropertyHandle.IsValid())
229   Возвращает SNullWidget::NullWidget
232 Объявляет — const auto ResetDelegate = FExecuteAction::CreateLambda([this, InPropertyHandle]() { if (InPropertyHandle.IsValid()) { InPropertyHandle->ResetToDefault(); ResetArrow->SetVisibility(EVisibility::Hidden); } });
242 Объявляет — const auto DiffersFromDefaultDelegate = FIsActionButtonVisible::CreateLambda([this, InPropertyHandle]() { if (!NewDefaultValuePtr) { return true; } FProperty* Property = InPropertyHandle->GetProperty(); void* ValuePtr; InPropertyHandle->GetValueData(ValuePtr); if (Property->Identical(NewDefaultValuePtr.Get(), ValuePtr)) { return false; } return true; });
261 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
263 Объявляет — TArray<FPropertyRowExtensionButton> ExtensionButtons;
264 Объявляет — FPropertyRowExtensionButton& ResetToDefault = ExtensionButtons.AddDefaulted_GetRef();
265 Записывает в ResetToDefault.Label значение NSLOCTEXT("PropertyEditor", "ResetToDefault", "Reset to Default")
266 Записывает в ResetToDefault.UIAction значение FUIAction(ResetDelegate, FCanExecuteAction(), FIsActionChecked(), DiffersFromDefaultDelegate)
268 Записывает в ResetToDefault.Icon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PropertyWindow.DiffersFromDefault")
269 Записывает в ResetToDefault.ToolTip значение NSLOCTEXT("PropertyEditor", "ResetToDefaultToolTip", "Reset this property to its default value.")
272 Объявляет — FOnGenerateGlobalRowExtensionArgs RowExtensionArgs;
273 Записывает в RowExtensionArgs.PropertyHandle значение InPropertyHandle
274 Вызывает PropertyEditorModule.GetGlobalRowExtensionDelegate().Broadcast(RowExtensionArgs, ExtensionButtons)
277 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
278 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
279 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "DetailsView.ExtensionToolBar")
280 Перебор — for (const FPropertyRowExtensionButton& Extension : ExtensionButtons)
282   Вызывает ToolbarBuilder.AddToolBarButton(Extension.UIAction, NAME_None, Extension.Label, Extension.ToolTip, Extension.Icon)
286 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
287 Записывает в NewDefaultValuePtr значение MakeUnique<uint8>(Property->GetSize())
288 Объявляет — void* ValuePtr;
289 Вызывает InPropertyHandle->GetValueData(ValuePtr)
290 Вызывает Property->CopyCompleteValue(NewDefaultValuePtr.Get(), ValuePtr)
291 Вызывает Property->ClearValue(NewDefaultValuePtr.Get())
293 Записывает в ResetArrow значение ToolbarBuilder.MakeWidget()
295 Возвращает ResetArrow.ToSharedRef()
```

<a id="sym-251583"></a>

## SMaterialDynamicParametersOverviewTreeItem::GetRowExtensionButtons::__anonc6bf948e0102

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 233 · function

```
SMaterialDynamicParametersOverviewTreeItem::GetRowExtensionButtons::__anonc6bf948e0102()
```

Лямбда AST · строки 233–239

```
232 Захват лямбды — [this, InPropertyHandle]
234 Если (InPropertyHandle.IsValid())
236   Вызывает InPropertyHandle->ResetToDefault()
237   Вызывает ResetArrow->SetVisibility(EVisibility::Hidden)
```

<a id="sym-251584"></a>

## SMaterialDynamicParametersOverviewTreeItem::GetRowExtensionButtons::__anonc6bf948e0202

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 243 · function

```
SMaterialDynamicParametersOverviewTreeItem::GetRowExtensionButtons::__anonc6bf948e0202()
```

Лямбда AST · строки 243–259

```
242 Захват лямбды — [this, InPropertyHandle]
244 Если (!NewDefaultValuePtr)
246   Возвращает true
249 Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
251 Объявляет — void* ValuePtr;
252 Вызывает InPropertyHandle->GetValueData(ValuePtr)
254 Если (Property->Identical(NewDefaultValuePtr.Get(), ValuePtr))
256   Возвращает false
258 Возвращает true
```

<a id="sym-251585"></a>

## SMaterialDynamicParametersOverviewTreeItem::RefreshOnRowChange

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 298 · function

```
void SMaterialDynamicParametersOverviewTreeItem::RefreshOnRowChange(const FAssetData & AssetData,TSharedPtr<SMaterialDynamicParametersOverviewTree> InTree)
```

AST · строки 298–304

```
300 Если (InTree.IsValid())
302   Вызывает InTree->CreateGroupsWidget()
```

<a id="sym-251586"></a>

## SMaterialDynamicParametersOverviewTreeItem::Construct

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 306 · function

```
void SMaterialDynamicParametersOverviewTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 306–462

```
308 Записывает в StackParameterData значение InArgs._StackParameterData
309 Записывает в MaterialInstance значение InArgs._MaterialInstance
310 Записывает в Tree значение InArgs._InTree
312 Объявляет — TSharedRef<SWidget> LeftSideWidget = SNullWidget::NullWidget;
313 Объявляет — TSharedRef<SWidget> RightSideWidget = SNullWidget::NullWidget;
314 Объявляет — FText NameOverride;
315 Объявляет — TSharedRef<SVerticalBox> WrapperWidget = SNew(SVerticalBox);
317 Объявляет — auto GenerateLeftAndRightWidgets = [&](IDetailTreeNode& InNode) { const FNodeWidgets NodeWidgets = InNode.CreateNodeWidgets(); if (NodeWidgets.NameWidget.IsValid() && NodeWidgets.ValueWidget.IsValid()) { LeftSideWidget = NodeWidgets.NameWidget.ToSharedRef(); RightSideWidget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ NodeWidgets.ValueWidget.ToSharedRef() ]; } };
333 Если (StackParameterData->StackDataType == EStackDataType::Group)
335   Записывает в NameOverride значение FText::FromName(StackParameterData->GroupName)
336   Записывает в LeftSideWidget значение SNew(STextBlock) .TransformPolicy(ETextTransformPolicy::ToUpper) .Text(NameOverride) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.BoldFont")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle")
345 Объявляет — bool bIsPaddedProperty = false;
346 Если (StackParameterData->StackDataType == EStackDataType::Property)
348   Записывает в NameOverride значение FText::FromName(StackParameterData->ParameterInfo.Name)
350   Объявляет — IDetailTreeNode& Node = *StackParameterData->ParameterNode;
351   Объявляет — TSharedPtr<IDetailPropertyRow> GeneratedRow = StaticCastSharedPtr<IDetailPropertyRow>(Node.GetRow());
352   Объявляет — IDetailPropertyRow& Row = *GeneratedRow.Get();
353   Вызывает Row.DisplayName(NameOverride)
356   Если (TSharedPtr<IPropertyHandle> PropertyHandle = StackParameterData->ParameterNode->CreatePropertyHandle())
358     Вызывает PropertyHandle->MarkResetToDefaultCustomized(true)
361   Объявляет — FDetailWidgetDecl* CustomNameWidget = Row.CustomNameWidget();
362   Если (CustomNameWidget)
364     Операция — (*CustomNameWidget) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(NameOverride) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
377   Записывает в bIsPaddedProperty значение true
379   Вызывает GenerateLeftAndRightWidgets(Node)
384 Если (StackParameterData->StackDataType == EStackDataType::PropertyChild)
386   Вызывает GenerateLeftAndRightWidgets(*StackParameterData->ParameterNode)
393 Объявляет — FDetailColumnSizeData& ColumnSizeData = InArgs._InTree->GetColumnSizeData();
395 Объявляет — float ValuePadding = bIsPaddedProperty ? 20.0f : 0.0f;
396 Операция — WrapperWidget->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBorder) .Padding(3.0f) .BorderImage(this, &SMaterialDynamicParametersOverviewTreeItem::GetBorderImage) .BorderBackgroundColor(this, &SMaterialDynamicParametersOverviewTreeItem::GetOuterBackgroundColor, StackParameterData) [ SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) + SSplitter::Slot() .Value(ColumnSizeData.GetNameColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnNameColumnResized()) .Value(0.25f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(3.0f)) [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ LeftSideWidget ] ] + SSplitter::Slot() .Value(ColumnSizeData.GetValueColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnValueColumnResized()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(5.0f, 2.0f, 5.0, 2.0f)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ RightSideWidget ] ] ] ] ]
450 Операция — ChildSlot [ WrapperWidget ]
456 Вызывает STableRow< TSharedPtr<FPropertySortedParamData> >::ConstructInternal( STableRow::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTableView )
```

<a id="sym-251587"></a>

## SMaterialDynamicParametersOverviewTreeItem::Construct::__anonc6bf948e0302

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 318 · function

```
SMaterialDynamicParametersOverviewTreeItem::Construct::__anonc6bf948e0302(IDetailTreeNode& InNode)
```

Лямбда AST · строки 318–330

```
317 Захват лямбды — [&]
319 Объявляет — const FNodeWidgets NodeWidgets = InNode.CreateNodeWidgets();
320 Если (NodeWidgets.NameWidget.IsValid() && NodeWidgets.ValueWidget.IsValid())
322   Записывает в LeftSideWidget значение NodeWidgets.NameWidget.ToSharedRef()
323   Записывает в RightSideWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ NodeWidgets.ValueWidget.ToSharedRef() ]
```

<a id="sym-251588"></a>

## SMaterialDynamicParametersOverviewTree::Construct

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 464 · function

```
void SMaterialDynamicParametersOverviewTree::Construct(const FArguments & InArgs)
```

AST · строки 464–480

```
466 Записывает в bHasAnyParameters значение false
467 Записывает в MaterialInstance значение InArgs._InMaterialInstance
468 Записывает в Owner значение InArgs._InOwner
469 Вызывает CreateGroupsWidget()
471 Вызывает STreeView<TSharedPtr<FPropertySortedParamData>>::Construct( STreeView::FArguments() .TreeItemsSource(&SortedParameters) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SMaterialDynamicParametersOverviewTree::OnGenerateRowMaterialLayersFunctionsTreeView) .OnGetChildren(this, &SMaterialDynamicParametersOverviewTree::OnGetChildrenMaterialLayersFunctionsTreeView) .OnExpansionChanged(this, &SMaterialDynamicParametersOverviewTree::OnExpansionChanged) .ExternalScrollbar(InArgs._InScrollbar) )
```

<a id="sym-251589"></a>

## SMaterialDynamicParametersOverviewTree::OnGenerateRowMaterialLayersFunctionsTreeView

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 482 · function

```
TSharedRef<ITableRow> SMaterialDynamicParametersOverviewTree::OnGenerateRowMaterialLayersFunctionsTreeView(TSharedPtr<FPropertySortedParamData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 482–489

```
484 Объявляет — TSharedRef< SMaterialDynamicParametersOverviewTreeItem > ReturnRow = SNew(SMaterialDynamicParametersOverviewTreeItem, OwnerTable) .StackParameterData(Item) .MaterialInstance(MaterialInstance.Get()) .InTree(SharedThis(this));
488 Возвращает ReturnRow
```

<a id="sym-251590"></a>

## SMaterialDynamicParametersOverviewTree::OnGetChildrenMaterialLayersFunctionsTreeView

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 491 · function

```
void SMaterialDynamicParametersOverviewTree::OnGetChildrenMaterialLayersFunctionsTreeView(TSharedPtr<FPropertySortedParamData> InParent,TArray<TSharedPtr<FPropertySortedParamData>> & OutChildren)
```

Выполняет присваивание OutChildren из InParent->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 491–494

```
493 Записывает в OutChildren значение InParent->Children
```

<a id="sym-251591"></a>

## SMaterialDynamicParametersOverviewTree::OnExpansionChanged

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 496 · function

```
void SMaterialDynamicParametersOverviewTree::OnExpansionChanged(TSharedPtr<FPropertySortedParamData> Item,bool bIsExpanded)
```

AST · строки 496–516

```
498 Объявляет — bool* ExpansionValue = MaterialInstance->ParameterOverviewExpansion.Find(Item->NodeKey);
499 Если (ExpansionValue == nullptr)
501   Вызывает MaterialInstance->ParameterOverviewExpansion.Add(Item->NodeKey, bIsExpanded)
503 Иначе
503   Если (*ExpansionValue != bIsExpanded)
505     Вызывает MaterialInstance->ParameterOverviewExpansion.Emplace(Item->NodeKey, bIsExpanded)
508 Перебор — for (TSharedPtr<FPropertySortedParamData> Child : Item->Children)
510   Объявляет — bool* ChildExpansionValue = MaterialInstance->ParameterOverviewExpansion.Find(Child->NodeKey);
511   Если (ChildExpansionValue != nullptr && *ChildExpansionValue == true)
513     Вызывает SetItemExpansion(Child, true)
```

<a id="sym-251592"></a>

## SMaterialDynamicParametersOverviewTree::SetParentsExpansionState

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 518 · function

```
void SMaterialDynamicParametersOverviewTree::SetParentsExpansionState()
```

AST · строки 518–535

```
520 Перебор — for (const auto& Pair : SortedParameters)
522   Если (Pair->Children.Num())
524     Объявляет — bool* bIsExpanded = MaterialInstance->ParameterOverviewExpansion.Find(Pair->NodeKey);
525     Если (bIsExpanded)
527       Вызывает SetItemExpansion(Pair, *bIsExpanded)
529     Иначе
531       Вызывает SetItemExpansion(Pair, true)
```

<a id="sym-251593"></a>

## SMaterialDynamicParametersOverviewTree::CreateGroupsWidget

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 537 · function

```
void SMaterialDynamicParametersOverviewTree::CreateGroupsWidget()
```

AST · строки 537–612

```
539 Вызывает check(MaterialInstance.IsValid())
540 Вызывает UnsortedParameters.Reset()
541 Вызывает SortedParameters.Reset()
543 Объявляет — const TArray<TSharedRef<IDetailTreeNode>> TestData = GetOwner().Pin()->Generator->GetRootTreeNodes();
544 Если (TestData.Num() == 0)
546   Завершает вызов без значения
548 Объявляет — TSharedPtr<IDetailTreeNode> Category = TestData[0];
549 Объявляет — TSharedPtr<IDetailTreeNode> ParameterGroups;
550 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
551 Вызывает Category->GetChildren(Children)
553 Объявляет — TArray<TSharedPtr<IPropertyHandle>> DeferredSearches;
555 Цикл — for (int32 ChildIdx = 0; ChildIdx < Children.Num(); ChildIdx++)
557   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Children[ChildIdx]->CreatePropertyHandle();
559   Записывает в bHasAnyParameters значение true
561   Если (!PropertyHandle.IsValid() || !PropertyHandle->GetProperty())
563     Переходит к следующей итерации — continue;
566   Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UMaterialInstance, ScalarParameterValues))
568     Вызывает Utilities::AddParameters<FScalarParameterValue>(PropertyHandle, GET_MEMBER_NAME_CHECKED( FScalarParameterValue, ParameterValue), DeferredSearches, UnsortedParameters)
573   Иначе
573     Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UMaterialInstance, VectorParameterValues))
575       Вызывает Utilities::AddParameters<FVectorParameterValue>(PropertyHandle, GET_MEMBER_NAME_CHECKED( FVectorParameterValue, ParameterValue), DeferredSearches, UnsortedParameters)
580     Иначе
580       Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UMaterialInstance, TextureParameterValues))
582         Вызывает Utilities::AddParameters<FTextureParameterValue>(PropertyHandle, GET_MEMBER_NAME_CHECKED( FTextureParameterValue, ParameterValue), DeferredSearches, UnsortedParameters)
587       Иначе
587         Если (PropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UMaterialInstance, FontParameterValues))
589           Вызывает Utilities::AddParameters<FFontParameterValue>(PropertyHandle, GET_MEMBER_NAME_CHECKED( FFontParameterValue, FontValue), DeferredSearches, UnsortedParameters)
596 Вызывает checkf(UnsortedParameters.Num() == DeferredSearches.Num(), TEXT("Internal inconsistency: number of node searches does not match the number of properties"))
597 Объявляет — TArray<TSharedPtr<IDetailTreeNode>> DeferredResults = GetOwner().Pin()->Generator->FindTreeNodes(DeferredSearches);
598 Вызывает checkf(UnsortedParameters.Num() == DeferredResults.Num(), TEXT("Internal inconsistency: number of node search results does not match the number of properties"))
600 Цикл — for (int Idx = 0, NumUnsorted = UnsortedParameters.Num(); Idx < NumUnsorted; ++Idx)
602   Объявляет — FPropertyUnsortedParamData& NonLayerProperty = UnsortedParameters[Idx];
603   Записывает в NonLayerProperty.ParameterNode значение DeferredResults[Idx]
604   Записывает в NonLayerProperty.ParameterHandle значение NonLayerProperty.ParameterNode->CreatePropertyHandle()
607 Вызывает Children.Empty()
609 Вызывает ShowSubParameters()
610 Вызывает RequestTreeRefresh()
611 Вызывает SetParentsExpansionState()
```

<a id="sym-251594"></a>

## SMaterialDynamicParametersOverviewTree::ShowSubParameters

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 614 · function

```
void SMaterialDynamicParametersOverviewTree::ShowSubParameters()
```

AST · строки 614–665

```
616 Перебор — for (FPropertyUnsortedParamData Property : UnsortedParameters)
618   Объявляет — TSharedPtr<FPropertySortedParamData> GroupProperty(new FPropertySortedParamData());
619   Записывает в GroupProperty->ParameterInfo значение Property.ParameterInfo
620   Записывает в GroupProperty->StackDataType значение EStackDataType::Group
621   Записывает в GroupProperty->GroupName значение Property.GroupName
622   Записывает в GroupProperty->NodeKey значение FString::FromInt(GroupProperty->ParameterInfo.Index) + FString::FromInt(GroupProperty->ParameterInfo.Association) + Property.GroupName.ToString()
624   Объявляет — bool bAddNewGroup = true;
625   Перебор — for (TSharedPtr<struct FPropertySortedParamData> GroupChild : SortedParameters)
627     Если (GroupChild->NodeKey == GroupProperty->NodeKey)
629       Записывает в bAddNewGroup значение false
632   Если (bAddNewGroup)
634     Вызывает SortedParameters.Add(GroupProperty)
637   Объявляет — TSharedPtr<FPropertySortedParamData> ChildProperty(new FPropertySortedParamData());
638   Записывает в ChildProperty->ParameterInfo значение Property.ParameterInfo
639   Записывает в ChildProperty->StackDataType значение EStackDataType::Property
640   Записывает в ChildProperty->ParameterNode значение Property.ParameterNode
641   Записывает в ChildProperty->NodeKey значение FString::FromInt(ChildProperty->ParameterInfo.Index) + FString::FromInt(ChildProperty->ParameterInfo.Association) + Property.GroupName.ToString() + Property.ParameterInfo.Name.ToString()
643   Объявляет — TArray<TSharedRef<IDetailTreeNode>> ParamChildren;
644   Вызывает Property.ParameterNode->GetChildren(ParamChildren)
645   Цикл — for (int32 ParamChildIdx = 0; ParamChildIdx < ParamChildren.Num(); ParamChildIdx++)
647     Объявляет — TSharedPtr<FPropertySortedParamData> ParamChildProperty(new FPropertySortedParamData());
648     Записывает в ParamChildProperty->StackDataType значение EStackDataType::PropertyChild
649     Записывает в ParamChildProperty->ParameterNode значение ParamChildren[ParamChildIdx]
650     Записывает в ParamChildProperty->ParameterHandle значение ParamChildProperty->ParameterNode->CreatePropertyHandle()
651     Записывает в ParamChildProperty->ParameterInfo значение Property.ParameterInfo
652     Вызывает ChildProperty->Children.Add(ParamChildProperty)
655   Перебор — for (TSharedPtr<struct FPropertySortedParamData> GroupChild : SortedParameters)
657     Если (GroupChild->GroupName == Property.GroupName && GroupChild->ParameterInfo.Association == ChildProperty->ParameterInfo.Association && GroupChild->ParameterInfo.Index == ChildProperty->ParameterInfo.Index)
661       Вызывает GroupChild->Children.Add(ChildProperty)
```

<a id="sym-251595"></a>

## SMaterialDynamicParametersPanelWidget::Refresh

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 667 · function

```
void SMaterialDynamicParametersPanelWidget::Refresh()
```

AST · строки 667–732

```
669 Объявляет — TSharedPtr<SHorizontalBox> HeaderBox;
670 Вызывает NestedTree->CreateGroupsWidget()
672 Если (NestedTree->HasAnyParameters())
674   Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(HeaderBox, SHorizontalBox) ] + SVerticalBox::Slot() .Padding(0.0f) .MaxHeight(300.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ NestedTree.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SBox) .WidthOverride(16.0f) [ ExternalScrollbar.ToSharedRef() ] ] ] ] ]
713   Операция — HeaderBox->AddSlot() .FillWidth(1.0f) [ SNullWidget::NullWidget ]
719 Иначе
721   Операция — this->ChildSlot [ SNew(SBox) .Padding(10.0f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ConnectMaterialParametersToFillList", "Connect a parameter to see it here.")) ] ]
```

<a id="sym-251596"></a>

## SMaterialDynamicParametersPanelWidget::Construct

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 734 · function

```
void SMaterialDynamicParametersPanelWidget::Construct(const FArguments & InArgs)
```

AST · строки 734–752

```
736 Записывает в MaterialInstance значение InArgs._InMaterialInstance
737 Записывает в ExternalScrollbar значение SNew(SScrollBar)
739 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
740 Объявляет — const FPropertyRowGeneratorArgs PropertyRowGeneratorArgs;
741 Записывает в Generator значение PropertyEditorModule.CreatePropertyRowGenerator(PropertyRowGeneratorArgs)
743 Вызывает Generator->SetObjects({ MaterialInstance.Get() })
745 Записывает в NestedTree значение SNew(SMaterialDynamicParametersOverviewTree) .InMaterialInstance(InArgs._InMaterialInstance) .InOwner(SharedThis(this)) .InScrollbar(ExternalScrollbar)
751 Вызывает Refresh()
```

<a id="sym-251597"></a>

## SMaterialDynamicParametersPanelWidget::UpdateInstance

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.cpp, строка 754 · function

```
void SMaterialDynamicParametersPanelWidget::UpdateInstance(UMaterialInstance * InMaterialInstance)
```

AST · строки 754–759

```
756 Вызывает Generator->SetObjects({ InMaterialInstance })
757 Записывает в NestedTree->MaterialInstance значение InMaterialInstance
758 Вызывает Refresh()
```

<a id="sym-251598"></a>

## SMaterialDynamicParametersPanelWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.h, строка 22 · function

```
SMaterialDynamicParametersPanelWidget::SLATE_BEGIN_ARGS(SMaterialDynamicParametersPanelWidget)
```

AST · строки 22–24

```
23 Инициализирует — : _InMaterialInstance(nullptr)
24 Пустое тело функции.
```

<a id="sym-251599"></a>

## SMaterialDynamicParametersPanelWidget::SLATE_ARGUMENT

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.h, строка 26 · prototype

```
SMaterialDynamicParametersPanelWidget::SLATE_ARGUMENT(UMaterialInstance *,InMaterialInstance)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-251600"></a>

## SMaterialDynamicParametersPanelWidget::UpdateInstance

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.h, строка 32 · prototype

```
void SMaterialDynamicParametersPanelWidget::UpdateInstance(UMaterialInstance * InMaterialInstance)
```

[Разбор связанной реализации](symbols-0252.md#sym-251597)

Комментарий исходника

```
Update material instance for tree generation and refresh
```

<a id="sym-251601"></a>

## SMaterialDynamicParametersPanelWidget::Refresh

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicParametersPanelWidget.h, строка 36 · prototype

```
void SMaterialDynamicParametersPanelWidget::Refresh()
```

[Разбор связанной реализации](symbols-0252.md#sym-251595)

Комментарий исходника

```
Refresh MaterialParameters tree
```

<a id="sym-251602"></a>

## SMaterialDynamicView::Construct

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.cpp, строка 19 · function

```
void SMaterialDynamicView::Construct(const FArguments & InArgs,const TSharedRef<FMaterialItemView> & InMaterialItemView,UActorComponent * InCurrentComponent)
```

AST · строки 19–108

```
21 Записывает в MaterialItemViewWeakPtr значение InMaterialItemView
22 Записывает в CurrentComponent значение InCurrentComponent
24 Объявляет — TSharedRef<SVerticalBox> ResultWidget = SNew(SVerticalBox);
25 Если (InCurrentComponent != nullptr)
27   Объявляет — UMaterialInterface* MaterialInterface = InMaterialItemView->GetMaterialListItem().Material.Get();
28   Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(MaterialInterface);
29   Объявляет — UMaterialInstanceDynamic* MaterialInstanceDynamic = Cast<UMaterialInstanceDynamic>(MaterialInterface);
31   Если (MaterialInstance)
33     Объявляет — const bool bIsInvertedVisibility = !!MaterialInstanceDynamic;
34     Объявляет — const TAttribute<EVisibility> CreateDynamicMaterialButtonVisibility = GetButtonVisibilityAttribute<UMaterialInstance>(bIsInvertedVisibility);
36     Операция — ResultWidget->AddSlot() .AutoHeight() [ SNew(SBox) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Visibility(GetButtonVisibilityAttribute<UMaterialInstanceDynamic>()) .ToolTipText(LOCTEXT("Revert_Button_Tooltip", "Revert the Dynamic Material Instance back to the original Material Instance")) .OnClicked(this, &SMaterialDynamicView::OnRevertButtonClicked) [ SNew(STextBlock).Text(LOCTEXT("Revert_Button", "Revert")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Visibility(GetButtonVisibilityAttribute<UMaterialInstanceDynamic>()) .ToolTipText(LOCTEXT("Reset_Button_Tooltip", "Reset the properties to the Material Instance default")) .OnClicked(this, &SMaterialDynamicView::OnResetButtonClicked) [ SNew(STextBlock).Text(LOCTEXT("Reset_Button", "Reset")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Visibility(GetButtonVisibilityAttribute<UMaterialInstanceDynamic>()) .ToolTipText(LOCTEXT("CopyToOriginal_Button_Tooltip", "Copy and overwrite the parameters onto the original Material Instance")) .OnClicked(this, &SMaterialDynamicView::OnCopyToOriginalButtonClicked) [ SNew(STextBlock).Text(LOCTEXT("CopyToOriginal_Button", "Copy to Original")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Visibility(CreateDynamicMaterialButtonVisibility) .ToolTipText(LOCTEXT("CreateDynamicMaterial_Button_Tooltip", "Create a Dynamic Material Instance for this Material Instance and automatically sets it")) .OnClicked(this, &SMaterialDynamicView::OnCreateDynamicMaterialButtonClicked) [ SNew(STextBlock).Text(LOCTEXT("CreateDynamicMaterial_Button", "Create Dynamic Material")) ] ] ] ]
93   Если (MaterialInstanceDynamic)
95     Операция — ResultWidget->AddSlot() .AutoHeight() [ SNew(SMaterialDynamicParametersPanelWidget) .InMaterialInstance(MaterialInstanceDynamic) ]
104 Операция — ChildSlot [ ResultWidget ]
```

<a id="sym-251603"></a>

## SMaterialDynamicView::OnResetButtonClicked

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.cpp, строка 110 · function

```
FReply SMaterialDynamicView::OnResetButtonClicked() const
```

AST · строки 110–143

```
112 Объявляет — UActorComponent* OwnerActorComponent = CurrentComponent.Get();
113 Если (!ensure(OwnerActorComponent))
115   Возвращает FReply::Handled()
118 Объявляет — const TSharedPtr<FMaterialItemView> MaterialItemView = MaterialItemViewWeakPtr.Pin();
119 Если (!ensure(MaterialItemView.IsValid()))
121   Возвращает FReply::Handled()
124 Объявляет — UMaterialInstanceDynamic* MaterialInstanceDynamic = Cast<UMaterialInstanceDynamic>(MaterialItemView->GetMaterialListItem().Material.Get());
125 Если (!MaterialInstanceDynamic)
127   Возвращает FReply::Handled()
130 Объявляет — UMaterialInstance* ParentMaterialInstance = Cast<UMaterialInstance>(MaterialInstanceDynamic->Parent);
131 Если (!ParentMaterialInstance)
133   Возвращает FReply::Handled()
137 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetDynamicMaterial", "Reset Dynamic Material"));
138 Вызывает MaterialInstanceDynamic->Modify()
139 Вызывает OwnerActorComponent->Modify()
140 Вызывает MaterialInstanceDynamic->CopyParameterOverrides(ParentMaterialInstance)
142 Возвращает FReply::Handled()
```

<a id="sym-251604"></a>

## SMaterialDynamicView::OnRevertButtonClicked

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.cpp, строка 145 · function

```
FReply SMaterialDynamicView::OnRevertButtonClicked() const
```

AST · строки 145–169

```
147 Объявляет — UActorComponent* OwnerActorComponent = CurrentComponent.Get();
148 Если (!ensure(OwnerActorComponent))
150   Возвращает FReply::Handled()
153 Объявляет — const TSharedPtr<FMaterialItemView> MaterialItemView = MaterialItemViewWeakPtr.Pin();
154 Если (!ensure(MaterialItemView.IsValid()))
156   Возвращает FReply::Handled()
159 Объявляет — UMaterialInstance* ParentMaterialInstance = GetMaterialParent<UMaterialInstance, UMaterialInstanceDynamic>(MaterialItemView->GetMaterialListItem().Material.Get());
160 Если (!ParentMaterialInstance)
162   Возвращает FReply::Handled()
165 Объявляет — FScopedTransaction Transaction(LOCTEXT("RevertDynamicMaterial", "Revert Dynamic Material"));
166 Вызывает MaterialItemView->ReplaceMaterial(ParentMaterialInstance)
168 Возвращает FReply::Handled()
```

<a id="sym-251605"></a>

## SMaterialDynamicView::OnCopyToOriginalButtonClicked

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.cpp, строка 171 · function

```
FReply SMaterialDynamicView::OnCopyToOriginalButtonClicked() const
```

AST · строки 171–215

```
173 Объявляет — UActorComponent* OwnerActorComponent = CurrentComponent.Get();
174 Если (!ensure(OwnerActorComponent))
176   Возвращает FReply::Handled()
179 Объявляет — const TSharedPtr<FMaterialItemView> MaterialItemView = MaterialItemViewWeakPtr.Pin();
180 Если (!ensure(MaterialItemView.IsValid()))
182   Возвращает FReply::Handled()
185 Объявляет — UMaterialInstanceDynamic* MaterialInstanceDynamic = Cast<UMaterialInstanceDynamic>(MaterialItemView->GetMaterialListItem().Material.Get());
186 Если (!MaterialInstanceDynamic)
188   Возвращает FReply::Handled()
191 Объявляет — UMaterialInstance* ParentMaterialInstance = Cast<UMaterialInstance>(MaterialInstanceDynamic->Parent);
192 Если (!ParentMaterialInstance)
194   Возвращает FReply::Handled()
197 Объявляет — FScopedTransaction Transaction(LOCTEXT("CopyToOriginalMaterial", "Copy To Original Material"));
198 Записывает в ParentMaterialInstance->ScalarParameterValues значение MaterialInstanceDynamic->ScalarParameterValues
199 Записывает в ParentMaterialInstance->VectorParameterValues значение MaterialInstanceDynamic->VectorParameterValues
200 Записывает в ParentMaterialInstance->TextureParameterValues значение MaterialInstanceDynamic->TextureParameterValues
201 Записывает в ParentMaterialInstance->RuntimeVirtualTextureParameterValues значение MaterialInstanceDynamic->RuntimeVirtualTextureParameterValues
202 Записывает в ParentMaterialInstance->FontParameterValues значение MaterialInstanceDynamic->FontParameterValues
203 Вызывает ParentMaterialInstance->UpdateStaticPermutation()
204 Вызывает ParentMaterialInstance->Modify()
206 Ветка препроцессора — #if WITH_EDITOR
208   Если (GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(ParentMaterialInstance, false))
210     Вызывает UMaterialEditingLibrary::RecompileMaterial(ParentMaterialInstance->GetMaterial())
214 Возвращает FReply::Handled()
```

<a id="sym-251606"></a>

## SMaterialDynamicView::OnCreateDynamicMaterialButtonClicked

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.cpp, строка 217 · function

```
FReply SMaterialDynamicView::OnCreateDynamicMaterialButtonClicked() const
```

AST · строки 217–251

```
219 Объявляет — const TSharedPtr<FMaterialItemView> MaterialItemView = MaterialItemViewWeakPtr.Pin();
220 Если (!ensure(MaterialItemView.IsValid()))
222   Возвращает FReply::Handled()
225 Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(MaterialItemView->GetMaterialListItem().Material.Get());
226 Объявляет — UActorComponent* OwnerActorComponent = CurrentComponent.Get();
228 Если (!OwnerActorComponent)
230   Возвращает FReply::Handled()
233 Если (MaterialInstance)
235   Вызывает OwnerActorComponent->Modify()
237   Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateDynamicMaterial", "Create Dynamic Material"));
240   Объявляет — UMaterialInstanceDynamic* NewMaterialInstanceDynamic = NewObject<UMaterialInstanceDynamic>(OwnerActorComponent, NAME_None, RF_Public | RF_Transactional);
241   Записывает в NewMaterialInstanceDynamic->Parent значение MaterialInstance
242   Вызывает NewMaterialInstanceDynamic->UpdateCachedData()
246   Вызывает NewMaterialInstanceDynamic->CopyParameterOverrides(MaterialInstance)
247   Вызывает MaterialItemView->ReplaceMaterial(NewMaterialInstanceDynamic)
250 Возвращает FReply::Handled()
```

<a id="sym-251607"></a>

## SMaterialDynamicView::SLATE_BEGIN_ARGS

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.h, строка 21 · function

```
SMaterialDynamicView::SLATE_BEGIN_ARGS(SMaterialDynamicView)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-251608"></a>

## SMaterialDynamicView::SLATE_END_ARGS

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.h, строка 23 · prototype

```
SMaterialDynamicView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-251609"></a>

## SMaterialDynamicView::GetButtonVisibilityAttribute

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.h, строка 30 · function

```
TAttribute<EVisibility> SMaterialDynamicView::GetButtonVisibilityAttribute(const bool bIsInvertedResult=false) const
```

AST · строки 30–45

```
32 Возвращает MakeAttributeLambda([this, bIsInvertedResult]() { const TSharedPtr<FMaterialItemView> MaterialItemView = MaterialItemViewWeakPtr.Pin(); if(!ensure(MaterialItemView.IsValid())) { return EVisibility::Collapsed; } bool IsVisible = Cast<TMaterialClass>(MaterialItemView->GetMaterialListItem().Material.Get()) ? true : false; IsVisible ^= bIsInvertedResult; return IsVisible ? EVisibility::Visible : EVisibility::Collapsed; })
```

<a id="sym-251610"></a>

## SMaterialDynamicView::GetButtonVisibilityAttribute::__anon412f53020102

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.h, строка 33 · function

```
SMaterialDynamicView::GetButtonVisibilityAttribute::__anon412f53020102()
```

Лямбда AST · строки 33–44

```
32 Захват лямбды — [this, bIsInvertedResult]
34 Объявляет — const TSharedPtr<FMaterialItemView> MaterialItemView = MaterialItemViewWeakPtr.Pin();
35 Если (!ensure(MaterialItemView.IsValid()))
37   Возвращает EVisibility::Collapsed
40 Объявляет — bool IsVisible = Cast<TMaterialClass>(MaterialItemView->GetMaterialListItem().Material.Get()) ? true : false;
41 Обновляет IsVisible операцией ^= с bIsInvertedResult
43 Возвращает IsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-251611"></a>

## SMaterialDynamicView::OnRevertButtonClicked

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.h, строка 48 · prototype

```
FReply SMaterialDynamicView::OnRevertButtonClicked() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251604)

Комментарий исходника

```
Button handler for revert to original material for the slot
```

<a id="sym-251612"></a>

## SMaterialDynamicView::OnResetButtonClicked

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.h, строка 51 · prototype

```
FReply SMaterialDynamicView::OnResetButtonClicked() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251603)

Комментарий исходника

```
Button handler for reset parameters to default instance material parameter
```

<a id="sym-251613"></a>

## SMaterialDynamicView::OnCopyToOriginalButtonClicked

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.h, строка 54 · prototype

```
FReply SMaterialDynamicView::OnCopyToOriginalButtonClicked() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251605)

Комментарий исходника

```
Button handler for copy material parameters to original instance material
```

<a id="sym-251614"></a>

## SMaterialDynamicView::OnCreateDynamicMaterialButtonClicked

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.h, строка 57 · prototype

```
FReply SMaterialDynamicView::OnCreateDynamicMaterialButtonClicked() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251606)

Комментарий исходника

```
Button handler for create dynamic material
```

<a id="sym-251615"></a>

## SMaterialDynamicView::GetMaterialParent

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/Private/Widgets/SMaterialDynamicWidgets.h, строка 61 · function

```
TReturnType * SMaterialDynamicView::GetMaterialParent(UMaterialInterface * InMaterialInterface) const
```

AST · строки 61–69

```
63 Если (TInputType* Material = Cast<TInputType>(InMaterialInterface))
65   Возвращает Cast<TReturnType>(Material->Parent)
68 Возвращает nullptr
```

<a id="sym-251616"></a>

## SDataRecoveryTool::Construct

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 43 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDataRecoveryTool::Construct(const FArguments & InArgs)
```

AST · строки 43–76

```
45 Объявляет — const float NoPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.None");
46 Объявляет — const float SmallPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.Small");
48 Записывает в SelectedClassPath значение MakeShared<FTopLevelAssetPath>(InArgs._SelectedClassPath.IsSet() ? *InArgs._SelectedClassPath : nullptr)
49 Записывает в StagedTransforms значение MakeShared<TMap<FTopLevelAssetPath, UE::FInstanceDataTransformSet>>()
50 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ MakeTopBar() ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(NoPadding, SmallPadding, NoPadding, NoPadding) [ SNew(SSplitter) +SSplitter::Slot() .MinSize(290.f) .Value(.3f) [ MakeClassesPanel() ] + SSplitter::Slot() .MinSize(290.f) [ MakeRightPanel() ] ] ]
```

<a id="sym-251617"></a>

## SDataRecoveryTool::MakeTopBar

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 78 · function

```
TSharedRef<SWidget> SDataRecoveryTool::MakeTopBar()
```

AST с фрагментами · строки 78–187

```
80 Объявляет — const float NoPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.None");
81 Объявляет — const float SmallPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.Small");
82 Объявляет — const float NormalPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.Normal");
83 Объявляет — TSharedRef<SHorizontalBox> TopBarContent = SNew(SHorizontalBox);
85 Если (UE::FInstanceDataTransforms::Get().IsSerializationEnabled())
87   Операция — TopBarContent->AddSlot() .AutoWidth() .Padding(0) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(NormalPadding) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SDataRecoveryTool::OnSaveAndApplyClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Save")) .ToolTipText(INVTEXT("Save")) ] ]
104   Операция — TopBarContent->AddSlot() .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SSeparator) .Thickness(SmallPadding * .5f) .Orientation(Orient_Vertical) .SeparatorImage(FAppStyle::Get().GetBrush("Brushes.Background")) ]
115 Операция — TopBarContent->AddSlot() .FillWidth(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(NormalPadding) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SDataRecoveryTool::OnApplyClicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("LevelEditor.Recompile.Small")) ] + SHorizontalBox::Slot() .Padding(SmallPadding, NoPadding, NoPadding, NoPadding) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ApplyButtonText", "Apply")) ] ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNullWidget::NullWidget ] #if USE_OPEN_EXTERNAL_BUTTON + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(NormalPadding) .ButtonStyle(FAppStyle::Get(), "SimpleButton") [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.OpenInExternalEditor")) ] + SHorizontalBox::Slot() .Padding(SmallPadding, NoPadding, NoPadding, NoPadding) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("EditInVSCodeButton", "Edit in VS Code")) ] ] ] #endif // USE_OPEN_EXTERNAL_BUTTON ]
180 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(NoPadding) [ TopBarContent ]
```

<a id="sym-251618"></a>

## SDataRecoveryTool::MakeClassesPanel

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 191 · function

```
TSharedRef<SWidget> SDataRecoveryTool::MakeClassesPanel()
```

AST · строки 191–194

```
193 Возвращает MakePanel(LOCTEXT("ClassesTitle", "CLASSES"), MakeTEDSTableViewer())
```

<a id="sym-251619"></a>

## SDataRecoveryTool::MakeRightPanel

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 196 · function

```
TSharedRef<SWidget> SDataRecoveryTool::MakeRightPanel()
```

AST · строки 196–199

```
198 Возвращает MakePanel(LOCTEXT("MappingsTitle", "MAPPINGS"), MakeDiffSection())
```

<a id="sym-251620"></a>

## SDataRecoveryTool::MakeDiffSection

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 201 · function

```
TSharedRef<SWidget> SDataRecoveryTool::MakeDiffSection()
```

AST · строки 201–214

```
203 Объявляет — const float NoPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.None");
205 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(NoPadding) [ SAssignNew(DiffView, SInstanceDataObjectFixupTool) .SelectedClassPath(SelectedClassPath) .StagedTransforms(StagedTransforms) ]
```

<a id="sym-251621"></a>

## SDataRecoveryTool::OnApplyClicked

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 217 · function

```
FReply SDataRecoveryTool::OnApplyClicked() const
```

AST · строки 217–280

```
219 Объявляет — using namespace UE::Editor::DataStorage;
220 Объявляет — using namespace UE::Editor::DataStorage::Queries;
221 Объявляет — using namespace UE::DataRecoveryTool::Utils;
224 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
226 Объявляет — FScopedSlowTask ApplyAllTask{ static_cast<float>(ReferenceQueryResultsNode->GetRows().Num()), LOCTEXT("ApplyAllSlow","Applying transforms") };
227 Вызывает ApplyAllTask.MakeDialog()
229 Перебор — for (const RowHandle Row : ReferenceQueryResultsNode->GetRows())
231   Объявляет — const FTypedElementClassTypeInfoColumn* TypeInfo = Storage->GetColumn<FTypedElementClassTypeInfoColumn>(Row);
232   Если (!TypeInfo)
234     Переходит к следующей итерации — continue;
237   Если (const UClass* Class = TypeInfo->TypeInfo.Get())
239     Объявляет — const FTopLevelAssetPath ClassPath = Class->GetClassPathName();
241     Вызывает ApplyAllTask.EnterProgressFrame(1.f, FText::Format(LOCTEXT("ApplyToSlow", "Applying transforms to {0}"), FText::FromString(ClassPath.ToString())))
243     Объявляет — TArray<UObject*> AllInstancesOfClasses;
245     Объявляет — uint32 InstanceWithUnknownPropertiesCount = 0;
247     Вызывает GetObjectsOfClass(Class, AllInstancesOfClasses)
249     Перебор — for (UObject* Instance : AllInstancesOfClasses)
251       Если (UObject* Ido = UE::FPropertyBagRepository::Get().FindInstanceDataObject(Instance))
253         Если (!Snapshot::IsASnapshot(Instance) && UE::FPropertyBagRepository::Get().RequiresFixup(Instance))
255           Вызывает ApplyTransforms(StagedTransforms, Ido, Instance)
257           Если (UE::FPropertyBagRepository::Get().RequiresFixup(Instance))
259             Операция — ++InstanceWithUnknownPropertiesCount
265     Если (InstanceWithUnknownPropertiesCount == 0)
267       Вызывает Storage->RemoveColumn<FHasUnknownPropertiesTag>(Row)
268       Вызывает Storage->AddColumn<FTypedElementSyncBackToWorldTag>(Row)
270     Иначе
272       Вызывает UpdateTedsIdoAlertColumn(Storage, Row, InstanceWithUnknownPropertiesCount)
275     Вызывает DiffView->GenerateDetailsViews()
279 Возвращает FReply::Handled()
```

<a id="sym-251622"></a>

## SDataRecoveryTool::OnSaveAndApplyClicked

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 282 · function

```
FReply SDataRecoveryTool::OnSaveAndApplyClicked() const
```

AST · строки 282–360

```
286 Перебор — for (const TPair<FTopLevelAssetPath, UE::FInstanceDataTransformSet>& TransformSet : *StagedTransforms)
288   Вызывает UE::FInstanceDataTransforms::Get().SaveTransformSet(TransformSet.Value)
291 Объявляет — using namespace UE::Editor::DataStorage;
292 Объявляет — using namespace UE::Editor::DataStorage::Queries;
296 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
298 Объявляет — FScopedSlowTask PatchAllTask{ static_cast<float>(ReferenceQueryResultsNode->GetRows().Num()), LOCTEXT("PatchAllSlow","Patching transforms") };
299 Вызывает PatchAllTask.MakeDialog()
301 Перебор — for (const RowHandle Row : ReferenceQueryResultsNode->GetRows())
303   Объявляет — const FTypedElementClassTypeInfoColumn* TypeInfo = Storage->GetColumn<FTypedElementClassTypeInfoColumn>(Row);
304   Если (!TypeInfo)
306     Переходит к следующей итерации — continue;
309   Если (const UClass* Class = TypeInfo->TypeInfo.Get())
311     Объявляет — const FTopLevelAssetPath ClassPath = Class->GetClassPathName();
313     Вызывает PatchAllTask.EnterProgressFrame(1.f, FText::Format(LOCTEXT("PatchToSlow", "Patching transforms to {0}"), FText::FromString(ClassPath.ToString())))
315     Объявляет — const UE::FInstanceDataTransformSet* TransformSet = StagedTransforms->Find(ClassPath);
317     Если (TransformSet == nullptr)
319       Переходит к следующей итерации — continue;
322     Объявляет — TArray<UObject*> AllInstancesOfClasses;
324     Объявляет — uint32 InstanceWithUnknownPropertiesCount = 0;
327     Вызывает GetObjectsOfClass(Class, AllInstancesOfClasses)
329     Перебор — for (UObject* Instance : AllInstancesOfClasses)
331       Если (UObject* Ido = UE::FPropertyBagRepository::Get().FindInstanceDataObject(Instance))
333         Если (!UE::DataRecoveryTool::Utils::Snapshot::IsASnapshot(Instance) && UE::FPropertyBagRepository::Get().RequiresFixup(Instance))
335           Вызывает UE::FInstanceDataTransforms::Get().PatchInstanceDataObject(Ido, Instance)
337           Если (UE::FPropertyBagRepository::Get().RequiresFixup(Instance))
339             Операция — ++InstanceWithUnknownPropertiesCount
345     Если (InstanceWithUnknownPropertiesCount == 0)
347       Вызывает Storage->RemoveColumn<FHasUnknownPropertiesTag>(Row)
348       Вызывает Storage->AddColumn<FTypedElementSyncBackToWorldTag>(Row)
350     Иначе
352       Вызывает UE::DataRecoveryTool::Utils::UpdateTedsIdoAlertColumn(Storage, Row, InstanceWithUnknownPropertiesCount)
355     Вызывает DiffView->GenerateDetailsViews()
359 Возвращает OnApplyClicked()
```

<a id="sym-251623"></a>

## SDataRecoveryTool::MakePanel

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 362 · function

```
TSharedRef<SWidget> SDataRecoveryTool::MakePanel(const FText & InTitle,const TSharedRef<SWidget> & InContent,const TOptional<FOnGetContent> & InMenuContent)
```

AST · строки 362–425

```
364 Объявляет — const float NoPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.None");
365 Объявляет — const float BigPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.Big");
367 Объявляет — TSharedRef<SHorizontalBox> Header = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InTitle) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ];
378 Если (InMenuContent.IsSet())
380   Операция — Header ->AddSlot() .FillWidth(1.f) [ SNullWidget::NullWidget ]
387   Операция — Header ->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddMappingButton", "Add")) .OnGetMenuContent(InMenuContent.GetValue()) ]
399 Объявляет — TSharedRef<SWidget> HeaderTitle = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(BigPadding) [ Header ];
407 Возвращает SNew(SBorder) .Padding(NoPadding) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ HeaderTitle ] + SVerticalBox::Slot() .FillHeight(1.f) .FillContentHeight(1.f) [ InContent ] ]
```

<a id="sym-251624"></a>

## SDataRecoveryTool::OnListSelectionChanged

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 427 · function

```
void SDataRecoveryTool::OnListSelectionChanged(UE::Editor::DataStorage::RowHandle RowHandle,ESelectInfo::Type Info)
```

AST · строки 427–466

```
429 Объявляет — using namespace UE::Editor::DataStorage;
431 Если (RowHandle == 0)
433   Записывает в *SelectedClassPath значение nullptr
435   Если (DiffView != nullptr)
437     Вызывает DiffView->GenerateDetailsViews()
440   Завершает вызов без значения
443 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
445 Объявляет — FTypedElementClassTypeInfoColumn* TypeColumn = Storage->GetColumn<FTypedElementClassTypeInfoColumn>(RowHandle);
447 Если (!ensureMsgf(TypeColumn, TEXT("Should have been able to find a row")))
449   Завершает вызов без значения
452 Объявляет — const UClass* Type = TypeColumn->TypeInfo.Get();
453 Если (!ensureMsgf(Type, TEXT("Should have been able to find the Type UClass")))
455   Завершает вызов без значения
458 Записывает в *SelectedClassPath значение Type->GetClassPathName()
460 Если (DiffView == nullptr)
462   Завершает вызов без значения
465 Вызывает DiffView->GenerateDetailsViews()
```

<a id="sym-251625"></a>

## SDataRecoveryTool::SetSelectedClass

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 468 · function

```
void SDataRecoveryTool::SetSelectedClass()
```

AST · строки 468–493

```
470 Если (!ClassesTableViewer)
472   Завершает вызов без значения
474 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([this](float DeltaTime) { using namespace UE::Editor::DataStorage; ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); const UClass* LoadedClass = Cast<UClass>(StaticLoadObject(UClass::StaticClass(), nullptr, SelectedClassPath->ToString())); for (RowHandle RowHandle : ReferenceQueryResultsNode->GetRows()) { FTypedElementClassTypeInfoColumn* TypeInfo = Storage->GetColumn<FTypedElementClassTypeInfoColumn>(RowHandle); if (TypeInfo && TypeInfo->TypeInfo == LoadedClass) { ClassesTableViewer->SetSelection(RowHandle, true, ESelectInfo::Direct); break; } } return false; }), 0.0f )
```

<a id="sym-251626"></a>

## SDataRecoveryTool::SetSelectedClass::__anonc125a4140102

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 475 · function

```
SDataRecoveryTool::SetSelectedClass::__anonc125a4140102(float DeltaTime)
```

Лямбда AST · строки 475–490

```
475 Захват лямбды — [this]
476 Объявляет — using namespace UE::Editor::DataStorage;
477 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
479 Объявляет — const UClass* LoadedClass = Cast<UClass>(StaticLoadObject(UClass::StaticClass(), nullptr, SelectedClassPath->ToString()));
480 Перебор — for (RowHandle RowHandle : ReferenceQueryResultsNode->GetRows())
482   Объявляет — FTypedElementClassTypeInfoColumn* TypeInfo = Storage->GetColumn<FTypedElementClassTypeInfoColumn>(RowHandle);
483   Если (TypeInfo && TypeInfo->TypeInfo == LoadedClass)
485     Вызывает ClassesTableViewer->SetSelection(RowHandle, true, ESelectInfo::Direct)
486     Выходит из ближайшего цикла или switch — break;
489 Возвращает false
```

<a id="sym-251627"></a>

## SDataRecoveryTool::MakeTEDSTableViewer

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 495 · function

```
TSharedRef<SWidget> SDataRecoveryTool::MakeTEDSTableViewer()
```

AST · строки 495–567

```
497 Объявляет — const float SmallPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.Small");
499 Объявляет — using namespace UE::Editor::DataStorage;
501 Объявляет — ICoreProvider* Storage = UE::Editor::DataStorage::GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
503 Если (!ensureMsgf(Storage, TEXT("Cannot create a TEDS ObjectReferenceContext widget before TEDS is initialized")))
505   Возвращает SNew(STextBlock) .Text(LOCTEXT("ObjectReferenceErrorCheck", "No valid editor data storage available."))
510 Объявляет — using namespace UE::Editor::DataStorage::Queries;
512 Объявляет — TSharedRef<QueryStack::FQueryNode> ReferenceQueryNode = MakeShared<QueryStack::FQueryNode>(*Storage, Select() .ReadOnly<FTypedElementLabelColumn>() .Where() .All<FHasUnknownPropertiesTag, FTypedElementClassTypeInfoColumn>().Compile());
519 Объявляет — TSharedPtr<QueryStack::IRowNode> SearchNode;
520 Объявляет — TSharedPtr<SBox> SearchBoxContainer = SNew(SBox);
522 Вызывает SearchBoxContainer->SetContent(SNew(UE::Editor::DataStorage::STedsSearchBox) .InSearchableQueryNode(ReferenceQueryNode) .InSearchableQueryFlags(QueryStack::FRowQueryResultsNode::ESyncActions::ForceRefreshOnUpdate) .OutSearchNode(&SearchNode))
529 Если (!SearchNode)
531   Записывает в ReferenceQueryResultsNode значение MakeShared<QueryStack::FRowQueryResultsNode>( *Storage, ReferenceQueryNode, QueryStack::FRowQueryResultsNode::ESyncActions::ForceRefreshOnUpdate)
536 Иначе
538   Записывает в ReferenceQueryResultsNode значение SearchNode
542 Объявляет — IUiProvider::FPurposeID PurposeId = IUiProvider::FPurposeInfo("SceneOutliner", "RowLabel", NAME_None).GeneratePurposeID();
544 Записывает в ClassesTableViewer значение SNew(STedsTableViewer) .QueryStack(ReferenceQueryResultsNode) .Columns({ FTypedElementClassTypeInfoColumn::StaticStruct(), FTedsAlertColumn::StaticStruct() }) .ListSelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SDataRecoveryTool::OnListSelectionChanged)
550 Если (SelectedClassPath.IsValid())
552   Вызывает SetSelectedClass()
555 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(SmallPadding) [ SearchBoxContainer.ToSharedRef() ] + SVerticalBox::Slot() [ ClassesTableViewer.ToSharedRef() ]
```

<a id="sym-251628"></a>

## SDataRecoveryTool::Tick

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 569 · function

```
void SDataRecoveryTool::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 569–571

```
570 Пустое тело функции.
```

<a id="sym-251629"></a>

## SDataRecoveryTool::SetDockTab

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryTool.cpp, строка 573 · function

```
void SDataRecoveryTool::SetDockTab(const TSharedRef<SDockTab> & DockTab)
```

Выполняет присваивание OwningDockTab из DockTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 573–576

```
575 Записывает в OwningDockTab значение DockTab
```

<a id="sym-251630"></a>

## FDataRecoveryToolStyle::Register

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.cpp, строка 10 · function

```
void FDataRecoveryToolStyle::Register()
```

AST · строки 10–13

```
12 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-251631"></a>

## FDataRecoveryToolStyle::Unregister

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.cpp, строка 15 · function

```
void FDataRecoveryToolStyle::Unregister()
```

AST · строки 15–18

```
17 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-251632"></a>

## FDataRecoveryToolStyle::Shutdown

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.cpp, строка 20 · function

```
void FDataRecoveryToolStyle::Shutdown()
```

AST · строки 20–24

```
22 Вызывает Unregister()
23 Вызывает DataRecoveryToolStyle.Reset()
```

<a id="sym-251633"></a>

## FDataRecoveryToolStyle::Get

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.cpp, строка 26 · function

```
const FDataRecoveryToolStyle & FDataRecoveryToolStyle::Get()
```

Границы Ctags · строки 26–34

```
28 Если (!DataRecoveryToolStyle.IsValid())
30   Записывает в DataRecoveryToolStyle значение MakeShareable(new FDataRecoveryToolStyle())
33 Возвращает *DataRecoveryToolStyle
```

<a id="sym-251634"></a>

## FDataRecoveryToolStyle::ReinitializeStyle

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.cpp, строка 36 · function

```
void FDataRecoveryToolStyle::ReinitializeStyle()
```

AST · строки 36–41

```
38 Вызывает Unregister()
39 Вызывает DataRecoveryToolStyle.Reset()
40 Вызывает Register()
```

<a id="sym-251635"></a>

## FDataRecoveryToolStyle::InitPadding

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.cpp, строка 43 · function

```
void FDataRecoveryToolStyle::InitPadding()
```

AST · строки 43–49

```
45 Вызывает Set("DataRecoveryTool.Padding.None", 0.f)
46 Вызывает Set("DataRecoveryTool.Padding.Small", 4.f)
47 Вызывает Set("DataRecoveryTool.Padding.Normal", 8.f)
48 Вызывает Set("DataRecoveryTool.Padding.Big", 8.f)
```

<a id="sym-251636"></a>

## FDataRecoveryToolStyle::FDataRecoveryToolStyle

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.cpp, строка 51 · function

```
FDataRecoveryToolStyle::FDataRecoveryToolStyle()
```

AST · строки 51–54

```
51 Инициализирует — : FSlateStyleSet("DataRecoveryTool")
53 Вызывает InitPadding()
```

<a id="sym-251637"></a>

## FDataRecoveryToolStyle::Register

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.h, строка 13 · prototype

```
void FDataRecoveryToolStyle::Register()
```

[Разбор связанной реализации](symbols-0252.md#sym-251630)

<a id="sym-251638"></a>

## FDataRecoveryToolStyle::Unregister

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.h, строка 14 · prototype

```
void FDataRecoveryToolStyle::Unregister()
```

[Разбор связанной реализации](symbols-0252.md#sym-251631)

<a id="sym-251639"></a>

## FDataRecoveryToolStyle::Shutdown

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.h, строка 15 · prototype

```
void FDataRecoveryToolStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0252.md#sym-251632)

<a id="sym-251640"></a>

## FDataRecoveryToolStyle::Get

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.h, строка 18 · prototype

```
const FDataRecoveryToolStyle & FDataRecoveryToolStyle::Get()
```

[Разбор связанной реализации](symbols-0252.md#sym-251633)

Комментарий исходника

```
@return The Slate style set for data recovery tool widgets
```

<a id="sym-251641"></a>

## FDataRecoveryToolStyle::ReinitializeStyle

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.h, строка 20 · prototype

```
void FDataRecoveryToolStyle::ReinitializeStyle()
```

[Разбор связанной реализации](symbols-0252.md#sym-251634)

<a id="sym-251642"></a>

## FDataRecoveryToolStyle::InitPadding

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.h, строка 21 · prototype

```
void FDataRecoveryToolStyle::InitPadding()
```

[Разбор связанной реализации](symbols-0252.md#sym-251635)

<a id="sym-251643"></a>

## FDataRecoveryToolStyle::FDataRecoveryToolStyle

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolStyle.h, строка 24 · prototype

```
FDataRecoveryToolStyle::FDataRecoveryToolStyle()
```

[Разбор связанной реализации](symbols-0252.md#sym-251636)

<a id="sym-251644"></a>

## UE::DataRecoveryTool::Utils::GetInstanceDataObjectFromSelectedClassPath

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolUtils.cpp, строка 9 · function

```
TObjectPtr<UObject> UE::DataRecoveryTool::Utils::GetInstanceDataObjectFromSelectedClassPath(const FTopLevelAssetPath & ClassPath,TObjectPtr<UObject> * OutOwner)
```

Границы Ctags · строки 9–22

```
12 Объявляет — const UClass* LoadedClass = Cast<UClass>(StaticLoadObject(UClass::StaticClass(), nullptr, ClassPath.ToString()));
14 Объявляет — const UObject* FoundInstance = FPropertyBagRepository::Get().FindFirstInstanceThatNeedsFixup(LoadedClass);
16 Если (OutOwner)
18   Записывает в *OutOwner значение const_cast<UObject*>(FoundInstance)
21 Возвращает FoundInstance ? FPropertyBagRepository::Get().FindInstanceDataObject(FoundInstance) : nullptr
```

<a id="sym-251645"></a>

## UE::DataRecoveryTool::Utils::ApplyTransforms

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolUtils.cpp, строка 24 · function

```
void UE::DataRecoveryTool::Utils::ApplyTransforms(const TWeakPtr<TMap<FTopLevelAssetPath,FInstanceDataTransformSet>> & StagedTransformsWeak,UObject * & IDO,TNotNull<UObject * > Owner)
```

Границы Ctags · строки 24–39

```
27 Объявляет — const TSharedPtr StagedTransforms = StagedTransformsWeak.Pin();
29 Если (StagedTransforms == nullptr)
31   Завершает вызов без значения
34 Перебор — for (const TPair<FTopLevelAssetPath, FInstanceDataTransformSet>& TransformPair : *StagedTransforms)
36   Объявляет — FInstanceDataTransformSet TransformSet = TransformPair.Value;
37   Записывает в IDO значение FInstanceDataTransforms::Get().ApplyTransformSet(TransformPair.Value, IDO, Owner)
```

<a id="sym-251646"></a>

## UE::DataRecoveryTool::Utils::ContainsPath

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolUtils.cpp, строка 41 · function

```
bool UE::DataRecoveryTool::Utils::ContainsPath(const FTopLevelAssetPath & Parent,const FTopLevelAssetPath & Candidate)
```

Границы Ctags · строки 41–47

```
43 Объявляет — const FString ParentPackage = Parent.GetPackageName().ToString();
44 Объявляет — const FString CandidatePackage = Candidate.GetPackageName().ToString();
46 Возвращает CandidatePackage.StartsWith(ParentPackage, ESearchCase::IgnoreCase)
```

<a id="sym-251647"></a>

## UE::DataRecoveryTool::Utils::Snapshot::IsASnapshot

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolUtils.cpp, строка 49 · function

```
bool UE::DataRecoveryTool::Utils::Snapshot::IsASnapshot(const UObject * Instance)
```

Возвращает результат Instance->HasAllFlags с аргументами FlagsToAdd. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–52

```
51 Возвращает Instance->HasAllFlags(FlagsToAdd)
```

<a id="sym-251648"></a>

## UE::DataRecoveryTool::Utils::UpdateTedsIdoAlertColumn

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolUtils.cpp, строка 54 · function

```
void UE::DataRecoveryTool::Utils::UpdateTedsIdoAlertColumn(Editor::DataStorage::ICoreProvider * Storage,Editor::DataStorage::RowHandle Row,const uint32 InstanceWithIdoCount)
```

Границы Ctags · строки 54–72

```
60 Объявляет — using namespace Editor::DataStorage;
61 Объявляет — const FText AlertMessagePattern = LOCTEXT("UnknownPropertiesAlertMessage", "Unknown properties found in {InstanceCount} {InstanceCount}|plural(one=instance, other=instances).");
64 Объявляет — FFormatNamedArguments AlertMessageArgs;
65 Вызывает AlertMessageArgs.Add(TEXT("InstanceCount"), InstanceWithIdoCount)
67 Объявляет — const FText AlertMessage = FText::Format(AlertMessagePattern, AlertMessageArgs);
69 Объявляет — static FName AlertName("UnknownPropertiesAlert");
71 Вызывает Alerts::AddAlert(*Storage, Row, AlertName, AlertMessage, Columns::FAlertColumnType::Warning)
```

<a id="sym-251649"></a>

## UE::DataRecoveryTool::Utils::GetInstanceDataObjectFromSelectedClassPath

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolUtils.h, строка 14 · prototype

```
TObjectPtr<UObject> UE::DataRecoveryTool::Utils::GetInstanceDataObjectFromSelectedClassPath(const FTopLevelAssetPath & ClassPath,TObjectPtr<UObject> * OutOwner=nullptr)
```

[Разбор связанной реализации](symbols-0252.md#sym-251644)

<a id="sym-251650"></a>

## UE::DataRecoveryTool::Utils::ApplyTransforms

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolUtils.h, строка 16 · prototype

```
void UE::DataRecoveryTool::Utils::ApplyTransforms(const TWeakPtr<TMap<FTopLevelAssetPath,FInstanceDataTransformSet>> & StagedTransformsWeak,UObject * & IDO,TNotNull<UObject * > Owner)
```

[Разбор связанной реализации](symbols-0252.md#sym-251645)

<a id="sym-251651"></a>

## UE::DataRecoveryTool::Utils::ContainsPath

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolUtils.h, строка 18 · prototype

```
bool UE::DataRecoveryTool::Utils::ContainsPath(const FTopLevelAssetPath & Parent,const FTopLevelAssetPath & Candidate)
```

[Разбор связанной реализации](symbols-0252.md#sym-251646)

<a id="sym-251652"></a>

## UE::DataRecoveryTool::Utils::Snapshot::IsASnapshot

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolUtils.h, строка 25 · prototype

```
bool UE::DataRecoveryTool::Utils::Snapshot::IsASnapshot(const UObject * Instance)
```

[Разбор связанной реализации](symbols-0252.md#sym-251647)

<a id="sym-251653"></a>

## UE::DataRecoveryTool::Utils::UpdateTedsIdoAlertColumn

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/DataRecoveryToolUtils.h, строка 28 · prototype

```
void UE::DataRecoveryTool::Utils::UpdateTedsIdoAlertColumn(Editor::DataStorage::ICoreProvider * Storage,Editor::DataStorage::RowHandle Row,const uint32 InstanceWithIdoCount)
```

[Разбор связанной реализации](symbols-0252.md#sym-251648)

<a id="sym-251654"></a>

## FInstanceDataObjectNameWidgetOverride::FInstanceDataObjectNameWidgetOverride

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.cpp, строка 30 · function

```
FInstanceDataObjectNameWidgetOverride::FInstanceDataObjectNameWidgetOverride(const TSharedRef<FInstanceDataObjectFixupPanel> & InDiffPanel)
```

AST · строки 30–33

```
31 Инициализирует — : DiffPanel(InDiffPanel)
32 Пустое тело функции.
```

<a id="sym-251655"></a>

## FInstanceDataObjectNameWidgetOverride::CustomizeName

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.cpp, строка 35 · function

```
TSharedRef<SWidget> FInstanceDataObjectNameWidgetOverride::CustomizeName(TSharedRef<SWidget> InnerNameContent,FPropertyPath & Path)
```

AST · строки 35–54

```
37 Объявляет — const TSharedRef<SWidget> NameContent = SNew(SWidgetSwitcher) .WidgetIndex(this, &FInstanceDataObjectNameWidgetOverride::GetNameWidgetIndex, Path) +SWidgetSwitcher::Slot() [ InnerNameContent ] +SWidgetSwitcher::Slot() [ SNew(SComboButton) .Visibility(EVisibility::Visible) .OnGetMenuContent_Raw(this, &FInstanceDataObjectNameWidgetOverride::GeneratePropertyRedirectMenu, Path) .ButtonContent() [ InnerNameContent ] ];
53 Возвращает NameContent
```

<a id="sym-251656"></a>

## FInstanceDataObjectNameWidgetOverride::GetRedirectOptions

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.cpp, строка 57 · function

```
TSet<FPropertyPath> FInstanceDataObjectNameWidgetOverride::GetRedirectOptions(const UStruct * Struct,void * Value) const
```

AST · строки 57–62

```
59 Объявляет — TSet<FPropertyPath> Result;
60 Вызывает GetRedirectOptions(Struct, Value, {}, Result)
61 Возвращает Result
```

<a id="sym-251657"></a>

## FInstanceDataObjectNameWidgetOverride::GetRedirectOptions

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.cpp, строка 64 · function

```
void FInstanceDataObjectNameWidgetOverride::GetRedirectOptions(const UStruct * Struct,void * Value,const FPropertyPath & Path,TSet<FPropertyPath> & OutPaths) const
```

AST · строки 64–90

```
66 Перебор — for (FProperty* SubProperty : TFieldRange<FProperty>(Struct))
68   Если (SubProperty->HasAnyPropertyFlags(CPF_Transient))
70     Переходит к следующей итерации — continue;
72   Если (!SubProperty->HasAnyPropertyFlags(CPF_Edit | CPF_EditConst))
74     Переходит к следующей итерации — continue;
76   Если (SubProperty->ArrayDim == 1)
78     Объявляет — const FPropertyPath SubPath = Path.ExtendPath(FPropertyInfo(SubProperty)).Get();
79     Вызывает GetRedirectOptions(SubProperty, SubProperty->ContainerPtrToValuePtr<void>(Value), SubPath, OutPaths)
81   Иначе
83     Цикл — for (int32 ArrayIndex = 0; ArrayIndex < SubProperty->ArrayDim; ++ArrayIndex)
85       Объявляет — const FPropertyPath SubPath = Path.ExtendPath(FPropertyInfo(SubProperty, ArrayIndex)).Get();
86       Вызывает GetRedirectOptions(SubProperty, SubProperty->ContainerPtrToValuePtr<void>(Value, ArrayIndex), SubPath, OutPaths)
```

<a id="sym-251658"></a>

## FInstanceDataObjectNameWidgetOverride::GetRedirectOptions

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.cpp, строка 92 · function

```
void FInstanceDataObjectNameWidgetOverride::GetRedirectOptions(const FProperty * Property,void * Value,const FPropertyPath & Path,TSet<FPropertyPath> & OutPaths) const
```

AST · строки 92–156

```
94 Если (Property->GetBoolMetaData(TEXT("isLoose")))
97   Завершает вызов без значения
100 Если (!DiffPanel.IsValid())
102   Завершает вызов без значения
105 Если (!DiffPanel.Pin()->PropertyNeedsRedirect(Path))
107   Вызывает OutPaths.Add(Path)
110 Если (const FStructProperty* AsStructProperty = CastField<FStructProperty>(Property))
112   Вызывает GetRedirectOptions(AsStructProperty->Struct, Value, Path, OutPaths)
114 Если (const FObjectProperty* AsObjectProperty = CastField<FObjectProperty>(Property))
116   Если (AsObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference))
118     Если (TObjectPtr<UObject> Object = AsObjectProperty->GetObjectPropertyValue(Value))
120       Объявляет — UE::FPropertyBagRepository& PropertyBagRepository = UE::FPropertyBagRepository::Get();
121       Если (UObject* Found = PropertyBagRepository.FindInstanceDataObject(Object))
123         Записывает в Object значение Found
125       Вызывает GetRedirectOptions(Object->GetClass(), Object, Path, OutPaths)
129 Иначе
129   Если (const FArrayProperty* AsArrayProperty = CastField<FArrayProperty>(Property))
131     Объявляет — FScriptArrayHelper Array(AsArrayProperty, Value);
132     Цикл — for (int32 ArrayIndex = 0; ArrayIndex < Array.Num(); ++ArrayIndex)
134       Объявляет — const FPropertyPath SubPath = Path.ExtendPath(FPropertyInfo(AsArrayProperty->Inner, ArrayIndex)).Get();
135       Вызывает GetRedirectOptions(AsArrayProperty->Inner, Array.GetElementPtr(ArrayIndex), SubPath, OutPaths)
138   Иначе
138     Если (const FSetProperty* AsSetProperty = CastField<FSetProperty>(Property))
140       Объявляет — FScriptSetHelper Set(AsSetProperty, Value);
141       Цикл — for (FScriptSetHelper::FIterator Iterator = Set.CreateIterator(); Iterator; ++Iterator)
143         Объявляет — const FPropertyPath SubPath = Path.ExtendPath(FPropertyInfo(AsSetProperty->ElementProp, Iterator.GetLogicalIndex())).Get();
144         Вызывает GetRedirectOptions(AsSetProperty->ElementProp, Set.GetElementPtr(Iterator), SubPath, OutPaths)
147     Иначе
147       Если (const FMapProperty* AsMapProperty = CastField<FMapProperty>(Property))
149         Объявляет — FScriptMapHelper Map(AsMapProperty, Value);
150         Цикл — for (FScriptMapHelper::FIterator Iterator = Map.CreateIterator(); Iterator; ++Iterator)
152           Объявляет — const FPropertyPath SubPath = Path.ExtendPath(FPropertyInfo(AsMapProperty->ValueProp, Iterator.GetLogicalIndex())).Get();
153           Вызывает GetRedirectOptions(AsMapProperty->ValueProp, Map.GetValuePtr(Iterator), SubPath, OutPaths)
```

<a id="sym-251659"></a>

## FInstanceDataObjectNameWidgetOverride::GetNameWidgetIndex

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.cpp, строка 158 · function

```
int32 FInstanceDataObjectNameWidgetOverride::GetNameWidgetIndex(FPropertyPath Path) const
```

AST · строки 158–171

```
160 Если (const TSharedPtr<FInstanceDataObjectFixupPanel> Panel = DiffPanel.Pin())
162   Если (Panel->HasViewFlag(FInstanceDataObjectFixupPanel::EViewFlags::AllowRemapLooseProperties))
164     Если (Panel->PropertyNeedsRedirect(Path))
166       Возвращает DisplayRedirectMenu
170 Возвращает DisplayRegularName
```

<a id="sym-251660"></a>

## GetCleanVersePath

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.cpp, строка 173 · function

```
FText GetCleanVersePath(const FPropertyPath & Path)
```

AST · строки 173–183

```
175 Объявляет — FString PathString = Path.ToString();
176 Объявляет — int32 I = PathString.Find(TEXT("__verse_0x"));
177 Цикл с условием — while (I < GetNum(PathString) && I != INDEX_NONE)
179   Вызывает PathString.RemoveAt(I, 19, EAllowShrinking::No)
180   Записывает в I значение PathString.Find(TEXT("__verse_0x"), ESearchCase::IgnoreCase, ESearchDir::FromStart, I)
182 Возвращает FText::FromString(PathString)
```

<a id="sym-251661"></a>

## DoesRedirectRespectContainerIndices

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.cpp, строка 185 · function

```
bool DoesRedirectRespectContainerIndices(const FPropertyPath & Src,const FPropertyPath & Dst)
```

AST · строки 185–197

```
187 Цикл — for (int Index = 0; Index < Src.GetNumProperties() && Index < Dst.GetNumProperties(); ++Index)
189   Объявляет — const FPropertyInfo& SrcInfo = Src.GetPropertyInfo(Index);
190   Объявляет — const FPropertyInfo& DstInfo = Dst.GetPropertyInfo(Index);
191   Если (SrcInfo.ArrayIndex != DstInfo.ArrayIndex)
193     Возвращает false
196 Возвращает true
```

<a id="sym-251662"></a>

## PropertiesAreMatchingTypes

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.cpp, строка 199 · function

```
bool PropertiesAreMatchingTypes(const FProperty * A,const FProperty * B)
```

AST · строки 199–202

```
201 Возвращает UE::FPropertyTypeName(A) == UE::FPropertyTypeName(B)
```

<a id="sym-251663"></a>

## FInstanceDataObjectNameWidgetOverride::GeneratePropertyRedirectMenu

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.cpp, строка 204 · function

```
TSharedRef<SWidget> FInstanceDataObjectNameWidgetOverride::GeneratePropertyRedirectMenu(FPropertyPath Path) const
```

AST · строки 204–338

```
206 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
208 Объявляет — const TSharedPtr<FInstanceDataObjectFixupPanel> Panel = DiffPanel.Pin();
209 Если (!Panel)
211   Возвращает MenuBuilder.MakeWidget()
214 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("Delete", "Delete"))
216 Объявляет — FText DisplayName = LOCTEXT("MarkForDeletion", "Mark For Deletion");
217 Объявляет — FText Tooltip = LOCTEXT("MarkForDeletionTooltip", "Mark this property for deletion");
218 Вызывает MenuBuilder.AddMenuEntry(DisplayName, Tooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), FName("Icons.Delete")) , FUIAction(FExecuteAction::CreateSP(Panel.Get(), &FInstanceDataObjectFixupPanel::OnMarkForDelete, Path)) , NAME_None)
222 Вызывает MenuBuilder.EndSection()
224 Объявляет — TSet<FPropertyPath> RedirectOptions;
225 Если (Panel->InstanceDataObject)
227   Объявляет — UObject* FirstInstanceDataObject = Panel->InstanceDataObject;
228   Записывает в RedirectOptions значение GetRedirectOptions(FirstInstanceDataObject->GetClass(), FirstInstanceDataObject)
231 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("MoveProperty", "Move"))
233 Перебор — for (const FPropertyPath& Option : RedirectOptions)
235   Если (!DoesRedirectRespectContainerIndices(Path, Option))
237     Переходит к следующей итерации — continue;
239   Объявляет — const FProperty* ThisProperty = Path.GetLeafMostProperty().Property.Get();
240   Объявляет — const FProperty* OptionProperty = Option.GetLeafMostProperty().Property.Get();
241   Если (ThisProperty->GetFName() == OptionProperty->GetFName())
243     Если (PropertiesAreMatchingTypes(OptionProperty, ThisProperty))
245       Объявляет — FText DisplayName = GetCleanVersePath(Option);
246       Объявляет — FText Tooltip = FText::Format(LOCTEXT("MovePropertyTooltip", "Move property to '{0}'"), DisplayName);
247       Вызывает MenuBuilder.AddMenuEntry(DisplayName, Tooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), FName("Icons.Convert")) , FUIAction(FExecuteAction::CreateSP(Panel.Get(), &FInstanceDataObjectFixupPanel::OnRedirectProperty, Path, Option)) , NAME_None)
254 Вызывает MenuBuilder.EndSection()
256 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("RenameProperty", "Rename"))
258 Перебор — for (const FPropertyPath& Option : RedirectOptions)
260   Если (!DoesRedirectRespectContainerIndices(Path, Option))
262     Переходит к следующей итерации — continue;
264   Объявляет — const FProperty* ThisProperty = Path.GetLeafMostProperty().Property.Get();
265   Объявляет — const FProperty* OptionProperty = Option.GetLeafMostProperty().Property.Get();
266   Если (ThisProperty->GetFName() == OptionProperty->GetFName())
268     Переходит к следующей итерации — continue;
270   Если (PropertiesAreMatchingTypes(OptionProperty, ThisProperty))
272     Объявляет — FText DisplayName = GetCleanVersePath(Option);
273     Объявляет — FText Tooltip = FText::Format(LOCTEXT("RenamePropertyTooltip", "Rename property to '{0}'"), DisplayName);
274     Вызывает MenuBuilder.AddMenuEntry(DisplayName, Tooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), FName("Icons.Convert")) , FUIAction(FExecuteAction::CreateSP(Panel.Get(), &FInstanceDataObjectFixupPanel::OnRedirectProperty, Path, Option)) , NAME_None)
280 Вызывает MenuBuilder.EndSection()
282 Если (bEnableTypeConversions)
284   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ChangeToDifferingTypeConversion", "Convert Type"))
286   Перебор — for (const FPropertyPath& Option : RedirectOptions)
288     Объявляет — const FProperty* ThisProperty = Path.GetLeafMostProperty().Property.Get();
289     Объявляет — const FProperty* OptionProperty = Option.GetLeafMostProperty().Property.Get();
290     Если (PropertiesAreMatchingTypes(OptionProperty, ThisProperty))
292       Переходит к следующей итерации — continue;
294     Если (ThisProperty->GetFName() != OptionProperty->GetFName())
296       Переходит к следующей итерации — continue;
298     Если (Panel->CanConvert(Path, const_cast<FProperty*>(OptionProperty)))
300       Объявляет — FText DisplayName = GetCleanVersePath(Option);
301       Объявляет — FText Tooltip = FText::Format(LOCTEXT("ConvertPropertyTooltip", "Convert property to '{0}'"), DisplayName);
302       Вызывает MenuBuilder.AddMenuEntry(DisplayName, Tooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), FName("Icons.Convert")) , FUIAction(FExecuteAction::CreateSP(Panel.Get(), &FInstanceDataObjectFixupPanel::OnRedirectProperty, Path, Option)) , NAME_None)
308   Вызывает MenuBuilder.EndSection()
310   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("RenameToDifferingTypeConversion", "Convert Type and Rename"))
312   Перебор — for (const FPropertyPath& Option : RedirectOptions)
314     Объявляет — const FProperty* ThisProperty = Path.GetLeafMostProperty().Property.Get();
315     Объявляет — const FProperty* OptionProperty = Option.GetLeafMostProperty().Property.Get();
316     Если (PropertiesAreMatchingTypes(OptionProperty, ThisProperty))
318       Переходит к следующей итерации — continue;
320     Если (ThisProperty->GetFName() == OptionProperty->GetFName())
322       Переходит к следующей итерации — continue;
324     Если (Panel->CanConvert(Path, const_cast<FProperty*>(OptionProperty)))
326       Объявляет — FText DisplayName = GetCleanVersePath(Option);
327       Объявляет — FText Tooltip = FText::Format(LOCTEXT("ConvertPropertyTooltip", "Convert property to '{0}'"), DisplayName);
328       Вызывает MenuBuilder.AddMenuEntry(DisplayName, Tooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), FName("Icons.Convert")) , FUIAction(FExecuteAction::CreateSP(Panel.Get(), &FInstanceDataObjectFixupPanel::OnRedirectProperty, Path, Option)) , NAME_None)
334   Вызывает MenuBuilder.EndSection()
337 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-251664"></a>

## FInstanceDataObjectNameWidgetOverride::FInstanceDataObjectNameWidgetOverride

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.h, строка 22 · prototype

```
UE_API FInstanceDataObjectNameWidgetOverride::FInstanceDataObjectNameWidgetOverride(const TSharedRef<FInstanceDataObjectFixupPanel> & DiffPanel)
```

[Разбор связанной реализации](symbols-0252.md#sym-251654)

<a id="sym-251665"></a>

## FInstanceDataObjectNameWidgetOverride::~FInstanceDataObjectNameWidgetOverride

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.h, строка 23 · prototype

```
FInstanceDataObjectNameWidgetOverride::~FInstanceDataObjectNameWidgetOverride()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-251666"></a>

## FInstanceDataObjectNameWidgetOverride::CustomizeName

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.h, строка 24 · prototype

```
UE_API TSharedRef<SWidget> FInstanceDataObjectNameWidgetOverride::CustomizeName(TSharedRef<SWidget> InnerNameContent,FPropertyPath & Path)
```

[Разбор связанной реализации](symbols-0252.md#sym-251655)

<a id="sym-251667"></a>

## FInstanceDataObjectNameWidgetOverride::GetNameWidgetIndex

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.h, строка 27 · prototype

```
UE_API int32 FInstanceDataObjectNameWidgetOverride::GetNameWidgetIndex(FPropertyPath Path) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251659)

<a id="sym-251668"></a>

## FInstanceDataObjectNameWidgetOverride::GeneratePropertyRedirectMenu

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.h, строка 28 · prototype

```
UE_API TSharedRef<SWidget> FInstanceDataObjectNameWidgetOverride::GeneratePropertyRedirectMenu(FPropertyPath Path) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251663)

<a id="sym-251669"></a>

## FInstanceDataObjectNameWidgetOverride::GetRedirectOptions

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.h, строка 30 · prototype

```
UE_API TSet<FPropertyPath> FInstanceDataObjectNameWidgetOverride::GetRedirectOptions(const UStruct * Struct,void * Value) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251656)

<a id="sym-251670"></a>

## FInstanceDataObjectNameWidgetOverride::GetRedirectOptions

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.h, строка 31 · prototype

```
UE_API void FInstanceDataObjectNameWidgetOverride::GetRedirectOptions(const UStruct * Struct,void * Value,const FPropertyPath & Path,TSet<FPropertyPath> & OutPaths) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251657)

<a id="sym-251671"></a>

## FInstanceDataObjectNameWidgetOverride::GetRedirectOptions

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupDetailCustomization.h, строка 32 · prototype

```
UE_API void FInstanceDataObjectNameWidgetOverride::GetRedirectOptions(const FProperty * Property,void * Value,const FPropertyPath & Path,TSet<FPropertyPath> & OutPaths) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251658)

<a id="sym-251672"></a>

## ResolvePath

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 33 · function

```
void * ResolvePath(const FPropertyPath & Path,void * Value)
```

AST · строки 33–77

```
35 Цикл — for (int32 PathIndex = 0; PathIndex < Path.GetNumProperties(); ++PathIndex)
37   Объявляет — const FPropertyInfo& PropertyInfo = Path.GetPropertyInfo(PathIndex);
38   Объявляет — const FProperty* Property = PropertyInfo.Property.Get();
39   Если (!Property)
41     Возвращает nullptr
44   Записывает в Value значение Property->ContainerPtrToValuePtr<void>(Value, PropertyInfo.ArrayIndex != INDEX_NONE ? PropertyInfo.ArrayIndex : 0)
46   Если (const FObjectProperty* AsObjectProperty = CastField<FObjectProperty>(Property))
48     Объявляет — UObject* Object = AsObjectProperty->GetObjectPropertyValue(Value);
49     Объявляет — UE::FPropertyBagRepository& PropertyBagRepository = UE::FPropertyBagRepository::Get();
50     Если (UObject* Found = PropertyBagRepository.FindInstanceDataObject(Object))
52       Записывает в Object значение Found
54     Записывает в Value значение Object
56   Иначе
56     Если (PathIndex + 1 < Path.GetNumProperties())
58       Если (const FArrayProperty* AsArrayProperty = CastField<FArrayProperty>(Property))
60         Объявляет — FScriptArrayHelper Helper(AsArrayProperty, Value);
61         Записывает в Value значение Helper.GetElementPtr(Path.GetPropertyInfo(++PathIndex).ArrayIndex)
63       Если (const FSetProperty* AsSetProperty = CastField<FSetProperty>(Property))
65         Объявляет — FScriptSetHelper Helper(AsSetProperty, Value);
66         Записывает в Value значение Helper.FindNthElementPtr(Path.GetPropertyInfo(++PathIndex).ArrayIndex)
68       Если (const FMapProperty* AsMapProperty = CastField<FMapProperty>(Property))
70         Объявляет — FScriptMapHelper Helper(AsMapProperty, Value);
71         Записывает в Value значение Helper.FindNthValuePtr(Path.GetPropertyInfo(++PathIndex).ArrayIndex)
76 Возвращает Value
```

<a id="sym-251673"></a>

## FInstanceDataObjectFixupPanel::CanConvert

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 80 · function

```
bool FInstanceDataObjectFixupPanel::CanConvert(const FPropertyPath & SourcePropertyPath,FProperty * DestinationProperty)
```

AST · строки 80–134

```
82 Объявляет — FProperty* SourceProperty = SourcePropertyPath.GetLeafMostProperty().Property.Get();
84 Если (SourceProperty->GetID() == DestinationProperty->GetID())
86   Возвращает true
89 Объявляет — const void* SourceData = ResolvePath(SourcePropertyPath, InstanceDataObject);
91 Если (SourceData == nullptr)
93   Возвращает false
96 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
97 Объявляет — TGuardValue<bool> ScopedImpersonateProperties(SerializeContext->bImpersonateProperties, true);
99 Объявляет — TArray<uint8, TInlineAllocator<64>> Buffer;
100 Объявляет — TMemoryWriterBase<TInlineAllocator<64>> MemoryWriter(Buffer);
101 Объявляет — FStructuredArchiveFromArchive StructuredWriter(MemoryWriter);
103 Вызывает SourceProperty->SerializeItem(StructuredWriter.GetSlot(), (uint8*)SourceData)
104 Объявляет — FMemoryReaderView MemoryReader(Buffer);
105 Объявляет — FStructuredArchiveFromArchive StructuredReader(MemoryReader);
108 Объявляет — TArray<uint8, TInlineAllocator<64>> SourceToDest;
109 Вызывает SourceToDest.SetNumUninitialized(DestinationProperty->GetElementSize())
110 Вызывает DestinationProperty->InitializeValue(SourceToDest.GetData())
111 Объявляет — void* DestinationContainer = SourceToDest.GetData();
114 Объявляет — FPropertyTag SourceTag(SourceProperty, 0, (uint8*)SourceData);
116 Объявляет — bool bResult = false;
117 Выбор ветви — switch (DestinationProperty->ConvertFromType(SourceTag, StructuredReader.GetSlot(), (uint8*)DestinationContainer, SourceProperty->GetOwnerStruct(), nullptr))
119   Ветка EConvertFromTypeResult::UseSerializeItem
120     Выходит из ближайшего цикла или switch — break;
121   Ветка EConvertFromTypeResult::Serialized
122     Записывает в bResult значение true
123     Выходит из ближайшего цикла или switch — break;
124   Ветка EConvertFromTypeResult::CannotConvert
125     Выходит из ближайшего цикла или switch — break;
126   Ветка EConvertFromTypeResult::Converted
127     Записывает в bResult значение true
128     Выходит из ближайшего цикла или switch — break;
131 Вызывает DestinationProperty->DestroyValue(SourceToDest.GetData())
133 Возвращает bResult
```

<a id="sym-251674"></a>

## IsPathOverridden

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 136 · function

```
bool IsPathOverridden(UObject * Object,const FPropertyPath & Path)
```

AST · строки 136–167

```
138 Объявляет — FPropertyVisitorPath VisitorPath;
139 Цикл — for (int32 I = 0; I < Path.GetNumProperties(); ++I)
141   Объявляет — FProperty* Property = Path.GetPropertyInfo(I).Property.Get();
142   Объявляет — int32 Index = Path.GetPropertyInfo(I).ArrayIndex;
143   Объявляет — EPropertyVisitorInfoType SegmentType = (Index != INDEX_NONE) ? EPropertyVisitorInfoType::StaticArrayIndex : EPropertyVisitorInfoType::None;
144   Если (I > 0 && Index != INDEX_NONE)
146     Объявляет — FProperty* ParentProperty = Path.GetPropertyInfo(I - 1).Property.Get();
147     Если (ParentProperty->IsA<FArrayProperty>() || ParentProperty->IsA<FSetProperty>())
149       Записывает в SegmentType значение EPropertyVisitorInfoType::ContainerIndex
151     Иначе
151       Если (FMapProperty* MapProperty = CastField<FMapProperty>(ParentProperty))
153         Если (Property == MapProperty->KeyProp)
155           Записывает в SegmentType значение EPropertyVisitorInfoType::MapKey
157         Иначе
157           Если (Property == MapProperty->ValueProp)
159             Записывает в SegmentType значение EPropertyVisitorInfoType::MapValue
163   Вызывает VisitorPath.Push(FPropertyVisitorInfo(Property, Index, SegmentType))
165 Объявляет — EOverriddenPropertyOperation Override = FOverridableManager::Get().GetOverriddenPropertyOperation(Object, VisitorPath);
166 Возвращает (Override != EOverriddenPropertyOperation::None)
```

<a id="sym-251675"></a>

## FInstanceDataObjectFixupPanel::FInstanceDataObjectFixupPanel

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 168 · function

```
FInstanceDataObjectFixupPanel::FInstanceDataObjectFixupPanel(const TObjectPtr<UObject> & InstanceDataObject,EViewFlags ViewFlags,const TWeakPtr<TMap<FTopLevelAssetPath,UE::FInstanceDataTransformSet>> & StagedTransforms)
```

AST · строки 168–178

```
174 Инициализирует — : InstanceDataObject(InstanceDataObject) , ViewFlags(ViewFlags) , StagedTransforms(StagedTransforms)
177 Пустое тело функции.
```

<a id="sym-251676"></a>

## RemoveCustomizationsWithLooseProperties

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 180 · function

```
bool RemoveCustomizationsWithLooseProperties(const FFieldVariant & FieldVariant,const TSharedPtr<IDetailsView> & DetailsView)
```

AST · строки 180–252

```
182 Ветка препроцессора — #if WITH_EDITORONLY_DATA
183   Если (FStructProperty* AsStructProperty = FieldVariant.Get<FStructProperty>())
185     Если (RemoveCustomizationsWithLooseProperties(AsStructProperty->Struct, DetailsView))
187       Возвращает true
190   Иначе
190     Если (FObjectProperty* AsObjectProperty = FieldVariant.Get<FObjectProperty>())
192       Если (AsObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference))
194         Если (RemoveCustomizationsWithLooseProperties(AsObjectProperty->PropertyClass, DetailsView))
196           Возвращает true
200     Иначе
200       Если (const FArrayProperty* AsArrayProperty = FieldVariant.Get<FArrayProperty>())
202         Если (RemoveCustomizationsWithLooseProperties(AsArrayProperty->Inner, DetailsView))
204           Возвращает true
207       Иначе
207         Если (const FSetProperty* AsSetProperty = FieldVariant.Get<FSetProperty>())
209           Если (RemoveCustomizationsWithLooseProperties(AsSetProperty->ElementProp, DetailsView))
211             Возвращает true
214         Иначе
214           Если (const FMapProperty* AsMapProperty = FieldVariant.Get<FMapProperty>())
216             Если (RemoveCustomizationsWithLooseProperties(AsMapProperty->KeyProp, DetailsView))
218               Возвращает true
220             Если (RemoveCustomizationsWithLooseProperties(AsMapProperty->ValueProp, DetailsView))
222               Возвращает true
225           Иначе
225             Если (UStruct* AsStruct = FieldVariant.Get<UStruct>())
227               Объявляет — bool result = false;
228               Перебор — for (const FProperty* Property : TFieldRange<FProperty>(AsStruct))
230                 Если (RemoveCustomizationsWithLooseProperties(Property, DetailsView))
232                   Записывает в result значение true
235               Если (result)
238                 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(AsStruct->GetFName(), {})
240               Возвращает result
243   Если (const FProperty* Property = FieldVariant.Get<FProperty>())
245     Если (Property->HasMetaData(NAME_IsLooseMetadata))
247       Возвращает true
251 Возвращает false
```

<a id="sym-251677"></a>

## FInstanceDataObjectFixupPanel::RefreshDetailsView

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 254 · function

```
void FInstanceDataObjectFixupPanel::RefreshDetailsView()
```

Передаёт управление DetailsView->SetObject с аргументами InstanceDataObject, true. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает DetailsView->SetObject(InstanceDataObject, true)
```

<a id="sym-251678"></a>

## FInstanceDataObjectFixupPanel::GenerateDetailsView

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 259 · function

```
TSharedPtr<IDetailsView> & FInstanceDataObjectFixupPanel::GenerateDetailsView(bool bScrollbarOnLeft)
```

Границы Ctags · строки 259–306

```
261 Объявляет — FDetailsViewArgs DetailsViewArgs;
262 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
263 Записывает в DetailsViewArgs.bHideSelectionTip значение true
264 Записывает в DetailsViewArgs.ExternalScrollbar значение SAssignNew(LinkableScrollBar, SLinkableScrollBar)
265 Записывает в DetailsViewArgs.ScrollbarAlignment значение bScrollbarOnLeft ? HAlign_Left : HAlign_Right
266 Записывает в DetailsViewArgs.DetailsNameWidgetOverrideCustomization значение MakeShared<FInstanceDataObjectNameWidgetOverride>(SharedThis(this))
267 Вызывает DetailsViewArgs.bResolveInstanceDataObjects.Emplace(true)
268 Записывает в DetailsViewArgs.bShowLooseProperties значение !HasViewFlag(EViewFlags::HideLooseProperties)
269 Записывает в DetailsViewArgs.bLockable значение false
270 Записывает в DetailsViewArgs.bAllowSearch значение false
271 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение false
272 Записывает в DetailsViewArgs.bShowOptions значение false
273 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
274 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
276 Если (HasViewFlag(EViewFlags::IncludeOnlySetBySerialization))
278   Вызывает DetailsViewArgs.ShouldForceHideProperty.BindLambda([this](const TSharedRef<IPropertyHandle>& PropertyNode)->bool { TSharedPtr<FPropertyPath> PropertyPath = PropertyNode->CreateFPropertyPath(); if (PropertyPath) { return !IsPathOverridden(InstanceDataObject, *PropertyPath); } return false; })
289 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
290 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
292 Вызывает RemoveCustomizationsWithLooseProperties(InstanceDataObject->GetClass(), DetailsView)
294 Вызывает RefreshDetailsView()
296 Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.AddSPLambda(this, [this](const TMap<UObject*, UObject*>& ObjectMap) { if (UObject* const* Found = ObjectMap.Find(InstanceDataObject)) { InstanceDataObject = TObjectPtr<UObject>(*Found); DetailsView->SetObject(InstanceDataObject, true); } })
305 Возвращает DetailsView
```

<a id="sym-251679"></a>

## FInstanceDataObjectFixupPanel::GenerateDetailsView::__anon35bed86f0102

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 279 · function

```
bool FInstanceDataObjectFixupPanel::GenerateDetailsView::__anon35bed86f0102(const TSharedRef<IPropertyHandle>& PropertyNode)
```

Лямбда AST · строки 279–286

```
278 Захват лямбды — [this]
280 Объявляет — TSharedPtr<FPropertyPath> PropertyPath = PropertyNode->CreateFPropertyPath();
281 Если (PropertyPath)
283   Возвращает !IsPathOverridden(InstanceDataObject, *PropertyPath)
285 Возвращает false
```

<a id="sym-251680"></a>

## FInstanceDataObjectFixupPanel::GenerateDetailsView::__anon35bed86f0202

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 298 · function

```
FInstanceDataObjectFixupPanel::GenerateDetailsView::__anon35bed86f0202(const TMap<UObject*, UObject*>& ObjectMap)
```

Лямбда AST · строки 298–304

```
297 Захват лямбды — [this]
299 Если (UObject* const* Found = ObjectMap.Find(InstanceDataObject))
301   Записывает в InstanceDataObject значение TObjectPtr<UObject>(*Found)
302   Вызывает DetailsView->SetObject(InstanceDataObject, true)
```

<a id="sym-251681"></a>

## FInstanceDataObjectFixupPanel::SetDiffAgainstLeft

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 308 · function

```
void FInstanceDataObjectFixupPanel::SetDiffAgainstLeft(const TSharedPtr<FAsyncDetailViewDiff> & InDiffAgainstLeft)
```

Выполняет присваивание DiffAgainstLeft из InDiffAgainstLeft. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–311

```
310 Записывает в DiffAgainstLeft значение InDiffAgainstLeft
```

<a id="sym-251682"></a>

## FInstanceDataObjectFixupPanel::SetDiffAgainstRight

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 313 · function

```
void FInstanceDataObjectFixupPanel::SetDiffAgainstRight(const TSharedPtr<FAsyncDetailViewDiff> & InDiffAgainstRight)
```

Выполняет присваивание DiffAgainstRight из InDiffAgainstRight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–316

```
315 Записывает в DiffAgainstRight значение InDiffAgainstRight
```

<a id="sym-251683"></a>

## FInstanceDataObjectFixupPanel::GetDiffAgainstLeft

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 318 · function

```
TSharedPtr<FAsyncDetailViewDiff> FInstanceDataObjectFixupPanel::GetDiffAgainstLeft() const
```

Возвращает результат DiffAgainstLeft.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает DiffAgainstLeft.Pin()
```

<a id="sym-251684"></a>

## FInstanceDataObjectFixupPanel::GetDiffAgainstRight

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 323 · function

```
TSharedPtr<FAsyncDetailViewDiff> FInstanceDataObjectFixupPanel::GetDiffAgainstRight() const
```

Возвращает результат DiffAgainstRight.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает DiffAgainstRight.Pin()
```

<a id="sym-251685"></a>

## FInstanceDataObjectFixupPanel::AreAllConflictsRedirected

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 328 · function

```
bool FInstanceDataObjectFixupPanel::AreAllConflictsRedirected() const
```

AST · строки 328–334

```
330 Объявляет — UE::FPropertyBagRepository& Repository = UE::FPropertyBagRepository::Get();
332 Объявляет — const UObject* Owner = Repository.FindInstanceForDataObject(InstanceDataObject);
333 Возвращает Owner == nullptr || !Repository.RequiresFixup(Owner)
```

<a id="sym-251686"></a>

## FInstanceDataObjectFixupPanel::AutoApplyMarkDeletedActions

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 336 · function

```
void FInstanceDataObjectFixupPanel::AutoApplyMarkDeletedActions()
```

AST · строки 336–363

```
338 Объявляет — const TSharedPtr<FAsyncDetailViewDiff> Diff = DiffAgainstRight.Pin();
339 Если (!Diff)
341   Завершает вызов без значения
344 Вызывает Diff->ForEach(ETreeTraverseOrder::PreOrder, [this] (const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>& DiffNode)->ETreeTraverseControl { if (DiffNode->DiffResult == ETreeDiffResult::MissingFromTree2) { if (const TSharedPtr<FDetailTreeNode> LeftTreeNode = DiffNode->ValueA.Pin()) { const FPropertyPath Path = LeftTreeNode->GetPropertyPath(); if (Path.IsValid()) { MarkForDelete(Path); return ETreeTraverseControl::SkipChildren; } } } return ETreeTraverseControl::Continue; })
```

<a id="sym-251687"></a>

## FInstanceDataObjectFixupPanel::AutoApplyMarkDeletedActions::__anon35bed86f0302

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 346 · function

```
ETreeTraverseControl FInstanceDataObjectFixupPanel::AutoApplyMarkDeletedActions::__anon35bed86f0302(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType>& DiffNode)
```

Лямбда AST · строки 346–362

```
345 Захват лямбды — [this]
347 Если (DiffNode->DiffResult == ETreeDiffResult::MissingFromTree2)
349   Если (const TSharedPtr<FDetailTreeNode> LeftTreeNode = DiffNode->ValueA.Pin())
351     Объявляет — const FPropertyPath Path = LeftTreeNode->GetPropertyPath();
352     Если (Path.IsValid())
354       Вызывает MarkForDelete(Path)
356       Возвращает ETreeTraverseControl::SkipChildren
361 Возвращает ETreeTraverseControl::Continue
```

<a id="sym-251688"></a>

## FInstanceDataObjectFixupPanel::HasViewFlag

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 365 · function

```
bool FInstanceDataObjectFixupPanel::HasViewFlag(EViewFlags Flag)
```

AST · строки 365–368

```
367 Возвращает static_cast<uint8>(Flag) & static_cast<uint8>(ViewFlags)
```

<a id="sym-251689"></a>

## ExtractStructFromType

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 370 · function

```
UStruct * ExtractStructFromType(UE::FPropertyTypeName Type,const UE::FPropertyPathName & Path,int32 SegmentIndex)
```

AST · строки 370–409

```
372 Объявляет — static const FName NAME_Key(ANSITEXTVIEW("Key"));
373 Объявляет — static const FName NAME_Value(ANSITEXTVIEW("Value"));
374 Если (Type.GetName() == NAME_StructProperty)
376   Объявляет — UE::FPropertyTypeName StructType = Type.GetParameter(0);
377   Объявляет — FName StructName = StructType.GetName();
378   Объявляет — FName PackageName = StructType.GetParameter(0).GetName();
379   Объявляет — FTopLevelAssetPath StructAssetPath(PackageName, StructName);
380   Если (UScriptStruct* Struct = Cast<UScriptStruct>(StaticFindObject(UStruct::StaticClass(), StructAssetPath)))
382     Возвращает Struct
385 Иначе
385   Если (Type.GetName() == NAME_ArrayProperty || Type.GetName() == NAME_SetProperty)
387     Объявляет — UE::FPropertyTypeName InnerType = Type.GetParameter(0);
388     Возвращает ExtractStructFromType(InnerType, Path, SegmentIndex)
390   Иначе
390     Если (Type.GetName() == NAME_MapProperty)
392       Если (SegmentIndex + 1 < Path.GetSegmentCount())
394         Объявляет — UE::FPropertyPathNameSegment MapInternalSegment = Path.GetSegment(SegmentIndex + 1);
395         Если (MapInternalSegment.Name == NAME_Key)
397           Объявляет — UE::FPropertyTypeName KeyType = Type.GetParameter(0);
398           Возвращает ExtractStructFromType(KeyType, Path, SegmentIndex)
400         Иначе
400           Если (MapInternalSegment.Name == NAME_Value)
402             Объявляет — UE::FPropertyTypeName ValType = Type.GetParameter(1);
403             Возвращает ExtractStructFromType(ValType.GetParameter(0), Path, SegmentIndex)
408 Возвращает nullptr
```

<a id="sym-251690"></a>

## GetLastSharedStructSegment

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 411 · function

```
int32 GetLastSharedStructSegment(const UE::FPropertyPathName & PathA,const UE::FPropertyPathName & PathB,UStruct * & OutStruct)
```

AST · строки 411–431

```
413 Объявляет — int32 LastStructIndex = INDEX_NONE;
414 Объявляет — const int32 Size = FMath::Min(PathA.GetSegmentCount(), PathB.GetSegmentCount());
415 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Size; ++SegmentIndex)
417   Объявляет — UE::FPropertyPathNameSegment SegmentA = PathA.GetSegment(SegmentIndex);
418   Объявляет — UE::FPropertyPathNameSegment SegmentB = PathB.GetSegment(SegmentIndex);
419   Если (SegmentA.Index != SegmentB.Index || SegmentA.Name != SegmentB.Name || SegmentA.Type != SegmentB.Type)
421     Выходит из ближайшего цикла или switch — break;
424   Если (UStruct* Found = ExtractStructFromType(SegmentA.Type, PathA, SegmentIndex))
426     Записывает в OutStruct значение Found
427     Записывает в LastStructIndex значение SegmentIndex
430 Возвращает LastStructIndex
```

<a id="sym-251691"></a>

## FInstanceDataObjectFixupPanel::GetStagedTransformsForStruct

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 433 · function

```
UE::FInstanceDataTransformSet * FInstanceDataObjectFixupPanel::GetStagedTransformsForStruct(UStruct * ClassOrStruct)
```

AST · строки 433–446

```
435 Вызывает check(ClassOrStruct)
436 Если (TSharedPtr<TMap<FTopLevelAssetPath, UE::FInstanceDataTransformSet>> Transforms = StagedTransforms.Pin())
438   Объявляет — FTopLevelAssetPath Key = ClassOrStruct->GetStructPathName();
439   Если (UE::FInstanceDataTransformSet* Found = Transforms->Find(Key))
441     Возвращает Found
443   Возвращает &Transforms->Add(Key, UE::FInstanceDataTransforms::Get().GetTransformSet(*ClassOrStruct))
445 Возвращает nullptr
```

<a id="sym-251692"></a>

## FInstanceDataObjectFixupPanel::RedirectProperty

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 448 · function

```
void FInstanceDataObjectFixupPanel::RedirectProperty(const FPropertyPath & From,const FPropertyPath & To)
```

AST · строки 448–490

```
450 Объявляет — TArray<UE::FPropertyPathName> FromPathNames = From.ToPropertyPathName();
451 Объявляет — TArray<UE::FPropertyPathName> ToPathNames = To.ToPropertyPathName();
453 Если (FromPathNames.Num() != 1 || ToPathNames.Num() != 1)
455   Вызывает ensureMsgf(false, TEXT("Redirecting into or out of subobjects is not supported yet!"))
456   Завершает вызов без значения
462 Объявляет — const UObject* Owner = UE::FPropertyBagRepository::Get().FindInstanceForDataObject(InstanceDataObject);
463 Объявляет — UStruct* BaseStruct = Owner->GetClass();
464 Объявляет — int32 StructIndex = GetLastSharedStructSegment(FromPathNames[0], ToPathNames[0], BaseStruct);
466 Объявляет — UE::FPropertyPathName SrcPath;
467 Объявляет — UE::FPropertyPathName DstPath;
468 Цикл — for (int32 SegmentIndex = StructIndex + 1; SegmentIndex < FromPathNames[0].GetSegmentCount() || SegmentIndex < ToPathNames[0].GetSegmentCount(); ++SegmentIndex)
470   Если (SegmentIndex < ToPathNames[0].GetSegmentCount())
472     Вызывает DstPath.Push(ToPathNames[0].GetSegment(SegmentIndex))
474   Если (SegmentIndex < FromPathNames[0].GetSegmentCount())
476     Вызывает SrcPath.Push(FromPathNames[0].GetSegment(SegmentIndex))
480 Если (UE::FInstanceDataTransformSet* Transforms = GetStagedTransformsForStruct(BaseStruct))
482   Объявляет — TSharedPtr<FJsonObject> Params = MakeShared<FJsonObject>();
483   Вызывает Params->SetField(TEXT("src"), SrcPath.ToJsonValue())
484   Вызывает Params->SetField(TEXT("dst"), DstPath.ToJsonValue())
485   Вызывает Transforms->Operations.Add({ .OpCode = TEXT("RedirectProperty"), .Params = Params })
487   Объявляет — TObjectPtr<UObject> OwnerObjectPtr = const_cast<UObject*>(Owner);
488   Вызывает UE::FInstanceDataTransforms::Get().ApplyTransformSet(*Transforms, InstanceDataObject, OwnerObjectPtr)
```

<a id="sym-251693"></a>

## FInstanceDataObjectFixupPanel::OnRedirectProperty

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 492 · function

```
void FInstanceDataObjectFixupPanel::OnRedirectProperty(FPropertyPath From,FPropertyPath To)
```

Передаёт управление RedirectProperty с аргументами From, To. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает RedirectProperty(From, To)
```

<a id="sym-251694"></a>

## FInstanceDataObjectFixupPanel::PropertyNeedsRedirect

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 497 · function

```
bool FInstanceDataObjectFixupPanel::PropertyNeedsRedirect(const FPropertyPath & Path) const
```

AST · строки 497–517

```
499 Если (Path.GetLeafMostProperty().Property->HasAnyPropertyFlags(CPF_SkipSerialization))
501   Возвращает false
504 Если (!IsPathOverridden(InstanceDataObject, Path))
506   Возвращает false
509 Объявляет — TArray<UE::FPropertyPathName> PathNames = Path.ToPropertyPathName();
510 Если (PathNames.Num() != 1)
512   Возвращает false
515 Объявляет — const UObject* Owner = UE::FPropertyBagRepository::Get().FindInstanceForDataObject(InstanceDataObject);
516 Возвращает UE::FPropertyBagRepository::Get().RequiresFixup(Owner, PathNames[0])
```

<a id="sym-251695"></a>

## FInstanceDataObjectFixupPanel::MarkForDelete

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 519 · function

```
void FInstanceDataObjectFixupPanel::MarkForDelete(const FPropertyPath & CurrentPath)
```

AST · строки 519–539

```
521 Объявляет — TArray<UE::FPropertyPathName> srcPathNames = CurrentPath.ToPropertyPathName();
523 Если (srcPathNames.Num() != 1)
525   Вызывает ensureMsgf(false, TEXT("out of subobjects is not supported yet!"))
526   Завершает вызов без значения
528 Объявляет — const UObject* Owner = UE::FPropertyBagRepository::Get().FindInstanceForDataObject(InstanceDataObject);
530 Если (UE::FInstanceDataTransformSet* Transforms = GetStagedTransformsForStruct(Owner->GetClass()))
532   Объявляет — TSharedPtr<FJsonObject> Params = MakeShared<FJsonObject>();
533   Вызывает Params->SetField(TEXT("src"), srcPathNames[0].ToJsonValue())
534   Вызывает Transforms->Operations.Add({ .OpCode = TEXT("RemoveProperty"), .Params = Params })
536   Объявляет — TObjectPtr<UObject> OwnerObjectPtr = const_cast<UObject*>(Owner);
537   Вызывает UE::FInstanceDataTransforms::Get().ApplyTransformSet(*Transforms, InstanceDataObject, OwnerObjectPtr)
```

<a id="sym-251696"></a>

## FInstanceDataObjectFixupPanel::OnMarkForDelete

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.cpp, строка 541 · function

```
void FInstanceDataObjectFixupPanel::OnMarkForDelete(FPropertyPath Path)
```

Передаёт управление MarkForDelete с аргументами Path. Сам вызов записан как отдельная инструкция.

AST · строки 541–544

```
543 Вызывает MarkForDelete(Path)
```

<a id="sym-251697"></a>

## FInstanceDataObjectFixupPanel::FInstanceDataObjectFixupPanel

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 30 · prototype

```
FInstanceDataObjectFixupPanel::FInstanceDataObjectFixupPanel(const TObjectPtr<UObject> & InstanceDataObject,EViewFlags ViewFlags,const TWeakPtr<TMap<FTopLevelAssetPath,UE::FInstanceDataTransformSet>> & StagedTransforms)
```

[Разбор связанной реализации](symbols-0252.md#sym-251675)

<a id="sym-251698"></a>

## FInstanceDataObjectFixupPanel::RefreshDetailsView

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 32 · prototype

```
void FInstanceDataObjectFixupPanel::RefreshDetailsView()
```

[Разбор связанной реализации](symbols-0252.md#sym-251677)

<a id="sym-251699"></a>

## FInstanceDataObjectFixupPanel::GenerateDetailsView

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 33 · prototype

```
TSharedPtr<IDetailsView> & FInstanceDataObjectFixupPanel::GenerateDetailsView(bool bScrollbarOnLeft=false)
```

[Разбор связанной реализации](symbols-0252.md#sym-251678)

<a id="sym-251700"></a>

## FInstanceDataObjectFixupPanel::SetDiffAgainstLeft

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 35 · prototype

```
void FInstanceDataObjectFixupPanel::SetDiffAgainstLeft(const TSharedPtr<FAsyncDetailViewDiff> & DiffAgainstLeft)
```

[Разбор связанной реализации](symbols-0252.md#sym-251681)

<a id="sym-251701"></a>

## FInstanceDataObjectFixupPanel::SetDiffAgainstRight

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 36 · prototype

```
void FInstanceDataObjectFixupPanel::SetDiffAgainstRight(const TSharedPtr<FAsyncDetailViewDiff> & DiffAgainstRight)
```

[Разбор связанной реализации](symbols-0252.md#sym-251682)

<a id="sym-251702"></a>

## FInstanceDataObjectFixupPanel::GetDiffAgainstLeft

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 37 · prototype

```
TSharedPtr<FAsyncDetailViewDiff> FInstanceDataObjectFixupPanel::GetDiffAgainstLeft() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251683)

<a id="sym-251703"></a>

## FInstanceDataObjectFixupPanel::GetDiffAgainstRight

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 38 · prototype

```
TSharedPtr<FAsyncDetailViewDiff> FInstanceDataObjectFixupPanel::GetDiffAgainstRight() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251684)

<a id="sym-251704"></a>

## FInstanceDataObjectFixupPanel::AreAllConflictsRedirected

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 40 · prototype

```
bool FInstanceDataObjectFixupPanel::AreAllConflictsRedirected() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251685)

<a id="sym-251705"></a>

## FInstanceDataObjectFixupPanel::MarkForDelete

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 42 · prototype

```
void FInstanceDataObjectFixupPanel::MarkForDelete(const FPropertyPath & Path)
```

[Разбор связанной реализации](symbols-0252.md#sym-251695)

<a id="sym-251706"></a>

## FInstanceDataObjectFixupPanel::OnMarkForDelete

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 44 · prototype

```
void FInstanceDataObjectFixupPanel::OnMarkForDelete(FPropertyPath Path)
```

[Разбор связанной реализации](symbols-0252.md#sym-251696)

Комментарий исходника

```
pass-by-copy version for delegates. Use MarkForDelete when possible
```

<a id="sym-251707"></a>

## FInstanceDataObjectFixupPanel::AutoApplyMarkDeletedActions

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 46 · prototype

```
void FInstanceDataObjectFixupPanel::AutoApplyMarkDeletedActions()
```

[Разбор связанной реализации](symbols-0252.md#sym-251686)

Комментарий исходника

```
mark all conflicted properties for delete (FixupMode only)
```

<a id="sym-251708"></a>

## FInstanceDataObjectFixupPanel::PropertyNeedsRedirect

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 49 · prototype

```
bool FInstanceDataObjectFixupPanel::PropertyNeedsRedirect(const FPropertyPath & Path) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251694)

Комментарий исходника

```
returns true if the provided path is an unknown property that needs to be redirected via IDT
```

<a id="sym-251709"></a>

## FInstanceDataObjectFixupPanel::HasViewFlag

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 51 · prototype

```
bool FInstanceDataObjectFixupPanel::HasViewFlag(EViewFlags Flag)
```

[Разбор связанной реализации](symbols-0252.md#sym-251688)

<a id="sym-251710"></a>

## FInstanceDataObjectFixupPanel::GetStagedTransformsForStruct

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 61 · prototype

```
UE::FInstanceDataTransformSet * FInstanceDataObjectFixupPanel::GetStagedTransformsForStruct(UStruct * ClassOrStruct)
```

[Разбор связанной реализации](symbols-0252.md#sym-251691)

<a id="sym-251711"></a>

## FInstanceDataObjectFixupPanel::RedirectProperty

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 63 · prototype

```
void FInstanceDataObjectFixupPanel::RedirectProperty(const FPropertyPath & From,const FPropertyPath & To)
```

[Разбор связанной реализации](symbols-0252.md#sym-251692)

<a id="sym-251712"></a>

## FInstanceDataObjectFixupPanel::CanConvert

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 65 · prototype

```
bool FInstanceDataObjectFixupPanel::CanConvert(const FPropertyPath & SourcePropertyPath,FProperty * DestinationProperty)
```

[Разбор связанной реализации](symbols-0252.md#sym-251673)

<a id="sym-251713"></a>

## FInstanceDataObjectFixupPanel::OnRedirectProperty

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupPanel.h, строка 68 · prototype

```
void FInstanceDataObjectFixupPanel::OnRedirectProperty(FPropertyPath From,FPropertyPath To)
```

[Разбор связанной реализации](symbols-0252.md#sym-251693)

Комментарий исходника

```
pass-by-copy version for delegates. Use RedirectProperty when possible
```

<a id="sym-251714"></a>

## FInstanceDataObjectFixupSpecification::FInstanceDataObjectFixupSpecification

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 26 · function

```
FInstanceDataObjectFixupSpecification::FInstanceDataObjectFixupSpecification(const TSharedPtr<FInstanceDataObjectFixupPanel> & InLeftPanel,const TSharedPtr<FInstanceDataObjectFixupPanel> & InRightPanel)
```

AST · строки 26–29

```
27 Инициализирует — : LeftPanel(InLeftPanel) , RightPanel(InRightPanel)
29 Пустое тело функции.
```

<a id="sym-251715"></a>

## FInstanceDataObjectFixupSpecification::AreMatching

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 32 · function

```
bool FInstanceDataObjectFixupSpecification::AreMatching(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB) const
```

AST · строки 32–56

```
34 Объявляет — const TSharedPtr<FDetailTreeNode> PinnedTreeNodeA = TreeNodeA.Pin();
35 Объявляет — const TSharedPtr<FDetailTreeNode> PinnedTreeNodeB = TreeNodeB.Pin();
36 Если (!PinnedTreeNodeA || !PinnedTreeNodeB)
38   Возвращает PinnedTreeNodeA == PinnedTreeNodeB
41 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandleA = PinnedTreeNodeA->CreatePropertyHandle();
42 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandleB = PinnedTreeNodeB->CreatePropertyHandle();
43 Если (!PropertyHandleA || !PropertyHandleB)
46   Возвращает PinnedTreeNodeA->GetNodeName() == PinnedTreeNodeB->GetNodeName()
49 Если (PropertyHandleA->IsCategoryHandle() || PropertyHandleB->IsCategoryHandle())
52   Возвращает PropertyHandleA->GetPropertyDisplayName().ToString() == PropertyHandleB->GetPropertyDisplayName().ToString()
55 Возвращает PropertyHandleA->GetProperty() == PropertyHandleB->GetProperty()
```

<a id="sym-251716"></a>

## FInstanceDataObjectFixupSpecification::ShouldMatchByValue

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 58 · function

```
bool FInstanceDataObjectFixupSpecification::ShouldMatchByValue(const TWeakPtr<FDetailTreeNode> & TreeNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-251717"></a>

## FInstanceDataObjectFixupSpecification::ShouldInheritEqualFromChildren

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 63 · function

```
bool FInstanceDataObjectFixupSpecification::ShouldInheritEqualFromChildren(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-251718"></a>

## SInstanceDataObjectFixupTool::Construct

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 73 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SInstanceDataObjectFixupTool::Construct(const FArguments & InArgs)
```

AST · строки 73–86

```
75 Объявляет — const float NoPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.None");
77 Записывает в SelectedClassPath значение InArgs._SelectedClassPath
78 Записывает в StagedTransforms значение InArgs._StagedTransforms
80 Операция — ChildSlot [ SAssignNew(Border, SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(NoPadding) ]
```

<a id="sym-251719"></a>

## SInstanceDataObjectFixupTool::Tick

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 88 · function

```
void SInstanceDataObjectFixupTool::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 88–94

```
90 Если (PanelDiff != nullptr)
92   Вызывает PanelDiff->Tick()
```

<a id="sym-251720"></a>

## SInstanceDataObjectFixupTool::SetDockTab

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 96 · function

```
void SInstanceDataObjectFixupTool::SetDockTab(const TSharedRef<SDockTab> & DockTab)
```

Выполняет присваивание OwningDockTab из DockTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в OwningDockTab значение DockTab
```

<a id="sym-251721"></a>

## SInstanceDataObjectFixupTool::ResetDiff

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 101 · function

```
void SInstanceDataObjectFixupTool::ResetDiff()
```

AST · строки 101–105

```
103 Вызывает Border->SetContent(SNullWidget::NullWidget)
104 Вызывает PanelDiff.Reset()
```

<a id="sym-251722"></a>

## SInstanceDataObjectFixupTool::CreateInstanceDataObjectSnapshot

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 107 · function

```
TObjectPtr<UObject> SInstanceDataObjectFixupTool::CreateInstanceDataObjectSnapshot()
```

AST · строки 107–148

```
109 Объявляет — using namespace UE::DataRecoveryTool::Utils;
110 Объявляет — using namespace UE::DataRecoveryTool::Utils::Snapshot;
113 Объявляет — const TSharedPtr<FTopLevelAssetPath> ClassPath = SelectedClassPath.Pin();
115 Если (!ClassPath)
117   Возвращает nullptr
120 Объявляет — TObjectPtr<UObject> Owner;
122 Если (GetInstanceDataObjectFromSelectedClassPath(*ClassPath, &Owner) == nullptr)
124   Возвращает nullptr
129 Объявляет — UObject* OwnerSnapshot = NewObject<UObject>(GetTransientPackage(), Owner->GetClass(), NAME_None, FlagsToAdd & ~FlagsToRemove);
131 Объявляет — TMap<UObject*, UObject*> ReplacementMap;
132 Вызывает ReplacementMap.Add(Owner, OwnerSnapshot)
134 Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams Params;
136 Записывает в Params.OptionalReplacementMappings значение &ReplacementMap
138 Записывает в Params.bPerformDuplication значение true
139 Записывает в Params.bOnlyHandleDirectSubObjects значение false
140 Записывает в Params.bReplaceInternalReferenceUponRead значение true
142 Вызывает UEngine::CopyPropertiesForUnrelatedObjects(Owner, OwnerSnapshot, Params)
144 Вызывает OwnerSnapshot->ClearFlags(FlagsToRemove)
145 Вызывает OwnerSnapshot->SetFlags(FlagsToAdd)
147 Возвращает UE::FPropertyBagRepository::Get().FindInstanceDataObject(OwnerSnapshot)
```

<a id="sym-251723"></a>

## SInstanceDataObjectFixupTool::MakeDiffViewPanel

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 150 · function

```
TSharedRef<SWidget> SInstanceDataObjectFixupTool::MakeDiffViewPanel()
```

AST · строки 150–237

```
152 Объявляет — const float NoPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.None");
153 Объявляет — const float SmallPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.Small");
154 Объявляет — const float NormalPadding = FDataRecoveryToolStyle::Get().GetFloat("DataRecoveryTool.Padding.Normal");
156 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(NoPadding, SmallPadding) .FillHeight(1.f) [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) + SScrollBox::Slot() [ SAssignNew(Splitter, SDetailsSplitter) .RowHighlightColor_Static(&SInstanceDataObjectFixupTool::GetRowHighlightColor) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(SmallPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(NormalPadding) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ResetChangesOnInstance_Tooltip", "Undo all mappings for this class type")) .OnClicked(this, &SInstanceDataObjectFixupTool::OnResetInstanceDataObjectSnapshot) .IsEnabled_Raw(this, &SInstanceDataObjectFixupTool::CanResetInstanceDataObjectSnapshot) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("GenericCommands.Undo")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(SmallPadding) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ResetChangesOnInstance", "Reset mappings for this class")) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(NormalPadding) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("AutoMarkForDeletion_Tooltip", "Mark remaining conflicts for deletion")) .OnClicked(this, &SInstanceDataObjectFixupTool::OnAutoMarkForDeletion) .IsEnabled_Raw(this, &SInstanceDataObjectFixupTool::CanAutoMarkForDeletion) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(SmallPadding) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AutoMarkForDeletion", "Delete remaining conflicts")) ] ] ] ]
```

<a id="sym-251724"></a>

## SInstanceDataObjectFixupTool::GenerateDetailsViews

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 239 · function

```
void SInstanceDataObjectFixupTool::GenerateDetailsViews()
```

AST · строки 239–306

```
242 Ветка препроцессора — #if USE_SNAPSHOT_INSTANCE
243   Объявляет — UObject* InstanceDataObject = CreateInstanceDataObjectSnapshot();
245   Если (InstanceDataObject == nullptr)
247     Вызывает ResetDiff()
248     Завершает вызов без значения
250   Ветка препроцессора — #else
251     Объявляет — const TSharedPtr<FTopLevelAssetPath> ClassPath = SelectedClassPath.Pin();
253     Если (!ClassPath)
255       Вызывает ResetDiff()
256       Завершает вызов без значения
259     Объявляет — UObject* InstanceDataObject = UE::DataRecoveryTool::Utils::GetInstanceDataObjectFromSelectedClassPath(*ClassPath);
260     Если (!InstanceDataObject)
262       Вызывает ResetDiff()
263       Завершает вызов без значения
267 Объявляет — UObject* Owner = const_cast<UObject*>(UE::FPropertyBagRepository::Get().FindInstanceForDataObject(InstanceDataObject));
268 Вызывает UE::DataRecoveryTool::Utils::ApplyTransforms(StagedTransforms, InstanceDataObject, Owner)
270 Объявляет — constexpr int32 LeftIndex = 0;
271 Объявляет — constexpr int32 RightIndex = 1;
273 Записывает в Panels[LeftIndex] значение MakeShared<FInstanceDataObjectFixupPanel>(InstanceDataObject, FInstanceDataObjectFixupPanel::EViewFlags::DefaultLeftPanel, StagedTransforms)
274 Записывает в Panels[RightIndex] значение MakeShared<FInstanceDataObjectFixupPanel>(InstanceDataObject, FInstanceDataObjectFixupPanel::EViewFlags::DefaultRightPanel, StagedTransforms)
277 Вызывает Panels[LeftIndex]->GenerateDetailsView(true)
278 Вызывает Panels[RightIndex]->GenerateDetailsView(false)
281 Записывает в PanelDiff значение MakeShared<FAsyncDetailViewDiff>( Panels[LeftIndex]->DetailsView.ToSharedRef(), Panels[RightIndex]->DetailsView.ToSharedRef())
283 Вызывает PanelDiff->SetDiffSpecification<FInstanceDataObjectFixupSpecification>(Panels[LeftIndex], Panels[RightIndex])
285 Вызывает SLinkableScrollBar::LinkScrollBars(Panels[LeftIndex]->LinkableScrollBar.ToSharedRef(), Panels[RightIndex]->LinkableScrollBar.ToSharedRef(), TAttribute<TArray<FVector2f>>::CreateRaw(PanelDiff.Get(), &FAsyncDetailViewDiff::GenerateScrollSyncRate))
287 Вызывает Panels[LeftIndex]->SetDiffAgainstRight(PanelDiff)
288 Вызывает Panels[RightIndex]->SetDiffAgainstLeft(PanelDiff)
291 Вызывает Border->SetContent( MakeDiffViewPanel() )
296 Перебор — for (TSharedPtr Panel : Panels)
298   Вызывает Splitter->AddSlot( SDetailsSplitter::Slot() .DetailsView(Panel->DetailsView.ToSharedRef()) .DifferencesWithRightPanel(Panel.Get(), &FInstanceDataObjectFixupPanel::GetDiffAgainstRight) .IsReadonly_Lambda([Panel = Panel.ToWeakPtr()]() { return Panel.IsValid() ? Panel.Pin()->HasViewFlag(FInstanceDataObjectFixupPanel::EViewFlags::ReadonlyValues) : true; }) )
```

<a id="sym-251725"></a>

## SInstanceDataObjectFixupTool::GenerateDetailsViews::__anon389db1fd0102

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 302 · function

```
SInstanceDataObjectFixupTool::GenerateDetailsViews::__anon389db1fd0102()
```

Лямбда AST · строки 302–303

```
302 Захват лямбды — [Panel = Panel.ToWeakPtr()]
302 Возвращает Panel.IsValid() ? Panel.Pin()->HasViewFlag(FInstanceDataObjectFixupPanel::EViewFlags::ReadonlyValues) : true
```

<a id="sym-251726"></a>

## SInstanceDataObjectFixupTool::GetRowHighlightColor

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 310 · function

```
FLinearColor SInstanceDataObjectFixupTool::GetRowHighlightColor(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType> & DiffNode)
```

AST · строки 310–328

```
312 Выбор ветви — switch (DiffNode->DiffResult)
314   Ветка ETreeDiffResult::MissingFromTree1
316     Возвращает FLinearColor(0.f, 1.f, 0.f, .5f)
317   Ветка ETreeDiffResult::MissingFromTree2
319     Возвращает FLinearColor(1.5f, 0.3f, 0.3f, 1.f)
320   Ветка ETreeDiffResult::DifferentValues
321     Возвращает FLinearColor(0.f, 1.f, 1.f, .8f)
322   Ветка ETreeDiffResult::Identical
323     Возвращает FLinearColor()
324   Ветка default
325     Вызывает check(false)
326     Возвращает FLinearColor()
```

<a id="sym-251727"></a>

## SInstanceDataObjectFixupTool::IsResolved

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 330 · function

```
bool SInstanceDataObjectFixupTool::IsResolved() const
```

AST · строки 330–345

```
332 Перебор — for (const TSharedPtr<FInstanceDataObjectFixupPanel>& Panel : Panels)
334   Если (Panel == nullptr)
336     Переходит к следующей итерации — continue;
339   Если (!Panel->AreAllConflictsRedirected())
341     Возвращает false
344 Возвращает true
```

<a id="sym-251728"></a>

## SInstanceDataObjectFixupTool::OnAutoMarkForDeletion

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 347 · function

```
FReply SInstanceDataObjectFixupTool::OnAutoMarkForDeletion() const
```

AST · строки 347–354

```
349 Перебор — for (const TSharedPtr<FInstanceDataObjectFixupPanel>& Panel : Panels)
351   Вызывает Panel->AutoApplyMarkDeletedActions()
353 Возвращает FReply::Handled()
```

<a id="sym-251729"></a>

## SInstanceDataObjectFixupTool::CanAutoMarkForDeletion

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 356 · function

```
bool SInstanceDataObjectFixupTool::CanAutoMarkForDeletion() const
```

AST · строки 356–359

```
358 Возвращает !IsResolved()
```

<a id="sym-251730"></a>

## SInstanceDataObjectFixupTool::OnResetInstanceDataObjectSnapshot

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 361 · function

```
FReply SInstanceDataObjectFixupTool::OnResetInstanceDataObjectSnapshot()
```

AST · строки 361–399

```
363 Объявляет — TSharedPtr<FTopLevelAssetPath> ClassPath = SelectedClassPath.Pin();
364 Если (ClassPath == nullptr)
366   Возвращает FReply::Unhandled()
369 Если (const TSharedPtr Transforms = StagedTransforms.Pin())
371   Перебор — for (const TPair<FTopLevelAssetPath, UE::FInstanceDataTransformSet>& TransformPair : *Transforms)
373     Если (FTopLevelAssetPath TransformPath = TransformPair.Key; UE::DataRecoveryTool::Utils::ContainsPath(*ClassPath, TransformPath))
376       Если (UE::FInstanceDataTransformSet* TransformSet = Transforms->Find(TransformPath))
378         Если (UStruct* LoadedStruct = Cast<UStruct>(StaticLoadObject(UStruct::StaticClass(), nullptr, TransformPath.ToString())))
380           Записывает в *TransformSet значение UE::FInstanceDataTransforms::Get().GetTransformSet(*LoadedStruct)
382         Иначе
384           Возвращает FReply::Unhandled()
387       Иначе
389         Возвращает FReply::Unhandled()
395 Вызывает GenerateDetailsViews()
397 Возвращает FReply::Handled()
```

<a id="sym-251731"></a>

## SInstanceDataObjectFixupTool::CanResetInstanceDataObjectSnapshot

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 401 · function

```
bool SInstanceDataObjectFixupTool::CanResetInstanceDataObjectSnapshot() const
```

AST · строки 401–426

```
403 Объявляет — TSharedPtr<FTopLevelAssetPath> ClassPath = SelectedClassPath.Pin();
404 Если (ClassPath == nullptr)
406   Возвращает false
409 Если (const TSharedPtr Transforms = StagedTransforms.Pin())
411   Перебор — for (const TPair<FTopLevelAssetPath, UE::FInstanceDataTransformSet>& TransformPair : *Transforms)
413     Если (FTopLevelAssetPath TransformPath = TransformPair.Key; UE::DataRecoveryTool::Utils::ContainsPath(*ClassPath, TransformPath))
416       Объявляет — UE::FInstanceDataTransformSet* TransformSet = Transforms->Find(TransformPath);
417       Если (TransformSet && TransformSet->Operations.Num() > 0)
419         Возвращает true
425 Возвращает false
```

<a id="sym-251732"></a>

## SInstanceDataObjectFixupTool::GetSelectedStagedTransforms

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupTool.cpp, строка 428 · function

```
UE::FInstanceDataTransformSet * SInstanceDataObjectFixupTool::GetSelectedStagedTransforms() const
```

AST · строки 428–441

```
430 Если (const TSharedPtr<FTopLevelAssetPath> SelectedPath = SelectedClassPath.Pin())
432   Если (const TSharedPtr<TMap<FTopLevelAssetPath, UE::FInstanceDataTransformSet>>& Transforms = StagedTransforms.Pin())
434     Если (UE::FInstanceDataTransformSet* Found = Transforms->Find(*SelectedPath))
436       Возвращает Found
440 Возвращает nullptr
```

<a id="sym-251733"></a>

## FInstanceDataObjectFixupToolModule::StartupModule

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolModule.cpp, строка 17 · function

```
void FInstanceDataObjectFixupToolModule::StartupModule()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-251734"></a>

## FInstanceDataObjectFixupToolModule::RegisterTabSpawners

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolModule.cpp, строка 23 · function

```
void FInstanceDataObjectFixupToolModule::RegisterTabSpawners(const TOptional<FTopLevelAssetPath> & ClassPath) const
```

AST · строки 23–35

```
25 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( DataRecoveryToolDialogName, FOnSpawnTab::CreateLambda([this, ClassPath](const FSpawnTabArgs& Args) { return CreateDataRecoveryToolTab(ClassPath); })) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetDisplayName(LOCTEXT("DataRecoveryTool_DisplayName", "Data Recovery Tool")) .SetTooltipText(LOCTEXT("DataRecoveryTool_DisplayNameToolTip", "Opens the Data recovery Tool")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert"))
```

<a id="sym-251735"></a>

## FInstanceDataObjectFixupToolModule::RegisterTabSpawners::__anonf5c24c430102

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolModule.cpp, строка 28 · function

```
FInstanceDataObjectFixupToolModule::RegisterTabSpawners::__anonf5c24c430102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [this, ClassPath]
29 Возвращает CreateDataRecoveryToolTab(ClassPath)
```

<a id="sym-251736"></a>

## FInstanceDataObjectFixupToolModule::UnregisterTabSpawners

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolModule.cpp, строка 37 · function

```
void FInstanceDataObjectFixupToolModule::UnregisterTabSpawners() const
```

AST · строки 37–43

```
39 Если (FSlateApplication::IsInitialized())
41   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DataRecoveryToolDialogName)
```

<a id="sym-251737"></a>

## FInstanceDataObjectFixupToolModule::ShutdownModule

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolModule.cpp, строка 45 · function

```
void FInstanceDataObjectFixupToolModule::ShutdownModule()
```

Передаёт управление UnregisterTabSpawners без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает UnregisterTabSpawners()
```

<a id="sym-251738"></a>

## FInstanceDataObjectFixupToolModule::CreateDataRecoveryToolTab

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolModule.cpp, строка 50 · function

```
TSharedRef<SDockTab> FInstanceDataObjectFixupToolModule::CreateDataRecoveryToolTab(const TOptional<FTopLevelAssetPath> & ClassPath) const
```

AST · строки 50–64

```
52 Объявляет — const TSharedRef<SDataRecoveryTool> DataRecoveryTool = SNew(SDataRecoveryTool) .SelectedClassPath(ClassPath);
55 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ DataRecoveryTool ];
61 Вызывает DataRecoveryTool->SetDockTab(DockTab)
63 Возвращает DockTab
```

<a id="sym-251739"></a>

## FInstanceDataObjectFixupToolModule::IsDataRecoveryToolEnabled

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolModule.cpp, строка 66 · function

```
bool FInstanceDataObjectFixupToolModule::IsDataRecoveryToolEnabled() const
```

AST · строки 66–74

```
68 Если (const IConsoleVariable* CVarEnableDataRecoveryTool = IConsoleManager::Get().FindConsoleVariable(TEXT("IDO.EnableDataRecoveryTool")))
70   Возвращает CVarEnableDataRecoveryTool->GetBool()
73 Возвращает false
```

<a id="sym-251740"></a>

## FInstanceDataObjectFixupToolModule::CreateDataRecoveryToolDialog

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolModule.cpp, строка 76 · function

```
void FInstanceDataObjectFixupToolModule::CreateDataRecoveryToolDialog(const TOptional<FTopLevelAssetPath> & ClassPath) const
```

AST · строки 76–89

```
78 Если (!IsDataRecoveryToolEnabled())
80   Завершает вызов без значения
83 Вызывает RegisterTabSpawners(ClassPath)
85 Если (const TSharedPtr<SDockTab> DockTab = FGlobalTabmanager::Get()->TryInvokeTab(DataRecoveryToolDialogName))
87   Вызывает DockTab->DrawAttention()
```

<a id="sym-251741"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::RegisterQueries

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.cpp, строка 21 · function

```
void UInstanceDataObjectFixupToolTedsQueryFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 21–50

```
23 Объявляет — using namespace UE::Editor::DataStorage::Queries;
25 Вызывает DataStorage.RegisterQuery( Select( TEXT("Add fix-up tool to serialization placeholder alerts"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)), [](IQueryContext& Context, RowHandle Row) { static FName AlertName("PlaceholderAlert"); Alerts::UpdateAlertAction(Context, Row, AlertName, ShowFixUpToolForPlaceholders); }) .Where() .All<FTypedElementSyncFromWorldTag, FTypedElementUObjectColumn, FTypedElementPropertyBagPlaceholderTag>() .Compile())
38 Вызывает DataStorage.RegisterQuery( Select( TEXT("Add fix-up tool to serialization loose property alerts"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)), [](IQueryContext& Context, RowHandle Row) { static FName AlertName = FName("EntityLoosePropertiesErrorAlert"); Alerts::UpdateAlertAction(Context, Row, AlertName, ShowFixUpToolForLooseProperties); }) .Where() .All<FTypedElementSyncFromWorldTag, FTypedElementUObjectColumn, FTypedElementLoosePropertyTag>() .Compile())
```

<a id="sym-251742"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::RegisterQueries::__anon6a1baf2b0102

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.cpp, строка 30 · function

```
UInstanceDataObjectFixupToolTedsQueryFactory::RegisterQueries::__anon6a1baf2b0102(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — []
31 Объявляет — static FName AlertName("PlaceholderAlert");
32 Вызывает Alerts::UpdateAlertAction(Context, Row, AlertName, ShowFixUpToolForPlaceholders)
```

<a id="sym-251743"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::RegisterQueries::__anon6a1baf2b0202

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.cpp, строка 43 · function

```
UInstanceDataObjectFixupToolTedsQueryFactory::RegisterQueries::__anon6a1baf2b0202(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — []
44 Объявляет — static FName AlertName = FName("EntityLoosePropertiesErrorAlert");
45 Вызывает Alerts::UpdateAlertAction(Context, Row, AlertName, ShowFixUpToolForLooseProperties)
```

<a id="sym-251744"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpToolForPlaceholders

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.cpp, строка 52 · function

```
void UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpToolForPlaceholders(UE::Editor::DataStorage::RowHandle Row)
```

AST · строки 52–58

```
54 Объявляет — FNotificationInfo Info(LOCTEXT("PlaceholderResolutionSuggestion", "Please fix your Verse code and/or rename the Verse class back to the original name."));
56 Записывает в Info.ExpireDuration значение 4.0f
57 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-251745"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpToolForLooseProperties

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.cpp, строка 60 · function

```
void UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpToolForLooseProperties(UE::Editor::DataStorage::RowHandle Row)
```

Передаёт управление ShowFixUpTool с аргументами Row, true. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает ShowFixUpTool(Row, true)
```

<a id="sym-251746"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpTool

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.cpp, строка 65 · function

```
void UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpTool(UE::Editor::DataStorage::RowHandle Row,bool bRecurseIntoObject)
```

AST · строки 65–96

```
67 Объявляет — using namespace UE::Editor::DataStorage;
68 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
69 Если (FTypedElementUObjectColumn* ObjectColumn = DataStorage->GetColumn<FTypedElementUObjectColumn>(Row))
71   Если (bRecurseIntoObject)
73     Объявляет — UObject* Owner = ObjectColumn->Object.Get();
74     Объявляет — TOptional<FTopLevelAssetPath> ClassPath;
76     Вызывает UE::FPropertyBagRepository::Get().FindNestedInstanceDataObject(Owner, true, [Owner, &ClassPath](UObject* NestedObject) { ClassPath = Owner->GetClass()->GetClassPathName(); })
83     Вызывает FInstanceDataObjectFixupToolModule::Get().CreateDataRecoveryToolDialog(ClassPath)
86   Иначе
88     Объявляет — UObject* Owner = ObjectColumn->Object.Get();
89     Если (TObjectPtr<UObject> InstanceDataObject = UE::FPropertyBagRepository::Get().FindInstanceDataObject(Owner))
91       Объявляет — FTopLevelAssetPath ClassPath = Owner->GetClass()->GetClassPathName();
92       Вызывает FInstanceDataObjectFixupToolModule::Get().CreateDataRecoveryToolDialog(ClassPath)
```

<a id="sym-251747"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpTool::__anon6a1baf2b0302

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.cpp, строка 78 · function

```
UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpTool::__anon6a1baf2b0302(UObject* NestedObject)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [Owner, &ClassPath]
79 Записывает в ClassPath значение Owner->GetClass()->GetClassPathName()
```

<a id="sym-251748"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::~UInstanceDataObjectFixupToolTedsQueryFactory

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.h, строка 17 · prototype

```
UInstanceDataObjectFixupToolTedsQueryFactory::~UInstanceDataObjectFixupToolTedsQueryFactory()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-251749"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::RegisterQueries

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.h, строка 19 · prototype

```
void UInstanceDataObjectFixupToolTedsQueryFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0252.md#sym-251741)

<a id="sym-251750"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpToolForPlaceholders

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.h, строка 22 · prototype

```
void UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpToolForPlaceholders(UE::Editor::DataStorage::RowHandle Row)
```

[Разбор связанной реализации](symbols-0252.md#sym-251744)

<a id="sym-251751"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpToolForLooseProperties

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.h, строка 23 · prototype

```
void UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpToolForLooseProperties(UE::Editor::DataStorage::RowHandle Row)
```

[Разбор связанной реализации](symbols-0252.md#sym-251745)

<a id="sym-251752"></a>

## UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpTool

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Private/InstanceDataObjectFixupToolTedsQueries.h, строка 24 · prototype

```
void UInstanceDataObjectFixupToolTedsQueryFactory::ShowFixUpTool(UE::Editor::DataStorage::RowHandle Row,bool bRecurseIntoObject)
```

[Разбор связанной реализации](symbols-0252.md#sym-251746)

<a id="sym-251753"></a>

## SDataRecoveryTool::SLATE_BEGIN_ARGS

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 33 · function

```
SDataRecoveryTool::SLATE_BEGIN_ARGS(SDataRecoveryTool)
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-251754"></a>

## SDataRecoveryTool::SLATE_ARGUMENT

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 35 · prototype

```
SDataRecoveryTool::SLATE_ARGUMENT(TOptional<FTopLevelAssetPath>,SelectedClassPath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-251755"></a>

## SDataRecoveryTool::Tick

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 40 · prototype

```
UE_API void SDataRecoveryTool::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0252.md#sym-251628)

<a id="sym-251756"></a>

## SDataRecoveryTool::SetDockTab

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 42 · prototype

```
UE_API void SDataRecoveryTool::SetDockTab(const TSharedRef<SDockTab> & DockTab)
```

[Разбор связанной реализации](symbols-0252.md#sym-251629)

<a id="sym-251757"></a>

## SDataRecoveryTool::MakeTopBar

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 46 · prototype

```
UE_API TSharedRef<SWidget> SDataRecoveryTool::MakeTopBar()
```

[Разбор связанной реализации](symbols-0252.md#sym-251617)

<a id="sym-251758"></a>

## SDataRecoveryTool::MakePanel

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 48 · prototype

```
UE_API TSharedRef<SWidget> SDataRecoveryTool::MakePanel(const FText & InTitle,const TSharedRef<SWidget> & InContent,const TOptional<FOnGetContent> & InMenuContent=TOptional<FOnGetContent>{})
```

[Разбор связанной реализации](symbols-0252.md#sym-251623)

<a id="sym-251759"></a>

## SDataRecoveryTool::MakeClassesPanel

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 51 · prototype

```
UE_API TSharedRef<SWidget> SDataRecoveryTool::MakeClassesPanel()
```

[Разбор связанной реализации](symbols-0252.md#sym-251618)

<a id="sym-251760"></a>

## SDataRecoveryTool::MakeTEDSTableViewer

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 52 · prototype

```
UE_API TSharedRef<SWidget> SDataRecoveryTool::MakeTEDSTableViewer()
```

[Разбор связанной реализации](symbols-0252.md#sym-251627)

<a id="sym-251761"></a>

## SDataRecoveryTool::OnListSelectionChanged

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 53 · prototype

```
UE_API void SDataRecoveryTool::OnListSelectionChanged(UE::Editor::DataStorage::RowHandle RowItem,ESelectInfo::Type Info)
```

[Разбор связанной реализации](symbols-0252.md#sym-251624)

<a id="sym-251762"></a>

## SDataRecoveryTool::SetSelectedClass

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 55 · prototype

```
void SDataRecoveryTool::SetSelectedClass()
```

[Разбор связанной реализации](symbols-0252.md#sym-251625)

<a id="sym-251763"></a>

## SDataRecoveryTool::MakeRightPanel

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 57 · prototype

```
UE_API TSharedRef<SWidget> SDataRecoveryTool::MakeRightPanel()
```

[Разбор связанной реализации](symbols-0252.md#sym-251619)

<a id="sym-251764"></a>

## SDataRecoveryTool::MakeDiffSection

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 59 · prototype

```
UE_API TSharedRef<SWidget> SDataRecoveryTool::MakeDiffSection()
```

[Разбор связанной реализации](symbols-0252.md#sym-251620)

<a id="sym-251765"></a>

## SDataRecoveryTool::OnApplyClicked

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 61 · prototype

```
FReply SDataRecoveryTool::OnApplyClicked() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251621)

<a id="sym-251766"></a>

## SDataRecoveryTool::OnSaveAndApplyClicked

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/DataRecoveryTool.h, строка 62 · prototype

```
FReply SDataRecoveryTool::OnSaveAndApplyClicked() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251622)

<a id="sym-251767"></a>

## SInstanceDataObjectFixupTool::SLATE_BEGIN_ARGS

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 31 · function

```
SInstanceDataObjectFixupTool::SLATE_BEGIN_ARGS(SInstanceDataObjectFixupTool)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-251768"></a>

## SInstanceDataObjectFixupTool::SLATE_ARGUMENT

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 33 · prototype

```
SInstanceDataObjectFixupTool::SLATE_ARGUMENT(TWeakPtr<FTopLevelAssetPath>,SelectedClassPath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-251769"></a>

## SInstanceDataObjectFixupTool::Tick

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 40 · prototype

```
UE_API void SInstanceDataObjectFixupTool::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0252.md#sym-251719)

<a id="sym-251770"></a>

## SInstanceDataObjectFixupTool::SetDockTab

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 42 · prototype

```
UE_API void SInstanceDataObjectFixupTool::SetDockTab(const TSharedRef<SDockTab> & DockTab)
```

[Разбор связанной реализации](symbols-0252.md#sym-251720)

<a id="sym-251771"></a>

## SInstanceDataObjectFixupTool::GenerateDetailsViews

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 43 · prototype

```
UE_API void SInstanceDataObjectFixupTool::GenerateDetailsViews()
```

[Разбор связанной реализации](symbols-0252.md#sym-251724)

<a id="sym-251772"></a>

## SInstanceDataObjectFixupTool::GetRowHighlightColor

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 44 · prototype

```
UE_API FLinearColor SInstanceDataObjectFixupTool::GetRowHighlightColor(const TUniquePtr<FAsyncDetailViewDiff::DiffNodeType> & DiffNode)
```

[Разбор связанной реализации](symbols-0252.md#sym-251726)

<a id="sym-251773"></a>

## SInstanceDataObjectFixupTool::IsResolved

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 45 · prototype

```
UE_API bool SInstanceDataObjectFixupTool::IsResolved() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251727)

<a id="sym-251774"></a>

## SInstanceDataObjectFixupTool::ResetDiff

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 48 · prototype

```
void SInstanceDataObjectFixupTool::ResetDiff()
```

[Разбор связанной реализации](symbols-0252.md#sym-251721)

<a id="sym-251775"></a>

## SInstanceDataObjectFixupTool::CreateInstanceDataObjectSnapshot

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 49 · prototype

```
TObjectPtr<UObject> SInstanceDataObjectFixupTool::CreateInstanceDataObjectSnapshot()
```

[Разбор связанной реализации](symbols-0252.md#sym-251722)

<a id="sym-251776"></a>

## SInstanceDataObjectFixupTool::OnAutoMarkForDeletion

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 51 · prototype

```
FReply SInstanceDataObjectFixupTool::OnAutoMarkForDeletion() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251728)

<a id="sym-251777"></a>

## SInstanceDataObjectFixupTool::CanAutoMarkForDeletion

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 52 · prototype

```
bool SInstanceDataObjectFixupTool::CanAutoMarkForDeletion() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251729)

<a id="sym-251778"></a>

## SInstanceDataObjectFixupTool::MakeDiffViewPanel

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 54 · prototype

```
TSharedRef<SWidget> SInstanceDataObjectFixupTool::MakeDiffViewPanel()
```

[Разбор связанной реализации](symbols-0252.md#sym-251723)

<a id="sym-251779"></a>

## SInstanceDataObjectFixupTool::OnResetInstanceDataObjectSnapshot

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 56 · prototype

```
FReply SInstanceDataObjectFixupTool::OnResetInstanceDataObjectSnapshot()
```

[Разбор связанной реализации](symbols-0252.md#sym-251730)

<a id="sym-251780"></a>

## SInstanceDataObjectFixupTool::CanResetInstanceDataObjectSnapshot

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 57 · prototype

```
bool SInstanceDataObjectFixupTool::CanResetInstanceDataObjectSnapshot() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251731)

<a id="sym-251781"></a>

## SInstanceDataObjectFixupTool::GetSelectedStagedTransforms

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupTool.h, строка 59 · prototype

```
UE::FInstanceDataTransformSet * SInstanceDataObjectFixupTool::GetSelectedStagedTransforms() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251732)

<a id="sym-251782"></a>

## FInstanceDataObjectFixupToolModule::StartupModule

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupToolModule.h, строка 12 · prototype

```
UE_API void FInstanceDataObjectFixupToolModule::StartupModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251733)

<a id="sym-251783"></a>

## FInstanceDataObjectFixupToolModule::ShutdownModule

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupToolModule.h, строка 13 · prototype

```
UE_API void FInstanceDataObjectFixupToolModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251737)

<a id="sym-251784"></a>

## FInstanceDataObjectFixupToolModule::Get

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupToolModule.h, строка 15 · function

```
FInstanceDataObjectFixupToolModule & FInstanceDataObjectFixupToolModule::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает FModuleManager::LoadModuleChecked<FInstanceDataObjectFixupToolModule>("InstanceDataObjectFixupTool")
```

<a id="sym-251785"></a>

## FInstanceDataObjectFixupToolModule::CreateDataRecoveryToolDialog

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupToolModule.h, строка 20 · prototype

```
UE_API void FInstanceDataObjectFixupToolModule::CreateDataRecoveryToolDialog(const TOptional<FTopLevelAssetPath> & ClassPath) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251740)

<a id="sym-251786"></a>

## FInstanceDataObjectFixupToolModule::RegisterTabSpawners

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupToolModule.h, строка 22 · prototype

```
UE_API void FInstanceDataObjectFixupToolModule::RegisterTabSpawners(const TOptional<FTopLevelAssetPath> & ClassPath={}) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251734)

<a id="sym-251787"></a>

## FInstanceDataObjectFixupToolModule::UnregisterTabSpawners

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupToolModule.h, строка 23 · prototype

```
UE_API void FInstanceDataObjectFixupToolModule::UnregisterTabSpawners() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251736)

<a id="sym-251788"></a>

## FInstanceDataObjectFixupToolModule::CreateDataRecoveryToolTab

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupToolModule.h, строка 26 · prototype

```
TSharedRef<SDockTab> FInstanceDataObjectFixupToolModule::CreateDataRecoveryToolTab(const TOptional<FTopLevelAssetPath> & ClassPath={}) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251738)

<a id="sym-251789"></a>

## FInstanceDataObjectFixupToolModule::IsDataRecoveryToolEnabled

Plugins/Experimental/InstanceDataObjectFixupTool/Source/Public/InstanceDataObjectFixupToolModule.h, строка 28 · prototype

```
bool FInstanceDataObjectFixupToolModule::IsDataRecoveryToolEnabled() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251739)

<a id="sym-251790"></a>

## UInteractableInterfaceLibrary::GetInteractableTargetsFromActor

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractableInterfaceLibrary.cpp, строка 15 · function

```
void UInteractableInterfaceLibrary::GetInteractableTargetsFromActor(AActor * Actor,TArray<TScriptInterface<IInteractionTarget>> & OutInteractionTargets)
```

AST · строки 15–32

```
17 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInteractableInterfaceLibrary::GetInteractableTargetsFromActor)
20 Объявляет — const TScriptInterface<IInteractionTarget> InteractableActor(Actor);
21 Если (InteractableActor)
23   Вызывает OutInteractionTargets.Add(InteractableActor)
27 Объявляет — TArray<UActorComponent*> InteractableComponents = Actor ? Actor->GetComponentsByInterface(UInteractionTarget::StaticClass()) : TArray<UActorComponent*>();
28 Перебор — for (UActorComponent* InteractableComponent : InteractableComponents)
30   Вызывает OutInteractionTargets.Add(TScriptInterface<IInteractionTarget>(InteractableComponent))
```

<a id="sym-251791"></a>

## UInteractableInterfaceLibrary::AppendTargetConfiguration

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractableInterfaceLibrary.cpp, строка 34 · function

```
void UInteractableInterfaceLibrary::AppendTargetConfiguration(TScriptInterface<IInteractionTarget> Target,const FInteractionContext & Context,FInteractionQueryResults & OutResults)
```

AST · строки 34–43

```
36 Если (!Target)
38   Вызывает UE_LOGF(LogInteractions, Error, "[%s] Invalid target! Exiting.", __func__)
39   Завершает вызов без значения
42 Вызывает Target->AppendTargetConfiguration(Context, OutResults)
```

<a id="sym-251792"></a>

## UInteractableInterfaceLibrary::BeginInteractionOnTarget

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractableInterfaceLibrary.cpp, строка 45 · function

```
void UInteractableInterfaceLibrary::BeginInteractionOnTarget(TScriptInterface<IInteractionTarget> Target,const FInteractionContext & Context)
```

AST · строки 45–54

```
47 Если (!Target)
49   Вызывает UE_LOGF(LogInteractions, Error, "[%s] Invalid target! Exiting.", __func__)
50   Завершает вызов без значения
53 Вызывает Target->BeginInteraction(Context)
```

<a id="sym-251793"></a>

## UInteractableInterfaceLibrary::ResetQueryResults

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractableInterfaceLibrary.cpp, строка 56 · function

```
void UInteractableInterfaceLibrary::ResetQueryResults(FInteractionQueryResults & ToReset)
```

Передаёт управление ToReset.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает ToReset.Reset()
```

<a id="sym-251794"></a>

## UInteractableInterfaceLibrary::AppendInteractableTargetsFromOverlapResults

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractableInterfaceLibrary.cpp, строка 61 · function

```
void UInteractableInterfaceLibrary::AppendInteractableTargetsFromOverlapResults(const TArray<FOverlapResult> & OverlapResults,TArray<TScriptInterface<IInteractionTarget>> & OutInteractableTargets)
```

AST · строки 61–79

```
63 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInteractableInterfaceLibrary::AppendInteractableTargetsFromOverlapResults)
65 Перебор — for (const FOverlapResult& Overlap : OverlapResults)
67   Объявляет — const TScriptInterface<IInteractionTarget> InteractableActor(Overlap.GetActor());
68   Если (InteractableActor)
70     Вызывает OutInteractableTargets.AddUnique(InteractableActor)
73   Объявляет — const TScriptInterface<IInteractionTarget> InteractableComponent(Overlap.GetComponent());
74   Если (InteractableComponent)
76     Вызывает OutInteractableTargets.AddUnique(InteractableComponent)
```

<a id="sym-251795"></a>

## UInteractableInterfaceLibrary::AppendInteractableTargetsFromHitResult

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractableInterfaceLibrary.cpp, строка 81 · function

```
void UInteractableInterfaceLibrary::AppendInteractableTargetsFromHitResult(const FHitResult & HitResult,TArray<TScriptInterface<IInteractionTarget>> & OutInteractableTargets)
```

AST · строки 81–96

```
83 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInteractableInterfaceLibrary::AppendInteractableTargetsFromHitResult)
85 Объявляет — TScriptInterface<IInteractionTarget> InteractableActor(HitResult.GetActor());
86 Если (InteractableActor)
88   Вызывает OutInteractableTargets.AddUnique(InteractableActor)
91 Объявляет — TScriptInterface<IInteractionTarget> InteractableComponent(HitResult.GetComponent());
92 Если (InteractableComponent)
94   Вызывает OutInteractableTargets.AddUnique(InteractableComponent)
```

<a id="sym-251796"></a>

## UInteractableInterfaceLibrary::GetActorFromInteractableTarget

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractableInterfaceLibrary.cpp, строка 98 · function

```
AActor * UInteractableInterfaceLibrary::GetActorFromInteractableTarget(const TScriptInterface<IInteractionTarget> InteractableTarget)
```

AST · строки 98–117

```
100 Если (UObject* Object = InteractableTarget.GetObject())
102   Если (AActor* Actor = Cast<AActor>(Object))
104     Возвращает Actor
106   Иначе
106     Если (UActorComponent* ActorComponent = Cast<UActorComponent>(Object))
108       Возвращает ActorComponent->GetOwner()
110     Иначе
112       Вызывает unimplemented()
116 Возвращает nullptr
```

<a id="sym-251797"></a>

## UInteractionInstigatorComponent::UInteractionInstigatorComponent

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionInstigatorComponent.cpp, строка 9 · function

```
UInteractionInstigatorComponent::UInteractionInstigatorComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-251798"></a>

## UInteractionInstigatorComponent::AttemptToBeginInteractions

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionInstigatorComponent.cpp, строка 15 · function

```
void UInteractionInstigatorComponent::AttemptToBeginInteractions(const TArray<TScriptInterface<IInteractionTarget>> & TargetsToInteractWith)
```

Передаёт управление OnAttemptToBeginInteractions с аргументами TargetsToInteractWith. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает OnAttemptToBeginInteractions(TargetsToInteractWith)
```

<a id="sym-251799"></a>

## UInteractionInstigatorComponent::OnAttemptToBeginInteractions

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionInstigatorComponent.cpp, строка 20 · function

```
void UInteractionInstigatorComponent::OnAttemptToBeginInteractions(const TArray<TScriptInterface<IInteractionTarget>> & TargetsToInteractWith)
```

AST · строки 20–47

```
22 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInteractionInstigatorComponent::OnAttemptToBeginInteractions)
24 Вызывает UE_LOGF(LogInteractions, Log, "[%s] %ls is attempting to being interaction with targets...", __func__, *GetNameSafe(this))
26 Объявляет — FInteractionContextData ContextData = {};
27 Записывает в ContextData.Instigator значение this
30 Объявляет — FInteractionContext Context = {};
35 Записывает в Context.ContextData значение InteractionContextData
42 Перебор — for (const TScriptInterface<IInteractionTarget>& Target : TargetsToInteractWith)
44   Записывает в Context.Target значение Target
45   Вызывает Target->BeginInteraction(Context)
```

<a id="sym-251800"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionInterfaceLogs.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogInteractions)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-251801"></a>

## FInteractionInterfaceModule::Get

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionInterfaceModule.cpp, строка 7 · function

```
FInteractionInterfaceModule & FInteractionInterfaceModule::Get()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FInteractionInterfaceModule& Singleton = FModuleManager::LoadModuleChecked<FInteractionInterfaceModule>("InteractionInterface");
10 Возвращает Singleton
```

<a id="sym-251802"></a>

## FInteractionInterfaceModule::IsAvailable

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionInterfaceModule.cpp, строка 13 · function

```
bool FInteractionInterfaceModule::IsAvailable()
```

AST · строки 13–16

```
15 Возвращает FModuleManager::Get().IsModuleLoaded("InteractionInterface")
```

<a id="sym-251803"></a>

## FInteractionInterfaceModule::Get

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionInterfaceModule.h, строка 17 · prototype

```
FInteractionInterfaceModule & FInteractionInterfaceModule::Get()
```

[Разбор связанной реализации](symbols-0252.md#sym-251801)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-251804"></a>

## FInteractionInterfaceModule::IsAvailable

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionInterfaceModule.h, строка 24 · prototype

```
bool FInteractionInterfaceModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0252.md#sym-251802)

Комментарий исходника

```
Checks to see if this module is loaded and ready.  It is only valid to call Get() if IsAvailable() returns true.

@return True if the module is loaded and ready to use
```

<a id="sym-251805"></a>

## UInteractionTargetComponent::UInteractionTargetComponent

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTargetComponent.cpp, строка 7 · function

```
UInteractionTargetComponent::UInteractionTargetComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-251806"></a>

## UInteractionTargetComponent::BP_AppendTargetConfiguration

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTargetComponent.cpp, строка 13 · function

```
void UInteractionTargetComponent::BP_AppendTargetConfiguration(const FInteractionContext & Context,FInteractionQueryResults & OutResults) const
```

Передаёт управление AppendTargetConfiguration с аргументами Context, OutResults. Сам вызов записан как отдельная инструкция.

AST · строки 13–17

```
16 Вызывает AppendTargetConfiguration(Context, OutResults)
```

<a id="sym-251807"></a>

## UInteractionTargetComponent::BP_BeginInteraction

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTargetComponent.cpp, строка 19 · function

```
void UInteractionTargetComponent::BP_BeginInteraction(const FInteractionContext & Context)
```

Передаёт управление BeginInteraction с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает BeginInteraction(Context)
```

<a id="sym-251808"></a>

## UInteractionTargetComponent::AppendTargetConfiguration

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTargetComponent.cpp, строка 25 · function

```
void UInteractionTargetComponent::AppendTargetConfiguration(const FInteractionContext & QueryContext,FInteractionQueryResults & OutResults) const
```

AST · строки 25–31

```
27 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInteractionTargetComponent::AppendTargetConfiguration)
30 Вызывает OutResults.AvailableInteractions.Append(TargetConfigs)
```

<a id="sym-251809"></a>

## UInteractionTargetComponent::BeginInteraction

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTargetComponent.cpp, строка 33 · function

```
void UInteractionTargetComponent::BeginInteraction(const FInteractionContext & Context)
```

AST · строки 33–41

```
35 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInteractionTargetComponent::BeginInteraction)
37 Вызывает UE_LOGF(LogInteractions, Log, "[%s] Native C++ impl of begin interaction on this target %ls", __func__, *GetNameSafe(this))
40 Вызывает OnBeginInteractionCallback.Broadcast(Context)
```

<a id="sym-251810"></a>

## UAbilityTask_GrantNearbyInteractionData::GrantAbilitiesForNearbyInteractionData

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 21 · function

```
UAbilityTask_GrantNearbyInteractionData * UAbilityTask_GrantNearbyInteractionData::GrantAbilitiesForNearbyInteractionData(UGameplayAbility * OwningAbility,ECollisionChannel TraceChannel,float InteractionScanRange,float InteractionScanRate)
```

AST · строки 21–33

```
27 Объявляет — UAbilityTask_GrantNearbyInteractionData* MyObj = NewAbilityTask<UAbilityTask_GrantNearbyInteractionData>(OwningAbility);
28 Записывает в MyObj->InteractionScanRange значение InteractionScanRange
29 Записывает в MyObj->InteractionScanRate значение InteractionScanRate
30 Записывает в MyObj->InteractionTraceChannel значение TraceChannel
32 Возвращает MyObj
```

<a id="sym-251811"></a>

## UAbilityTask_GrantNearbyInteractionData::Activate

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 35 · function

```
void UAbilityTask_GrantNearbyInteractionData::Activate()
```

AST · строки 35–53

```
38 Вызывает SetWaitingOnAvatar()
40 Объявляет — UWorld* World = GetWorld();
41 Если (!ensure(World))
43   Завершает вызов без значения
47 Вызывает World->GetTimerManager().SetTimer( QueryTimerHandle, this, &UAbilityTask_GrantNearbyInteractionData::QueryNearbyInteractables, InteractionScanRate, /* bLoop= */ true)
```

<a id="sym-251812"></a>

## UAbilityTask_GrantNearbyInteractionData::OnDestroy

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 55 · function

```
void UAbilityTask_GrantNearbyInteractionData::OnDestroy(bool AbilityEnded)
```

AST · строки 55–64

```
58 Если (UWorld* World = GetWorld())
60   Вызывает World->GetTimerManager().ClearTimer(QueryTimerHandle)
63 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-251813"></a>

## UAbilityTask_GrantNearbyInteractionData::QueryNearbyInteractables

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 66 · function

```
void UAbilityTask_GrantNearbyInteractionData::QueryNearbyInteractables()
```

AST с фрагментами · строки 66–120

```
68 Объявляет — UWorld* World = GetWorld();
69 Объявляет — AActor* ActorOwner = GetAvatarActor();
71 Если (!World || !ActorOwner)
73   Завершает вызов без значения
82 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(UAbilityTask_GrantNearbyInteractionData), false);
85 Вызывает Params.AddIgnoredActor(ActorOwner)
87 Объявляет — TArray<FOverlapResult> OverlapResults;
89 Вызывает World->OverlapMultiByChannel( OUT OverlapResults, ActorOwner->GetActorLocation(), FQuat::Identity, InteractionTraceChannel, FCollisionShape::MakeSphere(InteractionScanRange), Params)
97 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
98   Вызывает DrawDebugSphere(World, ActorOwner->GetActorLocation(), InteractionScanRange, 10, FColor::Green, false, InteractionScanRate)
101 Если (OverlapResults.IsEmpty())
103   Завершает вызов без значения
107 Объявляет — TArray<TScriptInterface<IInteractionTarget>> InteractableTargets;
108 Фрагмент с неоднозначным синтаксисом — UInteractableInterfaceLibrary::AppendInteractableTargetsFromOverlapResults(OverlapResults, OUT InteractableTargets)
108 Операция — ;
115 Если (InteractableTargets != CurrentAvailableTargets)
117   Записывает в CurrentAvailableTargets значение InteractableTargets
118   Вызывает OnAvailableInteractionTargetsChanged.Broadcast(InteractableTargets)
```

<a id="sym-251814"></a>

## UGameplayAbility_Interact::UGameplayAbility_Interact

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 124 · function

```
UGameplayAbility_Interact::UGameplayAbility_Interact(const FObjectInitializer & ObjectInitializer)
```

AST · строки 124–128

```
126 Записывает в InstancingPolicy значение EGameplayAbilityInstancingPolicy::InstancedPerActor
127 Записывает в NetExecutionPolicy значение EGameplayAbilityNetExecutionPolicy::LocalPredicted
```

<a id="sym-251815"></a>

## UGameplayAbility_Interact::ActivateAbility

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 130 · function

```
void UGameplayAbility_Interact::ActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEventData * TriggerEventData)
```

AST · строки 130–149

```
132 Вызывает Super::ActivateAbility(Handle, ActorInfo, ActivationInfo, TriggerEventData)
134 Объявляет — const UAbilitySystemComponent* AbilitySystem = GetAbilitySystemComponentFromActorInfo();
137 Если (AbilitySystem && AbilitySystem->GetOwnerRole() == ROLE_Authority)
139   Объявляет — UAbilityTask_GrantNearbyInteractionData* Task = UAbilityTask_GrantNearbyInteractionData::GrantAbilitiesForNearbyInteractionData( this, InteractionTraceChannel, InteractionScanRange, InteractionScanRate);
145   Вызывает Task->OnAvailableInteractionTargetsChanged.AddUniqueDynamic(this, &UGameplayAbility_Interact::HandleTargetsUpdatedFromTask)
147   Вызывает Task->ReadyForActivation()
```

<a id="sym-251816"></a>

## UGameplayAbility_Interact::HandleTargetsUpdatedFromTask

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 151 · function

```
void UGameplayAbility_Interact::HandleTargetsUpdatedFromTask(const TArray<TScriptInterface<IInteractionTarget>> & AvailableTargets)
```

Передаёт управление UpdateInteractions с аргументами AvailableTargets. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает UpdateInteractions(AvailableTargets)
```

<a id="sym-251817"></a>

## UGameplayAbility_Interact::OnAvailableInteractionsUpdated_Implementation

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 156 · function

```
void UGameplayAbility_Interact::OnAvailableInteractionsUpdated_Implementation()
```

AST · строки 156–159

```
158 Вызывает UE_LOGF(LogInteractions, Log, "[%s] %d targets are now available to be interacted with.", __func__, CurrentAvailableTargets.Num())
```

<a id="sym-251818"></a>

## UGameplayAbility_Interact::OnTriggerInteraction_Implementation

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 161 · function

```
void UGameplayAbility_Interact::OnTriggerInteraction_Implementation()
```

AST · строки 161–164

```
163 Вызывает UE_LOGF(LogInteractions, Log, "[%s] trigger interactions on %d targets", __func__, CurrentAvailableTargets.Num())
```

<a id="sym-251819"></a>

## UGameplayAbility_Interact::UpdateInteractions

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 166 · function

```
void UGameplayAbility_Interact::UpdateInteractions(const TArray<TScriptInterface<IInteractionTarget>> & AvailableTargets)
```

AST · строки 166–172

```
168 Записывает в CurrentAvailableTargets значение AvailableTargets
171 Вызывает OnAvailableInteractionsUpdated()
```

<a id="sym-251820"></a>

## UGameplayAbility_Interact::TriggerInteraction

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Private/InteractionTask_WaitForTargets.cpp, строка 174 · function

```
void UGameplayAbility_Interact::TriggerInteraction()
```

Передаёт управление OnTriggerInteraction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–179

```
178 Вызывает OnTriggerInteraction()
```

<a id="sym-251821"></a>

## IInteractableInstigator::OnAttemptToBeginInteractions

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractableInstigator.h, строка 29 · prototype

```
void IInteractableInstigator::OnAttemptToBeginInteractions(const TArray<TScriptInterface<IInteractionTarget>> & TargetsToInteractWith)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251822"></a>

## UInteractableInterfaceLibrary::GetInteractableTargetsFromActor

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractableInterfaceLibrary.h, строка 32 · prototype

```
void UInteractableInterfaceLibrary::GetInteractableTargetsFromActor(AActor * Actor,TArray<TScriptInterface<IInteractionTarget>> & OutInteractionTargets)
```

[Разбор связанной реализации](symbols-0252.md#sym-251790)

Комментарий исходника

```
Populates the given OutInteractionTargets array with all IInteractionTarget interface
objects on the given actor.

@param Actor						The actor to check for targets on
@param OutInteractionTargets		Array of pointers to any interaction targets on the given actor
```

<a id="sym-251823"></a>

## UInteractableInterfaceLibrary::AppendTargetConfiguration

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractableInterfaceLibrary.h, строка 45 · prototype

```
void UInteractableInterfaceLibrary::AppendTargetConfiguration(TScriptInterface<IInteractionTarget> Target,const FInteractionContext & Context,FInteractionQueryResults & OutResults)
```

[Разбор связанной реализации](symbols-0252.md#sym-251791)

Комментарий исходника

```
Determines what the configuration of this target is. 
Gather information about this specific target so that it can be displayed
to the player and provide access to what behavior should occur in response
to this interaction.

@param Target		The interaction target to get the configuration of
@param Context		The context of this interaction.
@param OutResults	Output results that this target will populate
```

<a id="sym-251824"></a>

## UInteractableInterfaceLibrary::BeginInteractionOnTarget

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractableInterfaceLibrary.h, строка 55 · prototype

```
void UInteractableInterfaceLibrary::BeginInteractionOnTarget(TScriptInterface<IInteractionTarget> Target,const FInteractionContext & Context)
```

[Разбор связанной реализации](symbols-0252.md#sym-251792)

Комментарий исходника

```
Called when this target is interacted with. Implement any state changes or gameplay affects
you want this interaction to have here

@param Target		The interaction target to begin interacting with
@param Context		The context of this interaction.
```

<a id="sym-251825"></a>

## UInteractableInterfaceLibrary::ResetQueryResults

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractableInterfaceLibrary.h, строка 61 · prototype

```
void UInteractableInterfaceLibrary::ResetQueryResults(FInteractionQueryResults & ToReset)
```

[Разбор связанной реализации](symbols-0252.md#sym-251793)

Комментарий исходника

```
Resets the values of the given interaction query results to be empty.
```

<a id="sym-251826"></a>

## UInteractableInterfaceLibrary::AppendInteractableTargetsFromOverlapResults

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractableInterfaceLibrary.h, строка 69 · prototype

```
void UInteractableInterfaceLibrary::AppendInteractableTargetsFromOverlapResults(const TArray<FOverlapResult> & OverlapResults,TArray<TScriptInterface<IInteractionTarget>> & OutInteractableTargets)
```

[Разбор связанной реализации](symbols-0252.md#sym-251794)

Комментарий исходника

```
Given a set of overlap results, append any found IInteractionTargets to the OutInteractableTargets array.

@param OverlapResults			The overlap results from a physics query to process.
@param OutInteractableTargets	The array of targets to append any found targets to. This array will not be reset.
```

<a id="sym-251827"></a>

## UInteractableInterfaceLibrary::AppendInteractableTargetsFromHitResult

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractableInterfaceLibrary.h, строка 77 · prototype

```
void UInteractableInterfaceLibrary::AppendInteractableTargetsFromHitResult(const FHitResult & HitResult,TArray<TScriptInterface<IInteractionTarget>> & OutInteractableTargets)
```

[Разбор связанной реализации](symbols-0252.md#sym-251795)

Комментарий исходника

```
Given a hit result, append any found IInteractionTargets to the OutInteractableTargets array.

@param HitResult					The hit result to process for targets
@param OutInteractableTargets	The array of targets to append any found targets to. This array will not be reset.
```

<a id="sym-251828"></a>

## UInteractableInterfaceLibrary::GetActorFromInteractableTarget

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractableInterfaceLibrary.h, строка 79 · prototype

```
AActor * UInteractableInterfaceLibrary::GetActorFromInteractableTarget(const TScriptInterface<IInteractionTarget> InteractableTarget)
```

[Разбор связанной реализации](symbols-0252.md#sym-251796)

<a id="sym-251829"></a>

## IInteractionTarget::AppendTargetConfiguration

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractableTargetInterface.h, строка 39 · prototype

```
void IInteractionTarget::AppendTargetConfiguration(const FInteractionContext & Context,OUT FInteractionQueryResults & OutResults) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251830"></a>

## IInteractionTarget::BeginInteraction

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractableTargetInterface.h, строка 48 · prototype

```
void IInteractionTarget::BeginInteraction(const FInteractionContext & Context)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251831"></a>

## UInteractionInstigatorComponent::UInteractionInstigatorComponent

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionInstigatorComponent.h, строка 22 · prototype

```
UInteractionInstigatorComponent::UInteractionInstigatorComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0252.md#sym-251797)

<a id="sym-251832"></a>

## UInteractionInstigatorComponent::AttemptToBeginInteractions

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionInstigatorComponent.h, строка 28 · prototype

```
void UInteractionInstigatorComponent::AttemptToBeginInteractions(const TArray<TScriptInterface<IInteractionTarget>> & TargetsToInteractWith)
```

[Разбор связанной реализации](symbols-0252.md#sym-251798)

Комментарий исходника

```
Attempts to begin interacting with the given array of targets
```

<a id="sym-251833"></a>

## UInteractionInstigatorComponent::OnAttemptToBeginInteractions

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionInstigatorComponent.h, строка 39 · prototype

```
void UInteractionInstigatorComponent::OnAttemptToBeginInteractions(const TArray<TScriptInterface<IInteractionTarget>> & TargetsToInteractWith)
```

[Разбор связанной реализации](symbols-0252.md#sym-251799)

Комментарий исходника

```
~Begin IInteractableInstigator interface
```

<a id="sym-251834"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionInterfaceLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInteractions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-251835"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTargetComponent.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FBeginInteractionCallback,const FInteractionContext &,Context)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FBeginInteractionCallback,const FInteractionContext &,Context). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-251836"></a>

## UInteractionTargetComponent::UInteractionTargetComponent

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTargetComponent.h, строка 27 · prototype

```
UInteractionTargetComponent::UInteractionTargetComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0252.md#sym-251805)

<a id="sym-251837"></a>

## UInteractionTargetComponent::BP_AppendTargetConfiguration

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTargetComponent.h, строка 43 · prototype

```
void UInteractionTargetComponent::BP_AppendTargetConfiguration(const FInteractionContext & Context,FInteractionQueryResults & OutResults) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251806)

Комментарий исходника

```
Determines what the configuration of this target is. 
Gather information about this specific target so that it can be displayed
to the player and provide access to what behavior should occur in response
to this interaction.

@param Context		The context of this interaction.
@param OutResults	Output results that this target will populate
```

<a id="sym-251838"></a>

## UInteractionTargetComponent::BP_BeginInteraction

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTargetComponent.h, строка 53 · prototype

```
void UInteractionTargetComponent::BP_BeginInteraction(const FInteractionContext & Context)
```

[Разбор связанной реализации](symbols-0252.md#sym-251807)

Комментарий исходника

```
Called when this target is interacted with. Implement any state changes or gameplay affects
you want this interaction to have here

@param Context		The context of this interaction. This is customizable for your
					game by adding additional context types.
```

<a id="sym-251839"></a>

## UInteractionTargetComponent::AppendTargetConfiguration

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTargetComponent.h, строка 58 · prototype

```
void UInteractionTargetComponent::AppendTargetConfiguration(const FInteractionContext & QueryContext,FInteractionQueryResults & OutResults) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251808)

Комментарий исходника

```
~ Begin IInteractionTarget interface
```

<a id="sym-251840"></a>

## UInteractionTargetComponent::BeginInteraction

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTargetComponent.h, строка 59 · prototype

```
void UInteractionTargetComponent::BeginInteraction(const FInteractionContext & Context)
```

[Разбор связанной реализации](symbols-0252.md#sym-251809)

<a id="sym-251841"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 26 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FAvailableInteractionTargetsChanged,const TArray<TScriptInterface<IInteractionTarget>> &,InteractableOptions)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FAvailableInteractionTargetsChanged,const TArray<TScriptInterface<IInteractionTarget>> &,InteractableOptions). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-251842"></a>

## UAbilityTask_GrantNearbyInteractionData::GrantAbilitiesForNearbyInteractionData

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 45 · prototype

```
UAbilityTask_GrantNearbyInteractionData * UAbilityTask_GrantNearbyInteractionData::GrantAbilitiesForNearbyInteractionData(UGameplayAbility * OwningAbility,ECollisionChannel TraceChannel,float InteractionScanRange=500.0f,float InteractionScanRate=0.1f)
```

[Разбор связанной реализации](symbols-0252.md#sym-251810)

Комментарий исходника

```
Wait until an overlap occurs. This will need to be better fleshed out so we can specify game specific collision requirements
```

<a id="sym-251843"></a>

## UAbilityTask_GrantNearbyInteractionData::Activate

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 60 · prototype

```
void UAbilityTask_GrantNearbyInteractionData::Activate()
```

[Разбор связанной реализации](symbols-0252.md#sym-251811)

Комментарий исходника

```
~ UAbilityTask interface
```

<a id="sym-251844"></a>

## UAbilityTask_GrantNearbyInteractionData::OnDestroy

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 61 · prototype

```
void UAbilityTask_GrantNearbyInteractionData::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0252.md#sym-251812)

<a id="sym-251845"></a>

## UAbilityTask_GrantNearbyInteractionData::QueryNearbyInteractables

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 68 · prototype

```
void UAbilityTask_GrantNearbyInteractionData::QueryNearbyInteractables()
```

[Разбор связанной реализации](symbols-0252.md#sym-251813)

Комментарий исходника

```
Runs a query to gather the nearby interactable objects to this ability's owner.
```

<a id="sym-251846"></a>

## IInteractionAbilityInterface::OnAvailableInteractionsUpdated

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 121 · prototype

```
void IInteractionAbilityInterface::OnAvailableInteractionsUpdated()
```

Явное объявление · строки 121–121

```
121 Событие IInteractionAbilityInterface::OnAvailableInteractionsUpdated допускает переопределение в Blueprint. Нативная точка реализации — OnAvailableInteractionsUpdated_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0252.md#sym-251847)

<a id="sym-251847"></a>

## IInteractionAbilityInterface::OnAvailableInteractionsUpdated_Implementation

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 122 · function

```
void IInteractionAbilityInterface::OnAvailableInteractionsUpdated_Implementation()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-251848"></a>

## IInteractionAbilityInterface::OnTriggerInteraction

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 130 · prototype

```
void IInteractionAbilityInterface::OnTriggerInteraction()
```

Явное объявление · строки 130–130

```
130 Событие IInteractionAbilityInterface::OnTriggerInteraction допускает переопределение в Blueprint. Нативная точка реализации — OnTriggerInteraction_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0252.md#sym-251849)

<a id="sym-251849"></a>

## IInteractionAbilityInterface::OnTriggerInteraction_Implementation

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 131 · function

```
void IInteractionAbilityInterface::OnTriggerInteraction_Implementation()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-251850"></a>

## UGameplayAbility_Interact::UGameplayAbility_Interact

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 154 · prototype

```
UGameplayAbility_Interact::UGameplayAbility_Interact(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0252.md#sym-251814)

<a id="sym-251851"></a>

## UGameplayAbility_Interact::UpdateInteractions

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 162 · prototype

```
void UGameplayAbility_Interact::UpdateInteractions(const TArray<TScriptInterface<IInteractionTarget>> & AvailableTargets)
```

[Разбор связанной реализации](symbols-0252.md#sym-251819)

Комментарий исходника

```
Update the available interactions that this ability can trigger.
This is normally populated via an async task running in the ability blueprint
to gather nearby targets.
```

<a id="sym-251852"></a>

## UGameplayAbility_Interact::TriggerInteraction

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 168 · prototype

```
void UGameplayAbility_Interact::TriggerInteraction()
```

[Разбор связанной реализации](symbols-0252.md#sym-251820)

Комментарий исходника

```
Attempts to begin the interaction with the current targets.
```

<a id="sym-251853"></a>

## UGameplayAbility_Interact::ActivateAbility

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 173 · prototype

```
void UGameplayAbility_Interact::ActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEventData * TriggerEventData)
```

[Разбор связанной реализации](symbols-0252.md#sym-251815)

Комментарий исходника

```
~ UGameplayAbility
```

<a id="sym-251854"></a>

## UGameplayAbility_Interact::HandleTargetsUpdatedFromTask

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 181 · prototype

```
void UGameplayAbility_Interact::HandleTargetsUpdatedFromTask(const TArray<TScriptInterface<IInteractionTarget>> & AvailableTargets)
```

[Разбор связанной реализации](symbols-0252.md#sym-251816)

<a id="sym-251855"></a>

## UGameplayAbility_Interact::OnAvailableInteractionsUpdated_Implementation

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 187 · prototype

```
void UGameplayAbility_Interact::OnAvailableInteractionsUpdated_Implementation()
```

[Разбор связанной реализации](symbols-0252.md#sym-251817)

Комментарий исходника

```
Native C++ implementation of OnAvailableInteractionsUpdated.
Override this to do any work you may need to when new interactions become available
```

<a id="sym-251856"></a>

## UGameplayAbility_Interact::OnTriggerInteraction_Implementation

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTask_WaitForTargets.h, строка 188 · prototype

```
void UGameplayAbility_Interact::OnTriggerInteraction_Implementation()
```

[Разбор связанной реализации](symbols-0252.md#sym-251818)

<a id="sym-251857"></a>

## FInteractionQueryResults::Reset

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/Public/InteractionTypes.h, строка 106 · function

```
void FInteractionQueryResults::Reset()
```

Передаёт управление AvailableInteractions.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает AvailableInteractions.Reset()
```

<a id="sym-251858"></a>

## FInterchangeAxFAssetsModule::StartupModule

Plugins/Experimental/InterchangeAxF/Assets/Source/Assets/Private/InterchangeAxFAssetsModule.cpp, строка 10 · function

```
void FInterchangeAxFAssetsModule::StartupModule()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-251859"></a>

## FInterchangeAxFAssetsModule::ShutdownModule

Plugins/Experimental/InterchangeAxF/Assets/Source/Assets/Private/InterchangeAxFAssetsModule.cpp, строка 13 · function

```
void FInterchangeAxFAssetsModule::ShutdownModule()
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-251860"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogAxFInterchangePipeline)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-251861"></a>

## GetParameterNameFromUID

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 30 · function

```
FString GetParameterNameFromUID(const FString & UID)
```

AST · строки 30–35

```
32 Объявляет — FString LeftPart, ParameterName;
33 Вызывает UID.Split("_", &LeftPart, &ParameterName, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
34 Возвращает ParameterName
```

<a id="sym-251862"></a>

## UAxFInterchangePipeline::UAxFInterchangePipeline

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 37 · function

```
UAxFInterchangePipeline::UAxFInterchangePipeline()
```

AST · строки 37–42

```
39 Записывает в TexturePipeline значение CreateDefaultSubobject<UInterchangeGenericTexturePipeline>(TEXT("TexturePipeline"))
40 Записывает в TexturePipeline->bDetectNormalMapTexture значение false
41 Записывает в TexturePipeline->bAllowNonPowerOfTwo значение true
```

<a id="sym-251863"></a>

## UAxFInterchangePipeline::ExecutePipeline

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 44 · function

```
void UAxFInterchangePipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,TArray<UInterchangeSourceData * > const & SourceDatas,FString const & ContentBasePath)
```

AST · строки 44–254

```
48 Объявляет — using namespace UE::Interchange::Materials;
50 Если (TexturePipeline)
52   Вызывает TexturePipeline->ScriptedExecutePipeline(BaseNodeContainer, SourceDatas, ContentBasePath)
56 Вызывает BaseNodeContainer->IterateNodes( [this](FString const& NodeUid, UInterchangeBaseNode* Node) { switch (Node->GetNodeContainerType()) { case EInterchangeNodeContainerType::TranslatedAsset: { if (UAxFMaterialObjectNode* CustomDemoObjectNode = Cast<UAxFMaterialObjectNode>(Node)) { AxFObjectNodes.Add(CustomDemoObjectNode); } else if (UInterchangeTexture2DNode* Texture2DNode = Cast<UInterchangeTexture2DNode>(Node)) { float WidthMM = 0.f, HeightMM = 0.f; Texture2DNode->GetAttribute(TEXT("WidthMM"), WidthMM); Texture2DNode->GetAttribute(TEXT("HeightMM"), HeightMM); FString ParameterName = GetParameterNameFromUID(Texture2DNode->GetUniqueID()); FAxFTextureMap& Pair = TexturesMap.FindOrAdd(ParameterName); Pair.SizeMM = FVector2f{ WidthMM, HeightMM }; } } break; case EInterchangeNodeContainerType::FactoryData: { if (UInterchangeTexture2DFactoryNode* Texture2DFactoryNode = Cast<UInterchangeTexture2DFactoryNode>(Node)) { Texture2DFactoryNodes.Add(Texture2DFactoryNode); } } break; default:; } })
90 Если (AxFObjectNodes.IsEmpty())
92   Завершает вызов без значения
94 Объявляет — TObjectPtr<UAxFMaterialObjectNode> AxFNode = AxFObjectNodes[0];
95 Если (!AxFNode)
97   Вызывает UE_LOGF(LogAxFInterchangePipeline, Error, "AxF Interchange Node is not properly constructed!")
98   Завершает вызов без значения
102 Объявляет — const UInterchangeSpecularProfileNode* SpecularProfileNode = nullptr;
104 Если (FString SpecularProfileUID; AxFNode->GetStringAttribute(SubstrateMaterial::SpecularProfile.ToString(), SpecularProfileUID))
107   Записывает в SpecularProfileNode значение Cast<UInterchangeSpecularProfileNode>(BaseNodeContainer->GetNode(SpecularProfileUID))
108   Если (SpecularProfileNode)
110     Вызывает CreateSpecularProfileFactoryNode(SpecularProfileNode, BaseNodeContainer, AxFNode)
112   Иначе
114     Вызывает UE_LOGF(LogAxFInterchangePipeline, Error, "Couldn't find the SpecularProfileNode: %ls", *SpecularProfileUID)
115     Завершает вызов без значения
120 Объявляет — const TArray<EAxFFeature>& Features = AxFNode->PayloadData.UsedFeatures;
121 Объявляет — const TMap<FString, FLinearColor>& ValuesMap = AxFNode->PayloadData.ValuesMap;
123 Объявляет — FString BaseMaterialName;
124 Если (Features.Contains(EAxFFeature::CPA2))
126   Обновляет BaseMaterialName операцией += с TEXT("CPA2")
127   Обновляет BaseMaterialName операцией += с (Features.Contains(EAxFFeature::Flakes) ? TEXT("_Flakes") : TEXT(""))
129 Иначе
131   Обновляет BaseMaterialName операцией += с "SVBRDF"
133   Обновляет BaseMaterialName операцией += с (Features.Contains(EAxFFeature::Alpha) ? TEXT("_Alpha") : TEXT(""))
134   Обновляет BaseMaterialName операцией += с (Features.Contains(EAxFFeature::Heightmap) ? TEXT("_POM") : TEXT(""))
138 Объявляет — FString FullBaseMaterialPath = TEXT("/InterchangeAxFAssets/BaseMaterials/") + BaseMaterialName + TEXT(".") + BaseMaterialName;
141 Если (!ensure(ParameterTypesPerMaterial.Contains(BaseMaterialName)))
143   Вызывает UE_LOGF(LogAxFInterchangePipeline, Error, "Failed to create material instance %ls: %ls was not found", *AxFNode->GetDisplayLabel(), *FullBaseMaterialPath)
144   Завершает вызов без значения
147 Объявляет — const FMaterialParameterTypes& ParameterTypes = ParameterTypesPerMaterial[BaseMaterialName];
149 Объявляет — FString MaterialInstanceUID = TEXT("MI_") + AxFNode->GetDisplayLabel();
151 Объявляет — UInterchangeMaterialInstanceFactoryNode* MaterialInstance = NewObject<UInterchangeMaterialInstanceFactoryNode>(BaseNodeContainer, FName(MaterialInstanceUID));
152 Вызывает BaseNodeContainer->SetupNode(MaterialInstance, MaterialInstanceUID, AxFNode->GetDisplayLabel(), EInterchangeNodeContainerType::FactoryData)
154 Перебор — for (const EAxFFeature Feature : Features)
156   Объявляет — const FString Value = UEnum::GetValueAsString(Feature);
157   Объявляет — const FString AttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TEXT("Has") + Value);
159   Вызывает MaterialInstance->AddBooleanAttribute(AttributeKey, true)
162 Объявляет — TArray<FString> ParameterNames;
163 Вызывает ValuesMap.GetKeys(ParameterNames)
164 Объявляет — constexpr float Epsilon = 1e-6f;
165 Перебор — for (FString const& Param : ParameterNames)
167   Если (Param == TEXT("FlakePatchSizeMM"))
169     Объявляет — const FString XAttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TEXT("WidthMM"));
170     Объявляет — const FString YAttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TEXT("HeightMM"));
171     Объявляет — const FLinearColor& FlakePatchSizeMM = ValuesMap[Param];
172     Вызывает MaterialInstance->AddFloatAttribute(XAttributeKey, FlakePatchSizeMM.R + Epsilon)
173     Вызывает MaterialInstance->AddFloatAttribute(YAttributeKey, FlakePatchSizeMM.G + Epsilon)
177   Объявляет — FString TextureToggleAttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TEXT("Has") + Param + TEXT("Texture"));
178   Вызывает MaterialInstance->AddBooleanAttribute(TextureToggleAttributeKey, false)
180   Объявляет — const FString AttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(Param);
181   Объявляет — const FLinearColor& Value = ValuesMap[Param];
182   Если (ParameterTypes.ScalarParameters.Contains(Param))
184     Вызывает MaterialInstance->AddFloatAttribute(AttributeKey, Value.R)
186   Иначе
188     Вызывает MaterialInstance->AddLinearColorAttribute(AttributeKey, Value)
192 Если (bUseTriplanarMappingByDefault)
194   Объявляет — FString GeoUVsToggleAttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TEXT("Use Geo UVs"));
195   Вызывает MaterialInstance->AddBooleanAttribute(GeoUVsToggleAttributeKey, false)
198 Перебор — for (UInterchangeTexture2DFactoryNode* Texture2DFactoryNode : Texture2DFactoryNodes)
200   Вызывает Texture2DFactoryNode->SetCustomSubPath(AxFNode->GetDisplayLabel())
202   Объявляет — const FString Param = GetParameterNameFromUID(Texture2DFactoryNode->GetUniqueID());
205   Объявляет — FString AttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TEXT("Has") + Param + TEXT("Texture"));
206   Вызывает MaterialInstance->AddBooleanAttribute(AttributeKey, true)
210   Объявляет — FString AttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(Param + TEXT("Texture"));
211   Вызывает MaterialInstance->AddStringAttribute(AttributeKey, Texture2DFactoryNode->GetUniqueID())
214   Если (Param == TEXT("HeightMap"))
216     Объявляет — FString AttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(Param);
217     Вызывает MaterialInstance->AddStringAttribute(AttributeKey, Texture2DFactoryNode->GetUniqueID())
220   Если (Param != TEXT("CPA2ColorTable"))
222     Объявляет — const FVector2f UVScale = TexturesMap.FindOrAdd(Param).SizeMM;
223     Объявляет — FString UVScaleXAttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TEXT("WidthMM"));
224     Объявляет — FString UVScaleYAttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TEXT("HeightMM"));
225     Вызывает MaterialInstance->AddFloatAttribute(UVScaleXAttributeKey, UVScale.X)
226     Вызывает MaterialInstance->AddFloatAttribute(UVScaleYAttributeKey, UVScale.Y)
227     Объявляет — FString UVOffsetYAttributeKey = UInterchangeShaderPortsAPI::MakeInputValueKey(TEXT("OffsetOnY"));
228     Объявляет — const float UVOffsetY = FMath::IsNearlyZero(UVScale.Y) ? 0.f : 1.0f - 100.0f / UVScale.Y;
229     Вызывает MaterialInstance->AddFloatAttribute(UVOffsetYAttributeKey, UVOffsetY)
232   Вызывает MaterialInstance->AddFactoryDependencyUid(Texture2DFactoryNode->GetUniqueID())
234 Вызывает Texture2DFactoryNodes.Empty()
236 Если (SpecularProfileNode != nullptr)
238   Объявляет — const FString SpecularProfileUid = SpecularProfileNode->GetUniqueID();
239   Вызывает MaterialInstance->AddStringAttribute(SubstrateMaterial::SpecularProfile.ToString(), SpecularProfileUid)
240   Вызывает MaterialInstance->AddFactoryDependencyUid(UInterchangeFactoryBaseNode::BuildFactoryNodeUid(SpecularProfileNode->GetUniqueID()))
243 Вызывает MaterialInstance->SetCustomParent(FullBaseMaterialPath)
244 Вызывает MaterialInstance->MarkPackageDirty()
245 Вызывает MaterialInstance->PostEditChange()
247 Вызывает BaseNodeContainer->IterateNodesOfType<UInterchangeFactoryBaseNode>( [ReimportStrategyClosure = ReimportStrategy](const FString& NodeUid, UInterchangeFactoryBaseNode* FactoryNode) { // Make sure all factory nodes have the specified strategy FactoryNode->SetReimportStrategyFlags(ReimportStrategyClosure); } )
```

<a id="sym-251864"></a>

## UAxFInterchangePipeline::ExecutePipeline::__anon257b684a0102

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 57 · function

```
UAxFInterchangePipeline::ExecutePipeline::__anon257b684a0102(FString const& NodeUid, UInterchangeBaseNode* Node)
```

Лямбда AST · строки 57–88

```
57 Захват лямбды — [this]
58 Выбор ветви — switch (Node->GetNodeContainerType())
60   Ветка EInterchangeNodeContainerType::TranslatedAsset
62     Если (UAxFMaterialObjectNode* CustomDemoObjectNode = Cast<UAxFMaterialObjectNode>(Node))
64       Вызывает AxFObjectNodes.Add(CustomDemoObjectNode)
66     Иначе
66       Если (UInterchangeTexture2DNode* Texture2DNode = Cast<UInterchangeTexture2DNode>(Node))
68         Объявляет — float WidthMM = 0.f, HeightMM = 0.f;
69         Вызывает Texture2DNode->GetAttribute(TEXT("WidthMM"), WidthMM)
70         Вызывает Texture2DNode->GetAttribute(TEXT("HeightMM"), HeightMM)
72         Объявляет — FString ParameterName = GetParameterNameFromUID(Texture2DNode->GetUniqueID());
73         Объявляет — FAxFTextureMap& Pair = TexturesMap.FindOrAdd(ParameterName);
74         Записывает в Pair.SizeMM значение FVector2f{ WidthMM, HeightMM }
77     Выходит из ближайшего цикла или switch — break;
78   Ветка EInterchangeNodeContainerType::FactoryData
80     Если (UInterchangeTexture2DFactoryNode* Texture2DFactoryNode = Cast<UInterchangeTexture2DFactoryNode>(Node))
82       Вызывает Texture2DFactoryNodes.Add(Texture2DFactoryNode)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка default
86     Операция — ;
```

<a id="sym-251865"></a>

## UAxFInterchangePipeline::ExecutePipeline::__anon257b684a0202

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 249 · function

```
UAxFInterchangePipeline::ExecutePipeline::__anon257b684a0202(const FString& NodeUid, UInterchangeFactoryBaseNode* FactoryNode)
```

Лямбда AST · строки 249–252

```
248 Захват лямбды — [ReimportStrategyClosure = ReimportStrategy]
251 Вызывает FactoryNode->SetReimportStrategyFlags(ReimportStrategyClosure)
```

<a id="sym-251866"></a>

## UAxFInterchangePipeline::ExecutePostImportPipeline

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 256 · function

```
void UAxFInterchangePipeline::ExecutePostImportPipeline(UInterchangeBaseNodeContainer const * BaseNodeContainer,FString const & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

AST с фрагментами · строки 256–304

```
260 Если (TexturePipeline)
262   Вызывает TexturePipeline->ScriptedExecutePostImportPipeline(BaseNodeContainer, NodeKey, CreatedAsset, bIsAReimport)
265 Объявляет — UMaterialInstanceConstant* Instance = Cast<UMaterialInstanceConstant>(CreatedAsset);
266 Если (Instance != nullptr && !AxFObjectNodes.IsEmpty())
268   Объявляет — TObjectPtr<UAxFMaterialObjectNode>* FoundData = AxFObjectNodes.FindByPredicate( [Instance](UAxFMaterialObjectNode const* Node) { return Node->GetDisplayLabel() == Instance->GetName(); });
271   Если (FoundData == nullptr)
273     Вызывает UE_LOGF( LogAxFInterchangePipeline, Error, "Couldn't find appropriate AxF translated node to create Material Instance.")
279   Объявляет — UAxFMaterialObjectNode* AxFData = *FoundData;
281   Объявляет — const TArray<EAxFFeature>& Features = AxFData->PayloadData.UsedFeatures;
283   Если (SpecularProfile != nullptr)
285     Записывает в Instance->bOverrideSpecularProfile значение true
286     Записывает в Instance->SpecularProfileOverride значение SpecularProfile
287     Записывает в SpecularProfile значение nullptr
290   Если (!Instance->MarkPackageDirty())
292     Вызывает UE_LOGF( LogAxFInterchangePipeline, Warning, "Failed to mark package as dirty. Some changes to the material instance %ls might not be saved.", *Instance->GetName())
298   Вызывает Instance->PostEditChange()
300   Вызывает AxFObjectNodes.RemoveSingle(AxFData)
303 Вызывает Super::ExecutePostImportPipeline(BaseNodeContainer, NodeKey, CreatedAsset, bIsAReimport)
```

<a id="sym-251867"></a>

## UAxFInterchangePipeline::ExecutePostImportPipeline::__anon257b684a0302

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 269 · function

```
UAxFInterchangePipeline::ExecutePostImportPipeline::__anon257b684a0302(UAxFMaterialObjectNode const* Node)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [Instance]
269 Возвращает Node->GetDisplayLabel() == Instance->GetName()
```

<a id="sym-251868"></a>

## UAxFInterchangePipeline::ExecutePostFactoryPipeline

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 306 · function

```
void UAxFInterchangePipeline::ExecutePostFactoryPipeline(UInterchangeBaseNodeContainer const * BaseNodeContainer,FString const & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

AST · строки 306–370

```
310 Если (TexturePipeline)
312   Вызывает TexturePipeline->ScriptedExecutePostFactoryPipeline(BaseNodeContainer, NodeKey, CreatedAsset, bIsAReimport)
315 Объявляет — FString ParameterName = GetParameterNameFromUID(NodeKey);
317 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(CreatedAsset);
318 Если (Texture2D != nullptr)
320   Объявляет — ETextureSourceFormat Format = Texture2D->Source.GetFormat();
321   Если (Format == TSF_BGRA8 || Format == TSF_G8 || Format == TSF_RGBA16)
323     Записывает в Texture2D->CompressionSettings значение TC_BC7
325   Иначе
325     Если (Format == TSF_RGBA32F)
327       Записывает в Texture2D->CompressionSettings значение TC_HDR_Compressed
329     Иначе
329       Если (Format == TSF_R32F || Format == TSF_R16F)
331         Записывает в Texture2D->CompressionSettings значение TC_HalfFloat
333       Иначе
335         Вызывает UE_LOGF( LogAxFInterchangePipeline, Warning, "Unsupported texture source format! Can't set specific compression settings for %ls", *Texture2D->GetName())
341   Записывает в Texture2D->MipGenSettings значение TMGS_FromTextureGroup
342   Записывает в Texture2D->PowerOfTwoMode значение ETexturePowerOfTwoSetting::StretchToPowerOfTwo
343   Если (ParameterName == TEXT("Normal") || ParameterName == TEXT("ClearCoatNormal"))
345     Записывает в Texture2D->bFlipGreenChannel значение true
346     Записывает в Texture2D->CompressionSettings значение TC_Normalmap
348   Записывает в Texture2D->SRGB значение 0
350   Если (!Texture2D->MarkPackageDirty())
352     Вызывает UE_LOGF( LogAxFInterchangePipeline, Warning, "Failed to mark package as dirty. Some changes to the Texture2D %ls might not be saved.", *Texture2D->GetName())
357   Вызывает Texture2D->PostEditChange()
359   Объявляет — FAxFTextureMap& Pair = TexturesMap.FindOrAdd(ParameterName);
360   Записывает в Pair.Texture значение Texture2D
363 Объявляет — USpecularProfile* Profile = Cast<USpecularProfile>(CreatedAsset);
364 Если (Profile != nullptr)
366   Записывает в SpecularProfile значение Profile
369 Вызывает Super::ExecutePostFactoryPipeline(BaseNodeContainer, NodeKey, CreatedAsset, bIsAReimport)
```

<a id="sym-251869"></a>

## UAxFInterchangePipeline::AdjustSettingsForContext

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 372 · function

```
void UAxFInterchangePipeline::AdjustSettingsForContext(FInterchangePipelineContextParams const & ContextParams)
```

AST · строки 372–442

```
374 Если (TexturePipeline)
376   Вызывает TexturePipeline->AdjustSettingsForContext(ContextParams)
380 Объявляет — static bool bRunOnce = []() { const FString BasePath = TEXT("/InterchangeAxFAssets/BaseMaterials/"); const FString BaseMaterialNames[] = { TEXT("SVBRDF"), TEXT("SVBRDF_Alpha"), TEXT("SVBRDF_POM"), TEXT("SVBRDF_Alpha_POM"), TEXT("CPA2"), TEXT("CPA2_Flakes") }; for (const FString& BaseMaterialName : BaseMaterialNames) { FSoftObjectPath UMaterialPath(FPaths::Combine(BasePath, BaseMaterialName) + TEXT(".") + BaseMaterialName); UObject* MaterialObject = UMaterialPath.TryLoad(); if (MaterialObject == nullptr) { UE_LOGF( LogAxFInterchangePipeline, Error, "Failed to load base material from plugin Content: %ls", *UMaterialPath.ToString()); continue; } UMaterial* Material = Cast<UMaterial>(MaterialObject); if (Material == nullptr) { UE_LOGF( LogAxFInterchangePipeline, Error, "Loaded asset is not a material: %ls", *UMaterialPath.ToString()); continue; } // Caching the scalar and vector parameters per predefined materials FMaterialParameterTypes& ParameterTypes = ParameterTypesPerMaterial.Add(BaseMaterialName); { TArray<FMaterialParameterInfo> ParameterInfos; TArray<FGuid> ParameterIds; Material->GetAllScalarParameterInfo(ParameterInfos, ParameterIds); for (const FMaterialParameterInfo& Info : ParameterInfos) { ParameterTypes.ScalarParameters.Add(Info.Name.ToString()); } } { TArray<FMaterialParameterInfo> ParameterInfos; TArray<FGuid> ParameterIds; Material->GetAllVectorParameterInfo(ParameterInfos, ParameterIds); for (const FMaterialParameterInfo& Info : ParameterInfos) { ParameterTypes.VectorParameters.Add(Info.Name.ToString()); } } } return true; }();
441 Вызывает Super::AdjustSettingsForContext(ContextParams)
```

<a id="sym-251870"></a>

## UAxFInterchangePipeline::AdjustSettingsForContext::__anon257b684a0402

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 381 · function

```
UAxFInterchangePipeline::AdjustSettingsForContext::__anon257b684a0402()
```

Лямбда AST · строки 381–439

```
380 Захват лямбды — []
382 Объявляет — const FString BasePath = TEXT("/InterchangeAxFAssets/BaseMaterials/");
383 Объявляет — const FString BaseMaterialNames[] = { TEXT("SVBRDF"), TEXT("SVBRDF_Alpha"), TEXT("SVBRDF_POM"), TEXT("SVBRDF_Alpha_POM"), TEXT("CPA2"), TEXT("CPA2_Flakes") };
392 Перебор — for (const FString& BaseMaterialName : BaseMaterialNames)
394   Объявляет — FSoftObjectPath UMaterialPath(FPaths::Combine(BasePath, BaseMaterialName) + TEXT(".") + BaseMaterialName);
395   Объявляет — UObject* MaterialObject = UMaterialPath.TryLoad();
396   Если (MaterialObject == nullptr)
398     Вызывает UE_LOGF( LogAxFInterchangePipeline, Error, "Failed to load base material from plugin Content: %ls", *UMaterialPath.ToString())
401     Переходит к следующей итерации — continue;
404   Объявляет — UMaterial* Material = Cast<UMaterial>(MaterialObject);
405   Если (Material == nullptr)
407     Вызывает UE_LOGF( LogAxFInterchangePipeline, Error, "Loaded asset is not a material: %ls", *UMaterialPath.ToString())
410     Переходит к следующей итерации — continue;
414   Объявляет — FMaterialParameterTypes& ParameterTypes = ParameterTypesPerMaterial.Add(BaseMaterialName);
416   Объявляет — TArray<FMaterialParameterInfo> ParameterInfos;
417   Объявляет — TArray<FGuid> ParameterIds;
418   Вызывает Material->GetAllScalarParameterInfo(ParameterInfos, ParameterIds)
420   Перебор — for (const FMaterialParameterInfo& Info : ParameterInfos)
422     Вызывает ParameterTypes.ScalarParameters.Add(Info.Name.ToString())
427   Объявляет — TArray<FMaterialParameterInfo> ParameterInfos;
428   Объявляет — TArray<FGuid> ParameterIds;
429   Вызывает Material->GetAllVectorParameterInfo(ParameterInfos, ParameterIds)
431   Перебор — for (const FMaterialParameterInfo& Info : ParameterInfos)
433     Вызывает ParameterTypes.VectorParameters.Add(Info.Name.ToString())
438 Возвращает true
```

<a id="sym-251871"></a>

## UAxFInterchangePipeline::CreateSpecularProfileFactoryNode

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 444 · function

```
void UAxFInterchangePipeline::CreateSpecularProfileFactoryNode(const UInterchangeSpecularProfileNode * SpecularProfileNode,UInterchangeBaseNodeContainer * BaseNodeContainer,const TObjectPtr<UAxFMaterialObjectNode> AxFNode)
```

AST · строки 444–471

```
446 Объявляет — const FString FactoryNodeUid = UInterchangeFactoryBaseNode::BuildFactoryNodeUid(SpecularProfileNode->GetUniqueID());
448 Объявляет — UInterchangeSpecularProfileFactoryNode* FactoryNode = NewObject<UInterchangeSpecularProfileFactoryNode>(BaseNodeContainer, NAME_None);
450 Вызывает BaseNodeContainer->SetupNode(FactoryNode, FactoryNodeUid, SpecularProfileNode->GetDisplayLabel(), EInterchangeNodeContainerType::FactoryData)
452 Вызывает FactoryNode->SetEnabled(true)
453 Вызывает FactoryNode->SetCustomSubPath(AxFNode->GetDisplayLabel())
455 Если (uint8 Format; SpecularProfileNode->GetCustomFormat(Format))
457   Вызывает FactoryNode->SetCustomFormat(ESpecularProfileFormat{ Format })
460 Если (FString TextureUid; SpecularProfileNode->GetCustomTexture(TextureUid))
462   Если (BaseNodeContainer->GetNode(TextureUid))
464     Вызывает FactoryNode->SetCustomTexture(TextureUid)
465     Вызывает FactoryNode->AddFactoryDependencyUid(UInterchangeFactoryBaseNode::BuildFactoryNodeUid(TextureUid))
469 Вызывает FactoryNode->AddTargetNodeUid(SpecularProfileNode->GetUniqueID())
470 Вызывает SpecularProfileNode->AddTargetNodeUid(FactoryNode->GetUniqueID())
```

<a id="sym-251872"></a>

## UAxFInterchangePipeline::PreDialogCleanup

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 473 · function

```
void UAxFInterchangePipeline::PreDialogCleanup(FName const PipelineStackName)
```

AST · строки 473–479

```
475 Если (TexturePipeline)
477   Вызывает TexturePipeline->PreDialogCleanup(PipelineStackName)
```

<a id="sym-251873"></a>

## UAxFInterchangePipeline::IsSettingsAreValid

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 481 · function

```
bool UAxFInterchangePipeline::IsSettingsAreValid(TOptional<FText> & OutInvalidReason) const
```

AST · строки 481–489

```
483 Если (TexturePipeline && !TexturePipeline->IsSettingsAreValid(OutInvalidReason))
485   Возвращает false
488 Возвращает Super::IsSettingsAreValid(OutInvalidReason)
```

<a id="sym-251874"></a>

## UAxFInterchangePipeline::FilterPropertiesFromTranslatedData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 491 · function

```
void UAxFInterchangePipeline::FilterPropertiesFromTranslatedData(UInterchangeBaseNodeContainer * InBaseNodeContainer)
```

AST · строки 491–500

```
494 Если (TexturePipeline)
496   Вызывает TexturePipeline->FilterPropertiesFromTranslatedData(InBaseNodeContainer)
499 Вызывает Super::FilterPropertiesFromTranslatedData(InBaseNodeContainer)
```

<a id="sym-251875"></a>

## UAxFInterchangePipeline::GetSupportAssetClasses

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFInterchangePipeline.cpp, строка 502 · function

```
void UAxFInterchangePipeline::GetSupportAssetClasses(TArray<UClass * > & PipelineSupportAssetClasses) const
```

AST · строки 502–510

```
504 Если (TexturePipeline)
506   Вызывает TexturePipeline->GetSupportAssetClasses(PipelineSupportAssetClasses)
509 Вызывает PipelineSupportAssetClasses.Add(UMaterialInstance::StaticClass())
```

<a id="sym-251876"></a>

## UAxFMaterialObjectNode::UAxFMaterialObjectNode

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFMaterialObjectNode.cpp, строка 5 · function

```
UAxFMaterialObjectNode::UAxFMaterialObjectNode()
```

AST · строки 5–5

```
5 Пустое тело функции.
```

<a id="sym-251877"></a>

## UAxFMaterialObjectNode::InitializeAxFMaterialObjectNode

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFMaterialObjectNode.cpp, строка 7 · function

```
void UAxFMaterialObjectNode::InitializeAxFMaterialObjectNode(const FString & UniqueID,const FString & DisplayLabel)
```

Передаёт управление InitializeNode с аргументами UniqueID, DisplayLabel, EInterchangeNodeContainerType::TranslatedAsset. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает InitializeNode(UniqueID, DisplayLabel, EInterchangeNodeContainerType::TranslatedAsset)
```

<a id="sym-251878"></a>

## UAxFMaterialObjectNode::GetTypeName

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFMaterialObjectNode.cpp, строка 12 · function

```
FString UAxFMaterialObjectNode::GetTypeName() const
```

AST · строки 12–16

```
14 Объявляет — FString TypeName = TEXT("AxFMaterialObjectNode");
15 Возвращает TypeName
```

<a id="sym-251879"></a>

## UAxFMaterialObjectNode::GetPayloadKey

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFMaterialObjectNode.cpp, строка 18 · function

```
const TOptional<FString> UAxFMaterialObjectNode::GetPayloadKey() const
```

AST · строки 18–43

```
20 Объявляет — FString PayloadKey;
22 Объявляет — UE::Interchange::FAttributeKey PayloadKeyAttributeName(TEXT("__PayloadKey__"));
23 Если (!Attributes->ContainAttribute(PayloadKeyAttributeName))
25   Возвращает TOptional<FString>()
28 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> AttributeHandle = Attributes->GetAttributeHandle<FString>(PayloadKeyAttributeName);
30 Если (!AttributeHandle.IsValid())
32   Возвращает TOptional<FString>()
35 Объявляет — UE::Interchange::EAttributeStorageResult Result = AttributeHandle.Get(PayloadKey);
36 Если (!UE::Interchange::IsAttributeStorageResultSuccess(Result))
38   Вызывает LogAttributeStorageErrors(Result, TEXT("UAxFMaterialObjectNode.GetPayLoadKey"), PayloadKeyAttributeName)
39   Возвращает TOptional<FString>()
42 Возвращает TOptional(PayloadKey)
```

<a id="sym-251880"></a>

## UAxFMaterialObjectNode::SetPayloadKey

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFMaterialObjectNode.cpp, строка 45 · function

```
void UAxFMaterialObjectNode::SetPayloadKey(const FString & PayloadKey)
```

AST · строки 45–53

```
47 Объявляет — UE::Interchange::FAttributeKey PayloadKeyAttributeName(TEXT("__PayloadKey__"));
48 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(PayloadKeyAttributeName, PayloadKey);
49 Если (!UE::Interchange::IsAttributeStorageResultSuccess(Result))
51   Вызывает LogAttributeStorageErrors(Result, TEXT("UAxFMaterialObjectNode.SetPayLoadKey"), PayloadKeyAttributeName)
```

<a id="sym-251881"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFTranslator.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogAxFTranslator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-251882"></a>

## UAxFTranslator::CanImportSourceData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFTranslator.cpp, строка 27 · function

```
bool UAxFTranslator::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

AST · строки 27–42

```
29 Если (Super::CanImportSourceData(InSourceData))
31   Если (IInterchangeImportModule::Get().IsSubstrateEnabled())
33     Возвращает true
35   Иначе
37     Вызывает UE_LOGF(LogAxFTranslator, Warning, "Could not create material from %ls because Substrate materials are not enabled. Enable \"Substrate materials\" in Project Settings under Engine > Rendering.", *InSourceData->GetFilename())
41 Возвращает false
```

<a id="sym-251883"></a>

## UAxFTranslator::GetSupportedFormats

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFTranslator.cpp, строка 44 · function

```
TArray<FString> UAxFTranslator::GetSupportedFormats() const
```

AST · строки 44–53

```
46 Объявляет — TArray<FString> Formats;
47 Если (GInterchangeEnableAxFImport && IInterchangeImportModule::Get().IsSubstrateEnabled())
49   Вызывает Formats.Add(TEXT("axf2ue;Intermediary AxF resource file"))
52 Возвращает Formats
```

<a id="sym-251884"></a>

## UAxFTranslator::Translate

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFTranslator.cpp, строка 55 · function

```
bool UAxFTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

AST · строки 55–273

```
57 Объявляет — FString Filename = SourceData->GetFilename();
59 Объявляет — FString Path, Name, Extension;
60 Вызывает FPaths::Split(Filename, Path, Name, Extension)
62 Вызывает FPaths::NormalizeFilename(Filename)
63 Если (!FPaths::FileExists(Filename))
65   Возвращает false
68 Объявляет — FString DisplayLabel = FPaths::GetBaseFilename(Filename);
69 Объявляет — FString NodeUID(Filename);
70 Объявляет — UAxFMaterialObjectNode* AxFMaterialObjectNode = NewObject<UAxFMaterialObjectNode>(&BaseNodeContainer);
71 Если (!ensure(AxFMaterialObjectNode))
73   Возвращает false
76 Вызывает AxFMaterialObjectNode->InitializeAxFMaterialObjectNode(NodeUID, DisplayLabel)
77 Вызывает AxFMaterialObjectNode->SetPayloadKey(Filename)
79 Объявляет — FString JSONString;
80 Если (!FFileHelper::LoadFileToString(JSONString, *SourceData->GetFilename()))
82   Вызывает UE_LOGF(LogAxFTranslator, Error, "Failed to read JSON file at %ls", *SourceData->GetFilename())
83   Возвращает {}
86 Объявляет — TSharedPtr<FJsonObject> JSON;
87 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JSONString);
88 Если (!FJsonSerializer::Deserialize(Reader, JSON))
90   Вызывает UE_LOGF(LogAxFTranslator, Error, "Failed to deserialize JSON read from file at %ls", *SourceData->GetFilename())
91   Возвращает {}
94 Объявляет — static const TMap<FString, FString> ParameterNameMapping{ {TEXT("alpha"), TEXT("Alpha")}, {TEXT("anisotropicRotation"), TEXT("AnisotropicRotation")}, {TEXT("clearCoatIOR"), TEXT("ClearCoatIOR")}, {TEXT("clearCoatNormal"), TEXT("ClearCoatNormal")}, {TEXT("clearCoatRoughness"), TEXT("ClearCoatRoughness")}, {TEXT("clearCoatTransmissionColor"), TEXT("ClearCoatTransmissionColor")}, {TEXT("cpaColorTable"), TEXT("CPA2ColorTable")}, {TEXT("diffuseColor"), TEXT("DiffuseColor")}, {TEXT("flakePatchSizeMM"), TEXT("FlakePatchSizeMM")}, {TEXT("glintBrightness"), TEXT("GlintBrightness")}, {TEXT("glintDensity"), TEXT("GlintDensity")}, {TEXT("glintRoughness"), TEXT("GlintRoughness")}, {TEXT("heightmap"), TEXT("HeightMap")}, {TEXT("heightmapScale"), TEXT("HeightStrength")}, {TEXT("heightmapReference"), TEXT("HeightReferencePlane")}, {TEXT("f0"), TEXT("F0")}, {TEXT("f90"), TEXT("F90")}, {TEXT("normal"), TEXT("Normal")}, {TEXT("roughness"), TEXT("Roughness")}, {TEXT("sheenColor"), TEXT("SheenColor")}, {TEXT("sheenRoughness"), TEXT("SheenRoughness")}, {TEXT("transmissionColor"), TEXT("TransmissionColor")}, };
119 Объявляет — UE::Interchange::FAxFMaterialObjectData& AxFData = AxFMaterialObjectNode->PayloadData;
120 Перебор — for (const TPair<FString, FString>& Pair : ParameterNameMapping)
122   Объявляет — const FString& ParameterName = Pair.Key;
123   Объявляет — const FString& UEParameterName = Pair.Value;
124   Объявляет — bool ParameterPresent = false;
126   Если (const TArray<TSharedPtr<FJsonValue>>* TopLevelArray; JSON->TryGetArrayField(ParameterName, TopLevelArray))
128     Записывает в ParameterPresent значение true
130     Объявляет — TArray<FLinearColor> ColorsFromJSON;
131     Объявляет — FLinearColor ValuesFromJSON(0.0f, 0.0f, 0.0f);
132     Объявляет — const int32 TopLevelArrayNum = FMath::Clamp(TopLevelArray->Num(), 0, 4);
134     Цикл — for (size_t Index = 0; Index < TopLevelArrayNum; ++Index)
136       Объявляет — TSharedPtr<FJsonValue> JsonValue = (*TopLevelArray)[Index];
137       Если (JsonValue->Type != EJson::Number && JsonValue->Type != EJson::Array)
139         Вызывает UE_LOGF(LogAxFTranslator, Error, "Invalid value type in array found")
140         Возвращает {}
143       Если (JsonValue->Type == EJson::Number)
145         Записывает в ValuesFromJSON.Component(Index) значение JsonValue->AsNumber()
149     Если (TopLevelArray->Num() == 1)
151       Записывает в ValuesFromJSON значение FLinearColor{ ValuesFromJSON.R, ValuesFromJSON.R, ValuesFromJSON.R }
154     Записывает в AxFData.ValuesMap.Add(UEParameterName) значение ValuesFromJSON
156   Иначе
156     Если (const TSharedPtr<FJsonObject>* ValueObject; JSON->TryGetObjectField(ParameterName, ValueObject))
158       Записывает в ParameterPresent значение true
160       Объявляет — float WidthMM{}, HeightMM{};
161       Если (!ValueObject->Get()->TryGetNumberField(TEXT("widthMM"), WidthMM))
163         Вызывает UE_LOGF(LogAxFTranslator, Error, "Failed to find '%ls' property in AxF2UE file.", TEXT("widthMM"))
164         Возвращает false
166       Если (!ValueObject->Get()->TryGetNumberField(TEXT("heightMM"), HeightMM))
168         Вызывает UE_LOGF(LogAxFTranslator, Error, "Failed to find '%ls' property in AxF2UE file.", TEXT("heightMM"))
169         Возвращает false
172       Если (UEParameterName == TEXT("FlakePatchSizeMM"))
174         Записывает в AxFData.ValuesMap.Add(UEParameterName) значение FLinearColor{ WidthMM, HeightMM, 0.0f }
175         Переходит к следующей итерации — continue;
178       Объявляет — FString TexturePath{};
179       Если (!ValueObject->Get()->TryGetStringField(TEXT("path"), TexturePath))
181         Вызывает UE_LOGF(LogAxFTranslator, Error, "Failed to find '%ls' property in AxF2UE file.", TEXT("path"))
182         Возвращает false
185       Объявляет — FString TextureUID = TEXT("T_") + DisplayLabel + TEXT("_") + UEParameterName;
186       Объявляет — UInterchangeTexture2DNode* Texture2D = NewObject<UInterchangeTexture2DNode>(&BaseNodeContainer, FName(TextureUID));
187       Вызывает BaseNodeContainer.SetupNode(Texture2D, TextureUID, TextureUID, EInterchangeNodeContainerType::TranslatedAsset)
188       Вызывает Texture2D->SetPayLoadKey(Path + "|" + Name + "." + Extension + "|" + TexturePath)
189       Вызывает Texture2D->AddFloatAttribute(TEXT("WidthMM"), WidthMM)
190       Вызывает Texture2D->AddFloatAttribute(TEXT("HeightMM"), HeightMM)
192       Если (UEParameterName == TEXT("CPA2ColorTable"))
194         Объявляет — FString SpecProfileUID = TEXT("SPN_") + DisplayLabel;
195         Объявляет — UInterchangeSpecularProfileNode* SpecularProfileNode = NewObject<UInterchangeSpecularProfileNode>(&BaseNodeContainer, FName(SpecProfileUID));
196         Вызывает BaseNodeContainer.SetupNode(SpecularProfileNode, SpecProfileUID, SpecProfileUID, EInterchangeNodeContainerType::TranslatedAsset)
197         Вызывает SpecularProfileNode->SetCustomFormat((uint8)ESpecularProfileFormat::HalfVector)
198         Вызывает SpecularProfileNode->SetCustomTexture(TextureUID)
199         Вызывает AxFMaterialObjectNode->AddStringAttribute(UE::Interchange::Materials::SubstrateMaterial::SpecularProfile.ToString(), SpecProfileUID)
202     Иначе
202       Если (bool ValueBool; JSON->TryGetBoolField(ParameterName, ValueBool))
204         Записывает в ParameterPresent значение ValueBool
209   Если (ParameterPresent)
212     Если (UEParameterName == TEXT("ClearCoatTransmissionColor") || UEParameterName == TEXT("ClearCoatRoughness") || UEParameterName == TEXT("ClearCoatIOR") || UEParameterName == TEXT("ClearCoatNormal"))
215       Вызывает AxFData.UsedFeatures.AddUnique(EAxFFeature::ClearCoat)
219     Если (UEParameterName == TEXT("SheenColor") || UEParameterName == TEXT("SheenRoughness"))
221       Вызывает AxFData.UsedFeatures.AddUnique(EAxFFeature::Sheen)
225     Если (UEParameterName == TEXT("Roughness") && AxFData.ValuesMap.Contains(UEParameterName))
227       Если (const FLinearColor& RoughnessValues = AxFData.ValuesMap[UEParameterName]; RoughnessValues.R != RoughnessValues.G)
229         Вызывает AxFData.UsedFeatures.AddUnique(EAxFFeature::Anisotropy)
232     Если (UEParameterName == TEXT("AnisotropicRotation"))
234       Вызывает AxFData.UsedFeatures.AddUnique(EAxFFeature::Anisotropy)
238     Если (UEParameterName == TEXT("CPA2ColorTable"))
240       Вызывает AxFData.UsedFeatures.AddUnique(EAxFFeature::CPA2)
244     Если (UEParameterName == TEXT("Alpha"))
246       Вызывает AxFData.UsedFeatures.AddUnique(EAxFFeature::Alpha)
250     Если (UEParameterName == TEXT("TransmissionColor"))
252       Вызывает AxFData.UsedFeatures.AddUnique(EAxFFeature::Transmission)
256     Если (UEParameterName == TEXT("HeightMap") || UEParameterName == TEXT("HeightStrength") || UEParameterName == TEXT("HeightReferencePlane"))
258       Вызывает AxFData.UsedFeatures.AddUnique(EAxFFeature::Heightmap)
262     Если (UEParameterName == TEXT("GlintDensity") || UEParameterName == TEXT("GlintUVScale") || UEParameterName == TEXT("GlintRoughness") || UEParameterName == TEXT("GlintBrightness"))
265       Вызывает AxFData.UsedFeatures.AddUnique(EAxFFeature::Flakes)
270 Вызывает BaseNodeContainer.AddNode(AxFMaterialObjectNode)
272 Возвращает true
```

<a id="sym-251885"></a>

## UAxFTranslator::GetTexturePayloadData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFTranslator.cpp, строка 276 · function

```
TOptional<UE::Interchange::FImportImage> UAxFTranslator::GetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

AST · строки 276–367

```
278 Объявляет — FString BasePath, RightPart;
279 Если (!PayloadKey.Split("|", &BasePath, &RightPart))
281   Вызывает UE_LOGF(LogAxFTranslator, Error, "Failed to properly split Interchange payload key!")
282   Возвращает {}
285 Объявляет — FString JSONFileName, LocalTexturePath;
286 Если (!RightPart.Split("|", &JSONFileName, &LocalTexturePath))
288   Вызывает UE_LOGF(LogAxFTranslator, Error, "Failed to properly split Interchange payload key!")
289   Возвращает {}
293 Объявляет — FString JSONString;
294 Объявляет — FString JSONFilePath = FPaths::Combine(BasePath, JSONFileName);
295 Если (!FPaths::IsUnderDirectory(JSONFilePath, BasePath))
297   Вызывает UE_LOGF(LogAxFTranslator, Error, "JSON file %ls is not under the directory %ls", *JSONFileName, *BasePath)
298   Возвращает {}
300 Если (!FFileHelper::LoadFileToString(JSONString, *JSONFilePath))
302   Вызывает UE_LOGF(LogAxFTranslator, Error, "Failed to read JSON file at %ls", *JSONFilePath)
303   Возвращает {}
306 Объявляет — TSharedPtr<FJsonObject> JSON;
307 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JSONString);
308 Если (!FJsonSerializer::Deserialize(Reader, JSON))
310   Вызывает UE_LOGF(LogAxFTranslator, Error, "Failed to deserialize JSON read from file at %ls", *JSONFilePath)
311   Возвращает {}
314 Объявляет — TSharedPtr<TArray<uint8>> ByteArray(new TArray<uint8>());
315 Объявляет — FString TexturePath = FPaths::Combine(BasePath, LocalTexturePath);
316 Если (!FPaths::IsUnderDirectory(TexturePath, BasePath))
318   Вызывает UE_LOGF(LogAxFTranslator, Error, "Texture file file %ls is not under the directory %ls", *TexturePath, *BasePath)
319   Возвращает {}
321 Если (!FFileHelper::LoadFileToArray(*ByteArray, *TexturePath))
323   Вызывает UE_LOGF(LogAxFTranslator, Error, "Failed to load texture from file: %ls", *TexturePath)
324   Возвращает {}
327 Объявляет — FImage RawImage;
328 Если (FImageUtils::DecompressImage(ByteArray->GetData(), ByteArray->Num(), RawImage))
330   Объявляет — int32 Width = RawImage.GetWidth();
331   Объявляет — int32 Height = RawImage.GetHeight();
333   Объявляет — ETextureSourceFormat SourceFormat;
334   Если (RawImage.Format == ERawImageFormat::G8)
336     Записывает в SourceFormat значение TSF_G8
338   Иначе
338     Если (RawImage.Format == ERawImageFormat::BGRA8)
340       Записывает в SourceFormat значение TSF_BGRA8
342     Иначе
342       Если (RawImage.Format == ERawImageFormat::R32F)
344         Записывает в SourceFormat значение TSF_R32F
346       Иначе
346         Если (RawImage.Format == ERawImageFormat::RGBA32F)
348           Записывает в SourceFormat значение TSF_RGBA32F
350         Иначе
352           Вызывает UE_LOGF(LogAxFTranslator, Warning, "Unsupported number of channels!")
353           Возвращает {}
356   Объявляет — UE::Interchange::FImportImage Image;
357   Вызывает Image.Init2DWithParams(Width, Height, SourceFormat, false)
358   Вызывает FMemory::Memcpy(Image.RawData.GetData(), RawImage.RawData.GetData(), RawImage.RawData.NumBytes())
360   Возвращает Image
362 Иначе
364   Вызывает UE_LOGF(LogAxFTranslator, Error, "Texture asset could not be created: %ls", *TexturePath)
365   Возвращает {}
```

<a id="sym-251886"></a>

## UAxFTranslator::SupportCompressedTexturePayloadData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFTranslator.cpp, строка 369 · function

```
bool UAxFTranslator::SupportCompressedTexturePayloadData() const
```

Возвращает результат IInterchangeTexturePayloadInterface::SupportCompressedTexturePayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает IInterchangeTexturePayloadInterface::SupportCompressedTexturePayloadData()
```

<a id="sym-251887"></a>

## UAxFTranslator::GetCompressedTexturePayloadData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/AxFTranslator.cpp, строка 375 · function

```
TOptional<UE::Interchange::FImportImage> UAxFTranslator::GetCompressedTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

Возвращает результат IInterchangeTexturePayloadInterface::GetCompressedTexturePayloadData с аргументами PayloadKey, AlternateTexturePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–379

```
378 Возвращает IInterchangeTexturePayloadInterface::GetCompressedTexturePayloadData(PayloadKey, AlternateTexturePath)
```

<a id="sym-251888"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/InterchangeAxF.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeAxF)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-251889"></a>

## FInterchangeAxFModule::StartupModule

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/InterchangeAxF.cpp, строка 18 · function

```
void FInterchangeAxFModule::StartupModule()
```

AST · строки 18–77

```
20 Объявляет — auto RegisterItems = []() { UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager(); // Register the translators InterchangeManager.RegisterTranslator(UAxFTranslator::StaticClass()); // Add X-Rite's AxF translator to the Interchange engine's pipeline set if (UInterchangeProjectSettings* ProjectSettings = GetMutableDefault<UInterchangeProjectSettings>()) { bool bPipelinesWereAdded = false; FInterchangeContentImportSettings& AssetImportSettings = ProjectSettings->ContentImportSettings; if (AssetImportSettings.DefaultPipelineStackOverride.Contains(EInterchangeTranslatorAssetType::Materials)) { const FName DefaultMaterialsStack = AssetImportSettings.DefaultPipelineStackOverride[EInterchangeTranslatorAssetType::Materials]; if (AssetImportSettings.PipelineStacks.Contains(DefaultMaterialsStack)) { FInterchangeTranslatorPipelines TranslatorPipeplines; TranslatorPipeplines.Translator = TSoftClassPtr<UInterchangeTranslatorBase>(UAxFTranslator::StaticClass()); TranslatorPipeplines.Pipelines.Add(FSoftObjectPath(TEXT("/InterchangeAxF/AxFInterchangePipeline.AxFInterchangePipeline"))); { FInterchangePipelineStack& PipelineStack = AssetImportSettings.PipelineStacks[DefaultMaterialsStack]; PipelineStack.PerTranslatorPipelines.Add(TranslatorPipeplines); } bPipelinesWereAdded = true; UE_LOGF(LogInterchangeAxF, Log, "Interchange AxF's pipelines added to default Material pipeline stack, %ls", *DefaultMaterialsStack.ToString()); } } if (!AssetImportSettings.ShowImportDialogOverride.Contains(EInterchangeTranslatorAssetType::Materials)) { FInterchangePerTranslatorDialogOverride AxFTranslatorImportDialogOverride{}; AxFTranslatorImportDialogOverride.Translator = TSoftClassPtr<UInterchangeTranslatorBase>(UAxFTranslator::StaticClass()); AxFTranslatorImportDialogOverride.bShowImportDialog = false; AxFTranslatorImportDialogOverride.bShowReimportDialog = false; FInterchangeDialogOverride& DialogOverride = AssetImportSettings.ShowImportDialogOverride.FindOrAdd(EInterchangeTranslatorAssetType::Materials); DialogOverride.PerTranslatorImportDialogOverride.Add(AxFTranslatorImportDialogOverride); } if (!bPipelinesWereAdded) { UE_LOGF(LogInterchangeAxF, Warning, "Cannot find Interchange default Materials' stack to add pipelines. Interchange AxF material import may not work properly."); } } };
69 Если (GEngine)
71   Вызывает RegisterItems()
73 Иначе
75   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterItems)
```

<a id="sym-251890"></a>

## FInterchangeAxFModule::StartupModule::__anon4d784db40102

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/InterchangeAxF.cpp, строка 21 · function

```
FInterchangeAxFModule::StartupModule::__anon4d784db40102()
```

Лямбда AST · строки 21–67

```
20 Захват лямбды — []
22 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
25 Вызывает InterchangeManager.RegisterTranslator(UAxFTranslator::StaticClass())
28 Если (UInterchangeProjectSettings* ProjectSettings = GetMutableDefault<UInterchangeProjectSettings>())
30   Объявляет — bool bPipelinesWereAdded = false;
31   Объявляет — FInterchangeContentImportSettings& AssetImportSettings = ProjectSettings->ContentImportSettings;
33   Если (AssetImportSettings.DefaultPipelineStackOverride.Contains(EInterchangeTranslatorAssetType::Materials))
35     Объявляет — const FName DefaultMaterialsStack = AssetImportSettings.DefaultPipelineStackOverride[EInterchangeTranslatorAssetType::Materials];
37     Если (AssetImportSettings.PipelineStacks.Contains(DefaultMaterialsStack))
39       Объявляет — FInterchangeTranslatorPipelines TranslatorPipeplines;
40       Записывает в TranslatorPipeplines.Translator значение TSoftClassPtr<UInterchangeTranslatorBase>(UAxFTranslator::StaticClass())
41       Вызывает TranslatorPipeplines.Pipelines.Add(FSoftObjectPath(TEXT("/InterchangeAxF/AxFInterchangePipeline.AxFInterchangePipeline")))
43       Объявляет — FInterchangePipelineStack& PipelineStack = AssetImportSettings.PipelineStacks[DefaultMaterialsStack];
44       Вызывает PipelineStack.PerTranslatorPipelines.Add(TranslatorPipeplines)
47       Записывает в bPipelinesWereAdded значение true
48       Вызывает UE_LOGF(LogInterchangeAxF, Log, "Interchange AxF's pipelines added to default Material pipeline stack, %ls", *DefaultMaterialsStack.ToString())
52   Если (!AssetImportSettings.ShowImportDialogOverride.Contains(EInterchangeTranslatorAssetType::Materials))
54     Объявляет — FInterchangePerTranslatorDialogOverride AxFTranslatorImportDialogOverride{};
55     Записывает в AxFTranslatorImportDialogOverride.Translator значение TSoftClassPtr<UInterchangeTranslatorBase>(UAxFTranslator::StaticClass())
56     Записывает в AxFTranslatorImportDialogOverride.bShowImportDialog значение false
57     Записывает в AxFTranslatorImportDialogOverride.bShowReimportDialog значение false
58     Объявляет — FInterchangeDialogOverride& DialogOverride = AssetImportSettings.ShowImportDialogOverride.FindOrAdd(EInterchangeTranslatorAssetType::Materials);
59     Вызывает DialogOverride.PerTranslatorImportDialogOverride.Add(AxFTranslatorImportDialogOverride)
62   Если (!bPipelinesWereAdded)
64     Вызывает UE_LOGF(LogInterchangeAxF, Warning, "Cannot find Interchange default Materials' stack to add pipelines. Interchange AxF material import may not work properly.")
```

<a id="sym-251891"></a>

## FInterchangeAxFModule::ShutdownModule

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Private/InterchangeAxF.cpp, строка 81 · function

```
void FInterchangeAxFModule::ShutdownModule()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-251892"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAxFInterchangePipeline,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-251893"></a>

## UAxFInterchangePipeline::UAxFInterchangePipeline

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 41 · prototype

```
UAxFInterchangePipeline::UAxFInterchangePipeline()
```

[Разбор связанной реализации](symbols-0252.md#sym-251862)

<a id="sym-251894"></a>

## UAxFInterchangePipeline::ExecutePipeline

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 58 · prototype

```
void UAxFInterchangePipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,TArray<UInterchangeSourceData * > const & SourceDatas,FString const & ContentBasePath)
```

[Разбор связанной реализации](symbols-0252.md#sym-251863)

<a id="sym-251895"></a>

## UAxFInterchangePipeline::ExecutePostImportPipeline

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 62 · prototype

```
void UAxFInterchangePipeline::ExecutePostImportPipeline(UInterchangeBaseNodeContainer const * BaseNodeContainer,FString const & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0252.md#sym-251866)

<a id="sym-251896"></a>

## UAxFInterchangePipeline::ExecutePostFactoryPipeline

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 66 · prototype

```
void UAxFInterchangePipeline::ExecutePostFactoryPipeline(UInterchangeBaseNodeContainer const * BaseNodeContainer,FString const & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0252.md#sym-251868)

<a id="sym-251897"></a>

## UAxFInterchangePipeline::AdjustSettingsForContext

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 70 · prototype

```
void UAxFInterchangePipeline::AdjustSettingsForContext(FInterchangePipelineContextParams const & ContextParams)
```

[Разбор связанной реализации](symbols-0252.md#sym-251869)

<a id="sym-251898"></a>

## UAxFInterchangePipeline::CreateSpecularProfileFactoryNode

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 75 · prototype

```
void UAxFInterchangePipeline::CreateSpecularProfileFactoryNode(const UInterchangeSpecularProfileNode * SpecularProfileNode,UInterchangeBaseNodeContainer * BaseNodeContainer,TObjectPtr<UAxFMaterialObjectNode> AxFNode)
```

[Разбор связанной реализации](symbols-0252.md#sym-251871)

Комментарий исходника

```
NOTE: This is a copied and modified version of UInterchangeGenericMaterialPipeline::CreateSpecularProfileFactoryNode().
This would be handled automatically, but for now the compromise is to just do what the Generic Material Pipeline does,
in order to remove it as a dependency in the Interchange Pipeline Stack.
```

<a id="sym-251899"></a>

## UAxFInterchangePipeline::PreDialogCleanup

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 78 · prototype

```
void UAxFInterchangePipeline::PreDialogCleanup(FName const PipelineStackName)
```

[Разбор связанной реализации](symbols-0252.md#sym-251872)

<a id="sym-251900"></a>

## UAxFInterchangePipeline::IsSettingsAreValid

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 80 · prototype

```
bool UAxFInterchangePipeline::IsSettingsAreValid(TOptional<FText> & OutInvalidReason) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251873)

<a id="sym-251901"></a>

## UAxFInterchangePipeline::FilterPropertiesFromTranslatedData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 82 · prototype

```
void UAxFInterchangePipeline::FilterPropertiesFromTranslatedData(UInterchangeBaseNodeContainer * InBaseNodeContainer)
```

[Разбор связанной реализации](symbols-0252.md#sym-251874)

<a id="sym-251902"></a>

## UAxFInterchangePipeline::GetSupportAssetClasses

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFInterchangePipeline.h, строка 84 · prototype

```
void UAxFInterchangePipeline::GetSupportAssetClasses(TArray<UClass * > & PipelineSupportAssetClasses) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251875)

<a id="sym-251903"></a>

## UE::Interchange::FAxFMaterialObjectData::~FAxFMaterialObjectData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 30 · prototype

```
UE::Interchange::FAxFMaterialObjectData::~FAxFMaterialObjectData()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-251904"></a>

## UE::Interchange::FAxFMaterialObjectData::FAxFMaterialObjectData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 31 · prototype

```
UE::Interchange::FAxFMaterialObjectData::FAxFMaterialObjectData()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-251905"></a>

## UE::Interchange::FAxFMaterialObjectData::FAxFMaterialObjectData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 32 · prototype

```
UE::Interchange::FAxFMaterialObjectData::FAxFMaterialObjectData(FAxFMaterialObjectData &&)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-251906"></a>

## UE::Interchange::FAxFMaterialObjectData::operator =

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 33 · prototype

```
FAxFMaterialObjectData & UE::Interchange::FAxFMaterialObjectData::operator =(FAxFMaterialObjectData &&)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-251907"></a>

## UE::Interchange::FAxFMaterialObjectData::FAxFMaterialObjectData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 34 · prototype

```
UE::Interchange::FAxFMaterialObjectData::FAxFMaterialObjectData(const FAxFMaterialObjectData &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-251908"></a>

## UE::Interchange::FAxFMaterialObjectData::operator =

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 35 · prototype

```
FAxFMaterialObjectData & UE::Interchange::FAxFMaterialObjectData::operator =(const FAxFMaterialObjectData &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-251909"></a>

## UAxFMaterialObjectNode::UAxFMaterialObjectNode

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 48 · prototype

```
UAxFMaterialObjectNode::UAxFMaterialObjectNode()
```

[Разбор связанной реализации](symbols-0252.md#sym-251876)

<a id="sym-251910"></a>

## UAxFMaterialObjectNode::InitializeAxFMaterialObjectNode

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 52 · prototype

```
void UAxFMaterialObjectNode::InitializeAxFMaterialObjectNode(const FString & UniqueID,const FString & DisplayLabel)
```

[Разбор связанной реализации](symbols-0252.md#sym-251877)

<a id="sym-251911"></a>

## UAxFMaterialObjectNode::GetTypeName

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 54 · prototype

```
FString UAxFMaterialObjectNode::GetTypeName() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251878)

<a id="sym-251912"></a>

## UAxFMaterialObjectNode::GetPayloadKey

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 56 · prototype

```
const TOptional<FString> UAxFMaterialObjectNode::GetPayloadKey() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251879)

<a id="sym-251913"></a>

## UAxFMaterialObjectNode::SetPayloadKey

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFMaterialObjectNode.h, строка 58 · prototype

```
void UAxFMaterialObjectNode::SetPayloadKey(const FString & PayloadKey)
```

[Разбор связанной реализации](symbols-0252.md#sym-251880)

<a id="sym-251914"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFTranslator.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAxFTranslator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-251915"></a>

## UAxFTranslator::CanImportSourceData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFTranslator.h, строка 28 · prototype

```
bool UAxFTranslator::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251882)

<a id="sym-251916"></a>

## UAxFTranslator::GetSupportedFormats

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFTranslator.h, строка 30 · prototype

```
TArray<FString> UAxFTranslator::GetSupportedFormats() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251883)

<a id="sym-251917"></a>

## UAxFTranslator::GetSupportedAssetTypes

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFTranslator.h, строка 32 · function

```
EInterchangeTranslatorAssetType UAxFTranslator::GetSupportedAssetTypes() const
```

AST · строки 32–35

```
34 Возвращает EInterchangeTranslatorAssetType::Materials
```

<a id="sym-251918"></a>

## UAxFTranslator::Translate

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFTranslator.h, строка 37 · prototype

```
bool UAxFTranslator::Translate(UInterchangeBaseNodeContainer & BaseNodeContainer) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251884)

<a id="sym-251919"></a>

## UAxFTranslator::GetTexturePayloadData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFTranslator.h, строка 40 · prototype

```
TOptional<UE::Interchange::FImportImage> UAxFTranslator::GetTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251885)

Комментарий исходника

```
IInterchangeTexturePayloadInterface
```

<a id="sym-251920"></a>

## UAxFTranslator::SupportCompressedTexturePayloadData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFTranslator.h, строка 41 · prototype

```
bool UAxFTranslator::SupportCompressedTexturePayloadData() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251886)

<a id="sym-251921"></a>

## UAxFTranslator::GetCompressedTexturePayloadData

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/AxFTranslator.h, строка 42 · prototype

```
TOptional<UE::Interchange::FImportImage> UAxFTranslator::GetCompressedTexturePayloadData(const FString & PayloadKey,TOptional<FString> & AlternateTexturePath) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251887)

<a id="sym-251922"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/InterchangeAxF.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInterchangeAxF,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-251923"></a>

## FInterchangeAxFModule::StartupModule

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/InterchangeAxF.h, строка 15 · prototype

```
void FInterchangeAxFModule::StartupModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251889)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-251924"></a>

## FInterchangeAxFModule::ShutdownModule

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/Public/InterchangeAxF.h, строка 16 · prototype

```
void FInterchangeAxFModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251891)

<a id="sym-251925"></a>

## FIrisModule::StartupModule

Plugins/Experimental/Iris/Source/Iris/Private/Iris/IrisModule.cpp, строка 8 · function

```
void FIrisModule::StartupModule()
```

AST · строки 8–11

```
10 Вызывает FModuleManager::Get().LoadModule("IrisCore", ELoadModuleFlags::None)
```

<a id="sym-251926"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Iris/Source/Iris/Private/Iris/IrisModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FIrisModule,Iris)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-251927"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/JWT/Source/JWT/Private/IJwt.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogJwt)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-251928"></a>

## FJwt::StartupModule

Plugins/Experimental/JWT/Source/JWT/Private/IJwt.cpp, строка 12 · prototype

```
void FJwt::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-251929"></a>

## FJwt::ShutdownModule

Plugins/Experimental/JWT/Source/JWT/Private/IJwt.cpp, строка 13 · prototype

```
void FJwt::ShutdownModule()
```

[Разбор связанной реализации](symbols-0252.md#sym-251931)

<a id="sym-251930"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/JWT/Source/JWT/Private/IJwt.cpp, строка 16 · function

```
IMPLEMENT_MODULE(FJwt,JWT)
```

Границы Ctags · строки 16–23

```
21 Пустое тело функции.
```

<a id="sym-251931"></a>

## FJwt::ShutdownModule

Plugins/Experimental/JWT/Source/JWT/Private/IJwt.cpp, строка 26 · function

```
void FJwt::ShutdownModule()
```

AST · строки 26–30

```
27 Пустое тело функции.
```

<a id="sym-251932"></a>

## UE::JWT::FromString

Plugins/Experimental/JWT/Source/JWT/Private/IJwt.cpp, строка 35 · function

```
TOptional<FJsonWebToken> UE::JWT::FromString(const FStringView InEncodedJsonWebToken)
```

Возвращает результат FJsonWebToken::FromString с аргументами InEncodedJsonWebToken. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FJsonWebToken::FromString(InEncodedJsonWebToken)
```

<a id="sym-251933"></a>

## UE::JWT::FromString

Plugins/Experimental/JWT/Source/JWT/Private/IJwt.cpp, строка 41 · function

```
bool UE::JWT::FromString(const FStringView InEncodedJsonWebToken,FJsonWebToken & OutJsonWebToken)
```

Возвращает результат FJsonWebToken::FromString с аргументами InEncodedJsonWebToken, OutJsonWebToken. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FJsonWebToken::FromString(InEncodedJsonWebToken, OutJsonWebToken)
```

<a id="sym-251934"></a>

## FJsonWebToken::DumpJsonObject

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 30 · function

```
void FJsonWebToken::DumpJsonObject(const FJsonObject & InJsonObject)
```

AST · строки 30–83

```
32 Если (!UE_LOG_ACTIVE(LogJwt, VeryVerbose))
34   Завершает вызов без значения
37 Вызывает UE_LOGF(LogJwt, VeryVerbose, "size=%d, fields:", InJsonObject.Values.Num())
39 Перебор — for (const TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>::ElementType& Pair : InJsonObject.Values)
41   Объявляет — const FJsonObject::FStringType& Name = Pair.Key;
42   Объявляет — const TSharedPtr<FJsonValue>& Value = Pair.Value;
44   Если (!Value)
46     Вызывает UE_LOGF(LogJwt, VeryVerbose, "  %ls [undefined]", *Name)
47     Переходит к следующей итерации — continue;
50   Если (Value->IsNull())
52     Вызывает UE_LOGF(LogJwt, VeryVerbose, "  %ls [null]", *Name)
53     Переходит к следующей итерации — continue;
58   Объявляет — FString OutString;
59   Если (Value->TryGetString(OutString))
61     Вызывает UE_LOGF(LogJwt, VeryVerbose, "  %ls: %ls", *Name, *OutString)
62     Переходит к следующей итерации — continue;
65   Объявляет — const TArray< TSharedPtr<FJsonValue> >* OutArray = nullptr;
66   Если (Value->TryGetArray(OutArray))
68     Вызывает UE_LOGF(LogJwt, VeryVerbose, "  %ls [array, len=%d]", *Name, OutArray->Num())
69     Переходит к следующей итерации — continue;
72   Объявляет — const TSharedPtr<FJsonObject>* OutObject = nullptr;
73   Если (Value->TryGetObject(OutObject))
75     Объявляет — const int32 Length = (*OutObject).IsValid() ? (*OutObject)->Values.Num() : 0;
77     Вызывает UE_LOGF(LogJwt, VeryVerbose, "  %ls [object, len=%d]", *Name, Length)
78     Переходит к следующей итерации — continue;
81   Вызывает UE_LOGF(LogJwt, VeryVerbose, "  %ls [unknown type])", *Name)
```

<a id="sym-251935"></a>

## FJsonWebToken::FromJson

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 86 · function

```
TSharedPtr<FJsonObject> FJsonWebToken::FromJson(const FString & InJsonStr)
```

AST · строки 86–107

```
88 Объявляет — TSharedRef<TJsonReader<> > Reader = TJsonReaderFactory<>::Create(InJsonStr);
90 Объявляет — TSharedPtr<FJsonObject> JsonObject;
91 Объявляет — const bool bDeserializeOk = FJsonSerializer::Deserialize(Reader, JsonObject);
93 Если (!bDeserializeOk)
95   Вызывает UE_LOGF(LogJwt, VeryVerbose, "deserialization of JWT failed")
97 Иначе
97   Если (!JsonObject.IsValid())
99     Вызывает UE_LOGF(LogJwt, VeryVerbose, "no custom properties in JWT")
101   Иначе
103     Вызывает DumpJsonObject(*JsonObject.Get())
106 Возвращает JsonObject
```

<a id="sym-251936"></a>

## FJsonWebToken::ParseEncodedJson

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 109 · function

```
TSharedPtr<FJsonObject> FJsonWebToken::ParseEncodedJson(const FStringView InEncodedJson)
```

AST · строки 109–120

```
111 Объявляет — TSharedPtr<FJsonObject> ParsedObj;
113 Объявляет — FString DecodedJson;
114 Если (FJwtUtils::Base64UrlDecode(InEncodedJson, DecodedJson))
116   Записывает в ParsedObj значение FromJson(DecodedJson)
119 Возвращает ParsedObj
```

<a id="sym-251937"></a>

## FJsonWebToken::FromString

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 122 · function

```
bool FJsonWebToken::FromString(const FStringView InEncodedJsonWebToken,FJsonWebToken & OutJsonWebToken)
```

AST · строки 122–133

```
124 Объявляет — TOptional<FJsonWebToken> JsonWebToken = FromString(InEncodedJsonWebToken);
126 Если (!JsonWebToken.IsSet())
128   Возвращает false
131 Записывает в OutJsonWebToken значение MoveTemp(JsonWebToken.GetValue())
132 Возвращает true
```

<a id="sym-251938"></a>

## FJsonWebToken::FromString

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 135 · function

```
TOptional<FJsonWebToken> FJsonWebToken::FromString(const FStringView InEncodedJsonWebToken)
```

AST · строки 135–205

```
138 Если (Algo::Count(InEncodedJsonWebToken, TEXT('.')) != 2)
140   Вызывает UE_LOGF(LogJwt, Verbose, "[FJsonWebToken::FromString] Failed. Token is not in {header}.{payload}.[{signature}] form.")
141   Возвращает {}
145 Объявляет — FStringView EncodedHeader;
146 Объявляет — FStringView EncodedPayload;
147 Объявляет — FStringView SignaturePart;
148 Если (!FJwtUtils::SplitEncodedJsonWebTokenString(InEncodedJsonWebToken, EncodedHeader, EncodedPayload, SignaturePart))
150   Возвращает {}
154 Объявляет — FString EncodedHeaderPayload = FString::Printf(TEXT("%s.%s"), *FString(EncodedHeader), *FString(EncodedPayload));
158 Вызывает UE_LOGF(LogJwt, VeryVerbose, "[FJsonWebToken::FromString] Parsing JWT header.")
159 Объявляет — const TSharedPtr<FJsonObject> HeaderPtr = ParseEncodedJson(EncodedHeader);
160 Если (!HeaderPtr)
162   Вызывает UE_LOGF(LogJwt, Verbose, "[FJsonWebToken::FromString] Failed to decode and parse the header.")
163   Возвращает {}
167 Вызывает UE_LOGF(LogJwt, VeryVerbose, "[FJsonWebToken::FromString] Parsing JWT payload.")
168 Объявляет — const TSharedPtr<FJsonObject> PayloadPtr = ParseEncodedJson(EncodedPayload);
169 Если (!PayloadPtr)
171   Вызывает UE_LOGF(LogJwt, Verbose, "[FJsonWebToken::FromString] Failed to decode and parse the payload.")
172   Возвращает {}
176 Объявляет — TOptional<TArray<uint8>> Signature;
178 Если (!SignaturePart.IsEmpty())
180   Вызывает UE_LOGF(LogJwt, VeryVerbose, "[FJsonWebToken::FromString] Decoding JWT signature.")
182   Объявляет — TArray<uint8> SignatureBytes;
184   Если (!FJwtUtils::Base64UrlDecode(SignaturePart, SignatureBytes))
186     Вызывает UE_LOGF(LogJwt, Verbose, "[FJsonWebToken::FromString] Failed to decode the signature.")
187     Возвращает {}
190   Записывает в Signature значение MoveTemp(SignatureBytes)
193 Объявляет — const FJsonWebToken JsonWebToken(EncodedHeaderPayload, HeaderPtr.ToSharedRef(), PayloadPtr.ToSharedRef(), Signature);
197 Объявляет — FString Type;
198 Если (JsonWebToken.GetType(Type) && (Type != TYPE_VALUE_JWT))
200   Вызывает UE_LOGF(LogJwt, Verbose, "[FJsonWebToken::FromString] Failed. Type field exists but is not JWT: \"%ls\"", *Type)
201   Возвращает {}
204 Возвращает JsonWebToken
```

<a id="sym-251939"></a>

## FJsonWebToken::FJsonWebToken

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 208 · function

```
FJsonWebToken::FJsonWebToken(const FStringView InEncodedHeaderPayload,const TSharedRef<FJsonObject> & InHeaderPtr,const TSharedRef<FJsonObject> & InPayloadPtr,const TOptional<TArray<uint8>> & InSignature)
```

AST · строки 208–219

```
214 Инициализирует — : EncodedHeaderPayload(InEncodedHeaderPayload) , Header(InHeaderPtr) , Payload(InPayloadPtr) , Signature(InSignature)
218 Пустое тело функции.
```

<a id="sym-251940"></a>

## FJsonWebToken::GetType

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 221 · function

```
bool FJsonWebToken::GetType(FString & OutValue) const
```

Возвращает результат Header->TryGetStringField с аргументами HEADER_TYPE, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает Header->TryGetStringField(HEADER_TYPE, OutValue)
```

<a id="sym-251941"></a>

## FJsonWebToken::GetKeyId

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 226 · function

```
bool FJsonWebToken::GetKeyId(FString & OutValue) const
```

Возвращает результат Header->TryGetStringField с аргументами HEADER_KEY_ID, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает Header->TryGetStringField(HEADER_KEY_ID, OutValue)
```

<a id="sym-251942"></a>

## FJsonWebToken::GetAlgorithm

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 231 · function

```
bool FJsonWebToken::GetAlgorithm(FString & OutValue) const
```

Возвращает результат Header->TryGetStringField с аргументами HEADER_ALGORITHM, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает Header->TryGetStringField(HEADER_ALGORITHM, OutValue)
```

<a id="sym-251943"></a>

## FJsonWebToken::GetIssuer

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 236 · function

```
bool FJsonWebToken::GetIssuer(FString & OutValue) const
```

Возвращает результат Payload->TryGetStringField с аргументами CLAIM_ISSUER, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает Payload->TryGetStringField(CLAIM_ISSUER, OutValue)
```

<a id="sym-251944"></a>

## FJsonWebToken::GetIssuedAt

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 241 · function

```
bool FJsonWebToken::GetIssuedAt(int64 & OutValue) const
```

Возвращает результат Payload->TryGetNumberField с аргументами CLAIM_ISSUED_AT, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает Payload->TryGetNumberField(CLAIM_ISSUED_AT, OutValue)
```

<a id="sym-251945"></a>

## FJsonWebToken::GetExpiration

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 246 · function

```
bool FJsonWebToken::GetExpiration(int64 & OutValue) const
```

Возвращает результат Payload->TryGetNumberField с аргументами CLAIM_EXPIRATION, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает Payload->TryGetNumberField(CLAIM_EXPIRATION, OutValue)
```

<a id="sym-251946"></a>

## FJsonWebToken::GetNotBefore

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 251 · function

```
bool FJsonWebToken::GetNotBefore(int64 & OutValue) const
```

Возвращает результат Payload->TryGetNumberField с аргументами CLAIM_NOT_BEFORE, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает Payload->TryGetNumberField(CLAIM_NOT_BEFORE, OutValue)
```

<a id="sym-251947"></a>

## FJsonWebToken::GetSubject

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 256 · function

```
bool FJsonWebToken::GetSubject(FString & OutValue) const
```

Возвращает результат Payload->TryGetStringField с аргументами CLAIM_SUBJECT, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает Payload->TryGetStringField(CLAIM_SUBJECT, OutValue)
```

<a id="sym-251948"></a>

## FJsonWebToken::GetAudience

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 261 · function

```
bool FJsonWebToken::GetAudience(FString & OutValue) const
```

Возвращает результат Payload->TryGetStringField с аргументами CLAIM_AUDIENCE, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает Payload->TryGetStringField(CLAIM_AUDIENCE, OutValue)
```

<a id="sym-251949"></a>

## FJsonWebToken::GetStringClaim

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 266 · function

```
bool FJsonWebToken::GetStringClaim(const FString & InName,FString & OutValue) const
```

Возвращает результат Payload->TryGetStringField с аргументами InName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает Payload->TryGetStringField(InName, OutValue)
```

<a id="sym-251950"></a>

## FJsonWebToken::GetClaim

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 271 · function

```
bool FJsonWebToken::GetClaim(const FStringView InName,TSharedPtr<FJsonValue> & OutClaim) const
```

AST · строки 271–275

```
273 Записывает в OutClaim значение Payload->TryGetField(FString(InName))
274 Возвращает OutClaim.IsValid()
```

<a id="sym-251951"></a>

## FJsonWebToken::HasExpired

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 278 · function

```
bool FJsonWebToken::HasExpired() const
```

AST · строки 278–293

```
280 Объявляет — int64 ExpirationTimestamp = 0;
282 Если (!GetExpiration(ExpirationTimestamp))
284   Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::HasExpired] Could not get expiration timestamp.")
286   Возвращает false
289 Объявляет — const FDateTime Now = FDateTime::UtcNow();
290 Объявляет — const FDateTime TimeExpires = FDateTime::FromUnixTimestamp(ExpirationTimestamp);
292 Возвращает Now > TimeExpires
```

<a id="sym-251952"></a>

## FJsonWebToken::Verify

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 296 · function

```
bool FJsonWebToken::Verify() const
```

AST · строки 296–300

```
298 Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::Verify] JWT signature verification is not implemented yet and will always return false.")
299 Возвращает false
```

<a id="sym-251953"></a>

## FJsonWebToken::Verify

Plugins/Experimental/JWT/Source/JWT/Private/JsonWebToken.cpp, строка 303 · function

```
bool FJsonWebToken::Verify(const IJwtAlgorithm & Algorithm,const FStringView ExpectedIssuer) const
```

AST · строки 303–407

```
307 Если (!Signature.IsSet())
309   Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::Verify] No signature to verify.")
312   Возвращает false
315 Объявляет — FString IndicatedAlgorithm;
318 Если (!GetAlgorithm(IndicatedAlgorithm))
320   Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::Verify] Could not get token's algorithm.")
323   Возвращает false
327 Если (Algorithm.GetAlgString() != IndicatedAlgorithm)
329   Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::Verify] Algorithms don't match.")
332   Возвращает false
335 Объявляет — TArray<uint8> EncodedHeaderPayloadBytes;
336 Вызывает FJwtUtils::StringViewToBytes(EncodedHeaderPayload, EncodedHeaderPayloadBytes)
339 Если (!Algorithm.VerifySignature(EncodedHeaderPayloadBytes, Signature.GetValue()))
341   Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::Verify] Signature verification failed.")
344   Возвращает false
347 Объявляет — FString Issuer;
350 Если (!GetIssuer(Issuer))
352   Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::Verify] Issuer not set.")
355   Возвращает false
359 Если (ExpectedIssuer != FStringView(Issuer))
361   Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::Verify] Issuer does not match expected issuer.")
364   Возвращает false
367 Объявляет — int64 IssuedAt = 0, Expiration = 0;
370 Если (!GetIssuedAt(IssuedAt) || !GetExpiration(Expiration))
372   Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::Verify] IssuedAt or Expiration timestamp is not set.")
375   Возвращает false
378 Объявляет — const FDateTime Now = FDateTime::UtcNow();
379 Объявляет — const FDateTime TimeIssuedAt = FDateTime::FromUnixTimestamp(IssuedAt);
382 Если (TimeIssuedAt >= Now || HasExpired())
384   Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::Verify] Token not valid or has expired already.")
387   Возвращает false
390 Объявляет — int64 NotBefore = 0;
393 Если (GetNotBefore(NotBefore))
395   Объявляет — const FDateTime TimeNotBefore = FDateTime::FromUnixTimestamp(NotBefore);
397   Если (TimeNotBefore >= Now)
399     Вызывает UE_LOGF(LogJwt, Error, "[FJsonWebToken::Verify] Token not valid yet.")
402     Возвращает false
406 Возвращает true
```

<a id="sym-251954"></a>

## FJwtAlgorithm_RS256::FJwtAlgorithm_RS256

Plugins/Experimental/JWT/Source/JWT/Private/JwtAlgorithms.cpp, строка 6 · function

```
FJwtAlgorithm_RS256::FJwtAlgorithm_RS256()
```

AST · строки 6–9

```
8 Записывает в EncryptionContext значение FJwtUtils::GetEncryptionContext()
```

<a id="sym-251955"></a>

## FJwtAlgorithm_RS256::~FJwtAlgorithm_RS256

Plugins/Experimental/JWT/Source/JWT/Private/JwtAlgorithms.cpp, строка 12 · function

```
FJwtAlgorithm_RS256::~FJwtAlgorithm_RS256()
```

AST · строки 12–18

```
14 Если (PublicKey)
16   Вызывает DestroyKey(PublicKey)
```

<a id="sym-251956"></a>

## FJwtAlgorithm_RS256::VerifySignature

Plugins/Experimental/JWT/Source/JWT/Private/JwtAlgorithms.cpp, строка 21 · function

```
bool FJwtAlgorithm_RS256::VerifySignature(const TArrayView<const uint8> EncodedMessage,const TArrayView<const uint8> DecodedSignature) const
```

AST · строки 21–40

```
25 Если (!EncryptionContext.IsValid())
27   Возвращает false
30 Объявляет — TArray<uint8> HashedMessage;
33 Если (!EncryptionContext->CalcSHA256(EncodedMessage, HashedMessage))
35   Возвращает false
38 Возвращает EncryptionContext->DigestVerify_RS256( HashedMessage, DecodedSignature, PublicKey)
```

<a id="sym-251957"></a>

## FJwtAlgorithm_RS256::SetPublicKey

Plugins/Experimental/JWT/Source/JWT/Private/JwtAlgorithms.cpp, строка 43 · function

```
bool FJwtAlgorithm_RS256::SetPublicKey(const FStringView InPemKey)
```

AST · строки 43–67

```
45 Если (!EncryptionContext.IsValid())
47   Возвращает false
50 Если (PublicKey)
52   Вызывает DestroyKey(PublicKey)
55 Записывает в PublicKey значение EncryptionContext->GetPublicKey_RSA(InPemKey)
57 Если (!PublicKey)
59   Вызывает UE_LOGF(LogJwt, Error, "[FJwtAlgorithm_RS256::SetPublicKey] " "RSA public key from string is invalid.")
63   Возвращает false
66 Возвращает true
```

<a id="sym-251958"></a>

## FJwtAlgorithm_RS256::DestroyKey

Plugins/Experimental/JWT/Source/JWT/Private/JwtAlgorithms.cpp, строка 70 · function

```
void FJwtAlgorithm_RS256::DestroyKey(void * Key)
```

AST · строки 70–78

```
72 Если (!EncryptionContext.IsValid())
74   Завершает вызов без значения
77 Вызывает EncryptionContext->DestroyKey_RSA(Key)
```

<a id="sym-251959"></a>

## FJwtUtils::GetEncryptionContext

Plugins/Experimental/JWT/Source/JWT/Private/JwtUtils.cpp, строка 9 · function

```
TUniquePtr<FEncryptionContext> FJwtUtils::GetEncryptionContext()
```

AST · строки 9–22

```
11 Объявляет — TUniquePtr<FEncryptionContext> EncryptionContext = IPlatformCrypto::Get().CreateContext();
14 Если (!EncryptionContext.IsValid())
16   Вызывает UE_LOGF(LogJwt, Error, "[JwtUtils::GetEncryptionContext] " "EncryptionContext pointer is invalid.")
21 Возвращает EncryptionContext
```

<a id="sym-251960"></a>

## FJwtUtils::SplitStringView

Plugins/Experimental/JWT/Source/JWT/Private/JwtUtils.cpp, строка 25 · function

```
bool FJwtUtils::SplitStringView(const FStringView InSource,const TCHAR InDelimiter,FStringView & OutLeft,FStringView & OutRight)
```

AST · строки 25–44

```
29 Объявляет — int32 Position = INDEX_NONE;
31 Если (!InSource.FindChar(InDelimiter, Position) || Position == INDEX_NONE)
33   Вызывает UE_LOGF(LogJwt, Error, "[JwtUtils::SplitStringView] " "Could not find delimiter in source string.")
37   Возвращает false
40 Записывает в OutLeft значение InSource.Left(Position)
41 Записывает в OutRight значение InSource.RightChop(Position + 1)
43 Возвращает true
```

<a id="sym-251961"></a>

## FJwtUtils::SplitEncodedJsonWebTokenString

Plugins/Experimental/JWT/Source/JWT/Private/JwtUtils.cpp, строка 47 · function

```
bool FJwtUtils::SplitEncodedJsonWebTokenString(const FStringView InEncodedJsonWebTokenString,FStringView & OutEncodedHeaderPart,FStringView & OutEncodedPayloadPart,FStringView & OutEncodedSignaturePart)
```

AST · строки 47–82

```
51 Объявляет — FStringView Rest;
53 Если (!SplitStringView( InEncodedJsonWebTokenString, TEXT('.'), OutEncodedHeaderPart, Rest))
56   Вызывает UE_LOGF(LogJwt, Error, "[JwtUtils::SplitEncodedJsonWebTokenString] " "Cannot extract header from token string.")
60   Возвращает false
63 Если (!SplitStringView(Rest, TEXT('.'), OutEncodedPayloadPart, OutEncodedSignaturePart))
65   Вызывает UE_LOGF(LogJwt, Error, "[JwtUtils::SplitEncodedJsonWebTokenString] " "Cannot extract payload from token string.")
69   Возвращает false
72 Если (OutEncodedHeaderPart.IsEmpty() || OutEncodedPayloadPart.IsEmpty())
74   Вызывает UE_LOGF(LogJwt, Error, "[JwtUtils::SplitEncodedJsonWebTokenString] " "Empty header and/or payload in token string.")
78   Возвращает false
81 Возвращает true
```

<a id="sym-251962"></a>

## FJwtUtils::Base64UrlDecode

Plugins/Experimental/JWT/Source/JWT/Private/JwtUtils.cpp, строка 85 · function

```
bool FJwtUtils::Base64UrlDecode(const FStringView InSource,FString & OutDest)
```

AST · строки 85–93

```
87 Если (InSource.IsEmpty())
89   Возвращает false
92 Возвращает FBase64::Decode(FString(InSource), OutDest, EBase64Mode::UrlSafe)
```

<a id="sym-251963"></a>

## FJwtUtils::Base64UrlDecode

Plugins/Experimental/JWT/Source/JWT/Private/JwtUtils.cpp, строка 96 · function

```
bool FJwtUtils::Base64UrlDecode(const FStringView InSource,TArray<uint8> & OutDest)
```

AST · строки 96–104

```
98 Если (InSource.IsEmpty())
100   Возвращает false
103 Возвращает FBase64::Decode(FString(InSource), OutDest, EBase64Mode::UrlSafe)
```

<a id="sym-251964"></a>

## FJwtUtils::StringViewToBytes

Plugins/Experimental/JWT/Source/JWT/Private/JwtUtils.cpp, строка 107 · function

```
void FJwtUtils::StringViewToBytes(const FStringView InSource,TArray<uint8> & OutBytes)
```

AST · строки 107–115

```
109 Вызывает OutBytes.Reserve(InSource.Len())
111 Перебор — for (const TCHAR& Ch : InSource)
113   Вызывает OutBytes.Add(static_cast<uint8>(Ch))
```

<a id="sym-251965"></a>

## FJwtVerificationTest::RunTest

Plugins/Experimental/JWT/Source/JWT/Private/Tests/JwtTests.cpp, строка 166 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FJwtVerificationTest,"JWT.Verification",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FJwtVerificationTest::RunTest(const FString & Parameters)
```

AST · строки 166–443

```
168 Объявляет — FJwtAlgorithm_RS256 Verifier;
170 Вызывает AddInfo(TEXT("Starting the JWT verification test ..."))
174 Если (!Verifier.SetPublicKey(TestKeys::PUBLICKEY_RSA))
176   Вызывает AddError(TEXT("Could not set public key."))
177   Возвращает false
181 Объявляет — const FString Issuer = "epicgames.com";
183 Вызывает AddInfo(TEXT("Public key was set."))
187 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_VALID);
190 Если (!Token.IsSet())
192   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_VALID."))
193   Возвращает false
196 Если (!Token->Verify(Verifier, Issuer))
198   Вызывает AddError(TEXT("Could not verify JWT_RS256_VALID."))
199   Возвращает false
203 Вызывает AddInfo(TEXT("Successfully verified JWT_RS256_VALID."))
207 Вызывает AddExpectedError(TEXT("No signature to verify"))
209 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_NO_SIGNATURE);
212 Если (!Token.IsSet())
214   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_NO_SIGNATURE."))
215   Возвращает false
218 Если (Token->Verify(Verifier, Issuer))
220   Вызывает AddError(TEXT("Verified invalid JWT_RS256_NO_SIGNATURE."))
221   Возвращает false
225 Вызывает AddInfo(TEXT("Successfully failed to verify JWT_RS256_NO_SIGNATURE."))
229 Вызывает AddExpectedError(TEXT("Algorithms don't match"))
231 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_NONE_ALGORITHM);
234 Если (!Token.IsSet())
236   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_NONE_ALGORITHM."))
237   Возвращает false
240 Если (Token->Verify(Verifier, Issuer))
242   Вызывает AddError(TEXT("Verified invalid JWT_RS256_NONE_ALGORITHM."))
243   Возвращает false
247 Вызывает AddInfo(TEXT("Successfully failed to verify JWT_RS256_NONE_ALGORITHM."))
251 Вызывает AddExpectedError(TEXT("Signature verification failed"))
252 Вызывает AddExpectedError(TEXT("Signature is invalid"))
254 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_WRONG_SIGNATURE);
257 Если (!Token.IsSet())
259   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_WRONG_SIGNATURE."))
260   Возвращает false
263 Если (Token->Verify(Verifier, Issuer))
265   Вызывает AddError(TEXT("Verified invalid JWT_RS256_WRONG_SIGNATURE."))
266   Возвращает false
270 Вызывает AddInfo(TEXT("Successfully failed to verify JWT_RS256_WRONG_SIGNATURE."))
274 Вызывает AddExpectedError(TEXT("Issuer not set"))
276 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_NO_ISSUER);
279 Если (!Token.IsSet())
281   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_NO_ISSUER."))
282   Возвращает false
285 Если (Token->Verify(Verifier, Issuer))
287   Вызывает AddError(TEXT("Verified invalid JWT_RS256_NO_ISSUER."))
288   Возвращает false
292 Вызывает AddInfo(TEXT("Successfully failed to verify JWT_RS256_NO_ISSUER."))
296 Вызывает AddExpectedError(TEXT("Issuer does not match expected issuer"))
298 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_WRONG_ISSUER);
301 Если (!Token.IsSet())
303   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_WRONG_ISSUER."))
304   Возвращает false
307 Если (Token->Verify(Verifier, Issuer))
309   Вызывает AddError(TEXT("Verified invalid JWT_RS256_WRONG_ISSUER."))
310   Возвращает false
314 Вызывает AddInfo(TEXT("Successfully failed to verify JWT_RS256_WRONG_ISSUER."))
318 Вызывает AddExpectedError(TEXT("Token not valid or has expired already"), EAutomationExpectedErrorFlags::Contains, 2)
321 Вызывает AddExpectedError(TEXT("IssuedAt or Expiration timestamp is not set"), EAutomationExpectedErrorFlags::Contains, 2)
327 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_NO_ISSUEDAT);
330 Если (!Token.IsSet())
332   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_NO_ISSUEDAT."))
333   Возвращает false
336 Если (Token->Verify(Verifier, Issuer))
338   Вызывает AddError(TEXT("Verified invalid JWT_RS256_NO_ISSUEDAT."))
339   Возвращает false
343 Вызывает AddInfo(TEXT("Successfully failed to verify JWT_RS256_NO_ISSUEDAT."))
347 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_FUTURE_ISSUEDAT);
350 Если (!Token.IsSet())
352   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_FUTURE_ISSUEDAT."))
353   Возвращает false
356 Если (Token->Verify(Verifier, Issuer))
358   Вызывает AddError(TEXT("Verified invalid JWT_RS256_FUTURE_ISSUEDAT."))
359   Возвращает false
363 Вызывает AddInfo(TEXT("Successfully failed to verify JWT_RS256_FUTURE_ISSUEDAT."))
367 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_NO_EXPIRATION);
370 Если (!Token.IsSet())
372   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_NO_EXPIRATION."))
373   Возвращает false
376 Если (Token->Verify(Verifier, Issuer))
378   Вызывает AddError(TEXT("Verified invalid JWT_RS256_NO_EXPIRATION."))
379   Возвращает false
383 Вызывает AddInfo(TEXT("Successfully failed to verify JWT_RS256_NO_EXPIRATION."))
387 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_PAST_EXPIRATION);
390 Если (!Token.IsSet())
392   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_PAST_EXPIRATION."))
393   Возвращает false
396 Если (Token->Verify(Verifier, Issuer))
398   Вызывает AddError(TEXT("Verified invalid JWT_RS256_PAST_EXPIRATION."))
399   Возвращает false
403 Вызывает AddInfo(TEXT("Successfully failed to verify JWT_RS256_PAST_EXPIRATION."))
407 Вызывает AddExpectedError(TEXT("Token not valid yet"))
409 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(TestJwts::JWT_RS256_FUTURE_NOTBEFORE);
412 Если (!Token.IsSet())
414   Вызывает AddError(TEXT("Could not parse JWT in JWT_RS256_FUTURE_NOTBEFORE."))
415   Возвращает false
418 Если (Token->Verify(Verifier, Issuer))
420   Вызывает AddError(TEXT("Verified invalid JWT_RS256_FUTURE_NOTBEFORE."))
421   Возвращает false
425 Вызывает AddInfo(TEXT("Successfully failed to verify JWT_RS256_FUTURE_NOTBEFORE."))
429 Объявляет — TOptional<FJsonWebToken> Token = FJsonWebToken::FromString(FString(""));
431 Если (Token.IsSet())
433   Вызывает AddError(TEXT("Empty JWT was parsed."))
434   Возвращает false
438 Вызывает AddInfo(TEXT("Successfully failed to parse empty JWT."))
440 Вызывает AddInfo(TEXT("Successfully completed JWT verification test."))
442 Возвращает true
```

<a id="sym-251966"></a>

## IJwt::Get

Plugins/Experimental/JWT/Source/JWT/Public/IJwt.h, строка 25 · function

```
IJwt & IJwt::Get()
```

Границы Ctags · строки 25–34

```
27 Объявляет — IJwt* const ModulePtr = FModuleManager::GetModulePtr<IJwt>("JWT");
28 Если (ModulePtr)
30   Возвращает *ModulePtr
33 Возвращает FModuleManager::LoadModuleChecked<IJwt>("JWT")
```

<a id="sym-251967"></a>

## IJwt::IsAvailable

Plugins/Experimental/JWT/Source/JWT/Public/IJwt.h, строка 41 · function

```
bool IJwt::IsAvailable()
```

AST · строки 41–44

```
43 Возвращает FModuleManager::Get().IsModuleLoaded("JWT")
```

<a id="sym-251968"></a>

## UE::JWT::FromString

Plugins/Experimental/JWT/Source/JWT/Public/IJwt.h, строка 49 · prototype

```
TOptional<FJsonWebToken> UE::JWT::FromString(const FStringView InEncodedJsonWebToken)
```

[Разбор связанной реализации](symbols-0252.md#sym-251932)

<a id="sym-251969"></a>

## UE::JWT::FromString

Plugins/Experimental/JWT/Source/JWT/Public/IJwt.h, строка 51 · prototype

```
bool UE::JWT::FromString(const FStringView InEncodedJWT,FJsonWebToken & OutJsonWebToken)
```

[Разбор связанной реализации](symbols-0252.md#sym-251933)

<a id="sym-251970"></a>

## FJsonWebToken::FromString

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 28 · prototype

```
UE_API TOptional<FJsonWebToken> FJsonWebToken::FromString(const FStringView InEncodedJsonWebToken)
```

[Разбор связанной реализации](symbols-0252.md#sym-251938)

Комментарий исходника

```
Creates a JWT from the provided string.
The string must consist of 3 base64 url encoded parts: a header, payload, and signature.
The parts must be split by a period character.
The signature part is optional. If the signature is excluded, the string must still contain a period character in its place.
Valid formats: "header.payload.signature" and "header.payload."

@param InJsonWebTokenString The string to decode.
@return An optional set with a FJsonWebToken if the JWT was successfully decoded.
```

<a id="sym-251971"></a>

## FJsonWebToken::FromString

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 30 · prototype

```
UE_API bool FJsonWebToken::FromString(const FStringView InEncodedJsonWebToken,FJsonWebToken & OutJsonWebToken)
```

[Разбор связанной реализации](symbols-0252.md#sym-251937)

<a id="sym-251972"></a>

## FJsonWebToken::GetPayload

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 37 · function

```
const TSharedRef<FJsonObject> & FJsonWebToken::GetPayload() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Payload
```

<a id="sym-251973"></a>

## FJsonWebToken::GetType

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 45 · prototype

```
UE_API bool FJsonWebToken::GetType(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251940)

Комментарий исходника

```
Gets the type.

@param OutValue The value to output on success.
@return Whether the value exists and was successfully outputted.
```

<a id="sym-251974"></a>

## FJsonWebToken::GetKeyId

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 53 · prototype

```
UE_API bool FJsonWebToken::GetKeyId(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251941)

Комментарий исходника

```
Gets the key id.

@param OutValue The value to output on success.
@return Whether the value exists and was successfully outputted.
```

<a id="sym-251975"></a>

## FJsonWebToken::GetAlgorithm

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 61 · prototype

```
UE_API bool FJsonWebToken::GetAlgorithm(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251942)

Комментарий исходника

```
Gets the algorithm that was used to construct the signature.

@param OutValue The value to output on success.
@return Whether the value exists and was successfully outputted.
```

<a id="sym-251976"></a>

## FJsonWebToken::GetIssuer

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 69 · prototype

```
UE_API bool FJsonWebToken::GetIssuer(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251943)

Комментарий исходника

```
Gets the issuer domain.

@param OutValue The value to output on success.
@return Whether the value exists and was successfully outputted.
```

<a id="sym-251977"></a>

## FJsonWebToken::GetIssuedAt

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 77 · prototype

```
UE_API bool FJsonWebToken::GetIssuedAt(int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251944)

Комментарий исходника

```
Gets the issued at timestamp.

@param OutValue The value to output on success.
@return Whether the value exists and was successfully outputted.
```

<a id="sym-251978"></a>

## FJsonWebToken::GetExpiration

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 85 · prototype

```
UE_API bool FJsonWebToken::GetExpiration(int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251945)

Комментарий исходника

```
Gets the expiration timestamp.

@param OutValue The value to output on success.
@return Whether the value exists and was successfully outputted.
```

<a id="sym-251979"></a>

## FJsonWebToken::GetNotBefore

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 93 · prototype

```
UE_API bool FJsonWebToken::GetNotBefore(int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251946)

Комментарий исходника

```
Gets the not valid before timestamp.

@param OutValue The value to output on success.
@return Whether the value exists and was successfully outputted.
```

<a id="sym-251980"></a>

## FJsonWebToken::GetSubject

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 101 · prototype

```
UE_API bool FJsonWebToken::GetSubject(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251947)

Комментарий исходника

```
Gets the subject.

@param OutValue The value to output on success.
@return Whether the value exists and was successfully outputted.
```

<a id="sym-251981"></a>

## FJsonWebToken::GetAudience

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 109 · prototype

```
UE_API bool FJsonWebToken::GetAudience(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251948)

Комментарий исходника

```
Gets the audience.

@param OutValue The value to output on success.
@return Whether the value exists and was successfully outputted.
```

<a id="sym-251982"></a>

## FJsonWebToken::GetStringClaim

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 118 · prototype

```
UE_API bool FJsonWebToken::GetStringClaim(const FString & InName,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251949)

Комментарий исходника

```
Get a custom claim by name.

@param InName The name of the claim.
@param OutValue The value to output on success.
@return Whether the claim exists and was successfully outputted.
```

<a id="sym-251983"></a>

## FJsonWebToken::GetClaim

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 128 · prototype

```
UE_API bool FJsonWebToken::GetClaim(const FStringView InName,TSharedPtr<FJsonValue> & OutClaim) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251950)

Комментарий исходника

```
Gets a claim by name.
This method can be used to get custom claims that are not reserved as part of the JWT specification.

@param InName The name of the claim.
@param OutClaim The json value to output on success.
@return Whether the claim exists and was successfully outputted.
```

<a id="sym-251984"></a>

## FJsonWebToken::GetClaim

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 138 · function

```
TSharedPtr<FJsonValue> FJsonWebToken::GetClaim(const FStringView InName) const
```

AST · строки 138–141

```
140 Возвращает Payload->GetField<JsonType>(FString(InName))
```

<a id="sym-251985"></a>

## FJsonWebToken::HasExpired

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 148 · prototype

```
UE_API bool FJsonWebToken::HasExpired() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251951)

Комментарий исходника

```
Checks whether the tokens expiration timestamp is in the past.

@return Whether the token has expired
```

<a id="sym-251986"></a>

## FJsonWebToken::Verify

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 156 · prototype

```
UE_API bool FJsonWebToken::Verify() const
```

[Разбор связанной реализации](symbols-0252.md#sym-251952)

Комментарий исходника

```
Deprecated method to signature validate the JWT.

@return False
```

<a id="sym-251987"></a>

## FJsonWebToken::Verify

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 169 · prototype

```
UE_API bool FJsonWebToken::Verify(const IJwtAlgorithm & Algorithm,const FStringView ExpectedIssuer) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251953)

Комментарий исходника

```
Signature validate and verify the JWT.
- Validates the signature against the encoded header and encoded payload
- Verifies the basic claims of the JWT
- Ensures the issuers match

@param Algorithm Implementation of the cryptographic algorithm used for signature validation
@param ExpectedIssuer The expected issuer

@return Whether the JWT was successfully verified
```

<a id="sym-251988"></a>

## FJsonWebToken::FJsonWebToken

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 173 · prototype

```
UE_API FJsonWebToken::FJsonWebToken(const FStringView InEncodedHeaderPayload,const TSharedRef<FJsonObject> & InHeaderPtr,const TSharedRef<FJsonObject> & InPayloadPtr,const TOptional<TArray<uint8>> & InSignature)
```

[Разбор связанной реализации](symbols-0252.md#sym-251939)

<a id="sym-251989"></a>

## FJsonWebToken::DumpJsonObject

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 177 · prototype

```
UE_API void FJsonWebToken::DumpJsonObject(const FJsonObject & InJsonObject)
```

[Разбор связанной реализации](symbols-0252.md#sym-251934)

<a id="sym-251990"></a>

## FJsonWebToken::FromJson

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 179 · prototype

```
UE_API TSharedPtr<FJsonObject> FJsonWebToken::FromJson(const FString & InJsonStr)
```

[Разбор связанной реализации](symbols-0252.md#sym-251935)

<a id="sym-251991"></a>

## FJsonWebToken::ParseEncodedJson

Plugins/Experimental/JWT/Source/JWT/Public/JsonWebToken.h, строка 181 · prototype

```
UE_API TSharedPtr<FJsonObject> FJsonWebToken::ParseEncodedJson(const FStringView InEncodedJson)
```

[Разбор связанной реализации](symbols-0252.md#sym-251936)

<a id="sym-251992"></a>

## IJwtAlgorithm::~IJwtAlgorithm

Plugins/Experimental/JWT/Source/JWT/Public/JwtAlgorithm.h, строка 15 · prototype

```
IJwtAlgorithm::~IJwtAlgorithm()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-251993"></a>

## IJwtAlgorithm::GetAlgString

Plugins/Experimental/JWT/Source/JWT/Public/JwtAlgorithm.h, строка 22 · prototype

```
const FString & IJwtAlgorithm::GetAlgString() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251994"></a>

## IJwtAlgorithm::VerifySignature

Plugins/Experimental/JWT/Source/JWT/Public/JwtAlgorithm.h, строка 32 · prototype

```
bool IJwtAlgorithm::VerifySignature(const TArrayView<const uint8> EncodedMessage,const TArrayView<const uint8> DecodedSignature) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-251995"></a>

## FJwtAlgorithm_RS256::FJwtAlgorithm_RS256

Plugins/Experimental/JWT/Source/JWT/Public/JwtAlgorithms.h, строка 18 · prototype

```
UE_API FJwtAlgorithm_RS256::FJwtAlgorithm_RS256()
```

[Разбор связанной реализации](symbols-0252.md#sym-251954)

<a id="sym-251996"></a>

## FJwtAlgorithm_RS256::FJwtAlgorithm_RS256

Plugins/Experimental/JWT/Source/JWT/Public/JwtAlgorithms.h, строка 20 · prototype

```
FJwtAlgorithm_RS256::FJwtAlgorithm_RS256(const FJwtAlgorithm_RS256 &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-251997"></a>

## FJwtAlgorithm_RS256::operator =

Plugins/Experimental/JWT/Source/JWT/Public/JwtAlgorithms.h, строка 22 · prototype

```
FJwtAlgorithm_RS256 & FJwtAlgorithm_RS256::operator =(const FJwtAlgorithm_RS256 &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-251998"></a>

## FJwtAlgorithm_RS256::~FJwtAlgorithm_RS256

Plugins/Experimental/JWT/Source/JWT/Public/JwtAlgorithms.h, строка 24 · prototype

```
UE_API FJwtAlgorithm_RS256::~FJwtAlgorithm_RS256()
```

[Разбор связанной реализации](symbols-0252.md#sym-251955)

<a id="sym-251999"></a>

## FJwtAlgorithm_RS256::GetAlgString

Plugins/Experimental/JWT/Source/JWT/Public/JwtAlgorithms.h, строка 30 · function

```
const FString & FJwtAlgorithm_RS256::GetAlgString() const
```

Границы Ctags · строки 30–33

```
32 Возвращает AlgorithmString
```

<a id="sym-252000"></a>

## FJwtAlgorithm_RS256::VerifySignature

Plugins/Experimental/JWT/Source/JWT/Public/JwtAlgorithms.h, строка 35 · prototype

```
UE_API bool FJwtAlgorithm_RS256::VerifySignature(const TArrayView<const uint8> EncodedMessage,const TArrayView<const uint8> DecodedSignature) const
```

[Разбор связанной реализации](symbols-0252.md#sym-251956)

