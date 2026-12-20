# Записи 355001–356000

[По модулям](README.md) · [Предыдущий том](symbols-0355.md) · [Следующий том](symbols-0357.md)

<a id="sym-355001"></a>

## UWaterBodyRiverComponent::SetLakeTransitionMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 354 · function

```
void UWaterBodyRiverComponent::SetLakeTransitionMaterial(UMaterialInterface * InMaterial)
```

AST · строки 354–358

```
356 Записывает в LakeTransitionMaterial значение InMaterial
357 Вызывает UpdateMaterialInstances()
```

<a id="sym-355002"></a>

## UWaterBodyRiverComponent::SetOceanTransitionMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 360 · function

```
void UWaterBodyRiverComponent::SetOceanTransitionMaterial(UMaterialInterface * InMaterial)
```

AST · строки 360–364

```
362 Записывает в OceanTransitionMaterial значение InMaterial
363 Вызывает UpdateMaterialInstances()
```

<a id="sym-355003"></a>

## UWaterBodyRiverComponent::SetLakeAndOceanTransitionMaterials

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 366 · function

```
void UWaterBodyRiverComponent::SetLakeAndOceanTransitionMaterials(UMaterialInterface * InLakeTransition,UMaterialInterface * InOceanTransition)
```

AST · строки 366–377

```
368 Объявляет — const bool bUpdateInstances = LakeTransitionMaterial != InLakeTransition || OceanTransitionMaterial != InOceanTransition;
370 Записывает в LakeTransitionMaterial значение InLakeTransition
371 Записывает в OceanTransitionMaterial значение InOceanTransition
373 Если (bUpdateInstances)
375   Вызывает UpdateMaterialInstances()
```

<a id="sym-355004"></a>

## UWaterBodyRiverComponent::GetRiverWidthAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 379 · function

```
float UWaterBodyRiverComponent::GetRiverWidthAtSplineInputKey(float InKey) const
```

AST · строки 379–382

```
381 Возвращает WaterSplineMetadata ? WaterSplineMetadata->RiverWidth.Eval(InKey, 0.f) : 0.0f
```

<a id="sym-355005"></a>

## UWaterBodyRiverComponent::GetRiverDepthAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 384 · function

```
float UWaterBodyRiverComponent::GetRiverDepthAtSplineInputKey(float InKey) const
```

AST · строки 384–387

```
386 Возвращает WaterSplineMetadata ? WaterSplineMetadata->Depth.Eval(InKey, 0.f) : 0.0f
```

<a id="sym-355006"></a>

## UWaterBodyRiverComponent::SetRiverWidthAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 389 · function

```
void UWaterBodyRiverComponent::SetRiverWidthAtSplineInputKey(float InKey,float InWidth)
```

AST · строки 389–396

```
391 Если (WaterSplineMetadata)
393   Объявляет — const int32 PointIndexForKey = WaterSplineMetadata->RiverWidth.GetPointIndexForInputValue(InKey);
394   Записывает в WaterSplineMetadata->RiverWidth.Points[PointIndexForKey].OutVal значение InWidth
```

<a id="sym-355007"></a>

## UWaterBodyRiverComponent::SetRiverDepthAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 398 · function

```
void UWaterBodyRiverComponent::SetRiverDepthAtSplineInputKey(float InKey,float InDepth)
```

AST · строки 398–405

```
400 Если (WaterSplineMetadata)
402   Объявляет — const int32 PointIndexForKey = WaterSplineMetadata->Depth.GetPointIndexForInputValue(InKey);
403   Записывает в WaterSplineMetadata->Depth.Points[PointIndexForKey].OutVal значение InDepth
```

<a id="sym-355008"></a>

## UWaterBodyRiverComponent::Reset

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 407 · function

```
void UWaterBodyRiverComponent::Reset()
```

AST · строки 407–417

```
409 Перебор — for (USplineMeshComponent* Comp : SplineMeshComponents)
411   Если (Comp)
413     Вызывает Comp->DestroyComponent()
416 Вызывает SplineMeshComponents.Empty()
```

<a id="sym-355009"></a>

## UWaterBodyRiverComponent::GetRiverToLakeTransitionMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 419 · function

```
UMaterialInstanceDynamic * UWaterBodyRiverComponent::GetRiverToLakeTransitionMaterialInstance()
```

AST · строки 419–423

```
421 Вызывает CreateOrUpdateLakeTransitionMID()
422 Возвращает LakeTransitionMID
```

<a id="sym-355010"></a>

## UWaterBodyRiverComponent::GetRiverToOceanTransitionMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 425 · function

```
UMaterialInstanceDynamic * UWaterBodyRiverComponent::GetRiverToOceanTransitionMaterialInstance()
```

AST · строки 425–429

```
427 Вызывает CreateOrUpdateOceanTransitionMID()
428 Возвращает OceanTransitionMID
```

<a id="sym-355011"></a>

## UWaterBodyRiverComponent::GetRiverToLakeTransitionMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 431 · function

```
UMaterialInterface * UWaterBodyRiverComponent::GetRiverToLakeTransitionMaterial() const
```

AST · строки 431–434

```
433 Возвращает LakeTransitionMaterial
```

<a id="sym-355012"></a>

## UWaterBodyRiverComponent::GetRiverToOceanTransitionMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 436 · function

```
UMaterialInterface * UWaterBodyRiverComponent::GetRiverToOceanTransitionMaterial() const
```

AST · строки 436–439

```
438 Возвращает OceanTransitionMaterial
```

<a id="sym-355013"></a>

## UWaterBodyRiverComponent::GetBrushRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 442 · function

```
TArray<UPrimitiveComponent * > UWaterBodyRiverComponent::GetBrushRenderableComponents() const
```

AST · строки 442–456

```
444 Объявляет — TArray<UPrimitiveComponent*> BrushRenderableComponents;
446 Вызывает BrushRenderableComponents.Reserve(SplineMeshComponents.Num())
447 Вызывает Algo::ForEach(SplineMeshComponents, [&BrushRenderableComponents](USplineMeshComponent* Comp) { if (Comp != nullptr) { BrushRenderableComponents.Add(StaticCast<UPrimitiveComponent*>(Comp)); } })
455 Возвращает BrushRenderableComponents
```

<a id="sym-355014"></a>

## UWaterBodyRiverComponent::GetBrushRenderableComponents::__anonc805ba9f0402

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 448 · function

```
UWaterBodyRiverComponent::GetBrushRenderableComponents::__anonc805ba9f0402(USplineMeshComponent* Comp)
```

Лямбда AST · строки 448–453

```
447 Захват лямбды — [&BrushRenderableComponents]
449 Если (Comp != nullptr)
451   Вызывает BrushRenderableComponents.Add(StaticCast<UPrimitiveComponent*>(Comp))
```

<a id="sym-355015"></a>

## UWaterBodyRiverComponent::CreateOrUpdateLakeTransitionMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 459 · function

```
void UWaterBodyRiverComponent::CreateOrUpdateLakeTransitionMID()
```

AST · строки 459–467

```
461 Если (GetWorld())
463   Записывает в LakeTransitionMID значение FWaterUtils::GetOrCreateTransientMID(LakeTransitionMID, TEXT("LakeTransitionMID"), LakeTransitionMaterial, GetTransientMIDFlags())
465   Вызывает SetDynamicParametersOnMID(LakeTransitionMID)
```

<a id="sym-355016"></a>

## UWaterBodyRiverComponent::CreateOrUpdateOceanTransitionMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 469 · function

```
void UWaterBodyRiverComponent::CreateOrUpdateOceanTransitionMID()
```

AST · строки 469–477

```
471 Если (GetWorld())
473   Записывает в OceanTransitionMID значение FWaterUtils::GetOrCreateTransientMID(OceanTransitionMID, TEXT("OceanTransitionMID"), OceanTransitionMaterial, GetTransientMIDFlags())
475   Вызывает SetDynamicParametersOnMID(OceanTransitionMID)
```

<a id="sym-355017"></a>

## UWaterBodyRiverComponent::GenerateMeshes

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 479 · function

```
void UWaterBodyRiverComponent::GenerateMeshes()
```

AST · строки 479–508

```
481 Вызывает Reset()
483 Объявляет — AActor* Owner = GetOwner();
484 Вызывает check(Owner)
486 Если (const USplineComponent* WaterSpline = GetWaterSpline())
488   Объявляет — const int32 NumSplinePoints = WaterSpline->GetNumberOfSplinePoints();
490   Объявляет — const int32 NumberOfMeshComponentsNeeded = WaterSpline->IsClosedLoop() ? NumSplinePoints : NumSplinePoints - 1;
491   Цикл — for (int32 SplinePtIndex = 0; SplinePtIndex < NumberOfMeshComponentsNeeded; ++SplinePtIndex)
493     Объявляет — FString Name = FString::Printf(TEXT("SplineMeshComponent_%d"), SplinePtIndex);
494     Объявляет — USplineMeshComponent* MeshComp = NewObject<USplineMeshComponent>(Owner, *Name, RF_Transactional);
495     Вызывает MeshComp->SetNetAddressable()
496     Вызывает SplineMeshComponents.Add(MeshComp)
497     Вызывает MeshComp->SetMobility(Owner->GetRootComponent()->Mobility)
498     Вызывает MeshComp->SetupAttachment(this)
499     Если (GetWorld() && GetWorld()->bIsWorldInitialized)
501       Вызывает MeshComp->RegisterComponent()
505     Вызывает UpdateSplineMesh(MeshComp, SplinePtIndex)
```

<a id="sym-355018"></a>

## UWaterBodyRiverComponent::UpdateSplineMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 510 · function

```
void UWaterBodyRiverComponent::UpdateSplineMesh(USplineMeshComponent * MeshComp,int32 SplinePointIndex)
```

AST · строки 510–581

```
512 Если (const USplineComponent* WaterSpline = GetWaterSpline())
514   Объявляет — const int32 NumSplinePoints = WaterSpline->GetNumberOfSplinePoints();
516   Объявляет — const int32 StartSplinePointIndex = SplinePointIndex;
517   Объявляет — const int32 StopSplinePointIndex = WaterSpline->IsClosedLoop() && StartSplinePointIndex == NumSplinePoints - 1 ? 0 : StartSplinePointIndex + 1;
519   Объявляет — UStaticMesh* StaticMesh = GetWaterMeshOverride();
520   Если (StaticMesh == nullptr)
522     Записывает в StaticMesh значение UWaterSubsystem::StaticClass()->GetDefaultObject<UWaterSubsystem>()->DefaultRiverMesh
524   Вызывает check(StaticMesh != nullptr)
525   Вызывает MeshComp->SetStaticMesh(StaticMesh)
526   Вызывает MeshComp->SetMaterial(0, GetWaterMaterialInstance())
528   Вызывает CopySharedCollisionSettingsToComponent(MeshComp)
529   Вызывает CopySharedNavigationSettingsToComponent(MeshComp)
530   Вызывает MeshComp->SetCastShadow(false)
532   Объявляет — const bool bUpdateMesh = false;
533   Объявляет — const FVector StartScale = WaterSpline->GetScaleAtSplinePoint(StartSplinePointIndex);
534   Объявляет — const FVector EndScale = WaterSpline->GetScaleAtSplinePoint(StopSplinePointIndex);
537   Объявляет — FVector StaticMeshExtent = 2.0f * StaticMesh->GetBounds().BoxExtent;
538   Записывает в StaticMeshExtent.X значение FMath::Max(StaticMeshExtent.X, 0.0001f)
539   Записывает в StaticMeshExtent.Y значение FMath::Max(StaticMeshExtent.Y, 0.0001f)
540   Записывает в StaticMeshExtent.Z значение 1.0f
542   Вызывает MeshComp->SetStartScale(FVector2D(StartScale / StaticMeshExtent), bUpdateMesh)
543   Вызывает MeshComp->SetEndScale(FVector2D(EndScale / StaticMeshExtent), bUpdateMesh)
545   Объявляет — FVector StartPos, StartTangent;
546   Вызывает WaterSpline->GetLocationAndTangentAtSplinePoint(StartSplinePointIndex, StartPos, StartTangent, ESplineCoordinateSpace::Local)
548   Объявляет — FVector EndPos, EndTangent;
549   Вызывает WaterSpline->GetLocationAndTangentAtSplinePoint(StopSplinePointIndex, EndPos, EndTangent, ESplineCoordinateSpace::Local)
551   Вызывает MeshComp->SetStartAndEnd(StartPos, StartTangent, EndPos, EndTangent, bUpdateMesh)
553   Вызывает MeshComp->UpdateMesh()
561   Если (MeshComp->GetBodySetup())
563     Перебор — for (FKConvexElem& Elem : MeshComp->GetBodySetup()->AggGeom.ConvexElems)
565       Объявляет — const int32 NumHullVerts = Elem.VertexData.Num();
566       Объявляет — TArray<Chaos::FConvex::FVec3Type> ConvexVertices;
567       Вызывает ConvexVertices.SetNum(NumHullVerts)
568       Цикл — for (int32 VertIndex = 0; VertIndex < NumHullVerts; ++VertIndex)
570         Записывает в ConvexVertices[VertIndex] значение Elem.VertexData[VertIndex]
573       Объявляет — Chaos::FConvexPtr ChaosConvex( new Chaos::FConvex(ConvexVertices, 0.0f));
575       Вызывает Elem.SetConvexMeshObject(MoveTemp(ChaosConvex))
578     Вызывает MeshComp->RecreatePhysicsState()
```

<a id="sym-355019"></a>

## UWaterBodyRiverComponent::OnPostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 584 · function

```
void UWaterBodyRiverComponent::OnPostEditChangeProperty(FOnWaterBodyChangedParams & InOutOnWaterBodyChangedParams)
```

AST · строки 584–593

```
586 Вызывает Super::OnPostEditChangeProperty(InOutOnWaterBodyChangedParams)
588 Если (InOutOnWaterBodyChangedParams.PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UWaterBodyRiverComponent, LakeTransitionMaterial) || InOutOnWaterBodyChangedParams.PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UWaterBodyRiverComponent, OceanTransitionMaterial))
591   Вызывает UpdateMaterialInstances()
```

<a id="sym-355020"></a>

## UWaterBodyRiverComponent::GetWaterSpriteTextureName

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyRiverComponent.cpp, строка 594 · function

```
const TCHAR * UWaterBodyRiverComponent::GetWaterSpriteTextureName() const
```

Возвращает результат TEXT с аргументами "/Water/Icons/WaterBodyRiverSprite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает TEXT("/Water/Icons/WaterBodyRiverSprite")
```

<a id="sym-355021"></a>

## FWaterBodyQueryResult::LazilyComputeSplineKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 13 · function

```
float FWaterBodyQueryResult::LazilyComputeSplineKey(const UWaterBodyComponent & InWaterBodyComponent,const FVector & InWorldLocation)
```

AST · строки 13–21

```
16 Если (!SplineInputKey.IsSet())
18   Записывает в SplineInputKey значение TOptional<float>(InWaterBodyComponent.FindInputKeyClosestToWorldLocation(InWorldLocation))
20 Возвращает SplineInputKey.GetValue()
```

<a id="sym-355022"></a>

## FWaterBodyQueryResult::LazilyComputeSplineKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 23 · function

```
float FWaterBodyQueryResult::LazilyComputeSplineKey(const FWaterSplineDataPhysics & InWaterSpline,const FVector & InWorldLocation)
```

AST · строки 23–31

```
26 Если (!SplineInputKey.IsSet())
28   Записывает в SplineInputKey значение TOptional<float>(InWaterSpline.FindInputKeyClosestToWorldLocation(InWorldLocation))
30 Возвращает SplineInputKey.GetValue()
```

<a id="sym-355023"></a>

## FWaterSplineDataPhysics::FindInputKeyClosestToWorldLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 33 · function

```
float FWaterSplineDataPhysics::FindInputKeyClosestToWorldLocation(const FVector & WorldLocation) const
```

AST · строки 33–38

```
35 Объявляет — const FVector LocalLocation = ComponentTransform.InverseTransformPosition(WorldLocation);
36 Объявляет — float Dummy;
37 Возвращает SplineCurves.Position.FindNearest(LocalLocation, Dummy)
```

<a id="sym-355024"></a>

## FWaterSplineDataPhysics::GetUpVectorAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 40 · function

```
FVector FWaterSplineDataPhysics::GetUpVectorAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 40–51

```
42 Объявляет — const FQuat Quat = GetQuaternionAtSplineInputKey(InKey, ESplineCoordinateSpace::Local);
43 Объявляет — FVector UpVector = Quat.RotateVector(FVector::UpVector);
45 Если (CoordinateSpace == ESplineCoordinateSpace::World)
47   Записывает в UpVector значение ComponentTransform.TransformVectorNoScale(UpVector)
50 Возвращает UpVector
```

<a id="sym-355025"></a>

## FWaterSplineDataPhysics::GetQuaternionAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 53 · function

```
FQuat FWaterSplineDataPhysics::GetQuaternionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 53–69

```
55 Объявляет — FQuat Quat = SplineCurves.Rotation.Eval(InKey, FQuat::Identity);
56 Вызывает Quat.Normalize()
58 Объявляет — const FVector Direction = SplineCurves.Position.EvalDerivative(InKey, FVector::ZeroVector).GetSafeNormal();
59 Объявляет — const FVector UpVector = Quat.RotateVector(DefaultUpVector);
61 Объявляет — FQuat Rot = (FRotationMatrix::MakeFromXZ(Direction, UpVector)).ToQuat();
63 Если (CoordinateSpace == ESplineCoordinateSpace::World)
65   Записывает в Rot значение ComponentTransform.GetRotation() * Rot
68 Возвращает Rot
```

<a id="sym-355026"></a>

## FWaterSplineDataPhysics::GetDirectionAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 71 · function

```
FVector FWaterSplineDataPhysics::GetDirectionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 71–82

```
73 Объявляет — FVector Direction = SplineCurves.Position.EvalDerivative(InKey, FVector::ZeroVector).GetSafeNormal();
75 Если (CoordinateSpace == ESplineCoordinateSpace::World)
77   Записывает в Direction значение ComponentTransform.TransformVector(Direction)
78   Вызывает Direction.Normalize()
81 Возвращает Direction
```

<a id="sym-355027"></a>

## FWaterSplineDataPhysics::GetLocationAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 84 · function

```
FVector FWaterSplineDataPhysics::GetLocationAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 84–94

```
86 Объявляет — FVector Location = SplineCurves.Position.Eval(InKey, FVector::ZeroVector);
88 Если (CoordinateSpace == ESplineCoordinateSpace::World)
90   Записывает в Location значение ComponentTransform.TransformPosition(Location)
93 Возвращает Location
```

<a id="sym-355028"></a>

## FWaterSplineDataPhysics::FWaterSplineDataPhysics

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 96 · function

```
FWaterSplineDataPhysics::FWaterSplineDataPhysics(UWaterSplineComponent * WaterSplineComponent)
```

AST · строки 96–104

```
98 Если (WaterSplineComponent)
100   Записывает в ComponentTransform значение WaterSplineComponent->GetComponentTransform()
101   Записывает в SplineCurves значение WaterSplineComponent->GetSplineCurves()
102   Записывает в DefaultUpVector значение WaterSplineComponent->GetDefaultUpVector(ESplineCoordinateSpace::World)
```

<a id="sym-355029"></a>

## FWaterSplineDataPhysics::operator =

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 106 · function

```
FWaterSplineDataPhysics & FWaterSplineDataPhysics::operator =(const UWaterSplineComponent * WaterSplineComponent)
```

Границы Ctags · строки 106–115

```
108 Если (WaterSplineComponent)
110   Записывает в ComponentTransform значение WaterSplineComponent->GetComponentTransform()
111   Записывает в SplineCurves значение WaterSplineComponent->GetSplineCurves()
112   Записывает в DefaultUpVector значение WaterSplineComponent->GetDefaultUpVector(ESplineCoordinateSpace::World)
114 Возвращает *this
```

<a id="sym-355030"></a>

## FSolverSafeWaterBodyData::FSolverSafeWaterBodyData

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 117 · function

```
FSolverSafeWaterBodyData::FSolverSafeWaterBodyData(UWaterBodyComponent * WaterBodyComponent)
```

AST · строки 117–149

```
119 Если (WaterBodyComponent)
121   Записывает в World значение WaterBodyComponent->GetWorld()
122   Если (World)
124     Если (ALandscapeProxy* LandscapeProxyActor = WaterBodyComponent->FindLandscape())
126       Если (ULandscapeInfo* Info = LandscapeProxyActor->GetLandscapeInfo())
128         Перебор — for (auto CollisionComponent : Info->XYtoCollisionComponentMap)
130           Вызывает LandscapeCollisionComponents.Add(Cast<UPrimitiveComponent>(CollisionComponent.Value))
134     Записывает в WaterSpline значение WaterBodyComponent->GetWaterSpline()
135     Записывает в WaterSplineMetadata значение WaterBodyComponent->GetWaterSplineMetadata()
136     Записывает в Location значение WaterBodyComponent->GetComponentLocation()
137     Записывает в WaterBodyType значение WaterBodyComponent->GetWaterBodyType()
138     Записывает в OceanHeightOffset значение WaterBodyComponent->MaxWaveHeightOffset
139     Если (const UGerstnerWaterWaves* WavesObject = Cast< UGerstnerWaterWaves>(WaterBodyComponent->GetWaterWaves()))
141       Записывает в WaveParams значение WavesObject->GetGerstnerWaves()
143     Записывает в WaveSpeedFactor значение 1.f
144     Записывает в TargetWaveMaskDepth значение WaterBodyComponent->TargetWaveMaskDepth
145     Записывает в MaxWaveHeight значение WaterBodyComponent->GetMaxWaveHeight()
146     Записывает в WaterBodyIndex значение WaterBodyComponent->GetWaterBodyIndex()
```

<a id="sym-355031"></a>

## FSolverSafeWaterBodyData::QueryWaterInfoClosestToWorldLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 151 · function

```
FWaterBodyQueryResult FSolverSafeWaterBodyData::QueryWaterInfoClosestToWorldLocation(const FVector & InWorldLocation,EWaterBodyQueryFlags InQueryFlags,float InWaveReferenceTime,const TOptional<float> & InSplineInputKey) const
```

AST · строки 151–354

```
156 Объявляет — FWaterBodyQueryResult Result(InSplineInputKey);
157 Вызывает Result.SetQueryFlags(CheckAndAjustQueryFlags(InQueryFlags))
168 Объявляет — const bool bUseSplineHeight = (WaterBodyType == EWaterBodyType::River || WaterBodyType == EWaterBodyType::Transition);
171 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeLocation))
173   Объявляет — FVector WaterPlaneLocation = InWorldLocation;
176   Если (!Result.IsInExclusionVolume())
178     Если (bUseSplineHeight)
180       Записывает в WaterPlaneLocation.Z значение WaterSpline.GetLocationAtSplineInputKey(Result.LazilyComputeSplineKey(WaterSpline, InWorldLocation), ESplineCoordinateSpace::World).Z
182     Иначе
182       Если (WaterBodyType == EWaterBodyType::Ocean)
185         Записывает в WaterPlaneLocation.Z значение Location.Z + OceanHeightOffset
187       Иначе
189         Записывает в WaterPlaneLocation.Z значение Location.Z
193   Вызывает Result.SetWaterPlaneLocation(WaterPlaneLocation)
195   Вызывает Result.SetWaterSurfaceLocation(WaterPlaneLocation)
199 Объявляет — FVector WaterPlaneNormal = FVector::UpVector;
200 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeNormal))
203   Если (bUseSplineHeight)
206     Записывает в WaterPlaneNormal значение WaterSpline.GetUpVectorAtSplineInputKey(Result.LazilyComputeSplineKey(WaterSpline, InWorldLocation), ESplineCoordinateSpace::World)
209   Вызывает Result.SetWaterPlaneNormal(WaterPlaneNormal)
211   Вызывает Result.SetWaterSurfaceNormal(WaterPlaneNormal)
215 Объявляет — float WaveAttenuationFactor = 1.0f;
216 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeDepth))
220   Вызывает check(EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeLocation))
221   Объявляет — float WaterPlaneDepth = 0.0f;
224   Объявляет — const bool bTryUseLandscape = (WaterBodyType == EWaterBodyType::Ocean || WaterBodyType == EWaterBodyType::Lake);
225   Если (bTryUseLandscape)
228     Объявляет — TOptional<float> LandscapeHeightOptional;
230     Объявляет — TArray<FHitResult> HitResults;
231     Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(WaterImmersionDepthTrace), true);
232     Объявляет — FCollisionObjectQueryParams ObjectQueryParams(FCollisionObjectQueryParams::InitType::AllStaticObjects);
234     Объявляет — const FVector& StartTrace = InWorldLocation;
235     Объявляет — const FVector EndTrace = InWorldLocation + FVector(0.f, 0.f, -100000.f);
237     Если (World->LineTraceMultiByObjectType(HitResults, StartTrace, EndTrace, ObjectQueryParams))
239       Перебор — for (FHitResult& Hit : HitResults)
241         Если (LandscapeCollisionComponents.Contains(Hit.GetComponent()))
243           Записывает в LandscapeHeightOptional значение Hit.ImpactPoint.Z
244           Выходит из ближайшего цикла или switch — break;
256     Объявляет — bool bValidLandscapeData = LandscapeHeightOptional.IsSet();
257     Если (bValidLandscapeData)
259       Записывает в WaterPlaneDepth значение Result.GetWaterPlaneLocation().Z - LandscapeHeightOptional.GetValue()
261       Если ((WaterPlaneDepth < 0.0f) && (WaterBodyType == EWaterBodyType::Ocean))
263         Записывает в WaveAttenuationFactor значение 0.0f
268     Если (!bValidLandscapeData || (WaterPlaneDepth < 0.0f))
270       Если (WaterBodyType == EWaterBodyType::Ocean)
273         Записывает в WaterPlaneDepth значение CVarWaterOceanFallbackDepth.GetValueOnAnyThread()
275       Иначе
277         Вызывает check(WaterBodyType == EWaterBodyType::Lake)
279         Записывает в WaterPlaneDepth значение WaterSplineMetadata.Depth.Eval(Result.LazilyComputeSplineKey(WaterSpline, InWorldLocation), 0.f)
283   Иначе
286     Записывает в WaterPlaneDepth значение WaterSplineMetadata.Depth.Eval(Result.LazilyComputeSplineKey(WaterSpline, InWorldLocation), 0.f)
289   Записывает в WaterPlaneDepth значение FMath::Max(WaterPlaneDepth, 0.0f)
290   Вызывает Result.SetWaterPlaneDepth(WaterPlaneDepth)
293   Вызывает Result.SetWaterSurfaceDepth(WaterPlaneDepth)
297 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::IncludeWaves) && WaterBodyTypeSupportsWaves())
300   Объявляет — FWaveInfo WaveInfo;
302   Если (!Result.IsInExclusionVolume())
304     Записывает в WaveInfo.AttenuationFactor значение WaveAttenuationFactor
305     Записывает в WaveInfo.Normal значение WaterPlaneNormal
306     Объявляет — const bool bSimpleWaves = EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::SimpleWaves);
307     Вызывает GetWaveInfoAtPosition(Result.GetWaterPlaneLocation(), Result.GetWaterSurfaceDepth(), InWaveReferenceTime, bSimpleWaves, WaveInfo)
310   Вызывает Result.SetWaveInfo(WaveInfo)
312   Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeLocation))
314     Объявляет — FVector WaterSurfaceLocation = Result.GetWaterSurfaceLocation();
315     Обновляет WaterSurfaceLocation.Z операцией += с WaveInfo.Height
316     Вызывает Result.SetWaterSurfaceLocation(WaterSurfaceLocation)
319   Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeNormal))
321     Вызывает Result.SetWaterSurfaceNormal(WaveInfo.Normal)
324   Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeDepth))
326     Вызывает Result.SetWaterSurfaceDepth(Result.GetWaterSurfaceDepth() + WaveInfo.Height)
330 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeImmersionDepth))
332   Вызывает check(EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeLocation))
336   Вызывает Result.SetImmersionDepth(Result.GetWaterSurfaceLocation().Z - InWorldLocation.Z)
338   Вызывает check(!Result.IsInExclusionVolume() || (Result.GetImmersionDepth() == 0.0f))
342 Если (EnumHasAnyFlags(Result.GetQueryFlags(), EWaterBodyQueryFlags::ComputeVelocity))
344   Объявляет — FVector Velocity = FVector::ZeroVector;
345   Если (!Result.IsInExclusionVolume())
347     Записывает в Velocity значение GetWaterVelocityVectorAtSplineInputKey(Result.LazilyComputeSplineKey(WaterSpline, InWorldLocation))
350   Вызывает Result.SetVelocity(Velocity)
353 Возвращает Result
```

<a id="sym-355032"></a>

## FSolverSafeWaterBodyData::GetWaterVelocityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 356 · function

```
float FSolverSafeWaterBodyData::GetWaterVelocityAtSplineInputKey(float InKey) const
```

Возвращает результат WaterSplineMetadata.WaterVelocityScalar.Eval с аргументами InKey, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает WaterSplineMetadata.WaterVelocityScalar.Eval(InKey, 0.f)
```

<a id="sym-355033"></a>

## FSolverSafeWaterBodyData::GetWaterVelocityVectorAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 361 · function

```
FVector FSolverSafeWaterBodyData::GetWaterVelocityVectorAtSplineInputKey(float InKey) const
```

AST · строки 361–366

```
363 Объявляет — float WaterVelocityScalar = WaterSplineMetadata.WaterVelocityScalar.Eval(InKey, 0.f);
364 Объявляет — const FVector SplineDirection = WaterSpline.GetDirectionAtSplineInputKey(InKey, ESplineCoordinateSpace::World);
365 Возвращает SplineDirection * WaterVelocityScalar
```

<a id="sym-355034"></a>

## FSolverSafeWaterBodyData::CheckAndAjustQueryFlags

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 368 · function

```
EWaterBodyQueryFlags FSolverSafeWaterBodyData::CheckAndAjustQueryFlags(EWaterBodyQueryFlags InQueryFlags) const
```

AST · строки 368–393

```
370 Объявляет — EWaterBodyQueryFlags Result = InQueryFlags;
373 Вызывает check(!EnumHasAnyFlags(Result, EWaterBodyQueryFlags::IncludeWaves) || EnumHasAnyFlags(Result, EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeNormal | EWaterBodyQueryFlags::ComputeDepth | EWaterBodyQueryFlags::ComputeImmersionDepth))
377 Вызывает check(!EnumHasAnyFlags(Result, EWaterBodyQueryFlags::SimpleWaves) || EnumHasAnyFlags(Result, EWaterBodyQueryFlags::IncludeWaves))
380 Если (EnumHasAnyFlags(InQueryFlags, EWaterBodyQueryFlags::ComputeDepth | EWaterBodyQueryFlags::ComputeImmersionDepth))
383   Обновляет Result операцией |= с EWaterBodyQueryFlags::ComputeLocation
386 Если (EnumHasAnyFlags(InQueryFlags, EWaterBodyQueryFlags::IncludeWaves) && WaterBodyTypeSupportsWaves())
389   Обновляет Result операцией |= с EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeDepth
392 Возвращает Result
```

<a id="sym-355035"></a>

## FSolverSafeWaterBodyData::GetWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 395 · function

```
float FSolverSafeWaterBodyData::GetWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime,FVector & OutNormal) const
```

AST · строки 395–399

```
397 Вызывает check(WaterBodyTypeSupportsWaves())
398 Возвращает GerstnerWaveEvaluation::GetWaveHeightAtPosition(WaveParams, InPosition, InTime, OutNormal)
```

<a id="sym-355036"></a>

## FSolverSafeWaterBodyData::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 401 · function

```
float FSolverSafeWaterBodyData::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime) const
```

AST · строки 401–405

```
403 Вызывает check(WaterBodyTypeSupportsWaves())
404 Возвращает GerstnerWaveEvaluation::GetSimpleWaveHeightAtPosition(WaveParams, InPosition, InTime)
```

<a id="sym-355037"></a>

## FSolverSafeWaterBodyData::GetWaveAttenuationFactor

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 407 · function

```
float FSolverSafeWaterBodyData::GetWaveAttenuationFactor(const FVector & Position,float WaterDepth) const
```

Возвращает результат GerstnerWaveEvaluation::GetWaveAttenuationFactor с аргументами WaterDepth, TargetWaveMaskDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает GerstnerWaveEvaluation::GetWaveAttenuationFactor(WaterDepth, TargetWaveMaskDepth)
```

<a id="sym-355038"></a>

## FSolverSafeWaterBodyData::GetWaveInfoAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 412 · function

```
bool FSolverSafeWaterBodyData::GetWaveInfoAtPosition(const FVector & InPosition,float InWaterDepth,float InWaveReferenceTime,bool bInSimpleWaves,FWaveInfo & InOutWaveInfo) const
```

AST · строки 412–450

```
414 Если (!WaterBodyTypeSupportsWaves())
416   Возвращает false
419 Записывает в InOutWaveInfo.ReferenceTime значение InWaveReferenceTime
420 Обновляет InOutWaveInfo.AttenuationFactor операцией *= с GetWaveAttenuationFactor(InPosition, InWaterDepth)
423 Если (InOutWaveInfo.AttenuationFactor > 0.0f)
426   Записывает в InOutWaveInfo.MaxHeight значение MaxWaveHeight * InOutWaveInfo.AttenuationFactor
428   Объявляет — float WaveHeight;
429   Если (bInSimpleWaves)
431     Записывает в WaveHeight значение GetSimpleWaveHeightAtPosition(InPosition, InWaterDepth, InOutWaveInfo.ReferenceTime)
433   Иначе
435     Объявляет — FVector ComputedNormal;
436     Записывает в WaveHeight значение GetWaveHeightAtPosition(InPosition, InWaterDepth, InOutWaveInfo.ReferenceTime, ComputedNormal)
438     Записывает в ComputedNormal значение FMath::Lerp(InOutWaveInfo.Normal, ComputedNormal, InOutWaveInfo.AttenuationFactor)
439     Если (!ComputedNormal.IsZero())
441       Записывает в InOutWaveInfo.Normal значение ComputedNormal
446   Записывает в InOutWaveInfo.Height значение WaveHeight * InOutWaveInfo.AttenuationFactor
449 Возвращает true
```

<a id="sym-355039"></a>

## FWaterSplineMetadataPhysics::operator =

Plugins/Experimental/Water/Source/Runtime/Private/WaterBodyTypes.cpp, строка 452 · function

```
FWaterSplineMetadataPhysics & FWaterSplineMetadataPhysics::operator =(const UWaterSplineMetadata * Metadata)
```

Границы Ctags · строки 452–460

```
454 Если (Metadata)
456   Записывает в Depth значение Metadata->Depth
457   Записывает в WaterVelocityScalar значение Metadata->WaterVelocityScalar
459 Возвращает *this
```

<a id="sym-355040"></a>

## FWaterBooleanUtils::UnitAspectRatio

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 22 · function

```
double FWaterBooleanUtils::UnitAspectRatio(const FVector3d & A,const FVector3d & B,const FVector3d & C)
```

AST · строки 22–26

```
24 Объявляет — double AspectRatio = VectorUtil::AspectRatio(A, B, C);
25 Возвращает (AspectRatio > 1.0) ? FMathd::Clamp(1.0 / AspectRatio, 0.0, 1.0) : AspectRatio
```

<a id="sym-355041"></a>

## FWaterBooleanUtils::UnitAspectRatio

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 28 · function

```
double FWaterBooleanUtils::UnitAspectRatio(const FDynamicMesh3 & Mesh,int32 TriangleID)
```

AST · строки 28–33

```
30 Объявляет — FVector3d A, B, C;
31 Вызывает Mesh.GetTriVertices(TriangleID, A, B, C)
32 Возвращает UnitAspectRatio(A, B, C)
```

<a id="sym-355042"></a>

## FWaterBooleanUtils::PlanarFlipsOptimization

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 35 · function

```
void FWaterBooleanUtils::PlanarFlipsOptimization(FDynamicMesh3 & Mesh,double PlanarDotThresh)
```

AST · строки 35–123

```
37 Операция — struct FFlatEdge { int32 eid; double MinAspect; }
43 Объявляет — TArray<double> AspectRatios;
44 Объявляет — TArray<FVector3d> Normals;
45 Вызывает AspectRatios.SetNum(Mesh.MaxTriangleID())
46 Вызывает Normals.SetNum(Mesh.MaxTriangleID())
47 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
49   Объявляет — FVector3d A, B, C;
50   Вызывает Mesh.GetTriVertices(tid, A, B, C)
51   Записывает в AspectRatios[tid] значение UnitAspectRatio(A, B, C)
52   Записывает в Normals[tid] значение VectorUtil::Normal(A, B, C)
55 Объявляет — TArray<FFlatEdge> Flips;
56 Перебор — for (int32 eid : Mesh.EdgeIndicesItr())
58   Если (Mesh.IsBoundaryEdge(eid) == false)
60     Объявляет — FIndex2i EdgeT = Mesh.GetEdgeT(eid);
61     Если (AspectRatios[EdgeT.A] < 0.01 && AspectRatios[EdgeT.B] < 0.01)
63       Переходит к следующей итерации — continue;
65     Объявляет — double MinAspect = FMathd::Min(AspectRatios[EdgeT.A], AspectRatios[EdgeT.B]);
66     Объявляет — double NormDot = Normals[EdgeT.A].Dot(Normals[EdgeT.B]);
67     Если (NormDot > PlanarDotThresh)
69       Вызывает Flips.Add({ eid, MinAspect })
74 Вызывает Flips.Sort([&](const FFlatEdge& A, const FFlatEdge& B) { return A.MinAspect < B.MinAspect; })
76 Цикл — for (int32 k = 0; k < Flips.Num(); ++k)
78   Объявляет — int32 eid = Flips[k].eid;
79   Объявляет — FIndex2i EdgeV = Mesh.GetEdgeV(eid);
80   Объявляет — int32 a = EdgeV.A, b = EdgeV.B;
81   Объявляет — FIndex2i EdgeT = Mesh.GetEdgeT(eid);
82   Объявляет — FIndex3i Tri0 = Mesh.GetTriangle(EdgeT.A), Tri1 = Mesh.GetTriangle(EdgeT.B);
83   Объявляет — int32 c = IndexUtil::OrientTriEdgeAndFindOtherVtx(a, b, Tri0);
84   Объявляет — int32 d = IndexUtil::FindTriOtherVtx(a, b, Tri1);
86   Объявляет — double AspectA = AspectRatios[EdgeT.A], AspectB = AspectRatios[EdgeT.B];
87   Объявляет — double Metric = FMathd::Min(AspectA, AspectB);
88   Объявляет — FVector3d Normal = (AspectA > AspectB) ? Normals[EdgeT.A] : Normals[EdgeT.B];
90   Объявляет — FVector3d A = Mesh.GetVertex(a), B = Mesh.GetVertex(b);
91   Объявляет — FVector3d C = Mesh.GetVertex(c), D = Mesh.GetVertex(d);
93   Объявляет — double FlipAspect1 = UnitAspectRatio(C, D, B);
94   Объявляет — double FlipAspect2 = UnitAspectRatio(D, C, A);
95   Объявляет — FVector3d FlipNormal1 = VectorUtil::Normal(C, D, B);
96   Объявляет — FVector3d FlipNormal2 = VectorUtil::Normal(D, C, A);
97   Если (FlipNormal1.Dot(Normal) < PlanarDotThresh || FlipNormal2.Dot(Normal) < PlanarDotThresh)
99     Переходит к следующей итерации — continue;
102   Если (FMathd::Min(FlipAspect1, FlipAspect2) > Metric)
104     Объявляет — FDynamicMesh3::FEdgeFlipInfo FlipInfo;
105     Если (Mesh.FlipEdge(eid, FlipInfo) == EMeshResult::Ok)
107       Записывает в AspectRatios[EdgeT.A] значение UnitAspectRatio(Mesh, EdgeT.A)
108       Записывает в AspectRatios[EdgeT.B] значение UnitAspectRatio(Mesh, EdgeT.B)
111       Объявляет — bool bInvertedNormal = (Mesh.GetTriNormal(EdgeT.A).Dot(Normal) < PlanarDotThresh) || (Mesh.GetTriNormal(EdgeT.B).Dot(Normal) < PlanarDotThresh);
113       Если (bInvertedNormal)
115         Вызывает UE_LOGF(LogWater, Warning, "UE::Water::PlanarFlipsOptimization - Invalid Flip!")
116         Вызывает Mesh.FlipEdge(eid, FlipInfo)
117         Записывает в AspectRatios[EdgeT.A] значение UnitAspectRatio(Mesh, EdgeT.A)
118         Записывает в AspectRatios[EdgeT.B] значение UnitAspectRatio(Mesh, EdgeT.B)
```

<a id="sym-355043"></a>

## FWaterBooleanUtils::PlanarFlipsOptimization::__anon204311c70102

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 74 · function

```
FWaterBooleanUtils::PlanarFlipsOptimization::__anon204311c70102(const FFlatEdge& A, const FFlatEdge& B)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [&]
74 Возвращает A.MinAspect < B.MinAspect
```

<a id="sym-355044"></a>

## FWaterBooleanUtils::ExtractMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 125 · function

```
void FWaterBooleanUtils::ExtractMesh(AVolume * Volume,FDynamicMesh3 & Mesh)
```

AST · строки 125–189

```
127 Вызывает Mesh.DiscardAttributes()
129 Объявляет — UModel* Model = Volume->Brush;
130 Объявляет — FTransformSRT3d XForm(Volume->GetTransform());
134 Перебор — for (const FBspNode& Node : Model->Nodes)
136   Объявляет — FVector3d Normal = (FVector3d)Node.Plane;
137   Объявляет — FFrame3d Plane(Node.Plane.W * Normal, Normal);
139   Объявляет — int32 NumVerts = (Node.NodeFlags & PF_TwoSided) ? Node.NumVertices / 2 : Node.NumVertices;
140   Если (NumVerts > 0)
142     Объявляет — TArray<int32> VertIndices;
143     Объявляет — TArray<FVector2d> VertPositions2d;
144     Вызывает VertIndices.SetNum(NumVerts)
145     Вызывает VertPositions2d.SetNum(NumVerts)
146     Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVerts; ++VertexIndex)
148       Объявляет — const FVert& Vert = Model->Verts[Node.iVertPool + VertexIndex];
149       Объявляет — FVector3d Point = (FVector3d)Model->Points[Vert.pVertex];
150       Записывает в Point значение XForm.TransformPosition(Point)
151       Записывает в VertIndices[VertexIndex] значение Mesh.AppendVertex(Point)
152       Записывает в VertPositions2d[VertexIndex] значение Plane.ToPlaneUV(Point, 2)
155     Объявляет — TArray<FIndex3i> PolyTriangles;
156     Вызывает PolygonTriangulation::TriangulateSimplePolygon(VertPositions2d, PolyTriangles)
158     Перебор — for (FIndex3i Tri : PolyTriangles)
160       Вызывает Mesh.AppendTriangle(VertIndices[Tri.A], VertIndices[Tri.B], VertIndices[Tri.C])
166 Объявляет — double MinLen, MaxLen, AvgLen;
167 Вызывает TMeshQueries<FDynamicMesh3>::EdgeLengthStats(Mesh, MinLen, MaxLen, AvgLen)
168 Объявляет — FMergeCoincidentMeshEdges Merge(&Mesh);
169 Записывает в Merge.MergeVertexTolerance значение FMathd::Max(Merge.MergeVertexTolerance, MinLen * 0.1)
170 Вызывает Merge.Apply()
174 Если (Mesh.IsClosed() == false)
176   Объявляет — FMeshBoundaryLoops BoundaryLoops(&Mesh, true);
177   Перебор — for (FEdgeLoop& Loop : BoundaryLoops.Loops)
179     Объявляет — FMinimalHoleFiller Filler(&Mesh, Loop);
180     Вызывает Filler.Fill()
185 Цикл — for (int32 k = 0; k < 5; ++k)
187   Вызывает PlanarFlipsOptimization(Mesh)
```

<a id="sym-355045"></a>

## FWaterBooleanUtils::ExtractMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 191 · function

```
void FWaterBooleanUtils::ExtractMesh(FBoxSphereBounds Bounds,FDynamicMesh3 & Mesh)
```

AST · строки 191–201

```
193 Объявляет — FMinimalBoxMeshGenerator MeshGen;
194 Объявляет — FOrientedBox3d Box;
195 Записывает в Box.Frame значение FFrame3d((FVector3d)Bounds.Origin)
196 Записывает в Box.Extents значение (FVector3d)Bounds.BoxExtent
197 Записывает в MeshGen.Box значение Box
198 Вызывает MeshGen.Generate()
199 Вызывает Mesh.Copy(&MeshGen)
200 Вызывает Mesh.DiscardAttributes()
```

<a id="sym-355046"></a>

## FWaterBooleanUtils::ExtractMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 203 · function

```
void FWaterBooleanUtils::ExtractMesh(FAxisAlignedBox3d Bounds,FDynamicMesh3 & Mesh)
```

AST · строки 203–213

```
205 Объявляет — FMinimalBoxMeshGenerator MeshGen;
206 Объявляет — FOrientedBox3d Box;
207 Записывает в Box.Frame значение FFrame3d(Bounds.Center())
208 Записывает в Box.Extents значение Bounds.Extents()
209 Записывает в MeshGen.Box значение Box
210 Вызывает MeshGen.Generate()
211 Вызывает Mesh.Copy(&MeshGen)
212 Вызывает Mesh.DiscardAttributes()
```

<a id="sym-355047"></a>

## FWaterBooleanUtils::ApplyBooleanRepairs

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 215 · function

```
void FWaterBooleanUtils::ApplyBooleanRepairs(FDynamicMesh3 & Mesh,double MergeTolerance)
```

AST · строки 215–232

```
217 Если (Mesh.IsClosed() == false)
220   Объявляет — FMergeCoincidentMeshEdges Merge(&Mesh);
221   Записывает в Merge.MergeVertexTolerance значение MergeTolerance
222   Вызывает Merge.Apply()
225   Объявляет — FMeshBoundaryLoops BoundaryLoops(&Mesh, true);
226   Перебор — for (FEdgeLoop& Loop : BoundaryLoops.Loops)
228     Объявляет — FMinimalHoleFiller Filler(&Mesh, Loop);
229     Вызывает Filler.Fill()
```

<a id="sym-355048"></a>

## FWaterBooleanUtils::MakeNormalizationTransform

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 234 · function

```
void FWaterBooleanUtils::MakeNormalizationTransform(const FAxisAlignedBox3d & Bounds,FTransformSRT3d & ToNormalizedOut,FTransformSRT3d & FromNormalizedOut)
```

AST · строки 234–243

```
238 Объявляет — double WorldSize = Bounds.MaxDim();
239 Записывает в FromNormalizedOut значение FTransformSRT3d::Identity()
240 Вызывает FromNormalizedOut.SetTranslation(Bounds.Center())
241 Вызывает FromNormalizedOut.SetScale(WorldSize * FVector3d::One())
242 Записывает в ToNormalizedOut значение FromNormalizedOut.InverseUnsafe()
```

<a id="sym-355049"></a>

## FWaterBooleanUtils::SetToFaceNormals

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 245 · function

```
void FWaterBooleanUtils::SetToFaceNormals(FDynamicMesh3 & Mesh)
```

AST · строки 245–258

```
247 Вызывает Mesh.EnableAttributes()
248 Объявляет — FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals();
249 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
251   Объявляет — FIndex3i Tri = Mesh.GetTriangle(tid);
252   Объявляет — FVector3d Normal = Mesh.GetTriNormal(tid);
253   Объявляет — int32 e0 = Normals->AppendElement((FVector3f)Normal);
254   Объявляет — int32 e1 = Normals->AppendElement((FVector3f)Normal);
255   Объявляет — int32 e2 = Normals->AppendElement((FVector3f)Normal);
256   Вызывает Normals->SetTriangle(tid, FIndex3i(e0, e1, e2))
```

<a id="sym-355050"></a>

## FWaterBooleanUtils::AccumulateExtrusionVolumes

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 260 · function

```
FDynamicMesh3 FWaterBooleanUtils::AccumulateExtrusionVolumes(const TArray<AWaterBodyExclusionVolume * > & ExclusionVolumes,const FTransformSRT3d & Transform)
```

AST · строки 260–296

```
263 Объявляет — FDynamicMesh3 CombinedVolumes;
265 Объявляет — FTransformSRT3d IdentityTransform;
266 Перебор — for (AWaterBodyExclusionVolume* Volume : ExclusionVolumes)
269   Объявляет — FDynamicMesh3 VolMesh(EMeshComponents::None);
270   Вызывает ExtractMesh(Volume, VolMesh)
272   Вызывает MeshTransforms::ApplyTransform(VolMesh, Transform)
275   Объявляет — FDynamicMesh3 BooleanResultMesh(EMeshComponents::None);
276   Объявляет — FMeshBoolean Boolean(&CombinedVolumes, IdentityTransform, &VolMesh, IdentityTransform, &BooleanResultMesh, FMeshBoolean::EBooleanOp::Union);
279   Объявляет — bool bOK = Boolean.Compute();
280   Если (!bOK)
282     Вызывает ApplyBooleanRepairs(BooleanResultMesh)
286   Вызывает MeshTransforms::ApplyTransform(BooleanResultMesh, Boolean.ResultTransform)
288   Записывает в CombinedVolumes значение MoveTemp(BooleanResultMesh)
291   Объявляет — FQEMSimplification Simplifier(&CombinedVolumes);
292   Вызывает Simplifier.SimplifyToMinimalPlanar(0.25)
295 Возвращает MoveTemp(CombinedVolumes)
```

<a id="sym-355051"></a>

## FWaterBooleanUtils::MakeBoxCollisionMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 298 · function

```
FDynamicMesh3 FWaterBooleanUtils::MakeBoxCollisionMesh(FAxisAlignedBox3d WorldBoxBounds,const TArray<AWaterBodyExclusionVolume * > & ExclusionVolumes)
```

AST · строки 298–343

```
301 Объявляет — FTransformSRT3d ToUnitTransform, FromUnitTransform;
302 Вызывает MakeNormalizationTransform(WorldBoxBounds, ToUnitTransform, FromUnitTransform)
305 Объявляет — FDynamicMesh3 CombinedVolumes = AccumulateExtrusionVolumes(ExclusionVolumes, ToUnitTransform);
309 Объявляет — double MinLen, MaxLen, AvgLen;
310 Вызывает TMeshQueries<FDynamicMesh3>::EdgeLengthStats(CombinedVolumes, MinLen, MaxLen, AvgLen)
313 Объявляет — FDynamicMesh3 BoxMesh(EMeshComponents::None);
314 Вызывает ExtractMesh(WorldBoxBounds, BoxMesh)
315 Вызывает MeshTransforms::ApplyTransform(BoxMesh, ToUnitTransform)
318 Объявляет — FDynamicMesh3 FinalResultMesh(EMeshComponents::None);
319 Объявляет — FTransform3d IdentityTransform;
320 Объявляет — FMeshBoolean Subtract(&BoxMesh, IdentityTransform, &CombinedVolumes, IdentityTransform, &FinalResultMesh, FMeshBoolean::EBooleanOp::Difference);
321 Объявляет — bool bOK = Subtract.Compute();
322 Если (!bOK)
324   Вызывает ApplyBooleanRepairs(FinalResultMesh)
327 Вызывает MeshTransforms::ApplyTransform(FinalResultMesh, Subtract.ResultTransform)
330 Объявляет — FQEMSimplification Simplifier(&FinalResultMesh);
331 Вызывает Simplifier.SimplifyToMinimalPlanar(0.25)
334 Цикл — for (int32 k = 0; k < 5; ++k)
336   Вызывает PlanarFlipsOptimization(FinalResultMesh)
340 Вызывает MeshTransforms::ApplyTransform(FinalResultMesh, FromUnitTransform)
342 Возвращает MoveTemp(FinalResultMesh)
```

<a id="sym-355052"></a>

## FWaterBooleanUtils::GetBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 345 · function

```
FAxisAlignedBox3d FWaterBooleanUtils::GetBounds(const AWaterBodyExclusionVolume * Volume,double ExpansionSize)
```

AST · строки 345–351

```
347 Объявляет — FBoxSphereBounds VolBoundsF = Volume->GetBounds();
348 Возвращает FAxisAlignedBox3d( (FVector3d)VolBoundsF.Origin - (FVector3d)VolBoundsF.BoxExtent - ExpansionSize * FVector3d::One(), (FVector3d)VolBoundsF.Origin + (FVector3d)VolBoundsF.BoxExtent + ExpansionSize * FVector3d::One())
```

<a id="sym-355053"></a>

## FWaterBooleanUtils::GetBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 353 · function

```
FAxisAlignedBox3d FWaterBooleanUtils::GetBounds(const TArray<AWaterBodyExclusionVolume * > & Volumes)
```

AST · строки 353–361

```
355 Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
356 Перебор — for (AWaterBodyExclusionVolume* Volume : Volumes)
358   Вызывает Bounds.Contain(GetBounds(Volume))
360 Возвращает Bounds
```

<a id="sym-355054"></a>

## FWaterBooleanUtils::ClusterExclusionVolumes

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 363 · function

```
void FWaterBooleanUtils::ClusterExclusionVolumes(const TArray<AWaterBodyExclusionVolume * > & AllVolumes,TArray<TArray<AWaterBodyExclusionVolume * >> & VolumeClustersOut,double BoxExpandSize)
```

AST · строки 363–438

```
368 Объявляет — int32 NumVolumes = AllVolumes.Num();
369 Если (NumVolumes == 1)
371   Вызывает VolumeClustersOut.Add(AllVolumes)
372   Завершает вызов без значения
376 Вызывает VolumeClustersOut.Add({ AllVolumes[0] })
377 Объявляет — TArray<FAxisAlignedBox3d> ClusterBounds;
378 Вызывает ClusterBounds.Add(GetBounds(AllVolumes[0], BoxExpandSize))
381 Цикл — for (int32 k = 1; k < NumVolumes; ++k)
383   Объявляет — FAxisAlignedBox3d VolBounds = GetBounds(AllVolumes[k], BoxExpandSize);
386   Объявляет — bool bIntersected = false;
387   Цикл — for (int32 ci = 0; ci < VolumeClustersOut.Num() && bIntersected == false; ++ci)
389     Если (ClusterBounds[ci].Intersects(VolBounds))
391       Вызывает ClusterBounds[ci].Contain(VolBounds)
392       Вызывает VolumeClustersOut[ci].Add(AllVolumes[k])
393       Записывает в bIntersected значение true
398   Если (!bIntersected)
400     Вызывает VolumeClustersOut.Add({ AllVolumes[k] })
401     Вызывает ClusterBounds.Add(VolBounds)
406 Объявляет — int32 MergeFrom = -1, MergeTo = -1;
407 Тело цикла — do
410   Записывает в MergeFrom значение -1
411   Цикл — for (int32 i = 0; i < VolumeClustersOut.Num() && MergeFrom < 0; ++i)
413     Цикл — for (int32 j = i + 1; j < VolumeClustersOut.Num(); ++j)
415       Если (ClusterBounds[i].Intersects(ClusterBounds[j]))
417         Записывает в MergeFrom значение j
418         Записывает в MergeTo значение i
419         Выходит из ближайшего цикла или switch — break;
424   Если (MergeFrom >= 0)
426     Объявляет — TArray<AWaterBodyExclusionVolume*> Tmp = VolumeClustersOut[MergeFrom];
427     Цикл — for (int32 k = 0; k < Tmp.Num(); ++k)
429       Вызывает VolumeClustersOut[MergeTo].Add(Tmp[k])
431     Вызывает ClusterBounds[MergeTo].Contain(ClusterBounds[MergeFrom])
433     Вызывает VolumeClustersOut.RemoveAtSwap(MergeFrom, EAllowShrinking::No)
434     Вызывает ClusterBounds.RemoveAtSwap(MergeFrom, EAllowShrinking::No)
407 Условие продолжения — (MergeFrom >= 0)
```

<a id="sym-355055"></a>

## FWaterBooleanUtils::FindRemainingBoxSpaceXY

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 440 · function

```
void FWaterBooleanUtils::FindRemainingBoxSpaceXY(const FAxisAlignedBox3d & OuterBox,const FAxisAlignedBox3d & RemoveBox,TArray<FAxisAlignedBox3d> & BoxesOut)
```

AST · строки 440–475

```
443 Если (OuterBox.Intersects(RemoveBox) == false)
445   Вызывает BoxesOut.Add(OuterBox)
446   Завершает вызов без значения
450 Объявляет — FAxisAlignedBox3d LeftBox = OuterBox;
451 Записывает в LeftBox.Max.X значение FMathd::Max(RemoveBox.Min.X, LeftBox.Min.X)
452 Объявляет — FAxisAlignedBox3d RightBox = OuterBox;
453 Записывает в RightBox.Min.X значение FMathd::Min(RemoveBox.Max.X, RightBox.Max.X)
456 Объявляет — FAxisAlignedBox3d MiddleBox = OuterBox;
457 Записывает в MiddleBox.Min.X значение LeftBox.Max.X
458 Записывает в MiddleBox.Max.X значение RightBox.Min.X
461 Объявляет — FAxisAlignedBox3d TopBox = MiddleBox;
462 Записывает в TopBox.Min.Y значение FMathd::Min(RemoveBox.Max.Y, MiddleBox.Max.Y)
463 Объявляет — FAxisAlignedBox3d BottomBox = MiddleBox;
464 Записывает в BottomBox.Max.Y значение FMathd::Max(RemoveBox.Min.Y, BottomBox.Min.Y)
466 Объявляет — FAxisAlignedBox3d Boxes[4] = { LeftBox, RightBox, TopBox, BottomBox };
467 Цикл — for (int32 j = 0; j < 4; ++j)
469   Вызывает checkSlow(OuterBox.Contains(Boxes[j]))
470   Если (Boxes[j].Volume() > 0)
472     Вызывает BoxesOut.Add(Boxes[j])
```

<a id="sym-355056"></a>

## FWaterBooleanUtils::FillEmptySpaceAroundBoxesXY

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 477 · function

```
void FWaterBooleanUtils::FillEmptySpaceAroundBoxesXY(const FAxisAlignedBox3d & Box,const TArray<FAxisAlignedBox3d> & ContentBoxes,TArray<FAxisAlignedBox3d> & FillBoxesOut,double OverlapAmount)
```

AST · строки 477–507

```
484 Объявляет — TArray<FAxisAlignedBox3d> CurrentSet, NextSet;
485 Вызывает CurrentSet.Add(Box)
488 Перебор — for (FAxisAlignedBox3d ContentBox : ContentBoxes)
490   Перебор — for (const FAxisAlignedBox3d& CurrentBox : CurrentSet)
492     Вызывает FindRemainingBoxSpaceXY(CurrentBox, ContentBox, NextSet)
495   Записывает в CurrentSet значение NextSet
496   Вызывает NextSet.Reset()
499 Перебор — for (FAxisAlignedBox3d CurrentBox : CurrentSet)
501   Обновляет CurrentBox.Min.X операцией -= с OverlapAmount
502   Обновляет CurrentBox.Min.Y операцией -= с OverlapAmount
503   Обновляет CurrentBox.Max.X операцией += с OverlapAmount
504   Обновляет CurrentBox.Max.Y операцией += с OverlapAmount
505   Вызывает FillBoxesOut.Add(CurrentBox)
```

<a id="sym-355057"></a>

## FWaterBooleanUtils::IsConvex

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 509 · function

```
bool FWaterBooleanUtils::IsConvex(const FPolygon2d & Polygon)
```

AST · строки 509–560

```
511 Объявляет — const TArray<FVector2d>& Vertices = Polygon.GetVertices();
512 Объявляет — int32 N = Vertices.Num();
513 Объявляет — int32 CurIndex = 0;
514 Объявляет — FLine2d CurLine;
515 Объявляет — FVector2d CurLineEnd;
516 Объявляет — bool bFoundStart = false;
517 Тело цикла — do
518   Записывает в CurLineEnd значение Vertices[CurIndex + 1]
519   Записывает в CurLine значение FLine2d::FromPoints(Vertices[CurIndex], CurLineEnd)
520   Записывает в bFoundStart значение (CurLine.Direction.SquaredLength() > 0.99)
521   Операция — CurIndex++
517 Условие продолжения — (bFoundStart == false && CurIndex < N - 1)
524 Если (CurIndex == N - 1)
526   Возвращает false
529 Объявляет — int32 TurningSide = 0;
531 Операция — CurIndex++
532 Цикл с условием — while (CurIndex <= N + 1) // must test point 2 against line [N-1,0]
534   Объявляет — FVector2d Next = Vertices[CurIndex % N];
535   Объявляет — int32 Side = CurLine.WhichSide(Next);
536   Если (Side != 0)
538     Если (TurningSide == 0)
540       Записывает в TurningSide значение Side
542     Иначе
542       Если (Side * TurningSide < 0)
544         Возвращает false
547   Объявляет — FLine2d NextLine = FLine2d::FromPoints(CurLineEnd, Next);
548   Если (NextLine.Direction.SquaredLength() > 0.99)
550     Записывает в CurLine значение NextLine
551     Записывает в CurLineEnd значение Next
553   Операция — CurIndex++
555 Если (TurningSide == 0)
557   Возвращает true
559 Возвращает true
```

<a id="sym-355058"></a>

## FWaterBooleanUtils::MakeSweepConvex

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 562 · function

```
void FWaterBooleanUtils::MakeSweepConvex(const TArray<FVector3d> & VertexLoop,const FVector3d & SweepVector,FKConvexElem & ConvexOut)
```

AST · строки 562–573

```
564 Объявляет — int32 N = VertexLoop.Num();
565 Вызывает ConvexOut.VertexData.SetNum(2 * N)
566 Цикл — for (int32 k = 0; k < N; ++k)
568   Записывает в ConvexOut.VertexData[k] значение (FVector)(VertexLoop[k])
569   Записывает в ConvexOut.VertexData[N + k] значение (FVector)(VertexLoop[k] + SweepVector)
572 Вызывает ConvexOut.UpdateElemBox()
```

<a id="sym-355059"></a>

## FWaterBooleanUtils::MakeSweepConvex

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 575 · function

```
void FWaterBooleanUtils::MakeSweepConvex(const TArray<FVector3d> & VertexLoop,const FFrame3d & BasePlane,FKConvexElem & ConvexOut)
```

AST · строки 575–587

```
577 Объявляет — int32 N = VertexLoop.Num();
578 Вызывает ConvexOut.VertexData.SetNum(2 * N)
579 Цикл — for (int32 k = 0; k < N; ++k)
581   Записывает в ConvexOut.VertexData[k] значение (FVector)(VertexLoop[k])
582   Объявляет — FVector3d PlanePos = BasePlane.ToPlane(VertexLoop[k]);
583   Записывает в ConvexOut.VertexData[N + k] значение (FVector)(PlanePos)
586 Вызывает ConvexOut.UpdateElemBox()
```

<a id="sym-355060"></a>

## FWaterBooleanUtils::MakeSweepConvex

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 589 · function

```
void FWaterBooleanUtils::MakeSweepConvex(const FPolygon2d & Polygon,const FFrame3d & Plane,const FVector3d & SweepVector,FKConvexElem & ConvexOut)
```

AST · строки 589–603

```
591 Объявляет — const TArray<FVector2d>& Vertices = Polygon.GetVertices();
592 Объявляет — int32 N = Vertices.Num();
593 Вызывает ConvexOut.VertexData.SetNum(2 * N)
594 Цикл — for (int32 k = 0; k < N; ++k)
596   Объявляет — FVector2d Pos2 = Vertices[k];
597   Объявляет — FVector3d Position = Plane.FromPlaneUV(Pos2);
598   Записывает в ConvexOut.VertexData[k] значение (FVector)(Position)
599   Записывает в ConvexOut.VertexData[N + k] значение (FVector)(Position + SweepVector)
602 Вызывает ConvexOut.UpdateElemBox()
```

<a id="sym-355061"></a>

## FWaterBooleanUtils::MakePerTriangleSweepConvexDecomposition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 605 · function

```
void FWaterBooleanUtils::MakePerTriangleSweepConvexDecomposition(const FDynamicMesh3 & Mesh,TArray<FKConvexElem> & Convexes,double DotThreshold)
```

AST · строки 605–627

```
607 Объявляет — FAxisAlignedBox3d Bounds = Mesh.GetBounds();
608 Объявляет — FVector3d VerticalDir = FVector3d::UnitZ();
609 Объявляет — FVector3d OffsetVec = (-VerticalDir) * (Bounds.Max.Z - Bounds.Min.Z);
610 Объявляет — FFrame3d BasePlane(Bounds.Center(), VerticalDir);
611 Записывает в BasePlane.Origin.Z значение Bounds.Min.Z
613 Объявляет — TArray<FVector3d> Tri;
614 Вызывает Tri.SetNum(3)
615 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
617   Объявляет — FVector3d TriNormal = Mesh.GetTriNormal(tid);
618   Если (TriNormal.Dot(VerticalDir) > DotThreshold)
620     Вызывает Mesh.GetTriVertices(tid, Tri[0], Tri[1], Tri[2])
621     Объявляет — FKConvexElem Convex;
623     Вызывает MakeSweepConvex(Tri, BasePlane, Convex)
624     Вызывает Convexes.Add(Convex)
```

<a id="sym-355062"></a>

## FWaterBooleanUtils::FindConvexPairedTrisFromPlanarMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 629 · function

```
void FWaterBooleanUtils::FindConvexPairedTrisFromPlanarMesh(FDynamicMesh3 & Mesh,const FFrame3d & Plane,TArray<FPolygon2d> & PlanePolygons)
```

AST · строки 629–727

```
631 Объявляет — auto GetXY = [](const FVector3d& P) { return FVector2d(P.X, P.Y); };
634 Объявляет — FVector3d Normal = Plane.Z();
635 Перебор — for (int32 vid : Mesh.VertexIndicesItr())
637   Объявляет — FVector3d Pos = Mesh.GetVertex(vid);
638   Объявляет — FVector2d Pos2 = Plane.ToPlaneUV(Pos);
639   Объявляет — double Dist = (Pos - Plane.Origin).Dot(Normal);
640   Вызывает Mesh.SetVertex(vid, FVector3d(Pos2.X, Pos2.Y, Dist))
644 Объявляет — TArray<bool> DoneT;
645 Вызывает DoneT.Init(false, Mesh.MaxTriangleID())
646 Объявляет — TArray<int32> RemainingT;
647 Вызывает RemainingT.Reserve(Mesh.TriangleCount())
648 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
650   Вызывает RemainingT.Add(tid)
655 Объявляет — TArray<FVector2d> Loop, SaveLoop;
656 Цикл с условием — while (RemainingT.Num() > 0)
658   Объявляет — int32 tid = RemainingT.Pop(EAllowShrinking::No);
659   Если (DoneT[tid])
661     Переходит к следующей итерации — continue;
663   Записывает в DoneT[tid] значение true
665   Объявляет — FIndex3i TriVerts = Mesh.GetTriangle(tid);
666   Объявляет — FIndex3i TriEdges = Mesh.GetTriEdges(tid);
668   Вызывает Loop.SetNum(3)
669   Записывает в Loop[0] значение GetXY(Mesh.GetVertex(TriVerts.A))
670   Записывает в Loop[1] значение GetXY(Mesh.GetVertex(TriVerts.B))
671   Записывает в Loop[2] значение GetXY(Mesh.GetVertex(TriVerts.C))
672   Объявляет — int32 Sign = FLine2d::FromPoints(Loop[0], Loop[1]).WhichSide(Loop[2]);
674   Цикл — for (int32 i = 0; i < 3; ++i)
676     Объявляет — FIndex2i EdgeT = Mesh.GetEdgeT(TriEdges[i]);
677     Объявляет — int32 OtherTriID = (EdgeT.A == tid) ? EdgeT.B : EdgeT.A;
678     Если (OtherTriID == FDynamicMesh3::InvalidID || DoneT[OtherTriID])
680       Переходит к следующей итерации — continue;
683     Объявляет — FIndex3i OTherTriVerts = Mesh.GetTriangle(OtherTriID);
684     Объявляет — int32 j = (i + 1) % 3;
685     Объявляет — int32 k = (i + 2) % 3;
686     Объявляет — int32 d = IndexUtil::FindTriOtherVtx(TriVerts[j], TriVerts[i], OTherTriVerts);
688     Объявляет — FVector2d V = GetXY(Mesh.GetVertex(d));
689     Объявляет — FLine2d LineKI = FLine2d::FromPoints(Loop[k], Loop[i]);
690     Если (LineKI.WhichSide(V) < 0)
692       Переходит к следующей итерации — continue;
694     Объявляет — FLine2d LineKJ = FLine2d::FromPoints(Loop[k], Loop[j]);
695     Если (LineKJ.WhichSide(V) > 0)
697       Переходит к следующей итерации — continue;
702     Записывает в SaveLoop значение Loop
703     Вызывает Loop.Insert(V, j)
704     Если (IsConvex(FPolygon2d(Loop)) == false)
706       Записывает в Loop значение SaveLoop
708     Иначе
711       Записывает в DoneT[OtherTriID] значение true
712       Выходит из ближайшего цикла или switch — break;
716   Объявляет — FPolygon2d Polygon(Loop);
717   Вызывает PlanePolygons.Add(Polygon)
721 Перебор — for (int32 vid : Mesh.VertexIndicesItr())
723   Объявляет — FVector3d Pos2 = Mesh.GetVertex(vid);
724   Объявляет — FVector3d Pos3 = Plane.FromPlaneUV(FVector2d(Pos2.X, Pos2.Y)) + Pos2.Z * Normal;
725   Вызывает Mesh.SetVertex(vid, Pos3)
```

<a id="sym-355063"></a>

## FWaterBooleanUtils::FindConvexPairedTrisFromPlanarMesh::__anon204311c70202

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 631 · function

```
FWaterBooleanUtils::FindConvexPairedTrisFromPlanarMesh::__anon204311c70202(const FVector3d& P)
```

Лямбда AST · строки 631–631

```
631 Захват лямбды — []
631 Возвращает FVector2d(P.X, P.Y)
```

<a id="sym-355064"></a>

## FWaterBooleanUtils::GetTriangleSetBoundaryLoop

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 729 · function

```
bool FWaterBooleanUtils::GetTriangleSetBoundaryLoop(const FDynamicMesh3 & Mesh,const TArray<int32> & Tris,FEdgeLoop & Loop)
```

AST · строки 729–808

```
731 Записывает в Loop.Mesh значение &Mesh
736 Объявляет — TArray<int32> Edges;
737 Перебор — for (int32 tid : Tris)
739   Объявляет — FIndex3i TriEdges = Mesh.GetTriEdges(tid);
740   Цикл — for (int32 j = 0; j < 3; ++j)
742     Объявляет — FIndex2i EdgeT = Mesh.GetEdgeT(TriEdges[j]);
743     Объявляет — int32 OtherT = (EdgeT.A == tid) ? EdgeT.B : EdgeT.A;
744     Если (OtherT == FDynamicMesh3::InvalidID || Tris.Contains(OtherT) == false)
746       Вызывает Edges.AddUnique(TriEdges[j])
753 Объявляет — int32 NumEdges = Edges.Num();
754 Объявляет — int32 StartEdge = Edges[0];
755 Объявляет — FIndex2i StartEdgeT = Mesh.GetEdgeT(StartEdge);
756 Объявляет — int32 InTri = Tris.Contains(StartEdgeT.A) ? StartEdgeT.A : StartEdgeT.B;
757 Объявляет — FIndex2i StartEdgeV = Mesh.GetEdgeV(StartEdge);
758 Вызывает IndexUtil::OrientTriEdge(StartEdgeV.A, StartEdgeV.B, Mesh.GetTriangle(InTri))
759 Вызывает Loop.Vertices.Reset()
760 Вызывает Loop.Vertices.Add(StartEdgeV.A)
761 Вызывает Loop.Vertices.Add(StartEdgeV.B)
762 Объявляет — int32 CurEndVert = Loop.Vertices.Last();
763 Объявляет — int32 PrevEdge = StartEdge;
764 Вызывает Loop.Edges.Reset()
765 Вызывает Loop.Edges.Add(StartEdge)
766 Объявляет — int32 NumEdgesUsed = 1;
767 Объявляет — bool bContinue = true;
768 Тело цикла — do
769   Записывает в bContinue значение false
770   Перебор — for (int32 eid : Mesh.VtxEdgesItr(CurEndVert))
772     Если (eid != PrevEdge && Edges.Contains(eid) && Loop.Edges.Contains(eid) == false)
774       Объявляет — FIndex2i EdgeV = Mesh.GetEdgeV(eid);
775       Объявляет — int32 NextV = (EdgeV.A == CurEndVert) ? EdgeV.B : EdgeV.A;
776       Если (NextV == Loop.Vertices[0])
778         Вызывает Loop.Edges.Add(eid)
779         Операция — NumEdgesUsed++
780         Записывает в bContinue значение false
781         Выходит из ближайшего цикла или switch — break;
783       Иначе
785         Если (Loop.Vertices.Contains(NextV))
787           Возвращает false
789         Вызывает Loop.Edges.Add(eid)
790         Записывает в PrevEdge значение eid
791         Вызывает Loop.Vertices.Add(NextV)
792         Операция — NumEdgesUsed++
793         Записывает в CurEndVert значение NextV
794         Записывает в bContinue значение true
795         Выходит из ближайшего цикла или switch — break;
768 Условие продолжения — (bContinue)
802 Если (NumEdgesUsed != Edges.Num())
804   Возвращает false
807 Возвращает true
```

<a id="sym-355065"></a>

## FWaterBooleanUtils::TriSetToBoundaryPolygon

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 810 · function

```
bool FWaterBooleanUtils::TriSetToBoundaryPolygon(FDynamicMesh3 & MeshXY,const TArray<int32> & Tris,FPolygon2d & PolygonOut)
```

AST · строки 810–823

```
812 Объявляет — FEdgeLoop BoundaryLoop;
813 Если (GetTriangleSetBoundaryLoop(MeshXY, Tris, BoundaryLoop))
815   Перебор — for (int32 vid : BoundaryLoop.Vertices)
817     Объявляет — FVector3d V = MeshXY.GetVertex(vid);
818     Вызывает PolygonOut.AppendVertex(FVector2d(V.X, V.Y))
820   Возвращает true
822 Возвращает false
```

<a id="sym-355066"></a>

## FWaterBooleanUtils::CanAppendTriConvex

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 825 · function

```
bool FWaterBooleanUtils::CanAppendTriConvex(FDynamicMesh3 & MeshXY,const TArray<int32> & Tris,int32 TestTri)
```

AST · строки 825–835

```
827 Объявляет — TArray<int32> AllTris(Tris);
828 Вызывает AllTris.Add(TestTri)
829 Объявляет — FPolygon2d Polygon;
830 Если (TriSetToBoundaryPolygon(MeshXY, AllTris, Polygon))
832   Возвращает IsConvex(Polygon)
834 Возвращает false
```

<a id="sym-355067"></a>

## FWaterBooleanUtils::FindConvexPolygonsFromPlanarMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 837 · function

```
void FWaterBooleanUtils::FindConvexPolygonsFromPlanarMesh(FDynamicMesh3 & Mesh,const FFrame3d & Plane,TArray<FPolygon2d> & PlanePolygons)
```

AST · строки 837–922

```
839 Объявляет — auto GetXY = [](const FVector3d& P) { return FVector2d(P.X, P.Y); };
842 Объявляет — FVector3d Normal = Plane.Z();
843 Перебор — for (int32 vid : Mesh.VertexIndicesItr())
845   Объявляет — FVector3d Pos = Mesh.GetVertex(vid);
846   Объявляет — FVector2d Pos2 = Plane.ToPlaneUV(Pos);
847   Объявляет — double Dist = (Pos - Plane.Origin).Dot(Normal);
848   Вызывает Mesh.SetVertex(vid, FVector3d(Pos2.X, Pos2.Y, Dist))
852 Объявляет — TArray<bool> DoneT;
853 Вызывает DoneT.Init(false, Mesh.MaxTriangleID())
854 Объявляет — TArray<int32> RemainingT;
855 Вызывает RemainingT.Reserve(Mesh.TriangleCount())
856 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
858   Вызывает RemainingT.Add(tid)
863 Цикл с условием — while (RemainingT.Num() > 0)
865   Объявляет — int32 SeedTID = RemainingT.Pop(EAllowShrinking::No);
866   Если (DoneT[SeedTID])
868     Переходит к следующей итерации — continue;
870   Записывает в DoneT[SeedTID] значение true
872   Объявляет — TArray<int32> ConvexSet;
873   Вызывает ConvexSet.Add(SeedTID)
875   Объявляет — TArray<int32> NbrSet;
876   Объявляет — auto PushNewNbrTrisFunc = [&](int32 tid) { FIndex3i NbrTris = Mesh.GetTriNeighbourTris(tid); for (int32 j = 0; j < 3; ++j) { if (NbrTris[j] >= 0 && DoneT[NbrTris[j]] == false && NbrSet.Contains(NbrTris[j]) == false) { NbrSet.Add(NbrTris[j]); } } };
886   Вызывает PushNewNbrTrisFunc(SeedTID)
888   Объявляет — bool bFound = false;
889   Тело цикла — do
891     Записывает в bFound значение false
892     Перебор — for (int32 NbrTID : NbrSet)
894       Если (CanAppendTriConvex(Mesh, ConvexSet, NbrTID))
896         Вызывает ConvexSet.Add(NbrTID)
897         Записывает в DoneT[NbrTID] значение true
898         Вызывает NbrSet.Remove(NbrTID)
899         Вызывает PushNewNbrTrisFunc(NbrTID)
900         Записывает в bFound значение true
901         Выходит из ближайшего цикла или switch — break;
889   Условие продолжения — (bFound)
907   Объявляет — FPolygon2d Polygon;
908   Объявляет — bool bResult = TriSetToBoundaryPolygon(Mesh, ConvexSet, Polygon);
909   Если (bResult)
911     Вызывает PlanePolygons.Add(Polygon)
916 Перебор — for (int32 vid : Mesh.VertexIndicesItr())
918   Объявляет — FVector3d Pos2 = Mesh.GetVertex(vid);
919   Объявляет — FVector3d Pos3 = Plane.FromPlaneUV(FVector2d(Pos2.X, Pos2.Y)) + Pos2.Z * Normal;
920   Вызывает Mesh.SetVertex(vid, Pos3)
```

<a id="sym-355068"></a>

## FWaterBooleanUtils::FindConvexPolygonsFromPlanarMesh::__anon204311c70302

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 839 · function

```
FWaterBooleanUtils::FindConvexPolygonsFromPlanarMesh::__anon204311c70302(const FVector3d& P)
```

Лямбда AST · строки 839–839

```
839 Захват лямбды — []
839 Возвращает FVector2d(P.X, P.Y)
```

<a id="sym-355069"></a>

## FWaterBooleanUtils::FindConvexPolygonsFromPlanarMesh::__anon204311c70402

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 876 · function

```
FWaterBooleanUtils::FindConvexPolygonsFromPlanarMesh::__anon204311c70402(int32 tid)
```

Лямбда AST · строки 876–885

```
876 Захват лямбды — [&]
877 Объявляет — FIndex3i NbrTris = Mesh.GetTriNeighbourTris(tid);
878 Цикл — for (int32 j = 0; j < 3; ++j)
880   Если (NbrTris[j] >= 0 && DoneT[NbrTris[j]] == false && NbrSet.Contains(NbrTris[j]) == false)
882     Вызывает NbrSet.Add(NbrTris[j])
```

<a id="sym-355070"></a>

## FWaterBooleanUtils::MakeClusteredTrianglesSweepConvexDecomposition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 924 · function

```
void FWaterBooleanUtils::MakeClusteredTrianglesSweepConvexDecomposition(const FDynamicMesh3 & Mesh,TArray<FKConvexElem> & Convexes,double DotThreshold)
```

AST · строки 924–994

```
926 Объявляет — FAxisAlignedBox3d Bounds = Mesh.GetBounds();
927 Объявляет — FVector3d VerticalDir = FVector3d::UnitZ();
928 Объявляет — FVector3d OffsetVec = (-VerticalDir) * (Bounds.Max.Z - Bounds.Min.Z);
931 Объявляет — TArray<int32> Triangles;
932 Объявляет — TArray<int32> PossibleFlipTris;
933 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
935   Объявляет — double VertDot = Mesh.GetTriNormal(tid).Dot(VerticalDir);
936   Если (VertDot > DotThreshold)
938     Вызывает Triangles.Add(tid)
940   Иначе
940     Если (FMathd::Abs(VertDot) > DotThreshold)
942       Вызывает PossibleFlipTris.Add(tid)
948 Перебор — for (int32 tid : PossibleFlipTris)
950   Объявляет — FIndex3i TriNbrs = Mesh.GetTriNeighbourTris(tid);
951   Объявляет — FAxisAlignedBox3d NbrVertBounds = FAxisAlignedBox3d::Empty();
952   Объявляет — int32 NbrInSetCount = 0;
953   Цикл — for (int32 j = 0; j < 3; ++j)
955     Если (Triangles.Contains(TriNbrs[j]))
957       Вызывает NbrVertBounds.Contain(Mesh.GetTriBounds(TriNbrs[j]))
959     Операция — NbrInSetCount++
961   Объявляет — FInterval1d ZRange(NbrVertBounds.Min.Z, NbrVertBounds.Max.Z);
962   Если (NbrInSetCount > 0 && ZRange.Contains(Mesh.GetTriCentroid(tid).Z))
964     Вызывает Triangles.Add(tid)
970 Объявляет — FMeshConnectedComponents Components(&Mesh);
971 Вызывает Components.FindConnectedTriangles(Triangles)
972 Цикл — for (int32 k = 0; k < Components.Num(); ++k)
974   Объявляет — FDynamicSubmesh3 SubmeshCalc(&Mesh, Components.GetComponent(k).Indices);
975   Объявляет — FDynamicMesh3& Submesh = SubmeshCalc.GetSubmesh();
976   Объявляет — FFrame3d Plane(Submesh.GetBounds().Center(), VerticalDir);
978   Объявляет — TArray<FPolygon2d> Polygons;
979   Вызывает FindConvexPairedTrisFromPlanarMesh(Submesh, Plane, Polygons)
982   Перебор — for (const FPolygon2d& Polygon : Polygons)
984     Если (IsConvex(Polygon) == false)
986       Вызывает UE_LOGF(LogWater, Warning, "UE::Water::MakeClusteredTrianglesSweepConvexDecomposition : Polygon is not convex!")
988     Объявляет — FKConvexElem Convex;
989     Вызывает MakeSweepConvex(Polygon, Plane, OffsetVec, Convex)
990     Вызывает Convexes.Add(Convex)
```

<a id="sym-355071"></a>

## FWaterBooleanUtils::GenerateSubtractSweepConvexDecomposition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 996 · function

```
void FWaterBooleanUtils::GenerateSubtractSweepConvexDecomposition(const FDynamicMesh3 & MeshIn,FAxisAlignedBox3d & BaseClipBoxOut,TArray<FKConvexElem> & ConvexesOut)
```

AST · строки 996–1050

```
1000 Объявляет — FAxisAlignedBox3d Bounds = MeshIn.GetBounds();
1001 Объявляет — double MinZ = Bounds.Min.Z, MaxZ = Bounds.Max.Z;
1002 Объявляет — double ZHeight = MaxZ - MinZ;
1005 Объявляет — int32 IntervalSteps = 64;
1006 Объявляет — TArray<int32> ZHistogram;
1007 Объявляет — TArray<FInterval1d> ZHistBinRanges;
1008 Вызывает ZHistogram.Init(0, IntervalSteps)
1009 Вызывает ZHistBinRanges.Init(FInterval1d::Empty(), IntervalSteps)
1010 Перебор — for (const FVector3d Pos : MeshIn.VerticesItr())
1012   Объявляет — double Zt = (Pos.Z - MinZ) / ZHeight;
1013   Объявляет — int32 Bin = FMathd::Clamp((int32)(Zt * (double)IntervalSteps), 0, IntervalSteps - 1);
1014   Обновляет ZHistogram[Bin] операцией += с 1
1015   Вызывает ZHistBinRanges[Bin].Contain(Pos.Z)
1019 Объявляет — int32 MaxBinIndex = 1;
1020 Цикл — for (int32 k = 2; k < IntervalSteps - 1; ++k)
1022   Если (ZHistogram[k] > ZHistogram[MaxBinIndex])
1024     Записывает в MaxBinIndex значение k
1027 Объявляет — double BinSize = ZHeight / (double)IntervalSteps;
1028 Объявляет — double BaseZ = ZHistBinRanges[MaxBinIndex].Max;
1029 Если (MaxBinIndex == 1 && ZHistogram[1] == 0)
1031   Записывает в BaseZ значение Bounds.Center().Z
1032   Вызывает UE_LOGF(LogWater, Display, "UE::Water::GenerateSubtractSweepConvexDecomposition : Invalid Configuration - either no cut, or through-hole")
1036 Записывает в BaseClipBoxOut значение Bounds
1037 Записывает в BaseClipBoxOut.Max.Z значение BaseZ
1040 Объявляет — FFrame3d CutPlane( FVector3d(0, 0, BaseZ + 100.0f * FMathf::ZeroTolerance), FVector3d::UnitZ());
1043 Объявляет — FDynamicMesh3 CutMesh = MeshIn;
1044 Объявляет — FMeshPlaneCut Cut(&CutMesh, CutPlane.Origin, -CutPlane.Z());
1045 Вызывает Cut.Cut()
1049 Вызывает MakeClusteredTrianglesSweepConvexDecomposition(CutMesh, ConvexesOut)
```

<a id="sym-355072"></a>

## FWaterBooleanUtils::BuildOceanCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.cpp, строка 1052 · function

```
void FWaterBooleanUtils::BuildOceanCollisionComponents(FBoxSphereBounds WorldBoxIn,FTransform ActorTransform,const TArray<AWaterBodyExclusionVolume * > & ExclusionVolumes,TArray<FBoxSphereBounds> & Boxes,TArray<TArray<FKConvexElem>> & MeshConvexes,double WorldMeshBufferWidth,double WorldBoxOverlap)
```

AST · строки 1052–1142

```
1061 Объявляет — FAxisAlignedBox3d WorldBox( (FVector3d)WorldBoxIn.Origin - (FVector3d)WorldBoxIn.BoxExtent, (FVector3d)WorldBoxIn.Origin + (FVector3d)WorldBoxIn.BoxExtent);
1067 Объявляет — TArray<AWaterBodyExclusionVolume*> IntersectingVolumes;
1068 Перебор — for (AWaterBodyExclusionVolume* Volume : ExclusionVolumes)
1071   Объявляет — FAxisAlignedBox3d VolBounds = GetBounds(Volume);
1072   Если (WorldBox.Intersects(VolBounds) && WorldBox.Contains(VolBounds) == false)
1074     Вызывает IntersectingVolumes.Add(Volume)
1079 Если (IntersectingVolumes.Num() == 0)
1081   Объявляет — FBoxSphereBounds LocalBox = WorldBoxIn.TransformBy(ActorTransform.Inverse());
1082   Вызывает Boxes.Add(LocalBox)
1083   Завершает вызов без значения
1087 Объявляет — TArray<TArray<AWaterBodyExclusionVolume*>> ClusteredVolumes;
1088 Вызывает ClusterExclusionVolumes(IntersectingVolumes, ClusteredVolumes, WorldMeshBufferWidth)
1090 Объявляет — FTransform3d ActorTransformd(ActorTransform);
1094 Объявляет — TArray<FAxisAlignedBox3d> MeshBoxes;
1095 Цикл — for (int32 ClusterIndex = 0; ClusterIndex < ClusteredVolumes.Num(); ++ClusterIndex)
1097   Объявляет — TArray<AWaterBodyExclusionVolume*>& VolumeSet = ClusteredVolumes[ClusterIndex];
1099   Объявляет — FAxisAlignedBox3d MeshBoxBounds = GetBounds(VolumeSet);
1102   Объявляет — FAxisAlignedBox3d ClippedWorldBox = WorldBox;
1103   Записывает в ClippedWorldBox.Min.X значение MeshBoxBounds.Min.X - WorldMeshBufferWidth
1104   Записывает в ClippedWorldBox.Max.X значение MeshBoxBounds.Max.X + WorldMeshBufferWidth
1105   Записывает в ClippedWorldBox.Min.Y значение MeshBoxBounds.Min.Y - WorldMeshBufferWidth
1106   Записывает в ClippedWorldBox.Max.Y значение MeshBoxBounds.Max.Y + WorldMeshBufferWidth
1109   Объявляет — FDynamicMesh3 FullCollisionMesh = MakeBoxCollisionMesh(ClippedWorldBox, VolumeSet);
1112   Вызывает MeshTransforms::ApplyTransformInverse(FullCollisionMesh, ActorTransformd)
1114   Объявляет — FAxisAlignedBox3d CollisionBaseBox;
1115   Объявляет — TArray<FKConvexElem> Convexes;
1116   Вызывает GenerateSubtractSweepConvexDecomposition(FullCollisionMesh, CollisionBaseBox, Convexes)
1118   Объявляет — FBoxSphereBounds LocalBox;
1119   Записывает в LocalBox.Origin значение (FVector)CollisionBaseBox.Center()
1120   Записывает в LocalBox.BoxExtent значение (FVector)CollisionBaseBox.Extents()
1121   Вызывает Boxes.Add(LocalBox)
1123   Вызывает MeshConvexes.Add(Convexes)
1126   Вызывает MeshBoxes.Add(ClippedWorldBox)
1130 Объявляет — TArray<FAxisAlignedBox3d> FillBoxesOut;
1131 Вызывает FillEmptySpaceAroundBoxesXY(WorldBox, MeshBoxes, FillBoxesOut, WorldBoxOverlap)
1134 Перебор — for (const FAxisAlignedBox3d& WorldSpaceBox : FillBoxesOut)
1136   Объявляет — FBoxSphereBounds LocalBox;
1137   Записывает в LocalBox.Origin значение ActorTransform.InverseTransformPosition((FVector)WorldSpaceBox.Center())
1138   Записывает в LocalBox.BoxExtent значение (FVector)WorldSpaceBox.Extents()
1140   Вызывает Boxes.Add(LocalBox)
```

<a id="sym-355073"></a>

## FWaterBooleanUtils::BuildOceanCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 37 · prototype

```
void FWaterBooleanUtils::BuildOceanCollisionComponents(FBoxSphereBounds WorldBoxIn,FTransform ActorTransform,const TArray<AWaterBodyExclusionVolume * > & ExclusionVolumes,TArray<FBoxSphereBounds> & Boxes,TArray<TArray<FKConvexElem>> & MeshConvexes,double WorldMeshBufferWidth=1000.0,double WorldBoxOverlap=10.0)
```

[Разбор связанной реализации](symbols-0356.md#sym-355072)

Комментарий исходника

```
Construct a set of Collision Meshes and Boxes for an Ocean bounding-box with Exclusion volumes.
This requires Boolean-subtracting the Exclusion volumes from the Ocean Box. For many reasons
(accuracy, runtime perf, etc) it is desirable to minimize the fill-volume that is mesh. So the
necessary mesh regions are clipped to boxes, and the remaining space is filled with bounding-boxes.

@param WorldBoxIn Ocean bounding box in world space
@param ActorTransform transform on the Ocean Actor. Output meshes/boxes will be positioned relative to this Actor/Transform.
@param ExclusionVolumes AVolumes we will subtract from the Ocean box
@param Boxes list out output boxes
@param Meshes list of output meshes
@param WorldMeshBufferWidth the output meshes will contain a band this wide around the subtracted exclusion meshes (default 1000, risky to set to zero)
@param WorldBoxOverlap output boxes will be expanded this amount on each axis, to slightly overlap (default 10)
```

<a id="sym-355074"></a>

## FWaterBooleanUtils::UnitAspectRatio

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 48 · prototype

```
double FWaterBooleanUtils::UnitAspectRatio(const FVector3d & A,const FVector3d & B,const FVector3d & C)
```

[Разбор связанной реализации](symbols-0356.md#sym-355040)

Комментарий исходника

```
@return triangle aspect ratio transformed to be in [0,1] range
```

<a id="sym-355075"></a>

## FWaterBooleanUtils::UnitAspectRatio

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 50 · prototype

```
double FWaterBooleanUtils::UnitAspectRatio(const FDynamicMesh3 & Mesh,int32 TriangleID)
```

[Разбор связанной реализации](symbols-0356.md#sym-355041)

Комментарий исходника

```
@return triangle aspect ratio transformed to be in [0,1] range
```

<a id="sym-355076"></a>

## FWaterBooleanUtils::PlanarFlipsOptimization

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 59 · prototype

```
void FWaterBooleanUtils::PlanarFlipsOptimization(FDynamicMesh3 & Mesh,double PlanarDotThresh=0.99)
```

[Разбор связанной реализации](symbols-0356.md#sym-355042)

Комментарий исходника

```
If both triangles on an edge are coplanar, we can arbitrarily flip the interior edge to
improve triangle quality. Similarly if one triangle on an edge is degenerate, we can flip
the edge without affecting the shape to try to remove it. This code does a single pass of
such an optimization.
Note: could be more efficient to do multiple passes internally, would save on the initial computation
```

<a id="sym-355077"></a>

## FWaterBooleanUtils::ExtractMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 65 · prototype

```
void FWaterBooleanUtils::ExtractMesh(AVolume * Volume,FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0356.md#sym-355044)

Комментарий исходника

```
Extracts a FDynamicMesh3 from an AVolume
The output mesh is in World Space.
```

<a id="sym-355078"></a>

## FWaterBooleanUtils::ExtractMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 70 · prototype

```
void FWaterBooleanUtils::ExtractMesh(FBoxSphereBounds Bounds,FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0356.md#sym-355045)

Комментарий исходника

```
Create a FDynamicMesh3 for the box of a FBoxSphereBounds
```

<a id="sym-355079"></a>

## FWaterBooleanUtils::ExtractMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 75 · prototype

```
void FWaterBooleanUtils::ExtractMesh(FAxisAlignedBox3d Bounds,FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0356.md#sym-355046)

Комментарий исходника

```
Create a FDynamicMesh3 for an FAxisAlignedBox3d
```

<a id="sym-355080"></a>

## FWaterBooleanUtils::ApplyBooleanRepairs

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 80 · prototype

```
void FWaterBooleanUtils::ApplyBooleanRepairs(FDynamicMesh3 & Mesh,double MergeTolerance=FMathf::ZeroTolerance * 10.0)
```

[Разбор связанной реализации](symbols-0356.md#sym-355047)

Комментарий исходника

```
Utility function to try several auto-repair methods on a mesh, to make sure it is closed
```

<a id="sym-355081"></a>

## FWaterBooleanUtils::MakeNormalizationTransform

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 86 · prototype

```
void FWaterBooleanUtils::MakeNormalizationTransform(const FAxisAlignedBox3d & Bounds,FTransformSRT3d & ToNormalizedOut,FTransformSRT3d & FromNormalizedOut)
```

[Разбор связанной реализации](symbols-0356.md#sym-355048)

Комментарий исходника

```
Construct transforms to and from a normalized space, for a given bounds.
("Normalized space" is such that scaled box fits in origin-centered unit box)
```

<a id="sym-355082"></a>

## FWaterBooleanUtils::SetToFaceNormals

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 91 · prototype

```
void FWaterBooleanUtils::SetToFaceNormals(FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0356.md#sym-355049)

Комментарий исходника

```
Utility function to set per-triangle attribute normals on a DynamicMesh
```

<a id="sym-355083"></a>

## FWaterBooleanUtils::AccumulateExtrusionVolumes

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 97 · prototype

```
FDynamicMesh3 FWaterBooleanUtils::AccumulateExtrusionVolumes(const TArray<AWaterBodyExclusionVolume * > & ExclusionVolumes,const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0356.md#sym-355050)

Комментарий исходника

```
Mesh a set of AVolumes and then Boolean-Union them into a FDynamicMesh3.
@param Transform this transform is applied to each volume before the Boolean is computed
```

<a id="sym-355084"></a>

## FWaterBooleanUtils::MakeBoxCollisionMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 102 · prototype

```
FDynamicMesh3 FWaterBooleanUtils::MakeBoxCollisionMesh(FAxisAlignedBox3d WorldBoxBounds,const TArray<AWaterBodyExclusionVolume * > & ExclusionVolumes)
```

[Разбор связанной реализации](symbols-0356.md#sym-355051)

Комментарий исходника

```
Generate a mesh that is a Box with a set of Volumes Boolean-subtracted.
```

<a id="sym-355085"></a>

## FWaterBooleanUtils::GetBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 105 · prototype

```
FAxisAlignedBox3d FWaterBooleanUtils::GetBounds(const AWaterBodyExclusionVolume * Volume,double ExpansionSize=0)
```

[Разбор связанной реализации](symbols-0356.md#sym-355052)

Комментарий исходника

```
@return bounds of an AVolume in world-space
```

<a id="sym-355086"></a>

## FWaterBooleanUtils::GetBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 108 · prototype

```
FAxisAlignedBox3d FWaterBooleanUtils::GetBounds(const TArray<AWaterBodyExclusionVolume * > & Volumes)
```

[Разбор связанной реализации](symbols-0356.md#sym-355053)

Комментарий исходника

```
@return bounds of a set of AVolumes in world-space
```

<a id="sym-355087"></a>

## FWaterBooleanUtils::ClusterExclusionVolumes

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 114 · prototype

```
void FWaterBooleanUtils::ClusterExclusionVolumes(const TArray<AWaterBodyExclusionVolume * > & AllVolumes,TArray<TArray<AWaterBodyExclusionVolume * >> & VolumeClustersOut,double BoxExpandSize)
```

[Разбор связанной реализации](symbols-0356.md#sym-355054)

Комментарий исходника

```
Group the input set of volumes into clusters based on overlapping bounding boxes.
All bounding boxes are expanded by BoxExpandSize.
```

<a id="sym-355088"></a>

## FWaterBooleanUtils::FindRemainingBoxSpaceXY

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 124 · prototype

```
void FWaterBooleanUtils::FindRemainingBoxSpaceXY(const FAxisAlignedBox3d & OuterBox,const FAxisAlignedBox3d & RemoveBox,TArray<FAxisAlignedBox3d> & BoxesOut)
```

[Разбор связанной реализации](symbols-0356.md#sym-355055)

Комментарий исходника

```
Fill the space Difference(OuterBox,RemoveBox)  (ie empty space around RemoveBox inside OuterBox) with
up to 4 boxes, appended to BoxesOut array. Zero-volume boxes are not included.
Assumption is all boxes have the same Z-height, so we are operating in XY space.
```

<a id="sym-355089"></a>

## FWaterBooleanUtils::FillEmptySpaceAroundBoxesXY

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 134 · prototype

```
void FWaterBooleanUtils::FillEmptySpaceAroundBoxesXY(const FAxisAlignedBox3d & Box,const TArray<FAxisAlignedBox3d> & ContentBoxes,TArray<FAxisAlignedBox3d> & FillBoxesOut,double OverlapAmount=0)
```

[Разбор связанной реализации](symbols-0356.md#sym-355056)

Комментарий исходника

```
Generate a set of boxes in FillBoxesOut that fill the empty space inside Box around ContentBoxes.
Precondition is that ContentBoxes cannot overlap.
Assumption is all boxes have the same Z-height, so we are operating in XY space.
This is a simple approach, does not produce optimal set of boxes.
@param OverlapAmount optional "fudge factor", output boxes will be expanded by this amount on X and Y axes
```

<a id="sym-355090"></a>

## FWaterBooleanUtils::IsConvex

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 149 · prototype

```
bool FWaterBooleanUtils::IsConvex(const FPolygon2d & Polygon)
```

[Разбор связанной реализации](symbols-0356.md#sym-355057)

Комментарий исходника

```
Check if a Polygon is Convex. Works for CW and CCW orientation. Starting at the first edge,
walks around Polygon and makes sure we are consistently turning in the same direction at
each vertex (or going straight).

Degenerate edges are ignored. However if the entire Polygon is degenerate, returns false.
Returns true if polygon is a line (this is somewhat arbitrary).
@return true if polygon is convex
```

<a id="sym-355091"></a>

## FWaterBooleanUtils::MakeSweepConvex

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 154 · prototype

```
void FWaterBooleanUtils::MakeSweepConvex(const TArray<FVector3d> & VertexLoop,const FVector3d & SweepVector,FKConvexElem & ConvexOut)
```

[Разбор связанной реализации](symbols-0356.md#sym-355058)

Комментарий исходника

```
Construct a Convex hull collision element for a polyhedra created by sweeping VertexLoop along SweepVector
```

<a id="sym-355092"></a>

## FWaterBooleanUtils::MakeSweepConvex

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 160 · prototype

```
void FWaterBooleanUtils::MakeSweepConvex(const TArray<FVector3d> & VertexLoop,const FFrame3d & BasePlane,FKConvexElem & ConvexOut)
```

[Разбор связанной реализации](symbols-0356.md#sym-355059)

Комментарий исходника

```
Construct a Convex Hull collision element for a polyhedra created from VertexLoop and the projection
of VertexLoop onto BasePlane
```

<a id="sym-355093"></a>

## FWaterBooleanUtils::MakeSweepConvex

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 166 · prototype

```
void FWaterBooleanUtils::MakeSweepConvex(const FPolygon2d & Polygon,const FFrame3d & Plane,const FVector3d & SweepVector,FKConvexElem & ConvexOut)
```

[Разбор связанной реализации](symbols-0356.md#sym-355060)

Комментарий исходника

```
Construct a Convex Hull collision element for a polyhedra created by projecting the given Polygon into the XY
plane of the given Plane, and then a second loop offset by SweepVector
```

<a id="sym-355094"></a>

## FWaterBooleanUtils::MakePerTriangleSweepConvexDecomposition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 174 · prototype

```
void FWaterBooleanUtils::MakePerTriangleSweepConvexDecomposition(const FDynamicMesh3 & Mesh,TArray<FKConvexElem> & Convexes,double DotThreshold=0.95)
```

[Разбор связанной реализации](symbols-0356.md#sym-355061)

Комментарий исходника

```
This function extracts upwards-facing triangles from Mesh and creates a separate Convex for each
triangle by sweeping it downwards to the bottom of the mesh bounding-box.
Assumption is that the mesh is a height-field.
@param DotThreshold only faces where Dot(Normal,+Z) > DotThreshold are swept. Default 0.95 (~18 deg)
```

<a id="sym-355095"></a>

## FWaterBooleanUtils::FindConvexPairedTrisFromPlanarMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 180 · prototype

```
void FWaterBooleanUtils::FindConvexPairedTrisFromPlanarMesh(FDynamicMesh3 & Mesh,const FFrame3d & Plane,TArray<FPolygon2d> & PlanePolygons)
```

[Разбор связанной реализации](symbols-0356.md#sym-355062)

Комментарий исходника

```
Decompose the Mesh into convex pieces by trying to find pairs of triangles whose outer polygon boundary is Convex.
Assumption is that mesh is aligned with given Plane, so that we can work in 2D space of that plane via projection.
```

<a id="sym-355096"></a>

## FWaterBooleanUtils::GetTriangleSetBoundaryLoop

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 190 · prototype

```
bool FWaterBooleanUtils::GetTriangleSetBoundaryLoop(const FDynamicMesh3 & Mesh,const TArray<int32> & Tris,FEdgeLoop & Loop)
```

[Разбор связанной реализации](symbols-0356.md#sym-355064)

Комментарий исходника

```
Find the edge loop border around a set of triangles of a Mesh.
This is computed via local walk and so does not create any full-mesh data structures.
However current implementation may not be efficient for large triangle sets.
Algorithm terminates if a non-manifold boundary is detected, and returns false if some triangles are unused.
@param Loop output loop will be stored here. This value is garbage if false is returned.
@return true if a single well-formed loop was found, false if non-manifold or failure case encountered
```

<a id="sym-355097"></a>

## FWaterBooleanUtils::TriSetToBoundaryPolygon

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 197 · prototype

```
bool FWaterBooleanUtils::TriSetToBoundaryPolygon(FDynamicMesh3 & MeshXY,const TArray<int32> & Tris,FPolygon2d & PolygonOut)
```

[Разбор связанной реализации](symbols-0356.md#sym-355065)

Комментарий исходника

```
Find the 2D polygonal boundary of a set of triangles of a Mesh
@param MeshXY triangle mesh lying in XY plane
@return false if no single well-formed (manifold) boundary loop was found (including multiple regions)
```

<a id="sym-355098"></a>

## FWaterBooleanUtils::CanAppendTriConvex

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 204 · prototype

```
bool FWaterBooleanUtils::CanAppendTriConvex(FDynamicMesh3 & MeshXY,const TArray<int32> & Tris,int32 TestTri)
```

[Разбор связанной реализации](symbols-0356.md#sym-355066)

Комментарий исходника

```
Check if the 2D polygonal boundary of a set of triangles, plus a test triangle, is convex
@param MeshXY triangle mesh lying in XY plane
@return true if combined boundary is convex
```

<a id="sym-355099"></a>

## FWaterBooleanUtils::FindConvexPolygonsFromPlanarMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 212 · prototype

```
void FWaterBooleanUtils::FindConvexPolygonsFromPlanarMesh(FDynamicMesh3 & Mesh,const FFrame3d & Plane,TArray<FPolygon2d> & PlanePolygons)
```

[Разбор связанной реализации](symbols-0356.md#sym-355067)

Комментарий исходника

```
Decompose the Mesh into convex polygons by grouping triangles whose outer polygon boundary is convex.
Assumption is that mesh is aligned with given Plane, so that we can work in 2D space of that plane via projection.
The strategy is to pick arbitrary triangles and try to append adjacent triangles.
Current implementation is somewhat expensive...
```

<a id="sym-355100"></a>

## FWaterBooleanUtils::MakeClusteredTrianglesSweepConvexDecomposition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 220 · prototype

```
void FWaterBooleanUtils::MakeClusteredTrianglesSweepConvexDecomposition(const FDynamicMesh3 & Mesh,TArray<FKConvexElem> & Convexes,double DotThreshold=0.95)
```

[Разбор связанной реализации](symbols-0356.md#sym-355070)

Комментарий исходника

```
This function extracts upwards-facing triangles from Mesh and creates Convex polyhedra for groups of
those triangles that have convex polygonal boundaries, then sweeps them downwards to the bottom of the mesh bounding-box.
Assumption is that the mesh is a height-field.
@param DotThreshold only faces where Dot(Normal,+Z) > DotThreshold are swept. Default 0.95 (~18 deg)
```

<a id="sym-355101"></a>

## FWaterBooleanUtils::GenerateSubtractSweepConvexDecomposition

Plugins/Experimental/Water/Source/Runtime/Private/WaterBooleanUtils.h, строка 232 · prototype

```
void FWaterBooleanUtils::GenerateSubtractSweepConvexDecomposition(const FDynamicMesh3 & MeshIn,FAxisAlignedBox3d & BaseClipBoxOut,TArray<FKConvexElem> & ConvexesOut)
```

[Разбор связанной реализации](symbols-0356.md#sym-355071)

Комментарий исходника

```
Build a Convex Decomposition of the input Mesh. The assumption here is that
the mesh was created by subtracting a vertical sweep for a box. So the convex
decomposition is (1) a "base box" cutting off the bottom, at the highest level
of the subtracted area and (2) a set of vertical-sweep convex-hulls filling the
remaining volume, created by identifying "upward-facing" triangles and sweeping
them down to the cut plane.
```

<a id="sym-355102"></a>

## UWaterBrushActorInterface::UWaterBrushActorInterface

Plugins/Experimental/Water/Source/Runtime/Private/WaterBrushActorInterface.cpp, строка 8 · function

```
UWaterBrushActorInterface::UWaterBrushActorInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-355103"></a>

## IWaterBrushActorInterface::GetBrushRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterBrushActorInterface.cpp, строка 14 · function

```
TArray<UPrimitiveComponent * > IWaterBrushActorInterface::GetBrushRenderableComponents() const
```

AST · строки 14–17

```
16 Возвращает TArray<UPrimitiveComponent*>()
```

<a id="sym-355104"></a>

## IWaterBrushActorInterface::GetOnWaterBrushActorChangedEvent

Plugins/Experimental/Water/Source/Runtime/Private/WaterBrushActorInterface.cpp, строка 19 · function

```
IWaterBrushActorInterface::FWaterBrushActorChangedEvent & IWaterBrushActorInterface::GetOnWaterBrushActorChangedEvent()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static IWaterBrushActorInterface::FWaterBrushActorChangedEvent WaterBrushActorChangedEvent;
22 Возвращает WaterBrushActorChangedEvent
```

<a id="sym-355105"></a>

## FWaterFalloffSettings::FWaterFalloffSettings

Plugins/Experimental/Water/Source/Runtime/Private/WaterFalloffSettings.cpp, строка 7 · function

```
FWaterFalloffSettings::FWaterFalloffSettings()
```

AST · строки 7–14

```
8 Инициализирует — : FalloffMode(EWaterBrushFalloffMode::Angle) , FalloffAngle(45.0f) , FalloffWidth(1024.0f) , EdgeOffset(0) , ZOffset(0)
13 Пустое тело функции.
```

<a id="sym-355106"></a>

## FWaterIconHelper::EnsureSpriteComponentCreated_Internal

Plugins/Experimental/Water/Source/Runtime/Private/WaterIconHelper.cpp, строка 15 · function

```
UBillboardComponent * FWaterIconHelper::EnsureSpriteComponentCreated_Internal(AActor * Actor,UClass * InClass,const TCHAR * InIconTextureName)
```

AST · строки 15–41

```
17 Объявляет — UBillboardComponent* ActorIcon = nullptr;
19 Записывает в ActorIcon значение Actor->FindComponentByClass<UBillboardComponent>()
20 Если (ActorIcon == nullptr)
22   Записывает в ActorIcon значение Actor->CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"), true)
24 Если (ActorIcon != nullptr)
26   Объявляет — ConstructorHelpers::FObjectFinderOptional<UTexture2D> Texture(InIconTextureName);
27   Объявляет — IWaterModuleInterface& WaterModule = FModuleManager::GetModuleChecked<IWaterModuleInterface>(TEXT("Water"));
28   Если (IWaterEditorServices* WaterEditorServices = WaterModule.GetWaterEditorServices())
30     Вызывает WaterEditorServices->RegisterWaterActorSprite(InClass, Texture.Get())
32   Записывает в ActorIcon->Sprite значение Texture.Get()
33   Записывает в ActorIcon->bHiddenInGame значение true
34   Записывает в ActorIcon->SpriteInfo.Category значение TEXT("Water")
35   Записывает в ActorIcon->SpriteInfo.DisplayName значение NSLOCTEXT("SpriteCategory", "Water", "Water")
36   Вызывает ActorIcon->SetVisibility(true)
37   Вызывает ActorIcon->SetupAttachment(Actor->GetRootComponent())
38   Вызывает UpdateSpriteComponent(Actor, ActorIcon->Sprite)
40 Возвращает ActorIcon
```

<a id="sym-355107"></a>

## FWaterIconHelper::UpdateSpriteComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterIconHelper.cpp, строка 43 · function

```
void FWaterIconHelper::UpdateSpriteComponent(AActor * Actor,UTexture2D * InTexture)
```

AST · строки 43–55

```
45 Если (UBillboardComponent* ActorIcon = Actor->FindComponentByClass<UBillboardComponent>())
47   Объявляет — FVector ZOffset(0.0f, 0.0f, GetDefault<UWaterRuntimeSettings>()->WaterBodyIconWorldZOffset);
49   Вызывает ActorIcon->SetRelativeScale3D(FVector(1.f))
50   Записывает в ActorIcon->Sprite значение InTexture
51   Вызывает ActorIcon->SetRelativeLocation(ZOffset)
52   Записывает в ActorIcon->bIsScreenSizeScaled значение true
53   Вызывает ActorIcon->MarkRenderStateDirty()
```

<a id="sym-355108"></a>

## UE::WaterInfo::FWaterInfoMergePS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 64 · prototype

```
UE::WaterInfo::FWaterInfoMergePS::DECLARE_GLOBAL_SHADER(FWaterInfoMergePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355109"></a>

## UE::WaterInfo::FWaterInfoMergePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 65 · prototype

```
UE::WaterInfo::FWaterInfoMergePS::SHADER_USE_PARAMETER_STRUCT(FWaterInfoMergePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355110"></a>

## UE::WaterInfo::FWaterInfoMergePS::SHADER_PARAMETER_STRUCT_REF

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 71 · function

```
FParameters, UE::WaterInfo::FWaterInfoMergePS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags · строки 71–92

```
89 Объявляет — FPermutationDomain PermutationVector;
90 Вызывает PermutationVector.Set<FEnable128BitRT>(bUse128BitRT)
91 Возвращает PermutationVector
```

<a id="sym-355111"></a>

## UE::WaterInfo::FWaterInfoMergePS::ShouldCompilePermutation

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 94 · function

```
bool UE::WaterInfo::FWaterInfoMergePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 94–99

```
96 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
97 Объявляет — const bool bPlatformRequiresExplicit128bitRT = FDataDrivenShaderPlatformInfo::GetRequiresExplicit128bitRT(Parameters.Platform);
98 Возвращает (!PermutationVector.Get<FEnable128BitRT>() || bPlatformRequiresExplicit128bitRT)
```

<a id="sym-355112"></a>

## UE::WaterInfo::FWaterInfoMergePS::ModifyCompilationEnvironment

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 101 · function

```
void UE::WaterInfo::FWaterInfoMergePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 101–108

```
103 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
104 Если (PermutationVector.Get<FEnable128BitRT>())
106   Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_A32B32G32R32F)
```

<a id="sym-355113"></a>

## UE::WaterInfo::MergeWaterInfoAndDepth

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 113 · function

```
void UE::WaterInfo::MergeWaterInfoAndDepth(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FSceneView & View,FRDGTextureRef OutputTexture,FRDGTextureRef DepthTexture,FRDGTextureRef ColorTexture,FRDGTextureRef DilationTexture,const FUpdateWaterInfoParams & Params)
```

AST · строки 113–177

```
123 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "WaterInfoDepthMerge")
125 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(View.GetFeatureLevel());
127 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
128 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
129 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
130 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
132 Объявляет — const bool bUse128BitRT = PlatformRequires128bitRT(OutputTexture->Desc.Format);
133 Объявляет — const FWaterInfoMergePS::FPermutationDomain PixelPermutationVector = FWaterInfoMergePS::GetPermutationVector(bUse128BitRT);
136 Объявляет — static auto* CVarDilationOverwriteMinimumDistance = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.Water.WaterInfo.DilationOverwriteMinimumDistance"));
137 Объявляет — static auto* CVarUndergroundDilationDepthOffset = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.Water.WaterInfo.UndergroundDilationDepthOffset"));
139 Объявляет — FWaterInfoMergePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterInfoMergePS::FParameters>();
140 Записывает в PassParameters->View значение View.ViewUniformBuffer
141 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ENoAction)
142 Записывает в PassParameters->SceneTextures значение GetSceneTextureShaderParameters(View)
143 Записывает в PassParameters->DepthTexture значение DepthTexture
144 Записывает в PassParameters->DepthTextureSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
145 Записывает в PassParameters->ColorTexture значение ColorTexture
146 Записывает в PassParameters->ColorTextureSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
147 Записывает в PassParameters->DilationTexture значение DilationTexture
148 Записывает в PassParameters->DilationTextureSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
149 Записывает в PassParameters->CaptureZ значение Params.CaptureZ
150 Записывает в PassParameters->WaterHeightExtents значение Params.WaterHeightExtents
151 Записывает в PassParameters->GroundZMin значение Params.GroundZMin
152 Записывает в PassParameters->DilationOverwriteMinimumDistance значение CVarDilationOverwriteMinimumDistance ? CVarDilationOverwriteMinimumDistance->GetValueOnRenderThread() : 128.0f
153 Записывает в PassParameters->UndergroundDilationDepthOffset значение CVarUndergroundDilationDepthOffset ? CVarUndergroundDilationDepthOffset->GetValueOnRenderThread() : 64.0f
155 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
156 Объявляет — TShaderMapRef<FWaterInfoMergePS> PixelShader(ShaderMap, PixelPermutationVector);
158 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
159 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
160 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
161 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
163 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("WaterInfoDepthMerge"), PassParameters, ERDGPassFlags::Raster, [PassParameters, GraphicsPSOInit, VertexShader, PixelShader, &View](FRHICommandListImmediate& RHICmdList) { FGraphicsPipelineStateInitializer LocalGraphicsPSOInit = GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(LocalGraphicsPSOInit); SetGraphicsPipelineState(RHICmdList, LocalGraphicsPSOInit, 0); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters); UE::Renderer::PostProcess::DrawRectangle(RHICmdList, VertexShader, View, EDRF_UseTriangleOptimization); })
```

<a id="sym-355114"></a>

## UE::WaterInfo::MergeWaterInfoAndDepth::__anonbd58ef000102

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 168 · function

```
UE::WaterInfo::MergeWaterInfoAndDepth::__anonbd58ef000102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 168–175

```
167 Захват лямбды — [PassParameters, GraphicsPSOInit, VertexShader, PixelShader, &View]
169 Объявляет — FGraphicsPipelineStateInitializer LocalGraphicsPSOInit = GraphicsPSOInit;
170 Вызывает RHICmdList.ApplyCachedRenderTargets(LocalGraphicsPSOInit)
171 Вызывает SetGraphicsPipelineState(RHICmdList, LocalGraphicsPSOInit, 0)
172 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
174 Вызывает UE::Renderer::PostProcess::DrawRectangle(RHICmdList, VertexShader, View, EDRF_UseTriangleOptimization)
```

<a id="sym-355115"></a>

## UE::WaterInfo::FWaterInfoFinalizePS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 186 · prototype

```
UE::WaterInfo::FWaterInfoFinalizePS::DECLARE_GLOBAL_SHADER(FWaterInfoFinalizePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355116"></a>

## UE::WaterInfo::FWaterInfoFinalizePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 187 · prototype

```
UE::WaterInfo::FWaterInfoFinalizePS::SHADER_USE_PARAMETER_STRUCT(FWaterInfoFinalizePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355117"></a>

## UE::WaterInfo::FWaterInfoFinalizePS::SHADER_PARAMETER_STRUCT_REF

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 193 · function

```
FParameters, UE::WaterInfo::FWaterInfoFinalizePS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags · строки 193–209

```
206 Объявляет — FPermutationDomain PermutationVector;
207 Вызывает PermutationVector.Set<FEnable128BitRT>(bUse128BitRT)
208 Возвращает PermutationVector
```

<a id="sym-355118"></a>

## UE::WaterInfo::FWaterInfoFinalizePS::ShouldCompilePermutation

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 211 · function

```
bool UE::WaterInfo::FWaterInfoFinalizePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 211–216

```
213 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
214 Объявляет — const bool bPlatformRequiresExplicit128bitRT = FDataDrivenShaderPlatformInfo::GetRequiresExplicit128bitRT(Parameters.Platform);
215 Возвращает (!PermutationVector.Get<FEnable128BitRT>() || bPlatformRequiresExplicit128bitRT)
```

<a id="sym-355119"></a>

## UE::WaterInfo::FWaterInfoFinalizePS::ModifyCompilationEnvironment

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 218 · function

```
void UE::WaterInfo::FWaterInfoFinalizePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 218–225

```
220 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
221 Если (PermutationVector.Get<FEnable128BitRT>())
223   Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_A32B32G32R32F)
```

<a id="sym-355120"></a>

## UE::WaterInfo::FinalizeWaterInfo

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 230 · function

```
void UE::WaterInfo::FinalizeWaterInfo(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FSceneView & View,FRDGTextureRef WaterInfoTexture,FRDGTextureRef OutputTexture,const FUpdateWaterInfoParams & Params)
```

AST · строки 230–284

```
238 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "WaterInfoFinalize")
240 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(View.GetFeatureLevel());
242 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
243 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
244 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
245 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
247 Объявляет — const bool bUse128BitRT = PlatformRequires128bitRT(OutputTexture->Desc.Format);
248 Объявляет — const FWaterInfoFinalizePS::FPermutationDomain PixelPermutationVector = FWaterInfoFinalizePS::GetPermutationVector(bUse128BitRT);
251 Объявляет — FWaterInfoFinalizePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterInfoFinalizePS::FParameters>();
252 Записывает в PassParameters->View значение View.ViewUniformBuffer
253 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ENoAction)
254 Записывает в PassParameters->SceneTextures значение GetSceneTextureShaderParameters(View)
255 Записывает в PassParameters->WaterInfoTexture значение WaterInfoTexture
256 Записывает в PassParameters->WaterZMin значение Params.WaterHeightExtents.X
257 Записывает в PassParameters->WaterZMax значение Params.WaterHeightExtents.Y
258 Записывает в PassParameters->GroundZMin значение Params.GroundZMin
259 Записывает в PassParameters->CaptureZ значение Params.CaptureZ
260 Записывает в PassParameters->BlurRadius значение Params.VelocityBlurRadius
262 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
263 Объявляет — TShaderMapRef<FWaterInfoFinalizePS> PixelShader(ShaderMap, PixelPermutationVector);
265 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
266 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
267 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
268 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
270 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("WaterInfoFinalize"), PassParameters, ERDGPassFlags::Raster, [PassParameters, GraphicsPSOInit, VertexShader, PixelShader, &View](FRHICommandListImmediate& RHICmdList) { FGraphicsPipelineStateInitializer LocalGraphicsPSOInit = GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(LocalGraphicsPSOInit); SetGraphicsPipelineState(RHICmdList, LocalGraphicsPSOInit, 0); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters); UE::Renderer::PostProcess::DrawRectangle(RHICmdList, VertexShader, View, EDRF_UseTriangleOptimization); })
```

<a id="sym-355121"></a>

## UE::WaterInfo::FinalizeWaterInfo::__anonbd58ef000202

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 275 · function

```
UE::WaterInfo::FinalizeWaterInfo::__anonbd58ef000202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 275–282

```
274 Захват лямбды — [PassParameters, GraphicsPSOInit, VertexShader, PixelShader, &View]
276 Объявляет — FGraphicsPipelineStateInitializer LocalGraphicsPSOInit = GraphicsPSOInit;
277 Вызывает RHICmdList.ApplyCachedRenderTargets(LocalGraphicsPSOInit)
278 Вызывает SetGraphicsPipelineState(RHICmdList, LocalGraphicsPSOInit, 0)
279 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
281 Вызывает UE::Renderer::PostProcess::DrawRectangle(RHICmdList, VertexShader, View, EDRF_UseTriangleOptimization)
```

<a id="sym-355122"></a>

## UE::WaterInfo::BuildOrthoMatrix

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 287 · function

```
FMatrix UE::WaterInfo::BuildOrthoMatrix(float InOrthoWidth,float InOrthoHeight)
```

AST · строки 287–304

```
289 Объявляет — const FMatrix::FReal OrthoWidth = InOrthoWidth / 2.0f;
290 Объявляет — const FMatrix::FReal OrthoHeight = InOrthoHeight / 2.0f;
292 Объявляет — const FMatrix::FReal NearPlane = 0.f;
293 Объявляет — const FMatrix::FReal FarPlane = UE_FLOAT_HUGE_DISTANCE / 4.0f;
295 Объявляет — const FMatrix::FReal ZScale = 1.0f / (FarPlane - NearPlane);
296 Объявляет — const FMatrix::FReal ZOffset = 0;
298 Возвращает FReversedZOrthoMatrix( OrthoWidth, OrthoHeight, ZScale, ZOffset )
```

<a id="sym-355123"></a>

## UE::WaterInfo::UpdateWaterInfoRendering2

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 308 · function

```
void UE::WaterInfo::UpdateWaterInfoRendering2(FSceneView & InView,const FRenderingContext & Context,int32 RenderTargetArrayLayer,const FVector & WaterInfoCenter)
```

AST · строки 308–372

```
310 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaterInfo::UpdateWaterInfoRendering2)
312 Если (!IsValid(Context.TextureRenderTarget))
314   Завершает вызов без значения
317 Объявляет — const FVector ZoneExtent = Context.ZoneToRender->GetDynamicWaterInfoExtent();
319 Объявляет — FVector ViewLocation = WaterInfoCenter;
320 Записывает в ViewLocation.Z значение Context.CaptureZ
322 Объявляет — const FBox2D CaptureBounds(FVector2D(ViewLocation - ZoneExtent), FVector2D(ViewLocation + ZoneExtent));
325 Объявляет — const FVector LookAt = ViewLocation - FVector(0.f, 0.f, 1.f);
327 Объявляет — FSceneView::FWaterInfoTextureRenderingParams RenderingParams;
328 Записывает в RenderingParams.RenderTarget значение Context.TextureRenderTarget->GameThread_GetRenderTargetResource()
329 Записывает в RenderingParams.ViewLocation значение ViewLocation
330 Записывает в RenderingParams.ViewRotationMatrix значение FLookAtMatrix(ViewLocation, LookAt, FVector(0.f, -1.f, 0.f))
331 Записывает в RenderingParams.ViewRotationMatrix значение RenderingParams.ViewRotationMatrix.RemoveTranslation()
332 Вызывает RenderingParams.ViewRotationMatrix.RemoveScaling()
333 Записывает в RenderingParams.ProjectionMatrix значение BuildOrthoMatrix(ZoneExtent.X, ZoneExtent.Y)
334 Записывает в RenderingParams.CaptureZ значение ViewLocation.Z
335 Записывает в RenderingParams.WaterHeightExtents значение Context.ZoneToRender->GetWaterHeightExtents()
336 Записывает в RenderingParams.GroundZMin значение Context.ZoneToRender->GetGroundZMin()
337 Записывает в RenderingParams.VelocityBlurRadius значение FMath::Clamp(Context.ZoneToRender->GetVelocityBlurRadius(), 0, 16)
338 Записывает в RenderingParams.WaterZoneExtents значение ZoneExtent
339 Записывает в RenderingParams.RenderTargetArrayLayer значение RenderTargetArrayLayer
341 Если (Context.GroundPrimitiveComponents.Num() > 0)
343   Вызывает RenderingParams.TerrainComponentIds.Reserve(Context.GroundPrimitiveComponents.Num())
344   Перебор — for (TWeakObjectPtr<UPrimitiveComponent> GroundPrimComp : Context.GroundPrimitiveComponents)
346     Если (GroundPrimComp.IsValid())
348       Вызывает RenderingParams.TerrainComponentIds.Add(GroundPrimComp.Get()->GetPrimitiveSceneId())
352 Если (Context.WaterBodies.Num() > 0)
354   Вызывает RenderingParams.WaterBodyComponentIds.Reserve(Context.WaterBodies.Num())
355   Вызывает RenderingParams.DilatedWaterBodyComponentIds.Reserve(Context.WaterBodies.Num())
356   Перебор — for (const TWeakObjectPtr<UWaterBodyComponent> WaterBodyToRenderPtr : Context.WaterBodies)
358     Если (UWaterBodyComponent* WaterBodyToRender = WaterBodyToRenderPtr.Get())
361       Объявляет — const FBox WaterBodyBounds = WaterBodyToRender->Bounds.GetBox();
362       Если (CaptureBounds.Intersect(FBox2D(FVector2D(WaterBodyBounds.Min), FVector2D(WaterBodyBounds.Max))))
364         Вызывает RenderingParams.WaterBodyComponentIds.Add(WaterBodyToRender->GetWaterInfoMeshComponent()->GetPrimitiveSceneId())
365         Вызывает RenderingParams.DilatedWaterBodyComponentIds.Add(WaterBodyToRender->GetDilatedWaterInfoMeshComponent()->GetPrimitiveSceneId())
371 Вызывает InView.WaterInfoTextureRenderingParams.Add(MoveTemp(RenderingParams))
```

<a id="sym-355124"></a>

## UE::WaterInfo::FWaterInfoCustomRenderPassBase::FWaterInfoCustomRenderPassBase

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 381 · function

```
UE::WaterInfo::FWaterInfoCustomRenderPassBase::FWaterInfoCustomRenderPassBase(const FString & InDebugName,FCustomRenderPassBase::ERenderMode InRenderMode,FCustomRenderPassBase::ERenderOutput InRenderOutput,const FIntPoint & InRenderTargetSize)
```

AST · строки 381–384

```
382 Инициализирует — : FCustomRenderPassBase(InDebugName, InRenderMode, InRenderOutput, InRenderTargetSize)
383 Пустое тело функции.
```

<a id="sym-355125"></a>

## UE::WaterInfo::FWaterInfoCustomRenderPassBase::GetTypeName

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 387 · prototype

```
const FName & UE::WaterInfo::FWaterInfoCustomRenderPassBase::GetTypeName() const
```

Явное объявление · строки 387–387

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-355126"></a>

## UE::WaterInfo::FWaterInfoRenderingDepthPass::IMPLEMENT_CUSTOM_RENDER_PASS

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 396 · prototype

```
UE::WaterInfo::FWaterInfoRenderingDepthPass::IMPLEMENT_CUSTOM_RENDER_PASS(FWaterInfoRenderingDepthPass)
```

[Одноимённые определения макроса](macros.md#macro-634)

<a id="sym-355127"></a>

## UE::WaterInfo::FWaterInfoRenderingDepthPass::FWaterInfoRenderingDepthPass

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 398 · function

```
UE::WaterInfo::FWaterInfoRenderingDepthPass::FWaterInfoRenderingDepthPass(const FIntPoint & InRenderTargetSize,const TMap<uint32,int32> & InLandscapeLODOverrides)
```

AST · строки 398–405

```
399 Инициализирует — : FWaterInfoCustomRenderPassBase(TEXT("WaterInfoDepthPass"), FCustomRenderPassBase::ERenderMode::DepthPass, FCustomRenderPassBase::ERenderOutput::SceneDepth, InRenderTargetSize)
401 Если (!InLandscapeLODOverrides.IsEmpty())
403   Вызывает SetUserData(MakeUnique<FLandscapeLODOverridesCustomRenderPassUserData>(InLandscapeLODOverrides))
```

<a id="sym-355128"></a>

## UE::WaterInfo::FWaterInfoRenderingDepthPass::OnPreRender

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 407 · function

```
void UE::WaterInfo::FWaterInfoRenderingDepthPass::OnPreRender(FRDGBuilder & GraphBuilder)
```

AST · строки 407–412

```
409 Объявляет — const FRDGTextureDesc TextureDesc = FRDGTextureDesc::Create2D(RenderTargetSize, PF_R32_FLOAT, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
410 Записывает в RenderTargetTexture значение GraphBuilder.CreateTexture(TextureDesc, TEXT("WaterDepthTexture"))
411 Вызывает AddClearRenderTargetPass(GraphBuilder, RenderTargetTexture, FLinearColor::Black, Views[0]->UnscaledViewRect)
```

<a id="sym-355129"></a>

## UE::WaterInfo::GetWaterInfoDepthPassName

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 415 · function

```
const FName & UE::WaterInfo::GetWaterInfoDepthPassName()
```

Возвращает результат FWaterInfoRenderingDepthPass::GetTypeNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 415–415

```
415 Возвращает FWaterInfoRenderingDepthPass::GetTypeNameStatic()
```

<a id="sym-355130"></a>

## UE::WaterInfo::FWaterInfoRenderingColorPass::IMPLEMENT_CUSTOM_RENDER_PASS

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 423 · prototype

```
UE::WaterInfo::FWaterInfoRenderingColorPass::IMPLEMENT_CUSTOM_RENDER_PASS(FWaterInfoRenderingColorPass)
```

[Одноимённые определения макроса](macros.md#macro-634)

<a id="sym-355131"></a>

## UE::WaterInfo::FWaterInfoRenderingColorPass::FWaterInfoRenderingColorPass

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 425 · function

```
UE::WaterInfo::FWaterInfoRenderingColorPass::FWaterInfoRenderingColorPass(const FIntPoint & InRenderTargetSize)
```

AST · строки 425–427

```
426 Инициализирует — : FWaterInfoCustomRenderPassBase(TEXT("WaterInfoColorPass"), FCustomRenderPassBase::ERenderMode::DepthAndBasePass, FCustomRenderPassBase::ERenderOutput::SceneColorAndDepth, InRenderTargetSize)
427 Пустое тело функции.
```

<a id="sym-355132"></a>

## UE::WaterInfo::FWaterInfoRenderingColorPass::OnPreRender

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 429 · function

```
void UE::WaterInfo::FWaterInfoRenderingColorPass::OnPreRender(FRDGBuilder & GraphBuilder)
```

AST · строки 429–434

```
431 Объявляет — const FRDGTextureDesc TextureDesc = FRDGTextureDesc::Create2D(RenderTargetSize, PF_A32B32G32R32F, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
432 Записывает в RenderTargetTexture значение GraphBuilder.CreateTexture(TextureDesc, TEXT("WaterColorTexture"))
433 Вызывает AddClearRenderTargetPass(GraphBuilder, RenderTargetTexture, FLinearColor::Black, Views[0]->UnscaledViewRect)
```

<a id="sym-355133"></a>

## UE::WaterInfo::GetWaterInfoColorPassName

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 437 · function

```
const FName & UE::WaterInfo::GetWaterInfoColorPassName()
```

Возвращает результат FWaterInfoRenderingColorPass::GetTypeNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 437–437

```
437 Возвращает FWaterInfoRenderingColorPass::GetTypeNameStatic()
```

<a id="sym-355134"></a>

## UE::WaterInfo::FWaterInfoRenderingDilationPass::IMPLEMENT_CUSTOM_RENDER_PASS

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 445 · prototype

```
UE::WaterInfo::FWaterInfoRenderingDilationPass::IMPLEMENT_CUSTOM_RENDER_PASS(FWaterInfoRenderingDilationPass)
```

[Одноимённые определения макроса](macros.md#macro-634)

<a id="sym-355135"></a>

## UE::WaterInfo::FWaterInfoRenderingDilationPass::FWaterInfoRenderingDilationPass

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 447 · function

```
UE::WaterInfo::FWaterInfoRenderingDilationPass::FWaterInfoRenderingDilationPass(const FIntPoint & InRenderTargetSize)
```

AST · строки 447–449

```
448 Инициализирует — : FWaterInfoCustomRenderPassBase(TEXT("WaterInfoDilationPass"), FCustomRenderPassBase::ERenderMode::DepthPass, FCustomRenderPassBase::ERenderOutput::SceneDepth, InRenderTargetSize)
449 Пустое тело функции.
```

<a id="sym-355136"></a>

## UE::WaterInfo::FWaterInfoRenderingDilationPass::OnPreRender

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 451 · function

```
void UE::WaterInfo::FWaterInfoRenderingDilationPass::OnPreRender(FRDGBuilder & GraphBuilder)
```

AST · строки 451–456

```
453 Объявляет — const FRDGTextureDesc TextureDesc = FRDGTextureDesc::Create2D(RenderTargetSize, PF_R32_FLOAT, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
454 Записывает в RenderTargetTexture значение GraphBuilder.CreateTexture(TextureDesc, TEXT("WaterDilationTexture"))
455 Вызывает AddClearRenderTargetPass(GraphBuilder, RenderTargetTexture, FLinearColor::Black, Views[0]->UnscaledViewRect)
```

<a id="sym-355137"></a>

## UE::WaterInfo::FWaterInfoRenderingDilationPass::OnPostRender

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 458 · function

```
void UE::WaterInfo::FWaterInfoRenderingDilationPass::OnPostRender(FRDGBuilder & GraphBuilder)
```

AST · строки 458–474

```
460 Объявляет — const FRDGTextureDesc ResultTextureDesc = FRDGTextureDesc::Create2D(RenderTargetSize, WaterInfoRenderTarget->GetRenderTargetTexture()->GetDesc().Format, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
462 Объявляет — FRDGTextureRef MergeTargetTexture = GraphBuilder.CreateTexture(ResultTextureDesc, TEXT("WaterInfoMerged"));
463 Вызывает MergeWaterInfoAndDepth(GraphBuilder, *Views[0]->Family, *Views[0], MergeTargetTexture, DepthPass->GetRenderTargetTexture(), ColorPass->GetRenderTargetTexture(), RenderTargetTexture, Params)
465 Объявляет — FRDGTextureRef FinalizedTexture = GraphBuilder.CreateTexture(ResultTextureDesc, TEXT("WaterInfoFinalized"));
466 Вызывает FinalizeWaterInfo(GraphBuilder, *Views[0]->Family, *Views[0], MergeTargetTexture, FinalizedTexture, Params)
468 Объявляет — FRDGTextureRef WaterInfoTexture = RegisterExternalTexture(GraphBuilder, WaterInfoRenderTarget->GetRenderTargetTexture(), TEXT("WaterInfoTexture"));
469 Вызывает GraphBuilder.UseInternalAccessMode(WaterInfoTexture)
470 Объявляет — FRHICopyTextureInfo CopyInfo;
471 Записывает в CopyInfo.DestSliceIndex значение RenderTargetArraySlice
472 Вызывает AddCopyTexturePass(GraphBuilder, FinalizedTexture, WaterInfoTexture, CopyInfo)
473 Вызывает GraphBuilder.UseExternalAccessMode(WaterInfoTexture, ERHIAccess::SRVMask)
```

<a id="sym-355138"></a>

## UE::WaterInfo::GetWaterInfoDilationPassName

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 483 · function

```
const FName & UE::WaterInfo::GetWaterInfoDilationPassName()
```

Возвращает результат FWaterInfoRenderingDilationPass::GetTypeNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 483–483

```
483 Возвращает FWaterInfoRenderingDilationPass::GetTypeNameStatic()
```

<a id="sym-355139"></a>

## UE::WaterInfo::GatherLandscapeLODOverrides

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 488 · function

```
TMap<uint32,int32> UE::WaterInfo::GatherLandscapeLODOverrides(const UWorld * World,const FIntPoint & RenderTargetSize,const FVector & WaterZoneExtents)
```

AST · строки 488–529

```
496 Объявляет — const double MinWaterInfoTextureExtent = FMath::Min(RenderTargetSize.X, RenderTargetSize.Y);
497 Объявляет — const double MaxWaterZoneExtent = FMath::Max(WaterZoneExtents.X, WaterZoneExtents.Y);
498 Объявляет — const double WaterInfoUnitsPerPixel = MaxWaterZoneExtent / MinWaterInfoTextureExtent;
500 Объявляет — TMap<uint32, int32> LandscapeLODOverrides;
501 Перебор — for (const ALandscapeProxy* LandscapeProxy : TActorRange<ALandscapeProxy>(World))
503   Если (LandscapeProxy == nullptr)
505     Переходит к следующей итерации — continue;
508   Объявляет — const uint32 LandscapeKey = LandscapeProxy->ComputeLandscapeKey();
509   Объявляет — int32 OptimalLODLevel = INDEX_NONE;
513   Объявляет — const double FullExtent = LandscapeProxy->SubsectionSizeQuads * FMath::Max(LandscapeProxy->GetTransform().GetScale3D().X, LandscapeProxy->GetTransform().GetScale3D().Y);
514   Объявляет — const double NumQuads = LandscapeProxy->ComponentSizeQuads;
515   Объявляет — const double LandscapeResolution = FullExtent / NumQuads;
518   Объявляет — const double LandscapeComponentUnitsPerQuad = 2.0 * LandscapeResolution;
519   Вызывает check(LandscapeComponentUnitsPerQuad > 0.f)
523   Записывает в OptimalLODLevel значение FMath::Max(WaterInfoRenderLandscapeMinimumMipLevel, FMath::FloorToInt(FMath::Log2(WaterInfoUnitsPerPixel / LandscapeComponentUnitsPerQuad)))
525   Вызывает LandscapeLODOverrides.Add(LandscapeKey, OptimalLODLevel)
528 Возвращает LandscapeLODOverrides
```

<a id="sym-355140"></a>

## UE::WaterInfo::UpdateWaterInfoRendering_CustomRenderPass

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.cpp, строка 531 · function

```
void UE::WaterInfo::UpdateWaterInfoRendering_CustomRenderPass(FSceneInterface * Scene,const FSceneViewFamily & ViewFamily,const WaterInfo::FRenderingContext & Context,int32 TextureArraySlice,const FVector & WaterInfoCenter)
```

AST · строки 531–647

```
538 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaterInfo::UpdateWaterInfoRendering_CustomRenderPass)
540 Если (!IsValid(Context.TextureRenderTarget) || Scene == nullptr)
542   Завершает вызов без значения
545 Объявляет — static auto* CVarRenderCaptureNextWaterInfoDraws = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Water.WaterInfo.RenderCaptureNextWaterInfoDraws"));
546 Объявляет — int32 RenderCaptureNextWaterInfoDraws = CVarRenderCaptureNextWaterInfoDraws ? CVarRenderCaptureNextWaterInfoDraws->AsVariableInt()->GetValueOnGameThread() : 0;
547 Объявляет — bool bPerformRenderCapture = false;
548 Если (RenderCaptureNextWaterInfoDraws != 0)
550   Записывает в RenderCaptureNextWaterInfoDraws значение FMath::Max(0, RenderCaptureNextWaterInfoDraws - 1)
551   Вызывает CVarRenderCaptureNextWaterInfoDraws->SetWithCurrentPriority(RenderCaptureNextWaterInfoDraws)
552   Записывает в bPerformRenderCapture значение true
555 Объявляет — const FVector ZoneExtent = Context.ZoneToRender->GetDynamicWaterInfoExtent();
557 Объявляет — FVector ViewLocation = WaterInfoCenter;
558 Записывает в ViewLocation.Z значение Context.CaptureZ
560 Объявляет — const FBox2D CaptureBounds(FVector2D(ViewLocation - ZoneExtent), FVector2D(ViewLocation + ZoneExtent));
563 Объявляет — const FVector LookAt = ViewLocation - FVector(0.f, 0.f, 1.f);
565 Объявляет — const FIntPoint RenderTargetSize(Context.TextureRenderTarget->GetSurfaceWidth(), Context.TextureRenderTarget->GetSurfaceHeight());
567 Объявляет — FTextureRenderTargetResource* TextureRenderTargetResource = Context.TextureRenderTarget->GameThread_GetRenderTargetResource();
569 Объявляет — FSceneInterface::FCustomRenderPassRendererInput PassInput;
570 Записывает в PassInput.ViewLocation значение ViewLocation
571 Записывает в PassInput.ViewRotationMatrix значение FLookAtMatrix(ViewLocation, LookAt, FVector(0.f, -1.f, 0.f))
572 Записывает в PassInput.ViewRotationMatrix значение PassInput.ViewRotationMatrix.RemoveTranslation()
573 Вызывает PassInput.ViewRotationMatrix.RemoveScaling()
574 Записывает в PassInput.ProjectionMatrix значение BuildOrthoMatrix(ZoneExtent.X, ZoneExtent.Y)
575 Записывает в PassInput.ViewActor значение Context.ZoneToRender
576 Записывает в PassInput.EngineShowFlags.Decals значение 0
578 Объявляет — TSet<FPrimitiveComponentId> ComponentsToRenderInDepthPass;
579 Если (Context.GroundPrimitiveComponents.Num() > 0)
581   Вызывает ComponentsToRenderInDepthPass.Reserve(Context.GroundPrimitiveComponents.Num())
582   Перебор — for (TWeakObjectPtr<UPrimitiveComponent> GroundPrimComp : Context.GroundPrimitiveComponents)
584     Если (GroundPrimComp.IsValid())
586       Вызывает ComponentsToRenderInDepthPass.Add(GroundPrimComp.Get()->GetPrimitiveSceneId())
590 Записывает в PassInput.ShowOnlyPrimitives значение MoveTemp(ComponentsToRenderInDepthPass)
592 Объявляет — FWaterInfoRenderingDepthPass* DepthPass = new FWaterInfoRenderingDepthPass(RenderTargetSize, GatherLandscapeLODOverrides(Scene->GetWorld(), RenderTargetSize, ZoneExtent));
593 Если (bPerformRenderCapture)
596   Вызывает DepthPass->PerformRenderCapture(FCustomRenderPassBase::ERenderCaptureType::BeginCapture)
598 Записывает в PassInput.CustomRenderPass значение DepthPass
599 Вызывает Scene->AddCustomRenderPass(&ViewFamily, PassInput)
601 Объявляет — TSet<FPrimitiveComponentId> ComponentsToRenderInColorPass;
602 Объявляет — TSet<FPrimitiveComponentId> ComponentsToRenderInDilationPass;
603 Если (Context.WaterBodies.Num() > 0)
605   Вызывает ComponentsToRenderInColorPass.Reserve(Context.WaterBodies.Num())
606   Вызывает ComponentsToRenderInDilationPass.Reserve(Context.WaterBodies.Num())
607   Перебор — for (const TWeakObjectPtr<UWaterBodyComponent> WaterBodyToRenderPtr : Context.WaterBodies)
609     Если (UWaterBodyComponent* WaterBodyToRender = WaterBodyToRenderPtr.Get())
612       Объявляет — const FBox WaterBodyBounds = WaterBodyToRender->Bounds.GetBox();
613       Если (CaptureBounds.Intersect(FBox2D(FVector2D(WaterBodyBounds.Min), FVector2D(WaterBodyBounds.Max))))
615         Вызывает ComponentsToRenderInColorPass.Add(WaterBodyToRender->GetWaterInfoMeshComponent()->GetPrimitiveSceneId())
616         Вызывает ComponentsToRenderInDilationPass.Add(WaterBodyToRender->GetDilatedWaterInfoMeshComponent()->GetPrimitiveSceneId())
621 Записывает в PassInput.ShowOnlyPrimitives значение MoveTemp(ComponentsToRenderInColorPass)
622 Объявляет — FWaterInfoRenderingColorPass* ColorPass = new FWaterInfoRenderingColorPass(RenderTargetSize);
623 Записывает в PassInput.CustomRenderPass значение ColorPass
624 Вызывает Scene->AddCustomRenderPass(&ViewFamily, PassInput)
626 Объявляет — FUpdateWaterInfoParams Params;
627 Записывает в Params.CaptureZ значение ViewLocation.Z
628 Записывает в Params.WaterHeightExtents значение Context.ZoneToRender->GetWaterHeightExtents()
629 Записывает в Params.GroundZMin значение Context.ZoneToRender->GetGroundZMin()
630 Записывает в Params.VelocityBlurRadius значение FMath::Clamp(Context.ZoneToRender->GetVelocityBlurRadius(), 0, 16)
631 Записывает в Params.WaterZoneExtents значение ZoneExtent
633 Записывает в PassInput.ShowOnlyPrimitives значение MoveTemp(ComponentsToRenderInDilationPass)
634 Объявляет — FWaterInfoRenderingDilationPass* DilationPass = new FWaterInfoRenderingDilationPass(RenderTargetSize);
635 Записывает в DilationPass->DepthPass значение DepthPass
636 Записывает в DilationPass->ColorPass значение ColorPass
637 Записывает в DilationPass->WaterInfoRenderTarget значение Context.TextureRenderTarget->GameThread_GetRenderTargetResource()
638 Записывает в DilationPass->Params значение Params
639 Записывает в DilationPass->RenderTargetArraySlice значение TextureArraySlice
640 Если (bPerformRenderCapture)
643   Вызывает DilationPass->PerformRenderCapture(FCustomRenderPassBase::ERenderCaptureType::EndCapture)
645 Записывает в PassInput.CustomRenderPass значение DilationPass
646 Вызывает Scene->AddCustomRenderPass(&ViewFamily, PassInput)
```

<a id="sym-355141"></a>

## UE::WaterInfo::UpdateWaterInfoRendering2

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.h, строка 31 · prototype

```
void UE::WaterInfo::UpdateWaterInfoRendering2(FSceneView & InView,const FRenderingContext & Context,int32 RenderTargetArrayLayer,const FVector & WaterInfoCenter)
```

[Разбор связанной реализации](symbols-0356.md#sym-355123)

<a id="sym-355142"></a>

## UE::WaterInfo::UpdateWaterInfoRendering_CustomRenderPass

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.h, строка 37 · prototype

```
void UE::WaterInfo::UpdateWaterInfoRendering_CustomRenderPass(FSceneInterface * Scene,const FSceneViewFamily & ViewFamily,const FRenderingContext & Context,int32 TextureArraySlice,const FVector & WaterInfoCenter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 464](symbols-0356.md#sym-355462)

<a id="sym-355143"></a>

## UE::WaterInfo::GetWaterInfoDepthPassName

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.h, строка 44 · prototype

```
const FName & UE::WaterInfo::GetWaterInfoDepthPassName()
```

[Разбор связанной реализации](symbols-0356.md#sym-355129)

<a id="sym-355144"></a>

## UE::WaterInfo::GetWaterInfoColorPassName

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.h, строка 45 · prototype

```
const FName & UE::WaterInfo::GetWaterInfoColorPassName()
```

[Разбор связанной реализации](symbols-0356.md#sym-355133)

<a id="sym-355145"></a>

## UE::WaterInfo::GetWaterInfoDilationPassName

Plugins/Experimental/Water/Source/Runtime/Private/WaterInfoRendering.h, строка 46 · prototype

```
const FName & UE::WaterInfo::GetWaterInfoDilationPassName()
```

[Разбор связанной реализации](symbols-0356.md#sym-355138)

<a id="sym-355146"></a>

## UWaterMeshComponent::UWaterMeshComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 76 · function

```
UWaterMeshComponent::UWaterMeshComponent()
```

AST · строки 76–82

```
78 Записывает в bAutoActivate значение true
79 Записывает в bHasPerInstanceHitProxies значение true
81 Вызывает SetMobility(EComponentMobility::Static)
```

<a id="sym-355147"></a>

## UWaterMeshComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 84 · function

```
void UWaterMeshComponent::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Super::PostLoad()
```

<a id="sym-355148"></a>

## UWaterMeshComponent::CollectPSOPrecacheData

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 89 · function

```
void UWaterMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 89–115

```
91 Объявляет — const FVertexFactoryType* WaterVertexFactoryNonIndirectType = GetWaterVertexFactoryType(/*bWithWaterSelectionSupport = */ false, EWaterVertexFactoryDrawMode::NonIndirect);
92 Объявляет — const FVertexFactoryType* WaterVertexFactoryIndirectType = GetWaterVertexFactoryType(/*bWithWaterSelectionSupport = */ false, EWaterVertexFactoryDrawMode::Indirect);
93 Объявляет — const FVertexFactoryType* WaterVertexFactoryIndirectISRType = GetWaterVertexFactoryType(/*bWithWaterSelectionSupport = */ false, EWaterVertexFactoryDrawMode::IndirectInstancedStereo);
94 Если (FarDistanceMaterial)
96   Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams[OutParams.AddDefaulted()];
97   Записывает в ComponentParams.Priority значение EPSOPrecachePriority::High
98   Записывает в ComponentParams.MaterialInterface значение FarDistanceMaterial
99   Вызывает ComponentParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(WaterVertexFactoryNonIndirectType))
100   Записывает в ComponentParams.PSOPrecacheParams значение BasePrecachePSOParams
102 Перебор — for (UMaterialInterface* MaterialInterface : UsedMaterials)
104   Если (MaterialInterface)
106     Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams[OutParams.AddDefaulted()];
107     Записывает в ComponentParams.Priority значение EPSOPrecachePriority::High
108     Записывает в ComponentParams.MaterialInterface значение MaterialInterface
109     Вызывает ComponentParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(WaterVertexFactoryNonIndirectType))
110     Вызывает ComponentParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(WaterVertexFactoryIndirectType))
111     Вызывает ComponentParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(WaterVertexFactoryIndirectISRType))
112     Записывает в ComponentParams.PSOPrecacheParams значение BasePrecachePSOParams
```

<a id="sym-355149"></a>

## UWaterMeshComponent::PostInitProperties

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 117 · function

```
void UWaterMeshComponent::PostInitProperties()
```

AST · строки 117–123

```
119 Вызывает Super::PostInitProperties()
121 Вызывает UpdateBounds()
122 Вызывает MarkRenderTransformDirty()
```

<a id="sym-355150"></a>

## UWaterMeshComponent::CreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 125 · function

```
FPrimitiveSceneProxy * UWaterMeshComponent::CreateSceneProxy()
```

AST · строки 125–140

```
128 Если (!bIsEnabled)
130   Возвращает nullptr
133 Если (CheckPSOPrecachingAndBoostPriority(EPSOPrecachePriority::Highest) && GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate)
135   Вызывает UE_LOGF(LogWater, Verbose, "Skipping CreateSceneProxy for UWaterMeshComponent %ls (Its PSOs are still compiling)", *GetFullName())
136   Возвращает nullptr
139 Возвращает new FWaterMeshSceneProxy(this)
```

<a id="sym-355151"></a>

## UWaterMeshComponent::GetUsedMaterials

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 142 · function

```
void UWaterMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 142–151

```
144 Перебор — for (UMaterialInterface* Mat : UsedMaterials)
146   Если (Mat)
148     Вызывает OutMaterials.Add(Mat)
```

<a id="sym-355152"></a>

## UWaterMeshComponent::SetMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 153 · function

```
void UWaterMeshComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

Передаёт управление UE_LOGF с аргументами LogWater, Warning, "SetMaterial is not compatible with UWaterMeshComponent since all materials on this component are auto-populated from the Water Bodies contained within it.". Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает UE_LOGF(LogWater, Warning, "SetMaterial is not compatible with UWaterMeshComponent since all materials on this component are auto-populated from the Water Bodies contained within it.")
```

<a id="sym-355153"></a>

## UWaterMeshComponent::ShouldRenderSelected

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 160 · function

```
bool UWaterMeshComponent::ShouldRenderSelected() const
```

AST · строки 160–183

```
162 Если (bSelectable)
164   Объявляет — bool bShouldRender = Super::ShouldRenderSelected();
165   Если (!bShouldRender)
167     Если (AWaterZone* Owner = GetOwner<AWaterZone>())
169       Вызывает Owner->ForEachWaterBodyComponent([&bShouldRender](UWaterBodyComponent* WaterBodyComponent) { check(WaterBodyComponent); bShouldRender |= WaterBodyComponent->ShouldRenderSelected(); // Stop iterating over water body components by returning false as soon as one component says it should be "render selected" : return !bShouldRender; })
180   Возвращает bShouldRender
182 Возвращает false
```

<a id="sym-355154"></a>

## UWaterMeshComponent::ShouldRenderSelected::__anonddaab3160102

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 170 · function

```
UWaterMeshComponent::ShouldRenderSelected::__anonddaab3160102(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 170–176

```
169 Захват лямбды — [&bShouldRender]
171 Вызывает check(WaterBodyComponent)
172 Обновляет bShouldRender операцией |= с WaterBodyComponent->ShouldRenderSelected()
175 Возвращает !bShouldRender
```

<a id="sym-355155"></a>

## UWaterMeshComponent::GetWaterMaterialRelevance

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 188 · function

```
FMaterialRelevance UWaterMeshComponent::GetWaterMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 188–191

```
190 Возвращает GetWaterMaterialRelevance(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-355156"></a>

## UWaterMeshComponent::GetWaterMaterialRelevance

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 193 · function

```
FMaterialRelevance UWaterMeshComponent::GetWaterMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

AST · строки 193–203

```
196 Объявляет — FMaterialRelevance Result;
197 Перебор — for (UMaterialInterface* Mat : UsedMaterials)
199   Обновляет Result операцией |= с Mat->GetRelevance_Concurrent(InShaderPlatform)
202 Возвращает Result
```

<a id="sym-355157"></a>

## UWaterMeshComponent::GetGlobalWaterMeshCenter

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 205 · function

```
FVector2D UWaterMeshComponent::GetGlobalWaterMeshCenter() const
```

AST · строки 205–211

```
207 Объявляет — const float LODCountBiasFactor = FMath::Pow(2.0f, (float)CVarWaterMeshLODCountBias.GetValueOnGameThread());
208 Объявляет — const float EffectiveTileSize = TileSize / LODCountBiasFactor;
209 Объявляет — FVector2D Result = FVector2D(FMath::GridSnap<FVector::FReal>(GetComponentLocation().X, EffectiveTileSize), FMath::GridSnap<FVector::FReal>(GetComponentLocation().Y, EffectiveTileSize));
210 Возвращает Result
```

<a id="sym-355158"></a>

## UWaterMeshComponent::IsLocalOnlyTessellationEnabled

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 213 · function

```
bool UWaterMeshComponent::IsLocalOnlyTessellationEnabled() const
```

AST · строки 213–220

```
215 Если (const AWaterZone* WaterZone = GetOwner<AWaterZone>())
217   Возвращает WaterZone->IsLocalOnlyTessellationEnabled()
219 Возвращает false
```

<a id="sym-355159"></a>

## UWaterMeshComponent::SetTileSize

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 222 · function

```
void UWaterMeshComponent::SetTileSize(float NewTileSize)
```

AST · строки 222–227

```
224 Записывает в TileSize значение NewTileSize
225 Вызывает MarkWaterMeshGridDirty()
226 Вызывает MarkRenderStateDirty()
```

<a id="sym-355160"></a>

## UWaterMeshComponent::GetExtentInTiles

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 229 · function

```
FIntPoint UWaterMeshComponent::GetExtentInTiles() const
```

AST · строки 229–246

```
231 Если (const AWaterZone* WaterZone = GetOwner<AWaterZone>(); ensureMsgf(WaterZone != nullptr, TEXT("WaterMeshComponent is owned by an actor that is not a WaterZone. This is not supported!")))
233   Объявляет — const float MeshTileSize = TileSize;
234   Объявляет — const FVector2D ZoneHalfExtent = FVector2D(WaterZone->GetDynamicWaterInfoExtent()) / 2.0;
235   Объявляет — const int32 HalfExtentInTilesX = FMath::RoundUpToPowerOfTwo(ZoneHalfExtent.X / MeshTileSize);
236   Объявляет — const int32 HalfExtentInTilesY = FMath::RoundUpToPowerOfTwo(ZoneHalfExtent.Y / MeshTileSize);
237   Объявляет — const FIntPoint HalfExtentInTiles = FIntPoint(HalfExtentInTilesX, HalfExtentInTilesY);
240   Записывает в QuadTreeResolution значение HalfExtentInTiles * 2
242   Возвращает HalfExtentInTiles
245 Возвращает FIntPoint(1, 1)
```

<a id="sym-355161"></a>

## UWaterMeshComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 248 · function

```
FBoxSphereBounds UWaterMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 248–267

```
250 Объявляет — FBox NewBounds = FBox(ForceInit);
255 Объявляет — AWaterZone* WaterZone = Cast<AWaterZone>(GetOwner());
256 Если (WaterZone)
258   Записывает в NewBounds значение WaterZone->GetZoneBounds()
262 Если (FarDistanceMaterial)
264   Записывает в NewBounds значение NewBounds.ExpandBy(FVector(FarDistanceMeshExtent, FarDistanceMeshExtent, 0.0f))
266 Возвращает NewBounds
```

<a id="sym-355162"></a>

## IsMaterialUsedWithWater

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 269 · function

```
bool IsMaterialUsedWithWater(const UMaterialInterface * InMaterial)
```

AST · строки 269–272

```
271 Возвращает (InMaterial && InMaterial->CheckMaterialUsage_Concurrent(EMaterialUsage::MATUSAGE_Water))
```

<a id="sym-355163"></a>

## UWaterMeshComponent::RebuildWaterMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 274 · function

```
void UWaterMeshComponent::RebuildWaterMesh(float InTileSize,const FIntPoint & InExtentInTiles)
```

AST · строки 274–563

```
276 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterMeshComponent::RebuildWaterMesh)
278 Объявляет — AWaterZone* WaterZone = CastChecked<AWaterZone>(GetOwner());
280 Объявляет — bool bAnyWaterMeshesNotReady = false;
281 Объявляет — const bool bIsGPUQuadTree = CVarWaterMeshGPUQuadTree.GetValueOnGameThread() != 0;
283 Объявляет — UMaterialInterface* FarDistanceMaterialInterface = IsMaterialUsedWithWater(FarDistanceMaterial) ? FarDistanceMaterial.Get() : nullptr;
284 Вызывает WaterQuadTreeBuilder.Init(WaterZone->GetZoneBounds2D(), InExtentInTiles, InTileSize, FarDistanceMaterialInterface, FarDistanceMeshExtent, FarDistanceMeshHeightWithoutOcean, bUseFarMeshWithoutOcean, bIsGPUQuadTree)
286 Вызывает UsedMaterials.Empty()
288 Объявляет — bool bUsesFarDistanceMaterial = bUseFarMeshWithoutOcean;
290 Вызывает WaterZone->ForEachWaterBodyComponent([&](UWaterBodyComponent* WaterBodyComponent) -> bool { check(WaterBodyComponent); AActor* Actor = WaterBodyComponent->GetOwner(); check(Actor); // Skip invisible water bodies if (!WaterBodyComponent->ShouldRender() || !WaterBodyComponent->ShouldGenerateWaterMeshTile()) { return true; } UWaterBodyInfoMeshComponent* WaterBodyInfoMeshComponent = WaterBodyComponent->GetWaterInfoMeshComponent(); UStaticMesh* StaticMesh = WaterBodyInfoMeshComponent ? WaterBodyInfoMeshComponent->GetStaticMesh().Get() : nullptr; if (StaticMesh == nullptr) { return true; } bAnyWaterMeshesNotReady |= StaticMesh->IsCompiling(); FStaticMeshRenderData* StaticMeshRenderData = StaticMesh->GetRenderData(); if (!StaticMeshRenderData) { return true; } bUsesFarDistanceMaterial = bUsesFarDistanceMaterial || (WaterBodyComponent->GetWaterBodyType() == EWaterBodyType::Ocean); auto GetMaterialInterface = [&](UMaterialInstanceDynamic* MID, bool bUseFallback) -> UMaterialInterface* { UMaterialInterface* MaterialInterface = nullptr; if (!MID || !IsMaterialUsedWithWater(MID)) { MaterialInterface = bUseFallback ? UMaterial::GetDefaultMaterial(MD_Surface) : nullptr; } else { WaterBodyComponent->SetDynamicParametersOnMID(MID); MaterialInterface = MID; } if (MaterialInterface) { UsedMaterials.Add(MaterialInterface); return MaterialInterface; } return nullptr; }; const bool bIsRiver = WaterBodyComponent->GetWaterBodyType() == EWaterBodyType::River; FWaterQuadTreeBuilder::FWaterBody WaterBody = {}; WaterBody.Material = GetMaterialInterface(WaterBodyComponent->GetWaterMaterialInstance(), false); WaterBody.RiverToLakeMaterial = bIsRiver ? GetMaterialInterface(WaterBodyComponent->GetRiverToLakeTransitionMaterialInstance(), false) : nullptr; WaterBody.RiverToOceanMaterial = bIsRiver ? GetMaterialInterface(WaterBodyComponent->GetRiverToOceanTransitionMaterialInstance(), false) : nullptr; WaterBody.StaticMeshRenderData = StaticMeshRenderData; WaterBody.LocalToWorld = WaterBodyComponent->GetComponentTransform(); WaterBody.Bounds = WaterBodyComponent->Bounds; WaterBody.OverlapMaterialPriority = WaterBodyComponent->GetOverlapMaterialPriority(); WaterBody.Type = WaterBodyComponent->GetWaterBodyType(); WaterBody.WaterBodyIndex = WaterBodyComponent->GetWaterBodyIndex(); WaterBody.SurfaceBaseHeight = WaterBodyComponent->GetComponentLocation().Z; WaterBody.MaxWaveHeight = WaterBodyComponent->GetMaxWaveHeight(); #if WITH_WATER_SELECTION_SUPPORT WaterBody.HitProxy = new HActor(/*InActor = */Actor, /*InPrimComponent = */nullptr); WaterBody.bWaterBodySelected = Actor->IsSelected(); #endif // WITH_WATER_SELECTION_SUPPORT if (!bIsGPUQuadTree) { switch (WaterBody.Type) { case EWaterBodyType::River: { TRACE_CPUPROFILER_EVENT_SCOPE(River); TArray<FBox, TInlineAllocator<16>> Boxes; TArray<UPrimitiveComponent*> CollisionComponents = WaterBodyComponent->GetCollisionComponents(); for (UPrimitiveComponent* Comp : CollisionComponents) { if (UBodySetup* BodySetup = (Comp != nullptr) ? Comp->GetBodySetup() : nullptr) { // Go through all sub shapes on the bodysetup to get a tight fit along water body for (const FKConvexElem& ConvElem : BodySetup->AggGeom.ConvexElems) { TRACE_CPUPROFILER_EVENT_SCOPE(Add); FBox SubBox = ConvElem.ElemBox.TransformBy(Comp->GetComponentTransform().ToMatrixWithScale()); SubBox.Max.Z += WaterBodyComponent->GetMaxWaveHeight(); Boxes.Add(SubBox); } } else { // fallback on global AABB: FVector Center; FVector Extent; Actor->GetActorBounds(false, Center, Extent); FBox Box(FBox::BuildAABB(Center, Extent)); Box.Max.Z += WaterBodyComponent->GetMaxWaveHeight(); Boxes.Add(Box); } } for (const FBox& Box : Boxes) { #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) if (!!CVarWaterMeshShowTileGenerationGeometry.GetValueOnGameThread()) { DrawDebugBox(GetWorld(), Box.GetCenter(), Box.GetExtent(), FColor::Red); } #endif } WaterBody.RiverBoxes = Boxes; break; } case EWaterBodyType::Lake: { TRACE_CPUPROFILER_EVENT_SCOPE(Lake); const UWaterSplineComponent* SplineComp = WaterBodyComponent->GetWaterSpline(); const int32 NumOriginalSplinePoints = SplineComp->GetNumberOfSplinePoints(); float ConstantZ = SplineComp->GetLocationAtDistanceAlongSpline(0.0f, ESplineCoordinateSpace::World).Z; FBox LakeBounds = Actor->GetComponentsBoundingBox(/* bNonColliding = */true); LakeBounds.Max.Z += WaterBodyComponent->GetMaxWaveHeight(); // Skip lakes with less than 3 spline points if (NumOriginalSplinePoints < 3) { return true; } TArray<TArray<FVector2D>> PolygonBatches; // Reuse the convex hulls generated for the physics shape because the work has already been done, but we can fallback to a simple spline evaluation method in case there's no physics: bool bUseFallbackMethod = true; TArray<UPrimitiveComponent*> CollisionComponents = WaterBodyComponent->GetCollisionComponents(); if (CollisionComponents.Num() > 0) { UPrimitiveComponent* Comp = CollisionComponents[0]; if (UBodySetup* BodySetup = (Comp != nullptr) ? Comp->GetBodySetup() : nullptr) { FTransform CompTransform = Comp->GetComponentTransform(); // Go through all sub shapes on the bodysetup to get a tight fit along water body for (const FKConvexElem& ConvElem : BodySetup->AggGeom.ConvexElems) { TRACE_CPUPROFILER_EVENT_SCOPE(Add); // Vertex data contains the bottom vertices first, then the top ones : int32 TotalNumVertices = ConvElem.VertexData.Num(); check(TotalNumVertices % 2 == 0); int32 NumVertices = TotalNumVertices / 2; if (NumVertices > 0) { bUseFallbackMethod = false; // Because the physics shape is made of multiple convex hulls, we cannot simply add their vertices to one big list but have to have 1 batch of polygons per convex hull TArray<FVector2D>& Polygon = PolygonBatches.Emplace_GetRef(); Polygon.SetNum(NumVertices); for (int32 i = 0; i < NumVertices; ++i) { // Gather the top vertices : Polygon[i] = FVector2D(CompTransform.TransformPosition(ConvElem.VertexData[NumVertices + i])); } } } } } if (bUseFallbackMethod) { TArray<FVector> PolyLineVertices; SplineComp->ConvertSplineToPolyLine(ESplineCoordinateSpace::World, FMath::Square(CVarWaterSplineResampleMaxDistance.GetValueOnGameThread()), PolyLineVertices); TArray<FVector2D>& Polygon = PolygonBatches.Emplace_GetRef(); Polygon.Reserve(PolyLineVertices.Num()); Algo::Transform(PolyLineVertices, Polygon, [](const FVector& Vertex) { return FVector2D(Vertex); }); } for (const TArray<FVector2D>& Polygon : PolygonBatches) { #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) if (!!CVarWaterMeshShowTileGenerationGeometry.GetValueOnGameThread()) { float Z = SplineComp->GetLocationAtDistanceAlongSpline(0.0f, ESplineCoordinateSpace::World).Z; int32 NumVertices = Polygon.Num(); for (int32 i = 0; i < NumVertices; i++) { const FVector2D& Point0 = Polygon[i]; const FVector2D& Point1 = Polygon[(i + 1) % NumVertices]; DrawDebugLine(GetWorld(), FVector(Point0.X, Point0.Y, Z), FVector(Point1.X, Point1.Y, Z), FColor::Green); } } #endif // !(UE_BUILD_SHIPPING || UE_BUILD_TEST) } WaterBody.PolygonBounds = LakeBounds; WaterBody.PolygonBatches = MoveTemp(PolygonBatches); break; } case EWaterBodyType::Ocean: { TRACE_CPUPROFILER_EVENT_SCOPE(Ocean); const UWaterSplineComponent* SplineComp = WaterBodyComponent->GetWaterSpline(); const int32 NumOriginalSplinePoints = SplineComp->GetNumberOfSplinePoints(); // Skip oceans with less than 3 spline points if (NumOriginalSplinePoints < 3) { return true; } TArray<FVector2D> Polygon; TArray<FVector> PolyLineVertices; SplineComp->ConvertSplineToPolyLine(ESplineCoordinateSpace::World, FMath::Square(CVarWaterSplineResampleMaxDistance.GetValueOnGameThread()), PolyLineVertices); Polygon.Reserve(PolyLineVertices.Num()); Algo::Transform(PolyLineVertices, Polygon, [](const FVector& Vertex) { return FVector2D(Vertex); }); FBox OceanBounds = WaterBodyComponent->Bounds.GetBox(); OceanBounds.Max.Z += WaterBodyComponent->GetMaxWaveHeight(); #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) if (!!CVarWaterMeshShowTileGenerationGeometry.GetValueOnGameThread()) { float Z = SplineComp->GetLocationAtDistanceAlongSpline(0.0f, ESplineCoordinateSpace::World).Z; int32 NumVertices = Polygon.Num(); for (int32 i = 0; i < NumVertices; i++) { const FVector2D& Point0 = Polygon[i]; const FVector2D& Point1 = Polygon[(i + 1) % NumVertices]; DrawDebugLine(GetWorld(), FVector(Point0.X, Point0.Y, Z), FVector(Point1.X, Point1.Y, Z), FColor::Blue); } DrawDebugBox(GetWorld(), OceanBounds.GetCenter(), OceanBounds.GetExtent(), FColor::Blue); } #endif //!(UE_BUILD_SHIPPING || UE_BUILD_TEST) WaterBody.PolygonBounds = OceanBounds; WaterBody.PolygonBatches.Add(MoveTemp(Polygon)); break; } case EWaterBodyType::Transition: // Transitions dont require rendering break; default: ensureMsgf(false, TEXT("This water body type is not implemented and will not produce any water tiles. ")); } } WaterQuadTreeBuilder.AddWaterBody(MoveTemp(WaterBody)); return true; })
551 Если (bUsesFarDistanceMaterial && FarDistanceMaterialInterface && (FarDistanceMeshExtent > 0.0f))
553   Вызывает UsedMaterials.Add(FarDistanceMaterial)
556 Вызывает MarkRenderStateDirty()
559 Если (bIsGPUQuadTree && bAnyWaterMeshesNotReady)
561   Записывает в bNeedsRebuild значение true
```

<a id="sym-355164"></a>

## UWaterMeshComponent::RebuildWaterMesh::__anonddaab3160202

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 291 · function

```
bool UWaterMeshComponent::RebuildWaterMesh::__anonddaab3160202(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 291–549

```
290 Захват лямбды — [&]
292 Вызывает check(WaterBodyComponent)
293 Объявляет — AActor* Actor = WaterBodyComponent->GetOwner();
294 Вызывает check(Actor)
297 Если (!WaterBodyComponent->ShouldRender() || !WaterBodyComponent->ShouldGenerateWaterMeshTile())
299   Возвращает true
302 Объявляет — UWaterBodyInfoMeshComponent* WaterBodyInfoMeshComponent = WaterBodyComponent->GetWaterInfoMeshComponent();
303 Объявляет — UStaticMesh* StaticMesh = WaterBodyInfoMeshComponent ? WaterBodyInfoMeshComponent->GetStaticMesh().Get() : nullptr;
305 Если (StaticMesh == nullptr)
307   Возвращает true
310 Обновляет bAnyWaterMeshesNotReady операцией |= с StaticMesh->IsCompiling()
311 Объявляет — FStaticMeshRenderData* StaticMeshRenderData = StaticMesh->GetRenderData();
312 Если (!StaticMeshRenderData)
314   Возвращает true
317 Записывает в bUsesFarDistanceMaterial значение bUsesFarDistanceMaterial || (WaterBodyComponent->GetWaterBodyType() == EWaterBodyType::Ocean)
319 Объявляет — auto GetMaterialInterface = [&](UMaterialInstanceDynamic* MID, bool bUseFallback) -> UMaterialInterface* { UMaterialInterface* MaterialInterface = nullptr; if (!MID || !IsMaterialUsedWithWater(MID)) { MaterialInterface = bUseFallback ? UMaterial::GetDefaultMaterial(MD_Surface) : nullptr; } else { WaterBodyComponent->SetDynamicParametersOnMID(MID); MaterialInterface = MID; } if (MaterialInterface) { UsedMaterials.Add(MaterialInterface); return MaterialInterface; } return nullptr; };
339 Объявляет — const bool bIsRiver = WaterBodyComponent->GetWaterBodyType() == EWaterBodyType::River;
341 Объявляет — FWaterQuadTreeBuilder::FWaterBody WaterBody = {};
342 Записывает в WaterBody.Material значение GetMaterialInterface(WaterBodyComponent->GetWaterMaterialInstance(), false)
343 Записывает в WaterBody.RiverToLakeMaterial значение bIsRiver ? GetMaterialInterface(WaterBodyComponent->GetRiverToLakeTransitionMaterialInstance(), false) : nullptr
344 Записывает в WaterBody.RiverToOceanMaterial значение bIsRiver ? GetMaterialInterface(WaterBodyComponent->GetRiverToOceanTransitionMaterialInstance(), false) : nullptr
345 Записывает в WaterBody.StaticMeshRenderData значение StaticMeshRenderData
346 Записывает в WaterBody.LocalToWorld значение WaterBodyComponent->GetComponentTransform()
347 Записывает в WaterBody.Bounds значение WaterBodyComponent->Bounds
348 Записывает в WaterBody.OverlapMaterialPriority значение WaterBodyComponent->GetOverlapMaterialPriority()
349 Записывает в WaterBody.Type значение WaterBodyComponent->GetWaterBodyType()
350 Записывает в WaterBody.WaterBodyIndex значение WaterBodyComponent->GetWaterBodyIndex()
351 Записывает в WaterBody.SurfaceBaseHeight значение WaterBodyComponent->GetComponentLocation().Z
352 Записывает в WaterBody.MaxWaveHeight значение WaterBodyComponent->GetMaxWaveHeight()
353 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
354   Записывает в WaterBody.HitProxy значение new HActor(/*InActor = */Actor, /*InPrimComponent = */nullptr)
355   Записывает в WaterBody.bWaterBodySelected значение Actor->IsSelected()
358 Если (!bIsGPUQuadTree)
360   Выбор ветви — switch (WaterBody.Type)
362     Ветка EWaterBodyType::River
364       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(River)
366       Объявляет — TArray<FBox, TInlineAllocator<16>> Boxes;
367       Объявляет — TArray<UPrimitiveComponent*> CollisionComponents = WaterBodyComponent->GetCollisionComponents();
368       Перебор — for (UPrimitiveComponent* Comp : CollisionComponents)
370         Если (UBodySetup* BodySetup = (Comp != nullptr) ? Comp->GetBodySetup() : nullptr)
373           Перебор — for (const FKConvexElem& ConvElem : BodySetup->AggGeom.ConvexElems)
375             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Add)
377             Объявляет — FBox SubBox = ConvElem.ElemBox.TransformBy(Comp->GetComponentTransform().ToMatrixWithScale());
378             Обновляет SubBox.Max.Z операцией += с WaterBodyComponent->GetMaxWaveHeight()
380             Вызывает Boxes.Add(SubBox)
383         Иначе
386           Объявляет — FVector Center;
387           Объявляет — FVector Extent;
388           Вызывает Actor->GetActorBounds(false, Center, Extent)
389           Объявляет — FBox Box(FBox::BuildAABB(Center, Extent));
390           Обновляет Box.Max.Z операцией += с WaterBodyComponent->GetMaxWaveHeight()
391           Вызывает Boxes.Add(Box)
395       Перебор — for (const FBox& Box : Boxes)
397         Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
398           Если (!!CVarWaterMeshShowTileGenerationGeometry.GetValueOnGameThread())
400             Вызывает DrawDebugBox(GetWorld(), Box.GetCenter(), Box.GetExtent(), FColor::Red)
404       Записывает в WaterBody.RiverBoxes значение Boxes
405       Выходит из ближайшего цикла или switch — break;
407     Ветка EWaterBodyType::Lake
409       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Lake)
411       Объявляет — const UWaterSplineComponent* SplineComp = WaterBodyComponent->GetWaterSpline();
412       Объявляет — const int32 NumOriginalSplinePoints = SplineComp->GetNumberOfSplinePoints();
413       Объявляет — float ConstantZ = SplineComp->GetLocationAtDistanceAlongSpline(0.0f, ESplineCoordinateSpace::World).Z;
415       Объявляет — FBox LakeBounds = Actor->GetComponentsBoundingBox(/* bNonColliding = */true);
416       Обновляет LakeBounds.Max.Z операцией += с WaterBodyComponent->GetMaxWaveHeight()
419       Если (NumOriginalSplinePoints < 3)
421         Возвращает true
424       Объявляет — TArray<TArray<FVector2D>> PolygonBatches;
426       Объявляет — bool bUseFallbackMethod = true;
428       Объявляет — TArray<UPrimitiveComponent*> CollisionComponents = WaterBodyComponent->GetCollisionComponents();
429       Если (CollisionComponents.Num() > 0)
431         Объявляет — UPrimitiveComponent* Comp = CollisionComponents[0];
432         Если (UBodySetup* BodySetup = (Comp != nullptr) ? Comp->GetBodySetup() : nullptr)
434           Объявляет — FTransform CompTransform = Comp->GetComponentTransform();
436           Перебор — for (const FKConvexElem& ConvElem : BodySetup->AggGeom.ConvexElems)
438             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Add)
441             Объявляет — int32 TotalNumVertices = ConvElem.VertexData.Num();
442             Вызывает check(TotalNumVertices % 2 == 0)
443             Объявляет — int32 NumVertices = TotalNumVertices / 2;
444             Если (NumVertices > 0)
446               Записывает в bUseFallbackMethod значение false
449               Объявляет — TArray<FVector2D>& Polygon = PolygonBatches.Emplace_GetRef();
450               Вызывает Polygon.SetNum(NumVertices)
451               Цикл — for (int32 i = 0; i < NumVertices; ++i)
454                 Записывает в Polygon[i] значение FVector2D(CompTransform.TransformPosition(ConvElem.VertexData[NumVertices + i]))
461       Если (bUseFallbackMethod)
463         Объявляет — TArray<FVector> PolyLineVertices;
464         Вызывает SplineComp->ConvertSplineToPolyLine(ESplineCoordinateSpace::World, FMath::Square(CVarWaterSplineResampleMaxDistance.GetValueOnGameThread()), PolyLineVertices)
466         Объявляет — TArray<FVector2D>& Polygon = PolygonBatches.Emplace_GetRef();
467         Вызывает Polygon.Reserve(PolyLineVertices.Num())
468         Вызывает Algo::Transform(PolyLineVertices, Polygon, [](const FVector& Vertex) { return FVector2D(Vertex); })
471       Перебор — for (const TArray<FVector2D>& Polygon : PolygonBatches)
473         Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
474           Если (!!CVarWaterMeshShowTileGenerationGeometry.GetValueOnGameThread())
476             Объявляет — float Z = SplineComp->GetLocationAtDistanceAlongSpline(0.0f, ESplineCoordinateSpace::World).Z;
477             Объявляет — int32 NumVertices = Polygon.Num();
478             Цикл — for (int32 i = 0; i < NumVertices; i++)
480               Объявляет — const FVector2D& Point0 = Polygon[i];
481               Объявляет — const FVector2D& Point1 = Polygon[(i + 1) % NumVertices];
482               Вызывает DrawDebugLine(GetWorld(), FVector(Point0.X, Point0.Y, Z), FVector(Point1.X, Point1.Y, Z), FColor::Green)
488       Записывает в WaterBody.PolygonBounds значение LakeBounds
489       Записывает в WaterBody.PolygonBatches значение MoveTemp(PolygonBatches)
491       Выходит из ближайшего цикла или switch — break;
493     Ветка EWaterBodyType::Ocean
495       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Ocean)
497       Объявляет — const UWaterSplineComponent* SplineComp = WaterBodyComponent->GetWaterSpline();
498       Объявляет — const int32 NumOriginalSplinePoints = SplineComp->GetNumberOfSplinePoints();
501       Если (NumOriginalSplinePoints < 3)
503         Возвращает true
506       Объявляет — TArray<FVector2D> Polygon;
508       Объявляет — TArray<FVector> PolyLineVertices;
509       Вызывает SplineComp->ConvertSplineToPolyLine(ESplineCoordinateSpace::World, FMath::Square(CVarWaterSplineResampleMaxDistance.GetValueOnGameThread()), PolyLineVertices)
511       Вызывает Polygon.Reserve(PolyLineVertices.Num())
512       Вызывает Algo::Transform(PolyLineVertices, Polygon, [](const FVector& Vertex) { return FVector2D(Vertex); })
514       Объявляет — FBox OceanBounds = WaterBodyComponent->Bounds.GetBox();
515       Обновляет OceanBounds.Max.Z операцией += с WaterBodyComponent->GetMaxWaveHeight()
517       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
518         Если (!!CVarWaterMeshShowTileGenerationGeometry.GetValueOnGameThread())
520           Объявляет — float Z = SplineComp->GetLocationAtDistanceAlongSpline(0.0f, ESplineCoordinateSpace::World).Z;
521           Объявляет — int32 NumVertices = Polygon.Num();
522           Цикл — for (int32 i = 0; i < NumVertices; i++)
524             Объявляет — const FVector2D& Point0 = Polygon[i];
525             Объявляет — const FVector2D& Point1 = Polygon[(i + 1) % NumVertices];
526             Вызывает DrawDebugLine(GetWorld(), FVector(Point0.X, Point0.Y, Z), FVector(Point1.X, Point1.Y, Z), FColor::Blue)
529           Вызывает DrawDebugBox(GetWorld(), OceanBounds.GetCenter(), OceanBounds.GetExtent(), FColor::Blue)
533       Записывает в WaterBody.PolygonBounds значение OceanBounds
534       Вызывает WaterBody.PolygonBatches.Add(MoveTemp(Polygon))
536       Выходит из ближайшего цикла или switch — break;
538     Ветка EWaterBodyType::Transition
540       Выходит из ближайшего цикла или switch — break;
541     Ветка default
542       Вызывает ensureMsgf(false, TEXT("This water body type is not implemented and will not produce any water tiles. "))
546 Вызывает WaterQuadTreeBuilder.AddWaterBody(MoveTemp(WaterBody))
548 Возвращает true
```

<a id="sym-355165"></a>

## UWaterMeshComponent::RebuildWaterMesh::__anonddaab3160202::__anonddaab3160302

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 320 · function

```
UMaterialInterface * UWaterMeshComponent::RebuildWaterMesh::__anonddaab3160202::__anonddaab3160302(UMaterialInstanceDynamic* MID, bool bUseFallback)
```

Лямбда AST · строки 320–337

```
319 Захват лямбды — [&]
321 Объявляет — UMaterialInterface* MaterialInterface = nullptr;
322 Если (!MID || !IsMaterialUsedWithWater(MID))
324   Записывает в MaterialInterface значение bUseFallback ? UMaterial::GetDefaultMaterial(MD_Surface) : nullptr
326 Иначе
328   Вызывает WaterBodyComponent->SetDynamicParametersOnMID(MID)
329   Записывает в MaterialInterface значение MID
331 Если (MaterialInterface)
333   Вызывает UsedMaterials.Add(MaterialInterface)
334   Возвращает MaterialInterface
336 Возвращает nullptr
```

<a id="sym-355166"></a>

## UWaterMeshComponent::RebuildWaterMesh::__anonddaab3160202::__anonddaab3160402

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 468 · function

```
UWaterMeshComponent::RebuildWaterMesh::__anonddaab3160202::__anonddaab3160402(const FVector& Vertex)
```

Лямбда AST · строки 468–468

```
468 Захват лямбды — []
468 Возвращает FVector2D(Vertex)
```

<a id="sym-355167"></a>

## UWaterMeshComponent::RebuildWaterMesh::__anonddaab3160202::__anonddaab3160502

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 512 · function

```
UWaterMeshComponent::RebuildWaterMesh::__anonddaab3160202::__anonddaab3160502(const FVector& Vertex)
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — []
512 Возвращает FVector2D(Vertex)
```

<a id="sym-355168"></a>

## UWaterMeshComponent::Update

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 565 · function

```
void UWaterMeshComponent::Update()
```

AST · строки 565–612

```
567 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterMeshComponent::Update)
568 Записывает в bIsEnabled значение FWaterUtils::IsWaterMeshEnabled(/*bIsRenderThread = */false) && FApp::CanEverRender()
571 Если (!bIsEnabled)
573   Завершает вызов без значения
576 Объявляет — const int32 NewLODCountBias = CVarWaterMeshLODCountBias.GetValueOnGameThread();
577 Объявляет — const int32 NewTessFactorBias = CVarWaterMeshTessFactorBias.GetValueOnGameThread();
578 Объявляет — const float NewLODScaleBias = CVarWaterMeshLODScaleBias.GetValueOnGameThread();
579 Если (bNeedsRebuild || !!CVarWaterMeshShowTileGenerationGeometry.GetValueOnGameThread() || !!CVarWaterMeshForceRebuildMeshPerFrame.GetValueOnGameThread() || (NewLODCountBias != LODCountBiasScalability) || (NewTessFactorBias != TessFactorBiasScalability) || (NewLODScaleBias != LODScaleBiasScalability))
586   Записывает в LODCountBiasScalability значение NewLODCountBias
587   Записывает в TessFactorBiasScalability значение NewTessFactorBias
588   Записывает в LODScaleBiasScalability значение NewLODScaleBias
589   Объявляет — const FIntPoint ExtentInTiles = GetExtentInTiles();
591   Объявляет — const int32 MaxDimensionInTiles = CVarWaterMeshMaxDimensionInTiles.GetValueOnGameThread();
593   Объявляет — int32 Bias = 0;
594   Объявляет — float LODCountBiasFactor;
595   Тело цикла — do
597     Записывает в LODCountBiasFactor значение FMath::Pow(2.0f, (float)LODCountBiasScalability - Bias)
595   Условие продолжения — (ExtentInTiles.GetMax() * LODCountBiasFactor > MaxDimensionInTiles && ++Bias < 100)
603   Если (Bias != 0)
605     Вызывает UE_LOGF(LogWater, Warning, "Width of water quad tree tiles (%d) for Water Mesh Component (%ls) has exceeded the cap for this platform (%d). Tile sizes have been biased by a factor of %.2f to prevent exceeding the cap. If a high tile count is intended by the user, the scalability cvar `r.Water.WaterMesh.MaxWidthInTiles` should be adjusted accordingly.", ExtentInTiles.GetMax(), *GetPathName(), MaxDimensionInTiles, LODCountBiasFactor)
608   Вызывает RebuildWaterMesh(TileSize / LODCountBiasFactor, FIntPoint(FMath::CeilToInt(ExtentInTiles.X * LODCountBiasFactor), FMath::CeilToInt(ExtentInTiles.Y * LODCountBiasFactor)))
609   Вызывает PrecachePSOs()
610   Записывает в bNeedsRebuild значение false
```

<a id="sym-355169"></a>

## UWaterMeshComponent::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshComponent.cpp, строка 615 · function

```
void UWaterMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 615–638

```
617 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
619 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.MemberProperty;
620 Если (PropertyThatChanged)
622   Объявляет — const FName PropertyName = PropertyThatChanged->GetFName();
625   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaterMeshComponent, LODScale) || PropertyName == GET_MEMBER_NAME_CHECKED(UWaterMeshComponent, TessellationFactor) || PropertyName == GET_MEMBER_NAME_CHECKED(UWaterMeshComponent, TileSize) || PropertyName == GET_MEMBER_NAME_CHECKED(UWaterMeshComponent, ForceCollapseDensityLevel) || PropertyName == GET_MEMBER_NAME_CHECKED(UWaterMeshComponent, FarDistanceMaterial) || PropertyName == GET_MEMBER_NAME_CHECKED(UWaterMeshComponent, FarDistanceMeshExtent) || PropertyName == GET_MEMBER_NAME_CHECKED(UWaterMeshComponent, FarDistanceMeshHeightWithoutOcean) || PropertyName == GET_MEMBER_NAME_CHECKED(UWaterMeshComponent, bUseFarMeshWithoutOcean))
634     Вызывает MarkWaterMeshGridDirty()
635     Вызывает MarkRenderStateDirty()
```

<a id="sym-355170"></a>

## FWaterMeshSceneProxy::FWaterMeshSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 165 · function

```
FWaterMeshSceneProxy::FWaterMeshSceneProxy(UWaterMeshComponent * Component)
```

AST · строки 165–271

```
166 Инициализирует — : FPrimitiveSceneProxy(Component) , MaterialRelevance(Component->GetWaterMaterialRelevance(GetScene().GetShaderPlatform())) , WaterQuadTreeBuilder(Component->GetWaterQuadTreeBuilder()) , bIsLocalOnlyTessellationEnabled(Component->IsLocalOnlyTessellationEnabled())
172 Записывает в bSinglePassGDME значение true
175 Объявляет — const float LeafSize = WaterQuadTreeBuilder.GetLeafSize();
176 Записывает в WaterQuadTreeConstants.LODScale значение LeafSize * FMath::Max(Component->GetLODScale(), 0.5f)
178 Объявляет — int32 NumQuads = (int32)FMath::Pow(2.0f, (float)Component->GetTessellationFactor());
179 Записывает в WaterQuadTreeConstants.NumQuadsLOD0 значение NumQuads
180 Записывает в WaterQuadTreeConstants.NumQuadsPerIndirectDrawTile значение FMath::Min((int32)FMath::RoundUpToPowerOfTwo(FMath::Clamp(CVarWaterMeshGPUQuadTreeNumQuads.GetValueOnGameThread(), 2, 128)), WaterQuadTreeConstants.NumQuadsLOD0)
183 Если (Component->ForceCollapseDensityLevel > -1)
185   Записывает в WaterQuadTreeConstants.ForceCollapseDensityLevel значение Component->ForceCollapseDensityLevel
188 Объявляет — const int32 TreeDepth = WaterQuadTreeBuilder.GetTreeDepth();
189 Записывает в WaterQuadTreeConstants.DensityCount значение FMath::Min(TreeDepth, (int32)FMath::FloorLog2(WaterQuadTreeConstants.NumQuadsLOD0))
193 Объявляет — const bool bIsGPUQuadTree = WaterQuadTreeBuilder.IsGPUQuadTree();
194 Если (bIsGPUQuadTree)
197   Объявляет — const UE::StereoRenderUtils::FStereoShaderAspects Aspects(GetScene().GetShaderPlatform());
198   Если (Aspects.IsInstancedStereoEnabled())
200     Записывает в WaterVertexFactoryIndirectDrawISR значение new FWaterVertexFactoryIndirectDrawISRType(GetScene().GetFeatureLevel(), WaterQuadTreeConstants.NumQuadsPerIndirectDrawTile, WaterQuadTreeConstants.NumQuadsLOD0, WaterQuadTreeConstants.DensityCount, LeafSize, WaterQuadTreeConstants.LODScale)
201     Вызывает BeginInitResource(WaterVertexFactoryIndirectDrawISR)
203   Иначе
205     Записывает в WaterVertexFactoryIndirectDraw значение new FWaterVertexFactoryIndirectDrawType(GetScene().GetFeatureLevel(), WaterQuadTreeConstants.NumQuadsPerIndirectDrawTile, WaterQuadTreeConstants.NumQuadsLOD0, WaterQuadTreeConstants.DensityCount, LeafSize, WaterQuadTreeConstants.LODScale)
206     Вызывает BeginInitResource(WaterVertexFactoryIndirectDraw)
211 Вызывает WaterVertexFactories.Reserve(TreeDepth)
212 Цикл — for (int32 i = 0; i < TreeDepth; i++)
214   Вызывает WaterVertexFactories.Add(new FWaterVertexFactoryType(GetScene().GetFeatureLevel(), NumQuads, WaterQuadTreeConstants.NumQuadsLOD0, WaterQuadTreeConstants.DensityCount, LeafSize, WaterQuadTreeConstants.LODScale))
215   Вызывает BeginInitResource(WaterVertexFactories.Last())
217   Обновляет NumQuads операцией /= с 2
220   Если (NumQuads <= 1)
222     Выходит из ближайшего цикла или switch — break;
226 Вызывает WaterVertexFactories.Shrink()
227 Вызывает check(WaterQuadTreeConstants.DensityCount == WaterVertexFactories.Num())
229 Ветка препроцессора — #if RHI_RAYTRACING
230   Вызывает RayTracingWaterData.SetNum(WaterQuadTreeConstants.DensityCount)
235 Если (!bIsLocalOnlyTessellationEnabled)
237   Объявляет — FViewWaterQuadTree& ViewWaterQuadTree = ViewQuadTrees.Add(INDEX_NONE);
239   Вызывает ViewWaterQuadTree.Update(WaterQuadTreeBuilder, Component->GetGlobalWaterMeshCenter())
241   Объявляет — const FWaterQuadTree& WaterQuadTree = ViewWaterQuadTree.GetWaterQuadTree();
244   Объявляет — const int32 MaxQueries = CVarWaterMeshOcclusionCullingMaxQueries.GetValueOnGameThread();
245   Объявляет — const bool bIncludeFarMeshOcclusionQueries = CVarWaterMeshOcclusionCullingIncludeFarMesh.GetValueOnGameThread() != 0;
246   Записывает в OcclusionCullingBounds значение WaterQuadTree.ComputeNodeBounds(MaxQueries, CVarWaterMeshOcclusionCullExpandBoundsAmountXY.GetValueOnGameThread(), bIncludeFarMeshOcclusionQueries, &OcclusionResultsFarMeshOffset)
247   Вызывает EmptyOcclusionCullingBounds.Add(WaterQuadTree.GetBoundsIncludingFarMesh())
249   Если (bIsGPUQuadTree && !OcclusionCullingBounds.IsEmpty())
251     Записывает в OcclusionCullingBounds[0] значение FBox(FVector(WaterQuadTree.GetTileRegion().Min, ViewWaterQuadTree.GetMinHeight()), FVector(WaterQuadTree.GetTileRegion().Max, ViewWaterQuadTree.GetMaxHeight()))
254 Иначе
256   Вызывает EmptyOcclusionCullingBounds.Add(Component->Bounds)
261   Если (FWaterViewExtension* WaterViewExtension = UWaterSubsystem::GetWaterViewExtension(Component->GetWorld()))
263     Вызывает WaterViewExtension->CreateSceneProxyQuadtrees(this)
270 Записывает в bSupportsParallelGDME значение !bIsGPUQuadTree
```

<a id="sym-355171"></a>

## FWaterMeshSceneProxy::~FWaterMeshSceneProxy

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 273 · function

```
FWaterMeshSceneProxy::~FWaterMeshSceneProxy()
```

AST · строки 273–301

```
275 Перебор — for (FWaterVertexFactoryType* WaterFactory : WaterVertexFactories)
277   Вызывает WaterFactory->ReleaseResource()
278   Операция — delete WaterFactory
280 Если (WaterVertexFactoryIndirectDraw)
282   Вызывает WaterVertexFactoryIndirectDraw->ReleaseResource()
283   Операция — delete WaterVertexFactoryIndirectDraw
285 Если (WaterVertexFactoryIndirectDrawISR)
287   Вызывает WaterVertexFactoryIndirectDrawISR->ReleaseResource()
288   Операция — delete WaterVertexFactoryIndirectDrawISR
291 Ветка препроцессора — #if RHI_RAYTRACING
292   Перебор — for (auto& WaterDataArray : RayTracingWaterData)
294     Перебор — for (auto& WaterRayTracingItem : WaterDataArray)
296       Вызывает WaterRayTracingItem.Geometry.ReleaseResource()
297       Вызывает WaterRayTracingItem.DynamicVertexBuffer.Release()
```

<a id="sym-355172"></a>

## FWaterMeshSceneProxy::CreateRenderThreadResources

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 303 · function

```
void FWaterMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 303–321

```
305 Записывает в SceneProxyCreatedFrameNumberRenderThread значение GFrameNumberRenderThread
308 Если (WaterQuadTreeBuilder.IsGPUQuadTree())
310   Объявляет — FWaterMeshGPUWork::FCallback Callback;
311   Записывает в Callback.Proxy значение this
312   Записывает в Callback.Function значение [this](FRDGBuilder& GraphBuilder, bool bDepthBufferIsPopulated) { for (auto& Pair : ViewQuadTrees) { Pair.Value.TraverseGPUQuadTree(GraphBuilder, bDepthBufferIsPopulated); } }
319   Вызывает GWaterMeshGPUWork.Callbacks.Add(MoveTemp(Callback))
```

<a id="sym-355173"></a>

## FWaterMeshSceneProxy::CreateRenderThreadResources::__anon881394730102

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 313 · function

```
FWaterMeshSceneProxy::CreateRenderThreadResources::__anon881394730102(FRDGBuilder& GraphBuilder, bool bDepthBufferIsPopulated)
```

Лямбда AST · строки 313–318

```
312 Захват лямбды — [this]
314 Перебор — for (auto& Pair : ViewQuadTrees)
316   Вызывает Pair.Value.TraverseGPUQuadTree(GraphBuilder, bDepthBufferIsPopulated)
```

<a id="sym-355174"></a>

## FWaterMeshSceneProxy::DestroyRenderThreadResources

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 323 · function

```
void FWaterMeshSceneProxy::DestroyRenderThreadResources()
```

AST · строки 323–329

```
325 Если (WaterQuadTreeBuilder.IsGPUQuadTree())
327   Вызывает GWaterMeshGPUWork.Callbacks.RemoveAllSwap([this](const FWaterMeshGPUWork::FCallback& Callback) { return Callback.Proxy == this; })
```

<a id="sym-355175"></a>

## FWaterMeshSceneProxy::DestroyRenderThreadResources::__anon881394730202

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 327 · function

```
FWaterMeshSceneProxy::DestroyRenderThreadResources::__anon881394730202(const FWaterMeshGPUWork::FCallback& Callback)
```

Лямбда AST · строки 327–327

```
327 Захват лямбды — [this]
327 Возвращает Callback.Proxy == this
```

<a id="sym-355176"></a>

## FWaterMeshSceneProxy::GetDynamicMeshElements

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 331 · function

```
void FWaterMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 331–707

```
333 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Water)
334 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaterMeshSceneProxy::GetDynamicMeshElements)
336 Если (!HasWaterData() || !FWaterUtils::IsWaterMeshRenderingEnabled(/*bIsRenderThread = */true))
338   Завершает вызов без значения
341 Объявляет — FRHICommandListBase& RHICmdList = Collector.GetRHICommandList();
344 Объявляет — FColoredMaterialRenderProxy* WireframeMaterialInstance = nullptr;
345 Объявляет — const uint32 WireframeVisibilityMap = GetWireframeVisibilityMapAndMaterial(Views, VisibilityMap, Collector, WireframeMaterialInstance);
348 Объявляет — TArray<int32, TInlineAllocator<8>> ViewToQuadTreeKey = GetViewToQuadTreeMapping(Views, VisibilityMap);
351 Перебор — for (const auto& Pair : ViewQuadTrees)
353   Объявляет — const FViewWaterQuadTree& ViewWaterQuadTree = Pair.Value;
354   Объявляет — const FWaterQuadTree& WaterQuadTree = ViewWaterQuadTree.GetWaterQuadTree();
357   Объявляет — uint32 LocalViewMask = 0;
358   Объявляет — bool bEncounteredISRView = false;
359   Объявляет — int32 InstanceFactor = 1;
360   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
362     Если (VisibilityMap & (1 << ViewIndex) && ViewToQuadTreeKey[ViewIndex] == Pair.Key)
364       Обновляет LocalViewMask операцией |= с 1 << ViewIndex
365       Объявляет — const FSceneView* View = Views[ViewIndex];
366       Если (!bEncounteredISRView && View->IsInstancedStereo() && IStereoRendering::IsAPrimaryView(*View))
368         Записывает в bEncounteredISRView значение true
369         Записывает в InstanceFactor значение View->GetStereoPassInstanceFactor()
375   Объявляет — const TArray<EWaterMeshRenderGroupType, TInlineAllocator<FWaterVertexFactoryType::NumRenderGroups>> BatchRenderGroups = GetBatchRenderGroups(Views, LocalViewMask);
377   Объявляет — const int32 NumWaterMaterials = WaterQuadTree.GetWaterMaterials().Num();
378   Объявляет — const int32 NumBuckets = NumWaterMaterials * WaterQuadTreeConstants.DensityCount;
379   Объявляет — const int32 NumBucketsIndirect = NumWaterMaterials;
381   Если (WaterQuadTree.IsGPUQuadTree() && NumBucketsIndirect > 0)
383     Объявляет — const FViewWaterQuadTree::FUserDataAndIndirectArgs WaterMeshUserDataAndIndirectArgs = ViewWaterQuadTree.PrepareGPUQuadTreeForRendering(Views, LocalViewMask, Collector, WaterQuadTreeConstants, BatchRenderGroups, RHICmdList);
386     Объявляет — int32 CompactViewIndex = 0;
387     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
390       Если ((LocalViewMask & (1 << ViewIndex)) && (!bEncounteredISRView || Views[ViewIndex]->IsPrimarySceneView()))
392         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BucketsPerView)
394         Объявляет — const bool bInstancedStereo = Views[ViewIndex]->bIsInstancedStereoEnabled;
395         Объявляет — const bool bViewIsWireframe = WireframeVisibilityMap & (1 << ViewIndex);
397         Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumWaterMaterials; ++MaterialIndex)
399           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MaterialBucket)
400           Объявляет — bool bMaterialDrawn = false;
404           Объявляет — const int32 BucketIndex = MaterialIndex;
406           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DensityBucket)
408           Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = bViewIsWireframe && WireframeMaterialInstance ? WireframeMaterialInstance : WaterQuadTree.GetWaterMaterials()[MaterialIndex];
409           Вызывает check(MaterialRenderProxy != nullptr)
411           Объявляет — bool bUseForDepthPass = false;
414           Если (const FMaterial* BucketMaterial = MaterialRenderProxy->GetMaterialNoFallback(GetScene().GetFeatureLevel()))
417             Записывает в bUseForDepthPass значение !BucketMaterial->GetShadingModels().HasShadingModel(MSM_SingleLayerWater) && !IsTranslucentOnlyBlendMode(*BucketMaterial)
420           Записывает в bMaterialDrawn значение true
421           Перебор — for (EWaterMeshRenderGroupType RenderGroup : BatchRenderGroups)
424             Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
425             Записывает в Mesh.bWireframe значение bViewIsWireframe
426             Записывает в Mesh.VertexFactory значение bInstancedStereo ? (FVertexFactory*)WaterVertexFactoryIndirectDrawISR : (FVertexFactory*)WaterVertexFactoryIndirectDraw
427             Записывает в Mesh.MaterialRenderProxy значение MaterialRenderProxy
428             Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
429             Записывает в Mesh.Type значение PT_TriangleList
430             Записывает в Mesh.DepthPriorityGroup значение SDPG_World
431             Записывает в Mesh.bCanApplyViewModeOverrides значение false
432             Записывает в Mesh.bUseForMaterial значение true
433             Записывает в Mesh.CastShadow значение false
435             Записывает в Mesh.bUseForDepthPass значение bUseForDepthPass
436             Записывает в Mesh.bUseAsOccluder значение false
438             Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
439               Записывает в Mesh.bUseSelectionOutline значение (RenderGroup == EWaterMeshRenderGroupType::RG_RenderSelectedWaterTilesOnly)
440               Записывает в Mesh.bUseWireframeSelectionColoring значение (RenderGroup == EWaterMeshRenderGroupType::RG_RenderSelectedWaterTilesOnly)
443             Вызывает Mesh.Elements.SetNumZeroed(1)
445             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Setup batch element")
448             Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
451             Записывает в BatchElement.FirstIndex значение 0
452             Записывает в BatchElement.NumPrimitives значение 0
453             Записывает в BatchElement.IndirectArgsBuffer значение WaterMeshUserDataAndIndirectArgs.IndirectArgs->GetRHI()
454             Записывает в BatchElement.IndirectArgsOffset значение (CompactViewIndex * NumBucketsIndirect + BucketIndex) * sizeof(FRHIDrawIndexedIndirectParameters)
455             Записывает в BatchElement.UserData значение (void*)WaterMeshUserDataAndIndirectArgs.UserData[(int32)RenderGroup]
456             Записывает в BatchElement.UserIndex значение CompactViewIndex * NumBucketsIndirect + BucketIndex
458             Записывает в BatchElement.IndexBuffer значение bInstancedStereo ? WaterVertexFactoryIndirectDrawISR->IndexBuffer : WaterVertexFactoryIndirectDraw->IndexBuffer
459             Записывает в BatchElement.PrimitiveIdMode значение PrimID_ForceZero
463             Записывает в BatchElement.PrimitiveUniformBuffer значение GetUniformBuffer()
467             Вызывает INC_DWORD_STAT(STAT_WaterDrawCalls)
468             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Collector.AddMesh)
470             Вызывает Collector.AddMesh(ViewIndex, Mesh)
475           Вызывает INC_DWORD_STAT_BY(STAT_WaterDrawnMats, (int32)bMaterialDrawn)
478         Операция — ++CompactViewIndex
486   Объявляет — TArray<FWaterQuadTree::FTraversalOutput, TInlineAllocator<4>> WaterInstanceDataPerView;
489   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
491     Объявляет — const FSceneView* View = Views[ViewIndex];
494     Если ((LocalViewMask & (1 << ViewIndex)) && (!bEncounteredISRView || View->IsPrimarySceneView()))
496       Объявляет — const FVector ObserverPosition = View->ViewMatrices.GetViewOrigin();
498       Объявляет — const FViewWaterQuadTree::FWaterLODParams WaterLODParams = ViewWaterQuadTree.GetWaterLODParams(ObserverPosition, WaterQuadTreeConstants.LODScale);
500       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
501         Если (CVarWaterMeshShowLODLevels.GetValueOnRenderThread())
503           Цикл — for (int32 i = WaterLODParams.LowestLOD; i < WaterQuadTree.GetTreeDepth(); i++)
505             Объявляет — float LODDist = FWaterQuadTree::GetLODDistance(i, WaterQuadTreeConstants.LODScale);
506             Объявляет — FVector Orig = FVector(FVector2D(ObserverPosition), WaterLODParams.WaterHeightForLOD);
508             Вызывает DrawCircle(Collector.GetPDI(ViewIndex), Orig, FVector::ForwardVector, FVector::RightVector, GColorList.GetFColorByIndex(i + 1), LODDist, 64, 0)
512       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(QuadTreeTraversalPerView)
514       Объявляет — FWaterQuadTree::FTraversalOutput& WaterInstanceData = WaterInstanceDataPerView.Emplace_GetRef();
515       Вызывает WaterInstanceData.BucketInstanceCounts.Empty(NumBuckets)
516       Вызывает WaterInstanceData.BucketInstanceCounts.AddZeroed(NumBuckets)
517       Если (!!CVarWaterMeshPreAllocStagingInstanceMemory.GetValueOnRenderThread())
519         Вызывает WaterInstanceData.StagingInstanceData.Empty(HistoricalMaxViewInstanceCount)
522       Объявляет — FWaterQuadTree::FTraversalDesc TraversalDesc;
523       Записывает в TraversalDesc.LowestLOD значение WaterLODParams.LowestLOD
524       Записывает в TraversalDesc.HeightMorph значение WaterLODParams.HeightLODFactor
525       Записывает в TraversalDesc.LODCount значение WaterQuadTree.GetTreeDepth()
526       Записывает в TraversalDesc.DensityCount значение WaterQuadTreeConstants.DensityCount
527       Записывает в TraversalDesc.ForceCollapseDensityLevel значение WaterQuadTreeConstants.ForceCollapseDensityLevel
528       Записывает в TraversalDesc.Frustum значение View->GetCullingFrustum()
529       Записывает в TraversalDesc.ObserverPosition значение ObserverPosition
530       Записывает в TraversalDesc.PreViewTranslation значение View->ViewMatrices.GetPreViewTranslation()
531       Записывает в TraversalDesc.LODScale значение WaterQuadTreeConstants.LODScale
532       Записывает в TraversalDesc.bLODMorphingEnabled значение !!CVarWaterMeshLODMorphEnabled.GetValueOnRenderThread()
533       Записывает в TraversalDesc.WaterInfoBounds значение WaterQuadTree.GetTileRegion()
534       Записывает в TraversalDesc.OcclusionCullingResults значение nullptr
535       Записывает в TraversalDesc.OcclusionCullingFarMeshOffset значение OcclusionResultsFarMeshOffset
536       Если (CVarWaterMeshOcclusionCulling.GetValueOnRenderThread() != 0)
538         Объявляет — const FOcclusionCullingResults* CullingResults = OcclusionResults.Find(View->GetViewKey());
539         Если (CullingResults && !CullingResults->Results.IsEmpty())
541           Записывает в TraversalDesc.OcclusionCullingResults значение &CullingResults->Results
545       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
547         Записывает в TraversalDesc.DebugPDI значение Collector.GetPDI(ViewIndex)
548         Записывает в TraversalDesc.DebugShowTile значение CVarWaterMeshShowTileBounds.GetValueOnRenderThread()
549         Записывает в TraversalDesc.bDebugDrawIntoForeground значение CVarWaterMeshShowTileBoundsForeground.GetValueOnRenderThread() != 0
551       Вызывает WaterQuadTree.BuildWaterTileInstanceData(TraversalDesc, WaterInstanceData)
553       Записывает в HistoricalMaxViewInstanceCount значение FMath::Max(HistoricalMaxViewInstanceCount, WaterInstanceData.InstanceCount)
558   Объявляет — int32 TotalInstanceCount = 0;
559   Перебор — for (const FWaterQuadTree::FTraversalOutput& WaterInstanceData : WaterInstanceDataPerView)
561     Обновляет TotalInstanceCount операцией += с WaterInstanceData.InstanceCount
564   Если (TotalInstanceCount == 0)
567     Переходит к следующей итерации — continue;
570   Вызывает ViewWaterQuadTree.GetWaterInstanceDataBuffers()->Lock(RHICmdList, TotalInstanceCount* InstanceFactor)
572   Объявляет — int32 InstanceDataOffset = 0;
575   Объявляет — int32 TraversalIndex = 0;
576   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
579     Если ((LocalViewMask & (1 << ViewIndex)) && (!bEncounteredISRView || Views[ViewIndex]->IsPrimarySceneView()))
581       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BucketsPerView)
583       Объявляет — const bool bViewIsWireframe = WireframeVisibilityMap & (1 << ViewIndex);
585       Объявляет — FWaterQuadTree::FTraversalOutput& WaterInstanceData = WaterInstanceDataPerView[TraversalIndex];
586       Операция — TraversalIndex++
588       Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumWaterMaterials; ++MaterialIndex)
590         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MaterialBucket)
591         Объявляет — bool bMaterialDrawn = false;
593         Цикл — for (int32 DensityIndex = 0; DensityIndex < WaterQuadTreeConstants.DensityCount; ++DensityIndex)
595           Объявляет — const int32 BucketIndex = MaterialIndex * WaterQuadTreeConstants.DensityCount + DensityIndex;
596           Объявляет — const int32 InstanceCount = WaterInstanceData.BucketInstanceCounts[BucketIndex];
598           Если (!InstanceCount)
600             Переходит к следующей итерации — continue;
603           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DensityBucket)
605           Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = bViewIsWireframe && WireframeMaterialInstance ? WireframeMaterialInstance : WaterQuadTree.GetWaterMaterials()[MaterialIndex];
606           Вызывает check(MaterialRenderProxy != nullptr)
608           Объявляет — bool bUseForDepthPass = false;
611           Если (const FMaterial* BucketMaterial = MaterialRenderProxy->GetMaterialNoFallback(GetScene().GetFeatureLevel()))
614             Записывает в bUseForDepthPass значение !BucketMaterial->GetShadingModels().HasShadingModel(MSM_SingleLayerWater) && !IsTranslucentOnlyBlendMode(*BucketMaterial)
617           Записывает в bMaterialDrawn значение true
618           Перебор — for (EWaterMeshRenderGroupType RenderGroup : BatchRenderGroups)
621             Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
622             Записывает в Mesh.bWireframe значение bViewIsWireframe
623             Записывает в Mesh.VertexFactory значение WaterVertexFactories[DensityIndex]
624             Записывает в Mesh.MaterialRenderProxy значение MaterialRenderProxy
625             Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
626             Записывает в Mesh.Type значение PT_TriangleList
627             Записывает в Mesh.DepthPriorityGroup значение SDPG_World
628             Записывает в Mesh.bCanApplyViewModeOverrides значение false
629             Записывает в Mesh.bUseForMaterial значение true
630             Записывает в Mesh.CastShadow значение false
632             Записывает в Mesh.bUseForDepthPass значение bUseForDepthPass
633             Записывает в Mesh.bUseAsOccluder значение false
635             Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
636               Записывает в Mesh.bUseSelectionOutline значение (RenderGroup == EWaterMeshRenderGroupType::RG_RenderSelectedWaterTilesOnly)
637               Записывает в Mesh.bUseWireframeSelectionColoring значение (RenderGroup == EWaterMeshRenderGroupType::RG_RenderSelectedWaterTilesOnly)
640             Вызывает Mesh.Elements.SetNumZeroed(1)
643             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Setup batch element")
646             Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
650             Записывает в BatchElement.NumInstances значение InstanceCount
651             Записывает в BatchElement.UserData значение (void*)ViewWaterQuadTree.GetWaterMeshUserDataBuffers()->GetUserData(RenderGroup)
652             Записывает в BatchElement.UserIndex значение InstanceDataOffset * InstanceFactor
654             Записывает в BatchElement.FirstIndex значение 0
655             Записывает в BatchElement.NumPrimitives значение WaterVertexFactories[DensityIndex]->IndexBuffer->GetIndexCount() / 3
656             Записывает в BatchElement.MinVertexIndex значение 0
657             Записывает в BatchElement.MaxVertexIndex значение WaterVertexFactories[DensityIndex]->VertexBuffer->GetVertexCount() - 1
659             Записывает в BatchElement.IndexBuffer значение WaterVertexFactories[DensityIndex]->IndexBuffer
660             Записывает в BatchElement.PrimitiveIdMode значение PrimID_ForceZero
664             Записывает в BatchElement.PrimitiveUniformBuffer значение GetUniformBuffer()
668             Вызывает INC_DWORD_STAT_BY(STAT_WaterVerticesDrawn, WaterVertexFactories[DensityIndex]->VertexBuffer->GetVertexCount() * InstanceCount)
669             Вызывает INC_DWORD_STAT(STAT_WaterDrawCalls)
670             Вызывает INC_DWORD_STAT_BY(STAT_WaterTilesDrawn, InstanceCount)
672             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Collector.AddMesh)
674             Вызывает Collector.AddMesh(ViewIndex, Mesh)
680           Записывает в WaterInstanceData.BucketInstanceCounts[BucketIndex] значение InstanceDataOffset
681           Обновляет InstanceDataOffset операцией += с InstanceCount
684         Вызывает INC_DWORD_STAT_BY(STAT_WaterDrawnMats, (int32)bMaterialDrawn)
687       Объявляет — const int32 NumStagingInstances = WaterInstanceData.StagingInstanceData.Num();
688       Цикл — for (int32 Idx = 0; Idx < NumStagingInstances; ++Idx)
690         Объявляет — const FWaterQuadTree::FStagingInstanceData& Data = WaterInstanceData.StagingInstanceData[Idx];
691         Объявляет — const int32 WriteIndex = WaterInstanceData.BucketInstanceCounts[Data.BucketIndex]++;
693         Цикл — for (int32 StreamIdx = 0; StreamIdx < FWaterInstanceDataBuffersType::NumBuffers; ++StreamIdx)
695           Объявляет — TArrayView<FVector4f> BufferMemory = ViewWaterQuadTree.GetWaterInstanceDataBuffers()->GetBufferMemory(StreamIdx);
696           Цикл — for (int32 IdxMultipliedInstance = 0; IdxMultipliedInstance < InstanceFactor; ++IdxMultipliedInstance)
698             Записывает в BufferMemory[WriteIndex * InstanceFactor + IdxMultipliedInstance] значение Data.Data[StreamIdx]
705   Вызывает ViewWaterQuadTree.GetWaterInstanceDataBuffers()->Unlock(RHICmdList)
```

<a id="sym-355177"></a>

## FWaterMeshSceneProxy::GetOcclusionQueries

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 709 · function

```
const TArray<FBoxSphereBounds> * FWaterMeshSceneProxy::GetOcclusionQueries(const FSceneView * View) const
```

AST · строки 709–717

```
712 Если (!bIsLocalOnlyTessellationEnabled && CVarWaterMeshOcclusionCulling.GetValueOnRenderThread() != 0)
714   Возвращает &OcclusionCullingBounds
716 Возвращает &EmptyOcclusionCullingBounds
```

<a id="sym-355178"></a>

## FWaterMeshSceneProxy::AcceptOcclusionResults

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 719 · function

```
void FWaterMeshSceneProxy::AcceptOcclusionResults(const FSceneView * View,TArray<bool> * Results,int32 ResultsStart,int32 NumResults)
```

AST · строки 719–763

```
722 Если (OcclusionCullingBounds.Num() == NumResults && SceneProxyCreatedFrameNumberRenderThread < GFrameNumberRenderThread)
725   Вызывает OcclusionResultsMutex.Lock()
727   Объявляет — uint32 ViewId = View->GetViewKey();
728   Объявляет — FOcclusionCullingResults* OldResults = OcclusionResults.Find(ViewId);
729   Если (OldResults)
731     Записывает в OldResults->FrameNumber значение GFrameNumberRenderThread
732     Вызывает OldResults->Results.Reset()
733     Вызывает OldResults->Results.Append(Results->GetData() + ResultsStart, NumResults)
735   Иначе
738     Цикл — for (auto Iter = OcclusionResults.CreateIterator(); Iter; ++Iter)
740       Если (Iter.Value().FrameNumber != GFrameNumberRenderThread)
742         Вызывает Iter.RemoveCurrent()
746     Объявляет — FOcclusionCullingResults NewResults;
747     Записывает в NewResults.FrameNumber значение GFrameNumberRenderThread
748     Вызывает NewResults.Results.Append(Results->GetData() + ResultsStart, NumResults)
750     Вызывает OcclusionResults.Add(ViewId, MoveTemp(NewResults))
753   Вызывает OcclusionResultsMutex.Unlock()
755   Объявляет — int32 NumCulled = 0;
756   Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
758     Обновляет NumCulled операцией += с (*Results)[ResultsStart + ResultIndex] ? 1 : 0
760   Вызывает INC_DWORD_STAT_BY(STAT_WaterTilesOcclusionCulled, NumCulled)
761   Вызывает INC_DWORD_STAT_BY(STAT_WaterOcclusionQueries, NumResults)
```

<a id="sym-355179"></a>

## FWaterMeshSceneProxy::HasWaterData

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 765 · function

```
bool FWaterMeshSceneProxy::HasWaterData() const
```

AST · строки 765–775

```
767 Перебор — for (const auto& Pair : ViewQuadTrees)
769   Если (Pair.Value.GetWaterQuadTree().GetNodeCount() != 0 && WaterQuadTreeConstants.DensityCount != 0)
771     Возвращает true
774 Возвращает false
```

<a id="sym-355180"></a>

## FWaterMeshSceneProxy::GetBatchRenderGroups

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 777 · function

```
TArray<EWaterMeshRenderGroupType,TInlineAllocator<FWaterMeshSceneProxy::FWaterVertexFactoryType::NumRenderGroups>> FWaterMeshSceneProxy::GetBatchRenderGroups(const TArray<const FSceneView * > & Views,uint32 VisibilityMap) const
```

AST · строки 777–807

```
779 Объявляет — TArray<EWaterMeshRenderGroupType, TInlineAllocator<FWaterVertexFactoryType::NumRenderGroups>> BatchRenderGroups;
782 Вызывает BatchRenderGroups.Add(EWaterMeshRenderGroupType::RG_RenderWaterTiles)
784 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
785   Объявляет — bool bHasSelectedInstances = IsSelected();
788   Объявляет — bool bSelectionRenderEnabled = false;
789   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
791     Если (VisibilityMap & (1 << ViewIndex))
793       Обновляет bSelectionRenderEnabled операцией |= с GIsEditor && Views[ViewIndex]->Family->EngineShowFlags.Selection
797   Если (bSelectionRenderEnabled && bHasSelectedInstances)
800     Записывает в BatchRenderGroups[0] значение EWaterMeshRenderGroupType::RG_RenderSelectedWaterTilesOnly
801     Вызывает BatchRenderGroups.Add(EWaterMeshRenderGroupType::RG_RenderUnselectedWaterTilesOnly)
806 Возвращает BatchRenderGroups
```

<a id="sym-355181"></a>

## FWaterMeshSceneProxy::GetWireframeVisibilityMapAndMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 809 · function

```
uint32 FWaterMeshSceneProxy::GetWireframeVisibilityMapAndMaterial(const TArray<const FSceneView * > & Views,uint32 VisibilityMap,FMeshElementCollector & Collector,FColoredMaterialRenderProxy * & OutMaterialInstance) const
```

AST · строки 809–844

```
812 Объявляет — uint32 WireframeVisibilityMap = 0;
813 Если (AllowDebugViewmodes())
815   Если (CVarWaterMeshShowWireframe.GetValueOnRenderThread() == 1)
818     Записывает в WireframeVisibilityMap значение VisibilityMap
820   Иначе
822     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
824       Если ((VisibilityMap & (1 << ViewIndex)) && Views[ViewIndex]->Family->EngineShowFlags.Wireframe)
826         Обновляет WireframeVisibilityMap операцией |= с (1 << ViewIndex)
833 Записывает в OutMaterialInstance значение nullptr
834 Если (WireframeVisibilityMap && CVarWaterMeshShowWireframeAtBaseHeight.GetValueOnRenderThread() == 1)
836   Записывает в OutMaterialInstance значение new FColoredMaterialRenderProxy( GEngine->WireframeMaterial ? GEngine->WireframeMaterial->GetRenderProxy() : NULL, FColor::Cyan)
840   Вызывает Collector.RegisterOneFrameMaterialProxy(OutMaterialInstance)
843 Возвращает WireframeVisibilityMap
```

<a id="sym-355182"></a>

## FWaterMeshSceneProxy::FindBestQuadTreeForView

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 846 · function

```
int32 FWaterMeshSceneProxy::FindBestQuadTreeForView(const FSceneView * View) const
```

AST · строки 846–859

```
849 Если (ViewQuadTrees.Contains(View->PlayerIndex))
851   Возвращает View->PlayerIndex
854 Иначе
856   Объявляет — const FVector2D ViewPosition2D = FVector2D(View->ViewLocation);
857   Возвращает FindBestQuadTreeForViewLocation(ViewPosition2D)
```

<a id="sym-355183"></a>

## FWaterMeshSceneProxy::FindBestQuadTreeForViewLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 861 · function

```
int32 FWaterMeshSceneProxy::FindBestQuadTreeForViewLocation(const FVector2D & ViewPosition2D) const
```

AST · строки 861–875

```
863 Объявляет — double ClosestDistSquared = DBL_MAX;
864 Объявляет — int32 ClosestQuadTreeKey = INDEX_NONE;
865 Перебор — for (const auto& Pair : ViewQuadTrees)
867   Объявляет — const double DistSquared = FVector2D::DistSquared(Pair.Value.GetWaterQuadTree().GetTileRegion().GetCenter(), ViewPosition2D);
868   Если (DistSquared < ClosestDistSquared)
870     Записывает в ClosestDistSquared значение DistSquared
871     Записывает в ClosestQuadTreeKey значение Pair.Key
874 Возвращает ClosestQuadTreeKey
```

<a id="sym-355184"></a>

## FWaterMeshSceneProxy::GetViewToQuadTreeMapping

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 877 · function

```
TArray<int32,TInlineAllocator<8>> FWaterMeshSceneProxy::GetViewToQuadTreeMapping(const TArray<const FSceneView * > & Views,uint32 VisibilityMap) const
```

AST · строки 877–890

```
880 Объявляет — TArray<int32, TInlineAllocator<8>> ViewToQuadTreeKey;
881 Вызывает ViewToQuadTreeKey.SetNum(Views.Num())
882 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
884   Если (VisibilityMap & (1 << ViewIndex))
886     Записывает в ViewToQuadTreeKey[ViewIndex] значение FindBestQuadTreeForView(Views[ViewIndex])
889 Возвращает ViewToQuadTreeKey
```

<a id="sym-355185"></a>

## FWaterMeshSceneProxy::SetupRayTracingInstances

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 893 · function

```
void FWaterMeshSceneProxy::SetupRayTracingInstances(FRHICommandListBase & RHICmdList,int32 NumInstances,uint32 DensityIndex)
```

AST · строки 893–933

```
895 Объявляет — TIndirectArray<FRayTracingWaterData>& WaterDataArray = RayTracingWaterData[DensityIndex];
897 Если (WaterDataArray.Num() > NumInstances)
899   Цикл — for (int32 Item = NumInstances; Item < WaterDataArray.Num(); Item++)
901     Объявляет — auto& WaterItem = WaterDataArray[Item];
902     Вызывает WaterItem.Geometry.ReleaseResource()
903     Вызывает WaterItem.DynamicVertexBuffer.Release()
905   Вызывает WaterDataArray.RemoveAt(NumInstances, WaterDataArray.Num() - NumInstances)
908 Если (WaterDataArray.Num() < NumInstances)
910   Объявляет — FRayTracingGeometryInitializer Initializer;
911   Объявляет — static const FName DebugName("FWaterMeshSceneProxy");
912   Записывает в Initializer.IndexBuffer значение WaterVertexFactories[DensityIndex]->IndexBuffer->IndexBufferRHI
913   Записывает в Initializer.GeometryType значение RTGT_Triangles
914   Записывает в Initializer.bFastBuild значение true
915   Записывает в Initializer.bAllowUpdate значение true
916   Записывает в Initializer.TotalPrimitiveCount значение 0
918   Вызывает WaterDataArray.Reserve(NumInstances)
919   Объявляет — const int32 StartIndex = WaterDataArray.Num();
921   Цикл — for (int32 Item = StartIndex; Item < NumInstances; Item++)
923     Объявляет — FRayTracingWaterData* WaterData = new FRayTracingWaterData;
925     Записывает в Initializer.DebugName значение FName(DebugName, Item)
927     Вызывает WaterData->Geometry.SetInitializer(Initializer)
928     Вызывает WaterData->Geometry.InitResource(RHICmdList)
930     Вызывает WaterDataArray.Add(WaterData)
```

<a id="sym-355186"></a>

## FWaterMeshSceneProxy::GetDynamicRayTracingInstances

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 935 · function

```
void FWaterMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 935–1115

```
937 Если (!HasWaterData() || !FWaterUtils::IsWaterMeshRenderingEnabled(/*bIsRenderThread = */true) || !CVarRayTracingGeometryWater.GetValueOnRenderThread())
939   Завершает вызов без значения
942 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
943 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
947 Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
948 Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
950 Объявляет — const FSceneView& SceneView = *Views[FirstActiveViewIndex];
951 Объявляет — const FVector ObserverPosition = SceneView.ViewMatrices.GetViewOrigin();
953 Объявляет — const int32 QuadTreeKey = FindBestQuadTreeForView(&SceneView);
954 Объявляет — const FViewWaterQuadTree* ViewWaterQuadTree = ViewQuadTrees.Find(QuadTreeKey);
955 Вызывает check(ViewWaterQuadTree)
956 Объявляет — const FWaterQuadTree& WaterQuadTree = ViewWaterQuadTree->GetWaterQuadTree();
958 Объявляет — FViewWaterQuadTree::FWaterLODParams WaterLODParams = ViewWaterQuadTree->GetWaterLODParams(ObserverPosition, WaterQuadTreeConstants.LODScale);
960 Объявляет — const int32 NumBuckets = WaterQuadTree.GetWaterMaterials().Num() * WaterQuadTreeConstants.DensityCount;
962 Объявляет — FWaterQuadTree::FTraversalOutput WaterInstanceData;
963 Вызывает WaterInstanceData.BucketInstanceCounts.Empty(NumBuckets)
964 Вызывает WaterInstanceData.BucketInstanceCounts.AddZeroed(NumBuckets)
966 Объявляет — FWaterQuadTree::FTraversalDesc TraversalDesc;
967 Записывает в TraversalDesc.LowestLOD значение WaterLODParams.LowestLOD
968 Записывает в TraversalDesc.HeightMorph значение WaterLODParams.HeightLODFactor
969 Записывает в TraversalDesc.LODCount значение WaterQuadTree.GetTreeDepth()
970 Записывает в TraversalDesc.DensityCount значение WaterQuadTreeConstants.DensityCount
971 Записывает в TraversalDesc.ForceCollapseDensityLevel значение WaterQuadTreeConstants.ForceCollapseDensityLevel
972 Записывает в TraversalDesc.PreViewTranslation значение SceneView.ViewMatrices.GetPreViewTranslation()
973 Записывает в TraversalDesc.ObserverPosition значение ObserverPosition
974 Записывает в TraversalDesc.Frustum значение FConvexVolume()
975 Записывает в TraversalDesc.LODScale значение WaterQuadTreeConstants.LODScale
976 Записывает в TraversalDesc.bLODMorphingEnabled значение !!CVarWaterMeshLODMorphEnabled.GetValueOnRenderThread()
977 Записывает в TraversalDesc.WaterInfoBounds значение WaterQuadTree.GetTileRegion()
979 Вызывает WaterQuadTree.BuildWaterTileInstanceData(TraversalDesc, WaterInstanceData)
981 Если (WaterInstanceData.InstanceCount == 0)
984   Завершает вызов без значения
987 Объявляет — const int32 NumWaterMaterials = WaterQuadTree.GetWaterMaterials().Num();
989 Цикл — for (int32 DensityIndex = 0; DensityIndex < WaterQuadTreeConstants.DensityCount; ++DensityIndex)
991   Объявляет — int32 DensityInstanceCount = 0;
992   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumWaterMaterials; ++MaterialIndex)
994     Объявляет — const int32 BucketIndex = MaterialIndex * WaterQuadTreeConstants.DensityCount + DensityIndex;
995     Объявляет — const int32 InstanceCount = WaterInstanceData.BucketInstanceCounts[BucketIndex];
996     Обновляет DensityInstanceCount операцией += с InstanceCount
999   Вызывает SetupRayTracingInstances(Collector.GetRHICommandList(), DensityInstanceCount, DensityIndex)
1003 Объявляет — TArray<int32> BucketOffsets;
1004 Вызывает BucketOffsets.SetNumZeroed(NumBuckets)
1006 Цикл — for (int32 BucketIndex = 1; BucketIndex < NumBuckets; ++BucketIndex)
1008   Записывает в BucketOffsets[BucketIndex] значение BucketOffsets[BucketIndex - 1] + WaterInstanceData.BucketInstanceCounts[BucketIndex - 1]
1011 Вызывает WaterInstanceData.StagingInstanceData.StableSort([](const FWaterQuadTree::FStagingInstanceData& Lhs, const FWaterQuadTree::FStagingInstanceData& Rhs) { return Lhs.BucketIndex < Rhs.BucketIndex; })
1016 Объявляет — FMeshBatch BaseMesh;
1017 Записывает в BaseMesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
1018 Записывает в BaseMesh.Type значение PT_TriangleList
1019 Записывает в BaseMesh.bUseForMaterial значение true
1020 Записывает в BaseMesh.CastShadow значение false
1021 Записывает в BaseMesh.CastRayTracedShadow значение false
1022 Записывает в BaseMesh.SegmentIndex значение 0
1023 Вызывает BaseMesh.Elements.AddZeroed()
1025 Цикл — for (int32 DensityIndex = 0; DensityIndex < WaterQuadTreeConstants.DensityCount; ++DensityIndex)
1027   Объявляет — int32 DensityInstanceIndex = 0;
1029   Записывает в BaseMesh.VertexFactory значение WaterVertexFactories[DensityIndex]
1031   Объявляет — FMeshBatchElement& BatchElement = BaseMesh.Elements[0];
1033   Записывает в BatchElement.NumInstances значение 1
1035   Записывает в BatchElement.FirstIndex значение 0
1036   Записывает в BatchElement.NumPrimitives значение WaterVertexFactories[DensityIndex]->IndexBuffer->GetIndexCount() / 3
1037   Записывает в BatchElement.MinVertexIndex значение 0
1038   Записывает в BatchElement.MaxVertexIndex значение WaterVertexFactories[DensityIndex]->VertexBuffer->GetVertexCount() - 1
1041   Записывает в BatchElement.IndexBuffer значение WaterVertexFactories[DensityIndex]->IndexBuffer
1042   Записывает в BatchElement.PrimitiveIdMode значение PrimID_ForceZero
1043   Записывает в BatchElement.PrimitiveUniformBufferResource значение &GIdentityPrimitiveUniformBuffer
1045   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumWaterMaterials; ++MaterialIndex)
1047     Объявляет — const int32 BucketIndex = MaterialIndex * WaterQuadTreeConstants.DensityCount + DensityIndex;
1048     Объявляет — const int32 InstanceCount = WaterInstanceData.BucketInstanceCounts[BucketIndex];
1050     Если (!InstanceCount)
1052       Переходит к следующей итерации — continue;
1055     Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = WaterQuadTree.GetWaterMaterials()[MaterialIndex];
1056     Вызывает check(MaterialRenderProxy != nullptr)
1058     Записывает в BaseMesh.MaterialRenderProxy значение MaterialRenderProxy
1060     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceCount; ++InstanceIndex)
1062       Операция — using FWaterVertexFactoryUserDataWrapperType = TWaterVertexFactoryUserDataWrapper<WITH_WATER_SELECTION_SUPPORT>;
1063       Объявляет — FWaterVertexFactoryUserDataWrapperType& UserDataWrapper = Collector.AllocateOneFrameResource<FWaterVertexFactoryUserDataWrapperType>();
1065       Объявляет — const int32 InstanceDataIndex = BucketOffsets[BucketIndex] + InstanceIndex;
1066       Объявляет — const FWaterQuadTree::FStagingInstanceData& InstanceData = WaterInstanceData.StagingInstanceData[InstanceDataIndex];
1068       Объявляет — FWaterVertexFactoryRaytracingParameters UniformBufferParams;
1069       Записывает в UniformBufferParams.VertexBuffer значение WaterVertexFactories[DensityIndex]->VertexBuffer->GetSRV()
1070       Записывает в UniformBufferParams.InstanceData0 значение InstanceData.Data[0]
1071       Записывает в UniformBufferParams.InstanceData1 значение InstanceData.Data[1]
1073       Записывает в UserDataWrapper.UserData.InstanceDataBuffers значение ViewWaterQuadTree->GetWaterMeshUserDataBuffers()->GetUserData(EWaterMeshRenderGroupType::RG_RenderWaterTiles)->InstanceDataBuffers
1074       Записывает в UserDataWrapper.UserData.RenderGroupType значение EWaterMeshRenderGroupType::RG_RenderWaterTiles
1075       Записывает в UserDataWrapper.UserData.WaterVertexFactoryRaytracingVFUniformBuffer значение FWaterVertexFactoryRaytracingParametersRef::CreateUniformBufferImmediate(UniformBufferParams, UniformBuffer_SingleFrame)
1077       Записывает в BatchElement.UserData значение (void*)&UserDataWrapper.UserData
1079       Объявляет — FRayTracingWaterData& WaterInstanceRayTracingData = RayTracingWaterData[DensityIndex][DensityInstanceIndex++];
1081       Объявляет — TArray<FMeshBatch>& CollectorMeshBatches = Collector.AllocateMeshBatchArray();
1082       Вызывает CollectorMeshBatches.Add(BaseMesh)
1085       Объявляет — FRayTracingDynamicGeometryUpdateParams UpdateParams;
1086       Записывает в UpdateParams.MeshBatchesView значение CollectorMeshBatches
1087       Записывает в UpdateParams.bUsingIndirectDraw значение false
1088       Записывает в UpdateParams.NumVertices значение uint32(WaterVertexFactories[DensityIndex]->VertexBuffer->GetVertexCount())
1089       Записывает в UpdateParams.VertexBufferSize значение uint32(WaterVertexFactories[DensityIndex]->VertexBuffer->GetVertexCount() * sizeof(FVector3f))
1090       Записывает в UpdateParams.NumTriangles значение uint32(WaterVertexFactories[DensityIndex]->IndexBuffer->GetIndexCount() / 3)
1091       Записывает в UpdateParams.Geometry значение &WaterInstanceRayTracingData.Geometry
1092       Записывает в UpdateParams.Buffer значение nullptr
1093       Записывает в UpdateParams.bApplyWorldPositionOffset значение true
1095       Вызывает Collector.AddRayTracingGeometryUpdate(FirstActiveViewIndex, MoveTemp(UpdateParams))
1098       Объявляет — FRayTracingInstance RayTracingInstance;
1099       Записывает в RayTracingInstance.Geometry значение &WaterInstanceRayTracingData.Geometry
1100       Вызывает RayTracingInstance.InstanceTransforms.Add(FMatrix::Identity)
1101       Записывает в RayTracingInstance.MaterialsView значение CollectorMeshBatches
1103       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1105         Если ((VisibilityMap & (1 << ViewIndex)) == 0)
1107           Переходит к следующей итерации — continue;
1110         Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
```

<a id="sym-355187"></a>

## FWaterMeshSceneProxy::GetDynamicRayTracingInstances::__anon881394730302

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1012 · function

```
FWaterMeshSceneProxy::GetDynamicRayTracingInstances::__anon881394730302(const FWaterQuadTree::FStagingInstanceData& Lhs, const FWaterQuadTree::FStagingInstanceData& Rhs)
```

Лямбда AST · строки 1012–1014

```
1011 Захват лямбды — []
1013 Возвращает Lhs.BucketIndex < Rhs.BucketIndex
```

<a id="sym-355188"></a>

## FWaterMeshSceneProxy::CreateViewWaterQuadTree

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1118 · function

```
bool FWaterMeshSceneProxy::CreateViewWaterQuadTree(int32 Key,const FVector2D & CenterPosition)
```

AST · строки 1118–1130

```
1120 Если (bIsLocalOnlyTessellationEnabled)
1122   Если (!ViewQuadTrees.Contains(Key))
1124     Объявляет — FViewWaterQuadTree& ViewWaterQuadTree = ViewQuadTrees.Add(Key);
1125     Вызывает ViewWaterQuadTree.Update(WaterQuadTreeBuilder, CenterPosition)
1126     Возвращает true
1129 Возвращает false
```

<a id="sym-355189"></a>

## FWaterMeshSceneProxy::UpdateViewWaterQuadTree

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1132 · function

```
bool FWaterMeshSceneProxy::UpdateViewWaterQuadTree(int32 Key,const FVector2D & CenterPosition)
```

AST · строки 1132–1143

```
1134 Если (bIsLocalOnlyTessellationEnabled)
1136   Если (FViewWaterQuadTree* ViewWaterQuadTree = ViewQuadTrees.Find(Key))
1138     Вызывает ViewWaterQuadTree->Update(WaterQuadTreeBuilder, CenterPosition)
1139     Возвращает true
1142 Возвращает false
```

<a id="sym-355190"></a>

## FWaterMeshSceneProxy::DestroyViewWaterQuadTree

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1145 · function

```
void FWaterMeshSceneProxy::DestroyViewWaterQuadTree(int32 Key)
```

AST · строки 1145–1151

```
1147 Если (bIsLocalOnlyTessellationEnabled)
1149   Вызывает ViewQuadTrees.Remove(Key)
```

<a id="sym-355191"></a>

## FWaterMeshSceneProxy::GetViewRelevance

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1153 · function

```
FPrimitiveViewRelevance FWaterMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 1153–1167

```
1155 Объявляет — FPrimitiveViewRelevance Result;
1156 Записывает в Result.bDrawRelevance значение IsShown(View)
1157 Записывает в Result.bShadowRelevance значение false
1158 Записывает в Result.bDynamicRelevance значение true
1159 Записывает в Result.bStaticRelevance значение false
1160 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
1161 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
1162 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
1163 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
1164 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
1165 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
1166 Возвращает Result
```

<a id="sym-355192"></a>

## FWaterMeshSceneProxy::HasSubprimitiveOcclusionQueries

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1169 · function

```
bool FWaterMeshSceneProxy::HasSubprimitiveOcclusionQueries() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1169–1172

```
1171 Возвращает true
```

<a id="sym-355193"></a>

## FWaterMeshSceneProxy::CreateHitProxies

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1175 · function

```
HHitProxy * FWaterMeshSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 1175–1181

```
1177 Вызывает WaterQuadTreeBuilder.GatherHitProxies(OutHitProxies)
1180 Возвращает nullptr
```

<a id="sym-355194"></a>

## FViewWaterQuadTree::Update

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1184 · function

```
void FViewWaterQuadTree::Update(const FWaterQuadTreeBuilder & Builder,const FVector2D & CenterPosition)
```

AST · строки 1184–1217

```
1186 Вызывает Builder.BuildWaterQuadTree(WaterQuadTree, CenterPosition)
1187 Записывает в QuadTreeGPU значение {}
1190 Если (Builder.IsGPUQuadTree())
1192   Записывает в WaterQuadTreeMinHeight значение DBL_MAX
1193   Записывает в WaterQuadTreeMaxHeight значение -DBL_MAX
1195   Объявляет — const TArrayView<const FWaterBodyRenderData> WaterBodyRenderData = WaterQuadTree.GetWaterBodyRenderData();
1196   Перебор — for (const FWaterBodyRenderData& RenderData : WaterBodyRenderData)
1198     Записывает в WaterQuadTreeMinHeight значение FMath::Min(WaterQuadTreeMinHeight, RenderData.BoundsMinZ - RenderData.MaxWaveHeight)
1199     Записывает в WaterQuadTreeMaxHeight значение FMath::Max(WaterQuadTreeMaxHeight, RenderData.BoundsMaxZ + RenderData.MaxWaveHeight)
1202   Если (WaterQuadTreeMinHeight == DBL_MAX)
1204     Записывает в WaterQuadTreeMinHeight значение 0.0
1205     Записывает в WaterQuadTreeMaxHeight значение 0.0
1207   Обновляет WaterQuadTreeMinHeight операцией -= с 1.0
1208   Обновляет WaterQuadTreeMaxHeight операцией += с 1.0
1211 Если (!WaterInstanceDataBuffers || !WaterMeshUserDataBuffers)
1213   Объявляет — const int32 TotalLeafNodes = Builder.GetMaxLeafCount();
1214   Записывает в WaterInstanceDataBuffers значение MakeUnique<FWaterInstanceDataBuffersType>(TotalLeafNodes)
1215   Записывает в WaterMeshUserDataBuffers значение MakeUnique<FWaterMeshUserDataBuffersType>(WaterInstanceDataBuffers.Get())
```

<a id="sym-355195"></a>

## FViewWaterQuadTree::TraverseGPUQuadTree

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1219 · function

```
void FViewWaterQuadTree::TraverseGPUQuadTree(FRDGBuilder & GraphBuilder,bool bDepthBufferIsPopulated)
```

AST · строки 1219–1233

```
1221 Если (bNeedToTraverseGPUQuadTree)
1223   Если (!QuadTreeGPU.IsInitialized())
1225     Вызывает BuildGPUQuadTree(GraphBuilder)
1227   Объявляет — FWaterQuadTreeGPU::FTraverseParams TraverseParams = MoveTemp(WaterQuadTreeGPUTraverseParams);
1228   Записывает в TraverseParams.bDepthBufferIsPopulated значение bDepthBufferIsPopulated
1229   Вызывает QuadTreeGPU.Traverse(GraphBuilder, TraverseParams)
1230   Записывает в bNeedToTraverseGPUQuadTree значение false
1231   Записывает в WaterQuadTreeGPUTraverseParams значение {}
```

<a id="sym-355196"></a>

## FViewWaterQuadTree::PrepareGPUQuadTreeForRendering

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1235 · function

```
FViewWaterQuadTree::FUserDataAndIndirectArgs FViewWaterQuadTree::PrepareGPUQuadTreeForRendering(const TArray<const FSceneView * > & Views,uint32 VisibilityMap,FMeshElementCollector & Collector,const FWaterQuadTreeConstants & QuadTreeConstants,const TArrayView<const EWaterMeshRenderGroupType> & BatchRenderGroups,FRHICommandListBase & RHICmdList) const
```

AST · строки 1235–1337

```
1237 Объявляет — bool bEncounteredISRView = false;
1238 Объявляет — TArray<const FSceneView*> VisibleViews;
1241 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1243   Объявляет — const FSceneView* View = Views[ViewIndex];
1244   Если (!bEncounteredISRView && View->IsInstancedStereo() && IStereoRendering::IsAPrimaryView(*View))
1246     Записывает в bEncounteredISRView значение true
1250   Если ((VisibilityMap & (1 << ViewIndex)) && (!bEncounteredISRView || View->IsPrimarySceneView()))
1252     Вызывает VisibleViews.Add(View)
1256 Объявляет — const int32 NumWaterMaterials = WaterQuadTree.GetWaterMaterials().Num();
1257 Объявляет — const int32 NumBucketsIndirect = NumWaterMaterials;
1258 Объявляет — const int32 NumVisibleViews = VisibleViews.Num();
1259 Объявляет — const int32 NumIndirectDrawCalls = NumBucketsIndirect * NumVisibleViews;
1260 Объявляет — const int32 LeafCountUpperBound = WaterQuadTree.GetMaxLeafCount() * NumVisibleViews;
1261 Объявляет — const int32 NumInstanceDataSlots = FMath::Max(1, static_cast<int32>(LeafCountUpperBound * FMath::Clamp(CVarWaterMeshGPUQuadInstanceDataAllocMult.GetValueOnRenderThread(), 0.0f, 8.0f)));
1264 Операция — struct FIndirectDrawResources { TRefCountPtr<FRDGPooledBuffer> IndirectArgs; TRefCountPtr<FRDGPooledBuffer> InstanceDataOffsets; TRefCountPtr<FRDGPooledBuffer> InstanceData0; TRefCountPtr<FRDGPooledBuffer> InstanceData1; TRefCountPtr<FRDGPooledBuffer> InstanceData2; TRefCountPtr<FRDGPooledBuffer> InstanceData3; }
1273 Объявляет — FIndirectDrawResources& IndirectDrawResources = Collector.AllocateOneFrameResource<FIndirectDrawResources>();
1274 Записывает в IndirectDrawResources.IndirectArgs значение AllocatePooledBuffer(FRDGBufferDesc::CreateIndirectDesc<FRHIDrawIndexedIndirectParameters>(FMath::Max(1, NumIndirectDrawCalls)), TEXT("WaterQuadTree.IndirectArgsBuffer"))
1275 Записывает в IndirectDrawResources.InstanceDataOffsets значение AllocatePooledBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), FMath::Max(1, NumIndirectDrawCalls)), TEXT("WaterQuadTree.InstanceDataOffsetsBuffer"))
1276 Записывает в IndirectDrawResources.InstanceData0 значение AllocatePooledBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), FMath::Max(1, NumInstanceDataSlots)), TEXT("WaterQuadTree.InstanceDataBuffer0"))
1277 Записывает в IndirectDrawResources.InstanceData1 значение AllocatePooledBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), FMath::Max(1, NumInstanceDataSlots)), TEXT("WaterQuadTree.InstanceDataBuffer1"))
1278 Записывает в IndirectDrawResources.InstanceData2 значение AllocatePooledBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), FMath::Max(1, NumInstanceDataSlots)), TEXT("WaterQuadTree.InstanceDataBuffer2"))
1279 Если (WITH_WATER_SELECTION_SUPPORT != 0)
1281   Записывает в IndirectDrawResources.InstanceData3 значение AllocatePooledBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), FMath::Max(1, NumInstanceDataSlots)), TEXT("WaterQuadTree.InstanceDataBuffer3"))
1288 Записывает в WaterQuadTreeGPUTraverseParams значение {}
1289 Записывает в WaterQuadTreeGPUTraverseParams.OutIndirectArgsBuffer значение IndirectDrawResources.IndirectArgs
1290 Записывает в WaterQuadTreeGPUTraverseParams.OutInstanceDataOffsetsBuffer значение IndirectDrawResources.InstanceDataOffsets
1291 Записывает в WaterQuadTreeGPUTraverseParams.OutInstanceData0Buffer значение IndirectDrawResources.InstanceData0
1292 Записывает в WaterQuadTreeGPUTraverseParams.OutInstanceData1Buffer значение IndirectDrawResources.InstanceData1
1293 Записывает в WaterQuadTreeGPUTraverseParams.OutInstanceData2Buffer значение IndirectDrawResources.InstanceData2
1294 Записывает в WaterQuadTreeGPUTraverseParams.OutInstanceData3Buffer значение IndirectDrawResources.InstanceData3
1295 Записывает в WaterQuadTreeGPUTraverseParams.Views значение MoveTemp(VisibleViews)
1296 Записывает в WaterQuadTreeGPUTraverseParams.QuadTreePosition значение FVector(WaterQuadTree.GetTileRegion().Min, WaterQuadTreeMinHeight)
1297 Записывает в WaterQuadTreeGPUTraverseParams.CullingBounds значение WaterQuadTree.GetTileRegion().ShiftBy(-WaterQuadTree.GetTileRegion().Min)
1298 Записывает в WaterQuadTreeGPUTraverseParams.NumDensities значение QuadTreeConstants.DensityCount
1299 Записывает в WaterQuadTreeGPUTraverseParams.NumMaterials значение WaterQuadTree.GetWaterMaterials().Num()
1300 Записывает в WaterQuadTreeGPUTraverseParams.NumQuadsLOD0 значение QuadTreeConstants.NumQuadsLOD0
1301 Записывает в WaterQuadTreeGPUTraverseParams.NumQuadsPerTileSide значение QuadTreeConstants.NumQuadsPerIndirectDrawTile
1302 Записывает в WaterQuadTreeGPUTraverseParams.ForceCollapseDensityLevel значение QuadTreeConstants.ForceCollapseDensityLevel
1303 Записывает в WaterQuadTreeGPUTraverseParams.LeafSize значение WaterQuadTree.GetLeafSize()
1304 Записывает в WaterQuadTreeGPUTraverseParams.LODScale значение QuadTreeConstants.LODScale
1305 Записывает в WaterQuadTreeGPUTraverseParams.DebugShowTile значение CVarWaterMeshShowTileBounds.GetValueOnRenderThread()
1306 Записывает в WaterQuadTreeGPUTraverseParams.bWithWaterSelectionSupport значение WITH_WATER_SELECTION_SUPPORT != 0
1307 Записывает в WaterQuadTreeGPUTraverseParams.bLODMorphingEnabled значение !!CVarWaterMeshLODMorphEnabled.GetValueOnRenderThread()
1309 Записывает в bNeedToTraverseGPUQuadTree значение true
1312 Объявляет — FUserDataAndIndirectArgs Result;
1313 Записывает в Result.IndirectArgs значение IndirectDrawResources.IndirectArgs
1315 Операция — using FWaterVertexFactoryUserDataWrapperType = TWaterVertexFactoryUserDataWrapper<WITH_WATER_SELECTION_SUPPORT>;
1316 Объявляет — FWaterVertexFactoryUserDataWrapperType* UserDataWrappers[3] = {};
1317 Перебор — for (EWaterMeshRenderGroupType RenderGroup : BatchRenderGroups)
1319   Объявляет — FWaterVertexFactoryUserDataWrapperType& UserDataWrapper = Collector.AllocateOneFrameResource<FWaterVertexFactoryUserDataWrapperType>();
1320   Записывает в UserDataWrapper.UserData.RenderGroupType значение RenderGroup
1321   Записывает в UserDataWrapper.UserData.QuadTreePosition значение FVector(WaterQuadTree.GetTileRegion().Min, WaterQuadTreeMinHeight)
1322   Записывает в UserDataWrapper.UserData.CaptureDepthRange значение WaterQuadTreeMaxHeight - WaterQuadTreeMinHeight
1323   Записывает в UserDataWrapper.UserData.IndirectInstanceData0 значение IndirectDrawResources.InstanceData0->GetRHI()
1324   Записывает в UserDataWrapper.UserData.IndirectInstanceData1 значение IndirectDrawResources.InstanceData1->GetRHI()
1325   Записывает в UserDataWrapper.UserData.IndirectInstanceData2 значение IndirectDrawResources.InstanceData2->GetRHI()
1326   Записывает в UserDataWrapper.UserData.IndirectInstanceData3 значение (WITH_WATER_SELECTION_SUPPORT != 0) ? IndirectDrawResources.InstanceData3->GetRHI() : nullptr
1327   Записывает в UserDataWrapper.UserData.IndirectInstanceDataOffsetsSRV значение IndirectDrawResources.InstanceDataOffsets->GetSRV(RHICmdList, FRHIBufferSRVCreateInfo(PF_R32_UINT))
1328   Записывает в UserDataWrapper.UserData.IndirectInstanceData0SRV значение IndirectDrawResources.InstanceData0->GetSRV(RHICmdList, FRHIBufferSRVCreateInfo(PF_R32_UINT))
1329   Записывает в UserDataWrapper.UserData.IndirectInstanceData1SRV значение IndirectDrawResources.InstanceData1->GetSRV(RHICmdList, FRHIBufferSRVCreateInfo(PF_R32_UINT))
1330   Записывает в UserDataWrapper.UserData.IndirectInstanceData2SRV значение IndirectDrawResources.InstanceData2->GetSRV(RHICmdList, FRHIBufferSRVCreateInfo(PF_R32_UINT))
1331   Записывает в UserDataWrapper.UserData.IndirectInstanceData3SRV значение (WITH_WATER_SELECTION_SUPPORT != 0) ? IndirectDrawResources.InstanceData3->GetSRV(RHICmdList, FRHIBufferSRVCreateInfo(PF_R32_UINT)) : nullptr
1333   Записывает в Result.UserData[(int32)RenderGroup] значение &UserDataWrapper.UserData
1336 Возвращает Result
```

<a id="sym-355197"></a>

## FViewWaterQuadTree::GetWaterLODParams

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1339 · function

```
FViewWaterQuadTree::FWaterLODParams FViewWaterQuadTree::GetWaterLODParams(const FVector & Position,float LODScale) const
```

AST · строки 1339–1358

```
1341 Объявляет — float WaterHeightForLOD = 0.0f;
1342 Вызывает WaterQuadTree.QueryInterpolatedTileBaseHeightAtLocation(FVector2D(Position), WaterHeightForLOD)
1345 Объявляет — float DistToWater = FMath::Abs(Position.Z - WaterHeightForLOD) / LODScale;
1346 Записывает в DistToWater значение FMath::Max(DistToWater - 2.0f, 0.0f)
1347 Обновляет DistToWater операцией *= с 2.0f
1350 Объявляет — const float FloatLOD = FMath::Clamp(FMath::Log2(DistToWater), 0.0f, WaterQuadTree.GetTreeDepth() - 1.0f);
1352 Объявляет — FWaterLODParams WaterLODParams;
1353 Записывает в WaterLODParams.HeightLODFactor значение FMath::Frac(FloatLOD)
1354 Записывает в WaterLODParams.LowestLOD значение FMath::Clamp(FMath::FloorToInt(FloatLOD), 0, WaterQuadTree.GetTreeDepth() - 1)
1355 Записывает в WaterLODParams.WaterHeightForLOD значение WaterHeightForLOD
1357 Возвращает WaterLODParams
```

<a id="sym-355198"></a>

## FViewWaterQuadTree::BuildGPUQuadTree

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1360 · function

```
void FViewWaterQuadTree::BuildGPUQuadTree(FRDGBuilder & GraphBuilder)
```

AST · строки 1360–1484

```
1362 Объявляет — auto BuildOrthoMatrix = [](float InOrthoWidth, float InOrthoHeight, float DepthRange) { const FMatrix::FReal OrthoWidth = InOrthoWidth / 2.0f; const FMatrix::FReal OrthoHeight = InOrthoHeight / 2.0f; const FMatrix::FReal NearPlane = 0.f; const FMatrix::FReal FarPlane = DepthRange; const FMatrix::FReal ZScale = 1.0f / (FarPlane - NearPlane); const FMatrix::FReal ZOffset = 0; return FReversedZOrthoMatrix( OrthoWidth, OrthoHeight, ZScale, ZOffset ); };
1382 Объявляет — const TArrayView<const FWaterBodyRenderData> WaterBodyRenderData = WaterQuadTree.GetWaterBodyRenderData();
1383 Объявляет — TArray<FWaterQuadTreeGPU::FWaterBodyRenderDataGPU> WaterBodyRenderDataGPU;
1385 Вызывает WaterBodyRenderDataGPU.Reserve(WaterBodyRenderData.Num())
1387 Перебор — for (const FWaterBodyRenderData& RenderData : WaterBodyRenderData)
1389   Объявляет — FColor HitProxyColor = FColor(0, 0, 0, 0);
1390   Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
1391     Если (RenderData.HitProxy)
1393       Записывает в HitProxyColor значение RenderData.HitProxy->Id.GetColor()
1394       Записывает в HitProxyColor.A значение RenderData.bWaterBodySelected ? 255 : 0
1398   Объявляет — FWaterQuadTreeGPU::FWaterBodyRenderDataGPU& RenderDataGPU = WaterBodyRenderDataGPU.AddDefaulted_GetRef();
1399   Записывает в RenderDataGPU.WaterBodyIndex значение RenderData.WaterBodyIndex
1400   Записывает в RenderDataGPU.MaterialIndex значение RenderData.MaterialIndex
1401   Записывает в RenderDataGPU.RiverToLakeMaterialIndex значение RenderData.RiverToLakeMaterialIndex
1402   Записывает в RenderDataGPU.RiverToOceanMaterialIndex значение RenderData.RiverToOceanMaterialIndex
1403   Записывает в RenderDataGPU.WaterBodyType значение RenderData.WaterBodyType
1404   Записывает в RenderDataGPU.HitProxyColorAndIsSelected значение HitProxyColor.Bits
1405   Записывает в RenderDataGPU.SurfaceBaseHeight значение float(RenderData.SurfaceBaseHeight - WaterQuadTreeMinHeight)
1406   Записывает в RenderDataGPU.MaxWaveHeight значение RenderData.MaxWaveHeight
1410 Объявляет — const FIntPoint Resolution = WaterQuadTree.GetResolution();
1411 Объявляет — const FBox2D TileRegion = WaterQuadTree.GetTileRegion();
1412 Объявляет — const float LeafSize = WaterQuadTree.GetLeafSize();
1414 Объявляет — const FVector2D Center = TileRegion.Min + FVector2D(Resolution) * (double)LeafSize * 0.5;
1415 Объявляет — const FVector QuadTreeCorner = FVector(TileRegion.Min, WaterQuadTreeMinHeight);
1416 Объявляет — const float WaterQuadTreeDepthRange = WaterQuadTreeMaxHeight - WaterQuadTreeMinHeight;
1417 Объявляет — const float RcpWaterQuadTreeDepthRange = 1.0f / WaterQuadTreeDepthRange;
1420 Объявляет — const FVector ViewLocation = FVector(Center, WaterQuadTreeMaxHeight) - QuadTreeCorner;
1421 Объявляет — const FVector LookAt = ViewLocation - FVector(0.0, 0.0, 1.0);
1422 Объявляет — const FMatrix44f ViewMatrix = FMatrix44f(FLookAtMatrix(ViewLocation, LookAt, FVector(0.f, -1.f, 0.f)));
1423 Объявляет — const FMatrix44f ProjectionMatrix = FMatrix44f(BuildOrthoMatrix(Resolution.X * LeafSize, Resolution.Y * LeafSize, WaterQuadTreeDepthRange));
1424 Объявляет — const FMatrix44f ViewProjection = ViewMatrix * ProjectionMatrix;
1426 Объявляет — bool bAllDrawsAreConservativeRasterCompatible = true;
1429 Объявляет — TArray<FWaterQuadTreeGPU::FDraw> Draws;
1431 Объявляет — const TArray<FWaterBodyQuadTreeRasterInfo>& WaterBodyRasterInfos = WaterQuadTree.GetWaterBodyRasterInfos();
1432 Перебор — for (const FWaterBodyQuadTreeRasterInfo& Info : WaterBodyRasterInfos)
1434   Объявляет — const FStaticMeshLODResources& LODResource = Info.RenderData->LODResources[0];
1435   Перебор — for (const FStaticMeshSection& MeshSection : LODResource.Sections)
1437     Если (LODResource.IndexBuffer.GetRHI())
1440       Объявляет — FTransform LocalToQuadTreeWorld = Info.LocalToWorld;
1441       Вызывает LocalToQuadTreeWorld.SetTranslation(LocalToQuadTreeWorld.GetTranslation() - QuadTreeCorner)
1443       Объявляет — const FWaterBodyRenderData& WBRenderData = WaterBodyRenderData[Info.WaterBodyRenderDataIndex];
1445       Объявляет — FWaterQuadTreeGPU::FDraw& Draw = Draws.AddDefaulted_GetRef();
1446       Записывает в Draw.Transform значение FMatrix44f(LocalToQuadTreeWorld.ToMatrixWithScale()) * ViewProjection
1447       Записывает в Draw.VertexBuffer значение LODResource.VertexBuffers.PositionVertexBuffer.GetRHI()
1448       Записывает в Draw.TexCoordBuffer значение LODResource.VertexBuffers.StaticMeshVertexBuffer.TexCoordVertexBuffer.GetRHI()
1449       Записывает в Draw.IndexBuffer значение LODResource.IndexBuffer.GetRHI()
1450       Записывает в Draw.FirstIndex значение MeshSection.FirstIndex
1451       Записывает в Draw.NumPrimitives значение MeshSection.NumTriangles
1452       Записывает в Draw.BaseVertexIndex значение 0
1453       Записывает в Draw.NumVertices значение MeshSection.MaxVertexIndex - MeshSection.MinVertexIndex + 1
1454       Записывает в Draw.WaterBodyRenderDataIndex значение Info.WaterBodyRenderDataIndex
1455       Записывает в Draw.Priority значение Info.Priority
1456       Записывает в Draw.MinZ значение float(WBRenderData.BoundsMinZ - WaterQuadTreeMinHeight) * RcpWaterQuadTreeDepthRange
1457       Записывает в Draw.MaxZ значение float(WBRenderData.BoundsMaxZ + WBRenderData.MaxWaveHeight - WaterQuadTreeMinHeight) * RcpWaterQuadTreeDepthRange
1458       Записывает в Draw.MaxWaveHeight значение WBRenderData.MaxWaveHeight * RcpWaterQuadTreeDepthRange
1459       Записывает в Draw.bIsRiver значение Info.bIsRiver
1462       Записывает в bAllDrawsAreConservativeRasterCompatible значение bAllDrawsAreConservativeRasterCompatible && LODResource.VertexBuffers.PositionVertexBuffer.GetNumVertices() == LODResource.IndexBuffer.GetNumIndices() && (LODResource.VertexBuffers.PositionVertexBuffer.GetNumVertices() % 3) == 0 && LODResource.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() == 3 && LODResource.VertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs()
1472 Объявляет — FWaterQuadTreeGPU::FInitParams Params;
1473 Записывает в Params.WaterBodyRenderData значение WaterBodyRenderDataGPU
1474 Записывает в Params.RequestedQuadTreeResolution значение Resolution
1475 Записывает в Params.SuperSamplingFactor значение FMath::Clamp(CVarWaterMeshGPUQuadTreeSuperSampling.GetValueOnRenderThread(), 1, 8)
1476 Записывает в Params.NumMSAASamples значение FMath::Clamp(CVarWaterMeshGPUQuadTreeMultiSampling.GetValueOnRenderThread(), 1, 8)
1477 Записывает в Params.NumJitterSamples значение FMath::Clamp(CVarWaterMeshGPUQuadTreeNumJitterSamples.GetValueOnRenderThread(), 1, 16)
1478 Записывает в Params.JitterSampleFootprint значение FMath::Max(CVarWaterMeshGPUQuadTreeJitterSampleFootprint.GetValueOnRenderThread(), 0.0f)
1479 Записывает в Params.CaptureDepthRange значение WaterQuadTreeDepthRange
1480 Записывает в Params.bUseMSAAJitterPattern значение CVarWaterMeshGPUQuadTreeJitterPattern.GetValueOnRenderThread() == 1
1481 Записывает в Params.bUseConservativeRasterization значение bAllDrawsAreConservativeRasterCompatible && CVarWaterMeshGPUQuadTreeConservativeRasterization.GetValueOnRenderThread() != 0
1483 Вызывает QuadTreeGPU.Init(GraphBuilder, Params, Draws)
```

<a id="sym-355199"></a>

## FViewWaterQuadTree::BuildGPUQuadTree::__anon881394730402

Plugins/Experimental/Water/Source/Runtime/Private/WaterMeshSceneProxy.cpp, строка 1363 · function

```
FViewWaterQuadTree::BuildGPUQuadTree::__anon881394730402(float InOrthoWidth, float InOrthoHeight, float DepthRange)
```

Лямбда AST · строки 1363–1379

```
1362 Захват лямбды — []
1364 Объявляет — const FMatrix::FReal OrthoWidth = InOrthoWidth / 2.0f;
1365 Объявляет — const FMatrix::FReal OrthoHeight = InOrthoHeight / 2.0f;
1367 Объявляет — const FMatrix::FReal NearPlane = 0.f;
1368 Объявляет — const FMatrix::FReal FarPlane = DepthRange;
1370 Объявляет — const FMatrix::FReal ZScale = 1.0f / (FarPlane - NearPlane);
1371 Объявляет — const FMatrix::FReal ZOffset = 0;
1373 Возвращает FReversedZOrthoMatrix( OrthoWidth, OrthoHeight, ZScale, ZOffset )
```

<a id="sym-355200"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Water/Source/Runtime/Private/WaterModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogWater)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-355201"></a>

## FWaterModule::StartupModule

Plugins/Experimental/Water/Source/Runtime/Private/WaterModule.cpp, строка 18 · function

```
void FWaterModule::StartupModule()
```

AST · строки 18–22

```
20 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("Water"))->GetBaseDir(), TEXT("Shaders"));
21 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/Water"), PluginShaderDir)
```

<a id="sym-355202"></a>

## FWaterModule::ShutdownModule

Plugins/Experimental/Water/Source/Runtime/Private/WaterModule.cpp, строка 24 · function

```
void FWaterModule::ShutdownModule()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-355203"></a>

## FWaterModule::SetWaterEditorServices

Plugins/Experimental/Water/Source/Runtime/Private/WaterModule.cpp, строка 29 · function

```
void FWaterModule::SetWaterEditorServices(IWaterEditorServices * InWaterEditorServices)
```

Выполняет присваивание WaterEditorServices из InWaterEditorServices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в WaterEditorServices значение InWaterEditorServices
```

<a id="sym-355204"></a>

## FWaterModule::GetWaterEditorServices

Plugins/Experimental/Water/Source/Runtime/Private/WaterModule.cpp, строка 30 · function

```
IWaterEditorServices * FWaterModule::GetWaterEditorServices() const
```

AST · строки 30–30

```
30 Возвращает WaterEditorServices
```

<a id="sym-355205"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Water/Source/Runtime/Private/WaterModule.cpp, строка 40 · prototype

```
IMPLEMENT_MODULE(FWaterModule,Water)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-355206"></a>

## FWaterQuadTree::FNode::AddNodeForRender

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 11 · function

```
void FWaterQuadTree::FNode::AddNodeForRender(const FNodeData & InNodeData,const FWaterBodyRenderData & InWaterBodyRenderData,int32 InDensityLevel,int32 InLODLevel,const FTraversalDesc & InTraversalDesc,FTraversalOutput & Output) const
```

Границы Ctags · строки 11–130

```
13 Объявляет — int32 MaterialIndex = InWaterBodyRenderData.MaterialIndex;
14 Объявляет — uint32 NodeWaterBodyIndex = (uint32)InWaterBodyRenderData.WaterBodyIndex;
15 Объявляет — int32 TileDebugID = InWaterBodyRenderData.WaterBodyType;
18 Объявляет — double BaseHeight = InWaterBodyRenderData.IsRiver() ? Bounds.Max.Z : InWaterBodyRenderData.SurfaceBaseHeight;
21 Если (TransitionWaterBodyIndex > 0)
23   Объявляет — const FWaterBodyRenderData& TransitionWaterBodyRenderData = InNodeData.WaterBodyRenderData[TransitionWaterBodyIndex];
26   Вызывает check(InWaterBodyRenderData.IsRiver())
27   Вызывает check(!TransitionWaterBodyRenderData.IsRiver())
29   Если (TransitionWaterBodyRenderData.IsLake())
31     Если (InWaterBodyRenderData.RiverToLakeMaterial)
33       Записывает в MaterialIndex значение InWaterBodyRenderData.RiverToLakeMaterialIndex
35     Иначе
37       Записывает в MaterialIndex значение InWaterBodyRenderData.MaterialIndex
40     Записывает в NodeWaterBodyIndex значение (uint32)TransitionWaterBodyRenderData.WaterBodyIndex
41     Записывает в BaseHeight значение TransitionWaterBodyRenderData.SurfaceBaseHeight
42     Записывает в TileDebugID значение 3
44   Если (TransitionWaterBodyRenderData.IsOcean())
46     Если (InWaterBodyRenderData.RiverToOceanMaterial)
48       Записывает в MaterialIndex значение InWaterBodyRenderData.RiverToOceanMaterialIndex
50     Иначе
52       Записывает в MaterialIndex значение InWaterBodyRenderData.MaterialIndex
55     Записывает в NodeWaterBodyIndex значение (uint32)TransitionWaterBodyRenderData.WaterBodyIndex
56     Записывает в BaseHeight значение TransitionWaterBodyRenderData.SurfaceBaseHeight
57     Записывает в TileDebugID значение 4
61 Объявляет — const float BaseHeightTWS = BaseHeight + InTraversalDesc.PreViewTranslation.Z;
63 Объявляет — const int32 DensityIndex = FMath::Min(InDensityLevel, InTraversalDesc.DensityCount - 1);
64 Объявляет — const int32 BucketIndex = MaterialIndex * InTraversalDesc.DensityCount + DensityIndex;
66 Операция — ++Output.BucketInstanceCounts[BucketIndex]
68 Объявляет — const FVector TranslatedWorldPosition(Bounds.GetCenter() + InTraversalDesc.PreViewTranslation);
69 Объявляет — const FVector2D Scale(Bounds.GetSize());
70 Объявляет — FStagingInstanceData& StagingData = Output.StagingInstanceData[Output.StagingInstanceData.AddUninitialized()];
73 Записывает в StagingData.BucketIndex значение BucketIndex
74 Записывает в StagingData.Data[0].X значение TranslatedWorldPosition.X
75 Записывает в StagingData.Data[0].Y значение TranslatedWorldPosition.Y
76 Записывает в StagingData.Data[0].Z значение BaseHeightTWS
77 Записывает в StagingData.Data[0].W значение *(float*)&NodeWaterBodyIndex
80 Объявляет — const bool bIsLowestLOD = (InLODLevel == InTraversalDesc.LowestLOD);
83 Объявляет — const uint32 bShouldMorph = (InTraversalDesc.bLODMorphingEnabled && (DensityIndex != InTraversalDesc.DensityCount - 1)) ? 1 : 0;
85 Объявляет — const uint32 bCanMorphTwice = (DensityIndex < InTraversalDesc.DensityCount - 2) ? 1 : 0;
88 Объявляет — const uint32 BitPackedChannel = ((uint32)(InLODLevel) & 0xFF) | (bShouldMorph << 8) | (bCanMorphTwice << 9);
91 Записывает в StagingData.Data[1].X значение *(float*)&BitPackedChannel
92 Записывает в StagingData.Data[1].Y значение bIsLowestLOD ? InTraversalDesc.HeightMorph : 0.0f
93 Записывает в StagingData.Data[1].Z значение Scale.X
94 Записывает в StagingData.Data[1].W значение Scale.Y
96 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
98   Объявляет — FLinearColor HitProxyColor = InWaterBodyRenderData.HitProxy->Id.GetColor().ReinterpretAsLinear();
99   Записывает в StagingData.Data[2].X значение HitProxyColor.R
100   Записывает в StagingData.Data[2].Y значение HitProxyColor.G
101   Записывает в StagingData.Data[2].Z значение HitProxyColor.B
102   Записывает в StagingData.Data[2].W значение InWaterBodyRenderData.bWaterBodySelected ? 1.0f : 0.0f
105 Операция — ++Output.InstanceCount
107 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
109   Если (InTraversalDesc.DebugShowTile != 0)
111     Объявляет — FColor Color;
112     Если (InTraversalDesc.DebugShowTile == 1)
114       Объявляет — static FColor WaterTypeColor[] = { FColor::Red, FColor::Green, FColor::Blue, FColor::Yellow, FColor::Purple };
115       Записывает в Color значение WaterTypeColor[TileDebugID]
117     Иначе
117       Если (InTraversalDesc.DebugShowTile == 2)
119         Записывает в Color значение GColorList.GetFColorByIndex(InLODLevel + 1)
121       Иначе
121         Если (InTraversalDesc.DebugShowTile == 3)
124           Записывает в Color значение GColorList.GetFColorByIndex(DensityIndex + 1)
127     Вызывает DrawWireBox(InTraversalDesc.DebugPDI, Bounds.ExpandBy(FVector(-20.0f, -20.0f, 0.0f)), Color, InTraversalDesc.bDebugDrawIntoForeground ? SDPG_Foreground : SDPG_World)
```

<a id="sym-355207"></a>

## FWaterQuadTree::FNode::CanRender

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 132 · function

```
bool FWaterQuadTree::FNode::CanRender(int32 InDensityLevel,int32 InForceCollapseDensityLevel,const FWaterBodyRenderData & InWaterBodyRenderData) const
```

Границы Ctags · строки 132–138

```
137 Возвращает InWaterBodyRenderData.Material && IsSubtreeSameWaterBody && ((InDensityLevel > InForceCollapseDensityLevel) || HasCompleteSubtree)
```

<a id="sym-355208"></a>

## FWaterQuadTree::FNode::SelectLODRefinement

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 141 · function

```
void FWaterQuadTree::FNode::SelectLODRefinement(const FNodeData & InNodeData,int32 DensityLevel,int32 InLODLevel,const FTraversalDesc & InTraversalDesc,FTraversalOutput & Output) const
```

Границы Ctags · строки 141–178

```
143 Объявляет — const FWaterBodyRenderData& WaterBodyRenderData = InNodeData.WaterBodyRenderData[WaterBodyIndex];
144 Объявляет — const FVector CenterPosition = Bounds.GetCenter();
145 Объявляет — const FVector Extent = Bounds.GetExtent();
146 Объявляет — const FBox2D Bounds2D = FBox2D(FVector2D(Bounds.Min), FVector2D(Bounds.Max));
149 Вызывает check(InTraversalDesc.WaterInfoBounds.bIsValid)
150 Если (InTraversalDesc.Frustum.IntersectBox(CenterPosition, Extent) && Bounds2D.Intersect(InTraversalDesc.WaterInfoBounds))
153   Если (InTraversalDesc.OcclusionCullingResults && (BreadthFirstIndex < (uint32)InTraversalDesc.OcclusionCullingFarMeshOffset) && InTraversalDesc.OcclusionCullingResults->IsValidIndex(BreadthFirstIndex) && (*InTraversalDesc.OcclusionCullingResults)[BreadthFirstIndex])
158     Завершает вызов без значения
162   Если (CanRender(DensityLevel, InTraversalDesc.ForceCollapseDensityLevel, WaterBodyRenderData))
164     Вызывает AddNodeForRender(InNodeData, WaterBodyRenderData, DensityLevel, InLODLevel, InTraversalDesc, Output)
166   Иначе
169     Перебор — for (int32 ChildIndex : Children)
171       Если (ChildIndex > 0)
173         Вызывает InNodeData.Nodes[ChildIndex].SelectLODRefinement(InNodeData, DensityLevel + 1, InLODLevel, InTraversalDesc, Output)
```

<a id="sym-355209"></a>

## FWaterQuadTree::FNode::SelectLOD

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 180 · function

```
void FWaterQuadTree::FNode::SelectLOD(const FNodeData & InNodeData,int32 InLODLevel,const FTraversalDesc & InTraversalDesc,FTraversalOutput & Output) const
```

Границы Ctags · строки 180–297

```
182 Объявляет — const FWaterBodyRenderData& WaterBodyRenderData = InNodeData.WaterBodyRenderData[WaterBodyIndex];
183 Объявляет — const FVector CenterPosition = Bounds.GetCenter();
184 Объявляет — const FVector Extent = Bounds.GetExtent();
185 Объявляет — const FBox2D Bounds2D = FBox2D(FVector2D(Bounds.Min), FVector2D(Bounds.Max));
188 Вызывает check(InTraversalDesc.WaterInfoBounds.bIsValid)
189 Если (!InTraversalDesc.Frustum.IntersectBox(CenterPosition, Extent) || !Bounds2D.Intersect(InTraversalDesc.WaterInfoBounds))
192   Завершает вызов без значения
196 Если (InTraversalDesc.OcclusionCullingResults && (BreadthFirstIndex < (uint32)InTraversalDesc.OcclusionCullingFarMeshOffset) && InTraversalDesc.OcclusionCullingResults->IsValidIndex(BreadthFirstIndex) && (*InTraversalDesc.OcclusionCullingResults)[BreadthFirstIndex])
201   Завершает вызов без значения
205 Объявляет — const float ClosestDistanceToTile = FMath::Sqrt(Bounds2D.ComputeSquaredDistanceToPoint(FVector2D(InTraversalDesc.ObserverPosition)));
208 Если (ClosestDistanceToTile > GetLODDistance(InLODLevel, InTraversalDesc.LODScale))
211   Если (CanRender(0, InTraversalDesc.ForceCollapseDensityLevel, WaterBodyRenderData))
213     Вызывает AddNodeForRender(InNodeData, WaterBodyRenderData, 1, InLODLevel + 1, InTraversalDesc, Output)
215   Иначе
218     Перебор — for (int32 ChildIndex : Children)
220       Если (ChildIndex > 0)
222         Вызывает InNodeData.Nodes[ChildIndex].SelectLODRefinement(InNodeData, 2, InLODLevel + 1, InTraversalDesc, Output)
228   Завершает вызов без значения
232 Если (InLODLevel == 0)
234   Если (CanRender(0, InTraversalDesc.ForceCollapseDensityLevel, WaterBodyRenderData))
236     Вызывает AddNodeForRender(InNodeData, WaterBodyRenderData, 0, InLODLevel, InTraversalDesc, Output)
239 Иначе
242   Если (ClosestDistanceToTile > GetLODDistance(InLODLevel - 1, InTraversalDesc.LODScale) || InLODLevel == InTraversalDesc.LowestLOD)
245     Если (CanRender(0, InTraversalDesc.ForceCollapseDensityLevel, WaterBodyRenderData))
247       Вызывает AddNodeForRender(InNodeData, WaterBodyRenderData, 0, InLODLevel, InTraversalDesc, Output)
249     Иначе
252       Перебор — for (int32 ChildIndex : Children)
254         Если (ChildIndex > 0)
256           Вызывает InNodeData.Nodes[ChildIndex].SelectLODRefinement(InNodeData, 1, InLODLevel, InTraversalDesc, Output)
261   Иначе
264     Если (HasCompleteSubtree && IsSubtreeSameWaterBody)
266       Объявляет — FNode ChildNode;
267       Объявляет — const FVector HalfBoundSize(Extent.X, Extent.Y, Extent.Z*2.0f);
268       Объявляет — const FVector HalfOffsets[] = { {0.0f, 0.0f, 0.0f}, {1.0f, 0.0f, 0.0f} , {0.0f, 1.0f, 0.0f} , {1.0f, 1.0f, 0.0f} };
269       Цикл — for (int i = 0; i < 4; i++)
271         Объявляет — const FVector ChildMin = Bounds.Min + HalfBoundSize * HalfOffsets[i];
272         Объявляет — const FVector ChildMax = ChildMin + HalfBoundSize;
273         Объявляет — const FBox ChildBounds(ChildMin, ChildMax);
276         Записывает в ChildNode.HasCompleteSubtree значение 1
277         Записывает в ChildNode.IsSubtreeSameWaterBody значение 1
278         Записывает в ChildNode.TransitionWaterBodyIndex значение TransitionWaterBodyIndex
279         Записывает в ChildNode.WaterBodyIndex значение WaterBodyIndex
280         Записывает в ChildNode.Bounds значение ChildBounds
282         Вызывает ChildNode.SelectLOD(InNodeData, InLODLevel - 1, InTraversalDesc, Output)
285     Иначе
287       Перебор — for (int32 ChildIndex : Children)
289         Если (ChildIndex > 0)
291           Вызывает InNodeData.Nodes[ChildIndex].SelectLOD(InNodeData, InLODLevel - 1, InTraversalDesc, Output)
```

<a id="sym-355210"></a>

## FWaterQuadTree::FNode::AddNodes

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 299 · function

```
void FWaterQuadTree::FNode::AddNodes(FNodeData & InNodeData,const FBox & InMeshBounds,const FBox & InWaterBodyBounds,uint32 InWaterBodyIndex,int32 InLODLevel,uint32 InParentIndex)
```

Границы Ctags · строки 299–402

```
301 Объявляет — const FWaterBodyRenderData& InWaterBody = InNodeData.WaterBodyRenderData[InWaterBodyIndex];
302 Объявляет — const FWaterBodyRenderData& ThisWaterBody = InNodeData.WaterBodyRenderData[WaterBodyIndex];
304 Записывает в Bounds.Max.Z значение FMath::Max(Bounds.Max.Z, InWaterBodyBounds.Max.Z)
305 Записывает в Bounds.Min.Z значение FMath::Min(Bounds.Min.Z, InWaterBodyBounds.Min.Z)
308 Если (InWaterBody.IsRiver() && ((ThisWaterBody.IsLake() && InWaterBody.RiverToLakeMaterial) || (ThisWaterBody.IsOcean() && InWaterBody.RiverToOceanMaterial)))
311   Если ((TransitionWaterBodyIndex == 0) || (ThisWaterBody.Priority >= InNodeData.WaterBodyRenderData[TransitionWaterBodyIndex].Priority))
313     Записывает в TransitionWaterBodyIndex значение (uint16)WaterBodyIndex
316 Иначе
316   Если (ThisWaterBody.IsRiver() && ((InWaterBody.IsLake() && ThisWaterBody.RiverToLakeMaterial) || (InWaterBody.IsOcean() && ThisWaterBody.RiverToOceanMaterial)))
319     Если (TransitionWaterBodyIndex == 0 || InWaterBody.Priority >= InNodeData.WaterBodyRenderData[TransitionWaterBodyIndex].Priority)
321       Записывает в TransitionWaterBodyIndex значение (uint16)InWaterBodyIndex
326 Если (InWaterBody.Priority >= ThisWaterBody.Priority)
328   Записывает в WaterBodyIndex значение InWaterBodyIndex
331   Записывает в HasMaterial значение InNodeData.WaterBodyRenderData[WaterBodyIndex].Material != nullptr
336 Записывает в IsSubtreeSameWaterBody значение 1
337 Записывает в HasCompleteSubtree значение 1
340 Если (InLODLevel == 0)
342   Завершает вызов без значения
345 Объявляет — FVector2D HalfBoundSize = FVector2D(Bounds.GetSize()) * 0.5f;
347 Объявляет — FNode PrevChildNode = InNodeData.Nodes[0];
348 Объявляет — const FVector2D HalfOffsets[] = { {0.0f, 0.0f}, {1.0f, 0.0f} , {0.0f, 1.0f} , {1.0f, 1.0f} };
349 Цикл — for (int32 i = 0; i < 4; i++)
351   Если (Children[i] > 0)
353     Если (InNodeData.Nodes[Children[i]].Bounds.IntersectXY(InWaterBodyBounds))
355       Вызывает InNodeData.Nodes[Children[i]].AddNodes(InNodeData, InMeshBounds, InWaterBodyBounds, InWaterBodyIndex, InLODLevel - 1, Children[i])
358   Иначе
361     Объявляет — const FVector ChildMin(FVector2D(Bounds.Min) + HalfBoundSize * HalfOffsets[i], InWaterBodyBounds.Min.Z);
362     Объявляет — const FVector ChildMax(FVector2D(ChildMin) + HalfBoundSize, InWaterBodyBounds.Max.Z);
363     Объявляет — const FBox ChildBounds(ChildMin, ChildMax);
365     Если (ChildBounds.IntersectXY(InWaterBodyBounds) && ChildBounds.IntersectXY(InMeshBounds))
368       Вызывает check(InNodeData.Nodes.Num() < InNodeData.Nodes.Max())
369       Записывает в Children[i] значение InNodeData.Nodes.Emplace()
370       Записывает в InNodeData.Nodes[Children[i]].Bounds значение ChildBounds
371       Записывает в InNodeData.Nodes[Children[i]].ParentIndex значение InParentIndex
372       Вызывает InNodeData.Nodes[Children[i]].AddNodes(InNodeData, InMeshBounds, InWaterBodyBounds, InWaterBodyIndex, InLODLevel - 1, Children[i])
376   Если (Children[i] > 0)
378     Объявляет — const FNode& ChildNode = InNodeData.Nodes[Children[i]];
381     Записывает в PrevChildNode значение (PrevChildNode.ParentIndex == INVALID_PARENT ? ChildNode : PrevChildNode)
384     Если (ChildNode.IsSubtreeSameWaterBody == 0 || !ChildNode.CanMerge(PrevChildNode))
386       Записывает в IsSubtreeSameWaterBody значение 0
389     Записывает в PrevChildNode значение ChildNode
391     Если (ChildNode.HasCompleteSubtree == 0)
393       Записывает в HasCompleteSubtree значение 0
396   Иначе
399     Записывает в HasCompleteSubtree значение 0
```

<a id="sym-355211"></a>

## FWaterQuadTree::FNode::QueryBaseHeightAtLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 404 · function

```
bool FWaterQuadTree::FNode::QueryBaseHeightAtLocation(const FNodeData & InNodeData,const FVector2D & InWorldLocationXY,float & OutHeight) const
```

Границы Ctags · строки 404–438

```
409 Если (HasCompleteSubtree && IsSubtreeSameWaterBody)
412   Записывает в OutHeight значение InNodeData.WaterBodyRenderData[WaterBodyIndex].IsRiver() ? Bounds.Max.Z : InNodeData.WaterBodyRenderData[WaterBodyIndex].SurfaceBaseHeight
414   Возвращает true
417 Перебор — for (int32 ChildIndex : Children)
419   Если (ChildIndex > 0)
421     Объявляет — const FNode& ChildNode = InNodeData.Nodes[ChildIndex];
422     Объявляет — const FBox ChildBounds = ChildNode.Bounds;
425     Если ((InWorldLocationXY.X >= ChildBounds.Min.X) && (InWorldLocationXY.X < ChildBounds.Max.X) && (InWorldLocationXY.Y >= ChildBounds.Min.Y) && (InWorldLocationXY.Y < ChildBounds.Max.Y))
428       Возвращает ChildNode.QueryBaseHeightAtLocation(InNodeData, InWorldLocationXY, OutHeight)
434 Записывает в OutHeight значение InNodeData.WaterBodyRenderData[WaterBodyIndex].SurfaceBaseHeight
437 Возвращает false
```

<a id="sym-355212"></a>

## FWaterQuadTree::FNode::QueryBoundsAtLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 440 · function

```
bool FWaterQuadTree::FNode::QueryBoundsAtLocation(const FNodeData & InNodeData,const FVector2D & InWorldLocationXY,FBox & OutBounds) const
```

Границы Ctags · строки 440–464

```
442 Записывает в OutBounds значение Bounds
444 Объявляет — int32 ChildCount = 0;
445 Перебор — for (int32 ChildIndex : Children)
447   Если (ChildIndex > 0)
449     Операция — ChildCount++
450     Объявляет — const FNode& ChildNode = InNodeData.Nodes[ChildIndex];
451     Объявляет — const FBox ChildBounds = ChildNode.Bounds;
454     Если ((InWorldLocationXY.X >= ChildBounds.Min.X) && (InWorldLocationXY.X < ChildBounds.Max.X) && (InWorldLocationXY.Y >= ChildBounds.Min.Y) && (InWorldLocationXY.Y < ChildBounds.Max.Y))
457       Возвращает ChildNode.QueryBoundsAtLocation(InNodeData, InWorldLocationXY, OutBounds)
463 Возвращает ChildCount == 0
```

<a id="sym-355213"></a>

## FWaterQuadTree::InitTree

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 466 · function

```
void FWaterQuadTree::InitTree(const FBox2D & InBounds,float InTileSize,FIntPoint InExtentInTiles,bool bInIsGPUQuadTree)
```

AST · строки 466–522

```
468 Вызывает ensure(InBounds.GetArea() > 0.0f)
469 Вызывает ensure(InTileSize > 0.0f)
470 Вызывает ensure(InExtentInTiles.X > 0)
471 Вызывает ensure(InExtentInTiles.Y > 0)
473 Записывает в bIsGPUQuadTree значение bInIsGPUQuadTree
475 Вызывает FarMeshData.Clear()
478 Записывает в MaxLeafCount значение InExtentInTiles.X*InExtentInTiles.Y*4
479 Записывает в LeafSize значение InTileSize
480 Записывает в ExtentInTiles значение InExtentInTiles
484 Объявляет — const int32 MaxDim = (int32)FMath::Max(InExtentInTiles.X * 2, InExtentInTiles.Y * 2);
485 Объявляет — const float RootDim = (float)FMath::RoundUpToPowerOfTwo(MaxDim);
487 Записывает в TileRegion значение InBounds
489 Вызывает WaterBodyRasterInfos.Reset()
490 Вызывает BreadthFirstOrder.Reset()
494 Если (!bIsGPUQuadTree)
496   Вызывает NodeData.Nodes.Empty((float)(FMath::Square(RootDim) * 4) / 3.0f)
498 Иначе
500   Вызывает NodeData.Nodes.Empty(1)
504 Вызывает NodeData.WaterBodyRenderData.Empty(1)
505 Вызывает NodeData.WaterBodyRenderData.AddDefaulted()
507 Вызывает ensure(NodeData.Nodes.Num() == 0)
510 Вызывает NodeData.Nodes.Emplace()
512 Объявляет — const float RootWorldSize = RootDim * InTileSize;
514 Записывает в TreeDepth значение (int32)FMath::Log2(RootDim)
517 Записывает в NodeData.Nodes[0].Bounds значение FBox(FVector(TileRegion.Min, TNumericLimits<float>::Max()), FVector(TileRegion.Min + FVector2D(RootWorldSize, RootWorldSize), TNumericLimits<float>::Lowest()))
519 Вызывает ensure(NodeData.Nodes.Num() == 1)
521 Записывает в bIsReadOnly значение false
```

<a id="sym-355214"></a>

## FWaterQuadTree::Unlock

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 524 · function

```
void FWaterQuadTree::Unlock(bool bPruneRedundantNodes)
```

AST · строки 524–655

```
526 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Unlock)
528 Если (bPruneRedundantNodes)
530   Объявляет — auto SwapRemove = [&](int32 NodeIndex, int32 EndIndex) { if (NodeIndex != EndIndex) { // Swap to back. All the children of this node would have already been removed (or didn't exist to begin with), so don't care about those NodeData.Nodes.SwapMemory(NodeIndex, EndIndex); // Patch up the newly moved good node (parent and children) FNode& MovedNode = NodeData.Nodes[NodeIndex]; FNode& MovedNodeParent = NodeData.Nodes[MovedNode.ParentIndex]; for (int32 i = 0; i < 4; i++) { if (MovedNode.Children[i] > 0) { NodeData.Nodes[MovedNode.Children[i]].ParentIndex = NodeIndex; } if (MovedNodeParent.Children[i] == EndIndex) { MovedNodeParent.Children[i] = NodeIndex; } } } };
558   Объявляет — int32 EndIndex = NodeData.Nodes.Num() - 1;
559   Цикл — for (int NodeIndex = EndIndex; NodeIndex > 0; NodeIndex--)
561     Объявляет — FNode& ParentNode = NodeData.Nodes[NodeData.Nodes[NodeIndex].ParentIndex];
564     Если (ParentNode.HasCompleteSubtree && ParentNode.IsSubtreeSameWaterBody)
567       Вызывает FMemory::Memzero(&ParentNode.Children, sizeof(uint32) * 4)
569       Вызывает SwapRemove(NodeIndex, EndIndex)
572       Операция — EndIndex--
574     Иначе
574       Если (!NodeData.Nodes[NodeIndex].HasMaterial && NodeData.Nodes[NodeIndex].HasCompleteSubtree && NodeData.Nodes[NodeIndex].IsSubtreeSameWaterBody)
576         Цикл — for (int32 i = 0; i < 4; i++)
578           Если (ParentNode.Children[i] == NodeIndex)
580             Записывает в ParentNode.Children[i] значение 0
584         Вызывает SwapRemove(NodeIndex, EndIndex)
587         Операция — EndIndex--
591   Вызывает NodeData.Nodes.SetNum(EndIndex + 1)
596 Операция — class FQueue { public: explicit FQueue(int32 InCapacity) { Capacity = InCapacity; Queue.SetNumUninitialized(Capacity); } void Add(int32 Element) { check(NumElements < Capacity); Queue[(Front + NumElements) % Capacity] = Element; ++NumElements; } int32 Pop() { check(NumElements > 0); const int32 Result = Queue[Front]; Front = (Front + 1) % Capacity; --NumElements; return Result; } bool IsEmpty() const { return NumElements == 0; } private: TArray<int32> Queue; int32 Capacity = 0; int32 Front = 0; int32 NumElements = 0; }
629 Объявляет — FQueue Queue(FMath::Max(NodeData.Nodes.Num(), 1));
630 Объявляет — uint32 NextBreadthFirstIndex = 0;
632 Вызывает check(BreadthFirstOrder.IsEmpty())
633 Вызывает BreadthFirstOrder.Reserve(NodeData.Nodes.Num())
635 Вызывает Queue.Add(0)
637 Цикл с условием — while (!Queue.IsEmpty())
639   Объявляет — const int32 NodeIndex = Queue.Pop();
640   Объявляет — FNode& Node = NodeData.Nodes[NodeIndex];
641   Записывает в Node.BreadthFirstIndex значение NextBreadthFirstIndex++
642   Вызывает BreadthFirstOrder.Add(NodeIndex)
644   Перебор — for (uint32 ChildIndex : Node.Children)
646     Если (ChildIndex > 0 && ensure(NodeData.Nodes.IsValidIndex(ChildIndex)))
648       Вызывает Queue.Add(ChildIndex)
654 Записывает в bIsReadOnly значение true
```

<a id="sym-355215"></a>

## FWaterQuadTree::Unlock::__anon3cba2e710102

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 531 · function

```
FWaterQuadTree::Unlock::__anon3cba2e710102(int32 NodeIndex, int32 EndIndex)
```

Лямбда AST · строки 531–554

```
530 Захват лямбды — [&]
532 Если (NodeIndex != EndIndex)
535   Вызывает NodeData.Nodes.SwapMemory(NodeIndex, EndIndex)
538   Объявляет — FNode& MovedNode = NodeData.Nodes[NodeIndex];
539   Объявляет — FNode& MovedNodeParent = NodeData.Nodes[MovedNode.ParentIndex];
541   Цикл — for (int32 i = 0; i < 4; i++)
543     Если (MovedNode.Children[i] > 0)
545       Записывает в NodeData.Nodes[MovedNode.Children[i]].ParentIndex значение NodeIndex
548     Если (MovedNodeParent.Children[i] == EndIndex)
550       Записывает в MovedNodeParent.Children[i] значение NodeIndex
```

<a id="sym-355216"></a>

## FWaterQuadTree::Unlock::FQueue::FQueue

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 599 · function

```
FWaterQuadTree::Unlock::FQueue::FQueue(int32 InCapacity)
```

AST · строки 599–603

```
601 Записывает в Capacity значение InCapacity
602 Вызывает Queue.SetNumUninitialized(Capacity)
```

<a id="sym-355217"></a>

## FWaterQuadTree::Unlock::FQueue::Add

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 605 · function

```
void FWaterQuadTree::Unlock::FQueue::Add(int32 Element)
```

AST · строки 605–610

```
607 Вызывает check(NumElements < Capacity)
608 Записывает в Queue[(Front + NumElements) % Capacity] значение Element
609 Операция — ++NumElements
```

<a id="sym-355218"></a>

## FWaterQuadTree::Unlock::FQueue::Pop

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 612 · function

```
int32 FWaterQuadTree::Unlock::FQueue::Pop()
```

AST · строки 612–619

```
614 Вызывает check(NumElements > 0)
615 Объявляет — const int32 Result = Queue[Front];
616 Записывает в Front значение (Front + 1) % Capacity
617 Операция — --NumElements
618 Возвращает Result
```

<a id="sym-355219"></a>

## FWaterQuadTree::Unlock::FQueue::IsEmpty

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 621 · function

```
bool FWaterQuadTree::Unlock::FQueue::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumElements и правого операнда 0.

AST · строки 621–621

```
621 Возвращает NumElements == 0
```

<a id="sym-355220"></a>

## FWaterQuadTree::AddWaterTilesInsideBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 657 · function

```
void FWaterQuadTree::AddWaterTilesInsideBounds(const FBox & InBounds,uint32 InWaterBodyIndex)
```

AST · строки 657–662

```
659 Вызывает check(!bIsReadOnly)
660 Вызывает check(!bIsGPUQuadTree)
661 Вызывает NodeData.Nodes[0].AddNodes(NodeData, FBox(FVector(TileRegion.Min, 0.0f), FVector(TileRegion.Max, 0.0f)), InBounds, InWaterBodyIndex, TreeDepth, 0)
```

<a id="sym-355221"></a>

## FWaterQuadTree::AddOcean

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 664 · function

```
void FWaterQuadTree::AddOcean(const TArray<FVector2D> & InPoly,const FBox & InOceanBounds,uint32 InWaterBodyIndex)
```

AST · строки 664–670

```
666 Вызывает check(!bIsReadOnly)
667 Вызывает check(!bIsGPUQuadTree)
668 Объявляет — const FBox2D OceanBounds(FVector2D(InOceanBounds.Min), FVector2D(InOceanBounds.Max));
669 Вызывает AddOceanRecursive(InPoly, OceanBounds, FVector2D(InOceanBounds.Min.Z, InOceanBounds.Max.Z), true, TreeDepth * 2, InWaterBodyIndex)
```

<a id="sym-355222"></a>

## FWaterQuadTree::AddLake

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 672 · function

```
void FWaterQuadTree::AddLake(const TArray<FVector2D> & InPoly,const FBox & InLakeBounds,uint32 InWaterBodyIndex)
```

AST · строки 672–678

```
674 Вызывает check(!bIsReadOnly)
675 Вызывает check(!bIsGPUQuadTree)
676 Объявляет — const FBox2D LakeBounds(FVector2D(NodeData.Nodes[0].Bounds.Min), FVector2D(NodeData.Nodes[0].Bounds.Max));
677 Вызывает AddLakeRecursive(InPoly, LakeBounds, FVector2D(InLakeBounds.Min.Z, InLakeBounds.Max.Z), true, TreeDepth * 2, InWaterBodyIndex)
```

<a id="sym-355223"></a>

## FWaterQuadTree::AddFarMesh

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 680 · function

```
void FWaterQuadTree::AddFarMesh(FMaterialRenderProxy * InFarMeshMaterial,const FBox2D & InInnerRegion,double InFarDistanceMeshExtent,double InFarDistanceMeshHeight)
```

AST · строки 680–723

```
683 Вызывает ensure(!bIsReadOnly)
684 Вызывает ensure(InFarMeshMaterial)
687 Если (InFarMeshMaterial == nullptr || InFarDistanceMeshExtent <= 0.0)
689   Завершает вызов без значения
697 Вызывает FarMeshData.InstanceData.SetNum(8)
698 Записывает в FarMeshData.Material значение InFarMeshMaterial
702 Объявляет — const FVector FarMeshWorldCenter = FVector(InInnerRegion.GetCenter(), InFarDistanceMeshHeight);
704 Объявляет — const FVector FarMeshTotalExtent = FVector(InInnerRegion.GetExtent() + InFarDistanceMeshExtent, 1.0);
705 Записывает в FarMeshData.FarMeshBounds значение FBox(FarMeshWorldCenter - FarMeshTotalExtent, FarMeshWorldCenter + FarMeshTotalExtent)
708 Объявляет — const FVector2D WaterCenter = InInnerRegion.GetCenter();
709 Объявляет — const FVector2D WaterExtents = InInnerRegion.GetExtent();
710 Объявляет — const FVector2D WaterSize = InInnerRegion.GetSize();
711 Объявляет — const FVector2D TileOffets[] = { {-1.0, 1.0}, {0.0, 1.0}, {1.0, 1.0}, {1.0, 0.0}, {1.0, -1.0}, {0.0, -1.0}, {-1.0, -1.0}, {-1.0, 0.0} };
713 Цикл — for (int32 i = 0; i < 8; i++)
715   Объявляет — const FVector2D TilePos = WaterCenter + TileOffets[i] * (WaterExtents + 0.5 * InFarDistanceMeshExtent);
716   Объявляет — FVector2D TileScale;
717   Записывает в TileScale.X значение (TileOffets[i].X == 0.0) ? WaterSize.X : InFarDistanceMeshExtent
718   Записывает в TileScale.Y значение (TileOffets[i].Y == 0.0) ? WaterSize.Y : InFarDistanceMeshExtent
720   Записывает в FarMeshData.InstanceData[i].WorldPosition значение FVector(TilePos, InFarDistanceMeshHeight)
721   Записывает в FarMeshData.InstanceData[i].Scale значение FVector2f(TileScale)
```

<a id="sym-355224"></a>

## FWaterQuadTree::BuildMaterialIndices

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 725 · function

```
void FWaterQuadTree::BuildMaterialIndices()
```

AST · строки 725–762

```
727 Объявляет — int32 NextIdx = 0;
728 Объявляет — TMap<FMaterialRenderProxy*, int32> MatToIdxMap;
730 Объявляет — auto GetMatIdx = [&NextIdx, &MatToIdxMap](FMaterialRenderProxy* MaterialRenderProxy) { if (!MaterialRenderProxy) { return (int32)INDEX_NONE; } const int32* Found = MatToIdxMap.Find(MaterialRenderProxy); if (!Found) { Found = &MatToIdxMap.Add(MaterialRenderProxy, NextIdx++); } return *Found; };
744 Цикл — for (int32 Idx = 0; Idx < NodeData.WaterBodyRenderData.Num(); ++Idx)
746   Объявляет — FWaterBodyRenderData& Data = NodeData.WaterBodyRenderData[Idx];
747   Записывает в Data.MaterialIndex значение GetMatIdx(Data.Material)
748   Записывает в Data.RiverToLakeMaterialIndex значение GetMatIdx(Data.RiverToLakeMaterial)
749   Записывает в Data.RiverToOceanMaterialIndex значение GetMatIdx(Data.RiverToOceanMaterial)
753 Записывает в FarMeshData.MaterialIndex значение GetMatIdx(FarMeshData.Material)
755 Вызывает WaterMaterials.Empty(MatToIdxMap.Num())
756 Вызывает WaterMaterials.AddUninitialized(MatToIdxMap.Num())
758 Цикл — for (TMap<FMaterialRenderProxy*, int32>::TConstIterator It(MatToIdxMap); It; ++It)
760   Записывает в WaterMaterials[It->Value] значение It->Key
```

<a id="sym-355225"></a>

## FWaterQuadTree::BuildMaterialIndices::__anon3cba2e710202

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 731 · function

```
FWaterQuadTree::BuildMaterialIndices::__anon3cba2e710202(FMaterialRenderProxy* MaterialRenderProxy)
```

Лямбда AST · строки 731–742

```
730 Захват лямбды — [&NextIdx, &MatToIdxMap]
732 Если (!MaterialRenderProxy)
734   Возвращает (int32)INDEX_NONE
736 Объявляет — const int32* Found = MatToIdxMap.Find(MaterialRenderProxy);
737 Если (!Found)
739   Записывает в Found значение &MatToIdxMap.Add(MaterialRenderProxy, NextIdx++)
741 Возвращает *Found
```

<a id="sym-355226"></a>

## FWaterQuadTree::BuildWaterTileInstanceData

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 764 · function

```
void FWaterQuadTree::BuildWaterTileInstanceData(const FTraversalDesc & InTraversalDesc,FTraversalOutput & Output) const
```

AST · строки 764–824

```
766 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildWaterTileInstanceData)
767 Вызывает check(bIsReadOnly)
769 Если (!bIsGPUQuadTree)
771   Вызывает NodeData.Nodes[0].SelectLOD(NodeData, TreeDepth, InTraversalDesc, Output)
775 Если (FarMeshData.InstanceData.Num() > 0 && FarMeshData.MaterialIndex != INDEX_NONE)
777   Объявляет — const int32 FarMeshTileCount = FarMeshData.InstanceData.Num();
778   Вызывает ensure(FarMeshTileCount == 8)
781   Объявляет — const int32 BucketIndex = FarMeshData.MaterialIndex * InTraversalDesc.DensityCount + (InTraversalDesc.DensityCount - 1);
783   Цикл — for (int32 i = 0; i < FarMeshTileCount; i++)
786     Если (!InTraversalDesc.Frustum.IntersectBox(FarMeshData.InstanceData[i].WorldPosition, FVector(FarMeshData.InstanceData[i].Scale.X * 0.5, FarMeshData.InstanceData[i].Scale.Y * 0.5, 1.0)))
788       Переходит к следующей итерации — continue;
792     Если (InTraversalDesc.OcclusionCullingResults && InTraversalDesc.OcclusionCullingResults->IsValidIndex(InTraversalDesc.OcclusionCullingFarMeshOffset + i) && (*InTraversalDesc.OcclusionCullingResults)[InTraversalDesc.OcclusionCullingFarMeshOffset + i])
796       Переходит к следующей итерации — continue;
799     Операция — ++Output.BucketInstanceCounts[BucketIndex]
800     Операция — ++Output.InstanceCount
804     Объявляет — const FVector TranslatedWorldPosition(FarMeshData.InstanceData[i].WorldPosition + InTraversalDesc.PreViewTranslation);
806     Объявляет — FStagingInstanceData& StagingInstanceData = Output.StagingInstanceData[Output.StagingInstanceData.AddUninitialized()];
807     Записывает в StagingInstanceData.BucketIndex значение BucketIndex
808     Записывает в StagingInstanceData.Data[0] значение FVector4f(FVector4(TranslatedWorldPosition, 0.0))
809     Записывает в StagingInstanceData.Data[1] значение FVector4f(FVector2f::ZeroVector, FarMeshData.InstanceData[i].Scale)
810     Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
811       Записывает в StagingInstanceData.Data[2] значение FHitProxyId::InvisibleHitProxyId.GetColor().ReinterpretAsLinear()
814     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
816       Если (InTraversalDesc.DebugShowTile != 0)
818         Объявляет — const FBox DebugBounds = FBox(FarMeshData.InstanceData[i].WorldPosition - FVector(FarMeshData.InstanceData[i].Scale.X * 0.5, FarMeshData.InstanceData[i].Scale.Y * 0.5, 1.0), FarMeshData.InstanceData[i].WorldPosition + FVector(FarMeshData.InstanceData[i].Scale.X * 0.5, FarMeshData.InstanceData[i].Scale.Y * 0.5, 1.0));
819         Вызывает DrawWireBox(InTraversalDesc.DebugPDI, DebugBounds.ExpandBy(FVector(-20.0f, -20.0f, 0.0f)), FColor::Orange, InTraversalDesc.bDebugDrawIntoForeground ? SDPG_Foreground : SDPG_World)
```

<a id="sym-355227"></a>

## FWaterQuadTree::QueryInterpolatedTileBaseHeightAtLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 826 · function

```
bool FWaterQuadTree::QueryInterpolatedTileBaseHeightAtLocation(const FVector2D & InWorldLocationXY,float & OutHeight) const
```

AST · строки 826–861

```
828 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaterQuadTree::QueryInterpolatedTileBaseHeightAtLocation)
832 Объявляет — const FVector2D SampleGridWorldPosition(GetTileRegion().Min - FVector2D(GetLeafSize() * 0.5f));
833 Объявляет — const FVector2D CornerSampleGridPosition(InWorldLocationXY - SampleGridWorldPosition);
834 Объявляет — const FVector2D NormalizedGridPosition(CornerSampleGridPosition / GetLeafSize());
835 Объявляет — const FVector2D CornerSampleWorldPosition00 = FVector2D(FMath::Floor(NormalizedGridPosition.X), FMath::Floor(NormalizedGridPosition.Y)) * GetLeafSize() + SampleGridWorldPosition;
838 Объявляет — FVector2D CornerSampleWorldPositions[] = { CornerSampleWorldPosition00 + FVector2D(0.0f, 0.0f), CornerSampleWorldPosition00 + FVector2D(GetLeafSize(), 0.0f), CornerSampleWorldPosition00 + FVector2D(0.0f, GetLeafSize()), CornerSampleWorldPosition00 + FVector2D(GetLeafSize(), GetLeafSize()) };
847 Объявляет — float HeightSamples[4] = {0.0f, 0.0f, 0.0f, 0.0f};
848 Объявляет — int32 NumValidSamples = 0;
849 Цикл — for(int32 i = 0; i < 4; i++)
851   Если (QueryTileBaseHeightAtLocation(CornerSampleWorldPositions[i], HeightSamples[i]))
853     Операция — NumValidSamples++
858 Записывает в OutHeight значение FMath::BiLerp(HeightSamples[0], HeightSamples[1], HeightSamples[2], HeightSamples[3], FMath::Frac(NormalizedGridPosition.X), FMath::Frac(NormalizedGridPosition.Y))
860 Возвращает NumValidSamples == 4
```

<a id="sym-355228"></a>

## FWaterQuadTree::QueryTileBaseHeightAtLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 863 · function

```
bool FWaterQuadTree::QueryTileBaseHeightAtLocation(const FVector2D & InWorldLocationXY,float & OutWorldHeight) const
```

AST · строки 863–874

```
865 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaterQuadTree::QueryTileBaseHeightAtLocation)
866 Если (GetNodeCount() > 0)
868   Вызывает check(bIsReadOnly)
869   Возвращает NodeData.Nodes[0].QueryBaseHeightAtLocation(NodeData, InWorldLocationXY, OutWorldHeight)
872 Записывает в OutWorldHeight значение 0.0f
873 Возвращает false
```

<a id="sym-355229"></a>

## FWaterQuadTree::QueryTileBoundsAtLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 876 · function

```
bool FWaterQuadTree::QueryTileBoundsAtLocation(const FVector2D & InWorldLocationXY,FBox & OutWorldBounds) const
```

AST · строки 876–887

```
878 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaterQuadTree::QueryTileBoundsAtLocation)
879 Если (GetNodeCount() > 0)
881   Вызывает check(bIsReadOnly)
882   Возвращает NodeData.Nodes[0].QueryBoundsAtLocation(NodeData, InWorldLocationXY, OutWorldBounds)
885 Записывает в OutWorldBounds значение FBox(ForceInit)
886 Возвращает false
```

<a id="sym-355230"></a>

## FWaterQuadTree::GatherHitProxies

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 890 · function

```
void FWaterQuadTree::GatherHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies) const
```

AST · строки 890–896

```
892 Перебор — for(const FWaterBodyRenderData& WaterBodyRenderData : NodeData.WaterBodyRenderData)
894   Вызывает OutHitProxies.Add(WaterBodyRenderData.HitProxy)
```

<a id="sym-355231"></a>

## FWaterQuadTree::ComputeNodeBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 899 · function

```
TArray<FBoxSphereBounds> FWaterQuadTree::ComputeNodeBounds(int32 MaxNumBounds,float OcclusionCullExpandBoundsAmountXY,bool bIncludeFarMeshTiles,int32 * OutFarMeshOffset) const
```

AST · строки 899–932

```
901 Объявляет — const int32 NumNodes = NodeData.Nodes.Num();
902 Объявляет — const int32 ClampedNumNodes = (MaxNumBounds > 0) ? FMath::Min(MaxNumBounds, NumNodes) : NumNodes;
903 Объявляет — const int32 NumFarMeshTiles = FarMeshData.InstanceData.Num();
904 Объявляет — const int32 NumToReserve = ClampedNumNodes + (bIncludeFarMeshTiles ? NumFarMeshTiles : 0);
906 Объявляет — TArray<FBoxSphereBounds> Result;
907 Вызывает Result.Reserve(NumToReserve)
910 Цикл — for (int32 i = 0; i < ClampedNumNodes; ++i)
913   Объявляет — const FBox Bounds = NodeData.Nodes[BreadthFirstOrder[i]].Bounds;
914   Вызывает Result.Add(Bounds.ExpandBy(FVector(OcclusionCullExpandBoundsAmountXY, OcclusionCullExpandBoundsAmountXY, 0.0)))
917 Записывает в *OutFarMeshOffset значение Result.Num()
920 Если (bIncludeFarMeshTiles)
922   Цикл — for (int32 i = 0; i < NumFarMeshTiles; ++i)
924     Объявляет — const FFarMeshData::FFarMeshInstanceData& InstanceData = FarMeshData.InstanceData[i];
925     Объявляет — const FVector Extent = FVector(InstanceData.Scale.X * 0.5, InstanceData.Scale.Y * 0.5, 1.0);
926     Объявляет — const FBox Bounds = FBox(InstanceData.WorldPosition - Extent, InstanceData.WorldPosition + Extent).ExpandBy(FVector(OcclusionCullExpandBoundsAmountXY, OcclusionCullExpandBoundsAmountXY, 0.0));
927     Вызывает Result.Add(Bounds)
931 Возвращает Result
```

<a id="sym-355232"></a>

## SplitPolyWithLine

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 935 · function

```
void SplitPolyWithLine(const TArray<FVector2D> & InPoly,const FVector2D & LinePoint,const FVector2D & LineNormal,TArray<FVector2D> & OutPoly0,TArray<FVector2D> & OutPoly1)
```

AST · строки 935–978

```
938 Объявляет — FVector2D Normal2D = LineNormal;
939 Объявляет — FVector2D Base2D = LinePoint;
941 Объявляет — int32 NumPVerts = InPoly.Num();
944 Объявляет — TArray<double> PlaneDist;
945 Вызывает PlaneDist.AddZeroed(NumPVerts)
946 Цикл — for (int32 i = 0; i < NumPVerts; i++)
948   Объявляет — const FVector2D PointDiff = InPoly[i] - LinePoint;
949   Записывает в PlaneDist[i] значение LineNormal.X > 0.0 ? PointDiff.X : PointDiff.Y
952 Цикл — for (int32 ThisVert = 0; ThisVert < NumPVerts; ThisVert++)
955   Если (PlaneDist[ThisVert] > 0.0)
957     Вызывает OutPoly0.Add(InPoly[ThisVert])
959   Иначе
961     Вызывает OutPoly1.Add(InPoly[ThisVert])
965   Объявляет — int32 NextVert = (ThisVert + 1) % NumPVerts;
967   Если (PlaneDist[ThisVert] * PlaneDist[NextVert] < 0.0)
970     Объявляет — double Alpha = -PlaneDist[ThisVert] / (PlaneDist[NextVert] - PlaneDist[ThisVert]);
971     Объявляет — FVector2D NewVertPos = FMath::Lerp(InPoly[ThisVert], InPoly[NextVert], Alpha);
974     Вызывает OutPoly0.Add(NewVertPos)
975     Вызывает OutPoly1.Add(NewVertPos)
```

<a id="sym-355233"></a>

## CalcPoly2DArea

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 980 · function

```
double CalcPoly2DArea(const TArray<FVector2D> & InPoly)
```

AST · строки 980–990

```
982 Объявляет — double ResultArea = 0.0;
983 Цикл — for (int i = 0, j = InPoly.Num() - 1; i < InPoly.Num(); j = i++)
985   Объявляет — const FVector2D& Vert0 = InPoly[i];
986   Объявляет — const FVector2D& Vert1 = InPoly[j];
987   Обновляет ResultArea операцией += с Vert1.X * Vert0.Y - Vert0.X * Vert1.Y
989 Возвращает ResultArea * 0.5
```

<a id="sym-355234"></a>

## FWaterQuadTree::AddOceanRecursive

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 992 · function

```
void FWaterQuadTree::AddOceanRecursive(const TArray<FVector2D> & InPoly,const FBox2D & InBox,const FVector2D & InZBounds,bool HSplit,int32 InDepth,uint32 InWaterBodyIndex)
```

AST · строки 992–1051

```
995 Объявляет — const double BoxArea = InBox.GetArea();
996 Объявляет — const double AreaEpsilon = BoxArea * 0.0001;
997 Объявляет — const FVector2D LeafSizeShrink(LeafSize * 0.25, LeafSize * 0.25);
1000 Если (InDepth == 0)
1003   Если (CalcPoly2DArea(InPoly) < (BoxArea - AreaEpsilon))
1005     Объявляет — FBox TileBounds(FVector(InBox.Min + LeafSizeShrink, InZBounds.X), FVector(InBox.Max - LeafSizeShrink, InZBounds.Y));
1006     Вызывает AddWaterTilesInsideBounds(TileBounds, InWaterBodyIndex)
1009   Завершает вызов без значения
1013 Объявляет — TArray<FVector2D> Poly0;
1014 Объявляет — TArray<FVector2D> Poly1;
1017 Объявляет — const FVector2D LinePoint = InBox.GetCenter();
1020 Объявляет — const FVector2D LineNormal = HSplit ? FVector2D(0.0f, 1.0f) : FVector2D(1.0f, 0.0f);
1023 Вызывает SplitPolyWithLine(InPoly, LinePoint, LineNormal, Poly0, Poly1)
1027 Объявляет — const FBox2D HalfBox0(InBox.Min + InBox.GetExtent() * LineNormal, InBox.Max);
1028 Если (CalcPoly2DArea(Poly0) > AreaEpsilon)
1030   Вызывает AddOceanRecursive(Poly0, HalfBox0, InZBounds, !HSplit, InDepth - 1, InWaterBodyIndex)
1032 Иначе
1035   Объявляет — FBox TileBounds(FVector(HalfBox0.Min + LeafSizeShrink, InZBounds.X), FVector(HalfBox0.Max - LeafSizeShrink, InZBounds.Y));
1036   Вызывает AddWaterTilesInsideBounds(TileBounds, InWaterBodyIndex)
1040 Объявляет — const FBox2D HalfBox1(InBox.Min, InBox.Max - InBox.GetExtent() * LineNormal);
1041 Если (CalcPoly2DArea(Poly1) > AreaEpsilon)
1043   Вызывает AddOceanRecursive(Poly1, HalfBox1, InZBounds, !HSplit, InDepth - 1, InWaterBodyIndex)
1045 Иначе
1048   Объявляет — FBox TileBounds(FVector(HalfBox1.Min + LeafSizeShrink, InZBounds.X), FVector(HalfBox1.Max - LeafSizeShrink, InZBounds.Y));
1049   Вызывает AddWaterTilesInsideBounds(TileBounds, InWaterBodyIndex)
```

<a id="sym-355235"></a>

## FWaterQuadTree::AddLakeRecursive

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTree.cpp, строка 1053 · function

```
void FWaterQuadTree::AddLakeRecursive(const TArray<FVector2D> & InPoly,const FBox2D & InBox,const FVector2D & InZBounds,bool HSplit,int32 InDepth,uint32 InWaterBodyIndex)
```

AST · строки 1053–1112

```
1056 Объявляет — const double BoxArea = InBox.GetArea();
1057 Объявляет — const double AreaEpsilon = BoxArea * 0.0001;
1058 Объявляет — const FVector2D LeafSizeShrink(LeafSize * 0.01, LeafSize * 0.01);
1061 Если (InDepth == 0)
1064   Если (CalcPoly2DArea(InPoly) > 0)
1066     Объявляет — FBox TileBounds(FVector(InBox.Min + LeafSizeShrink, InZBounds.X), FVector(InBox.Max - LeafSizeShrink, InZBounds.Y));
1067     Вызывает AddWaterTilesInsideBounds(TileBounds, InWaterBodyIndex)
1070   Завершает вызов без значения
1074 Объявляет — TArray<FVector2D> Poly0;
1075 Объявляет — TArray<FVector2D> Poly1;
1078 Объявляет — const FVector2D LinePoint = InBox.GetCenter();
1081 Объявляет — const FVector2D LineNormal = HSplit ? FVector2D(0.0f, 1.0f) : FVector2D(1.0f, 0.0f);
1084 Вызывает SplitPolyWithLine(InPoly, LinePoint, LineNormal, Poly0, Poly1)
1088 Объявляет — const FBox2D HalfBox0(InBox.Min + InBox.GetExtent() * LineNormal, InBox.Max);
1089 Если (CalcPoly2DArea(Poly0) > (BoxArea * 0.5 - AreaEpsilon))
1092   Объявляет — FBox TileBounds(FVector(HalfBox0.Min + LeafSizeShrink, InZBounds.X), FVector(HalfBox0.Max - LeafSizeShrink, InZBounds.Y));
1093   Вызывает AddWaterTilesInsideBounds(TileBounds, InWaterBodyIndex)
1095 Иначе
1095   Если (CalcPoly2DArea(Poly0) > 0)
1097     Вызывает AddLakeRecursive(Poly0, HalfBox0, InZBounds, !HSplit, InDepth - 1, InWaterBodyIndex)
1101 Объявляет — const FBox2D HalfBox1(InBox.Min, InBox.Max - InBox.GetExtent() * LineNormal);
1102 Если (CalcPoly2DArea(Poly1) > (BoxArea * 0.5 - AreaEpsilon))
1105   Объявляет — FBox TileBounds(FVector(HalfBox1.Min + LeafSizeShrink, InZBounds.X), FVector(HalfBox1.Max - LeafSizeShrink, InZBounds.Y));
1106   Вызывает AddWaterTilesInsideBounds(TileBounds, InWaterBodyIndex)
1108 Иначе
1108   Если (CalcPoly2DArea(Poly1) > 0)
1110     Вызывает AddLakeRecursive(Poly1, HalfBox1, InZBounds, !HSplit, InDepth - 1, InWaterBodyIndex)
```

<a id="sym-355236"></a>

## FWaterQuadTreeBuilder::Init

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeBuilder.cpp, строка 11 · function

```
void FWaterQuadTreeBuilder::Init(const FBox2D & InWaterZoneBounds2D,const FIntPoint & InExtentInTiles,float InTileSize,const UMaterialInterface * InFarDistanceMaterial,float InFarDistanceMeshExtent,double InDefaultFarDistanceMeshHeight,bool bInUseFarMeshWithoutOcean,bool bInIsGPUQuadTree)
```

AST · строки 11–26

```
13 Вызывает WaterBodies.Reset()
14 Записывает в WaterZoneBounds2D значение InWaterZoneBounds2D
15 Записывает в ExtentInTiles значение InExtentInTiles
16 Записывает в TileSize значение InTileSize
17 Записывает в FarDistanceMaterial значение InFarDistanceMaterial
18 Записывает в FarDistanceMeshExtent значение InFarDistanceMeshExtent
19 Записывает в DefaultFarDistanceMeshHeight значение InDefaultFarDistanceMeshHeight
20 Записывает в bUseFarMeshWithoutOcean значение bInUseFarMeshWithoutOcean
21 Записывает в bIsGPUQuadTree значение bInIsGPUQuadTree
23 Объявляет — const int32 MaxDim = (int32)FMath::Max(InExtentInTiles.X * 2, InExtentInTiles.Y * 2);
24 Объявляет — const float RootDim = (float)FMath::RoundUpToPowerOfTwo(MaxDim);
25 Записывает в TreeDepth значение (int32)FMath::Log2(RootDim)
```

<a id="sym-355237"></a>

## FWaterQuadTreeBuilder::AddWaterBody

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeBuilder.cpp, строка 28 · function

```
void FWaterQuadTreeBuilder::AddWaterBody(const FWaterBody & WaterBody)
```

Передаёт управление WaterBodies.Add с аргументами WaterBody. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает WaterBodies.Add(WaterBody)
```

<a id="sym-355238"></a>

## FWaterQuadTreeBuilder::BuildWaterQuadTree

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeBuilder.cpp, строка 33 · function

```
bool FWaterQuadTreeBuilder::BuildWaterQuadTree(FWaterQuadTree & WaterQuadTree,const FVector2D & GridPosition) const
```

AST · строки 33–191

```
35 Объявляет — const FVector2D WorldExtent = FVector2D(TileSize * ExtentInTiles.X, TileSize * ExtentInTiles.Y);
36 Объявляет — const FBox2D WaterWorldBox = FBox2D(-WorldExtent + GridPosition, WorldExtent + GridPosition);
39 Если (!(WaterWorldBox.GetArea() > 0.f))
41   Возвращает false
45 Вызывает WaterQuadTree.InitTree(WaterWorldBox, TileSize, ExtentInTiles, bIsGPUQuadTree)
48 Объявляет — double FarMeshHeight = DefaultFarDistanceMeshHeight;
50 Объявляет — bool bHasOcean = false;
53 Объявляет — constexpr int32 MinWaterBodyPriority = -8192;
54 Объявляет — constexpr int32 MaxWaterBodyPriority = 8191;
55 Объявляет — constexpr int32 GPUQuadTreeMaxNumPriorities = 8;
60 Объявляет — TArray<int16> SortedPriorities;
61 Если (bIsGPUQuadTree)
63   Перебор — for (const FWaterBody& WaterBody : WaterBodies)
66     Объявляет — const FBox WaterBodyBounds = WaterBody.Bounds.GetBox();
67     Если (!WaterBodyBounds.IntersectXY(FBox(FVector(WaterWorldBox.Min, 0.0), FVector(WaterWorldBox.Max, 0.0))))
69       Переходит к следующей итерации — continue;
72     Объявляет — const int16 Priority = static_cast<int16>(FMath::Clamp(WaterBody.OverlapMaterialPriority, MinWaterBodyPriority, MaxWaterBodyPriority));
73     Вызывает SortedPriorities.AddUnique(Priority)
76   Вызывает SortedPriorities.Sort()
78   Если (SortedPriorities.Num() > GPUQuadTreeMaxNumPriorities)
80     Вызывает UE_LOGF(LogWater, Warning, "WaterZone has more unique water body priorities (%i) than can be supported with GPU driven water quadtree rendering (%i)!", SortedPriorities.Num(), GPUQuadTreeMaxNumPriorities)
84 Перебор — for (const FWaterBody& WaterBody : WaterBodies)
87   Объявляет — const FBox WaterBodyBounds = WaterBody.Bounds.GetBox();
88   Если (!WaterBodyBounds.IntersectXY(FBox(FVector(WaterWorldBox.Min, 0.0), FVector(WaterWorldBox.Max, 0.0))))
90     Переходит к следующей итерации — continue;
93   Объявляет — FWaterBodyRenderData RenderData;
94   Записывает в RenderData.Material значение WaterBody.Material ? WaterBody.Material->GetRenderProxy() : nullptr
95   Записывает в RenderData.RiverToLakeMaterial значение WaterBody.RiverToLakeMaterial ? WaterBody.RiverToLakeMaterial->GetRenderProxy() : nullptr
96   Записывает в RenderData.RiverToOceanMaterial значение WaterBody.RiverToOceanMaterial ? WaterBody.RiverToOceanMaterial->GetRenderProxy() : nullptr
97   Записывает в RenderData.Priority значение static_cast<int16>(FMath::Clamp(WaterBody.OverlapMaterialPriority, MinWaterBodyPriority, MaxWaterBodyPriority))
98   Записывает в RenderData.WaterBodyIndex значение static_cast<int16>(WaterBody.WaterBodyIndex)
99   Записывает в RenderData.SurfaceBaseHeight значение WaterBody.SurfaceBaseHeight
100   Записывает в RenderData.MaxWaveHeight значение WaterBody.MaxWaveHeight
101   Записывает в RenderData.BoundsMinZ значение WaterBody.Bounds.GetBox().Min.Z
102   Записывает в RenderData.BoundsMaxZ значение WaterBody.Bounds.GetBox().Max.Z
103   Записывает в RenderData.WaterBodyType значение static_cast<int8>(WaterBody.Type)
104   Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
105     Записывает в RenderData.HitProxy значение WaterBody.HitProxy
106     Записывает в RenderData.bWaterBodySelected значение WaterBody.bWaterBodySelected
109   Если (RenderData.RiverToLakeMaterial || RenderData.RiverToOceanMaterial)
112     Обновляет RenderData.Priority операцией += с (MaxWaterBodyPriority - MinWaterBodyPriority) + 1
115   Объявляет — const uint32 WaterBodyRenderDataIndex = WaterQuadTree.AddWaterBodyRenderData(RenderData);
117   Если (bIsGPUQuadTree)
120     Объявляет — const int16 ClampedPriority = static_cast<int16>(FMath::Clamp(WaterBody.OverlapMaterialPriority, MinWaterBodyPriority, MaxWaterBodyPriority));
122     Объявляет — FWaterBodyQuadTreeRasterInfo RasterInfo;
123     Записывает в RasterInfo.LocalToWorld значение WaterBody.LocalToWorld
124     Записывает в RasterInfo.RenderData значение WaterBody.StaticMeshRenderData
125     Записывает в RasterInfo.WaterBodyRenderDataIndex значение WaterBodyRenderDataIndex
126     Записывает в RasterInfo.Priority значение FMath::Clamp(SortedPriorities.IndexOfByKey(ClampedPriority), 0, GPUQuadTreeMaxNumPriorities - 1)
127     Записывает в RasterInfo.bIsRiver значение WaterBody.Type == EWaterBodyType::River
129     Вызывает WaterQuadTree.AddWaterBodyRasterInfo(RasterInfo)
131     Если (WaterBody.Type == EWaterBodyType::Ocean)
134       Записывает в FarMeshHeight значение RenderData.SurfaceBaseHeight - RenderData.MaxWaveHeight
135       Записывает в bHasOcean значение true
138   Иначе
140     Выбор ветви — switch (WaterBody.Type)
142       Ветка EWaterBodyType::River
144         Перебор — for (const FBox& Box : WaterBody.RiverBoxes)
146           Вызывает WaterQuadTree.AddWaterTilesInsideBounds(Box, WaterBodyRenderDataIndex)
148         Выходит из ближайшего цикла или switch — break;
150       Ветка EWaterBodyType::Lake
152         Перебор — for (const TArray<FVector2D>& Polygon : WaterBody.PolygonBatches)
154           Вызывает WaterQuadTree.AddLake(Polygon, WaterBody.PolygonBounds, WaterBodyRenderDataIndex)
156         Выходит из ближайшего цикла или switch — break;
158       Ветка EWaterBodyType::Ocean
160         Вызывает check(WaterBody.PolygonBatches.Num() == 1)
161         Вызывает WaterQuadTree.AddOcean(WaterBody.PolygonBatches[0], WaterBody.PolygonBounds, WaterBodyRenderDataIndex)
164         Записывает в FarMeshHeight значение RenderData.SurfaceBaseHeight - WaterBody.MaxWaveHeight
165         Записывает в bHasOcean значение true
167         Выходит из ближайшего цикла или switch — break;
169       Ветка EWaterBodyType::Transition
171         Выходит из ближайшего цикла или switch — break;
172       Ветка default
173         Вызывает ensureMsgf(false, TEXT("This water body type is not implemented and will not produce any water tiles. "))
179 Если (FarDistanceMaterial && (bHasOcean || bUseFarMeshWithoutOcean) && (FarDistanceMeshExtent > 0.0f))
182   Объявляет — const FBox2D FarMeshBounds = WaterZoneBounds2D;
183   Вызывает WaterQuadTree.AddFarMesh(FarDistanceMaterial->GetRenderProxy(), FarMeshBounds, FarDistanceMeshExtent, FarMeshHeight)
186 Вызывает WaterQuadTree.Unlock(true)
188 Вызывает WaterQuadTree.BuildMaterialIndices()
190 Возвращает true
```

<a id="sym-355239"></a>

## FWaterQuadTreeBuilder::GatherHitProxies

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeBuilder.cpp, строка 194 · function

```
void FWaterQuadTreeBuilder::GatherHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies) const
```

AST · строки 194–200

```
196 Перебор — for (const FWaterBody& WaterBody : WaterBodies)
198   Вызывает OutHitProxies.Add(WaterBody.HitProxy)
```

<a id="sym-355240"></a>

## FWaterQuadTreeBuilder::IsGPUQuadTree

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeBuilder.cpp, строка 203 · function

```
bool FWaterQuadTreeBuilder::IsGPUQuadTree() const
```

AST · строки 203–206

```
205 Возвращает bIsGPUQuadTree
```

<a id="sym-355241"></a>

## FWaterQuadTreeBuilder::GetLeafSize

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeBuilder.cpp, строка 208 · function

```
float FWaterQuadTreeBuilder::GetLeafSize() const
```

AST · строки 208–211

```
210 Возвращает TileSize
```

<a id="sym-355242"></a>

## FWaterQuadTreeBuilder::GetMaxLeafCount

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeBuilder.cpp, строка 213 · function

```
int32 FWaterQuadTreeBuilder::GetMaxLeafCount() const
```

AST · строки 213–216

```
215 Возвращает ExtentInTiles.X * ExtentInTiles.Y * 4
```

<a id="sym-355243"></a>

## FWaterQuadTreeBuilder::GetTreeDepth

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeBuilder.cpp, строка 218 · function

```
int32 FWaterQuadTreeBuilder::GetTreeDepth() const
```

AST · строки 218–221

```
220 Возвращает TreeDepth
```

<a id="sym-355244"></a>

## FWaterQuadTreeBuilder::GetResolution

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeBuilder.cpp, строка 223 · function

```
FIntPoint FWaterQuadTreeBuilder::GetResolution() const
```

AST · строки 223–226

```
225 Возвращает ExtentInTiles * 2
```

<a id="sym-355245"></a>

## DECLARE_GPU_STAT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 20 · prototype

```
DECLARE_GPU_STAT(FWaterQuadTreeGPU_Init)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-355246"></a>

## DECLARE_GPU_STAT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 21 · prototype

```
DECLARE_GPU_STAT(FWaterQuadTreeGPU_Traverse)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-355247"></a>

## FWaterQuadTreeVS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 48 · prototype

```
FWaterQuadTreeVS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355248"></a>

## FWaterQuadTreeVS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 49 · prototype

```
FWaterQuadTreeVS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355249"></a>

## FWaterQuadTreeVS::SHADER_PARAMETER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 55 · function

```
FParameters, FWaterQuadTreeVS::SHADER_PARAMETER(FMatrix44f,Transform)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 55–63

```
62 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-355250"></a>

## FWaterQuadTreePS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 70 · prototype

```
FWaterQuadTreePS::DECLARE_GLOBAL_SHADER(FWaterQuadTreePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355251"></a>

## FWaterQuadTreePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 71 · prototype

```
FWaterQuadTreePS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355252"></a>

## FWaterQuadTreePS::SHADER_PARAMETER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 77 · function

```
FParameters, FWaterQuadTreePS::SHADER_PARAMETER(uint32,WaterBodyRenderDataIndex)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 77–89

```
88 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-355253"></a>

## FWaterQuadTreeMergePS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 101 · prototype

```
FWaterQuadTreeMergePS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeMergePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355254"></a>

## FWaterQuadTreeMergePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 102 · prototype

```
FWaterQuadTreeMergePS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeMergePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355255"></a>

## FWaterQuadTreeMergePS::SHADER_PARAMETER_RDG_TEXTURE

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 109 · function

```
FParameters, FWaterQuadTreeMergePS::SHADER_PARAMETER_RDG_TEXTURE(Texture2DMS,WaterBodyRasterTextureMS)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 109–123

```
122 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-355256"></a>

## FWaterQuadTreeBuildPS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 130 · prototype

```
FWaterQuadTreeBuildPS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeBuildPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355257"></a>

## FWaterQuadTreeBuildPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 131 · prototype

```
FWaterQuadTreeBuildPS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeBuildPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355258"></a>

## FWaterQuadTreeBuildPS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 134 · function

```
FParameters, FWaterQuadTreeBuildPS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,QuadTreeTexture)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 134–143

```
142 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-355259"></a>

## FWaterQuadTreeInitializeIndirectArgsCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 150 · prototype

```
FWaterQuadTreeInitializeIndirectArgsCS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeInitializeIndirectArgsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355260"></a>

## FWaterQuadTreeInitializeIndirectArgsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 151 · prototype

```
FWaterQuadTreeInitializeIndirectArgsCS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeInitializeIndirectArgsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355261"></a>

## FWaterQuadTreeInitializeIndirectArgsCS::SHADER_PARAMETER_RDG_BUFFER_UAV

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 157 · function

```
FParameters, FWaterQuadTreeInitializeIndirectArgsCS::SHADER_PARAMETER_RDG_BUFFER_UAV(RWBuffer,IndirectArgs)
```

Границы Ctags · строки 157–168

```
166 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
167 Вызывает OutEnvironment.SetDefine(TEXT("INITIALIZE_INDIRECT_ARGS"), 1)
```

<a id="sym-355262"></a>

## FWaterQuadTreeClearPerViewBuffersCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 175 · prototype

```
FWaterQuadTreeClearPerViewBuffersCS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeClearPerViewBuffersCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355263"></a>

## FWaterQuadTreeClearPerViewBuffersCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 176 · prototype

```
FWaterQuadTreeClearPerViewBuffersCS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeClearPerViewBuffersCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355264"></a>

## FWaterQuadTreeClearPerViewBuffersCS::SHADER_PARAMETER_RDG_BUFFER_UAV

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 179 · function

```
FParameters, FWaterQuadTreeClearPerViewBuffersCS::SHADER_PARAMETER_RDG_BUFFER_UAV(RWByteAddressBuffer,BucketCounts)
```

Границы Ctags · строки 179–188

```
186 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
187 Вызывает OutEnvironment.SetDefine(TEXT("CLEAR_PER_VIEW_BUFFERS"), 1)
```

<a id="sym-355265"></a>

## FWaterQuadTreeTraverseCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 196 · prototype

```
FWaterQuadTreeTraverseCS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeTraverseCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355266"></a>

## FWaterQuadTreeTraverseCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 197 · prototype

```
FWaterQuadTreeTraverseCS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeTraverseCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355267"></a>

## FWaterQuadTreeTraverseCS::SHADER_PARAMETER_STRUCT_REF

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 203 · function

```
FParameters, FWaterQuadTreeTraverseCS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags · строки 203–231

```
229 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
230 Вызывает OutEnvironment.SetDefine(TEXT("QUAD_TREE_TRAVERSE"), 1)
```

<a id="sym-355268"></a>

## FWaterQuadTreeOcclusionQueryVS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 238 · prototype

```
FWaterQuadTreeOcclusionQueryVS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeOcclusionQueryVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355269"></a>

## FWaterQuadTreeOcclusionQueryVS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 239 · prototype

```
FWaterQuadTreeOcclusionQueryVS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeOcclusionQueryVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355270"></a>

## FWaterQuadTreeOcclusionQueryVS::SHADER_PARAMETER_STRUCT_REF

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 242 · function

```
FParameters, FWaterQuadTreeOcclusionQueryVS::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags · строки 242–250

```
248 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
249 Вызывает OutEnvironment.SetDefine(TEXT("OCCLUSION_QUERY_RASTER_VS"), 1)
```

<a id="sym-355271"></a>

## FWaterQuadTreeOcclusionQueryPS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 257 · prototype

```
FWaterQuadTreeOcclusionQueryPS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeOcclusionQueryPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355272"></a>

## FWaterQuadTreeOcclusionQueryPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 258 · prototype

```
FWaterQuadTreeOcclusionQueryPS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeOcclusionQueryPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355273"></a>

## FWaterQuadTreeOcclusionQueryPS::SHADER_PARAMETER_RDG_BUFFER_UAV

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 261 · function

```
FParameters, FWaterQuadTreeOcclusionQueryPS::SHADER_PARAMETER_RDG_BUFFER_UAV(RWBuffer,Visibility)
```

Границы Ctags · строки 261–269

```
267 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
268 Вызывает OutEnvironment.SetDefine(TEXT("OCCLUSION_QUERY_RASTER_PS"), 1)
```

<a id="sym-355274"></a>

## FWaterQuadTreeBucketCountsCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 282 · prototype

```
FWaterQuadTreeBucketCountsCS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeBucketCountsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355275"></a>

## FWaterQuadTreeBucketCountsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 283 · prototype

```
FWaterQuadTreeBucketCountsCS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeBucketCountsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355276"></a>

## FWaterQuadTreeBucketCountsCS::SHADER_PARAMETER_RDG_BUFFER_UAV

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 289 · function

```
FParameters, FWaterQuadTreeBucketCountsCS::SHADER_PARAMETER_RDG_BUFFER_UAV(RWByteAddressBuffer,BucketCounts)
```

Границы Ctags · строки 289–304

```
302 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
303 Вызывает OutEnvironment.SetDefine(TEXT("COMPUTE_BUCKET_COUNTS"), 1)
```

<a id="sym-355277"></a>

## FWaterQuadTreeBucketPrefixSumCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 311 · prototype

```
FWaterQuadTreeBucketPrefixSumCS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeBucketPrefixSumCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355278"></a>

## FWaterQuadTreeBucketPrefixSumCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 312 · prototype

```
FWaterQuadTreeBucketPrefixSumCS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeBucketPrefixSumCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355279"></a>

## FWaterQuadTreeBucketPrefixSumCS::SHADER_PARAMETER_RDG_BUFFER_UAV

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 318 · function

```
FParameters, FWaterQuadTreeBucketPrefixSumCS::SHADER_PARAMETER_RDG_BUFFER_UAV(RWBuffer,BucketPrefixSums)
```

Границы Ctags · строки 318–329

```
327 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
328 Вызывает OutEnvironment.SetDefine(TEXT("COMPUTE_BUCKET_PREFIX_SUM"), 1)
```

<a id="sym-355280"></a>

## FWaterQuadTreeGenerateInstanceDataCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 336 · prototype

```
FWaterQuadTreeGenerateInstanceDataCS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeGenerateInstanceDataCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355281"></a>

## FWaterQuadTreeGenerateInstanceDataCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 337 · prototype

```
FWaterQuadTreeGenerateInstanceDataCS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeGenerateInstanceDataCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355282"></a>

## FWaterQuadTreeGenerateInstanceDataCS::SHADER_PARAMETER_RDG_BUFFER_UAV

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 343 · function

```
FParameters, FWaterQuadTreeGenerateInstanceDataCS::SHADER_PARAMETER_RDG_BUFFER_UAV(RWBuffer,IndirectArgs)
```

Границы Ctags · строки 343–378

```
376 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
377 Вызывает OutEnvironment.SetDefine(TEXT("GENERATE_INSTANCE_DATA"), 1)
```

<a id="sym-355283"></a>

## FWaterQuadTreeDebugCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 385 · prototype

```
FWaterQuadTreeDebugCS::DECLARE_GLOBAL_SHADER(FWaterQuadTreeDebugCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-355284"></a>

## FWaterQuadTreeDebugCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 386 · prototype

```
FWaterQuadTreeDebugCS::SHADER_USE_PARAMETER_STRUCT(FWaterQuadTreeDebugCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-355285"></a>

## FWaterQuadTreeDebugCS::SHADER_PARAMETER_STRUCT_INCLUDE

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 392 · function

```
FParameters, FWaterQuadTreeDebugCS::SHADER_PARAMETER_STRUCT_INCLUDE(ShaderPrint::FShaderParameters,ShaderPrintUniformBuffer)
```

Возвращает результат ShaderPrint::IsSupported с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 392–407

```
406 Возвращает ShaderPrint::IsSupported(Parameters.Platform)
```

<a id="sym-355286"></a>

## FWaterQuadTreeDebugCS::ModifyCompilationEnvironment

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 409 · function

```
void FWaterQuadTreeDebugCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 409–414

```
411 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
412 Вызывает ShaderPrint::ModifyCompilationEnvironment(Parameters, OutEnvironment)
413 Вызывает OutEnvironment.SetDefine(TEXT("DEBUG_SHOW_TILES"), 1)
```

<a id="sym-355287"></a>

## FJitterOffsetVertexBuffer::InitRHI

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 424 · function

```
void FJitterOffsetVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 424–466

```
427 Объявляет — const int32 NumMSAASamples = 2 + 4 + 8 + 16;
428 Объявляет — const int32 NumFloats = 2 * (NumHaltonSamples + NumMSAASamples);
430 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<float>(TEXT("JitterOffsetVertexBuffer"), NumFloats) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitActionInitializer() .DetermineInitialState();
436 Объявляет — TRHIBufferInitializer<float> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
437 Объявляет — float* BufferData = Initializer.GetWritableData();
440 Цикл — for (int32 i = 0; i < NumHaltonSamples; ++i)
442   Записывает в BufferData[i * 2 + 0] значение Halton(i + 1, 2) - 0.5f
443   Записывает в BufferData[i * 2 + 1] значение Halton(i + 1, 3) - 0.5f
445 Обновляет BufferData операцией += с NumHaltonSamples * 2
449 Объявляет — const float Offsets[] = { /*2x*/ 4, 4, -4, -4, /*4x*/ -2, -6, 6, -2, -6, 2, 2, 6, /*8x*/ 1, -3, -1, 3, 5, 1, -3, -5, -5, 5, -7, -1, 3, 7, 7, -7, /*16x*/ 1, 1, -1, -3, -3, 2, 4, -1, -5, -2, 2, 5, 5, 3, 3, -5, 2, 6, 0, -7, -4, -6, -6, 4, -8, 0, 7, -4, 6, 7, -7, -8 };
457 Цикл — for (int32 i = 0; i < NumMSAASamples; ++i)
460   Записывает в BufferData[i * 2 + 0] значение Offsets[i * 2 + 0] / 16.0f
461   Записывает в BufferData[i * 2 + 1] значение Offsets[i * 2 + 1] / 16.0f
465 Записывает в VertexBufferRHI значение Initializer.Finalize()
```

<a id="sym-355288"></a>

## FJitterOffsetVertexBuffer::GetMSAADataOffset

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 468 · function

```
int32 FJitterOffsetVertexBuffer::GetMSAADataOffset(int32 NumSamples)
```

AST · строки 468–475

```
470 Объявляет — int32 SampleOffset = NumHaltonSamples;
471 Обновляет SampleOffset операцией += с NumSamples > 2 ? 2 : 0
472 Обновляет SampleOffset операцией += с NumSamples > 4 ? 4 : 0
473 Обновляет SampleOffset операцией += с NumSamples > 8 ? 8 : 0
474 Возвращает SampleOffset * 2 * sizeof(float)
```

<a id="sym-355289"></a>

## FVector3AndInstancedVector2VertexDeclaration::InitRHI

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 484 · function

```
void FVector3AndInstancedVector2VertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 484–490

```
486 Объявляет — FVertexDeclarationElementList Elements;
487 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float3, 0, sizeof(FVector3f)))
488 Вызывает Elements.Add(FVertexElement(1, 0, VET_Float2, 1, sizeof(FVector2f), true /*bInUseInstanceIndex*/))
489 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-355290"></a>

## FVector3AndInstancedVector2VertexDeclaration::ReleaseRHI

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 491 · function

```
void FVector3AndInstancedVector2VertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 491–494

```
493 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-355291"></a>

## FVector3AndThreeVector2VertexDeclaration::InitRHI

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 504 · function

```
void FVector3AndThreeVector2VertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 504–512

```
506 Объявляет — FVertexDeclarationElementList Elements;
507 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float3, 0, sizeof(FVector3f)))
508 Вызывает Elements.Add(FVertexElement(1, 0, VET_Float2, 1, sizeof(FVector2f) * 3))
509 Вызывает Elements.Add(FVertexElement(1, 8, VET_Float2, 2, sizeof(FVector2f) * 3))
510 Вызывает Elements.Add(FVertexElement(1, 16, VET_Float2, 3, sizeof(FVector2f) * 3))
511 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-355292"></a>

## FVector3AndThreeVector2VertexDeclaration::ReleaseRHI

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 513 · function

```
void FVector3AndThreeVector2VertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-355293"></a>

## FWaterQuadTreeGPU::Init

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 522 · function

```
void FWaterQuadTreeGPU::Init(FRDGBuilder & GraphBuilder,const FInitParams & Params,TArray<FDraw> & Draws)
```

AST · строки 522–750

```
524 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaterQuadTreeGPU::Init)
525 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FWaterQuadTreeGPU_Init, "FWaterQuadTreeGPU::Init")
529 Вызывает check(!bInitialized)
530 Вызывает check(!QuadTreeTexture)
531 Вызывает check(!WaterZBoundsTexture)
532 Вызывает check(!WaterBodyRenderDataBuffer)
535 Объявляет — const FIntPoint ResolutionRaw = Params.RequestedQuadTreeResolution;
536 Объявляет — const FIntPoint ResolutionPow2 = FIntPoint(FMath::RoundUpToPowerOfTwo(ResolutionRaw.X), FMath::RoundUpToPowerOfTwo(ResolutionRaw.Y));
537 Объявляет — const int32 MaxDim = (int32)FMath::Max(ResolutionPow2.X, ResolutionPow2.Y);
538 Объявляет — const int32 NumMipLevels = (int32)FMath::FloorLog2(MaxDim) + 1;
540 Объявляет — FRHITextureCreateDesc QuadTreeTextureCreateDesc = FRHITextureCreateDesc::Create2D(TEXT("WaterQuadTree.QuadTree"), ResolutionPow2, PF_B8G8R8A8) .SetNumMips(NumMipLevels) .SetFlags(TexCreate_RenderTargetable | TexCreate_ShaderResource);
543 Записывает в QuadTreeTexture значение GraphBuilder.RHICmdList.CreateTexture(QuadTreeTextureCreateDesc)
545 Объявляет — FRHITextureCreateDesc ZBoundsTextureCreateDesc = FRHITextureCreateDesc::Create2D(TEXT("WaterQuadTree.ZBoundsTexture"), ResolutionPow2, PF_A2B10G10R10) .SetNumMips(NumMipLevels) .SetFlags(TexCreate_RenderTargetable | TexCreate_ShaderResource);
548 Записывает в WaterZBoundsTexture значение GraphBuilder.RHICmdList.CreateTexture(ZBoundsTextureCreateDesc)
550 Записывает в WaterBodyRenderDataBuffer значение GraphBuilder.ConvertToExternalBuffer(CreateStructuredBuffer<FWaterBodyRenderDataGPU>(GraphBuilder, TEXT("WaterQuadTree.WaterBodyRenderData"), Params.WaterBodyRenderData))
552 Вызывает check(Params.CaptureDepthRange > 0.0f)
553 Записывает в CaptureDepthRange значение Params.CaptureDepthRange
554 Записывает в bInitialized значение true
557 Объявляет — auto GetNumMSAASamples = [](int32 RequestedNumSamples) { int32 Result = 16; Result = RequestedNumSamples < 16 ? 8 : Result; Result = RequestedNumSamples < 8 ? 4 : Result; Result = RequestedNumSamples < 4 ? 2 : Result; Result = RequestedNumSamples < 2 ? 1 : Result; return Result; };
567 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
569 Объявляет — FRDGTexture* QuadTreeTextureRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(QuadTreeTexture, TEXT("WaterQuadTree.QuadTree")));
570 Объявляет — FRDGTexture* WaterZBoundsTextureRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(WaterZBoundsTexture, TEXT("WaterQuadTree.ZBoundsTexture")));
572 Объявляет — FRDGBuffer* WaterBodyRenderDataBufferRDG = GraphBuilder.RegisterExternalBuffer(WaterBodyRenderDataBuffer);
573 Объявляет — FRDGBufferSRV* WaterBodyRenderDataBufferSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(WaterBodyRenderDataBufferRDG));
575 Объявляет — const FIntPoint QuadTreeResolution = QuadTreeTextureRDG->Desc.Extent;
578 Объявляет — const FIntPoint RasterResolution = Params.RequestedQuadTreeResolution * Params.SuperSamplingFactor;
579 Объявляет — const int32 NumMipLevels = QuadTreeTextureRDG->Desc.NumMips;
580 Объявляет — const uint8 NumMSAASamples = FMath::Min(GetNumMSAASamples(Params.NumMSAASamples), 8);
581 Объявляет — const int32 NumJitterSamples = Params.bUseMSAAJitterPattern ? GetNumMSAASamples(Params.NumJitterSamples) : FMath::Clamp(Params.NumJitterSamples, 1, 16);
583 Объявляет — FRDGTextureDesc WaterBodyRasterTextureDesc = FRDGTextureDesc::Create2D(RasterResolution, PF_A2B10G10R10, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource, 1, NumMSAASamples);
584 Объявляет — FRDGTexture* WaterBodyRasterTexture = GraphBuilder.CreateTexture(WaterBodyRasterTextureDesc, TEXT("WaterQuadTree.WaterBodyRasterTexture"));
585 Объявляет — FRDGTextureDesc ZBoundsRasterTextureDesc = FRDGTextureDesc::Create2D(RasterResolution, PF_A2B10G10R10, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource, 1, NumMSAASamples);
586 Объявляет — FRDGTexture* ZBoundsRasterTexture = GraphBuilder.CreateTexture(ZBoundsRasterTextureDesc, TEXT("WaterQuadTree.ZBoundsRasterTexture"));
591 Операция — enum class ERasterMode { Regular = 0, Jittered = 1, Conservative = 2 }
592 Объявляет — const ERasterMode RasterMode = Params.bUseConservativeRasterization ? ERasterMode::Conservative : NumJitterSamples > 1 ? ERasterMode::Jittered : ERasterMode::Regular;
594 Объявляет — FWaterQuadTreeVS::FPermutationDomain VSPermutationDomain;
595 Вызывает VSPermutationDomain.Set<FWaterQuadTreeVS::FRasterMode>(static_cast<int32>(RasterMode))
596 Объявляет — TShaderMapRef<FWaterQuadTreeVS> VertexShader(ShaderMap, VSPermutationDomain);
598 Объявляет — FWaterQuadTreePS::FPermutationDomain PSPermutationDomain;
599 Вызывает PSPermutationDomain.Set<FWaterQuadTreePS::FClipConservativeTriangle>(RasterMode == ERasterMode::Conservative)
600 Объявляет — TShaderMapRef<FWaterQuadTreePS> PixelShader(ShaderMap, PSPermutationDomain);
602 Объявляет — FWaterQuadTreeParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeParameters>();
603 Записывает в PassParameters->PS.RenderTargets[0] значение FRenderTargetBinding(WaterBodyRasterTexture, ERenderTargetLoadAction::EClear)
604 Записывает в PassParameters->PS.RenderTargets[1] значение FRenderTargetBinding(ZBoundsRasterTexture, ERenderTargetLoadAction::EClear)
606 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("WaterQuadTreeRaster"), PassParameters, ERDGPassFlags::Raster, [PassParameters, RasterResolution, NumJitterSamples, RasterMode, bMSAAPattern = Params.bUseMSAAJitterPattern, JitterFootprint = Params.JitterSampleFootprint, Draws = MoveTemp(Draws), VertexShader, PixelShader](FRHICommandList& RHICmdList) { RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, RasterResolution.X, RasterResolution.Y, 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendState< CW_RGBA, BO_Max, BF_One, BF_One, BO_Max, BF_One, BF_One, CW_RGBA, BO_Max, BF_One, BF_One, BO_Max, BF_One, BF_One>::GetRHI(); // MAX blending GraphicsPSOInit.PrimitiveType = PT_TriangleList; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); switch (RasterMode) { case ERasterMode::Regular: GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GetVertexDeclarationFVector3(); break; case ERasterMode::Jittered: GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GVector3AndInstancedVector2VertexDeclaration.VertexDeclarationRHI; break; case ERasterMode::Conservative: GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GVector3AndAndThreeVector2VertexDeclaration.VertexDeclarationRHI; break; default: checkNoEntry(); break; } SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); const FVector2f HalfPixelSize = FVector2f(1.0f / RasterResolution.X, 1.0f / RasterResolution.Y); const FVector2f JitterScale = JitterFootprint * FVector2f(2.0f / RasterResolution.X, 2.0f / RasterResolution.Y); if (RasterMode == ERasterMode::Jittered) { const int32 JitterVertexBufferOffset = bMSAAPattern ? FJitterOffsetVertexBuffer::GetMSAADataOffset(NumJitterSamples) : 0; RHICmdList.SetStreamSource(1, GJitterOffsetVertexBuffer.GetRHI(), JitterVertexBufferOffset); } for (const FDraw& Draw : Draws) { PassParameters->VS.Transform = Draw.Transform; PassParameters->VS.JitterScale = JitterScale; PassParameters->VS.HalfPixelSize = HalfPixelSize; PassParameters->PS.WaterBodyRenderDataIndex = Draw.WaterBodyRenderDataIndex; PassParameters->PS.Priority = Draw.Priority; PassParameters->PS.WaterBodyMinZ = Draw.MinZ; PassParameters->PS.WaterBodyMaxZ = Draw.MaxZ; PassParameters->PS.MaxWaveHeight = Draw.MaxWaveHeight; PassParameters->PS.bIsRiver = Draw.bIsRiver; SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS); RHICmdList.SetStreamSource(0, Draw.VertexBuffer, 0); switch (RasterMode) { case ERasterMode::Regular: // Fallthrough case ERasterMode::Jittered: { const uint32 NumInstances = (RasterMode == ERasterMode::Jittered) ? NumJitterSamples : 1; RHICmdList.DrawIndexedPrimitive(Draw.IndexBuffer, Draw.BaseVertexIndex, 0, Draw.NumVertices, Draw.FirstIndex, Draw.NumPrimitives, NumInstances); break; } case ERasterMode::Conservative: { RHICmdList.SetStreamSource(1, Draw.TexCoordBuffer, 0); check((Draw.NumVertices % 3) == 0); RHICmdList.DrawPrimitive(Draw.BaseVertexIndex, Draw.NumVertices / 3, 1); break; } default: checkNoEntry(); break; } } })
682 Объявляет — FWaterQuadTreeMergePS::FPermutationDomain PermutationDomain;
683 Вызывает PermutationDomain.Set<FWaterQuadTreeMergePS::FNumMSAASamples>(NumMSAASamples)
684 Объявляет — TShaderMapRef<FWaterQuadTreeMergePS> PixelShader(ShaderMap, PermutationDomain);
686 Объявляет — FWaterQuadTreeMergePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeMergePS::FParameters>();
687 Если (NumMSAASamples > 1)
689   Записывает в PassParameters->WaterBodyRasterTextureMS значение WaterBodyRasterTexture
690   Записывает в PassParameters->ZBoundsRasterTextureMS значение ZBoundsRasterTexture
692 Иначе
694   Записывает в PassParameters->WaterBodyRasterTexture значение WaterBodyRasterTexture
695   Записывает в PassParameters->ZBoundsRasterTexture значение ZBoundsRasterTexture
697 Записывает в PassParameters->WaterBodyRenderData значение WaterBodyRenderDataBufferSRV
698 Записывает в PassParameters->SuperSamplingFactor значение Params.SuperSamplingFactor
699 Записывает в PassParameters->RcpCaptureDepthRange значение 1.0f / Params.CaptureDepthRange
700 Записывает в PassParameters->ZBoundsPadding значение GWaterQuadTreeZBoundsPadding / Params.CaptureDepthRange
701 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(QuadTreeTextureRDG, ERenderTargetLoadAction::ENoAction, 0)
702 Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(WaterZBoundsTextureRDG, ERenderTargetLoadAction::ENoAction, 0)
704 Объявляет — const FIntRect MergeViewport(0, 0, QuadTreeResolution.X, QuadTreeResolution.Y);
706 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("WaterQuadTreeMerge"), PixelShader, PassParameters, MergeViewport)
717 Объявляет — TShaderMapRef<FWaterQuadTreeBuildPS> PixelShader(ShaderMap);
719 Объявляет — const bool bSupportsTextureViews = GRHISupportsTextureViews;
720 Объявляет — FIntRect BuildViewport(0, 0, QuadTreeResolution.X, QuadTreeResolution.Y);
722 Цикл — for (int32 MipLevel = 1; MipLevel < NumMipLevels; ++MipLevel)
724   Объявляет — FRDGTextureSRVDesc QuadTreeSourceSRVDesc = FRDGTextureSRVDesc::CreateForMipLevel(QuadTreeTextureRDG, MipLevel - 1);
725   Объявляет — FRDGTextureSRVDesc WaterZBoundsSourceSRVDesc = FRDGTextureSRVDesc::CreateForMipLevel(WaterZBoundsTextureRDG, MipLevel - 1);
726   Если (!bSupportsTextureViews)
728     Записывает в QuadTreeSourceSRVDesc значение FRDGTextureSRVDesc::Create(QuadTreeTextureRDG)
729     Записывает в WaterZBoundsSourceSRVDesc значение FRDGTextureSRVDesc::Create(WaterZBoundsTextureRDG)
732   Объявляет — FWaterQuadTreeBuildPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeBuildPS::FParameters>();
733   Записывает в PassParameters->QuadTreeTexture значение GraphBuilder.CreateSRV(QuadTreeSourceSRVDesc)
734   Записывает в PassParameters->WaterZBoundsTexture значение GraphBuilder.CreateSRV(WaterZBoundsSourceSRVDesc)
735   Записывает в PassParameters->InputMipLevelIndex значение bSupportsTextureViews ? 0 : (MipLevel - 1)
736   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(QuadTreeTextureRDG, ERenderTargetLoadAction::ENoAction, MipLevel)
737   Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(WaterZBoundsTextureRDG, ERenderTargetLoadAction::ENoAction, MipLevel)
739   Записывает в BuildViewport значение BuildViewport / 2
741   Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("WaterQuadTreeBuild"), PixelShader, PassParameters, BuildViewport)
```

<a id="sym-355294"></a>

## FWaterQuadTreeGPU::Init::__anon2a043d1d0102

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 558 · function

```
FWaterQuadTreeGPU::Init::__anon2a043d1d0102(int32 RequestedNumSamples)
```

Лямбда AST · строки 558–565

```
557 Захват лямбды — []
559 Объявляет — int32 Result = 16;
560 Записывает в Result значение RequestedNumSamples < 16 ? 8 : Result
561 Записывает в Result значение RequestedNumSamples < 8 ? 4 : Result
562 Записывает в Result значение RequestedNumSamples < 4 ? 2 : Result
563 Записывает в Result значение RequestedNumSamples < 2 ? 1 : Result
564 Возвращает Result
```

<a id="sym-355295"></a>

## FWaterQuadTreeGPU::Init::__anon2a043d1d0202

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 611 · function

```
FWaterQuadTreeGPU::Init::__anon2a043d1d0202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 611–677

```
610 Захват лямбды — [PassParameters, RasterResolution, NumJitterSamples, RasterMode, bMSAAPattern = Params.bUseMSAAJitterPattern, JitterFootprint = Params.JitterSampleFootprint, Draws = MoveTemp(Draws), VertexShader, PixelShader]
612 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, RasterResolution.X, RasterResolution.Y, 1.0f)
614 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
615 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
616 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
617 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
618 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState< CW_RGBA, BO_Max, BF_One, BF_One, BO_Max, BF_One, BF_One, CW_RGBA, BO_Max, BF_One, BF_One, BO_Max, BF_One, BF_One>::GetRHI()
621 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
622 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
623 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
624 Выбор ветви — switch (RasterMode)
626   Ветка ERasterMode::Regular
626     Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector3()
626     Выходит из ближайшего цикла или switch — break;
627   Ветка ERasterMode::Jittered
627     Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GVector3AndInstancedVector2VertexDeclaration.VertexDeclarationRHI
627     Выходит из ближайшего цикла или switch — break;
628   Ветка ERasterMode::Conservative
628     Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GVector3AndAndThreeVector2VertexDeclaration.VertexDeclarationRHI
628     Выходит из ближайшего цикла или switch — break;
629   Ветка default
629     Вызывает checkNoEntry()
629     Выходит из ближайшего цикла или switch — break;
632 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
634 Объявляет — const FVector2f HalfPixelSize = FVector2f(1.0f / RasterResolution.X, 1.0f / RasterResolution.Y);
635 Объявляет — const FVector2f JitterScale = JitterFootprint * FVector2f(2.0f / RasterResolution.X, 2.0f / RasterResolution.Y);
636 Если (RasterMode == ERasterMode::Jittered)
638   Объявляет — const int32 JitterVertexBufferOffset = bMSAAPattern ? FJitterOffsetVertexBuffer::GetMSAADataOffset(NumJitterSamples) : 0;
639   Вызывает RHICmdList.SetStreamSource(1, GJitterOffsetVertexBuffer.GetRHI(), JitterVertexBufferOffset)
642 Перебор — for (const FDraw& Draw : Draws)
644   Записывает в PassParameters->VS.Transform значение Draw.Transform
645   Записывает в PassParameters->VS.JitterScale значение JitterScale
646   Записывает в PassParameters->VS.HalfPixelSize значение HalfPixelSize
647   Записывает в PassParameters->PS.WaterBodyRenderDataIndex значение Draw.WaterBodyRenderDataIndex
648   Записывает в PassParameters->PS.Priority значение Draw.Priority
649   Записывает в PassParameters->PS.WaterBodyMinZ значение Draw.MinZ
650   Записывает в PassParameters->PS.WaterBodyMaxZ значение Draw.MaxZ
651   Записывает в PassParameters->PS.MaxWaveHeight значение Draw.MaxWaveHeight
652   Записывает в PassParameters->PS.bIsRiver значение Draw.bIsRiver
654   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
655   Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS)
656   Вызывает RHICmdList.SetStreamSource(0, Draw.VertexBuffer, 0)
658   Выбор ветви — switch (RasterMode)
660     Ветка ERasterMode::Regular
661     Ветка ERasterMode::Jittered
663       Объявляет — const uint32 NumInstances = (RasterMode == ERasterMode::Jittered) ? NumJitterSamples : 1;
664       Вызывает RHICmdList.DrawIndexedPrimitive(Draw.IndexBuffer, Draw.BaseVertexIndex, 0, Draw.NumVertices, Draw.FirstIndex, Draw.NumPrimitives, NumInstances)
665       Выходит из ближайшего цикла или switch — break;
667     Ветка ERasterMode::Conservative
669       Вызывает RHICmdList.SetStreamSource(1, Draw.TexCoordBuffer, 0)
670       Вызывает check((Draw.NumVertices % 3) == 0)
671       Вызывает RHICmdList.DrawPrimitive(Draw.BaseVertexIndex, Draw.NumVertices / 3, 1)
672       Выходит из ближайшего цикла или switch — break;
674     Ветка default
674       Вызывает checkNoEntry()
674       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-355296"></a>

## FWaterQuadTreeGPU::Traverse

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 752 · function

```
void FWaterQuadTreeGPU::Traverse(FRDGBuilder & GraphBuilder,const FTraverseParams & Params) const
```

AST · строки 752–1077

```
754 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaterQuadTreeGPU::Traverse)
755 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FWaterQuadTreeGPU_Traverse, "FWaterQuadTreeGPU::Traverse")
757 Объявляет — const uint32 NumViews = Params.Views.Num();
759 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
761 Объявляет — FRDGTexture* QuadTreeTextureRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(QuadTreeTexture, TEXT("WaterQuadTree.QuadTree")));
762 Объявляет — FRDGTexture* WaterZBoundsTextureRDG = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(WaterZBoundsTexture, TEXT("WaterQuadTree.WaterSurfaceHeight")));
763 Объявляет — FRDGBuffer* WaterBodyRenderDataBufferRDG = GraphBuilder.RegisterExternalBuffer(WaterBodyRenderDataBuffer);
764 Объявляет — FRDGBuffer* IndirectArgsBuffer = GraphBuilder.RegisterExternalBuffer(Params.OutIndirectArgsBuffer);
765 Объявляет — FRDGBuffer* InstanceDataOffsetsBuffer = GraphBuilder.RegisterExternalBuffer(Params.OutInstanceDataOffsetsBuffer);
766 Объявляет — FRDGBuffer* InstanceData0Buffer = GraphBuilder.RegisterExternalBuffer(Params.OutInstanceData0Buffer);
767 Объявляет — FRDGBuffer* InstanceData1Buffer = GraphBuilder.RegisterExternalBuffer(Params.OutInstanceData1Buffer);
768 Объявляет — FRDGBuffer* InstanceData2Buffer = GraphBuilder.RegisterExternalBuffer(Params.OutInstanceData2Buffer);
769 Объявляет — FRDGBuffer* InstanceData3Buffer = Params.bWithWaterSelectionSupport ? GraphBuilder.RegisterExternalBuffer(Params.OutInstanceData3Buffer) : GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), 1), TEXT("WaterQuadTree.InstanceData3Dummy"));
773 Объявляет — FRDGBufferUAV* IndirectArgsBufferUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(IndirectArgsBuffer, PF_R32_UINT));
774 Объявляет — FRDGBufferSRV* WaterBodyRenderDataBufferSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(WaterBodyRenderDataBufferRDG));
776 Объявляет — const EOcclusionQueryMode OcclusionQueryMode = static_cast<EOcclusionQueryMode>(GWaterQuadTreeOcclusionCulling);
777 Объявляет — const bool bHZBOcclusionQueries = OcclusionQueryMode == EOcclusionQueryMode::HZB || OcclusionQueryMode == EOcclusionQueryMode::HZBAndPixelPrecise;
778 Объявляет — const bool bPixelPreciseOcclusionQueries = OcclusionQueryMode == EOcclusionQueryMode::PixelPrecise || OcclusionQueryMode == EOcclusionQueryMode::HZBAndPixelPrecise;
780 Объявляет — FRDGBuffer* OcclusionQueryIndirectArgsBuffer = nullptr;
781 Объявляет — FRDGBufferUAV* OcclusionQueryIndirectArgsBufferUAV = nullptr;
782 Если (bPixelPreciseOcclusionQueries)
784   Записывает в OcclusionQueryIndirectArgsBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateIndirectDesc<FRHIDrawIndexedIndirectParameters>(NumViews), TEXT("WaterQuadTree.OcclusionQueryIndirectArgs"))
785   Записывает в OcclusionQueryIndirectArgsBufferUAV значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(OcclusionQueryIndirectArgsBuffer, PF_R32_UINT))
788 Объявляет — const uint32 NumBucketsPerView = Params.NumMaterials;
789 Объявляет — const uint32 NumBucketsTotal = NumBucketsPerView * NumViews;
790 Объявляет — const FIntPoint QuadTreeResolution = QuadTreeTextureRDG->Desc.Extent;
794 Объявляет — FWaterQuadTreeInitializeIndirectArgsCS::FPermutationDomain PermutationDomain;
795 Вызывает PermutationDomain.Set<FWaterQuadTreeInitializeIndirectArgsCS::FPreciseOcclusionQueries>(bPixelPreciseOcclusionQueries)
796 Объявляет — TShaderMapRef<FWaterQuadTreeInitializeIndirectArgsCS> ComputeShader(ShaderMap, PermutationDomain);
798 Объявляет — FWaterQuadTreeInitializeIndirectArgsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeInitializeIndirectArgsCS::FParameters>();
799 Записывает в PassParameters->IndirectArgs значение IndirectArgsBufferUAV
800 Записывает в PassParameters->OcclusionQueryArgs значение OcclusionQueryIndirectArgsBufferUAV
801 Записывает в PassParameters->NumDrawBuckets значение Params.NumMaterials
802 Записывает в PassParameters->NumViews значение NumViews
803 Записывает в PassParameters->NumQuads значение Params.NumQuadsPerTileSide
805 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("WaterQuadTreeInitIndirectArgs"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(NumBucketsTotal, 64))
809 Цикл — for (uint32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
811   Объявляет — const FSceneView* View = Params.Views[ViewIndex];
812   Объявляет — const FViewInfo* ViewInfo = View->bIsViewInfo ? reinterpret_cast<const FViewInfo*>(View) : nullptr;
814   Объявляет — const FVector PreViewTranslation = View->ViewMatrices.GetPreViewTranslation();
815   Объявляет — const FVector3f QuadTreePositionTranslatedWorldSpace = FVector3f(Params.QuadTreePosition + PreViewTranslation);
816   Объявляет — const FVector3f ObserverPositionTranslatedWorldSpace = FVector3f(View->ViewMatrices.GetViewOrigin() + PreViewTranslation);
818   Объявляет — const uint32 MaxNumDraws = QuadTreeResolution.X * QuadTreeResolution.Y;
819   Объявляет — FRDGBuffer* PackedNodes = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateByteAddressDesc((1 + MaxNumDraws) * sizeof(uint32)), TEXT("WaterQuadTree.PackedNodes"));
820   Объявляет — FRDGBuffer* BucketCounts = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateByteAddressDesc(FMath::Max(1u, NumBucketsPerView) * sizeof(uint32)), TEXT("WaterQuadTree.DrawBucketCounts"));
821   Объявляет — FRDGBufferUAV* PackedNodesUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(PackedNodes, PF_R32_UINT));
822   Объявляет — FRDGBufferUAV* BucketCountsUAV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(BucketCounts, PF_R32_UINT));
823   Объявляет — FRDGBufferSRV* PackedNodesSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(PackedNodes, PF_R32_UINT));
824   Объявляет — FRDGBufferSRV* BucketCountsSRV = GraphBuilder.CreateSRV(FRDGBufferSRVDesc(BucketCounts, PF_R32_UINT));
826   Объявляет — const bool bPixelPreciseOQForThisView = bPixelPreciseOcclusionQueries && ViewInfo && Params.bDepthBufferIsPopulated;
828   Объявляет — FRDGBuffer* OcclusionQueryBoxes = nullptr;
829   Объявляет — FRDGBuffer* OcclusionQueryResults = nullptr;
830   Объявляет — FRDGBufferUAV* OcclusionQueryBoxesUAV = nullptr;
831   Объявляет — FRDGBufferUAV* OcclusionQueryResultsUAV = nullptr;
832   Объявляет — FRDGBufferSRV* OcclusionQueryBoxesSRV = nullptr;
833   Объявляет — FRDGBufferSRV* OcclusionQueryResultsSRV = nullptr;
834   Если (bPixelPreciseOQForThisView)
836     Записывает в OcclusionQueryBoxes значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(float) * 4, MaxNumDraws * 2), TEXT("WaterQuadTree.OcclusionQueryBoxes"))
837     Записывает в OcclusionQueryResults значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), MaxNumDraws), TEXT("WaterQuadTree.OcclusionQueryResults"))
838     Записывает в OcclusionQueryBoxesUAV значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(OcclusionQueryBoxes, PF_A32B32G32R32F))
839     Записывает в OcclusionQueryResultsUAV значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(OcclusionQueryResults, PF_R32_UINT))
840     Записывает в OcclusionQueryBoxesSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(OcclusionQueryBoxes, PF_A32B32G32R32F))
841     Записывает в OcclusionQueryResultsSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(OcclusionQueryResults, PF_R32_UINT))
846   Объявляет — TShaderMapRef<FWaterQuadTreeClearPerViewBuffersCS> ComputeShader(ShaderMap);
848   Объявляет — FWaterQuadTreeClearPerViewBuffersCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeClearPerViewBuffersCS::FParameters>();
849   Записывает в PassParameters->BucketCounts значение BucketCountsUAV
850   Записывает в PassParameters->PackedNodes значение PackedNodesUAV
851   Записывает в PassParameters->NumDrawBuckets значение NumBucketsPerView
853   Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("WaterQuadTreeClearPerViewBuffers"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(NumBucketsPerView, 64))
858   Объявляет — FWaterQuadTreeTraverseCS::FPermutationDomain PermutationDomain;
859   Вызывает PermutationDomain.Set<FWaterQuadTreeTraverseCS::FPreciseOcclusionQueries>(bPixelPreciseOQForThisView)
860   Объявляет — TShaderMapRef<FWaterQuadTreeTraverseCS> ComputeShader(ShaderMap, PermutationDomain);
862   Объявляет — const uint32 NumMipLevels = QuadTreeTextureRDG->Desc.NumMips;
863   Объявляет — uint32 NumTexelsTotal = 0;
864   Цикл — for (uint32 MipLevelIndex = 0; MipLevelIndex < NumMipLevels; ++MipLevelIndex)
866     Объявляет — const FIntPoint MipExtent = FIntPoint(FMath::Max(1, QuadTreeTextureRDG->Desc.Extent.X >> MipLevelIndex), FMath::Max(1, QuadTreeTextureRDG->Desc.Extent.Y >> MipLevelIndex));
867     Обновляет NumTexelsTotal операцией += с MipExtent.X * MipExtent.Y
870   Объявляет — FWaterQuadTreeTraverseCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeTraverseCS::FParameters>();
871   Записывает в PassParameters->View значение GetShaderBinding(View->ViewUniformBuffer)
872   Записывает в PassParameters->PackedNodes значение PackedNodesUAV
873   Записывает в PassParameters->OcclusionQueryBoxes значение OcclusionQueryBoxesUAV
874   Записывает в PassParameters->OcclusionVisibility значение OcclusionQueryResultsUAV
875   Записывает в PassParameters->OcclusionQueryArgs значение OcclusionQueryIndirectArgsBufferUAV
876   Записывает в PassParameters->QuadTreeTexture значение QuadTreeTextureRDG
877   Записывает в PassParameters->WaterZBoundsTexture значение WaterZBoundsTextureRDG
878   Записывает в PassParameters->WaterBodyRenderData значение WaterBodyRenderDataBufferSRV
884   Записывает в PassParameters->HZBParameters.HZBTexture значение (ViewInfo && ViewInfo->HZB) ? ViewInfo->HZB : GSystemTextures.GetBlackDummy(GraphBuilder)
885   Записывает в PassParameters->HZBParameters.HZBSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
886   Записывает в PassParameters->HZBParameters.HZBSize значение ViewInfo ? FVector2f(ViewInfo->HZBMipmap0Size) : FVector2f::ZeroVector
887   Записывает в PassParameters->HZBParameters.HZBViewSize значение ViewInfo ? FVector2f(ViewInfo->ViewRect.Size()) : FVector2f::ZeroVector
890   Записывает в PassParameters->CullingBoundsAABB значение FVector4f(Params.CullingBounds.Min.X, Params.CullingBounds.Min.Y, Params.CullingBounds.Max.X, Params.CullingBounds.Max.Y)
891   Записывает в PassParameters->QuadTreePosition значение QuadTreePositionTranslatedWorldSpace
892   Записывает в PassParameters->ObserverPosition значение ObserverPositionTranslatedWorldSpace
893   Записывает в PassParameters->QuadTreeResolutionX значение QuadTreeResolution.X
894   Записывает в PassParameters->QuadTreeResolutionY значение QuadTreeResolution.Y
895   Записывает в PassParameters->ViewIndex значение ViewIndex
896   Записывает в PassParameters->LeafSize значение Params.LeafSize
897   Записывает в PassParameters->LODScale значение Params.LODScale
898   Записывает в PassParameters->CaptureDepthRange значение CaptureDepthRange
899   Записывает в PassParameters->ForceCollapseDensityLevel значение -1
900   Записывает в PassParameters->NumLODs значение NumMipLevels
901   Записывает в PassParameters->NumDispatchedThreads значение NumTexelsTotal
902   Записывает в PassParameters->bHZBOcclusionCullingEnabled значение bHZBOcclusionQueries && (ViewInfo && ViewInfo->HZB)
904   Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("WaterQuadTreeTraverse(View: %i)", ViewIndex), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(NumTexelsTotal, 64))
908   Если (bPixelPreciseOQForThisView)
910     Объявляет — TShaderMapRef<FWaterQuadTreeOcclusionQueryVS> VertexShader(ShaderMap);
911     Объявляет — TShaderMapRef<FWaterQuadTreeOcclusionQueryPS> PixelShader(ShaderMap);
913     Объявляет — FRDGTextureRef DepthTexture = GetIfProduced(ViewInfo->GetSceneTextures().Depth.Target);
914     Вызывает check(DepthTexture)
916     Объявляет — FWaterQuadTreeOcclusionQueryParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeOcclusionQueryParameters>();
917     Записывает в PassParameters->IndirectDrawArgsBuffer значение OcclusionQueryIndirectArgsBuffer
918     Записывает в PassParameters->VS.View значение GetShaderBinding(View->ViewUniformBuffer)
919     Записывает в PassParameters->VS.OcclusionQueryBoxes значение OcclusionQueryBoxesSRV
920     Записывает в PassParameters->PS.Visibility значение OcclusionQueryResultsUAV
921     Записывает в PassParameters->PS.RenderTargets.DepthStencil значение FDepthStencilBinding(DepthTexture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthRead_StencilNop)
923     Объявляет — const FIntVector4 ViewRect = FIntVector4(ViewInfo->ViewRect.Min.X, ViewInfo->ViewRect.Min.Y, ViewInfo->ViewRect.Max.X, ViewInfo->ViewRect.Max.Y);
925     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("WaterQuadTreeOcclusionCulling(View: %i)", ViewIndex), PassParameters, ERDGPassFlags::Raster, [PassParameters, ViewRect, ViewIndex, VertexShader, PixelShader](FRHICommandList& RHICmdList) { RHICmdList.SetViewport(ViewRect.X, ViewRect.Y, 0.0f, ViewRect.Z, ViewRect.W, 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GetVertexDeclarationFVector4(); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS); PassParameters->IndirectDrawArgsBuffer->MarkResourceAsUsed(); RHICmdList.SetStreamSource(0, GetUnitCubeVertexBuffer(), 0); RHICmdList.DrawIndexedPrimitiveIndirect(GetUnitCubeIndexBuffer(), PassParameters->IndirectDrawArgsBuffer->GetRHI(), ViewIndex * sizeof(FRHIDrawIndexedIndirectParameters)); })
957   Объявляет — FWaterQuadTreeBucketCountsCS::FPermutationDomain PermutationDomain;
958   Вызывает PermutationDomain.Set<FWaterQuadTreeBucketCountsCS::FPreciseOcclusionQueries>(bPixelPreciseOQForThisView)
959   Объявляет — TShaderMapRef<FWaterQuadTreeBucketCountsCS> ComputeShader(ShaderMap, PermutationDomain);
961   Объявляет — FWaterQuadTreeBucketCountsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeBucketCountsCS::FParameters>();
962   Записывает в PassParameters->BucketCounts значение BucketCountsUAV
963   Записывает в PassParameters->QuadTreeTexture значение QuadTreeTextureRDG
964   Записывает в PassParameters->WaterBodyRenderData значение WaterBodyRenderDataBufferSRV
965   Записывает в PassParameters->PackedNodes значение PackedNodesSRV
966   Записывает в PassParameters->OcclusionResults значение OcclusionQueryResultsSRV
967   Записывает в PassParameters->NumDispatchedThreads значение FMath::Min(FMath::DivideAndRoundUp(MaxNumDraws, 64u), 65535u) * 64u
968   Записывает в PassParameters->NumDensities значение Params.NumDensities
969   Записывает в PassParameters->NumQuadsLOD0 значение Params.NumQuadsLOD0
970   Записывает в PassParameters->NumQuadsPerDraw значение Params.NumQuadsPerTileSide
972   Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("WaterQuadTreeDrawBucketCounts(View: %i)", ViewIndex), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(PassParameters->NumDispatchedThreads, 64))
977   Объявляет — FWaterQuadTreeBucketPrefixSumCS::FPermutationDomain PermutationVector;
978   Вызывает PermutationVector.Set<FWaterQuadTreeBucketPrefixSumCS::FParallelPrefixSum>(GWaterQuadTreeParallelPrefixSum != 0)
979   Объявляет — TShaderMapRef<FWaterQuadTreeBucketPrefixSumCS> ComputeShader(ShaderMap, PermutationVector);
981   Объявляет — FWaterQuadTreeBucketPrefixSumCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeBucketPrefixSumCS::FParameters>();
982   Записывает в PassParameters->BucketPrefixSums значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(InstanceDataOffsetsBuffer, PF_R32_UINT))
983   Записывает в PassParameters->BucketCounts значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(BucketCounts))
984   Записывает в PassParameters->NumBuckets значение NumBucketsPerView
985   Записывает в PassParameters->OutputOffset значение ViewIndex * NumBucketsPerView
986   Записывает в PassParameters->bWriteTotalSumAtBufferEnd значение Params.Views.IsValidIndex(ViewIndex + 1)
988   Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("WaterQuadTreeDrawBucketPrefixSums(View: %i)", ViewIndex), ComputeShader, PassParameters, FIntVector3(1, 1, 1))
993   Объявляет — FWaterQuadTreeGenerateInstanceDataCS::FPermutationDomain PermutationDomain;
994   Вызывает PermutationDomain.Set<FWaterQuadTreeGenerateInstanceDataCS::FPreciseOcclusionQueries>(bPixelPreciseOQForThisView)
995   Объявляет — TShaderMapRef<FWaterQuadTreeGenerateInstanceDataCS> ComputeShader(ShaderMap, PermutationDomain);
997   Объявляет — FWaterQuadTreeGenerateInstanceDataCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeGenerateInstanceDataCS::FParameters>();
998   Записывает в PassParameters->IndirectArgs значение IndirectArgsBufferUAV
999   Записывает в PassParameters->InstanceData0 значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(InstanceData0Buffer, PF_R32_UINT))
1000   Записывает в PassParameters->InstanceData1 значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(InstanceData1Buffer, PF_R32_UINT))
1001   Записывает в PassParameters->InstanceData2 значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(InstanceData2Buffer, PF_R32_UINT))
1002   Записывает в PassParameters->InstanceData3 значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(InstanceData3Buffer, PF_R32_UINT))
1003   Записывает в PassParameters->QuadTreeTexture значение QuadTreeTextureRDG
1004   Записывает в PassParameters->WaterZBoundsTexture значение WaterZBoundsTextureRDG
1005   Записывает в PassParameters->WaterBodyRenderData значение WaterBodyRenderDataBufferSRV
1006   Записывает в PassParameters->PackedNodes значение PackedNodesSRV
1007   Записывает в PassParameters->InstanceDataOffsets значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(InstanceDataOffsetsBuffer, PF_R32_UINT))
1008   Записывает в PassParameters->OcclusionResults значение OcclusionQueryResultsSRV
1009   Записывает в PassParameters->QuadTreePosition значение QuadTreePositionTranslatedWorldSpace
1010   Записывает в PassParameters->ObserverPosition значение ObserverPositionTranslatedWorldSpace
1011   Записывает в PassParameters->QuadTreeResolutionX значение QuadTreeResolution.X
1012   Записывает в PassParameters->QuadTreeResolutionY значение QuadTreeResolution.Y
1013   Записывает в PassParameters->NumDensities значение Params.NumDensities
1014   Записывает в PassParameters->NumMaterials значение Params.NumMaterials
1015   Записывает в PassParameters->NumDispatchedThreads значение FMath::Min(FMath::DivideAndRoundUp(MaxNumDraws, 64u), 65535u) * 64u
1016   Записывает в PassParameters->BucketIndexOffset значение ViewIndex * NumBucketsPerView
1017   Записывает в PassParameters->NumLODs значение QuadTreeTextureRDG->Desc.NumMips
1018   Записывает в PassParameters->NumQuadsLOD0 значение Params.NumQuadsLOD0
1019   Записывает в PassParameters->NumQuadsPerDraw значение Params.NumQuadsPerTileSide
1020   Записывает в PassParameters->LeafSize значение Params.LeafSize
1021   Записывает в PassParameters->LODScale значение Params.LODScale
1022   Записывает в PassParameters->CaptureDepthRange значение CaptureDepthRange
1023   Записывает в PassParameters->StereoPassInstanceFactor значение View->GetStereoPassInstanceFactor()
1024   Записывает в PassParameters->bWithWaterSelectionSupport значение Params.bWithWaterSelectionSupport
1025   Записывает в PassParameters->bLODMorphingEnabled значение Params.bLODMorphingEnabled
1026   Записывает в PassParameters->bInstancedStereoRendering значение View->bIsInstancedStereoEnabled
1028   Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("WaterQuadTreeGenerateDraws(View: %i)", ViewIndex), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(PassParameters->NumDispatchedThreads, 64))
1032   Если (Params.DebugShowTile != 0)
1034     Вызывает ShaderPrint::SetEnabled(true)
1036     Объявляет — const bool bEnableShaderPrint = ViewInfo != nullptr && ShaderPrint::IsEnabled() && ShaderPrint::IsEnabled(ViewInfo->ShaderPrintData) && ShaderPrint::IsValid(ViewInfo->ShaderPrintData) && ShaderPrint::IsSupported(GetFeatureLevelShaderPlatform(GMaxRHIFeatureLevel));
1042     Если (bEnableShaderPrint)
1045       Вызывает ShaderPrint::RequestSpaceForLines(12 * MaxNumDraws)
1047       Объявляет — FWaterQuadTreeDebugCS::FPermutationDomain PermutationDomain;
1048       Вызывает PermutationDomain.Set<FWaterQuadTreeDebugCS::FPreciseOcclusionQueries>(bPixelPreciseOQForThisView)
1049       Объявляет — TShaderMapRef<FWaterQuadTreeDebugCS> ComputeShader(ShaderMap, PermutationDomain);
1051       Объявляет — FWaterQuadTreeDebugCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWaterQuadTreeDebugCS::FParameters>();
1052       Вызывает ShaderPrint::SetParameters(GraphBuilder, ViewInfo->ShaderPrintData, PassParameters->ShaderPrintUniformBuffer)
1053       Записывает в PassParameters->QuadTreeTexture значение QuadTreeTextureRDG
1054       Записывает в PassParameters->WaterZBoundsTexture значение WaterZBoundsTextureRDG
1055       Записывает в PassParameters->WaterBodyRenderData значение WaterBodyRenderDataBufferSRV
1056       Записывает в PassParameters->PackedNodes значение PackedNodesSRV
1057       Записывает в PassParameters->OcclusionResults значение OcclusionQueryResultsSRV
1058       Записывает в PassParameters->QuadTreePosition значение QuadTreePositionTranslatedWorldSpace
1059       Записывает в PassParameters->NumDispatchedThreads значение FMath::Min(FMath::DivideAndRoundUp(MaxNumDraws, 64u), 65535u) * 64u
1060       Записывает в PassParameters->LeafSize значение Params.LeafSize
1061       Записывает в PassParameters->CaptureDepthRange значение CaptureDepthRange
1063       Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("WaterQuadTreeDebug(View: %i)", ViewIndex), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(PassParameters->NumDispatchedThreads, 64))
1068 Вызывает GraphBuilder.UseExternalAccessMode(IndirectArgsBuffer, ERHIAccess::IndirectArgs)
1069 Вызывает GraphBuilder.UseExternalAccessMode(InstanceDataOffsetsBuffer, ERHIAccess::SRVMask)
1070 Вызывает GraphBuilder.UseExternalAccessMode(InstanceData0Buffer, ERHIAccess::SRVMask | ERHIAccess::VertexOrIndexBuffer)
1071 Вызывает GraphBuilder.UseExternalAccessMode(InstanceData1Buffer, ERHIAccess::SRVMask | ERHIAccess::VertexOrIndexBuffer)
1072 Вызывает GraphBuilder.UseExternalAccessMode(InstanceData2Buffer, ERHIAccess::SRVMask | ERHIAccess::VertexOrIndexBuffer)
1073 Если (Params.bWithWaterSelectionSupport)
1075   Вызывает GraphBuilder.UseExternalAccessMode(InstanceData3Buffer, ERHIAccess::SRVMask | ERHIAccess::VertexOrIndexBuffer)
```

<a id="sym-355297"></a>

## FWaterQuadTreeGPU::Traverse::__anon2a043d1d0302

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.cpp, строка 930 · function

```
FWaterQuadTreeGPU::Traverse::__anon2a043d1d0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 930–952

```
929 Захват лямбды — [PassParameters, ViewRect, ViewIndex, VertexShader, PixelShader]
931 Вызывает RHICmdList.SetViewport(ViewRect.X, ViewRect.Y, 0.0f, ViewRect.Z, ViewRect.W, 1.0f)
933 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
934 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
935 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
936 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
937 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
938 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
939 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI()
940 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
941 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
943 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
945 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
946 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PassParameters->PS)
948 Вызывает PassParameters->IndirectDrawArgsBuffer->MarkResourceAsUsed()
950 Вызывает RHICmdList.SetStreamSource(0, GetUnitCubeVertexBuffer(), 0)
951 Вызывает RHICmdList.DrawIndexedPrimitiveIndirect(GetUnitCubeIndexBuffer(), PassParameters->IndirectDrawArgsBuffer->GetRHI(), ViewIndex * sizeof(FRHIDrawIndexedIndirectParameters))
```

<a id="sym-355298"></a>

## FWaterQuadTreeGPU::Init

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.h, строка 85 · prototype

```
void FWaterQuadTreeGPU::Init(FRDGBuilder & GraphBuilder,const FInitParams & Params,TArray<FDraw> & Draws)
```

[Разбор связанной реализации](symbols-0356.md#sym-355293)

<a id="sym-355299"></a>

## FWaterQuadTreeGPU::Traverse

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.h, строка 87 · prototype

```
void FWaterQuadTreeGPU::Traverse(FRDGBuilder & GraphBuilder,const FTraverseParams & Params) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355296)

<a id="sym-355300"></a>

## FWaterQuadTreeGPU::IsInitialized

Plugins/Experimental/Water/Source/Runtime/Private/WaterQuadTreeGPU.h, строка 89 · function

```
bool FWaterQuadTreeGPU::IsInitialized() const
```

AST · строки 89–89

```
89 Возвращает bInitialized
```

<a id="sym-355301"></a>

## UWaterRuntimeSettings::UWaterRuntimeSettings

Plugins/Experimental/Water/Source/Runtime/Private/WaterRuntimeSettings.cpp, строка 17 · function

```
UWaterRuntimeSettings::UWaterRuntimeSettings()
```

AST · строки 17–23

```
18 Инициализирует — : MaterialParameterCollection(FSoftObjectPath(TEXT("/Water/Materials/MPC/MPC_Water.MPC_Water"))) , DefaultWaterCollisionProfileName(TEXT("WaterBodyCollision")) , DefaultWaterInfoMaterial(FSoftObjectPath(TEXT("/Water/Materials/WaterInfo/DrawWaterInfo.DrawWaterInfo")))
21 Пустое тело функции.
```

<a id="sym-355302"></a>

## UWaterRuntimeSettings::GetCategoryName

Plugins/Experimental/Water/Source/Runtime/Private/WaterRuntimeSettings.cpp, строка 25 · function

```
FName UWaterRuntimeSettings::GetCategoryName() const
```

AST · строки 25–28

```
27 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-355303"></a>

## UWaterRuntimeSettings::GetDefaultWaterInfoMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterRuntimeSettings.cpp, строка 30 · function

```
UMaterialInterface * UWaterRuntimeSettings::GetDefaultWaterInfoMaterial() const
```

Возвращает результат DefaultWaterInfoMaterial.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает DefaultWaterInfoMaterial.LoadSynchronous()
```

<a id="sym-355304"></a>

## UWaterRuntimeSettings::PostInitProperties

Plugins/Experimental/Water/Source/Runtime/Private/WaterRuntimeSettings.cpp, строка 35 · function

```
void UWaterRuntimeSettings::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Super::PostInitProperties()
```

<a id="sym-355305"></a>

## UWaterRuntimeSettings::GetWaterBodyRiverComponentClass

Plugins/Experimental/Water/Source/Runtime/Private/WaterRuntimeSettings.cpp, строка 40 · function

```
TSubclassOf<UWaterBodyRiverComponent> UWaterRuntimeSettings::GetWaterBodyRiverComponentClass() const
```

AST · строки 40–43

```
42 Возвращает WaterBodyRiverComponentClass_DEPRECATED
```

<a id="sym-355306"></a>

## UWaterRuntimeSettings::GetWaterBodyLakeComponentClass

Plugins/Experimental/Water/Source/Runtime/Private/WaterRuntimeSettings.cpp, строка 45 · function

```
TSubclassOf<UWaterBodyLakeComponent> UWaterRuntimeSettings::GetWaterBodyLakeComponentClass() const
```

AST · строки 45–48

```
47 Возвращает WaterBodyLakeComponentClass_DEPRECATED
```

<a id="sym-355307"></a>

## UWaterRuntimeSettings::GetWaterBodyOceanComponentClass

Plugins/Experimental/Water/Source/Runtime/Private/WaterRuntimeSettings.cpp, строка 50 · function

```
TSubclassOf<UWaterBodyOceanComponent> UWaterRuntimeSettings::GetWaterBodyOceanComponentClass() const
```

AST · строки 50–53

```
52 Возвращает WaterBodyOceanComponentClass_DEPRECATED
```

<a id="sym-355308"></a>

## UWaterRuntimeSettings::GetWaterBodyCustomComponentClass

Plugins/Experimental/Water/Source/Runtime/Private/WaterRuntimeSettings.cpp, строка 55 · function

```
TSubclassOf<UWaterBodyCustomComponent> UWaterRuntimeSettings::GetWaterBodyCustomComponentClass() const
```

AST · строки 55–58

```
57 Возвращает WaterBodyCustomComponentClass_DEPRECATED
```

<a id="sym-355309"></a>

## UWaterRuntimeSettings::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterRuntimeSettings.cpp, строка 61 · function

```
void UWaterRuntimeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 61–66

```
63 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
65 Вызывает OnSettingsChange.Broadcast(this, PropertyChangedEvent.ChangeType)
```

<a id="sym-355310"></a>

## UWaterSplineComponent::UWaterSplineComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 9 · function

```
UWaterSplineComponent::UWaterSplineComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–23

```
10 Инициализирует — : USplineComponent(ObjectInitializer)
12 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
17 Вызывает ClearSplinePoints()
19 Вызывает AddPoint(FSplinePoint(0.f, FVector(0, 0, 0), FVector::ZeroVector, FVector::ZeroVector, FQuat::Identity.Rotator(), FVector(WaterSplineDefaults.DefaultWidth, WaterSplineDefaults.DefaultDepth, 1.0f), ESplinePointType::Curve), false)
20 Вызывает AddPoint(FSplinePoint(1.f, FVector(7000, -3000, 0), FVector::ZeroVector, FVector::ZeroVector, FQuat::Identity.Rotator(), FVector(WaterSplineDefaults.DefaultWidth, WaterSplineDefaults.DefaultDepth, 1.0f), ESplinePointType::Curve), false)
21 Вызывает AddPoint(FSplinePoint(2.f, FVector(6500, 6500, 0), FVector::ZeroVector, FVector::ZeroVector, FQuat::Identity.Rotator(), FVector(WaterSplineDefaults.DefaultWidth, WaterSplineDefaults.DefaultDepth, 1.0f), ESplinePointType::Curve), false)
```

<a id="sym-355311"></a>

## UWaterSplineComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 25 · function

```
void UWaterSplineComponent::PostLoad()
```

AST · строки 25–39

```
27 Вызывает Super::PostLoad()
30 Ветка препроцессора — #if WITH_EDITOR
31   Объявляет — const bool bAnythingChanged = SynchronizeWaterProperties();
```

<a id="sym-355312"></a>

## UWaterSplineComponent::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 41 · function

```
void UWaterSplineComponent::PostDuplicate(bool bDuplicateForPie)
```

AST · строки 41–53

```
43 Вызывает Super::PostDuplicate(bDuplicateForPie)
45 Ветка препроцессора — #if WITH_EDITOR
46   Если (!bDuplicateForPie)
48     Вызывает SynchronizeWaterProperties()
50     Вызывает WaterSplineDataChangedEvent.Broadcast(FOnWaterSplineDataChangedParams())
```

<a id="sym-355313"></a>

## UWaterSplineComponent::GetSplinePointsMetadata

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 55 · function

```
USplineMetadata * UWaterSplineComponent::GetSplinePointsMetadata()
```

AST · строки 55–64

```
57 Если (AWaterBody* OwningBody = GetTypedOuter<AWaterBody>())
60   Возвращает OwningBody->GetWaterBodyComponent() ? OwningBody->GetWaterBodyComponent()->GetWaterSplineMetadata() : nullptr
63 Возвращает nullptr
```

<a id="sym-355314"></a>

## UWaterSplineComponent::GetSplinePointsMetadata

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 66 · function

```
const USplineMetadata * UWaterSplineComponent::GetSplinePointsMetadata() const
```

AST · строки 66–75

```
68 Если (AWaterBody* OwningBody = GetTypedOuter<AWaterBody>())
71   Возвращает OwningBody->GetWaterBodyComponent() ? OwningBody->GetWaterBodyComponent()->GetWaterSplineMetadata() : nullptr
74 Возвращает nullptr
```

<a id="sym-355315"></a>

## UWaterSplineComponent::GetEnabledSplinePointTypes

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 77 · function

```
TArray<ESplinePointType::Type> UWaterSplineComponent::GetEnabledSplinePointTypes() const
```

AST · строки 77–86

```
79 Возвращает { ESplinePointType::Linear, ESplinePointType::Curve, ESplinePointType::CurveClamped, ESplinePointType::CurveCustomTangent }
```

<a id="sym-355316"></a>

## UWaterSplineComponent::Serialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 88 · function

```
void UWaterSplineComponent::Serialize(FArchive & Ar)
```

AST · строки 88–93

```
90 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
92 Вызывает Super::Serialize(Ar)
```

<a id="sym-355317"></a>

## UWaterSplineComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 95 · function

```
FBoxSphereBounds UWaterSplineComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 95–119

```
98 Объявляет — FBoxSphereBounds SplineBounds = Super::CalcBounds(LocalToWorld);
100 Объявляет — const UWaterSplineMetadata* Metadata = Cast<UWaterSplineMetadata>(GetSplinePointsMetadata());
101 Если (Metadata)
103   Объявляет — const int32 NumPoints = Metadata->Depth.Points.Num();
105   Объявляет — float MaxDepth = 0.0f;
106   Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
108     Записывает в MaxDepth значение FMath::Max(MaxDepth, Metadata->Depth.Points[Index].OutVal)
111   Объявляет — FBox DepthBox(FVector::ZeroVector, FVector(0, 0, -MaxDepth));
113   Возвращает SplineBounds + FBoxSphereBounds(DepthBox.TransformBy(LocalToWorld))
115 Иначе
117   Возвращает SplineBounds
```

<a id="sym-355318"></a>

## UWaterSplineComponent::K2_SynchronizeAndBroadcastDataChange

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 121 · function

```
void UWaterSplineComponent::K2_SynchronizeAndBroadcastDataChange()
```

AST · строки 121–132

```
123 Ветка препроцессора — #if WITH_EDITOR
124   Вызывает SynchronizeWaterProperties()
126   Объявляет — FPropertyChangedEvent PropertyChangedEvent(FindFProperty<FProperty>(UWaterSplineComponent::StaticClass(), TEXT("SplineCurves")), 1 << 6);
127   Объявляет — FOnWaterSplineDataChangedParams OnWaterSplineDataChangedParams(PropertyChangedEvent);
128   Записывает в OnWaterSplineDataChangedParams.bUserTriggered значение true
130   Вызывает WaterSplineDataChangedEvent.Broadcast(OnWaterSplineDataChangedParams)
```

<a id="sym-355319"></a>

## UWaterSplineComponent::CanEditChange

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 137 · function

```
bool UWaterSplineComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 137–144

```
139 Если (InProperty && InProperty->GetFName() == TEXT("bClosedLoop"))
141   Возвращает false
143 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-355320"></a>

## UWaterSplineComponent::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 146 · function

```
void UWaterSplineComponent::PostEditUndo()
```

AST · строки 146–151

```
148 Вызывает Super::PostEditUndo()
150 Вызывает WaterSplineDataChangedEvent.Broadcast(FOnWaterSplineDataChangedParams())
```

<a id="sym-355321"></a>

## UWaterSplineComponent::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 153 · function

```
void UWaterSplineComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 153–163

```
155 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
157 Вызывает SynchronizeWaterProperties()
159 Объявляет — FOnWaterSplineDataChangedParams OnWaterSplineDataChangedParams(PropertyChangedEvent);
160 Записывает в OnWaterSplineDataChangedParams.bUserTriggered значение true
162 Вызывает WaterSplineDataChangedEvent.Broadcast(OnWaterSplineDataChangedParams)
```

<a id="sym-355322"></a>

## UWaterSplineComponent::PostEditImport

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 165 · function

```
void UWaterSplineComponent::PostEditImport()
```

AST · строки 165–172

```
167 Вызывает Super::PostEditImport()
169 Вызывает SynchronizeWaterProperties()
171 Вызывает WaterSplineDataChangedEvent.Broadcast(FOnWaterSplineDataChangedParams())
```

<a id="sym-355323"></a>

## UWaterSplineComponent::ResetSpline

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 174 · function

```
void UWaterSplineComponent::ResetSpline(const TArray<FVector> & Points)
```

AST · строки 174–187

```
176 Вызывает ClearSplinePoints(false)
177 Записывает в PreviousWaterSplineDefaults значение WaterSplineDefaults
179 Перебор — for (const FVector& Point : Points)
181   Вызывает AddSplinePoint(Point, ESplineCoordinateSpace::Local, false)
184 Вызывает UpdateSpline()
185 Вызывает SynchronizeWaterProperties()
186 Вызывает WaterSplineDataChangedEvent.Broadcast(FOnWaterSplineDataChangedParams())
```

<a id="sym-355324"></a>

## UWaterSplineComponent::SynchronizeWaterProperties

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 189 · function

```
bool UWaterSplineComponent::SynchronizeWaterProperties()
```

AST с фрагментами · строки 189–281

```
191 Объявляет — const bool bFixOldProperties = GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FixUpWaterMetadata;
193 Объявляет — bool bAnythingChanged = false;
194 Объявляет — UWaterSplineMetadata* Metadata = Cast<UWaterSplineMetadata>(GetSplinePointsMetadata());
195 Если (Metadata)
197   Вызывает Metadata->Fixup(GetNumberOfSplinePoints(), this)
199   Цикл — for (int32 Point = 0; Point < GetNumberOfSplinePoints(); ++Point)
201     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!SplineCurves.Scale.Points.IsValidIndex(Point))
204     Объявляет — float Param = GetInputKeyValueAtSplinePoint(Point);
206     Вызывает SplineCurves.Scale.Points.Emplace(Param, FVector(WaterSplineDefaults.DefaultWidth, WaterSplineDefaults.DefaultDepth, 1.0f), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
208     Вызывает SynchronizeSplines()
210     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bAnythingChanged |= Metadata->PropagateDefaultValue(Point, PreviousWaterSplineDefaults, WaterSplineDefaults);
214     Объявляет — FVector Scale = GetScaleAtSplinePoint(Point);
215     Объявляет — float& DepthAtPoint = Metadata->Depth.Points[Point].OutVal;
216     Объявляет — float& WidthAtPoint = Metadata->RiverWidth.Points[Point].OutVal;
218     Если (bFixOldProperties)
220       Если (FMath::IsNearlyEqual(WidthAtPoint, 0.8f))
222         Записывает в WidthAtPoint значение WaterSplineDefaults.DefaultWidth
225       Если (FMath::IsNearlyZero(DepthAtPoint))
227         Записывает в DepthAtPoint значение WaterSplineDefaults.DefaultDepth
231     Если (Scale.X != WidthAtPoint)
233       Записывает в bAnythingChanged значение true
235       Записывает в Scale.X значение WidthAtPoint = FMath::Max(WidthAtPoint, KINDA_SMALL_NUMBER)
238     Если (Scale.Y != DepthAtPoint)
240       Записывает в bAnythingChanged значение true
243       Записывает в Scale.Y значение DepthAtPoint = FMath::Max(DepthAtPoint, KINDA_SMALL_NUMBER)
246     Вызывает SetScaleAtSplinePoint(Point, Scale, false)
249     Объявляет — auto ClampVec3 = [](const FVector& Vec3, double Min, double Max) -> FVector { FVector Result; Result.X = FMath::Clamp(Vec3.X, Min, Max); Result.Y = FMath::Clamp(Vec3.Y, Min, Max); Result.Z = FMath::Clamp(Vec3.Z, Min, Max); return Result; };
257     Объявляет — constexpr double MaxTangentValue = 1.e10L;
259     Объявляет — const FVector ArriveTangent = GetArriveTangentAtSplinePoint(Point, ESplineCoordinateSpace::Local);
260     Объявляет — const FVector LeaveTangent = GetLeaveTangentAtSplinePoint(Point, ESplineCoordinateSpace::Local);
262     Объявляет — const FVector ClampedArriveTangent = ClampVec3(ArriveTangent, -MaxTangentValue, MaxTangentValue);
263     Объявляет — const FVector ClampedLeaveTangent = ClampVec3(LeaveTangent, -MaxTangentValue, MaxTangentValue);
266     Если (!ArriveTangent.Equals(ClampedArriveTangent) || !LeaveTangent.Equals(ClampedLeaveTangent))
268       Вызывает SetTangentsAtSplinePoint(Point, ArriveTangent, LeaveTangent, ESplineCoordinateSpace::Local, false)
273 Если (bAnythingChanged)
275   Вызывает UpdateSpline()
278 Записывает в PreviousWaterSplineDefaults значение WaterSplineDefaults
280 Возвращает bAnythingChanged
```

<a id="sym-355325"></a>

## UWaterSplineComponent::SynchronizeWaterProperties::__anondf4fe9d40102

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineComponent.cpp, строка 249 · function

```
FVector UWaterSplineComponent::SynchronizeWaterProperties::__anondf4fe9d40102(const FVector& Vec3, double Min, double Max)
```

Лямбда AST · строки 249–255

```
249 Захват лямбды — []
250 Объявляет — FVector Result;
251 Записывает в Result.X значение FMath::Clamp(Vec3.X, Min, Max)
252 Записывает в Result.Y значение FMath::Clamp(Vec3.Y, Min, Max)
253 Записывает в Result.Z значение FMath::Clamp(Vec3.Z, Min, Max)
254 Возвращает Result
```

<a id="sym-355326"></a>

## UWaterSplineMetadata::UWaterSplineMetadata

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 10 · function

```
UWaterSplineMetadata::UWaterSplineMetadata(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–18

```
11 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bShouldVisualizeWaterVelocity(false) , bShouldVisualizeRiverWidth(false) , bShouldVisualizeDepth(false)
17 Пустое тело функции.
```

<a id="sym-355327"></a>

## UWaterSplineMetadata::CanEditRiverWidth

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 21 · function

```
bool UWaterSplineMetadata::CanEditRiverWidth() const
```

AST · строки 21–25

```
23 Объявляет — AWaterBody* Body = GetTypedOuter<AWaterBody>();
24 Возвращает Body && Body->GetWaterBodyType() == EWaterBodyType::River
```

<a id="sym-355328"></a>

## UWaterSplineMetadata::CanEditDepth

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 27 · function

```
bool UWaterSplineMetadata::CanEditDepth() const
```

AST · строки 27–31

```
29 Объявляет — AWaterBody* Body = GetTypedOuter<AWaterBody>();
30 Возвращает Body && Body->GetWaterBodyType() != EWaterBodyType::Lake && Body->GetWaterBodyType() != EWaterBodyType::Ocean
```

<a id="sym-355329"></a>

## UWaterSplineMetadata::CanEditVelocity

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 33 · function

```
bool UWaterSplineMetadata::CanEditVelocity() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-355330"></a>

## UWaterSplineMetadata::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 38 · function

```
void UWaterSplineMetadata::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 38–68

```
40 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
44 Объявляет — const FName ChangedPropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
45 Объявляет — const bool bIsParallelCurveProperty = ChangedPropertyName == NAME_None || ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UWaterSplineMetadata, Depth) || ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UWaterSplineMetadata, WaterVelocityScalar) || ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UWaterSplineMetadata, RiverWidth) || ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UWaterSplineMetadata, AudioIntensity);
52 Если (bIsParallelCurveProperty)
54   Если (AWaterBody* Body = GetTypedOuter<AWaterBody>())
56     Если (UWaterSplineComponent* OwningSpline = Body->GetWaterSpline())
58       Вызывает Fixup(OwningSpline->GetNumberOfSplinePoints(), OwningSpline)
63 Объявляет — FOnWaterSplineMetadataChangedParams WaterSplineMetadataChangedParams(PropertyChangedEvent);
64 Записывает в WaterSplineMetadataChangedParams.WaterSplineMetadata значение this
65 Записывает в WaterSplineMetadataChangedParams.bUserTriggered значение true
67 Вызывает OnChangeMetadata.Broadcast(WaterSplineMetadataChangedParams)
```

<a id="sym-355331"></a>

## UWaterSplineMetadata::InsertPoint

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 71 · function

```
void UWaterSplineMetadata::InsertPoint(int32 Index,float t,bool bClosedLoop)
```

AST · строки 71–127

```
73 Вызывает check(Index >= 0)
75 Вызывает Modify()
77 Объявляет — int32 NumPoints = Depth.Points.Num();
78 Объявляет — float InputKey = static_cast<float>(Index);
80 Если (Index >= NumPoints)
83   Вызывает AddPoint(InputKey)
85 Иначе
87   Объявляет — int32 PrevIndex = (bClosedLoop && Index == 0 ? NumPoints - 1 : Index - 1);
88   Объявляет — bool bHasPrevIndex = (PrevIndex >= 0 && PrevIndex < NumPoints);
90   Объявляет — float NewDepthVal = Depth.Points[Index].OutVal;
91   Объявляет — float NewWidthVal = RiverWidth.Points[Index].OutVal;
92   Объявляет — float NewVelocityVal = WaterVelocityScalar.Points[Index].OutVal;
93   Объявляет — float NewAudioVal = AudioIntensity.Points[Index].OutVal;
95   Если (bHasPrevIndex)
97     Объявляет — float PrevDepthVal = Depth.Points[PrevIndex].OutVal;
98     Объявляет — float PrevWidthVal = RiverWidth.Points[PrevIndex].OutVal;
99     Объявляет — float PrevVelocityVal = WaterVelocityScalar.Points[PrevIndex].OutVal;
100     Объявляет — float PrevAudioVal = AudioIntensity.Points[PrevIndex].OutVal;
101     Записывает в NewDepthVal значение FMath::LerpStable(PrevDepthVal, NewDepthVal, t)
102     Записывает в NewWidthVal значение FMath::LerpStable(PrevWidthVal, NewWidthVal, t)
103     Записывает в NewVelocityVal значение FMath::LerpStable(PrevVelocityVal, NewVelocityVal, t)
104     Записывает в NewAudioVal значение FMath::LerpStable(PrevAudioVal, NewAudioVal, t)
107   Объявляет — FInterpCurvePoint<float> NewDepth(InputKey, NewDepthVal);
108   Вызывает Depth.Points.Insert(NewDepth, Index)
110   Объявляет — FInterpCurvePoint<float> NewLevel(InputKey, NewWidthVal);
111   Вызывает RiverWidth.Points.Insert(NewLevel, Index)
113   Объявляет — FInterpCurvePoint<float> NewVelocity(InputKey, NewVelocityVal);
114   Вызывает WaterVelocityScalar.Points.Insert(NewVelocity, Index)
116   Объявляет — FInterpCurvePoint<float> NewAudioIntensity(InputKey, NewAudioVal);
117   Вызывает AudioIntensity.Points.Insert(NewAudioIntensity, Index)
119   Цикл — for (int32 i = Index + 1; i < Depth.Points.Num(); ++i)
121     Обновляет Depth.Points[i].InVal операцией += с 1.0f
122     Обновляет RiverWidth.Points[i].InVal операцией += с 1.0f
123     Обновляет WaterVelocityScalar.Points[i].InVal операцией += с 1.0f
124     Обновляет AudioIntensity.Points[i].InVal операцией += с 1.0f
```

<a id="sym-355332"></a>

## UWaterSplineMetadata::UpdatePoint

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 129 · function

```
void UWaterSplineMetadata::UpdatePoint(int32 Index,float t,bool bClosedLoop)
```

AST · строки 129–159

```
131 Объявляет — const int32 NumPoints = Depth.Points.Num();
132 Вызывает check(Index >= 0 && Index < NumPoints)
134 Объявляет — int32 PrevIndex = (bClosedLoop && Index == 0 ? NumPoints - 1 : Index - 1);
135 Объявляет — int32 NextIndex = (bClosedLoop && Index + 1 > NumPoints ? 0 : Index + 1);
137 Объявляет — bool bHasPrevIndex = (PrevIndex >= 0 && PrevIndex < NumPoints);
138 Объявляет — bool bHasNextIndex = (NextIndex >= 0 && NextIndex < NumPoints);
140 Вызывает Modify()
142 Если (bHasPrevIndex && bHasNextIndex)
144   Объявляет — float PrevDepthVal = Depth.Points[PrevIndex].OutVal;
145   Объявляет — float PrevWidthVal = RiverWidth.Points[PrevIndex].OutVal;
146   Объявляет — float PrevVelocityVal = WaterVelocityScalar.Points[PrevIndex].OutVal;
147   Объявляет — float PrevAudioIntensityVal = AudioIntensity.Points[PrevIndex].OutVal;
149   Объявляет — float NextDepthVal = Depth.Points[NextIndex].OutVal;
150   Объявляет — float NextWidthVal = RiverWidth.Points[NextIndex].OutVal;
151   Объявляет — float NextVelocityVal = WaterVelocityScalar.Points[NextIndex].OutVal;
152   Объявляет — float NextAudioIntensityVal = AudioIntensity.Points[NextIndex].OutVal;
154   Записывает в Depth.Points[Index].OutVal значение FMath::LerpStable(PrevDepthVal, NextDepthVal, t)
155   Записывает в RiverWidth.Points[Index].OutVal значение FMath::LerpStable(PrevWidthVal, NextWidthVal, t)
156   Записывает в WaterVelocityScalar.Points[Index].OutVal значение FMath::LerpStable(PrevVelocityVal, NextVelocityVal, t)
157   Записывает в AudioIntensity.Points[Index].OutVal значение FMath::LerpStable(PrevAudioIntensityVal, NextAudioIntensityVal, t)
```

<a id="sym-355333"></a>

## UWaterSplineMetadata::AddPoint

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 161 · function

```
void UWaterSplineMetadata::AddPoint(float InputKey)
```

AST · строки 161–195

```
163 Вызывает Modify()
165 Объявляет — float NewDepthVal = 0;
166 Объявляет — float NewRiverWidthVal = 0;
167 Объявляет — float NewWaterVelocityVal = 0;
168 Объявляет — float NewAudioVal = 0;
170 Если (AWaterBody* Body = GetTypedOuter<AWaterBody>())
172   Объявляет — const FWaterSplineCurveDefaults& Defaults = Body->GetWaterSpline()->WaterSplineDefaults;
173   Записывает в NewDepthVal значение Defaults.DefaultDepth
174   Записывает в NewRiverWidthVal значение Defaults.DefaultWidth
175   Записывает в NewWaterVelocityVal значение Defaults.DefaultVelocity
176   Записывает в NewAudioVal значение Defaults.DefaultAudioIntensity
180 Объявляет — int Index = Depth.Points.Num() - 1;
182 Если (Index >= 0)
184   Записывает в NewDepthVal значение Depth.Points[Index].OutVal
185   Записывает в NewRiverWidthVal значение RiverWidth.Points[Index].OutVal
186   Записывает в NewWaterVelocityVal значение WaterVelocityScalar.Points[Index].OutVal
187   Записывает в NewAudioVal значение AudioIntensity.Points[Index].OutVal
190 Объявляет — float NewInputKey = static_cast<float>(++Index);
191 Вызывает Depth.Points.Emplace(NewInputKey, NewDepthVal)
192 Вызывает RiverWidth.Points.Emplace(NewInputKey, NewRiverWidthVal)
193 Вызывает WaterVelocityScalar.Points.Emplace(NewInputKey, NewWaterVelocityVal)
194 Вызывает AudioIntensity.Points.Emplace(NewInputKey, NewAudioVal)
```

<a id="sym-355334"></a>

## UWaterSplineMetadata::RemovePoint

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 197 · function

```
void UWaterSplineMetadata::RemovePoint(int32 Index)
```

AST · строки 197–214

```
199 Вызывает check(Index < Depth.Points.Num())
201 Вызывает Modify()
202 Вызывает Depth.Points.RemoveAt(Index)
203 Вызывает RiverWidth.Points.RemoveAt(Index)
204 Вызывает WaterVelocityScalar.Points.RemoveAt(Index)
205 Вызывает AudioIntensity.Points.RemoveAt(Index)
207 Цикл — for (int32 i = Index; i < Depth.Points.Num(); ++i)
209   Обновляет Depth.Points[i].InVal операцией -= с 1.0f
210   Обновляет RiverWidth.Points[i].InVal операцией -= с 1.0f
211   Обновляет WaterVelocityScalar.Points[i].InVal операцией -= с 1.0f
212   Обновляет AudioIntensity.Points[i].InVal операцией -= с 1.0f
```

<a id="sym-355335"></a>

## UWaterSplineMetadata::DuplicatePoint

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 216 · function

```
void UWaterSplineMetadata::DuplicatePoint(int32 Index)
```

AST · строки 216–233

```
218 Вызывает check(Index < Depth.Points.Num())
220 Вызывает Modify()
221 Вызывает Depth.Points.Insert(FInterpCurvePoint<float>(Depth.Points[Index]), Index)
222 Вызывает RiverWidth.Points.Insert(FInterpCurvePoint<float>(RiverWidth.Points[Index]), Index)
223 Вызывает WaterVelocityScalar.Points.Insert(FInterpCurvePoint<float>(WaterVelocityScalar.Points[Index]), Index)
224 Вызывает AudioIntensity.Points.Insert(FInterpCurvePoint<float>(AudioIntensity.Points[Index]), Index)
226 Цикл — for (int32 i = Index + 1; i < Depth.Points.Num(); ++i)
228   Обновляет Depth.Points[i].InVal операцией += с 1.0f
229   Обновляет RiverWidth.Points[i].InVal операцией += с 1.0f
230   Обновляет WaterVelocityScalar.Points[i].InVal операцией += с 1.0f
231   Обновляет AudioIntensity.Points[i].InVal операцией += с 1.0f
```

<a id="sym-355336"></a>

## UWaterSplineMetadata::CopyPoint

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 235 · function

```
void UWaterSplineMetadata::CopyPoint(const USplineMetadata * FromSplineMetadata,int32 FromIndex,int32 ToIndex)
```

AST · строки 235–250

```
237 Вызывает check(FromSplineMetadata != nullptr)
239 Если (const UWaterSplineMetadata* FromMetadata = Cast<UWaterSplineMetadata>(FromSplineMetadata))
241   Вызывает check(ToIndex < Depth.Points.Num())
242   Вызывает check(FromIndex < FromMetadata->Depth.Points.Num())
244   Вызывает Modify()
245   Записывает в Depth.Points[ToIndex].OutVal значение FromMetadata->Depth.Points[FromIndex].OutVal
246   Записывает в RiverWidth.Points[ToIndex].OutVal значение FromMetadata->RiverWidth.Points[FromIndex].OutVal
247   Записывает в WaterVelocityScalar.Points[ToIndex].OutVal значение FromMetadata->WaterVelocityScalar.Points[FromIndex].OutVal
248   Записывает в AudioIntensity.Points[ToIndex].OutVal значение FromMetadata->AudioIntensity.Points[FromIndex].OutVal
```

<a id="sym-355337"></a>

## UWaterSplineMetadata::Reset

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 252 · function

```
void UWaterSplineMetadata::Reset(int32 NumPoints)
```

AST · строки 252–259

```
254 Вызывает Modify()
255 Вызывает Depth.Points.Reset(NumPoints)
256 Вызывает RiverWidth.Points.Reset(NumPoints)
257 Вызывает WaterVelocityScalar.Points.Reset(NumPoints)
258 Вызывает AudioIntensity.Points.Reset(NumPoints)
```

<a id="sym-355338"></a>

## FixupCurve

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 263 · function

```
void FixupCurve(FInterpCurve<T> & Curve,const T & DefaultValue,int32 NumPoints)
```

AST · строки 263–283

```
266 Цикл — for (int32 PointIndex = 0; PointIndex < Curve.Points.Num(); PointIndex++)
268   Объявляет — float InVal = PointIndex;
269   Записывает в Curve.Points[PointIndex].InVal значение InVal
272 Цикл с условием — while (Curve.Points.Num() < NumPoints)
275   Объявляет — float InVal = Curve.Points.Num() > 0 ? Curve.Points[Curve.Points.Num() - 1].InVal + 1.0f : 0.0f;
276   Вызывает Curve.Points.Add(FInterpCurvePoint<T>(InVal, DefaultValue))
279 Если (Curve.Points.Num() > NumPoints)
281   Вызывает Curve.Points.RemoveAt(NumPoints, Curve.Points.Num()-NumPoints)
```

<a id="sym-355339"></a>

## PropagateDefaultValueIfChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 286 · function

```
bool PropagateDefaultValueIfChanged(FInterpCurve<T> & Curve,const T & PreviousDefaultValue,const T & NewDefaultValue,int32 PointIndex)
```

AST · строки 286–295

```
288 Если (FMath::IsNearlyEqual(Curve.Points[PointIndex].OutVal, PreviousDefaultValue) && !FMath::IsNearlyEqual(PreviousDefaultValue, NewDefaultValue))
290   Записывает в Curve.Points[PointIndex].OutVal значение NewDefaultValue
291   Возвращает true
294 Возвращает false
```

<a id="sym-355340"></a>

## UWaterSplineMetadata::Fixup

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 299 · function

```
void UWaterSplineMetadata::Fixup(int32 NumPoints,USplineComponent * SplineComp)
```

AST · строки 299–308

```
301 Объявляет — const FWaterSplineCurveDefaults& Defaults = CastChecked<UWaterSplineComponent>(SplineComp)->WaterSplineDefaults;
302 Ветка препроцессора — #if WITH_EDITORONLY_DATA
303   Вызывает FixupCurve(Depth, Defaults.DefaultDepth, NumPoints)
304   Вызывает FixupCurve(RiverWidth, Defaults.DefaultWidth, NumPoints)
305   Вызывает FixupCurve(WaterVelocityScalar, Defaults.DefaultVelocity, NumPoints)
306   Вызывает FixupCurve(AudioIntensity, Defaults.DefaultAudioIntensity, NumPoints)
```

<a id="sym-355341"></a>

## UWaterSplineMetadata::PropagateDefaultValue

Plugins/Experimental/Water/Source/Runtime/Private/WaterSplineMetadata.cpp, строка 310 · function

```
bool UWaterSplineMetadata::PropagateDefaultValue(int32 PointIndex,const FWaterSplineCurveDefaults & PreviousDefaults,const FWaterSplineCurveDefaults & NewDefaults)
```

AST · строки 310–321

```
312 Объявляет — bool bAnythingChanged = false;
313 Ветка препроцессора — #if WITH_EDITORONLY_DATA
314   Обновляет bAnythingChanged операцией |= с PropagateDefaultValueIfChanged(Depth, PreviousDefaults.DefaultDepth, NewDefaults.DefaultDepth, PointIndex)
315   Обновляет bAnythingChanged операцией |= с PropagateDefaultValueIfChanged(RiverWidth, PreviousDefaults.DefaultWidth, NewDefaults.DefaultWidth, PointIndex)
316   Обновляет bAnythingChanged операцией |= с PropagateDefaultValueIfChanged(WaterVelocityScalar, PreviousDefaults.DefaultVelocity, NewDefaults.DefaultVelocity, PointIndex)
317   Обновляет bAnythingChanged операцией |= с PropagateDefaultValueIfChanged(AudioIntensity, PreviousDefaults.DefaultAudioIntensity, NewDefaults.DefaultAudioIntensity, PointIndex)
320 Возвращает bAnythingChanged
```

<a id="sym-355342"></a>

## UWaterSubsystem::UWaterSubsystem

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 179 · function

```
UWaterSubsystem::UWaterSubsystem()
```

AST · строки 179–202

```
181 Записывает в SmoothedWorldTimeSeconds значение 0.f
182 Записывает в NonSmoothedWorldTimeSeconds значение 0.f
183 Записывает в PrevWorldTimeSeconds значение 0.f
184 Записывает в bUnderWaterForAudio значение false
185 Записывает в bPauseWaveTime значение false
187 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UStaticMesh> LakeMesh; ConstructorHelpers::FObjectFinderOptional<UStaticMesh> RiverMesh; FConstructorStatics() : LakeMesh(TEXT("/Water/Meshes/LakeMesh.LakeMesh")) , RiverMesh(TEXT("/Water/Meshes/RiverMesh.RiverMesh")) { } }
198 Объявляет — static FConstructorStatics ConstructorStatics;
200 Записывает в DefaultLakeMesh значение ConstructorStatics.LakeMesh.Get()
201 Записывает в DefaultRiverMesh значение ConstructorStatics.RiverMesh.Get()
```

<a id="sym-355343"></a>

## UWaterSubsystem::UWaterSubsystem::FConstructorStatics::FConstructorStatics

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 192 · function

```
UWaterSubsystem::UWaterSubsystem::FConstructorStatics::FConstructorStatics()
```

AST · строки 192–196

```
193 Инициализирует — : LakeMesh(TEXT("/Water/Meshes/LakeMesh.LakeMesh")) , RiverMesh(TEXT("/Water/Meshes/RiverMesh.RiverMesh"))
195 Пустое тело функции.
```

<a id="sym-355344"></a>

## UWaterSubsystem::GetWaterSubsystem

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 204 · function

```
UWaterSubsystem * UWaterSubsystem::GetWaterSubsystem(const UWorld * InWorld)
```

AST · строки 204–212

```
206 Если (InWorld)
208   Возвращает InWorld->GetSubsystem<UWaterSubsystem>()
211 Возвращает nullptr
```

<a id="sym-355345"></a>

## UWaterSubsystem::GetWaterBodyManager

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 214 · function

```
FWaterBodyManager * UWaterSubsystem::GetWaterBodyManager(const UWorld * InWorld)
```

AST · строки 214–222

```
216 Если (UWaterSubsystem* Subsystem = GetWaterSubsystem(InWorld))
218   Возвращает &Subsystem->WaterBodyManager
221 Возвращает nullptr
```

<a id="sym-355346"></a>

## UWaterSubsystem::GetWaterViewExtension

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 224 · function

```
FWaterViewExtension * UWaterSubsystem::GetWaterViewExtension(const UWorld * InWorld)
```

AST · строки 224–231

```
226 Если (FWaterBodyManager* Manager = GetWaterBodyManager(InWorld))
228   Возвращает Manager->GetWaterViewExtension()
230 Возвращает {}
```

<a id="sym-355347"></a>

## UWaterSubsystem::GetWaterViewExtensionWeakPtr

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 233 · function

```
TWeakPtr<FWaterViewExtension,ESPMode::ThreadSafe> UWaterSubsystem::GetWaterViewExtensionWeakPtr(const UWorld * InWorld)
```

AST · строки 233–240

```
235 Если (FWaterBodyManager* Manager = GetWaterBodyManager(InWorld))
237   Возвращает Manager->GetWaterViewExtensionWeakPtr()
239 Возвращает {}
```

<a id="sym-355348"></a>

## UWaterSubsystem::Tick

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 242 · function

```
void UWaterSubsystem::Tick(float DeltaTime)
```

AST · строки 242–274

```
244 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterSubsystem::Tick)
246 Вызывает Super::Tick(DeltaTime)
248 Вызывает check(GetWorld() != nullptr)
249 Если (FreezeWaves == 0 && bPauseWaveTime == false)
251   Обновляет NonSmoothedWorldTimeSeconds операцией += с DeltaTime
254 Объявляет — float MPCTime = GetWaterTimeSeconds();
255 Вызывает SetMPCTime(MPCTime, PrevWorldTimeSeconds)
256 Записывает в PrevWorldTimeSeconds значение MPCTime
258 Вызывает WaterBodyManager.ForEachWaterZone([](AWaterZone* WaterZoneActor) { WaterZoneActor->Update(); return true; })
264 Если (!bUnderWaterForAudio && CachedDepthUnderwater > 0.0f)
266   Записывает в bUnderWaterForAudio значение true
267   Вызывает OnCameraUnderwaterStateChanged.Broadcast(bUnderWaterForAudio, CachedDepthUnderwater)
269 Иначе
269   Если (bUnderWaterForAudio && CachedDepthUnderwater <= 0.0f)
271     Записывает в bUnderWaterForAudio значение false
272     Вызывает OnCameraUnderwaterStateChanged.Broadcast(bUnderWaterForAudio, CachedDepthUnderwater)
```

<a id="sym-355349"></a>

## UWaterSubsystem::Tick::__anon7df7bfe50102

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 259 · function

```
UWaterSubsystem::Tick::__anon7df7bfe50102(AWaterZone* WaterZoneActor)
```

Лямбда AST · строки 259–262

```
258 Захват лямбды — []
260 Вызывает WaterZoneActor->Update()
261 Возвращает true
```

<a id="sym-355350"></a>

## UWaterSubsystem::GetStatId

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 276 · function

```
TStatId UWaterSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UWaterSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UWaterSubsystem, STATGROUP_Tickables)
```

<a id="sym-355351"></a>

## UWaterSubsystem::DoesSupportWorldType

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 281 · function

```
bool UWaterSubsystem::DoesSupportWorldType(EWorldType::Type WorldType) const
```

AST · строки 281–292

```
283 Ветка препроцессора — #if WITH_EDITOR
285   Если (WorldType == EWorldType::EditorPreview)
287     Возвращает bAllowWaterSubsystemOnPreviewWorld
291 Возвращает WorldType == EWorldType::Game || WorldType == EWorldType::Editor || WorldType == EWorldType::PIE
```

<a id="sym-355352"></a>

## UWaterSubsystem::Initialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 294 · function

```
void UWaterSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 294–335

```
296 Вызывает Super::Initialize(Collection)
298 Объявляет — UWorld* World = GetWorld();
299 Вызывает check(World != nullptr)
301 Вызывает WaterBodyManager.Initialize(World)
303 Записывает в bUsingSmoothedTime значение false
304 Объявляет — FConsoleVariableDelegate NotifyWaterScalabilityChanged = FConsoleVariableDelegate::CreateUObject(this, &UWaterSubsystem::NotifyWaterScalabilityChangedInternal);
305 Вызывает CVarShallowWaterSim->SetOnChangedCallback(NotifyWaterScalabilityChanged)
306 Вызывает CVarShallowWaterSimulationRenderTargetSize->SetOnChangedCallback(NotifyWaterScalabilityChanged)
308 Объявляет — FConsoleVariableDelegate NotifyWaterVisibilityChanged = FConsoleVariableDelegate::CreateUObject(this, &UWaterSubsystem::NotifyWaterVisibilityChangedInternal);
309 Вызывает CVarWaterEnabled->SetOnChangedCallback(NotifyWaterVisibilityChanged)
310 Вызывает CVarWaterMeshEnabled->SetOnChangedCallback(NotifyWaterVisibilityChanged)
311 Вызывает CVarWaterMeshEnableRendering->SetOnChangedCallback(NotifyWaterVisibilityChanged)
313 Ветка препроцессора — #if WITH_EDITOR
314   Вызывает GetDefault<UWaterRuntimeSettings>()->OnSettingsChange.AddUObject(this, &UWaterSubsystem::ApplyRuntimeSettings)
316 Вызывает ApplyRuntimeSettings(GetDefault<UWaterRuntimeSettings>(), EPropertyChangeType::ValueSet)
318 Записывает в UnderwaterPostProcessVolume значение NewObject<UUnderwaterPostProcessVolume>(this)
320 Вызывает World->OnBeginPostProcessSettings.AddUObject(this, &UWaterSubsystem::ComputeUnderwaterPostProcess)
321 Вызывает World->AddPostProcessVolume(UnderwaterPostProcessVolume)
323 Объявляет — FActorSpawnParameters SpawnInfo;
324 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
325 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
327 Ветка препроцессора — #if WITH_EDITOR
329   Записывает в SpawnInfo.bHideFromSceneOutliner значение true
333 Записывает в BuoyancyManager значение World->SpawnActor<ABuoyancyManager>(SpawnInfo)
```

<a id="sym-355353"></a>

## UWaterSubsystem::PostInitialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 337 · function

```
void UWaterSubsystem::PostInitialize()
```

AST · строки 337–350

```
339 Вызывает Super::PostInitialize()
341 Объявляет — UWorld* World = GetWorld();
342 Вызывает check(World)
344 Ветка препроцессора — #if WITH_EDITOR
345   Если (GEngine)
347     Вызывает GEngine->OnActorMoved().AddUObject(this, &UWaterSubsystem::OnActorMoved)
```

<a id="sym-355354"></a>

## UWaterSubsystem::Deinitialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 352 · function

```
void UWaterSubsystem::Deinitialize()
```

AST · строки 352–386

```
354 Объявляет — UWorld* World = GetWorld();
355 Вызывает check(World != nullptr)
357 Ветка препроцессора — #if WITH_EDITOR
358   Если (GEngine)
360     Вызывает GEngine->OnActorMoved().RemoveAll(this)
364 Если (OnMarkRenderStateDirtyHandle.IsValid())
366   Вызывает UActorComponent::MarkRenderStateDirtyEvent.Remove(OnMarkRenderStateDirtyHandle)
369 Объявляет — FConsoleVariableDelegate NullCallback;
370 Вызывает CVarShallowWaterSimulationRenderTargetSize->SetOnChangedCallback(NullCallback)
371 Вызывает CVarShallowWaterSim->SetOnChangedCallback(NullCallback)
372 Вызывает CVarWaterEnabled->SetOnChangedCallback(NullCallback)
373 Вызывает CVarWaterMeshEnabled->SetOnChangedCallback(NullCallback)
374 Вызывает CVarWaterMeshEnableRendering->SetOnChangedCallback(NullCallback)
376 Вызывает World->OnBeginPostProcessSettings.RemoveAll(this)
377 Вызывает World->RemovePostProcessVolume(UnderwaterPostProcessVolume)
379 Вызывает WaterBodyManager.Deinitialize()
381 Ветка препроцессора — #if WITH_EDITOR
382   Вызывает GetDefault<UWaterRuntimeSettings>()->OnSettingsChange.RemoveAll(this)
385 Вызывает Super::Deinitialize()
```

<a id="sym-355355"></a>

## UWaterSubsystem::ApplyRuntimeSettings

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 388 · function

```
void UWaterSubsystem::ApplyRuntimeSettings(const UWaterRuntimeSettings * Settings,EPropertyChangeType::Type ChangeType)
```

AST · строки 388–414

```
390 Объявляет — UWorld* World = GetWorld();
391 Вызывает check(World != nullptr)
392 Записывает в UnderwaterTraceChannel значение Settings->CollisionChannelForWaterTraces
393 Записывает в MaterialParameterCollection значение Settings->MaterialParameterCollection.LoadSynchronous()
395 Ветка препроцессора — #if WITH_EDITOR
398   Вызывает WaterBodyManager.ForEachWaterBodyComponent([](UWaterBodyComponent* Component) { Component->UpdateWaterSpriteComponent(); return true; })
404   Цикл — for (TActorIterator<AWaterBodyIsland> ActorItr(World); ActorItr; ++ActorItr)
406     Вызывает (*ActorItr)->UpdateActorIcon()
409   Цикл — for (TActorIterator<AWaterBodyExclusionVolume> ActorItr(World); ActorItr; ++ActorItr)
411     Вызывает (*ActorItr)->UpdateActorIcon()
```

<a id="sym-355356"></a>

## UWaterSubsystem::ApplyRuntimeSettings::__anon7df7bfe50202

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 399 · function

```
UWaterSubsystem::ApplyRuntimeSettings::__anon7df7bfe50202(UWaterBodyComponent* Component)
```

Лямбда AST · строки 399–402

```
398 Захват лямбды — []
400 Вызывает Component->UpdateWaterSpriteComponent()
401 Возвращает true
```

<a id="sym-355357"></a>

## UWaterSubsystem::OnMarkRenderStateDirty

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 417 · function

```
void UWaterSubsystem::OnMarkRenderStateDirty(UActorComponent & Component)
```

AST · строки 417–427

```
419 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterSubsystem::OnMarkRenderStateDirty)
421 Объявляет — const AActor* ComponentOwner = Component.GetOwner();
423 Если (WaterTerrainActors.Find(ComponentOwner) != nullptr)
425   Вызывает OnWaterTerrainActorChanged(ComponentOwner)
```

<a id="sym-355358"></a>

## UWaterSubsystem::OnWaterTerrainActorChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 429 · function

```
void UWaterSubsystem::OnWaterTerrainActorChanged(const AActor * TerrainActor)
```

AST · строки 429–456

```
431 Объявляет — TArray<TWeakObjectPtr<UWaterTerrainComponent>, TInlineAllocator<4>> WaterTerrainComponentPtrs;
432 Вызывает WaterTerrainActors.MultiFind(TerrainActor, WaterTerrainComponentPtrs)
434 Вызывает check(TerrainActor != nullptr && TerrainActor->GetWorld() == GetWorld())
436 Перебор — for (TWeakObjectPtr<UWaterTerrainComponent> WaterTerrainComponentPtr : WaterTerrainComponentPtrs)
438   Если (!WaterTerrainComponentPtr.IsValid())
440     Переходит к следующей итерации — continue;
443   Если (const UWaterTerrainComponent* WaterTerrainComponent = WaterTerrainComponentPtr.Get())
445     Объявляет — const FBox2D TerrainBounds = WaterTerrainComponent->GetTerrainBounds();
446     Перебор — for (AWaterZone* WaterZone : TActorRange<AWaterZone>(GetWorld()))
448       Если (WaterTerrainComponent->AffectsWaterZone(WaterZone))
450         Вызывает WaterZone->MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, TerrainBounds, TerrainActor)
```

<a id="sym-355359"></a>

## UWaterSubsystem::OnActorMoved

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 459 · function

```
void UWaterSubsystem::OnActorMoved(AActor * MovedActor)
```

AST · строки 459–467

```
461 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWaterSubsystem::OnActorMoved)
463 Если (WaterTerrainActors.Find(MovedActor) != nullptr)
465   Вызывает OnWaterTerrainActorChanged(MovedActor)
```

<a id="sym-355360"></a>

## UWaterSubsystem::IsShallowWaterSimulationEnabled

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 470 · function

```
bool UWaterSubsystem::IsShallowWaterSimulationEnabled() const
```

Результат определяет оператор != для левого операнда ShallowWaterSim и правого операнда 0.

AST · строки 470–473

```
472 Возвращает ShallowWaterSim != 0
```

<a id="sym-355361"></a>

## UWaterSubsystem::IsUnderwaterPostProcessEnabled

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 475 · function

```
bool UWaterSubsystem::IsUnderwaterPostProcessEnabled() const
```

Результат определяет оператор != для левого операнда EnableUnderwaterPostProcess и правого операнда 0.

AST · строки 475–478

```
477 Возвращает EnableUnderwaterPostProcess != 0
```

<a id="sym-355362"></a>

## UWaterSubsystem::GetUnderwaterCollisionTraceDistance

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 480 · function

```
float UWaterSubsystem::GetUnderwaterCollisionTraceDistance()
```

AST · строки 480–483

```
482 Возвращает UnderwaterCollisionTraceDistance
```

<a id="sym-355363"></a>

## UWaterSubsystem::GetUnderwaterPreciseTraceDistance

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 485 · function

```
float UWaterSubsystem::GetUnderwaterPreciseTraceDistance()
```

AST · строки 485–488

```
487 Возвращает UnderwaterCollisionPreciseTraceDistance
```

<a id="sym-355364"></a>

## UWaterSubsystem::GetShallowWaterMaxDynamicForces

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 490 · function

```
int32 UWaterSubsystem::GetShallowWaterMaxDynamicForces()
```

AST · строки 490–493

```
492 Возвращает ShallowWaterSimulationMaxDynamicForces
```

<a id="sym-355365"></a>

## UWaterSubsystem::GetShallowWaterMaxImpulseForces

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 495 · function

```
int32 UWaterSubsystem::GetShallowWaterMaxImpulseForces()
```

AST · строки 495–498

```
497 Возвращает ShallowWaterSimulationMaxImpulseForces
```

<a id="sym-355366"></a>

## UWaterSubsystem::GetShallowWaterSimulationRenderTargetSize

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 500 · function

```
int32 UWaterSubsystem::GetShallowWaterSimulationRenderTargetSize()
```

AST · строки 500–503

```
502 Возвращает ShallowWaterSimulationRenderTargetSize
```

<a id="sym-355367"></a>

## UWaterSubsystem::IsWaterRenderingEnabled

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 505 · function

```
bool UWaterSubsystem::IsWaterRenderingEnabled() const
```

Возвращает результат FWaterUtils::IsWaterEnabled с аргументами /*bIsRenderThread = */ false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает FWaterUtils::IsWaterEnabled(/*bIsRenderThread = */ false)
```

<a id="sym-355368"></a>

## UWaterSubsystem::GetWaterTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 510 · function

```
float UWaterSubsystem::GetWaterTimeSeconds() const
```

AST · строки 510–525

```
512 Если (OverrideWavesTime >= 0.0f)
514   Возвращает OverrideWavesTime
517 Если (UWorld* World = GetWorld())
519   Если (World->IsGameWorld() && bUsingSmoothedTime)
521     Возвращает GetSmoothedWorldTimeSeconds()
524 Возвращает NonSmoothedWorldTimeSeconds
```

<a id="sym-355369"></a>

## UWaterSubsystem::GetSmoothedWorldTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 527 · function

```
float UWaterSubsystem::GetSmoothedWorldTimeSeconds() const
```

Выбирает возвращаемое выражение по условию bUsingOverrideWorldTimeSeconds. При истинном условии вычисляется OverrideWorldTimeSeconds, при ложном — SmoothedWorldTimeSeconds.

AST · строки 527–530

```
529 Возвращает bUsingOverrideWorldTimeSeconds ? OverrideWorldTimeSeconds : SmoothedWorldTimeSeconds
```

<a id="sym-355370"></a>

## UWaterSubsystem::PrintToWaterLog

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 532 · function

```
void UWaterSubsystem::PrintToWaterLog(const FString & Message,bool bWarning)
```

AST · строки 532–542

```
534 Если (bWarning)
536   Вызывает UE_LOGF(LogWater, Warning, "%ls", *Message)
538 Иначе
540   Вызывает UE_LOGF(LogWater, Log, "%ls", *Message)
```

<a id="sym-355371"></a>

## UWaterSubsystem::SetSmoothedWorldTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 544 · function

```
void UWaterSubsystem::SetSmoothedWorldTimeSeconds(float InTime)
```

AST · строки 544–551

```
546 Записывает в bUsingSmoothedTime значение true
547 Если (FreezeWaves == 0)
549   Записывает в SmoothedWorldTimeSeconds значение InTime
```

<a id="sym-355372"></a>

## UWaterSubsystem::SetOverrideSmoothedWorldTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 554 · function

```
void UWaterSubsystem::SetOverrideSmoothedWorldTimeSeconds(float InTime)
```

Выполняет присваивание OverrideWorldTimeSeconds из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 554–557

```
556 Записывает в OverrideWorldTimeSeconds значение InTime
```

<a id="sym-355373"></a>

## UWaterSubsystem::SetShouldOverrideSmoothedWorldTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 559 · function

```
void UWaterSubsystem::SetShouldOverrideSmoothedWorldTimeSeconds(bool bOverride)
```

Выполняет присваивание bUsingOverrideWorldTimeSeconds из bOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 559–562

```
561 Записывает в bUsingOverrideWorldTimeSeconds значение bOverride
```

<a id="sym-355374"></a>

## UWaterSubsystem::SetShouldPauseWaveTime

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 564 · function

```
void UWaterSubsystem::SetShouldPauseWaveTime(bool bInPauseWaveTime)
```

Выполняет присваивание bPauseWaveTime из bInPauseWaveTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 564–567

```
566 Записывает в bPauseWaveTime значение bInPauseWaveTime
```

<a id="sym-355375"></a>

## UWaterSubsystem::SetOceanFloodHeight

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 569 · function

```
void UWaterSubsystem::SetOceanFloodHeight(float InFloodHeight)
```

AST · строки 569–593

```
571 Если (UWorld* World = GetWorld())
573   Объявляет — const float ClampedFloodHeight = FMath::Max(0.0f, InFloodHeight);
575   Если (FloodHeight != ClampedFloodHeight)
577     Записывает в FloodHeight значение ClampedFloodHeight
578     Вызывает MarkAllWaterZonesForRebuild(EWaterZoneRebuildFlags::All, /* DebugRequestingObject = */ this)
581     Если (OceanBodyComponent.IsValid())
583       Вызывает OceanBodyComponent->SetHeightOffset(InFloodHeight)
586     Вызывает WaterBodyManager.ForEachWaterBodyComponent([this](UWaterBodyComponent* WaterBodyComponent) { WaterBodyComponent->UpdateMaterialInstances(); return true; })
```

<a id="sym-355376"></a>

## UWaterSubsystem::SetOceanFloodHeight::__anon7df7bfe50302

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 587 · function

```
UWaterSubsystem::SetOceanFloodHeight::__anon7df7bfe50302(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 587–590

```
586 Захват лямбды — [this]
588 Вызывает WaterBodyComponent->UpdateMaterialInstances()
589 Возвращает true
```

<a id="sym-355377"></a>

## UWaterSubsystem::GetOceanBaseHeight

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 595 · function

```
float UWaterSubsystem::GetOceanBaseHeight() const
```

AST · строки 595–603

```
597 Если (OceanBodyComponent.IsValid())
599   Возвращает OceanBodyComponent->GetComponentLocation().Z
602 Возвращает TNumericLimits<float>::Lowest()
```

<a id="sym-355378"></a>

## UWaterSubsystem::MarkAllWaterZonesForRebuild

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 605 · function

```
void UWaterSubsystem::MarkAllWaterZonesForRebuild(EWaterZoneRebuildFlags RebuildFlags,const UObject * DebugRequestingObject)
```

AST · строки 605–614

```
607 Если (UWorld* World = GetWorld())
609   Перебор — for (AWaterZone* WaterZone : TActorRange<AWaterZone>(World))
611     Вызывает WaterZone->MarkForRebuild(RebuildFlags, DebugRequestingObject)
```

<a id="sym-355379"></a>

## UWaterSubsystem::MarkWaterZonesInRegionForRebuild

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 616 · function

```
void UWaterSubsystem::MarkWaterZonesInRegionForRebuild(const FBox2D & InUpdateRegion,EWaterZoneRebuildFlags InRebuildFlags,const UObject * DebugRequestingObject)
```

AST · строки 616–630

```
618 Если (UWorld* World = GetWorld())
620   Перебор — for (AWaterZone* WaterZone : TActorRange<AWaterZone>(World))
622     Объявляет — const FBox2D WaterZoneBounds = WaterZone->GetZoneBounds2D();
624     Если (WaterZoneBounds.Intersect(InUpdateRegion))
626       Вызывает WaterZone->MarkForRebuild(InRebuildFlags, InUpdateRegion, DebugRequestingObject)
```

<a id="sym-355380"></a>

## UWaterSubsystem::FindWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 632 · function

```
TSoftObjectPtr<AWaterZone> UWaterSubsystem::FindWaterZone(const UWorld * World,const FBox2D & Bounds,const TSoftObjectPtr<const ULevel> PreferredLevel)
```

AST · строки 632–706

```
634 Если (!World)
636   Возвращает {}
640 Объявляет — TMap<TSoftObjectPtr<AWaterZone>, int32> ViableZones;
642 Ветка препроцессора — #if WITH_EDITOR
644   Если (GEditor && !World->IsGameWorld())
646     Если (UWorldPartition* WorldPartition = World->GetWorldPartition(); WorldPartition && WorldPartition->IsInitialized())
648       Объявляет — const FBox Bounds3D(FVector(Bounds.Min.X, Bounds.Min.Y, -HALF_WORLD_MAX), FVector(Bounds.Max.X, Bounds.Max.Y, HALF_WORLD_MAX));
649       Вызывает FWorldPartitionHelpers::ForEachIntersectingActorDescInstance<AWaterZone>(WorldPartition, Bounds3D, [&Bounds, &ViableZones](const FWorldPartitionActorDescInstance* ActorDescInstance) { FWaterZoneActorDesc* WaterZoneActorDesc = (FWaterZoneActorDesc*)ActorDescInstance->GetActorDesc(); ViableZones.Emplace(ActorDescInstance->GetActorSoftPath(), WaterZoneActorDesc->GetOverlapPriority()); return true; })
659 Перебор — for (AWaterZone* WaterZone : TActorRange<AWaterZone>(World, AWaterZone::StaticClass(), EActorIteratorFlags::SkipPendingKill))
661   Объявляет — const FBox2D WaterZoneBounds = WaterZone->GetZoneBounds2D();
663   Если (Bounds.Intersect(WaterZoneBounds))
665     Вызывает ViableZones.Emplace(WaterZone, WaterZone->GetOverlapPriority())
669 Если (ViableZones.Num() == 0)
671   Возвращает {}
675 Если (!PreferredLevel.IsNull() && ViableZones.Num() > 1)
677   Объявляет — TSoftObjectPtr<AWaterZone> PreferredZone;
678   Объявляет — int32 PreferredZoneMax = INT32_MIN;
680   Объявляет — FNameBuilder ParentPath;
681   Вызывает PreferredLevel.ToSoftObjectPath().ToString(ParentPath)
682   Объявляет — FStringView ParentPathView(ParentPath);
684   Перебор — for (const TPair<TSoftObjectPtr<AWaterZone>, int32>& It : ViableZones)
686     Если (PreferredZone.IsNull() || (It.Value > PreferredZoneMax))
688       Объявляет — const TSoftObjectPtr<AWaterZone>& WaterZoneSoftPath = It.Key;
689       Объявляет — FNameBuilder ActorPath;
690       Вызывает WaterZoneSoftPath.ToSoftObjectPath().ToString(ActorPath)
691       Если (ActorPath.ToView().StartsWith(ParentPathView))
693         Записывает в PreferredZone значение WaterZoneSoftPath
694         Записывает в PreferredZoneMax значение It.Value
699   Если (!PreferredZone.IsNull())
701     Возвращает PreferredZone
705 Возвращает Algo::MaxElementBy(ViableZones, [](const TPair<TSoftObjectPtr<AWaterZone>, int32>& A) { return A.Value; })->Key
```

<a id="sym-355381"></a>

## UWaterSubsystem::FindWaterZone::__anon7df7bfe50402

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 650 · function

```
UWaterSubsystem::FindWaterZone::__anon7df7bfe50402(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 650–654

```
649 Захват лямбды — [&Bounds, &ViableZones]
651 Объявляет — FWaterZoneActorDesc* WaterZoneActorDesc = (FWaterZoneActorDesc*)ActorDescInstance->GetActorDesc();
652 Вызывает ViableZones.Emplace(ActorDescInstance->GetActorSoftPath(), WaterZoneActorDesc->GetOverlapPriority())
653 Возвращает true
```

<a id="sym-355382"></a>

## UWaterSubsystem::FindWaterZone::__anon7df7bfe50502

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 705 · function

```
UWaterSubsystem::FindWaterZone::__anon7df7bfe50502(const TPair<TSoftObjectPtr<AWaterZone>, int32>& A)
```

Лямбда AST · строки 705–705

```
705 Захват лямбды — []
705 Возвращает A.Value
```

<a id="sym-355383"></a>

## UWaterSubsystem::FindWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 708 · function

```
TSoftObjectPtr<AWaterZone> UWaterSubsystem::FindWaterZone(const FBox2D & Bounds,const TSoftObjectPtr<const ULevel> PreferredLevel) const
```

AST · строки 708–711

```
710 Возвращает FindWaterZone(GetWorld(), Bounds, PreferredLevel)
```

<a id="sym-355384"></a>

## UWaterSubsystem::RegisterWaterTerrainComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 713 · function

```
void UWaterSubsystem::RegisterWaterTerrainComponent(UWaterTerrainComponent * InWaterTerrainComponent)
```

AST · строки 713–725

```
715 Вызывает check(InWaterTerrainComponent)
716 Если (const AActor* TerrainActor = InWaterTerrainComponent->GetOwner())
718   Вызывает WaterTerrainActors.Add(TerrainActor, InWaterTerrainComponent)
721 Если (!WaterTerrainActors.IsEmpty() && !OnMarkRenderStateDirtyHandle.IsValid())
723   Записывает в OnMarkRenderStateDirtyHandle значение UActorComponent::MarkRenderStateDirtyEvent.AddUObject(this, &UWaterSubsystem::OnMarkRenderStateDirty)
```

<a id="sym-355385"></a>

## UWaterSubsystem::UnregisterWaterTerrainComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 727 · function

```
void UWaterSubsystem::UnregisterWaterTerrainComponent(UWaterTerrainComponent * InWaterTerrainComponent)
```

AST · строки 727–740

```
729 Вызывает check(InWaterTerrainComponent)
730 Если (const AActor* TerrainActor = InWaterTerrainComponent->GetOwner())
732   Вызывает WaterTerrainActors.RemoveSingle(TerrainActor, InWaterTerrainComponent)
735 Если (WaterTerrainActors.IsEmpty() && ensure(OnMarkRenderStateDirtyHandle.IsValid()))
737   Вызывает UActorComponent::MarkRenderStateDirtyEvent.Remove(OnMarkRenderStateDirtyHandle)
738   Вызывает OnMarkRenderStateDirtyHandle.Reset()
```

<a id="sym-355386"></a>

## UWaterSubsystem::GetWaterTerrainComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 742 · function

```
void UWaterSubsystem::GetWaterTerrainComponents(TArray<UWaterTerrainComponent * > & OutWaterTerrainComponents) const
```

AST · строки 742–752

```
744 Вызывает OutWaterTerrainComponents.Empty(WaterTerrainActors.Num())
745 Перебор — for (const TTuple<const AActor*, TWeakObjectPtr<UWaterTerrainComponent>>& Pair : WaterTerrainActors)
747   Если (UWaterTerrainComponent* WaterTerrainComponent = Pair.Value.Get())
749     Вызывает OutWaterTerrainComponents.Add(WaterTerrainComponent)
```

<a id="sym-355387"></a>

## UWaterSubsystem::NotifyWaterScalabilityChangedInternal

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 754 · function

```
void UWaterSubsystem::NotifyWaterScalabilityChangedInternal(IConsoleVariable * CVar)
```

Передаёт управление OnWaterScalabilityChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 754–757

```
756 Вызывает OnWaterScalabilityChanged.Broadcast()
```

<a id="sym-355388"></a>

## UWaterSubsystem::NotifyWaterVisibilityChangedInternal

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 759 · function

```
void UWaterSubsystem::NotifyWaterVisibilityChangedInternal(IConsoleVariable * CVar)
```

AST · строки 759–767

```
762 Вызывает WaterBodyManager.ForEachWaterBodyComponent([](UWaterBodyComponent* WaterBodyComponent) { WaterBodyComponent->UpdateVisibility(); return true; })
```

<a id="sym-355389"></a>

## UWaterSubsystem::NotifyWaterVisibilityChangedInternal::__anon7df7bfe50602

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 763 · function

```
UWaterSubsystem::NotifyWaterVisibilityChangedInternal::__anon7df7bfe50602(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 763–766

```
762 Захват лямбды — []
764 Вызывает WaterBodyComponent->UpdateVisibility()
765 Возвращает true
```

<a id="sym-355390"></a>

## FWaterBodyPostProcessQuery::FWaterBodyPostProcessQuery

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 771 · function

```
FWaterBodyPostProcessQuery::FWaterBodyPostProcessQuery(UWaterBodyComponent & InWaterBodyComponent,const FVector & InWorldLocation,const FWaterBodyQueryResult & InQueryResult)
```

AST · строки 771–775

```
772 Инициализирует — : WaterBodyComponent(InWaterBodyComponent) , WorldLocation(InWorldLocation) , QueryResult(InQueryResult)
775 Пустое тело функции.
```

<a id="sym-355391"></a>

## GetWaterBodyDepthUnderwater

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 782 · function

```
bool GetWaterBodyDepthUnderwater(const FWaterBodyPostProcessQuery & InQuery,float & OutDepthUnderwater)
```

AST · строки 782–799

```
785 Объявляет — const FWaveInfo& WaveInfo = InQuery.QueryResult.GetWaveInfo();
786 Объявляет — const float ZFudgeFactor = FMath::Max(WaveInfo.MaxHeight, WaveInfo.AttenuationFactor * 10.0f);
787 Объявляет — const FBox BoxToCheckAgainst = FBox::BuildAABB(InQuery.WorldLocation, FVector(10, 10, ZFudgeFactor));
789 Объявляет — float ImmersionDepth = InQuery.QueryResult.GetImmersionDepth();
790 Вызывает check(!InQuery.QueryResult.IsInExclusionVolume())
791 Если ((ImmersionDepth >= 0.0f) || BoxToCheckAgainst.IsInsideOrOn(InQuery.QueryResult.GetWaterSurfaceLocation()))
793   Записывает в OutDepthUnderwater значение ImmersionDepth
794   Возвращает true
797 Записывает в OutDepthUnderwater значение 0.0f
798 Возвращает false
```

<a id="sym-355392"></a>

## UWaterSubsystem::ComputeUnderwaterPostProcess

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 801 · function

```
void UWaterSubsystem::ComputeUnderwaterPostProcess(FVector ViewLocation,FSceneView * SceneView)
```

AST с фрагментами · строки 801–1012

```
803 Вызывает SCOPE_CYCLE_COUNTER(STAT_WaterIsUnderwater)
805 Объявляет — UWorld* World = GetWorld();
806 Объявляет — const bool bIsPostProcessingEnabled = (SceneView->Family->EngineShowFlags.PostProcessing != 0);
807 Объявляет — const bool bIsUnderwaterPostProcessEnabled = IsUnderwaterPostProcessEnabled();
808 Объявляет — const bool bIsPathTracingEnabled = (SceneView->Family->EngineShowFlags.PathTracing != 0);
810 Объявляет — const float PrevDepthUnderwater = CachedDepthUnderwater;
811 Записывает в CachedDepthUnderwater значение -1
814 Записывает в UnderwaterPostProcessVolume->PostProcessProperties.bIsEnabled значение false
815 Записывает в UnderwaterPostProcessVolume->PostProcessProperties.Settings значение nullptr
816 Записывает в SceneView->UnderwaterDepth значение CachedDepthUnderwater
817 Записывает в SceneView->WaterIntersection значение EViewWaterIntersection::OutsideWater
819 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
820   Объявляет — FUnderwaterPostProcessDebugInfo UnderwaterPostProcessDebugInfo;
821   Записывает в UnderwaterPostProcessDebugInfo.bIsPostProcessingEnabled значение bIsPostProcessingEnabled
822   Записывает в UnderwaterPostProcessDebugInfo.bIsUnderwaterPostProcessEnabled значение bIsUnderwaterPostProcessEnabled
823   Записывает в UnderwaterPostProcessDebugInfo.bIsPathTracingEnabled значение bIsPathTracingEnabled
824   Операция — ON_SCOPE_EXIT { ShowOnScreenDebugInfo(ViewLocation, UnderwaterPostProcessDebugInfo); }
827 Если ((World == nullptr) || !bIsPostProcessingEnabled || !bIsUnderwaterPostProcessEnabled || bIsPathTracingEnabled)
829   Завершает вызов без значения
833 Объявляет — const FVector4f NearPlaneCornerViewSpace = FVector4f(SceneView->ViewMatrices.GetClipToView().TransformFVector4(FVector4(1.0f, 1.0f, 1.0f, 1.0f)));
834 Объявляет — const float ViewToNearPlaneCornerDistance = FVector2f(NearPlaneCornerViewSpace / NearPlaneCornerViewSpace.W).Length();
835 Объявляет — bool bAnyDefinitelyUnderwater = false;
836 Объявляет — bool bAnyPossiblyUnderwater = false;
837 Объявляет — bool bUnderwaterForPostProcess = false;
839 Объявляет — const bool bIsVisualLoggerEnabled = EnableUnderwaterPostProcessVisualLogger != 0;
840 Объявляет — const float TraceDistance = GetUnderwaterCollisionTraceDistance();
841 Объявляет — const float PreciseTraceDistance = GetUnderwaterPreciseTraceDistance();
844 Объявляет — static FCollisionQueryParams TraceSimple(SCENE_QUERY_STAT(DefaultQueryParam), false);
846 Объявляет — TArray<FHitResult> Hits;
847 Объявляет — TArray<FHitResult> PreciseViewHits;
848 Объявляет — TArray<FWaterBodyPostProcessQuery, TInlineAllocator<4>> WaterBodyQueriesToProcess;
849 Объявляет — const bool bWorldHasWater = WaterBodyManager.HasAnyWaterBodies();
850 Если (bWorldHasWater && World->SweepMultiByChannel(Hits, ViewLocation, ViewLocation + FVector(0, 0, TraceDistance), FQuat::Identity, UnderwaterTraceChannel, FCollisionShape::MakeSphere(TraceDistance), TraceSimple))
852   Если (Hits.Num() > 1)
855     Вызывает Hits.SetNum(Algo::RemoveIf(Hits, [](const FHitResult& A) { return A.HitObjectHandle.FetchActor<AWaterBody>() == nullptr; }))
861     Вызывает Hits.Sort([](const FHitResult& A, const FHitResult& B) { const AWaterBody* ABody = A.HitObjectHandle.FetchActor<AWaterBody>(); const AWaterBody* BBody = B.HitObjectHandle.FetchActor<AWaterBody>(); // If both water bodies either have waves or both don't have waves, use the overlap priority to determine which to use, since in this case we need to respect the surface waves if (ABody->GetWaterBodyComponent()->HasWaves() == BBody->GetWaterBodyComponent()->HasWaves()) { const int32 APriority = ABody->GetWaterBodyComponent()->GetOverlapMaterialPriority(); const int32 BPriority = BBody->GetWaterBodyComponent()->GetOverlapMaterialPriority(); return APriority > BPriority; } // Otherwise, prefer the water body with waves to ensure the PP calculates the waves correctly. return ABody->GetWaterBodyComponent()->HasWaves() && !BBody->GetWaterBodyComponent()->HasWaves(); })
879   Вложенное определение — UE_IFVLOG(
899   Фрагмент с неоднозначным синтаксисом — )
899   Операция — ;
902   Объявляет — const double& ViewLocationZ = ViewLocation.Z;
903   Объявляет — const float ViewTolerance = 1.0f;
904   Объявляет — const bool bIsViewLocationUnderImpactPoint = Algo::AnyOf(Hits, [&ViewLocationZ, &ViewTolerance](const FHitResult& Hit) { // Add a smaller tolerance to avoid flickering when the view location hovers around the impact point return (Hit.ImpactPoint.Z + ViewTolerance) > ViewLocationZ; });
910   Если (bIsViewLocationUnderImpactPoint)
912     Вызывает World->SweepMultiByChannel(PreciseViewHits, ViewLocation, ViewLocation, FQuat::Identity, UnderwaterTraceChannel, FCollisionShape::MakeSphere(PreciseTraceDistance), TraceSimple)
914     Вложенное определение — UE_IFVLOG(
929     Фрагмент с неоднозначным синтаксисом — )
929     Операция — ;
932   Объявляет — float MaxWaterLevel = TNumericLimits<float>::Lowest();
934   Объявляет — TArray<FHitResult>& RefinedHits = bIsViewLocationUnderImpactPoint ? PreciseViewHits : Hits;
935   Перебор — for (const FHitResult& Result : RefinedHits)
937     Если (AWaterBody* WaterBodyActor = Result.HitObjectHandle.FetchActor<AWaterBody>())
939       Объявляет — UWaterBodyComponent* WaterBodyComponent = WaterBodyActor->GetWaterBodyComponent();
940       Вызывает check(WaterBodyComponent)
943       Если (WaterBodyComponent->ShouldRender() && (WaterBodyComponent->UnderwaterPostProcessMaterial != nullptr))
946         Объявляет — EWaterBodyQueryFlags QueryFlags = EWaterBodyQueryFlags::ComputeImmersionDepth | EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::IncludeWaves;
949         Вызывает AdjustUnderwaterWaterInfoQueryFlags(QueryFlags)
951         Объявляет — TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> QueryResult = WaterBodyComponent->TryQueryWaterInfoClosestToWorldLocation(ViewLocation, QueryFlags);
952         Если (QueryResult.HasValue() && !QueryResult.GetValue().IsInExclusionVolume())
955           Объявляет — float WaterSurfaceZ = QueryResult.GetValue().GetWaterPlaneLocation().Z + QueryResult.GetValue().GetWaveInfo().MaxHeight;
959           Если (WaterSurfaceZ > MaxWaterLevel)
961             Записывает в MaxWaterLevel значение WaterSurfaceZ
962             Вызывает WaterBodyQueriesToProcess.Add(FWaterBodyPostProcessQuery(*WaterBodyComponent, ViewLocation, QueryResult.GetValue()))
967       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
968         Вызывает UnderwaterPostProcessDebugInfo.OverlappedWaterBodyComponents.AddUnique(WaterBodyComponent)
973   Перебор — for (const FWaterBodyPostProcessQuery& Query : WaterBodyQueriesToProcess)
975     Объявляет — const float MaxWaveHeight = Query.QueryResult.GetWaveInfo().MaxHeight;
976     Объявляет — const double ImmersionWithoutWaves = Query.QueryResult.GetWaterPlaneLocation().Z - ViewLocation.Z;
977     Обновляет bAnyDefinitelyUnderwater операцией |= с (ImmersionWithoutWaves - ViewToNearPlaneCornerDistance) > MaxWaveHeight
978     Обновляет bAnyPossiblyUnderwater операцией |= с (FMath::Abs(ImmersionWithoutWaves) - ViewToNearPlaneCornerDistance) <= MaxWaveHeight
980     Объявляет — float LocalDepthUnderwater = 0.0f;
984     Записывает в bUnderwaterForPostProcess значение GetWaterBodyDepthUnderwater(Query, LocalDepthUnderwater)
985     Если (bUnderwaterForPostProcess)
987       Записывает в CachedDepthUnderwater значение FMath::Max(LocalDepthUnderwater, CachedDepthUnderwater)
988       Записывает в UnderwaterPostProcessVolume->PostProcessProperties значение Query.WaterBodyComponent.GetPostProcessProperties()
990       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
991         Записывает в UnderwaterPostProcessDebugInfo.ActiveWaterBodyComponent значение &Query.WaterBodyComponent
992         Записывает в UnderwaterPostProcessDebugInfo.ActiveWaterBodyQueryResult значение Query.QueryResult
994       Выходит из ближайшего цикла или switch — break;
999 Записывает в SceneView->UnderwaterDepth значение CachedDepthUnderwater
1000 Если (bAnyPossiblyUnderwater)
1002   Записывает в SceneView->WaterIntersection значение EViewWaterIntersection::PossiblyIntersectingWater
1004 Иначе
1004   Если (bAnyDefinitelyUnderwater)
1006     Записывает в SceneView->WaterIntersection значение EViewWaterIntersection::InsideWater
1008   Иначе
1010     Записывает в SceneView->WaterIntersection значение EViewWaterIntersection::OutsideWater
```

<a id="sym-355393"></a>

## UWaterSubsystem::ComputeUnderwaterPostProcess::__anon7df7bfe50702

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 856 · function

```
UWaterSubsystem::ComputeUnderwaterPostProcess::__anon7df7bfe50702(const FHitResult& A)
```

Лямбда AST · строки 856–858

```
855 Захват лямбды — []
857 Возвращает A.HitObjectHandle.FetchActor<AWaterBody>() == nullptr
```

<a id="sym-355394"></a>

## UWaterSubsystem::ComputeUnderwaterPostProcess::__anon7df7bfe50802

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 862 · function

```
UWaterSubsystem::ComputeUnderwaterPostProcess::__anon7df7bfe50802(const FHitResult& A, const FHitResult& B)
```

Лямбда AST · строки 862–876

```
861 Захват лямбды — []
863 Объявляет — const AWaterBody* ABody = A.HitObjectHandle.FetchActor<AWaterBody>();
864 Объявляет — const AWaterBody* BBody = B.HitObjectHandle.FetchActor<AWaterBody>();
867 Если (ABody->GetWaterBodyComponent()->HasWaves() == BBody->GetWaterBodyComponent()->HasWaves())
869   Объявляет — const int32 APriority = ABody->GetWaterBodyComponent()->GetOverlapMaterialPriority();
870   Объявляет — const int32 BPriority = BBody->GetWaterBodyComponent()->GetOverlapMaterialPriority();
871   Возвращает APriority > BPriority
875 Возвращает ABody->GetWaterBodyComponent()->HasWaves() && !BBody->GetWaterBodyComponent()->HasWaves()
```

<a id="sym-355395"></a>

## UWaterSubsystem::ComputeUnderwaterPostProcess::__anon7df7bfe50902

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 905 · function

```
UWaterSubsystem::ComputeUnderwaterPostProcess::__anon7df7bfe50902(const FHitResult& Hit)
```

Лямбда AST · строки 905–908

```
904 Захват лямбды — [&ViewLocationZ, &ViewTolerance]
907 Возвращает (Hit.ImpactPoint.Z + ViewTolerance) > ViewLocationZ
```

<a id="sym-355396"></a>

## UWaterSubsystem::SetMPCTime

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 1014 · function

```
void UWaterSubsystem::SetMPCTime(float Time,float PrevTime)
```

AST · строки 1014–1027

```
1016 Если (UWorld* World = GetWorld())
1018   Если (MaterialParameterCollection)
1020     Объявляет — UMaterialParameterCollectionInstance* MaterialParameterCollectionInstance = World->GetParameterCollectionInstance(MaterialParameterCollection);
1021     Объявляет — const static FName TimeParam(TEXT("Time"));
1022     Объявляет — const static FName PrevTimeParam(TEXT("PrevTime"));
1023     Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(TimeParam, Time)
1024     Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(PrevTimeParam, PrevTime)
```

<a id="sym-355397"></a>

## UWaterSubsystem::AdjustUnderwaterWaterInfoQueryFlags

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 1030 · function

```
void UWaterSubsystem::AdjustUnderwaterWaterInfoQueryFlags(EWaterBodyQueryFlags & InOutFlags)
```

AST · строки 1030–1039

```
1032 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1034   Если (VisualizeActiveUnderwaterPostProcess > 1)
1036     Обновляет InOutFlags операцией |= с (EWaterBodyQueryFlags::ComputeDepth | EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::IncludeWaves)
```

<a id="sym-355398"></a>

## UWaterSubsystem::ShowOnScreenDebugInfo

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 1042 · function

```
void UWaterSubsystem::ShowOnScreenDebugInfo(const FVector & InViewLocation,const FUnderwaterPostProcessDebugInfo & InDebugInfo)
```

AST · строки 1042–1136

```
1045 Если (VisualizeActiveUnderwaterPostProcess == 0)
1047   Завершает вызов без значения
1050 Объявляет — TArray<FText, TInlineAllocator<8>> OutputStrings;
1052 Вызывает OutputStrings.Add(FText::Format(LOCTEXT("VisualizeActiveUnderwaterPostProcess_ViewLocationDetails", "Underwater post process debug : view location : {0}"), FText::FromString(InViewLocation.ToCompactString())))
1054 Если (InDebugInfo.ActiveWaterBodyComponent.IsValid())
1056   Объявляет — FString MaterialDescription(TEXT("No material"));
1057   Если (UMaterialInstanceDynamic* MID = InDebugInfo.ActiveWaterBodyComponent->GetUnderwaterPostProcessMaterialInstance())
1059     Вызывает check(MID->Parent != nullptr)
1060     Записывает в MaterialDescription значение FString::Format(TEXT("{0} (parent: {1})"), { MID->Parent->GetName(), MID->GetMaterial()->GetName() })
1062   Вызывает OutputStrings.Add(FText::Format(LOCTEXT("VisualizeActiveUnderwaterPostProcess_ActivePostprocess", "Active underwater post process water body {0} (material: {1})"), FText::FromString(InDebugInfo.ActiveWaterBodyComponent->GetOwner()->GetActorNameOrLabel()), FText::FromString(MaterialDescription)))
1066 Иначе
1068   Вызывает OutputStrings.Add(LOCTEXT("VisualizeActiveUnderwaterPostProcess_InactivePostprocess", "Inactive underwater post process"))
1072 Если (VisualizeActiveUnderwaterPostProcess > 1)
1075   Если (InDebugInfo.ActiveWaterBodyComponent.IsValid())
1077     Объявляет — FText WaveDetails(LOCTEXT("VisualizeActiveUnderwaterPostProcess_WavelessDetails", "No waves"));
1078     Если (InDebugInfo.ActiveWaterBodyComponent->HasWaves())
1080       Записывает в WaveDetails значение FText::Format(LOCTEXT("VisualizeActiveUnderwaterPostProcess_WaveDetails", "- Wave Height : {0} (Max : {1}, Max here: {2}, Attenuation Factor : {3})"), InDebugInfo.ActiveWaterBodyQueryResult.GetWaveInfo().Height, InDebugInfo.ActiveWaterBodyComponent->GetMaxWaveHeight(), InDebugInfo.ActiveWaterBodyQueryResult.GetWaveInfo().MaxHeight, InDebugInfo.ActiveWaterBodyQueryResult.GetWaveInfo().AttenuationFactor)
1087     Вызывает OutputStrings.Add(FText::Format(LOCTEXT("VisualizeActiveUnderwaterPostProcess_QueryDetails", "- Water Surface Z : {0}\n- Water Depth : {1}\n{2}"), InDebugInfo.ActiveWaterBodyQueryResult.GetWaterSurfaceLocation().Z, InDebugInfo.ActiveWaterBodyQueryResult.GetWaterSurfaceDepth(), WaveDetails))
1094   Если (InDebugInfo.OverlappedWaterBodyComponents.Num() > 0)
1096     Вызывает OutputStrings.Add(FText::Format(LOCTEXT("VisualizeActiveUnderwaterPostProcess_OverlappedWaterBodyDetailsHeader", "{0} overlapping water bodies :"), InDebugInfo.OverlappedWaterBodyComponents.Num()))
1098     Перебор — for (TWeakObjectPtr<UWaterBodyComponent> WaterBody : InDebugInfo.OverlappedWaterBodyComponents)
1100       Если (WaterBody.IsValid() && WaterBody->GetOwner())
1102         Вызывает OutputStrings.Add(FText::Format(LOCTEXT("VisualizeActiveUnderwaterPostProcess_OverlappedWaterBodyDetails", "- {0} (overlap material priority: {1})"), FText::FromString(WaterBody->GetOwner()->GetActorNameOrLabel()), FText::AsNumber(WaterBody->GetOverlapMaterialPriority())))
1109   Если (!InDebugInfo.bIsPostProcessingEnabled)
1111     Вызывает OutputStrings.Add(LOCTEXT("VisualizeActiveUnderwaterPostProcess_PostProcessingDisabled", "Post processing is disabled"))
1114   Если (!InDebugInfo.bIsUnderwaterPostProcessEnabled)
1116     Вызывает OutputStrings.Add(LOCTEXT("VisualizeActiveUnderwaterPostProcess_UnderwaterPostProcessDisabled", "Underwater post process is disabled"))
1119   Если (InDebugInfo.bIsPathTracingEnabled)
1121     Вызывает OutputStrings.Add(LOCTEXT("VisualizeActiveUnderwaterPostProcess_PathTracingEnabled", "Path tracing is enabled"))
1126 Объявляет — FString OutputMessage;
1127 Перебор — for (const FText& Message : OutputStrings)
1129   Обновляет OutputMessage операцией += с Message.ToString() + "\n"
1131 Объявляет — static const FName DebugMessageKeyName(TEXT("ActiveUnderwaterPostProcessMessage"));
1132 Если (GEngine != nullptr)
1134   Вызывает GEngine->AddOnScreenDebugMessage((int32)DebugMessageKeyName.GetNumber(), 0.f, FColor::White, OutputMessage)
```

<a id="sym-355399"></a>

## UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::FScopedAllowWaterSubsystemOnPreviewWorld

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 1143 · function

```
UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::FScopedAllowWaterSubsystemOnPreviewWorld(bool bNewValue)
```

Границы Ctags · строки 1143–1147

```
1145 Записывает в bPreviousValue значение UWaterSubsystem::GetAllowWaterSubsystemOnPreviewWorld()
1146 Вызывает UWaterSubsystem::SetAllowWaterSubsystemOnPreviewWorld(bNewValue)
```

<a id="sym-355400"></a>

## UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::~FScopedAllowWaterSubsystemOnPreviewWorld

Plugins/Experimental/Water/Source/Runtime/Private/WaterSubsystem.cpp, строка 1149 · function

```
UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::~FScopedAllowWaterSubsystemOnPreviewWorld()
```

Передаёт управление UWaterSubsystem::SetAllowWaterSubsystemOnPreviewWorld с аргументами bPreviousValue. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1149–1152

```
1151 Вызывает UWaterSubsystem::SetAllowWaterSubsystemOnPreviewWorld(bPreviousValue)
```

<a id="sym-355401"></a>

## UWaterTerrainComponent::GetTerrainPrimitives

Plugins/Experimental/Water/Source/Runtime/Private/WaterTerrainComponent.cpp, строка 12 · function

```
TArray<UPrimitiveComponent * > UWaterTerrainComponent::GetTerrainPrimitives() const
```

AST · строки 12–20

```
14 Объявляет — TArray<UPrimitiveComponent*> Result;
15 Если (const AActor* Owner = GetOwner())
17   Вызывает Owner->GetComponents(Result, /* bNonColliding */ true)
19 Возвращает Result
```

<a id="sym-355402"></a>

## UWaterTerrainComponent::GetTerrainBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterTerrainComponent.cpp, строка 22 · function

```
FBox2D UWaterTerrainComponent::GetTerrainBounds() const
```

AST · строки 22–31

```
24 Объявляет — FBox2D Result(ForceInitToZero);
25 Если (const AActor* Owner = GetOwner())
27   Объявляет — const FBox OwnerBounds = Owner->GetComponentsBoundingBox(/* bNonColliding */ true);
28   Записывает в Result значение FBox2D(FVector2D(OwnerBounds.Min), FVector2D(OwnerBounds.Max))
30 Возвращает Result
```

<a id="sym-355403"></a>

## UWaterTerrainComponent::AffectsWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterTerrainComponent.cpp, строка 33 · function

```
bool UWaterTerrainComponent::AffectsWaterZone(AWaterZone * WaterZone) const
```

AST · строки 33–44

```
36 Если (!WaterZoneOverride.IsNull() && WaterZoneOverride.Get() != WaterZone)
38   Возвращает false
41 Объявляет — const FBox2D WaterZoneBounds = WaterZone->GetZoneBounds2D();
43 Возвращает GetTerrainBounds().Intersect(WaterZoneBounds)
```

<a id="sym-355404"></a>

## UWaterTerrainComponent::OnRegister

Plugins/Experimental/Water/Source/Runtime/Private/WaterTerrainComponent.cpp, строка 46 · function

```
void UWaterTerrainComponent::OnRegister()
```

AST · строки 46–67

```
48 Вызывает Super::OnRegister()
50 Если (GetOwner() == nullptr)
52   Завершает вызов без значения
55 Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld()))
57   Вызывает WaterSubsystem->RegisterWaterTerrainComponent(this)
60 Перебор — for (AWaterZone* WaterZone : TActorRange<AWaterZone>(GetWorld()))
62   Если (AffectsWaterZone(WaterZone))
64     Вызывает WaterZone->MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, GetTerrainBounds(), GetOwner())
```

<a id="sym-355405"></a>

## UWaterTerrainComponent::OnUnregister

Plugins/Experimental/Water/Source/Runtime/Private/WaterTerrainComponent.cpp, строка 69 · function

```
void UWaterTerrainComponent::OnUnregister()
```

AST · строки 69–88

```
71 Если (GetOwner() != nullptr)
73   Перебор — for (AWaterZone* WaterZone : TActorRange<AWaterZone>(GetWorld()))
75     Если (AffectsWaterZone(WaterZone))
77       Вызывает WaterZone->MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, GetTerrainBounds(), GetOwner())
82 Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld()))
84   Вызывает WaterSubsystem->UnregisterWaterTerrainComponent(this)
87 Вызывает Super::OnUnregister()
```

<a id="sym-355406"></a>

## UWaterTerrainComponent::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterTerrainComponent.cpp, строка 91 · function

```
void UWaterTerrainComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 91–104

```
93 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
95 Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
96 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaterTerrainComponent, WaterZoneOverride))
99   Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld()))
101     Вызывает WaterSubsystem->MarkWaterZonesInRegionForRebuild(GetTerrainBounds(), EWaterZoneRebuildFlags::UpdateWaterInfoTexture, GetOwner())
```

<a id="sym-355407"></a>

## FWaterUtils::GetOrCreateTransientMID

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 20 · function

```
UMaterialInstanceDynamic * FWaterUtils::GetOrCreateTransientMID(UMaterialInstanceDynamic * InMID,FName InMIDName,UMaterialInterface * InMaterialInterface,EObjectFlags InAdditionalObjectFlags)
```

AST · строки 20–49

```
22 Если (!IsValid(InMaterialInterface))
24   Возвращает nullptr
27 Объявляет — UMaterialInstanceDynamic* ResultMID = InMID;
30 Если (!IsValid(InMID) || (InMID->Parent != InMaterialInterface))
33   Записывает в ResultMID значение Cast<UMaterialInstanceDynamic>(InMaterialInterface)
35   Если (ResultMID != nullptr)
37     Вызывает ensure(EnumHasAnyFlags(InMaterialInterface->GetFlags(), EObjectFlags::RF_Transient))
39   Иначе
42     Записывает в ResultMID значение UMaterialInstanceDynamic::Create(InMaterialInterface, nullptr, MakeUniqueObjectName(GetTransientPackage(), UMaterialInstanceDynamic::StaticClass(), InMIDName))
43     Вызывает ResultMID->SetFlags(InAdditionalObjectFlags)
47 Вызывает check(ResultMID != nullptr)
48 Возвращает ResultMID
```

<a id="sym-355408"></a>

## FWaterUtils::GetOrCreateTransientRenderTarget2D

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 51 · function

```
UTextureRenderTarget2D * FWaterUtils::GetOrCreateTransientRenderTarget2D(UTextureRenderTarget2D * InRenderTarget,FName InRenderTargetName,const FIntPoint & InSize,ETextureRenderTargetFormat InFormat,const FLinearColor & InClearColor,bool bInAutoGenerateMipMaps)
```

AST · строки 51–91

```
54 Объявляет — EPixelFormat PixelFormat = GetPixelFormatFromRenderTargetFormat(InFormat);
55 Если ((InSize.X <= 0) || (InSize.Y <= 0) || (PixelFormat == EPixelFormat::PF_Unknown))
59   Возвращает nullptr
62 Если (IsValid(InRenderTarget))
64   Если ((InRenderTarget->SizeX == InSize.X) && (InRenderTarget->SizeY == InSize.Y) && (InRenderTarget->GetFormat() == PixelFormat) // Watch out : GetFormat() returns a EPixelFormat (non-class enum), so we can't compare with a ETextureRenderTargetFormat && (InRenderTarget->ClearColor == InClearColor) && (InRenderTarget->bAutoGenerateMips == bInAutoGenerateMipMaps))
70     Возвращает InRenderTarget
74 Объявляет — UTextureRenderTarget2D* NewRenderTarget2D = NewObject<UTextureRenderTarget2D>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UTextureRenderTarget2D::StaticClass(), InRenderTargetName));
75 Вызывает check(NewRenderTarget2D)
76 Записывает в NewRenderTarget2D->RenderTargetFormat значение InFormat
77 Записывает в NewRenderTarget2D->ClearColor значение InClearColor
78 Записывает в NewRenderTarget2D->bAutoGenerateMips значение bInAutoGenerateMipMaps
79 Вызывает NewRenderTarget2D->InitAutoFormat(InSize.X, InSize.Y)
80 Вызывает NewRenderTarget2D->UpdateResourceImmediate(true)
84 Вызывает ENQUEUE_RENDER_COMMAND(FlushRHIThreadToUpdateTextureRenderTargetReference)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); })
90 Возвращает NewRenderTarget2D
```

<a id="sym-355409"></a>

## FWaterUtils::GetOrCreateTransientRenderTarget2D::__anon7c35a2670102

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 86 · function

```
FWaterUtils::GetOrCreateTransientRenderTarget2D::__anon7c35a2670102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — []
87 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-355410"></a>

## FWaterUtils::GetOrCreateTransientRenderTarget2DArray

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 93 · function

```
UTextureRenderTarget2DArray * FWaterUtils::GetOrCreateTransientRenderTarget2DArray(UTextureRenderTarget2DArray * InRenderTarget,FName InRenderTargetName,const FIntPoint & InSize,int32 InSlices,ETextureRenderTargetFormat InFormat,const FLinearColor & InClearColor,bool bInAutoGenerateMipMaps)
```

AST · строки 93–133

```
95 Объявляет — EPixelFormat PixelFormat = GetPixelFormatFromRenderTargetFormat(InFormat);
96 Если ((InSize.X <= 0) || (InSize.Y <= 0) || (InSlices <= 0) || (PixelFormat == EPixelFormat::PF_Unknown))
101   Возвращает nullptr
104 Если (IsValid(InRenderTarget))
106   Если ((InRenderTarget->SizeX == InSize.X) && (InRenderTarget->SizeY == InSize.Y) && (InRenderTarget->Slices == InSlices) && (InRenderTarget->GetFormat() == PixelFormat) // Watch out : GetFormat() returns a EPixelFormat (non-class enum), so we can't compare with a ETextureRenderTargetFormat && (InRenderTarget->ClearColor == InClearColor) && (InRenderTarget->bTargetArraySlicesIndependently))
113     Возвращает InRenderTarget
117 Объявляет — UTextureRenderTarget2DArray* NewRenderTarget2DArray = NewObject<UTextureRenderTarget2DArray>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UTextureRenderTarget2DArray::StaticClass(), InRenderTargetName));
118 Вызывает check(NewRenderTarget2DArray)
119 Записывает в NewRenderTarget2DArray->ClearColor значение InClearColor
120 Записывает в NewRenderTarget2DArray->bTargetArraySlicesIndependently значение true
121 Вызывает NewRenderTarget2DArray->Init(InSize.X, InSize.Y, InSlices, PixelFormat)
122 Вызывает NewRenderTarget2DArray->UpdateResourceImmediate(true)
126 Вызывает ENQUEUE_RENDER_COMMAND(FlushRHIThreadToUpdateTextureRenderTargetReference)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); })
132 Возвращает NewRenderTarget2DArray
```

<a id="sym-355411"></a>

## FWaterUtils::GetOrCreateTransientRenderTarget2DArray::__anon7c35a2670202

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 128 · function

```
FWaterUtils::GetOrCreateTransientRenderTarget2DArray::__anon7c35a2670202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — []
129 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-355412"></a>

## FWaterUtils::StringToGuid

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 135 · function

```
FGuid FWaterUtils::StringToGuid(const FString & InStr)
```

AST · строки 135–149

```
138 Объявляет — FTCHARToUTF8 Converted(*InStr);
139 Объявляет — FMD5 MD5Gen;
140 Вызывает MD5Gen.Update((const uint8*)Converted.Get(), Converted.Length())
141 Объявляет — uint32 Digest[4];
142 Вызывает MD5Gen.Final((uint8*)Digest)
147 Обновляет Digest[1] операцией |= с 0x80000000
148 Возвращает FGuid(Digest[0], Digest[1], Digest[2], Digest[3])
```

<a id="sym-355413"></a>

## FWaterUtils::IsWaterEnabled

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 151 · function

```
bool FWaterUtils::IsWaterEnabled(bool bIsRenderThread)
```

AST · строки 151–154

```
153 Возвращает !!(bIsRenderThread ? CVarWaterEnabled.GetValueOnRenderThread() : CVarWaterEnabled.GetValueOnGameThread())
```

<a id="sym-355414"></a>

## FWaterUtils::IsWaterMeshEnabled

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 156 · function

```
bool FWaterUtils::IsWaterMeshEnabled(bool bIsRenderThread)
```

AST · строки 156–159

```
158 Возвращает IsWaterEnabled(bIsRenderThread) && !!(bIsRenderThread ? CVarWaterMeshEnabled.GetValueOnRenderThread() : CVarWaterMeshEnabled.GetValueOnGameThread())
```

<a id="sym-355415"></a>

## FWaterUtils::IsWaterMeshRenderingEnabled

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 161 · function

```
bool FWaterUtils::IsWaterMeshRenderingEnabled(bool bIsRenderThread)
```

AST · строки 161–164

```
163 Возвращает IsWaterMeshEnabled(bIsRenderThread) && !!(bIsRenderThread ? CVarWaterMeshEnableRendering.GetValueOnRenderThread() : CVarWaterMeshEnableRendering.GetValueOnGameThread())
```

<a id="sym-355416"></a>

## FWaterUtils::GetWaterMaxFlowVelocity

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 166 · function

```
float FWaterUtils::GetWaterMaxFlowVelocity(bool bIsRenderThread)
```

AST · строки 166–169

```
168 Возвращает (bIsRenderThread ? CVarWaterMaxFlowVelocity.GetValueOnRenderThread() : CVarWaterMaxFlowVelocity.GetValueOnGameThread())
```

<a id="sym-355417"></a>

## FWaterUtils::PackFlowData

Plugins/Experimental/Water/Source/Runtime/Private/WaterUtils.cpp, строка 171 · function

```
FVector4f FWaterUtils::PackFlowData(float VelocityMagnitude,float DirectionAngle)
```

AST · строки 171–183

```
173 Вызывает check((DirectionAngle >= 0.f) && (DirectionAngle <= TWO_PI))
174 Вызывает checkf(VelocityMagnitude >= 0., TEXT("We expect a positive magnitude"))
176 Объявляет — const float MaxVelocity = GetWaterMaxFlowVelocity(false);
178 Объявляет — FVector4f Result;
179 Записывает в Result.X значение FMath::Clamp(VelocityMagnitude / MaxVelocity, 0.f, 1.f)
180 Записывает в Result.Y значение FMath::Clamp(DirectionAngle / TWO_PI, 0.f, 1.f)
182 Возвращает Result
```

<a id="sym-355418"></a>

## TWaterVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 22 · prototype

```
TWaterVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(WaterVertexFactoryShaderParametersType,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-355419"></a>

## TWaterVertexFactoryShaderParameters::Bind

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 29 · function

```
void TWaterVertexFactoryShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 29–52

```
31 Если (DrawMode == EWaterVertexFactoryDrawMode::Indirect || DrawMode == EWaterVertexFactoryDrawMode::IndirectInstancedStereo)
33   Вызывает QuadTreePositionParameter.Bind(ParameterMap, TEXT("QuadTreePosition"))
34   Вызывает CaptureDepthRangeParameter.Bind(ParameterMap, TEXT("CaptureDepthRange"))
35   Вызывает LODMorphingEnabledParameter.Bind(ParameterMap, TEXT("bLODMorphingEnabled"))
37   Если (DrawMode == EWaterVertexFactoryDrawMode::IndirectInstancedStereo)
39     Вызывает InstanceDataOffsetsBufferParameter.Bind(ParameterMap, TEXT("InstanceDataOffsetsBuffer"))
40     Вызывает InstanceData0BufferParameter.Bind(ParameterMap, TEXT("InstanceData0Buffer"))
41     Вызывает InstanceData1BufferParameter.Bind(ParameterMap, TEXT("InstanceData1Buffer"))
42     Вызывает InstanceData2BufferParameter.Bind(ParameterMap, TEXT("InstanceData2Buffer"))
43     Если (bWithWaterSelectionSupport)
45       Вызывает InstanceData3BufferParameter.Bind(ParameterMap, TEXT("InstanceData3Buffer"))
48     Вызывает DrawBucketIndexParameter.Bind(ParameterMap, TEXT("DrawBucketIndex"))
49     Вызывает StereoPassInstanceFactorParameter.Bind(ParameterMap, TEXT("StereoPassInstanceFactor"))
```

<a id="sym-355420"></a>

## TWaterVertexFactoryShaderParameters::GetElementShaderBindings

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 54 · function

```
void TWaterVertexFactoryShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const class FSceneView * View,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const class FVertexFactory * InVertexFactory,const struct FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 54–146

```
65 Объявляет — WaterVertexFactoryType* VertexFactory = (WaterVertexFactoryType*)InVertexFactory;
67 Объявляет — const WaterMeshUserDataType* WaterMeshUserData = (const WaterMeshUserDataType*)BatchElement.UserData;
69 Объявляет — const WaterInstanceDataBuffersType* InstanceDataBuffers = WaterMeshUserData->InstanceDataBuffers;
71 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FWaterVertexFactoryParameters>(), VertexFactory->GetWaterVertexFactoryUniformBuffer(WaterMeshUserData->RenderGroupType))
73 Ветка препроцессора — #if RHI_RAYTRACING
74   Если (IsRayTracingEnabled())
76     Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FWaterVertexFactoryRaytracingParameters>(), WaterMeshUserData->WaterVertexFactoryRaytracingVFUniformBuffer)
80 Если (DrawMode == EWaterVertexFactoryDrawMode::Indirect || DrawMode == EWaterVertexFactoryDrawMode::IndirectInstancedStereo)
82   Вызывает check((DrawMode == EWaterVertexFactoryDrawMode::IndirectInstancedStereo) == View->bIsInstancedStereoEnabled)
84   Если (View->bIsInstancedStereoEnabled)
86     Объявляет — const uint32 DrawBucketIndex = BatchElement.UserIndex;
87     Объявляет — const uint32 StereoPassInstanceFactor = View->GetStereoPassInstanceFactor();
88     Вызывает ShaderBindings.Add(InstanceDataOffsetsBufferParameter, WaterMeshUserData->IndirectInstanceDataOffsetsSRV)
89     Вызывает ShaderBindings.Add(InstanceData0BufferParameter, WaterMeshUserData->IndirectInstanceData0SRV)
90     Вызывает ShaderBindings.Add(InstanceData1BufferParameter, WaterMeshUserData->IndirectInstanceData1SRV)
91     Вызывает ShaderBindings.Add(InstanceData2BufferParameter, WaterMeshUserData->IndirectInstanceData2SRV)
92     Если (bWithWaterSelectionSupport)
94       Вызывает ShaderBindings.Add(InstanceData3BufferParameter, WaterMeshUserData->IndirectInstanceData3SRV)
96     Вызывает ShaderBindings.Add(DrawBucketIndexParameter, DrawBucketIndex)
97     Вызывает ShaderBindings.Add(StereoPassInstanceFactorParameter, StereoPassInstanceFactor)
99   Иначе
99     Если (VertexStreams.Num() > 0)
101       Объявляет — const int32 NumBuffers = bWithWaterSelectionSupport ? 4 : 3;
102       Объявляет — FRHIBuffer* InstanceVertexBuffers[] = { WaterMeshUserData->IndirectInstanceData0, WaterMeshUserData->IndirectInstanceData1, WaterMeshUserData->IndirectInstanceData2, WaterMeshUserData->IndirectInstanceData3, };
109       Цикл — for (int32 i = 0; i < NumBuffers; ++i)
111         Объявляет — FVertexInputStream* InstanceInputStream = VertexStreams.FindByPredicate([i](const FVertexInputStream& InStream) { return InStream.StreamIndex == 1 + i; });
112         Вызывает check(InstanceInputStream)
115         Вызывает check(InstanceVertexBuffers[i])
116         Записывает в InstanceInputStream->VertexBuffer значение InstanceVertexBuffers[i]
120   Объявляет — const FVector PreViewTranslation = View->ViewMatrices.GetPreViewTranslation();
121   Вызывает ShaderBindings.Add(QuadTreePositionParameter, FVector3f(PreViewTranslation + WaterMeshUserData->QuadTreePosition))
122   Вызывает ShaderBindings.Add(CaptureDepthRangeParameter, WaterMeshUserData->CaptureDepthRange)
124   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Water.WaterMesh.LODMorphEnabled"));
125   Объявляет — const bool bLODMorphingEnabled = CVar && CVar->GetValueOnRenderThread() != 0;
126   Вызывает ShaderBindings.Add(LODMorphingEnabledParameter, bLODMorphingEnabled ? 1 : 0)
128 Иначе
128   Если (VertexStreams.Num() > 0)
130     Цикл — for (int32 i = 0; i < WaterInstanceDataBuffersType::NumBuffers; ++i)
132       Объявляет — FVertexInputStream* InstanceInputStream = VertexStreams.FindByPredicate([i](const FVertexInputStream& InStream) { return InStream.StreamIndex == i + 1; });
133       Вызывает check(InstanceInputStream)
136       Вызывает check(InstanceDataBuffers->GetBuffer(i))
137       Записывает в InstanceInputStream->VertexBuffer значение InstanceDataBuffers->GetBuffer(i)
140     Объявляет — const int32 InstanceOffsetValue = BatchElement.UserIndex;
141     Если (InstanceOffsetValue > 0)
143       Вызывает VertexFactory->OffsetInstanceStreams(InstanceOffsetValue, InputStreamType, VertexStreams)
```

<a id="sym-355421"></a>

## TWaterVertexFactoryShaderParameters::GetElementShaderBindings::__anonffa9866c0102

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 111 · function

```
TWaterVertexFactoryShaderParameters::GetElementShaderBindings::__anonffa9866c0102(const FVertexInputStream& InStream)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [i]
111 Возвращает InStream.StreamIndex == 1 + i
```

<a id="sym-355422"></a>

## TWaterVertexFactoryShaderParameters::GetElementShaderBindings::__anonffa9866c0202

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 132 · function

```
TWaterVertexFactoryShaderParameters::GetElementShaderBindings::__anonffa9866c0202(const FVertexInputStream& InStream)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [i]
132 Возвращает InStream.StreamIndex == i + 1
```

<a id="sym-355423"></a>

## TWaterVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 149 · prototype

```
TWaterVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,QuadTreePositionParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-355424"></a>

## TWaterVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 150 · prototype

```
TWaterVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,CaptureDepthRangeParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-355425"></a>

## TWaterVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 151 · prototype

```
TWaterVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,LODMorphingEnabledParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-355426"></a>

## TWaterVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 152 · prototype

```
TWaterVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderResourceParameter,InstanceDataOffsetsBufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-355427"></a>

## TWaterVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 153 · prototype

```
TWaterVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderResourceParameter,InstanceData0BufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-355428"></a>

## TWaterVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 154 · prototype

```
TWaterVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderResourceParameter,InstanceData1BufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-355429"></a>

## TWaterVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 155 · prototype

```
TWaterVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderResourceParameter,InstanceData2BufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-355430"></a>

## TWaterVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 156 · prototype

```
TWaterVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderResourceParameter,InstanceData3BufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-355431"></a>

## TWaterVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 157 · prototype

```
TWaterVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,DrawBucketIndexParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-355432"></a>

## TWaterVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 158 · prototype

```
TWaterVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,StereoPassInstanceFactorParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-355433"></a>

## IMPLEMENT_WATER_VERTEX_FACTORY

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 187 · prototype

```
IMPLEMENT_WATER_VERTEX_FACTORY(false,EWaterVertexFactoryDrawMode::NonIndirect,true,NoSelectionNonIndirect)
```

[Одноимённые определения макроса](macros.md#macro-683)

<a id="sym-355434"></a>

## IMPLEMENT_WATER_VERTEX_FACTORY

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 189 · prototype

```
IMPLEMENT_WATER_VERTEX_FACTORY(false,EWaterVertexFactoryDrawMode::NonIndirect,false,NoSelectionNonIndirect)
```

[Одноимённые определения макроса](macros.md#macro-683)

<a id="sym-355435"></a>

## IMPLEMENT_WATER_VERTEX_FACTORY

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 191 · prototype

```
IMPLEMENT_WATER_VERTEX_FACTORY(false,EWaterVertexFactoryDrawMode::Indirect,false,NoSelectionWithIndirect)
```

[Одноимённые определения макроса](macros.md#macro-683)

<a id="sym-355436"></a>

## IMPLEMENT_WATER_VERTEX_FACTORY

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 192 · prototype

```
IMPLEMENT_WATER_VERTEX_FACTORY(false,EWaterVertexFactoryDrawMode::IndirectInstancedStereo,false,NoSelectionWithIndirectISR)
```

[Одноимённые определения макроса](macros.md#macro-683)

<a id="sym-355437"></a>

## IMPLEMENT_WATER_VERTEX_FACTORY

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 198 · prototype

```
IMPLEMENT_WATER_VERTEX_FACTORY(true,EWaterVertexFactoryDrawMode::NonIndirect,true,WithSelectionNonIndirect)
```

[Одноимённые определения макроса](macros.md#macro-683)

<a id="sym-355438"></a>

## IMPLEMENT_WATER_VERTEX_FACTORY

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 200 · prototype

```
IMPLEMENT_WATER_VERTEX_FACTORY(true,EWaterVertexFactoryDrawMode::NonIndirect,false,WithSelectionNonIndirect)
```

[Одноимённые определения макроса](macros.md#macro-683)

<a id="sym-355439"></a>

## IMPLEMENT_WATER_VERTEX_FACTORY

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 203 · prototype

```
IMPLEMENT_WATER_VERTEX_FACTORY(true,EWaterVertexFactoryDrawMode::Indirect,false,WithSelectionWithIndirect)
```

[Одноимённые определения макроса](macros.md#macro-683)

<a id="sym-355440"></a>

## IMPLEMENT_WATER_VERTEX_FACTORY

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 204 · prototype

```
IMPLEMENT_WATER_VERTEX_FACTORY(true,EWaterVertexFactoryDrawMode::IndirectInstancedStereo,false,WithSelectionWithIndirectISR)
```

[Одноимённые определения макроса](macros.md#macro-683)

<a id="sym-355441"></a>

## GetWaterVertexFactoryType

Plugins/Experimental/Water/Source/Runtime/Private/WaterVertexFactory.cpp, строка 207 · function

```
const FVertexFactoryType * GetWaterVertexFactoryType(bool bWithWaterSelectionSupport,EWaterVertexFactoryDrawMode DrawMode)
```

AST с фрагментами · строки 207–231

```
209 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
210   Если (bWithWaterSelectionSupport)
212     Выбор ветви — switch (DrawMode)
214       Ветка EWaterVertexFactoryDrawMode::NonIndirect
214         Возвращает &TWaterVertexFactory</*bWithWaterSelectionSupport = */ true, EWaterVertexFactoryDrawMode::NonIndirect>::StaticType
215       Ветка EWaterVertexFactoryDrawMode::Indirect
215         Возвращает &TWaterVertexFactory</*bWithWaterSelectionSupport = */ true, EWaterVertexFactoryDrawMode::Indirect>::StaticType
216       Ветка EWaterVertexFactoryDrawMode::IndirectInstancedStereo
216         Возвращает &TWaterVertexFactory</*bWithWaterSelectionSupport = */ true, EWaterVertexFactoryDrawMode::IndirectInstancedStereo>::StaticType
217       Ветка default
217         Вызывает checkNoEntry()
217         Возвращает nullptr
220   Фрагмент с неоднозначным синтаксисом — else
223 Выбор ветви — switch (DrawMode)
225   Ветка EWaterVertexFactoryDrawMode::NonIndirect
225     Возвращает &TWaterVertexFactory</*bWithWaterSelectionSupport = */ false, EWaterVertexFactoryDrawMode::NonIndirect>::StaticType
226   Ветка EWaterVertexFactoryDrawMode::Indirect
226     Возвращает &TWaterVertexFactory</*bWithWaterSelectionSupport = */ false, EWaterVertexFactoryDrawMode::Indirect>::StaticType
227   Ветка EWaterVertexFactoryDrawMode::IndirectInstancedStereo
227     Возвращает &TWaterVertexFactory</*bWithWaterSelectionSupport = */ false, EWaterVertexFactoryDrawMode::IndirectInstancedStereo>::StaticType
228   Ветка default
228     Вызывает checkNoEntry()
228     Возвращает nullptr
```

<a id="sym-355442"></a>

## OnCVarWaterInfoSceneProxiesValueChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 31 · prototype

```
void OnCVarWaterInfoSceneProxiesValueChanged(IConsoleVariable *)
```

Реализация для этой записи пока не установлена.

<a id="sym-355443"></a>

## FWaterViewExtension::FWaterViewExtension

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 49 · function

```
FWaterViewExtension::FWaterViewExtension(const FAutoRegister & AutoReg,UWorld * InWorld)
```

AST · строки 49–53

```
50 Инициализирует — : FWorldSceneViewExtension(AutoReg, InWorld) , WaterGPUData(MakeShared<FWaterGPUResources, ESPMode::ThreadSafe>())
52 Пустое тело функции.
```

<a id="sym-355444"></a>

## FWaterViewExtension::~FWaterViewExtension

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 55 · function

```
FWaterViewExtension::~FWaterViewExtension()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-355445"></a>

## FWaterViewExtension::OnWorldDestroyed

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 60 · function

```
void FWaterViewExtension::OnWorldDestroyed(UWorld * InWorld)
```

AST · строки 60–70

```
66 Если (InWorld->IsPlayInEditor())
68   Записывает в bRequestForcedBoundsUpdate значение true
```

<a id="sym-355446"></a>

## FWaterViewExtension::Initialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 72 · function

```
void FWaterViewExtension::Initialize()
```

AST · строки 72–85

```
75 Если (UGerstnerWaterWaveSubsystem* GerstnerWaterWaveSubsystem = GEngine ? GEngine->GetEngineSubsystem<UGerstnerWaterWaveSubsystem>() : nullptr)
77   Вызывает GerstnerWaterWaveSubsystem->Register(this)
80 Записывает в CurrentNumViews значение 0
82 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.AddRaw(this, &FWaterViewExtension::OnWorldDestroyed)
84 Вызывает QuadTreeKeyLocationMap.Empty()
```

<a id="sym-355447"></a>

## FWaterViewExtension::Deinitialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 87 · function

```
void FWaterViewExtension::Deinitialize()
```

AST · строки 87–105

```
89 Вызывает ENQUEUE_RENDER_COMMAND(DeallocateWaterInstanceDataBuffer) ( // Copy the shared ptr into a local copy for this lambda, this will increase the ref count and keep it alive on the renderthread until this lambda is executed [WaterGPUData=WaterGPUData](FRHICommandListImmediate& RHICmdList){} )
95 Если (UGerstnerWaterWaveSubsystem* GerstnerWaterWaveSubsystem = GEngine ? GEngine->GetEngineSubsystem<UGerstnerWaterWaveSubsystem>() : nullptr)
97   Вызывает GerstnerWaterWaveSubsystem->Unregister(this)
100 Записывает в CurrentNumViews значение 0
102 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.RemoveAll(this)
104 Вызывает QuadTreeKeyLocationMap.Empty()
```

<a id="sym-355448"></a>

## FWaterViewExtension::Deinitialize::__anonf202f04e0102

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 92 · function

```
FWaterViewExtension::Deinitialize::__anonf202f04e0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [WaterGPUData=WaterGPUData]
92 Пустое тело функции.
```

<a id="sym-355449"></a>

## FWaterViewExtension::UpdateGPUBuffers

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 107 · function

```
void FWaterViewExtension::UpdateGPUBuffers()
```

AST · строки 107–371

```
109 Если (bRebuildGPUData)
111   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Water::RebuildWaterGPUData)
113   Объявляет — const UWorld* WorldPtr = GetWorld();
114   Вызывает check(WorldPtr != nullptr)
115   Объявляет — FWaterBodyManager* WaterBodyManager = UWaterSubsystem::GetWaterBodyManager(WorldPtr);
116   Вызывает check(WaterBodyManager)
119   Вызывает WaterBodyManager->Shrink()
122   Операция — struct FWaterBodyData { float WaterZoneIndex; float WaveDataIndex; float NumWaves; float TargetWaveMaskDepth; float FixedVelocityXY; // Packed as two 16 bit floats. X is in the lower 16 bits. float FixedVelocityZ; float FixedZHeight; float FixedWaterDepth; }
133   Операция — static_assert(sizeof(FWaterBodyData) == 2 * sizeof(FVector4f));
135   Операция — struct FWaterZoneData { FVector2f Extent; FVector2f HeightExtent; float GroundZMin; float bIsLocalOnlyTessellation; float _Padding[2]; // Unused FWaterZoneData(const FVector2f& InExtent, const FVector2f& InHeightExtent, float InGroundZMin, float bInIsLocalOnlyTessellation) : Extent(InExtent), HeightExtent(InHeightExtent), GroundZMin(InGroundZMin), bIsLocalOnlyTessellation(bInIsLocalOnlyTessellation) {} }
147   Операция — static_assert(sizeof(FWaterZoneData) == 2 * sizeof(FVector4f));
149   Операция — struct FGerstnerWaveData { FVector2f Direction; float WaveLength; float Amplitude; float Steepness; float _Padding[3]; // Unused FGerstnerWaveData(const FGerstnerWave& Wave) : Direction(FVector2D(Wave.Direction)), WaveLength(Wave.WaveLength), Amplitude(Wave.Amplitude), Steepness(Wave.Steepness) {} }
161   Операция — static_assert(sizeof(FGerstnerWaveData) == 2 * sizeof(FVector4f));
163   Операция — struct FWaterZoneViewData { FVector2f Location; FVector2f _Padding; // Unused FWaterZoneViewData(const FVector2f& InLocation) : Location(InLocation) {} }
172   Операция — static_assert(sizeof(FWaterZoneViewData) == sizeof(FVector4f));
185   Объявляет — TArray<FWaterZoneData> WaterZoneData;
188   Вызывает WaterBodyManager->ForEachWaterZone([&WaterZoneData, this](AWaterZone* WaterZone) { const FVector2f ZoneExtent = FVector2f(FVector2D(WaterZone->GetDynamicWaterInfoExtent())); const FVector2f WaterHeightExtents = WaterZone->GetWaterHeightExtents(); const float GroundZMin = WaterZone->GetGroundZMin(); const float bIsLocalOnlyTessellation = WaterZone->IsLocalOnlyTessellationEnabled() ? 1.0f : -1.0f; WaterZoneData.Emplace(ZoneExtent, WaterHeightExtents, GroundZMin, bIsLocalOnlyTessellation); return true; })
203   Объявляет — TArray<FWaterZoneViewData> WaterZoneViewData;
205   Вызывает WaterBodyManager->ForEachWaterZone([&WaterZoneViewData, this](AWaterZone* WaterZone) { FWaterZoneInfo* WaterZoneInfo = WaterZoneInfos.Find(WaterZone); check(WaterZoneInfo != nullptr); if (WaterZoneInfo != nullptr) { for (const FWaterZoneInfo::FWaterZoneViewInfo& ViewInfos : WaterZoneInfo->ViewInfos) { // #todo_water: LWC FVector2f ZoneViewLocation = FVector2f(FVector2D(ViewInfos.Center)); WaterZoneViewData.Emplace(ZoneViewLocation); } } return true; })
225   Объявляет — TArray<FWaterBodyData> WaterBodyData;
226   Объявляет — TArray<FGerstnerWaveData> WaveData;
228   Объявляет — const int32 NumWaterBodies = WaterBodyManager->NumWaterBodies();
230   Вызывает WaterBodyData.SetNumZeroed(WaterBodyManager->MaxWaterBodyIndex())
232   Объявляет — TMap<const UGerstnerWaterWaves*, int32> GerstnerWavesIndices;
234   Вызывает WaterBodyManager->ForEachWaterBodyComponent([&WaterBodyData, &WaveData, &GerstnerWavesIndices](UWaterBodyComponent* WaterBodyComponent) { const int32 WaterZoneIndex = WaterBodyComponent->GetWaterZone() ? WaterBodyComponent->GetWaterZone()->GetWaterZoneIndex() : -1; const FVector FixedVelocity = WaterBodyComponent->GetConstantVelocity(); check(WaterBodyComponent->GetWaterBodyIndex() < WaterBodyData.Num()); FWaterBodyData& WaterBodyDataEntry = WaterBodyData[WaterBodyComponent->GetWaterBodyIndex()]; WaterBodyDataEntry.WaterZoneIndex = WaterZoneIndex; WaterBodyDataEntry.TargetWaveMaskDepth = WaterBodyComponent->TargetWaveMaskDepth; WaterBodyDataEntry.FixedVelocityXY = FMath::AsFloat(static_cast<uint32>(FFloat16(FixedVelocity.X).Encoded) | static_cast<uint32>(FFloat16(FixedVelocity.Y).Encoded) << 16u); WaterBodyDataEntry.FixedVelocityZ = static_cast<float>(FixedVelocity.Z); WaterBodyDataEntry.FixedZHeight = WaterBodyComponent->GetConstantSurfaceZ(); WaterBodyDataEntry.FixedWaterDepth = WaterBodyComponent->GetConstantDepth(); if (WaterBodyComponent->HasWaves()) { const UWaterWavesBase* WaterWavesBase = WaterBodyComponent->GetWaterWaves(); check(WaterWavesBase != nullptr); if (const UGerstnerWaterWaves* GerstnerWaves = Cast<const UGerstnerWaterWaves>(WaterWavesBase->GetWaterWaves())) { int32* WaveDataIndex = GerstnerWavesIndices.Find(GerstnerWaves); if (WaveDataIndex == nullptr) { // Where the data for this set of waves starts const int32 WaveDataBase = WaveData.Num(); WaveDataIndex = &GerstnerWavesIndices.Add(GerstnerWaves, WaveDataBase); // Some max value constexpr int32 MaxWavesPerGerstnerWaves = 4096; const TArray<FGerstnerWave>& Waves = GerstnerWaves->GetGerstnerWaves(); // Allocate for the waves in this water body const int32 NumWaves = FMath::Min(Waves.Num(), MaxWavesPerGerstnerWaves); WaveData.AddZeroed(NumWaves); for (int32 WaveIndex = 0; WaveIndex < NumWaves; WaveIndex++) { const uint32 WavesDataIndex = WaveDataBase + WaveIndex; WaveData[WavesDataIndex] = FGerstnerWaveData(Waves[WaveIndex]); } } const TArray<FGerstnerWave>& Waves = GerstnerWaves->GetGerstnerWaves(); check(WaveDataIndex); WaterBodyDataEntry.WaveDataIndex = *WaveDataIndex; WaterBodyDataEntry.NumWaves = Waves.Num(); } } return true; })
292   Объявляет — TArray<FVector4f> WaterBodyDataBuffer;
293   Объявляет — TArray<FVector4f> WaterAuxDataBuffer;
300   Вызывает WaterAuxDataBuffer.AddZeroed()
305   Объявляет — auto AppendDataToFloat4Buffer = []<typename T>(TArray<FVector4f>& Dest, const TArray<T>& Source) { constexpr int32 NumFloat4PerElement = (sizeof(T) / sizeof(FVector4f)); const int32 StartOffset = Dest.Num(); Dest.AddUninitialized(Source.Num() * NumFloat4PerElement); FMemory::Memcpy( Dest.GetData() + StartOffset, Source.GetData(), Source.Num() * sizeof(T)); return StartOffset; };
317   Вызывает AppendDataToFloat4Buffer(WaterBodyDataBuffer, WaterBodyData)
319   Объявляет — const int32 ZoneDataOffset = AppendDataToFloat4Buffer(WaterAuxDataBuffer, WaterZoneData);
320   Объявляет — const int32 ZoneViewDataOffset = AppendDataToFloat4Buffer(WaterAuxDataBuffer, WaterZoneViewData);
321   Объявляет — const int32 WaveDataOffset = AppendDataToFloat4Buffer(WaterAuxDataBuffer, WaveData);
325   Объявляет — FVector4f& OffsetData = WaterAuxDataBuffer[0];
326   Записывает в OffsetData.X значение ZoneDataOffset
327   Записывает в OffsetData.Y значение WaveDataOffset
328   Записывает в OffsetData.Z значение ZoneViewDataOffset
329   Записывает в OffsetData.W значение CurrentNumViews
332   Если (WaterBodyDataBuffer.Num() == 0)
334     Вызывает WaterBodyDataBuffer.AddZeroed()
337   Вызывает ENQUEUE_RENDER_COMMAND(AllocateWaterInstanceDataBuffer) ( [WaterGPUData=WaterGPUData, WaterAuxDataBuffer, WaterBodyDataBuffer](FRHICommandListImmediate& RHICmdList) mutable { WaterGPUData->AuxDataBuffer = UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("WaterAuxDataBuffer"), EBufferUsageFlags::VertexBuffer | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Static, ERHIAccess::SRVMask, MakeConstArrayView(WaterAuxDataBuffer) ); WaterGPUData->AuxDataSRV = RHICmdList.CreateShaderResourceView( WaterGPUData->AuxDataBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F)); WaterGPUData->WaterBodyDataBuffer = UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("WaterBodyDataBuffer"), EBufferUsageFlags::VertexBuffer | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Static, ERHIAccess::SRVMask, MakeConstArrayView(WaterBodyDataBuffer) ); WaterGPUData->WaterBodyDataSRV = RHICmdList.CreateShaderResourceView( WaterGPUData->WaterBodyDataBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F)); } )
369   Записывает в bRebuildGPUData значение false
```

<a id="sym-355450"></a>

## FWaterViewExtension::UpdateGPUBuffers::FWaterZoneData::FWaterZoneData

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 144 · function

```
FWaterViewExtension::UpdateGPUBuffers::FWaterZoneData::FWaterZoneData(const FVector2f & InExtent,const FVector2f & InHeightExtent,float InGroundZMin,float bInIsLocalOnlyTessellation)
```

AST · строки 144–145

```
145 Инициализирует — : Extent(InExtent), HeightExtent(InHeightExtent), GroundZMin(InGroundZMin), bIsLocalOnlyTessellation(bInIsLocalOnlyTessellation)
145 Пустое тело функции.
```

<a id="sym-355451"></a>

## FWaterViewExtension::UpdateGPUBuffers::FGerstnerWaveData::FGerstnerWaveData

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 158 · function

```
FWaterViewExtension::UpdateGPUBuffers::FGerstnerWaveData::FGerstnerWaveData(const FGerstnerWave & Wave)
```

AST · строки 158–159

```
159 Инициализирует — : Direction(FVector2D(Wave.Direction)), WaveLength(Wave.WaveLength), Amplitude(Wave.Amplitude), Steepness(Wave.Steepness)
159 Пустое тело функции.
```

<a id="sym-355452"></a>

## FWaterViewExtension::UpdateGPUBuffers::FWaterZoneViewData::FWaterZoneViewData

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 169 · function

```
FWaterViewExtension::UpdateGPUBuffers::FWaterZoneViewData::FWaterZoneViewData(const FVector2f & InLocation)
```

AST · строки 169–170

```
170 Инициализирует — : Location(InLocation)
170 Пустое тело функции.
```

<a id="sym-355453"></a>

## FWaterViewExtension::UpdateGPUBuffers::__anonf202f04e0202

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 189 · function

```
FWaterViewExtension::UpdateGPUBuffers::__anonf202f04e0202(AWaterZone* WaterZone)
```

Лямбда AST · строки 189–198

```
188 Захват лямбды — [&WaterZoneData, this]
190 Объявляет — const FVector2f ZoneExtent = FVector2f(FVector2D(WaterZone->GetDynamicWaterInfoExtent()));
191 Объявляет — const FVector2f WaterHeightExtents = WaterZone->GetWaterHeightExtents();
192 Объявляет — const float GroundZMin = WaterZone->GetGroundZMin();
193 Объявляет — const float bIsLocalOnlyTessellation = WaterZone->IsLocalOnlyTessellationEnabled() ? 1.0f : -1.0f;
195 Вызывает WaterZoneData.Emplace(ZoneExtent, WaterHeightExtents, GroundZMin, bIsLocalOnlyTessellation)
197 Возвращает true
```

<a id="sym-355454"></a>

## FWaterViewExtension::UpdateGPUBuffers::__anonf202f04e0302

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 206 · function

```
FWaterViewExtension::UpdateGPUBuffers::__anonf202f04e0302(AWaterZone* WaterZone)
```

Лямбда AST · строки 206–222

```
205 Захват лямбды — [&WaterZoneViewData, this]
207 Объявляет — FWaterZoneInfo* WaterZoneInfo = WaterZoneInfos.Find(WaterZone);
209 Вызывает check(WaterZoneInfo != nullptr)
211 Если (WaterZoneInfo != nullptr)
213   Перебор — for (const FWaterZoneInfo::FWaterZoneViewInfo& ViewInfos : WaterZoneInfo->ViewInfos)
216     Объявляет — FVector2f ZoneViewLocation = FVector2f(FVector2D(ViewInfos.Center));
217     Вызывает WaterZoneViewData.Emplace(ZoneViewLocation)
221 Возвращает true
```

<a id="sym-355455"></a>

## FWaterViewExtension::UpdateGPUBuffers::__anonf202f04e0402

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 235 · function

```
FWaterViewExtension::UpdateGPUBuffers::__anonf202f04e0402(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 235–289

```
234 Захват лямбды — [&WaterBodyData, &WaveData, &GerstnerWavesIndices]
236 Объявляет — const int32 WaterZoneIndex = WaterBodyComponent->GetWaterZone() ? WaterBodyComponent->GetWaterZone()->GetWaterZoneIndex() : -1;
238 Объявляет — const FVector FixedVelocity = WaterBodyComponent->GetConstantVelocity();
240 Вызывает check(WaterBodyComponent->GetWaterBodyIndex() < WaterBodyData.Num())
241 Объявляет — FWaterBodyData& WaterBodyDataEntry = WaterBodyData[WaterBodyComponent->GetWaterBodyIndex()];
242 Записывает в WaterBodyDataEntry.WaterZoneIndex значение WaterZoneIndex
243 Записывает в WaterBodyDataEntry.TargetWaveMaskDepth значение WaterBodyComponent->TargetWaveMaskDepth
244 Записывает в WaterBodyDataEntry.FixedVelocityXY значение FMath::AsFloat(static_cast<uint32>(FFloat16(FixedVelocity.X).Encoded) | static_cast<uint32>(FFloat16(FixedVelocity.Y).Encoded) << 16u)
245 Записывает в WaterBodyDataEntry.FixedVelocityZ значение static_cast<float>(FixedVelocity.Z)
246 Записывает в WaterBodyDataEntry.FixedZHeight значение WaterBodyComponent->GetConstantSurfaceZ()
247 Записывает в WaterBodyDataEntry.FixedWaterDepth значение WaterBodyComponent->GetConstantDepth()
249 Если (WaterBodyComponent->HasWaves())
251   Объявляет — const UWaterWavesBase* WaterWavesBase = WaterBodyComponent->GetWaterWaves();
252   Вызывает check(WaterWavesBase != nullptr)
253   Если (const UGerstnerWaterWaves* GerstnerWaves = Cast<const UGerstnerWaterWaves>(WaterWavesBase->GetWaterWaves()))
255     Объявляет — int32* WaveDataIndex = GerstnerWavesIndices.Find(GerstnerWaves);
257     Если (WaveDataIndex == nullptr)
260       Объявляет — const int32 WaveDataBase = WaveData.Num();
262       Записывает в WaveDataIndex значение &GerstnerWavesIndices.Add(GerstnerWaves, WaveDataBase)
265       Объявляет — constexpr int32 MaxWavesPerGerstnerWaves = 4096;
267       Объявляет — const TArray<FGerstnerWave>& Waves = GerstnerWaves->GetGerstnerWaves();
270       Объявляет — const int32 NumWaves = FMath::Min(Waves.Num(), MaxWavesPerGerstnerWaves);
271       Вызывает WaveData.AddZeroed(NumWaves)
273       Цикл — for (int32 WaveIndex = 0; WaveIndex < NumWaves; WaveIndex++)
275         Объявляет — const uint32 WavesDataIndex = WaveDataBase + WaveIndex;
276         Записывает в WaveData[WavesDataIndex] значение FGerstnerWaveData(Waves[WaveIndex])
280     Объявляет — const TArray<FGerstnerWave>& Waves = GerstnerWaves->GetGerstnerWaves();
282     Вызывает check(WaveDataIndex)
284     Записывает в WaterBodyDataEntry.WaveDataIndex значение *WaveDataIndex
285     Записывает в WaterBodyDataEntry.NumWaves значение Waves.Num()
288 Возвращает true
```

<a id="sym-355456"></a>

## FWaterViewExtension::UpdateGPUBuffers::__anonf202f04e0502

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 340 · function

```
FWaterViewExtension::UpdateGPUBuffers::__anonf202f04e0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 340–366

```
339 Захват лямбды — [WaterGPUData=WaterGPUData, WaterAuxDataBuffer, WaterBodyDataBuffer]
341 Записывает в WaterGPUData->AuxDataBuffer значение UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("WaterAuxDataBuffer"), EBufferUsageFlags::VertexBuffer | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Static, ERHIAccess::SRVMask, MakeConstArrayView(WaterAuxDataBuffer) )
348 Записывает в WaterGPUData->AuxDataSRV значение RHICmdList.CreateShaderResourceView( WaterGPUData->AuxDataBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F))
354 Записывает в WaterGPUData->WaterBodyDataBuffer значение UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("WaterBodyDataBuffer"), EBufferUsageFlags::VertexBuffer | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Static, ERHIAccess::SRVMask, MakeConstArrayView(WaterBodyDataBuffer) )
361 Записывает в WaterGPUData->WaterBodyDataSRV значение RHICmdList.CreateShaderResourceView( WaterGPUData->WaterBodyDataBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F))
```

<a id="sym-355457"></a>

## FWaterViewExtension::GetOrAddViewindex

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 373 · function

```
int32 FWaterViewExtension::GetOrAddViewindex(const FSceneView & InView)
```

AST · строки 373–378

```
375 Объявляет — const int32 ViewPlayerIndex = (InView.PlayerIndex != INDEX_NONE) ? InView.PlayerIndex : 0;
377 Возвращает ViewPlayerIndices.AddUnique(ViewPlayerIndex)
```

<a id="sym-355458"></a>

## FWaterViewExtension::GetViewIndex

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 380 · function

```
int32 FWaterViewExtension::GetViewIndex(int32 PlayerIndex) const
```

AST · строки 380–390

```
382 Объявляет — int32 OutIndex = INDEX_NONE;
384 Если (ViewPlayerIndices.Find(PlayerIndex, OutIndex))
386   Возвращает OutIndex
389 Возвращает OutIndex
```

<a id="sym-355459"></a>

## FWaterViewExtension::GetViewIndex

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 392 · function

```
int32 FWaterViewExtension::GetViewIndex(const FSceneView & InView) const
```

AST · строки 392–396

```
394 Объявляет — const int32 PlayerIndex = (InView.PlayerIndex != INDEX_NONE) ? InView.PlayerIndex : 0;
395 Возвращает GetViewIndex(PlayerIndex)
```

<a id="sym-355460"></a>

## FWaterViewExtension::SetupViewFamily

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 398 · function

```
void FWaterViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 398–401

```
399 Пустое тело функции.
```

<a id="sym-355461"></a>

## FWaterViewExtension::UpdateViewInfo

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 403 · function

```
void FWaterViewExtension::UpdateViewInfo(AWaterZone * WaterZone,const FSceneView & InView)
```

AST · строки 403–450

```
405 Объявляет — const int32 ViewPlayerIndex = GetViewIndex(InView);
406 Вызывает check(ViewPlayerIndex != INDEX_NONE)
408 Вызывает check(WaterZone != nullptr)
410 Объявляет — const FVector ViewLocation = InView.ViewLocation;
412 Объявляет — FWaterZoneInfo* WaterZoneInfo = WaterZoneInfos.Find(WaterZone);
413 Если (ensureMsgf(WaterZoneInfo != nullptr, TEXT("We are trying to render a water info texture for a water zone that is not registered!")))
415   Объявляет — FWaterZoneInfo::FWaterZoneViewInfo& WaterZoneViewInfo = WaterZoneInfo->ViewInfos[ViewPlayerIndex];
417   Если (WaterZone->IsLocalOnlyTessellationEnabled())
419     Объявляет — UWaterMeshComponent* WaterMesh = WaterZone->GetWaterMeshComponent();
420     Вызывает check(WaterMesh)
422     Объявляет — const double TileSize = WaterMesh->GetTileSize();
427     Объявляет — FVector SlidingWindowCenter = ViewLocation.GridSnap(TileSize);
429     Объявляет — const FVector2D SlidingWindowHalfExtent(WaterZone->GetDynamicWaterInfoExtent() / 2.0);
431     Записывает в WaterZoneViewInfo.Center значение SlidingWindowCenter
434     Объявляет — const FVector2D UpdateMargin(CVarLocalTessellationUpdateMargin.GetValueOnGameThread());
437     Объявляет — const FVector2D UpdateExtents = FVector2D::Max(FVector2D(1., 1.), SlidingWindowHalfExtent - UpdateMargin);
438     Вызывает WaterZoneViewInfo.UpdateBounds.Emplace(FVector2D(SlidingWindowCenter) - UpdateExtents, FVector2D(SlidingWindowCenter) + UpdateExtents)
441     Вызывает MarkGPUDataDirty()
443   Иначе
445     Вызывает WaterZoneViewInfo.UpdateBounds.Reset()
446     Записывает в WaterZoneViewInfo.Center значение WaterZone->GetActorLocation()
447     Вызывает MarkGPUDataDirty()
```

<a id="sym-355462"></a>

## FWaterViewExtension::RenderWaterInfoTexture

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 452 · function

```
void FWaterViewExtension::RenderWaterInfoTexture(FSceneViewFamily & InViewFamily,FSceneView & InView,const FWaterZoneInfo * WaterZoneInfo,FSceneInterface * Scene,const FVector & ZoneCenter)
```

AST с фрагментами · строки 452–475

```
454 Объявляет — const int32 WaterInfoRenderMethod = CVarWaterInfoRenderMethod.GetValueOnGameThread();
456 Объявляет — int32 ViewPlayerIndex = GetViewIndex(InView);
457 Вызывает check(ViewPlayerIndex != INDEX_NONE)
459 Объявляет — const UE::WaterInfo::FRenderingContext& Context(WaterZoneInfo->RenderContext);
462 Если (WaterInfoRenderMethod == 2)
464   Вызывает UE::WaterInfo::UpdateWaterInfoRendering_CustomRenderPass(Scene, InViewFamily, Context, ViewPlayerIndex, ZoneCenter)
467 Иначе
467   Если (WaterInfoRenderMethod == 1)
469     Вызывает UE::WaterInfo::UpdateWaterInfoRendering2(InView, Context, ViewPlayerIndex, ZoneCenter)
471   Иначе
471     Если (WaterInfoRenderMethod == 0)
473       Вызывает UE_LOGF(LogWater, Error, "Water Info Render Method 0 is deprecated and no longer functions! Please set r.Water.WaterInfo.RenderMethod to either 1 or 2")
```

<a id="sym-355463"></a>

## FWaterViewExtension::SetupView

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 477 · function

```
void FWaterViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST с фрагментами · строки 477–641

```
479 Если (CVarLocalTessellationFreeze.GetValueOnGameThread())
481   Завершает вызов без значения
484 Объявляет — const FVector ViewLocation = InView.ViewLocation;
486 Объявляет — const TWeakObjectPtr<UWorld> WorldPtr = GetWorld();
488 Если (!ensureMsgf(WorldPtr.IsValid(), TEXT("FWaterViewExtension::SetupView was called while its owning world is not valid! Lifetime of the WaterViewExtension is tied to the world, this should be impossible!")))
490   Завершает вызов без значения
493 Объявляет — int32 NumViews = 1;
495 Если (WorldPtr->GetGameInstance())
497   Записывает в NumViews значение WorldPtr->GetGameInstance()->GetLocalPlayers().Num()
502 Объявляет — static bool bUpdatingWaterInfo = false;
503 Если (bUpdatingWaterInfo)
505   Завершает вызов без значения
507 Записывает в bUpdatingWaterInfo значение true
508 Операция — ON_SCOPE_EXIT { bUpdatingWaterInfo = false; }
510 Объявляет — int32 ViewPlayerIndex = GetOrAddViewindex(InView);
512 Объявляет — FSceneInterface* Scene = WorldPtr.Get()->Scene;
513 Вызывает check(Scene != nullptr)
516 Если (bWaterInfoTextureRebuildPending)
518   Вызывает ViewPlayerIndices.Empty()
520   Объявляет — TWeakPtr<FWaterViewExtension, ESPMode::ThreadSafe> WaterViewExtension = UWaterSubsystem::GetWaterViewExtensionWeakPtr(WorldPtr.Get());
522   Вызывает ENQUEUE_RENDER_COMMAND(WaterViewExtensionNonDataViewsQuadtreeKeysReset)( [WaterViewExtension](FRHICommandList& THICmdList) { if (TSharedPtr<FWaterViewExtension, ESPMode::ThreadSafe> WaterViewExtensionPtr = WaterViewExtension.Pin(); WaterViewExtensionPtr.IsValid()) { WaterViewExtensionPtr->NonDataViewsQuadtreeKeys.Empty(); } })
531 Иначе
533   Если (ShouldHaveWaterZoneViewData(InView))
535     Если (CurrentNumViews != NumViews)
537       Перебор — for (AWaterZone* WaterZone : TActorRange<AWaterZone>(WorldPtr.Get()))
539         Если (WaterZone->HasActorRegisteredAllComponents())
541           Объявляет — FWaterZoneInfo& WaterZoneInfo = WaterZoneInfos.FindChecked(WaterZone);
544           Записывает в WaterZone->WaterInfoTextureArrayNumSlices значение WaterZone->IsLocalOnlyTessellationEnabled() ? NumViews : 1
546           Вызывает WaterZone->MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture)
550           Вызывает WaterZoneInfo.ViewInfos.Empty()
552           Цикл — for (int i = 0; i < NumViews; ++i)
554             Вызывает WaterZoneInfo.ViewInfos.Emplace(FWaterZoneInfo::FWaterZoneViewInfo())
558         Вызывает UE_LOGF(LogWater, Verbose, "Number of views changed. Water Zone (%ls) ViewInfos was reset.", *GetNameSafe(WaterZone))
561       Записывает в CurrentNumViews значение NumViews
562       Записывает в bWaterInfoTextureRebuildPending значение true
564       Завершает вызов без значения
568     Перебор — for (AWaterZone* WaterZone : TActorRange<AWaterZone>(WorldPtr.Get()))
570       Если (WaterZone->HasActorRegisteredAllComponents())
572         Объявляет — FWaterZoneInfo& WaterZoneInfo = WaterZoneInfos.FindChecked(WaterZone);
574         Если (WaterZone->WaterInfoTextureArray.Get() == nullptr)
576           Переходит к следующей итерации — continue;
579         Если (CVarDrawPerViewDebugInfo.GetValueOnGameThread())
581           Вызывает DrawDebugInfo(InView, WaterZone)
584         Объявляет — FWaterZoneInfo::FWaterZoneViewInfo& WaterZoneViewInfo = WaterZoneInfo.ViewInfos[ViewPlayerIndex];
586         Объявляет — bool bBoundsUpdateNeeded = WaterZone->IsLocalOnlyTessellationEnabled() && (!WaterZoneViewInfo.UpdateBounds.IsSet() || !WaterZoneViewInfo.UpdateBounds->IsInside(FVector2D(ViewLocation)));
587         Обновляет bBoundsUpdateNeeded операцией |= с WaterZoneViewInfo.bIsDirty
588         Обновляет bBoundsUpdateNeeded операцией |= с bForceBoundsUpdate
590         Если (bBoundsUpdateNeeded)
592           Вызывает UpdateViewInfo(WaterZone, InView)
594           Вызывает UE_LOGF(LogWater, Verbose, "Water Zone (%ls) ViewInfo for view %d updated.", *GetNameSafe(WaterZone), ViewPlayerIndex)
597           Если (WaterZone->IsLocalOnlyTessellationEnabled() || ViewPlayerIndex == 0)
599             Вызывает RenderWaterInfoTexture(InViewFamily, InView, &WaterZoneInfo, Scene, WaterZoneViewInfo.Center)
602           Записывает в WaterZoneViewInfo.bShouldUpdateQuadtree значение true
603           Записывает в bAnyQuadTreeUpdateRequired значение true
607         Объявляет — UWaterMeshComponent* WaterMeshComponent = WaterZone->GetWaterMeshComponent();
608         Вызывает check(WaterMeshComponent != nullptr)
610         Объявляет — FWaterMeshSceneProxy* SceneProxy = static_cast<FWaterMeshSceneProxy*>(WaterMeshComponent->GetSceneProxy());
612         Если (SceneProxy != nullptr)
614           Обновляет bAnyQuadTreeUpdateRequired операцией |= с (SceneProxy != WaterZoneViewInfo.OldSceneProxy)
618         Записывает в WaterZoneViewInfo.bIsDirty значение false
623   Если (bRequestForcedBoundsUpdate)
625     Записывает в bForceBoundsUpdate значение true
626     Записывает в bRequestForcedBoundsUpdate значение false
628     Вызывает UE_LOGF(LogWater, Verbose, "Forced Bounds Update requested for view %d.", ViewPlayerIndex)
630   Иначе
632     Записывает в bForceBoundsUpdate значение false
640 Вызывает UpdateGPUBuffers()
```

<a id="sym-355464"></a>

## FWaterViewExtension::SetupView::__anonf202f04e0602

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 524 · function

```
FWaterViewExtension::SetupView::__anonf202f04e0602(FRHICommandList& THICmdList)
```

Лямбда AST · строки 524–529

```
523 Захват лямбды — [WaterViewExtension]
525 Если (TSharedPtr<FWaterViewExtension, ESPMode::ThreadSafe> WaterViewExtensionPtr = WaterViewExtension.Pin(); WaterViewExtensionPtr.IsValid())
527   Вызывает WaterViewExtensionPtr->NonDataViewsQuadtreeKeys.Empty()
```

<a id="sym-355465"></a>

## FWaterViewExtension::BeginRenderViewFamily

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 643 · function

```
void FWaterViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 643–776

```
645 Если (bWaterInfoTextureRebuildPending)
647   Завершает вызов без значения
650 Объявляет — const TWeakObjectPtr<UWorld> WorldPtr = GetWorld();
652 Если (!ensureMsgf(WorldPtr.IsValid(), TEXT("FWaterViewExtension::BeginRenderViewFamily was called while it's owning world is not valid! Lifetime of the WaterViewExtension is tied to the world, this should be impossible!")))
654   Завершает вызов без значения
657 Объявляет — bool bHadWaterZoneViewData = false;
659 Перебор — for (const FSceneView* View : InViewFamily.Views)
664   Если (ShouldHaveWaterZoneViewData(*View))
666     Записывает в bHadWaterZoneViewData значение true
668     Если (!bAnyQuadTreeUpdateRequired)
670       Переходит к следующей итерации — continue;
673     Перебор — for (AWaterZone* WaterZone : TActorRange<AWaterZone>(WorldPtr.Get()))
675       Объявляет — int32 ViewPlayerIndex = GetViewIndex(*View);
676       Вызывает check(ViewPlayerIndex != INDEX_NONE)
678       Если (WaterZone->HasActorRegisteredAllComponents())
680         Объявляет — FWaterZoneInfo& WaterZoneInfo = WaterZoneInfos.FindChecked(WaterZone);
682         Если (WaterZone->WaterInfoTextureArray.Get() == nullptr)
684           Переходит к следующей итерации — continue;
687         Объявляет — FWaterZoneInfo::FWaterZoneViewInfo& WaterZoneViewInfo = WaterZoneInfo.ViewInfos[ViewPlayerIndex];
689         Объявляет — UWaterMeshComponent* WaterMeshComponent = WaterZone->GetWaterMeshComponent();
690         Вызывает check(WaterMeshComponent != nullptr)
692         Объявляет — FWaterMeshSceneProxy* SceneProxy = static_cast<FWaterMeshSceneProxy*>(WaterMeshComponent->GetSceneProxy());
694         Если (SceneProxy != nullptr)
697           Если (WaterZone->IsLocalOnlyTessellationEnabled() && (WaterZoneViewInfo.bShouldUpdateQuadtree || SceneProxy != WaterZoneViewInfo.OldSceneProxy))
699             Объявляет — int32 QuadtreeKey = View->PlayerIndex;
700             Объявляет — FVector2D QuadtreeLocation = WaterZoneViewInfo.UpdateBounds->GetCenter();
702             Вызывает ENQUEUE_RENDER_COMMAND(WaterViewExtensionQuadtreeUpdate)( [SceneProxy, QuadtreeKey, QuadtreeLocation](FRHICommandList& THICmdList) { // TODO: We could add a CreateOrUpdateViewWaterQuadTree to WaterSceneProxy // if the creation fails it means a quadtree for the current view already exists, so we just update it if (!SceneProxy->CreateViewWaterQuadTree(QuadtreeKey, QuadtreeLocation)) { bool bResult = SceneProxy->UpdateViewWaterQuadTree(QuadtreeKey, QuadtreeLocation); check(bResult); } })
715             Вызывает UE_LOGF(LogWater, Verbose, "Water Zone (%ls) queued a quadtree update for view %d updated.", *GetNameSafe(WaterZone), ViewPlayerIndex)
717             Записывает в WaterZoneViewInfo.bShouldUpdateQuadtree значение false
721         Записывает в WaterZoneViewInfo.OldSceneProxy значение SceneProxy
725   Иначе
729     Перебор — for (AWaterZone* WaterZone : TActorRange<AWaterZone>(WorldPtr.Get()))
731       Если (WaterZone->WaterInfoTextureArray.Get() == nullptr)
733         Переходит к следующей итерации — continue;
736       Если (WaterZone->HasActorRegisteredAllComponents())
738         Если (WaterZone->IsLocalOnlyTessellationEnabled())
740           Объявляет — UWaterMeshComponent* WaterMeshComponent = WaterZone->GetWaterMeshComponent();
741           Вызывает check(WaterMeshComponent != nullptr)
743           Объявляет — FWaterMeshSceneProxy* SceneProxy = static_cast<FWaterMeshSceneProxy*>(WaterMeshComponent->GetSceneProxy());
744           Если (SceneProxy != nullptr)
746             Объявляет — const FVector2D ViewPosition2D = FVector2D(View->ViewLocation);
747             Объявляет — FSceneViewStateInterface* ViewState = View->State;
749             Объявляет — TWeakPtr<FWaterViewExtension, ESPMode::ThreadSafe> WaterViewExtension = UWaterSubsystem::GetWaterViewExtensionWeakPtr(WorldPtr.Get());
751             Вызывает ENQUEUE_RENDER_COMMAND(WaterViewExtensionNonDataViewsQuadtreeKeysUpdate)( [WaterViewExtension, SceneProxy, ViewPosition2D, ViewState](FRHICommandList& THICmdList) { if (TSharedPtr<FWaterViewExtension, ESPMode::ThreadSafe> WaterViewExtensionPtr = WaterViewExtension.Pin(); WaterViewExtensionPtr.IsValid()) { WaterViewExtensionPtr->NonDataViewsQuadtreeKeys.Add(ViewState, SceneProxy->FindBestQuadTreeForViewLocation(ViewPosition2D)); } })
760             Вызывает UE_LOGF(LogWater, Verbose, "Water Zone (%ls) queued a search for the closest quadtree for a View (0x%p) which has no WaterInfo.", *GetNameSafe(WaterZone), View)
772 Если (bHadWaterZoneViewData)
774   Записывает в bAnyQuadTreeUpdateRequired значение false
```

<a id="sym-355466"></a>

## FWaterViewExtension::BeginRenderViewFamily::__anonf202f04e0702

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 704 · function

```
FWaterViewExtension::BeginRenderViewFamily::__anonf202f04e0702(FRHICommandList& THICmdList)
```

Лямбда AST · строки 704–713

```
703 Захват лямбды — [SceneProxy, QuadtreeKey, QuadtreeLocation]
707 Если (!SceneProxy->CreateViewWaterQuadTree(QuadtreeKey, QuadtreeLocation))
709   Объявляет — bool bResult = SceneProxy->UpdateViewWaterQuadTree(QuadtreeKey, QuadtreeLocation);
711   Вызывает check(bResult)
```

<a id="sym-355467"></a>

## FWaterViewExtension::BeginRenderViewFamily::__anonf202f04e0802

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 753 · function

```
FWaterViewExtension::BeginRenderViewFamily::__anonf202f04e0802(FRHICommandList& THICmdList)
```

Лямбда AST · строки 753–758

```
752 Захват лямбды — [WaterViewExtension, SceneProxy, ViewPosition2D, ViewState]
754 Если (TSharedPtr<FWaterViewExtension, ESPMode::ThreadSafe> WaterViewExtensionPtr = WaterViewExtension.Pin(); WaterViewExtensionPtr.IsValid())
756   Вызывает WaterViewExtensionPtr->NonDataViewsQuadtreeKeys.Add(ViewState, SceneProxy->FindBestQuadTreeForViewLocation(ViewPosition2D))
```

<a id="sym-355468"></a>

## FWaterViewExtension::ShouldHaveWaterZoneViewData

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 778 · function

```
bool FWaterViewExtension::ShouldHaveWaterZoneViewData(const FSceneView & InView) const
```

AST · строки 778–786

```
783 Возвращает (!InView.bIsSceneCapture || IsRunningCommandlet()) && !InView.bIsSceneCaptureCube && !InView.bIsReflectionCapture && !InView.bIsPlanarReflection && !InView.bIsVirtualTexture // Also don't update water info texture when rendering hit proxies as it bypasses custom render passes && !InView.Family->EngineShowFlags.HitProxies
```

<a id="sym-355469"></a>

## FWaterViewExtension::DrawDebugInfo

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 788 · function

```
void FWaterViewExtension::DrawDebugInfo(const FSceneView & InView,AWaterZone * WaterZone)
```

AST · строки 788–819

```
790 Если (GEngine)
792   Объявляет — FWaterZoneInfo& WaterZoneInfo = WaterZoneInfos.FindChecked(WaterZone);
794   Объявляет — const FVector ViewLocation = InView.ViewLocation;
795   Объявляет — int32 ViewPlayerIndex = GetViewIndex(InView);
796   Вызывает check(ViewPlayerIndex != INDEX_NONE)
798   Объявляет — FWaterZoneInfo::FWaterZoneViewInfo& WaterZoneViewInfo = WaterZoneInfo.ViewInfos[ViewPlayerIndex];
800   Объявляет — FVector2D Center = FVector2D::Zero();
801   Объявляет — FVector2D Extents = FVector2D::Zero();
802   Объявляет — FVector SnappedCenter = WaterZoneViewInfo.Center;
804   Если (WaterZoneViewInfo.UpdateBounds.IsSet())
806     Вызывает WaterZoneViewInfo.UpdateBounds.GetValue().GetCenterAndExtents(Center, Extents)
809   Объявляет — FColor Colors[4] = { FColor::Yellow, FColor::Green, FColor::Red, FColor::Blue };
811   Если (ViewPlayerIndex < 4)
813     Объявляет — int32 StartingOffset = ViewPlayerIndex * 3;
814     Вызывает GEngine->AddOnScreenDebugMessage(StartingOffset, 0.01f, Colors[ViewPlayerIndex], FString::Printf(TEXT("View %d Location: %f, %f, %f"), ViewPlayerIndex, ViewLocation.X, ViewLocation.Y, ViewLocation.Z))
815     Вызывает GEngine->AddOnScreenDebugMessage(StartingOffset + 1, 0.01f, Colors[ViewPlayerIndex], FString::Printf(TEXT("Center: %f, %f; Extents: %f, %f"), Center.X, Center.Y, Extents.X, Extents.Y))
816     Вызывает GEngine->AddOnScreenDebugMessage(StartingOffset + 2, 0.01f, Colors[ViewPlayerIndex], FString::Printf(TEXT("Snapped Center: %f, %f"), SnappedCenter.X, SnappedCenter.Y))
```

<a id="sym-355470"></a>

## FWaterViewExtension::PreRenderViewFamily_RenderThread

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 821 · function

```
void FWaterViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 821–824

```
822 Пустое тело функции.
```

<a id="sym-355471"></a>

## FWaterViewExtension::PreRenderView_RenderThread

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 826 · function

```
void FWaterViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 826–851

```
828 Если (WaterGPUData->WaterBodyDataSRV && WaterGPUData->AuxDataSRV)
831   Записывает в InView.WaterDataBuffer значение WaterGPUData->AuxDataSRV
832   Записывает в InView.WaterIndirectionBuffer значение WaterGPUData->WaterBodyDataSRV
836 Объявляет — int32 WaterInfoTextureIndex = GetViewIndex(InView);
840 Объявляет — const int32* QuadtreeKey = NonDataViewsQuadtreeKeys.Find(InView.State);
841 Если (QuadtreeKey != nullptr)
844   Записывает в WaterInfoTextureIndex значение *QuadtreeKey
847 Записывает в WaterInfoTextureIndex значение (WaterInfoTextureIndex != INDEX_NONE) ? WaterInfoTextureIndex : 0
849 Записывает в InView.WaterInfoTextureViewIndex значение WaterInfoTextureIndex
```

<a id="sym-355472"></a>

## FWaterViewExtension::PreRenderBasePass_RenderThread

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 853 · function

```
void FWaterViewExtension::PreRenderBasePass_RenderThread(FRDGBuilder & GraphBuilder,bool bDepthBufferIsPopulated)
```

AST · строки 853–859

```
855 Перебор — for (FWaterMeshGPUWork::FCallback& Callback : GWaterMeshGPUWork.Callbacks)
857   Вызывает Callback.Function(GraphBuilder, bDepthBufferIsPopulated)
```

<a id="sym-355473"></a>

## FWaterViewExtension::MarkWaterInfoTextureForRebuild

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 861 · function

```
void FWaterViewExtension::MarkWaterInfoTextureForRebuild(const UE::WaterInfo::FRenderingContext & RenderContext)
```

AST · строки 861–880

```
863 Вызывает MarkGPUDataDirty()
865 Записывает в bWaterInfoTextureRebuildPending значение false
869 Объявляет — FWaterZoneInfo* WaterZoneInfo = WaterZoneInfos.Find(RenderContext.ZoneToRender);
871 Если (WaterZoneInfo != nullptr)
873   Записывает в WaterZoneInfo->RenderContext значение RenderContext
875   Цикл — for (int i = 0; i < WaterZoneInfo->ViewInfos.Num(); ++i)
877     Записывает в WaterZoneInfo->ViewInfos[i].bIsDirty значение true
```

<a id="sym-355474"></a>

## FWaterViewExtension::MarkGPUDataDirty

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 882 · function

```
void FWaterViewExtension::MarkGPUDataDirty()
```

Выполняет присваивание bRebuildGPUData из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 882–885

```
884 Записывает в bRebuildGPUData значение true
```

<a id="sym-355475"></a>

## FWaterViewExtension::AddWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 887 · function

```
void FWaterViewExtension::AddWaterZone(AWaterZone * InWaterZone)
```

AST · строки 887–898

```
889 Вызывает check(!WaterZoneInfos.Contains(InWaterZone))
890 Объявляет — FWaterZoneInfo& WaterZoneInfo = WaterZoneInfos.Emplace(InWaterZone);
894 Записывает в CurrentNumViews значение 0
895 Вызывает WaterZoneInfo.ViewInfos.Emplace(FWaterZoneInfo::FWaterZoneViewInfo())
897 Вызывает UE_LOGF(LogWater, Verbose, "Water Zone (%ls): AddWaterZone was called.", *GetNameSafe(InWaterZone))
```

<a id="sym-355476"></a>

## FWaterViewExtension::RemoveWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 900 · function

```
void FWaterViewExtension::RemoveWaterZone(AWaterZone * InWaterZone)
```

AST · строки 900–905

```
902 Вызывает WaterZoneInfos.FindAndRemoveChecked(InWaterZone)
904 Вызывает UE_LOGF(LogWater, Verbose, "Water Zone (%ls): RemoveWaterZone was called.", *GetNameSafe(InWaterZone))
```

<a id="sym-355477"></a>

## FWaterViewExtension::GetZoneLocation

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 907 · function

```
bool FWaterViewExtension::GetZoneLocation(const AWaterZone * InWaterZone,int32 PlayerIndex,FVector & OutLocation) const
```

AST · строки 907–927

```
909 Если (ensure(InWaterZone->HasActorRegisteredAllComponents()))
911   Объявляет — const FWaterZoneInfo* WaterZoneInfo = WaterZoneInfos.Find(InWaterZone);
912   Если (ensure(WaterZoneInfo))
914     Объявляет — int32 ViewPlayerIndex = GetViewIndex(PlayerIndex);
916     Если (ViewPlayerIndex != INDEX_NONE && ViewPlayerIndex < WaterZoneInfo->ViewInfos.Num())
918       Записывает в OutLocation значение WaterZoneInfo->ViewInfos[ViewPlayerIndex].Center
919       Возвращает true
924 Вызывает UE_LOGF(LogWater, Verbose, "Water Zone (%ls) called FWaterViewExtension::GetZoneLocation() but didn't get a valid location because of missing/uninitialized WaterZoneInfo->ViewInfos.", *GetNameSafe(InWaterZone))
926 Возвращает false
```

<a id="sym-355478"></a>

## FWaterViewExtension::CreateSceneProxyQuadtrees

Plugins/Experimental/Water/Source/Runtime/Private/WaterViewExtension.cpp, строка 929 · function

```
void FWaterViewExtension::CreateSceneProxyQuadtrees(FWaterMeshSceneProxy * SceneProxy)
```

AST · строки 929–935

```
931 Перебор — for (auto& Pair : QuadTreeKeyLocationMap)
933   Вызывает SceneProxy->CreateViewWaterQuadTree(Pair.Key, Pair.Value)
```

<a id="sym-355479"></a>

## UWaterWavesBase::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 9 · function

```
void UWaterWavesBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 9–14

```
11 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
13 Вызывает OnUpdateWavesData.Broadcast(this, PropertyChangedEvent.ChangeType)
```

<a id="sym-355480"></a>

## UWaterWavesAsset::UWaterWavesAsset

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 20 · function

```
UWaterWavesAsset::UWaterWavesAsset()
```

AST · строки 20–24

```
23 Записывает в WaterWaves значение CreateDefaultSubobject<UGerstnerWaterWaves>(TEXT("WaterWaves"), /* bTransient = */false)
```

<a id="sym-355481"></a>

## UWaterWavesAsset::SetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 26 · function

```
void UWaterWavesAsset::SetWaterWaves(UWaterWaves * InWaterWaves)
```

AST · строки 26–41

```
28 Если (InWaterWaves != WaterWaves)
30   Ветка препроцессора — #if WITH_EDITOR
31     Вызывает RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */false)
34   Записывает в WaterWaves значение InWaterWaves
36   Ветка препроцессора — #if WITH_EDITOR
37     Вызывает RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */true)
38     Вызывает OnUpdateWavesAssetData.Broadcast(this, EPropertyChangeType::ValueSet)
```

<a id="sym-355482"></a>

## UWaterWavesAsset::BeginDestroy

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 43 · function

```
void UWaterWavesAsset::BeginDestroy()
```

AST · строки 43–50

```
45 Вызывает Super::BeginDestroy()
47 Ветка препроцессора — #if WITH_EDITOR
48   Вызывает RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */false)
```

<a id="sym-355483"></a>

## UWaterWavesAsset::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 53 · function

```
void UWaterWavesAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 53–58

```
55 Вызывает Super::PostDuplicate(DuplicateMode)
57 Вызывает RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */true)
```

<a id="sym-355484"></a>

## UWaterWavesAsset::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 60 · function

```
void UWaterWavesAsset::PostLoad()
```

AST · строки 60–65

```
62 Вызывает Super::PostLoad()
64 Вызывает RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */true)
```

<a id="sym-355485"></a>

## UWaterWavesAsset::PreEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 67 · function

```
void UWaterWavesAsset::PreEditUndo()
```

AST · строки 67–73

```
69 Вызывает Super::PreEditUndo()
72 Вызывает RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */false)
```

<a id="sym-355486"></a>

## UWaterWavesAsset::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 75 · function

```
void UWaterWavesAsset::PostEditUndo()
```

AST · строки 75–81

```
77 Вызывает Super::PostEditUndo()
80 Вызывает RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */true)
```

<a id="sym-355487"></a>

## UWaterWavesAsset::PreEditChange

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 83 · function

```
void UWaterWavesAsset::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 83–92

```
85 Вызывает Super::PreEditChange(PropertyAboutToChange)
87 Объявляет — const FName PropertyName = PropertyAboutToChange ? PropertyAboutToChange->GetFName() : NAME_None;
88 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaterWavesAsset, WaterWaves))
90   Вызывает RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */false)
```

<a id="sym-355488"></a>

## UWaterWavesAsset::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 95 · function

```
void UWaterWavesAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 95–105

```
97 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
99 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UWaterWavesAsset, WaterWaves))
101   Вызывает RegisterOnUpdateWavesData(WaterWaves, /*bRegister = */true)
104 Вызывает OnUpdateWavesAssetData.Broadcast(this, PropertyChangedEvent.ChangeType)
```

<a id="sym-355489"></a>

## UWaterWavesAsset::OnWavesDataUpdated

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 107 · function

```
void UWaterWavesAsset::OnWavesDataUpdated(UWaterWavesBase * InWaterWaves,EPropertyChangeType::Type InChangeType)
```

Передаёт управление OnUpdateWavesAssetData.Broadcast с аргументами this, InChangeType. Сам вызов записан как отдельная инструкция.

AST · строки 107–111

```
110 Вызывает OnUpdateWavesAssetData.Broadcast(this, InChangeType)
```

<a id="sym-355490"></a>

## UWaterWavesAsset::RegisterOnUpdateWavesData

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 113 · function

```
void UWaterWavesAsset::RegisterOnUpdateWavesData(UWaterWaves * InWaterWaves,bool bRegister)
```

AST · строки 113–126

```
115 Если (InWaterWaves != nullptr)
117   Если (bRegister)
119     Вызывает InWaterWaves->OnUpdateWavesData.AddUObject(this, &UWaterWavesAsset::OnWavesDataUpdated)
121   Иначе
123     Вызывает InWaterWaves->OnUpdateWavesData.RemoveAll(this)
```

<a id="sym-355491"></a>

## UWaterWavesAssetReference::SetWaterWavesAsset

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 133 · function

```
void UWaterWavesAssetReference::SetWaterWavesAsset(UWaterWavesAsset * InWaterWavesAsset)
```

AST · строки 133–148

```
135 Если (InWaterWavesAsset != WaterWavesAsset)
137   Ветка препроцессора — #if WITH_EDITOR
138     Вызывает RegisterOnUpdateWavesAssetData(WaterWavesAsset, /*bRegister = */false)
141   Записывает в WaterWavesAsset значение InWaterWavesAsset
143   Ветка препроцессора — #if WITH_EDITOR
144     Вызывает RegisterOnUpdateWavesAssetData(WaterWavesAsset, /*bRegister = */true)
145     Вызывает OnUpdateWavesData.Broadcast(this, EPropertyChangeType::ValueSet)
```

<a id="sym-355492"></a>

## UWaterWavesAssetReference::BeginDestroy

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 150 · function

```
void UWaterWavesAssetReference::BeginDestroy()
```

AST · строки 150–157

```
152 Вызывает Super::BeginDestroy()
154 Ветка препроцессора — #if WITH_EDITOR
155   Вызывает RegisterOnUpdateWavesAssetData(WaterWavesAsset, /*bRegister = */false)
```

<a id="sym-355493"></a>

## UWaterWavesAssetReference::GetMaxWaveHeight

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 159 · function

```
float UWaterWavesAssetReference::GetMaxWaveHeight() const
```

AST · строки 159–167

```
161 Если (const UWaterWaves* Waves = GetWaterWaves())
163   Возвращает Waves->GetMaxWaveHeight()
166 Возвращает 0.0f
```

<a id="sym-355494"></a>

## UWaterWavesAssetReference::GetWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 169 · function

```
float UWaterWavesAssetReference::GetWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime,FVector & OutNormal) const
```

AST · строки 169–177

```
171 Если (const UWaterWaves* Waves = GetWaterWaves())
173   Возвращает Waves->GetWaveHeightAtPosition(InPosition, InWaterDepth, InTime, OutNormal)
176 Возвращает 0.0f
```

<a id="sym-355495"></a>

## UWaterWavesAssetReference::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 179 · function

```
float UWaterWavesAssetReference::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime) const
```

AST · строки 179–187

```
181 Если (const UWaterWaves* Waves = GetWaterWaves())
183   Возвращает Waves->GetSimpleWaveHeightAtPosition(InPosition, InWaterDepth, InTime)
186 Возвращает 0.0f
```

<a id="sym-355496"></a>

## UWaterWavesAssetReference::GetWaveAttenuationFactor

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 189 · function

```
float UWaterWavesAssetReference::GetWaveAttenuationFactor(const FVector & InPosition,float InWaterDepth,float InTargetWaveMaskDepth) const
```

AST · строки 189–197

```
191 Если (const UWaterWaves* Waves = GetWaterWaves())
193   Возвращает Waves->GetWaveAttenuationFactor(InPosition, InWaterDepth, InTargetWaveMaskDepth)
196 Возвращает 1.0f
```

<a id="sym-355497"></a>

## UWaterWavesAssetReference::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 200 · function

```
void UWaterWavesAssetReference::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 200–205

```
202 Вызывает Super::PostDuplicate(DuplicateMode)
204 Вызывает RegisterOnUpdateWavesAssetData(WaterWavesAsset, /*bRegister = */true)
```

<a id="sym-355498"></a>

## UWaterWavesAssetReference::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 207 · function

```
void UWaterWavesAssetReference::PostLoad()
```

AST · строки 207–212

```
209 Вызывает Super::PostLoad()
211 Вызывает RegisterOnUpdateWavesAssetData(WaterWavesAsset, /*bRegister = */true)
```

<a id="sym-355499"></a>

## UWaterWavesAssetReference::PreEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 214 · function

```
void UWaterWavesAssetReference::PreEditUndo()
```

AST · строки 214–220

```
216 Вызывает Super::PreEditUndo()
219 Вызывает RegisterOnUpdateWavesAssetData(WaterWavesAsset, /*bRegister = */false)
```

<a id="sym-355500"></a>

## UWaterWavesAssetReference::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 222 · function

```
void UWaterWavesAssetReference::PostEditUndo()
```

AST · строки 222–228

```
224 Вызывает Super::PostEditUndo()
227 Вызывает RegisterOnUpdateWavesAssetData(WaterWavesAsset, /*bRegister = */true)
```

<a id="sym-355501"></a>

## UWaterWavesAssetReference::PreEditChange

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 230 · function

```
void UWaterWavesAssetReference::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 230–239

```
232 Вызывает Super::PreEditChange(PropertyAboutToChange)
234 Объявляет — const FName PropertyName = PropertyAboutToChange ? PropertyAboutToChange->GetFName() : NAME_None;
235 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaterWavesAssetReference, WaterWavesAsset))
237   Вызывает RegisterOnUpdateWavesAssetData(WaterWavesAsset, /*bRegister = */false)
```

<a id="sym-355502"></a>

## UWaterWavesAssetReference::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 241 · function

```
void UWaterWavesAssetReference::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 241–251

```
243 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
245 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UWaterWavesAssetReference, WaterWavesAsset))
247   Вызывает RegisterOnUpdateWavesAssetData(WaterWavesAsset, /*bRegister = */true)
250 Вызывает OnUpdateWavesData.Broadcast(this, PropertyChangedEvent.ChangeType)
```

<a id="sym-355503"></a>

## UWaterWavesAssetReference::OnWavesAssetDataUpdated

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 253 · function

```
void UWaterWavesAssetReference::OnWavesAssetDataUpdated(UWaterWavesAsset * InWaterWavesAsset,EPropertyChangeType::Type InChangeType)
```

Передаёт управление OnUpdateWavesData.Broadcast с аргументами this, InChangeType. Сам вызов записан как отдельная инструкция.

AST · строки 253–257

```
256 Вызывает OnUpdateWavesData.Broadcast(this, InChangeType)
```

<a id="sym-355504"></a>

## UWaterWavesAssetReference::RegisterOnUpdateWavesAssetData

Plugins/Experimental/Water/Source/Runtime/Private/WaterWaves.cpp, строка 259 · function

```
void UWaterWavesAssetReference::RegisterOnUpdateWavesAssetData(UWaterWavesAsset * InWaterWavesAsset,bool bRegister)
```

AST · строки 259–272

```
261 Если (InWaterWavesAsset != nullptr)
263   Если (bRegister)
265     Вызывает InWaterWavesAsset->OnUpdateWavesAssetData.AddUObject(this, &UWaterWavesAssetReference::OnWavesAssetDataUpdated)
267   Иначе
269     Вызывает InWaterWavesAsset->OnUpdateWavesAssetData.RemoveAll(this)
```

<a id="sym-355505"></a>

## OnWaterInfoRenderTargetResolutionMaxChanged_Callback

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 44 · prototype

```
void OnWaterInfoRenderTargetResolutionMaxChanged_Callback(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-0356.md#sym-355506)

<a id="sym-355506"></a>

## OnWaterInfoRenderTargetResolutionMaxChanged_Callback

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 53 · function

```
void OnWaterInfoRenderTargetResolutionMaxChanged_Callback(IConsoleVariable *)
```

AST · строки 53–62

```
55 Перебор — for (AWaterZone* WaterZoneActor : TObjectRange<AWaterZone>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
57   Если (WaterZoneActor)
59     Вызывает WaterZoneActor->MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture)
```

<a id="sym-355507"></a>

## OnSkipWaterInfoTextureRenderWhenWorldRenderingDisabled_Callback

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 64 · prototype

```
void OnSkipWaterInfoTextureRenderWhenWorldRenderingDisabled_Callback(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-0356.md#sym-355508)

<a id="sym-355508"></a>

## OnSkipWaterInfoTextureRenderWhenWorldRenderingDisabled_Callback

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 78 · function

```
void OnSkipWaterInfoTextureRenderWhenWorldRenderingDisabled_Callback(IConsoleVariable *)
```

AST · строки 78–92

```
80 Объявляет — static int PreviousWaterInfoRenderMethodValue = 1;
81 Объявляет — IConsoleVariable* WaterInfoRenderMethodCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Water.WaterInfo.RenderMethod"));
82 Если (CVarSkipWaterInfoTextureRenderWhenWorldRenderingDisabled.GetValueOnAnyThread() == 0)
84   Записывает в PreviousWaterInfoRenderMethodValue значение WaterInfoRenderMethodCVar->GetInt()
85   Вызывает WaterInfoRenderMethodCVar->SetWithCurrentPriority(2)
87 Иначе
89   Вызывает WaterInfoRenderMethodCVar->SetWithCurrentPriority(PreviousWaterInfoRenderMethodValue)
```

<a id="sym-355509"></a>

## AWaterZone::AWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 94 · function

```
AWaterZone::AWaterZone(const FObjectInitializer & Initializer)
```

AST · строки 94–135

```
95 Инициализирует — : Super(Initializer) , RenderTargetResolution(512, 512)
98 Записывает в WaterMesh значение CreateDefaultSubobject<UWaterMeshComponent>(TEXT("WaterMesh"))
99 Вызывает SetRootComponent(WaterMesh)
100 Записывает в ZoneExtent значение FVector2D(51200., 51200.)
101 Записывает в LocalTessellationExtent значение FVector(51200., 51200., 10000.)
103 Ветка препроцессора — #if WITH_EDITOR
106   Записывает в BoundsComponent значение CreateDefaultSubobject<UBoxComponent>(TEXT("BoundsComponent"))
107   Вызывает BoundsComponent->SetCollisionObjectType(ECC_WorldStatic)
108   Вызывает BoundsComponent->SetCollisionResponseToAllChannels(ECR_Ignore)
109   Вызывает BoundsComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
110   Вызывает BoundsComponent->SetGenerateOverlapEvents(false)
111   Вызывает BoundsComponent->SetupAttachment(WaterMesh)
113   Вызывает BoundsComponent->SetBoxExtent(FVector(ZoneExtent / 2., 8192.))
114   Записывает в BoundsComponent->bIsEditorOnly значение true
116   Объявляет — FEngineShowFlags BoundsComponentShowFlags = BoundsComponent->GetShowFlags();
117   Вызывает BoundsComponentShowFlags.SetVolumes(true)
118   Вызывает BoundsComponent->SetShowFlags(BoundsComponentShowFlags)
121   Если (GIsEditor && !IsTemplate())
123     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
124     Вызывает LevelEditorModule.OnActorSelectionChanged().AddUObject(this, &AWaterZone::OnActorSelectionChanged)
127   Записывает в ActorIcon значение FWaterIconHelper::EnsureSpriteComponentCreated(this, TEXT("/Water/Icons/WaterZoneActorSprite"))
130 Ветка препроцессора — #if WITH_EDITORONLY_DATA
131   Записывает в TessellatedWaterMeshExtent_DEPRECATED значение FVector(35000., 35000., 10000.)
133   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-355510"></a>

## AWaterZone::SetZoneExtent

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 137 · function

```
void AWaterZone::SetZoneExtent(FVector2D NewExtent)
```

AST · строки 137–141

```
139 Записывает в ZoneExtent значение NewExtent
140 Вызывает OnExtentChanged()
```

<a id="sym-355511"></a>

## AWaterZone::GetZoneBounds2D

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 143 · function

```
FBox2D AWaterZone::GetZoneBounds2D() const
```

AST · строки 143–151

```
146 Объявляет — const FVector2D WaterZoneLocation = FVector2D(GetActorLocation());
147 Объявляет — const FVector2D WaterZoneHalfExtent = GetZoneExtent() / 2.0;
148 Объявляет — const FBox2D WaterZoneBounds(WaterZoneLocation - WaterZoneHalfExtent, WaterZoneLocation + WaterZoneHalfExtent);
150 Возвращает WaterZoneBounds
```

<a id="sym-355512"></a>

## AWaterZone::GetAllDynamicWaterInfoBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 153 · function

```
void AWaterZone::GetAllDynamicWaterInfoBounds(TArray<FBox> & OutBounds) const
```

AST · строки 153–180

```
155 Если (const FWaterViewExtension* WaterViewExtension = UWaterSubsystem::GetWaterViewExtension(GetWorld()))
157   Объявляет — const FWaterViewExtension::FWaterZoneInfo* WaterZoneInfo = WaterViewExtension->GetWaterZoneInfos().Find(this);
159   Если (WaterZoneInfo != nullptr)
161     Перебор — for (const FWaterViewExtension::FWaterZoneInfo::FWaterZoneViewInfo& ViewInfo : WaterZoneInfo->ViewInfos)
163       Объявляет — FVector Center(ViewInfo.Center);
165       Если (!IsLocalOnlyTessellationEnabled())
167         Записывает в Center значение GetActorLocation()
170       Объявляет — const FVector HalfExtent(GetDynamicWaterInfoExtent() / 2);
172       Вызывает OutBounds.Emplace(FBox(Center - HalfExtent, Center + HalfExtent))
175   Иначе
177     Вызывает UE_LOGF(LogWater, Verbose, "AWaterZone (%ls) GetAllDynamicWaterInfoBounds did not find any WaterZoneInfo associated to this WaterZone in FWaterViewExtension", *GetNameSafe(this))
```

<a id="sym-355513"></a>

## AWaterZone::GetAllDynamicWaterInfoCenters

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 182 · function

```
void AWaterZone::GetAllDynamicWaterInfoCenters(TArray<FVector> & OutCenters) const
```

AST · строки 182–207

```
184 Если (const FWaterViewExtension* WaterViewExtension = UWaterSubsystem::GetWaterViewExtension(GetWorld()))
186   Объявляет — const FWaterViewExtension::FWaterZoneInfo* WaterZoneInfo = WaterViewExtension->GetWaterZoneInfos().Find(this);
188   Если (WaterZoneInfo != nullptr)
190     Перебор — for (const FWaterViewExtension::FWaterZoneInfo::FWaterZoneViewInfo& ViewInfo : WaterZoneInfo->ViewInfos)
192       Объявляет — FVector Center(ViewInfo.Center);
194       Если (!IsLocalOnlyTessellationEnabled())
196         Записывает в Center значение GetActorLocation()
199       Вызывает OutCenters.Emplace(Center)
202   Иначе
204     Вызывает UE_LOGF(LogWater, Verbose, "AWaterZone (%ls) GetAllDynamicWaterInfoCenters did not find any WaterZoneInfo associated to this WaterZone in FWaterViewExtension", *GetNameSafe(this))
```

<a id="sym-355514"></a>

## AWaterZone::GetZoneBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 209 · function

```
FBox AWaterZone::GetZoneBounds() const
```

AST · строки 209–216

```
211 Объявляет — const FBox2D ZoneBounds2D = GetZoneBounds2D();
213 Объявляет — const double StreamingBoundsZ = FMath::Max(ZoneExtent.X, ZoneExtent.Y);
214 Объявляет — const FVector ActorLocation = GetActorLocation();
216 Возвращает FBox(FVector3d(ZoneBounds2D.Min, ActorLocation.Z - StreamingBoundsZ / 2.), FVector3d(ZoneBounds2D.Max, ActorLocation.Z + StreamingBoundsZ / 2.0))
```

<a id="sym-355515"></a>

## AWaterZone::GetRenderTargetResolution

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 218 · function

```
FIntPoint AWaterZone::GetRenderTargetResolution() const
```

AST · строки 218–228

```
221 Объявляет — const int32 RenderTargetResolutionMax = CVarWaterInfoRenderTargetResolutionMax.GetValueOnGameThread();
222 Если (RenderTargetResolutionMax > 0)
224   Возвращает FIntPoint(FMath::Clamp(RenderTargetResolution.X, 0, RenderTargetResolutionMax), FMath::Clamp(RenderTargetResolution.Y, 0, RenderTargetResolutionMax))
227 Возвращает RenderTargetResolution
```

<a id="sym-355516"></a>

## AWaterZone::SetRenderTargetResolution

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 230 · function

```
void AWaterZone::SetRenderTargetResolution(FIntPoint NewResolution)
```

AST · строки 230–234

```
232 Записывает в RenderTargetResolution значение NewResolution
233 Вызывает MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, this)
```

<a id="sym-355517"></a>

## AWaterZone::BeginPlay

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 236 · function

```
void AWaterZone::BeginPlay()
```

AST · строки 236–244

```
238 Вызывает Super::BeginPlay()
240 Вызывает MarkForRebuild(EWaterZoneRebuildFlags::All, this)
242 Вызывает FWorldDelegates::LevelAddedToWorld.AddUObject(this, &AWaterZone::OnLevelAddedToWorld)
243 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddUObject(this, &AWaterZone::OnLevelRemovedFromWorld)
```

<a id="sym-355518"></a>

## AWaterZone::EndPlay

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 246 · function

```
void AWaterZone::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 246–252

```
248 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
249 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
251 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-355519"></a>

## AWaterZone::PostLoadSubobjects

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 254 · function

```
void AWaterZone::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

AST · строки 254–260

```
257 Вызывает WaterMesh->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
259 Вызывает Super::PostLoadSubobjects(OuterInstanceGraph)
```

<a id="sym-355520"></a>

## AWaterZone::PostLoad

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 262 · function

```
void AWaterZone::PostLoad()
```

AST · строки 262–275

```
264 Вызывает Super::PostLoad()
266 Ветка препроцессора — #if WITH_EDITORONLY_DATA
267   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WaterBodyStaticMeshComponents)
269     Записывает в LocalTessellationExtent значение TessellatedWaterMeshExtent_DEPRECATED
270     Записывает в bEnableLocalOnlyTessellation значение bEnableNonTesselatedLODMesh_DEPRECATED
274 Вызывает OnExtentChanged()
```

<a id="sym-355521"></a>

## AWaterZone::PostRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 277 · function

```
void AWaterZone::PostRegisterAllComponents()
```

AST · строки 277–307

```
279 Вызывает Super::PostRegisterAllComponents()
283 Объявляет — FWaterBodyManager* Manager = UWaterSubsystem::GetWaterBodyManager(GetWorld());
284 Если (Manager && !IsTemplate() && (WaterZoneIndex == INDEX_NONE))
286   Записывает в WaterZoneIndex значение Manager->AddWaterZone(this)
289 Ветка препроцессора — #if WITH_EDITOR
291   Если (UWorld* World = GetWorld())
293     Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
295       Если (!OnHeightmapStreamedHandle.IsValid())
297         Записывает в OnHeightmapStreamedHandle значение LandscapeSubsystem->OnHeightmapStreamed().AddUObject(this, &AWaterZone::OnLandscapeHeightmapStreamed)
300       Если (!OnLandscapeComponentDataChangedHandle.IsValid())
302         Записывает в OnLandscapeComponentDataChangedHandle значение LandscapeSubsystem->OnLandscapeProxyComponentDataChanged().AddUObject(this, &AWaterZone::OnLandscapeComponentDataChanged)
```

<a id="sym-355522"></a>

## AWaterZone::PostUnregisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 309 · function

```
void AWaterZone::PostUnregisterAllComponents()
```

AST · строки 309–339

```
311 Вызывает Super::PostUnregisterAllComponents()
313 Ветка препроцессора — #if WITH_EDITOR
314   Если (UWorld* World = GetWorld())
316     Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
318       Если (OnHeightmapStreamedHandle.IsValid())
320         Вызывает LandscapeSubsystem->OnHeightmapStreamed().Remove(OnHeightmapStreamedHandle)
322       Если (OnLandscapeComponentDataChangedHandle.IsValid())
324         Вызывает LandscapeSubsystem->OnLandscapeProxyComponentDataChanged().Remove(OnLandscapeComponentDataChangedHandle)
328   Вызывает OnHeightmapStreamedHandle.Reset()
329   Вызывает OnLandscapeComponentDataChangedHandle.Reset()
333 Объявляет — FWaterBodyManager* Manager = UWaterSubsystem::GetWaterBodyManager(GetWorld());
334 Если (Manager && !IsTemplate() && (WaterZoneIndex != INDEX_NONE))
336   Вызывает Manager->RemoveWaterZone(this)
338 Записывает в WaterZoneIndex значение INDEX_NONE
```

<a id="sym-355523"></a>

## AWaterZone::DeclareConstructClasses

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 342 · function

```
void AWaterZone::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 342–346

```
344 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
345 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UBoxComponent::StaticClass()))
```

<a id="sym-355524"></a>

## AWaterZone::MarkForRebuild

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 349 · function

```
void AWaterZone::MarkForRebuild(EWaterZoneRebuildFlags Flags,const FBox2D & UpdateRegion,const UObject * DebugRequestingObject)
```

AST · строки 349–369

```
352 Объявляет — const FBox WaterInfoBounds = GetZoneBounds();
353 Объявляет — const FBox2D WaterInfoBounds2D(FVector2D(WaterInfoBounds.Min), FVector2D(WaterInfoBounds.Max));
356 Если ((!UpdateRegion.bIsValid || UpdateRegion.Intersect(WaterInfoBounds2D)))
358   Если (EnumHasAnyFlags(Flags, EWaterZoneRebuildFlags::UpdateWaterMesh))
360     Вызывает UE_LOGF(LogWater, Verbose, "AWaterZone (%ls) UpdateWaterMesh in region {%ls} (triggered by %ls)", *GetNameSafe(this), *UpdateRegion.ToString(), *GetNameSafe(DebugRequestingObject))
361     Вызывает WaterMesh->MarkWaterMeshGridDirty()
363   Если (EnumHasAnyFlags(Flags, EWaterZoneRebuildFlags::UpdateWaterInfoTexture))
365     Вызывает UE_LOGF(LogWater, Verbose, "AWaterZone (%ls) UpdateWaterInfoTexture in region {%ls} (triggered by %ls)", *GetNameSafe(this), *UpdateRegion.ToString(), *GetNameSafe(DebugRequestingObject))
366     Записывает в bNeedsWaterInfoRebuild значение true
```

<a id="sym-355525"></a>

## AWaterZone::MarkForRebuild

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 371 · function

```
void AWaterZone::MarkForRebuild(EWaterZoneRebuildFlags Flags,const UObject * DebugRequestingObject)
```

AST · строки 371–374

```
373 Вызывает MarkForRebuild(Flags, FBox2D(ForceInitToZero), DebugRequestingObject)
```

<a id="sym-355526"></a>

## AWaterZone::ForEachWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 376 · function

```
void AWaterZone::ForEachWaterBodyComponent(TFunctionRef<bool (UWaterBodyComponent *)> Predicate) const
```

AST · строки 376–385

```
378 Перебор — for (const TWeakObjectPtr<UWaterBodyComponent>& WaterBodyComponent : OwnedWaterBodies)
380   Если (WaterBodyComponent.IsValid() && !Predicate(WaterBodyComponent.Get()))
382     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-355527"></a>

## AWaterZone::AddWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 387 · function

```
void AWaterZone::AddWaterBodyComponent(UWaterBodyComponent * WaterBodyComponent)
```

AST · строки 387–406

```
389 Если (OwnedWaterBodies.Find(WaterBodyComponent) == INDEX_NONE)
391   Вызывает OwnedWaterBodies.Add(WaterBodyComponent)
393   Объявляет — EWaterZoneRebuildFlags RebuildFlags = EWaterZoneRebuildFlags::None;
394   Если (WaterBodyComponent->AffectsWaterInfo())
396     Обновляет RebuildFlags операцией |= с EWaterZoneRebuildFlags::UpdateWaterInfoTexture
398   Если (WaterBodyComponent->AffectsWaterMesh())
400     Обновляет RebuildFlags операцией |= с EWaterZoneRebuildFlags::UpdateWaterMesh
403   Объявляет — const FBox WaterBodyBounds = WaterBodyComponent->Bounds.GetBox();
404   Вызывает MarkForRebuild(RebuildFlags, FBox2D(FVector2D(WaterBodyBounds.Min), FVector2D(WaterBodyBounds.Max)), /* DebugRequestingObject = */ WaterBodyComponent->GetOwner())
```

<a id="sym-355528"></a>

## AWaterZone::RemoveWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 408 · function

```
void AWaterZone::RemoveWaterBodyComponent(UWaterBodyComponent * WaterBodyComponent)
```

AST · строки 408–428

```
410 Объявляет — int32 Index;
411 Если (OwnedWaterBodies.Find(WaterBodyComponent, Index))
413   Вызывает OwnedWaterBodies.RemoveAtSwap(Index)
415   Объявляет — EWaterZoneRebuildFlags RebuildFlags = EWaterZoneRebuildFlags::None;
416   Если (WaterBodyComponent->AffectsWaterInfo())
418     Обновляет RebuildFlags операцией |= с EWaterZoneRebuildFlags::UpdateWaterInfoTexture
420   Если (WaterBodyComponent->AffectsWaterMesh())
422     Обновляет RebuildFlags операцией |= с EWaterZoneRebuildFlags::UpdateWaterMesh
425   Объявляет — const FBox WaterBodyBounds = WaterBodyComponent->Bounds.GetBox();
426   Вызывает MarkForRebuild(RebuildFlags, FBox2D(FVector2D(WaterBodyBounds.Min), FVector2D(WaterBodyBounds.Max)), /* DebugRequestingObject = */ WaterBodyComponent->GetOwner())
```

<a id="sym-355529"></a>

## AWaterZone::GetZoneExtent

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 430 · function

```
FVector2D AWaterZone::GetZoneExtent() const
```

AST · строки 430–433

```
432 Возвращает ZoneExtent * FVector2D(GetActorScale())
```

<a id="sym-355530"></a>

## AWaterZone::Update

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 435 · function

```
void AWaterZone::Update()
```

AST · строки 435–451

```
437 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AWaterZone::Update)
438 Если (bNeedsWaterInfoRebuild || (ForceUpdateWaterInfoNextFrames != 0))
440   Записывает в ForceUpdateWaterInfoNextFrames значение (ForceUpdateWaterInfoNextFrames < 0) ? ForceUpdateWaterInfoNextFrames : FMath::Max(0, ForceUpdateWaterInfoNextFrames - 1)
441   Если (UpdateWaterInfoTexture())
443     Записывает в bNeedsWaterInfoRebuild значение false
447 Если (WaterMesh)
449   Вызывает WaterMesh->Update()
```

<a id="sym-355531"></a>

## AWaterZone::ForceUpdateWaterInfoTexture

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 454 · function

```
void AWaterZone::ForceUpdateWaterInfoTexture()
```

Передаёт управление UpdateWaterInfoTexture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 454–457

```
456 Вызывает UpdateWaterInfoTexture()
```

<a id="sym-355532"></a>

## AWaterZone::PostEditMove

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 459 · function

```
void AWaterZone::PostEditMove(bool bFinished)
```

AST · строки 459–469

```
461 Вызывает Super::PostEditMove(bFinished)
464 Объявляет — EWaterZoneRebuildFlags RebuildFlags = EWaterZoneRebuildFlags::UpdateWaterInfoTexture | EWaterZoneRebuildFlags::UpdateWaterMesh;
466 Вызывает UpdateOverlappingWaterBodies()
468 Вызывает MarkForRebuild(RebuildFlags, /* DebugRequestingObject = */ this)
```

<a id="sym-355533"></a>

## AWaterZone::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 471 · function

```
void AWaterZone::PostEditUndo()
```

AST · строки 471–480

```
473 Вызывает Super::PostEditUndo()
475 Если (IsValid(this))
477   Вызывает UpdateOverlappingWaterBodies()
478   Вызывает MarkForRebuild(EWaterZoneRebuildFlags::All, /* DebugRequestingObject = */ this)
```

<a id="sym-355534"></a>

## AWaterZone::PostEditImport

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 482 · function

```
void AWaterZone::PostEditImport()
```

AST · строки 482–488

```
484 Вызывает Super::PostEditImport()
486 Вызывает UpdateOverlappingWaterBodies()
487 Вызывает MarkForRebuild(EWaterZoneRebuildFlags::All, /* DebugRequestingObject = */ this)
```

<a id="sym-355535"></a>

## AWaterZone::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 490 · function

```
void AWaterZone::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 490–538

```
492 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
494 Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
495 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWaterZone, ZoneExtent))
497   Вызывает OnExtentChanged()
499 Иначе
499   Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWaterZone, BoundsComponent))
501     Вызывает OnBoundsComponentModified()
503   Иначе
503     Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWaterZone, RenderTargetResolution))
506       Объявляет — const int32 RenderTargetResolutionMax = CVarWaterInfoRenderTargetResolutionMax.GetValueOnGameThread();
507       Если (RenderTargetResolutionMax > 0)
509         Записывает в RenderTargetResolution.X значение FMath::Clamp(RenderTargetResolution.X, 0, RenderTargetResolutionMax)
510         Записывает в RenderTargetResolution.Y значение FMath::Clamp(RenderTargetResolution.Y, 0, RenderTargetResolutionMax)
512       Вызывает MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, /* DebugRequestingObject = */ this)
514     Иначе
514       Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWaterZone, bHalfPrecisionTexture))
516         Вызывает MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, /* DebugRequestingObject = */ this)
518       Иначе
518         Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWaterZone, VelocityBlurRadius))
520           Вызывает MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, /* DebugRequestingObject = */ this)
522         Иначе
522           Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWaterZone, LocalTessellationExtent))
524             Вызывает MarkForRebuild(EWaterZoneRebuildFlags::All, /* DebugRequestingObject = */ this)
526           Иначе
526             Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWaterZone, bEnableLocalOnlyTessellation))
528               Вызывает MarkForRebuild(EWaterZoneRebuildFlags::All, /* DebugRequestingObject = */ this)
530             Иначе
530               Если (PropertyName == USceneComponent::GetRelativeScale3DPropertyName())
532                 Вызывает MarkForRebuild(EWaterZoneRebuildFlags::All, /* DebugRequestingObject = */ this)
534               Иначе
534                 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWaterZone, bAutoIncludeLandscapesAsTerrain))
536                   Вызывает MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, /* DebugRequestingObject = */ this)
```

<a id="sym-355536"></a>

## AWaterZone::OnActorSelectionChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 540 · function

```
void AWaterZone::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

AST · строки 540–555

```
542 Объявляет — TArray<AWaterBody*> NewWaterBodiesSelection;
543 Вызывает Algo::TransformIf(NewSelection, NewWaterBodiesSelection, [](UObject* Obj) { return Obj->IsA<AWaterBody>(); }, [](UObject* Obj) { return static_cast<AWaterBody*>(Obj); })
544 Вызывает NewWaterBodiesSelection.Sort()
545 Объявляет — TArray<TWeakObjectPtr<AWaterBody>> NewWeakWaterBodiesSelection;
546 Вызывает NewWeakWaterBodiesSelection.Reserve(NewWaterBodiesSelection.Num())
547 Вызывает Algo::Transform(NewWaterBodiesSelection, NewWeakWaterBodiesSelection, [](AWaterBody* Body) { return TWeakObjectPtr<AWaterBody>(Body); })
550 Если (SelectedWaterBodies != NewWeakWaterBodiesSelection)
552   Записывает в SelectedWaterBodies значение NewWeakWaterBodiesSelection
553   Вызывает MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterMesh | EWaterZoneRebuildFlags::UpdateWaterInfoTexture)
```

<a id="sym-355537"></a>

## AWaterZone::OnActorSelectionChanged::__anon63f96beb0102

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 543 · function

```
AWaterZone::OnActorSelectionChanged::__anon63f96beb0102(UObject* Obj)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-355537)

<a id="sym-355538"></a>

## AWaterZone::OnActorSelectionChanged::__anon63f96beb0202

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 543 · function

```
AWaterZone::OnActorSelectionChanged::__anon63f96beb0202(UObject* Obj)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-355538)

<a id="sym-355539"></a>

## AWaterZone::OnActorSelectionChanged::__anon63f96beb0302

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 547 · function

```
AWaterZone::OnActorSelectionChanged::__anon63f96beb0302(AWaterBody* Body)
```

Лямбда AST · строки 547–547

```
547 Захват лямбды — []
547 Возвращает TWeakObjectPtr<AWaterBody>(Body)
```

<a id="sym-355540"></a>

## AWaterZone::CreateClassActorDesc

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 557 · function

```
TUniquePtr<class FWorldPartitionActorDesc> AWaterZone::CreateClassActorDesc() const
```

AST · строки 557–560

```
559 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FWaterZoneActorDesc())
```

<a id="sym-355541"></a>

## AWaterZone::GetStreamingBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 562 · function

```
void AWaterZone::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

AST · строки 562–565

```
564 Записывает в OutRuntimeBounds значение OutEditorBounds = GetZoneBounds()
```

<a id="sym-355542"></a>

## AWaterZone::OnLandscapeHeightmapStreamed

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 567 · function

```
void AWaterZone::OnLandscapeHeightmapStreamed(const FOnHeightmapStreamedContext & InContext)
```

AST · строки 567–576

```
569 Если (bAutoIncludeLandscapesAsTerrain)
571   Вызывает UE_LOGF(LogWater, Verbose, "AWaterZone::OnLandscapeHeightmapStreamed() -- Rebuilding Water Info Texture...")
573   Объявляет — const FBox2D& UpdateRegion = InContext.GetUpdateRegion();
574   Вызывает MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, FBox2D(FVector2D(UpdateRegion.Min), FVector2D(UpdateRegion.Max)), reinterpret_cast<const UObject*>(InContext.GetLandscape()))
```

<a id="sym-355543"></a>

## AWaterZone::OnLandscapeComponentDataChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 578 · function

```
void AWaterZone::OnLandscapeComponentDataChanged(ALandscapeProxy * InLandscape,const FLandscapeProxyComponentDataChangedParams & InChangeParams)
```

AST · строки 578–594

```
582 Если (bAutoIncludeLandscapesAsTerrain)
584   Вызывает UE_LOGF(LogWater, Verbose, "AWaterZone::OnLandscapeComponentDataChanged() -- Rebuilding Water Info Texture...")
586   Объявляет — FBox CombinedBounds;
587   Вызывает InChangeParams.ForEachComponent([&CombinedBounds](const ULandscapeComponent* InLandscapeComponent) { FBox LandscapeComponentBounds = InLandscapeComponent->GetLocalBounds().TransformBy(InLandscapeComponent->GetComponentTransform()).GetBox(); CombinedBounds += LandscapeComponentBounds; })
592   Вызывает MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, FBox2D(FVector2D(CombinedBounds.Min), FVector2D(CombinedBounds.Max)), InLandscape)
```

<a id="sym-355544"></a>

## AWaterZone::OnLandscapeComponentDataChanged::__anon63f96beb0402

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 588 · function

```
AWaterZone::OnLandscapeComponentDataChanged::__anon63f96beb0402(const ULandscapeComponent* InLandscapeComponent)
```

Лямбда AST · строки 588–591

```
587 Захват лямбды — [&CombinedBounds]
589 Объявляет — FBox LandscapeComponentBounds = InLandscapeComponent->GetLocalBounds().TransformBy(InLandscapeComponent->GetComponentTransform()).GetBox();
590 Обновляет CombinedBounds операцией += с LandscapeComponentBounds
```

<a id="sym-355545"></a>

## AWaterZone::SetFarMeshMaterial

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 598 · function

```
void AWaterZone::SetFarMeshMaterial(UMaterialInterface * InFarDistanceMaterial)
```

AST · строки 598–605

```
600 Если (WaterMesh && InFarDistanceMaterial != WaterMesh->FarDistanceMaterial)
602   Записывает в WaterMesh->FarDistanceMaterial значение InFarDistanceMaterial
603   Вызывает MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterMesh, /* DebugRequestingObject = */ this)
```

<a id="sym-355546"></a>

## AWaterZone::OnExtentChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 608 · function

```
void AWaterZone::OnExtentChanged()
```

AST · строки 608–617

```
610 Ветка препроцессора — #if WITH_EDITOR
611   Вызывает BoundsComponent->SetBoxExtent(FVector(GetZoneExtent() / 2., 8192.f))
614 Вызывает UpdateOverlappingWaterBodies()
616 Вызывает MarkForRebuild(EWaterZoneRebuildFlags::All, /* DebugRequestingObject = */ this)
```

<a id="sym-355547"></a>

## AWaterZone::UpdateOverlappingWaterBodies

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 619 · function

```
bool AWaterZone::UpdateOverlappingWaterBodies()
```

AST · строки 619–628

```
621 Объявляет — TArray<TWeakObjectPtr<UWaterBodyComponent>> OldOwnedWaterBodies = OwnedWaterBodies;
622 Вызывает FWaterBodyManager::ForEachWaterBodyComponent(GetWorld(), [](UWaterBodyComponent* WaterBodyComponent) { WaterBodyComponent->UpdateWaterZones(); return true; })
627 Возвращает (OwnedWaterBodies != OldOwnedWaterBodies)
```

<a id="sym-355548"></a>

## AWaterZone::UpdateOverlappingWaterBodies::__anon63f96beb0502

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 623 · function

```
AWaterZone::UpdateOverlappingWaterBodies::__anon63f96beb0502(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 623–626

```
622 Захват лямбды — []
624 Вызывает WaterBodyComponent->UpdateWaterZones()
625 Возвращает true
```

<a id="sym-355549"></a>

## AWaterZone::OnBoundsComponentModified

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 632 · function

```
void AWaterZone::OnBoundsComponentModified()
```

AST · строки 632–638

```
635 Объявляет — const FVector2D NewBounds = 2.0 * FVector2D(BoundsComponent->GetUnscaledBoxExtent());
637 Вызывает SetZoneExtent(NewBounds)
```

<a id="sym-355550"></a>

## AWaterZone::UpdateWaterInfoTexture

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 641 · function

```
bool AWaterZone::UpdateWaterInfoTexture()
```

AST · строки 641–862

```
643 Если (UWorld* World = GetWorld(); World && FApp::CanEverRender())
645   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AWaterZone::UpdateWaterInfoTexture)
647   Объявляет — float WaterZMin(TNumericLimits<float>::Max());
648   Объявляет — float WaterZMax(TNumericLimits<float>::Lowest());
652   Объявляет — TArray<UMaterialInterface*> UsedMaterials;
654   Объявляет — TArray<TWeakObjectPtr<UWaterBodyComponent>> WaterBodiesToRender;
655   Вызывает ForEachWaterBodyComponent([World, &WaterBodiesToRender, &WaterZMax, &WaterZMin, &UsedMaterials](UWaterBodyComponent* WaterBodyComponent) { // skip components which don't affect the water info texture if (!WaterBodyComponent->AffectsWaterInfo()) { return true; } WaterBodiesToRender.Add(WaterBodyComponent); const FBox WaterBodyBounds = WaterBodyComponent->Bounds.GetBox(); WaterZMax = FMath::Max(WaterZMax, WaterBodyBounds.Max.Z); WaterZMin = FMath::Min(WaterZMin, WaterBodyBounds.Min.Z); #if WITH_EDITOR if (UMaterialInterface* WaterInfoMaterial = WaterBodyComponent->GetWaterInfoMaterialInstance()) { UsedMaterials.Add(WaterInfoMaterial); } #endif // WITH_EDITOR return true; })
679   Если (WaterBodiesToRender.Num() == 0)
681     Возвращает true
688   Если (IsComponentPSOPrecachingEnabled() && GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate)
690     Объявляет — bool bHaveAllPSOsBeenCached = true;
692     Перебор — for (const TWeakObjectPtr<UWaterBodyComponent>& WaterBodyComponentPtr : WaterBodiesToRender)
694       Если (UWaterBodyComponent* WaterBodyComponent = WaterBodyComponentPtr.Get())
697         Если (UWaterBodyInfoMeshComponent* WaterInfoMeshComponent = WaterBodyComponent->GetWaterInfoMeshComponent())
699           Обновляет bHaveAllPSOsBeenCached операцией &= с !WaterInfoMeshComponent->CheckPSOPrecachingAndBoostPriority()
701         Если (UWaterBodyInfoMeshComponent* WaterInfoMeshComponent = WaterBodyComponent->GetDilatedWaterInfoMeshComponent())
703           Обновляет bHaveAllPSOsBeenCached операцией &= с !WaterInfoMeshComponent->CheckPSOPrecachingAndBoostPriority()
709     Если (!bHaveAllPSOsBeenCached)
711       Возвращает false
715   Записывает в WaterHeightExtents значение FVector2f(WaterZMin, WaterZMax)
718   Записывает в GroundZMin значение TNumericLimits<float>::Max()
719   Объявляет — float GroundZMax = TNumericLimits<float>::Lowest();
721   Объявляет — TArray<TWeakObjectPtr<UPrimitiveComponent>> GroundPrimitiveComponents;
723   Объявляет — const FBox WaterZoneBounds = GetZoneBounds();
724   Если (bAutoIncludeLandscapesAsTerrain)
726     Перебор — for (ALandscapeProxy* LandscapeProxy : TActorRange<ALandscapeProxy>(World))
728       Объявляет — FBox LandscapeBox;
731       Вызывает LandscapeProxy->ForEachComponent<ULandscapeComponent>(true, [&](const ULandscapeComponent* InLandscapeComp) { // Don't include bounds for non-registered components as they will not have the correct worldspace transform if (InLandscapeComp->IsRegistered()) { LandscapeBox += InLandscapeComp->Bounds.GetBox(); } })
741       Если (LandscapeBox.IsValid && (LandscapeBox.GetVolume() > 0.0) && WaterZoneBounds.IntersectXY(LandscapeBox))
743         Записывает в GroundZMin значение FMath::Min(GroundZMin, LandscapeBox.Min.Z)
744         Записывает в GroundZMax значение FMath::Max(GroundZMax, LandscapeBox.Max.Z)
745         Объявляет — TInlineComponentArray<ULandscapeComponent*> LandscapeComponents(LandscapeProxy);
746         Вызывает GroundPrimitiveComponents.Append(LandscapeComponents)
751   Объявляет — UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(World);
752   Вызывает check(WaterSubsystem)
754   Объявляет — TArray<UWaterTerrainComponent*> WaterTerrainComponents;
755   Вызывает WaterSubsystem->GetWaterTerrainComponents(WaterTerrainComponents)
757   Перебор — for (UWaterTerrainComponent* TerrainComponent : WaterTerrainComponents)
759     Если (TerrainComponent->AffectsWaterZone(this))
761       Объявляет — TArray<UPrimitiveComponent*> TerrainPrimitives = TerrainComponent->GetTerrainPrimitives();
763       Объявляет — const FBox GroundActorBounds = TerrainComponent->GetOwner()->GetComponentsBoundingBox(true);
764       Записывает в GroundZMin значение FMath::Min(GroundZMin, GroundActorBounds.Min.Z)
765       Записывает в GroundZMax значение FMath::Max(GroundZMax, GroundActorBounds.Max.Z)
766       Вызывает GroundPrimitiveComponents.Append(TerrainPrimitives)
771   Если (GroundPrimitiveComponents.Num() == 0)
773     Записывает в GroundZMax значение WaterZMax
774     Записывает в GroundZMin значение WaterZMin - CVarWaterFallbackDepth.GetValueOnGameThread()
777   Ветка препроцессора — #if WITH_EDITOR
779     Перебор — for (TWeakObjectPtr<UPrimitiveComponent> GroundPrimCompPtr : GroundPrimitiveComponents)
781       Если (UPrimitiveComponent* GroundPrimComp = GroundPrimCompPtr.Get())
783         Если (GroundPrimComp->IsCompiling())
785           Возвращает false
787         Объявляет — TArray<UMaterialInterface*> TmpUsedMaterials;
788         Вызывает GroundPrimComp->GetUsedMaterials(TmpUsedMaterials, false)
789         Вызывает UsedMaterials.Append(TmpUsedMaterials)
794     Объявляет — bool bHasIncompleteShaderMaps = false;
795     Объявляет — const EShaderPlatform ShaderPlatform = World->Scene->GetShaderPlatform();
796     Перебор — for (UMaterialInterface* Material : UsedMaterials)
798       Если (Material)
800         Если (FMaterialResource* MaterialResource = Material->GetMaterialResource(ShaderPlatform))
802           Если (!MaterialResource->IsGameThreadShaderMapComplete())
804             Вызывает MaterialResource->SubmitCompileJobs_GameThread(EShaderCompileJobPriority::High)
806             Записывает в bHasIncompleteShaderMaps значение true
812     Если (bHasIncompleteShaderMaps)
814       Возвращает false
820   Объявляет — UGameViewportClient* GameViewport = World->GetGameViewport();
825   Если ((CVarSkipWaterInfoTextureRenderWhenWorldRenderingDisabled.GetValueOnGameThread() != 0) && GameViewport && GameViewport->bDisableWorldRendering)
827     Возвращает false
830   Объявляет — const ETextureRenderTargetFormat Format = bHalfPrecisionTexture ? ETextureRenderTargetFormat::RTF_RGBA16f : RTF_RGBA32f;
831   Объявляет — UTextureRenderTarget2DArray* OldTexture = WaterInfoTextureArray;
832   Записывает в WaterInfoTextureArray значение FWaterUtils::GetOrCreateTransientRenderTarget2DArray(OldTexture, TEXT("WaterInfoTexture"), GetRenderTargetResolution(), WaterInfoTextureArrayNumSlices, Format)
835   Если (WaterInfoTextureArray != OldTexture)
837     Вызывает OnWaterInfoTextureArrayCreated.Broadcast(WaterInfoTextureArray)
839     Вызывает ForEachWaterBodyComponent([](UWaterBodyComponent* WaterBodyComponent) { WaterBodyComponent->UpdateMaterialInstances(); return true; })
846   Объявляет — UE::WaterInfo::FRenderingContext Context;
847   Записывает в Context.ZoneToRender значение this
848   Записывает в Context.WaterBodies значение WaterBodiesToRender
849   Записывает в Context.GroundPrimitiveComponents значение MoveTemp(GroundPrimitiveComponents)
850   Записывает в Context.CaptureZ значение FMath::Max(WaterZMax, GroundZMax) + CaptureZOffset
851   Записывает в Context.TextureRenderTarget значение WaterInfoTextureArray
853   Если (FWaterViewExtension* WaterViewExtension = UWaterSubsystem::GetWaterViewExtension(World))
855     Вызывает WaterViewExtension->MarkWaterInfoTextureForRebuild(Context)
858   Вызывает UE_LOGF(LogWater, Verbose, "Water Zone (%ls) queued Water Info texture update", *GetNameSafe(this))
861 Возвращает true
```

<a id="sym-355551"></a>

## AWaterZone::UpdateWaterInfoTexture::__anon63f96beb0602

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 656 · function

```
AWaterZone::UpdateWaterInfoTexture::__anon63f96beb0602(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 656–676

```
655 Захват лямбды — [World, &WaterBodiesToRender, &WaterZMax, &WaterZMin, &UsedMaterials]
658 Если (!WaterBodyComponent->AffectsWaterInfo())
660   Возвращает true
663 Вызывает WaterBodiesToRender.Add(WaterBodyComponent)
664 Объявляет — const FBox WaterBodyBounds = WaterBodyComponent->Bounds.GetBox();
665 Записывает в WaterZMax значение FMath::Max(WaterZMax, WaterBodyBounds.Max.Z)
666 Записывает в WaterZMin значение FMath::Min(WaterZMin, WaterBodyBounds.Min.Z)
668 Ветка препроцессора — #if WITH_EDITOR
669   Если (UMaterialInterface* WaterInfoMaterial = WaterBodyComponent->GetWaterInfoMaterialInstance())
671     Вызывает UsedMaterials.Add(WaterInfoMaterial)
675 Возвращает true
```

<a id="sym-355552"></a>

## AWaterZone::UpdateWaterInfoTexture::__anon63f96beb0702

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 732 · function

```
AWaterZone::UpdateWaterInfoTexture::__anon63f96beb0702(const ULandscapeComponent* InLandscapeComp)
```

Лямбда AST · строки 732–738

```
731 Захват лямбды — [&]
734 Если (InLandscapeComp->IsRegistered())
736   Обновляет LandscapeBox операцией += с InLandscapeComp->Bounds.GetBox()
```

<a id="sym-355553"></a>

## AWaterZone::UpdateWaterInfoTexture::__anon63f96beb0802

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 840 · function

```
AWaterZone::UpdateWaterInfoTexture::__anon63f96beb0802(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 840–843

```
839 Захват лямбды — []
841 Вызывает WaterBodyComponent->UpdateMaterialInstances()
842 Возвращает true
```

<a id="sym-355554"></a>

## AWaterZone::GetDynamicWaterInfoExtent

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 864 · function

```
FVector AWaterZone::GetDynamicWaterInfoExtent() const
```

AST · строки 864–875

```
866 Если (IsLocalOnlyTessellationEnabled())
868   Возвращает LocalTessellationExtent * GetActorScale()
870 Иначе
873   Возвращает FVector(GetZoneExtent(), 0.0)
```

<a id="sym-355555"></a>

## AWaterZone::GetDynamicWaterInfoCenter

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 877 · function

```
bool AWaterZone::GetDynamicWaterInfoCenter(int32 PlayerIndex,FVector & OutCenter) const
```

AST · строки 877–892

```
879 Объявляет — const UWorld* World = GetWorld();
881 Вызывает check(World != nullptr)
883 Объявляет — bool bHasValidZoneLocation = false;
884 Записывает в OutCenter значение GetActorLocation()
886 Если (const FWaterViewExtension* WaterViewExtension = UWaterSubsystem::GetWaterViewExtension(World))
888   Записывает в bHasValidZoneLocation значение WaterViewExtension->GetZoneLocation(this, PlayerIndex, OutCenter)
891 Возвращает bHasValidZoneLocation
```

<a id="sym-355556"></a>

## AWaterZone::GetDynamicWaterInfoBounds

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 894 · function

```
bool AWaterZone::GetDynamicWaterInfoBounds(int32 PlayerIndex,FBox & OutBounds) const
```

AST · строки 894–912

```
896 Объявляет — const UWorld* World = GetWorld();
898 Вызывает check(World != nullptr)
900 Объявляет — bool bHasValidZoneLocation = false;
901 Объявляет — FVector Center = GetActorLocation();
903 Если (const FWaterViewExtension* WaterViewExtension = UWaterSubsystem::GetWaterViewExtension(World))
905   Записывает в bHasValidZoneLocation значение WaterViewExtension->GetZoneLocation(this, PlayerIndex, Center)
908 Объявляет — const FVector WaterInfoHalfExtents = GetDynamicWaterInfoExtent() / 2.;
909 Записывает в OutBounds значение FBox(Center - WaterInfoHalfExtents, Center + WaterInfoHalfExtents)
911 Возвращает bHasValidZoneLocation
```

<a id="sym-355557"></a>

## AWaterZone::OnLevelAddedToWorld

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 915 · function

```
void AWaterZone::OnLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

Передаёт управление OnLevelChanged с аргументами InLevel, InWorld. Сам вызов записан как отдельная инструкция.

AST · строки 915–918

```
917 Вызывает OnLevelChanged(InLevel, InWorld)
```

<a id="sym-355558"></a>

## AWaterZone::OnLevelRemovedFromWorld

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 920 · function

```
void AWaterZone::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

Передаёт управление OnLevelChanged с аргументами InLevel, InWorld. Сам вызов записан как отдельная инструкция.

AST · строки 920–923

```
922 Вызывает OnLevelChanged(InLevel, InWorld)
```

<a id="sym-355559"></a>

## AWaterZone::ContainsActorsAffectingWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 925 · function

```
bool AWaterZone::ContainsActorsAffectingWaterZone(ULevel * InLevel,const FBox & WaterZoneBounds) const
```

AST · строки 925–933

```
927 Объявляет — const bool bContainsActorsAffectingWaterZone = Algo::AnyOf(InLevel->Actors, [this, &WaterZoneBounds](const AActor* Actor) { return IsAffectingWaterZone(WaterZoneBounds, Actor); });
932 Возвращает bContainsActorsAffectingWaterZone
```

<a id="sym-355560"></a>

## AWaterZone::ContainsActorsAffectingWaterZone::__anon63f96beb0902

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 928 · function

```
AWaterZone::ContainsActorsAffectingWaterZone::__anon63f96beb0902(const AActor* Actor)
```

Лямбда AST · строки 928–930

```
927 Захват лямбды — [this, &WaterZoneBounds]
929 Возвращает IsAffectingWaterZone(WaterZoneBounds, Actor)
```

<a id="sym-355561"></a>

## AWaterZone::OnLevelChanged

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 935 · function

```
void AWaterZone::OnLevelChanged(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 935–967

```
937 Если ((InLevel == nullptr) || (InWorld != GetWorld()))
939   Завершает вызов без значения
942 Объявляет — TArray<FBox> WaterZoneViewsBounds;
943 Вызывает GetAllDynamicWaterInfoBounds(WaterZoneViewsBounds)
945 Объявляет — bool bContainsActorsAffectingWaterZone = false;
947 Если (WaterZoneViewsBounds.Num() > 0)
949   Перебор — for (const FBox& ZoneViewBounds : WaterZoneViewsBounds)
951     Если (ContainsActorsAffectingWaterZone(InLevel, ZoneViewBounds))
953       Записывает в bContainsActorsAffectingWaterZone значение true
954       Выходит из ближайшего цикла или switch — break;
958 Иначе
960   Записывает в bContainsActorsAffectingWaterZone значение ContainsActorsAffectingWaterZone(InLevel, GetZoneBounds())
963 Если (bContainsActorsAffectingWaterZone)
965   Вызывает MarkForRebuild(EWaterZoneRebuildFlags::UpdateWaterInfoTexture, /* DebugRequestingObject = */ InLevel)
```

<a id="sym-355562"></a>

## AWaterZone::IsAffectingWaterZone

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 969 · function

```
bool AWaterZone::IsAffectingWaterZone(const FBox & InWaterZoneBounds,const AActor * InActor) const
```

AST · строки 969–1004

```
971 Если (InActor == nullptr)
973   Возвращает false
976 Если (const AWaterBody* WaterBodyActor = Cast<const AWaterBody>(InActor))
978   Если (const UWaterBodyComponent* WaterBodyComponent = WaterBodyActor->GetWaterBodyComponent())
980     Если (WaterBodyComponent->GetWaterZone() == this && WaterBodyComponent->AffectsWaterInfo())
982       Возвращает InWaterZoneBounds.IntersectXY(WaterBodyComponent->Bounds.GetBox())
986 Иначе
986   Если (const ALandscapeProxy* LandscapeProxy = Cast<const ALandscapeProxy>(InActor))
988     Объявляет — bool bIntersectsWaterZone = false;
990     Вызывает LandscapeProxy->ForEachComponent<ULandscapeComponent>(false, [&bIntersectsWaterZone, &InWaterZoneBounds](const ULandscapeComponent* LandscapeComponent) { if (!bIntersectsWaterZone && (LandscapeComponent != nullptr)) { const FBox LandscapeBox = LandscapeComponent->Bounds.GetBox(); bIntersectsWaterZone = InWaterZoneBounds.IntersectXY(LandscapeBox) && (LandscapeBox.GetVolume() > 0.0); } })
1000     Возвращает bIntersectsWaterZone
1003 Возвращает false
```

<a id="sym-355563"></a>

## AWaterZone::IsAffectingWaterZone::__anon63f96beb0a02

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActor.cpp, строка 991 · function

```
AWaterZone::IsAffectingWaterZone::__anon63f96beb0a02(const ULandscapeComponent* LandscapeComponent)
```

Лямбда AST · строки 991–998

```
990 Захват лямбды — [&bIntersectsWaterZone, &InWaterZoneBounds]
992 Если (!bIntersectsWaterZone && (LandscapeComponent != nullptr))
994   Объявляет — const FBox LandscapeBox = LandscapeComponent->Bounds.GetBox();
996   Записывает в bIntersectsWaterZone значение InWaterZoneBounds.IntersectXY(LandscapeBox) && (LandscapeBox.GetVolume() > 0.0)
```

<a id="sym-355564"></a>

## FWaterZoneActorDesc::FWaterZoneActorDesc

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActorDesc.cpp, строка 8 · function

```
FWaterZoneActorDesc::FWaterZoneActorDesc()
```

AST · строки 8–11

```
9 Инициализирует — : OverlapPriority(0)
10 Пустое тело функции.
```

<a id="sym-355565"></a>

## FWaterZoneActorDesc::Init

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActorDesc.cpp, строка 13 · function

```
void FWaterZoneActorDesc::Init(const AActor * InActor)
```

AST · строки 13–21

```
15 Вызывает FWorldPartitionActorDesc::Init(InActor)
17 Если (const AWaterZone* WaterZone = CastChecked<AWaterZone>(InActor))
19   Записывает в OverlapPriority значение WaterZone->GetOverlapPriority()
```

<a id="sym-355566"></a>

## FWaterZoneActorDesc::Serialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActorDesc.cpp, строка 23 · function

```
void FWaterZoneActorDesc::Serialize(FArchive & Ar)
```

AST · строки 23–28

```
25 Вызывает FWorldPartitionActorDesc::Serialize(Ar)
27 Операция — Ar << OverlapPriority
```

<a id="sym-355567"></a>

## FWaterZoneActorDesc::Equals

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActorDesc.cpp, строка 30 · function

```
bool FWaterZoneActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

AST · строки 30–39

```
32 Если (FWorldPartitionActorDesc::Equals(Other))
34   Объявляет — const FWaterZoneActorDesc* WaterZoneActorDesc = (FWaterZoneActorDesc*)Other;
35   Возвращает OverlapPriority == WaterZoneActorDesc->OverlapPriority
38 Возвращает false
```

<a id="sym-355568"></a>

## FWaterZoneActorDesc::FWaterZoneActorDesc

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActorDesc.h, строка 14 · prototype

```
FWaterZoneActorDesc::FWaterZoneActorDesc()
```

[Разбор связанной реализации](symbols-0356.md#sym-355564)

<a id="sym-355569"></a>

## FWaterZoneActorDesc::Init

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActorDesc.h, строка 15 · prototype

```
void FWaterZoneActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0356.md#sym-355565)

<a id="sym-355570"></a>

## FWaterZoneActorDesc::Equals

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActorDesc.h, строка 16 · prototype

```
bool FWaterZoneActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355567)

<a id="sym-355571"></a>

## FWaterZoneActorDesc::GetOverlapPriority

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActorDesc.h, строка 18 · function

```
int32 FWaterZoneActorDesc::GetOverlapPriority() const
```

AST · строки 18–18

```
18 Возвращает OverlapPriority
```

<a id="sym-355572"></a>

## FWaterZoneActorDesc::GetSizeOf

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActorDesc.h, строка 20 · function

```
uint32 FWaterZoneActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FWaterZoneActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает sizeof(FWaterZoneActorDesc)
```

<a id="sym-355573"></a>

## FWaterZoneActorDesc::Serialize

Plugins/Experimental/Water/Source/Runtime/Private/WaterZoneActorDesc.h, строка 21 · prototype

```
void FWaterZoneActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0356.md#sym-355566)

<a id="sym-355574"></a>

## UShallowWaterSimulationDataBase::HasValidData

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 37 · function

```
bool UShallowWaterSimulationDataBase::HasValidData() const
```

AST · строки 37–40

```
39 Возвращает NumCells.X > 0 && NumCells.Y > 0 && GetTotalNumCells() == NumCells.X * NumCells.Y && Size.X > SMALL_NUMBER && Size.Y > SMALL_NUMBER
```

<a id="sym-355575"></a>

## UShallowWaterSimulationDataBase::SampleShallowWaterSimulationAtIndex

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 43 · prototype

```
void UShallowWaterSimulationDataBase::SampleShallowWaterSimulationAtIndex(const FVector2D & QueryFloatIndex,FVector & OutWaterVelocity,float & OutWaterHeight,float & OutWaterDepth) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354531)

Комментарий исходника

```
Linear interpolate sim data at an index
```

<a id="sym-355576"></a>

## UShallowWaterSimulationDataBase::QueryShallowWaterSimulationAtIndex

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 46 · prototype

```
void UShallowWaterSimulationDataBase::QueryShallowWaterSimulationAtIndex(const FIntVector2 & QueryIndex,FVector & OutWaterVelocity,float & OutWaterHeight,float & OutWaterDepth) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354532)

Комментарий исходника

```
Query sim data at an index
```

<a id="sym-355577"></a>

## UShallowWaterSimulationDataBase::ComputeShallowWaterSimulationNormalAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 49 · prototype

```
FVector UShallowWaterSimulationDataBase::ComputeShallowWaterSimulationNormalAtPosition(const FVector & QueryPos) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354533)

Комментарий исходника

```
Compute normal at a world position
```

<a id="sym-355578"></a>

## UShallowWaterSimulationDataBase::GetTotalNumCells

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 51 · function

```
int UShallowWaterSimulationDataBase::GetTotalNumCells() const
```

AST · строки 51–51

```
51 Возвращает 0
```

<a id="sym-355579"></a>

## UShallowWaterSimulationDataBase::GetNumAllocatedCells

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 52 · function

```
int UShallowWaterSimulationDataBase::GetNumAllocatedCells() const
```

AST · строки 52–52

```
52 Возвращает 0
```

<a id="sym-355580"></a>

## UShallowWaterSimulationDataBase::GetMemoryInBytes

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 53 · function

```
int UShallowWaterSimulationDataBase::GetMemoryInBytes() const
```

AST · строки 53–53

```
53 Возвращает 0
```

<a id="sym-355581"></a>

## UShallowWaterSimulationDataBase::Build

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 55 · function

```
void UShallowWaterSimulationDataBase::Build(const TArray<FFloat16Color> & InputDenseGrid,FIntVector2 InDenseNumCells)
```

Границы Ctags · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-355582"></a>

## UShallowWaterSimulationDataBase::QueryLowLevelGridAtIndex

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 57 · function

```
FVector4 UShallowWaterSimulationDataBase::QueryLowLevelGridAtIndex(const FIntVector2 Index) const
```

Возвращает результат FVector4 с аргументами 0,0,0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает FVector4(0,0,0,0)
```

<a id="sym-355583"></a>

## UShallowWaterSimulationDataBase::QueryShallowWaterSimulationAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 60 · function

```
void UShallowWaterSimulationDataBase::QueryShallowWaterSimulationAtPosition(const FVector & QueryPos,FVector & OutWaterVelocity,float & OutWaterHeight,float & OutWaterDepth) const
```

AST · строки 60–64

```
62 Объявляет — const FIntVector2 IndexPos = WorldToIndex(QueryPos);
63 Вызывает QueryShallowWaterSimulationAtIndex(IndexPos, OutWaterVelocity, OutWaterHeight, OutWaterDepth)
```

<a id="sym-355584"></a>

## UShallowWaterSimulationDataBase::SampleShallowWaterSimulationAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 67 · function

```
void UShallowWaterSimulationDataBase::SampleShallowWaterSimulationAtPosition(const FVector & QueryPos,FVector & OutWaterVelocity,float & OutWaterHeight,float & OutWaterDepth) const
```

AST · строки 67–71

```
69 Объявляет — FVector2D FloatIndex = WorldToFloatIndex(QueryPos);
70 Вызывает SampleShallowWaterSimulationAtIndex(FloatIndex, OutWaterVelocity, OutWaterHeight, OutWaterDepth)
```

<a id="sym-355585"></a>

## UShallowWaterSimulationDataBase::WorldToIndex

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 74 · function

```
FIntVector2 UShallowWaterSimulationDataBase::WorldToIndex(const FVector & WorldPos) const
```

AST · строки 74–78

```
76 Объявляет — FVector2D FloatIndex = WorldToFloatIndex(WorldPos);
77 Возвращает FIntVector2(FloatIndex.X, FloatIndex.Y)
```

<a id="sym-355586"></a>

## UShallowWaterSimulationDataBase::WorldToFloatIndex

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 81 · function

```
FVector2D UShallowWaterSimulationDataBase::WorldToFloatIndex(const FVector & WorldPos) const
```

AST · строки 81–96

```
83 Если (Size.X < 1e-5 || Size.Y < 1e-5)
85   Возвращает FVector2D(0.f,0.f)
89 Объявляет — const FVector LocalPos = WorldPos - Position;
92 Объявляет — const FVector2D UnitPos = FVector2D(LocalPos.X, LocalPos.Y) / Size + .5;
95 Возвращает UnitPos * FVector2D(NumCells.X, NumCells.Y) - .5
```

<a id="sym-355587"></a>

## UShallowWaterSimulationDataBase::FloatIndexToWorld

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 99 · function

```
FVector UShallowWaterSimulationDataBase::FloatIndexToWorld(const FVector2D & Index) const
```

AST · строки 99–114

```
101 Если (NumCells.X == 0 || NumCells.Y == 0)
103   Возвращает FVector(0.f, 0.f, 0.f)
107 Объявляет — const FVector2D UnitPos = (Index + .5) / FVector2D(NumCells.X, NumCells.Y);
110 Объявляет — const FVector2D LocalPos = (UnitPos - .5) * Size;
112 Объявляет — const FVector LocalPos3D = FVector(LocalPos.X, LocalPos.Y, 0);
113 Возвращает LocalPos3D + Position
```

<a id="sym-355588"></a>

## UShallowWaterSimulationDataBase::IndexToWorld

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 117 · function

```
FVector UShallowWaterSimulationDataBase::IndexToWorld(const FIntVector2 & Index) const
```

AST · строки 117–120

```
119 Возвращает FloatIndexToWorld(FVector2D(Index.X, Index.Y))
```

<a id="sym-355589"></a>

## UShallowWaterSimulationData::GetTotalNumCells

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 133 · function

```
int UShallowWaterSimulationData::GetTotalNumCells() const
```

Возвращает результат ArrayValues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает ArrayValues.Num()
```

<a id="sym-355590"></a>

## UShallowWaterSimulationData::GetNumAllocatedCells

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 138 · function

```
int UShallowWaterSimulationData::GetNumAllocatedCells() const
```

Возвращает результат GetTotalNumCells без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает GetTotalNumCells()
```

<a id="sym-355591"></a>

## UShallowWaterSimulationData::GetMemoryInBytes

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 143 · function

```
int UShallowWaterSimulationData::GetMemoryInBytes() const
```

Возвращает результат ArrayValues.NumBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает ArrayValues.NumBytes()
```

<a id="sym-355592"></a>

## UShallowWaterSimulationData::Build

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 148 · function

```
void UShallowWaterSimulationData::Build(const TArray<FFloat16Color> & InputDenseGrid,FIntVector2 InDenseNumCells)
```

AST · строки 148–162

```
150 Вызывает check(InDenseNumCells.X * InDenseNumCells.Y == InputDenseGrid.Num())
152 Записывает в NumCells значение InDenseNumCells
154 Вызывает ArrayValues.SetNum(InputDenseGrid.Num())
156 Объявляет — int idx = 0;
157 Перебор — for (FFloat16Color CurrCell : InputDenseGrid)
159   Записывает в ArrayValues[idx++] значение FVector4(CurrCell.R.GetFloat(), CurrCell.G.GetFloat(),CurrCell.B.GetFloat(),CurrCell.A.GetFloat())
```

<a id="sym-355593"></a>

## UShallowWaterSimulationData::QueryLowLevelGridAtIndex

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 164 · function

```
FVector4 UShallowWaterSimulationData::QueryLowLevelGridAtIndex(const FIntVector2 Index) const
```

AST · строки 164–167

```
166 Возвращает ArrayValues[Index.X + Index.Y * NumCells.X]
```

<a id="sym-355594"></a>

## UShallowWaterSimulationData16::GetTotalNumCells

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 181 · function

```
int UShallowWaterSimulationData16::GetTotalNumCells() const
```

AST · строки 181–184

```
183 Возвращает ArrayValues.Num() / 4
```

<a id="sym-355595"></a>

## UShallowWaterSimulationData16::GetNumAllocatedCells

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 186 · function

```
int UShallowWaterSimulationData16::GetNumAllocatedCells() const
```

Возвращает результат GetTotalNumCells без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает GetTotalNumCells()
```

<a id="sym-355596"></a>

## UShallowWaterSimulationData16::GetMemoryInBytes

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 191 · function

```
int UShallowWaterSimulationData16::GetMemoryInBytes() const
```

Возвращает результат ArrayValues.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает ArrayValues.GetAllocatedSize()
```

<a id="sym-355597"></a>

## UShallowWaterSimulationData16::Build

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 196 · function

```
void UShallowWaterSimulationData16::Build(const TArray<FFloat16Color> & InputDenseGrid,FIntVector2 InDenseNumCells)
```

AST · строки 196–204

```
198 Вызывает check(InDenseNumCells.X * InDenseNumCells.Y == InputDenseGrid.Num())
200 Записывает в NumCells значение InDenseNumCells
202 Вызывает ArrayValues.SetNum(InputDenseGrid.Num() * 4)
203 Вызывает FMemory::Memcpy(ArrayValues.GetData(), InputDenseGrid.GetData(), InputDenseGrid.Num() * sizeof(FFloat16Color))
```

<a id="sym-355598"></a>

## UShallowWaterSimulationData16::QueryLowLevelGridAtIndex

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 206 · function

```
FVector4 UShallowWaterSimulationData16::QueryLowLevelGridAtIndex(const FIntVector2 Index) const
```

AST · строки 206–210

```
208 Объявляет — const FFloat16Color* CurrVal = reinterpret_cast<const FFloat16Color*>(&ArrayValues[(Index.X + Index.Y * NumCells.X) * 4]);
209 Возвращает FVector4(CurrVal->R, CurrVal->G, CurrVal->B, CurrVal->A)
```

<a id="sym-355599"></a>

## UShallowWaterSimulationDataSparse::GetTotalNumCells

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 230 · function

```
int UShallowWaterSimulationDataSparse::GetTotalNumCells() const
```

AST · строки 230–233

```
232 Возвращает NumCells.X * NumCells.Y
```

<a id="sym-355600"></a>

## UShallowWaterSimulationDataSparse::GetNumAllocatedCells

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 235 · function

```
int UShallowWaterSimulationDataSparse::GetNumAllocatedCells() const
```

AST · строки 235–238

```
237 Возвращает BlockValues.Num() / 4
```

<a id="sym-355601"></a>

## UShallowWaterSimulationDataSparse::GetMemoryInBytes

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 240 · function

```
int UShallowWaterSimulationDataSparse::GetMemoryInBytes() const
```

AST · строки 240–243

```
242 Возвращает BlockValues.GetAllocatedSize() + GridIndexToBlockIndex.GetAllocatedSize()
```

<a id="sym-355602"></a>

## UShallowWaterSimulationDataSparse::QueryLowLevelGridAtIndex

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 245 · function

```
FVector4 UShallowWaterSimulationDataSparse::QueryLowLevelGridAtIndex(const FIntVector2 Index) const
```

AST · строки 245–263

```
247 Объявляет — const FIntVector2 BlockIndex(Index.X / BlockSize, Index.Y / BlockSize);
249 Объявляет — const int32 *CurrBlockDataIndex = GridIndexToBlockIndex.Find(BlockIndex);
251 Если (!CurrBlockDataIndex)
253   Возвращает FVector4(0,0,0,0)
256 Объявляет — const int32 BlockStartIndex = (*CurrBlockDataIndex);
258 Объявляет — const FIntVector2 LocalBlockIndex(Index.X % BlockSize, Index.Y % BlockSize);
259 Объявляет — const int32 LocalBlockIndexLinear = (LocalBlockIndex.X + LocalBlockIndex.Y * BlockSize) * 4;
261 Объявляет — const FFloat16Color* CurrVal = reinterpret_cast<const FFloat16Color*>(&BlockValues[BlockStartIndex + LocalBlockIndexLinear]);
262 Возвращает FVector4(CurrVal->R, CurrVal->G, CurrVal->B, CurrVal->A)
```

<a id="sym-355603"></a>

## UShallowWaterSimulationDataSparse::Build

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 265 · function

```
void UShallowWaterSimulationDataSparse::Build(const TArray<FFloat16Color> & InputDenseGrid,FIntVector2 InDenseNumCells)
```

AST · строки 265–301

```
267 Вызывает check(InDenseNumCells.X * InDenseNumCells.Y == InputDenseGrid.Num())
269 Записывает в NumCells значение InDenseNumCells
271 Вызывает BlockValues.Empty()
272 Вызывает GridIndexToBlockIndex.Empty()
274 Цикл — for (int32 y = 0; y < InDenseNumCells.Y; ++y)
275   Цикл — for (int32 x = 0; x < InDenseNumCells.X; ++x)
276     Объявляет — FIntVector2 CurrCellIndex(x,y);
278     Объявляет — const FFloat16Color &CurrVal = InputDenseGrid[x + y * InDenseNumCells.X];
281     Если (FMath::IsNearlyZero(CurrVal.G.GetFloat(), 1e-5))
283       Переходит к следующей итерации — continue;
286     Объявляет — const FIntVector2 BlockIndex(CurrCellIndex.X / BlockSize, CurrCellIndex.Y / BlockSize);
288     Объявляет — int32 &BlockStartIndex = GridIndexToBlockIndex.FindOrAdd(BlockIndex, -1);
290     Если (BlockStartIndex == -1)
292       Записывает в BlockStartIndex значение BlockValues.Num()
293       Вызывает BlockValues.AddZeroed(BlockSizeInBytes)
296     Объявляет — const FIntVector2 LocalBlockIndex(CurrCellIndex.X % BlockSize, CurrCellIndex.Y % BlockSize);
297     Объявляет — const int32 LocalBlockIndexLinear = (LocalBlockIndex.X + LocalBlockIndex.Y * BlockSize) * 4;
299     Вызывает FMemory::Memcpy(&BlockValues[BlockStartIndex + LocalBlockIndexLinear], &CurrVal, sizeof(FFloat16Color))
```

<a id="sym-355604"></a>

## FShallowWaterSimulationGrid_DEPRECATED::IsValid

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 316 · function

```
bool FShallowWaterSimulationGrid_DEPRECATED::IsValid() const
```

AST · строки 316–319

```
318 Возвращает NumCells.X > 0 && NumCells.Y > 0 && ArrayValues.Num() == NumCells.X * NumCells.Y && Size.X > SMALL_NUMBER && Size.Y > SMALL_NUMBER
```

<a id="sym-355605"></a>

## UBakedShallowWaterSimulationComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/BakedShallowWaterSimulationComponent.h, строка 366 · prototype

```
void UBakedShallowWaterSimulationComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354534)

<a id="sym-355606"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPontoonEnteredWater,const FSphericalPontoon &,Pontoon)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPontoonEnteredWater,const FSphericalPontoon &,Pontoon). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-355607"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPontoonExitedWater,const FSphericalPontoon &,Pontoon)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPontoonExitedWater,const FSphericalPontoon &,Pontoon). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-355608"></a>

## UBuoyancyComponent::UBuoyancyComponent

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 23 · prototype

```
UE_API UBuoyancyComponent::UBuoyancyComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0355.md#sym-354535)

<a id="sym-355609"></a>

## UBuoyancyComponent::BeginPlay

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 26 · prototype

```
UE_API void UBuoyancyComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0355.md#sym-354536)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-355610"></a>

## UBuoyancyComponent::EndPlay

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 27 · prototype

```
UE_API void UBuoyancyComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0355.md#sym-354537)

<a id="sym-355611"></a>

## UBuoyancyComponent::TickComponent

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 28 · prototype

```
UE_API void UBuoyancyComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0355.md#sym-354543)

<a id="sym-355612"></a>

## UBuoyancyComponent::GetResourceSizeEx

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 32 · prototype

```
UE_API void UBuoyancyComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0355.md#sym-354544)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-355613"></a>

## UBuoyancyComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 33 · prototype

```
UE_API void UBuoyancyComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354538)

<a id="sym-355614"></a>

## UBuoyancyComponent::Serialize

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 34 · prototype

```
UE_API void UBuoyancyComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0355.md#sym-354539)

<a id="sym-355615"></a>

## UBuoyancyComponent::Update

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 37 · prototype

```
UE_API void UBuoyancyComponent::Update(float DeltaTime)
```

[Разбор связанной реализации](symbols-0355.md#sym-354541)

<a id="sym-355616"></a>

## UBuoyancyComponent::ApplyForces

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 39 · prototype

```
UE_API void UBuoyancyComponent::ApplyForces(float DeltaTime,FVector LinearVelocity,float ForwardSpeed,float ForwardSpeedKmh,UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354542)

<a id="sym-355617"></a>

## UBuoyancyComponent::FinalizeAuxData

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 41 · function

```
void UBuoyancyComponent::FinalizeAuxData()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-355618"></a>

## UBuoyancyComponent::SetCurrentAsyncInputOutput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 43 · prototype

```
UE_API TUniquePtr<FBuoyancyComponentAsyncInput> UBuoyancyComponent::SetCurrentAsyncInputOutput(int32 InputIdx,FBuoyancyManagerAsyncOutput * CurOutput,FBuoyancyManagerAsyncOutput * NextOutput,float Alpha,int32 BuoyancyManagerTimestamp)
```

[Разбор связанной реализации](symbols-0355.md#sym-354566)

<a id="sym-355619"></a>

## UBuoyancyComponent::SetCurrentAsyncInputOutputInternal

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 44 · prototype

```
UE_API void UBuoyancyComponent::SetCurrentAsyncInputOutputInternal(FBuoyancyComponentAsyncInput * CurInput,int32 InputIdx,FBuoyancyManagerAsyncOutput * CurOutput,FBuoyancyManagerAsyncOutput * NextOutput,float Alpha,int32 BuoyancyManagerTimestamp)
```

[Разбор связанной реализации](symbols-0355.md#sym-354567)

<a id="sym-355620"></a>

## UBuoyancyComponent::FinalizeSimCallbackData

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 45 · prototype

```
UE_API void UBuoyancyComponent::FinalizeSimCallbackData(FBuoyancyManagerAsyncInput & Input)
```

[Разбор связанной реализации](symbols-0355.md#sym-354568)

<a id="sym-355621"></a>

## UBuoyancyComponent::GameThread_ProcessIntermediateAsyncOutput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 46 · prototype

```
UE_API void UBuoyancyComponent::GameThread_ProcessIntermediateAsyncOutput(const FBuoyancyManagerAsyncOutput & AsyncOutput)
```

[Разбор связанной реализации](symbols-0355.md#sym-354570)

<a id="sym-355622"></a>

## UBuoyancyComponent::GameThread_ProcessIntermediateAsyncOutput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 47 · prototype

```
UE_API void UBuoyancyComponent::GameThread_ProcessIntermediateAsyncOutput(const FBuoyancyComponentAsyncOutput & Output)
```

[Разбор связанной реализации](symbols-0355.md#sym-354569)

<a id="sym-355623"></a>

## UBuoyancyComponent::IsUsingAsyncPath

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 49 · prototype

```
UE_API bool UBuoyancyComponent::IsUsingAsyncPath() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354571)

<a id="sym-355624"></a>

## UBuoyancyComponent::CreateAsyncAux

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 51 · prototype

```
UE_API TUniquePtr<FBuoyancyComponentAsyncAux> UBuoyancyComponent::CreateAsyncAux() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354572)

<a id="sym-355625"></a>

## UBuoyancyComponent::SetupWaterBodyOverlaps

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 53 · prototype

```
UE_API void UBuoyancyComponent::SetupWaterBodyOverlaps()
```

[Разбор связанной реализации](symbols-0355.md#sym-354545)

<a id="sym-355626"></a>

## UBuoyancyComponent::GetSimulatingComponent

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 55 · function

```
UPrimitiveComponent * UBuoyancyComponent::GetSimulatingComponent()
```

AST · строки 55–55

```
55 Возвращает SimulatingComponent
```

<a id="sym-355627"></a>

## UBuoyancyComponent::HasPontoons

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 56 · function

```
bool UBuoyancyComponent::HasPontoons() const
```

AST · строки 56–56

```
56 Возвращает BuoyancyData.Pontoons.Num() > 0
```

<a id="sym-355628"></a>

## UBuoyancyComponent::AddCustomPontoon

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 57 · prototype

```
UE_API void UBuoyancyComponent::AddCustomPontoon(float Radius,FName CenterSocketName)
```

[Разбор связанной реализации](symbols-0355.md#sym-354546)

<a id="sym-355629"></a>

## UBuoyancyComponent::AddCustomPontoon

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 58 · prototype

```
UE_API void UBuoyancyComponent::AddCustomPontoon(float Radius,const FVector & RelativeLocation)
```

[Разбор связанной реализации](symbols-0355.md#sym-354547)

<a id="sym-355630"></a>

## UBuoyancyComponent::UpdatePontoons

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 59 · prototype

```
UE_API int32 UBuoyancyComponent::UpdatePontoons(float DeltaTime,float ForwardSpeed,float ForwardSpeedKmh,UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354554)

<a id="sym-355631"></a>

## UBuoyancyComponent::UpdatePontoonCoefficients

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 60 · prototype

```
UE_API void UBuoyancyComponent::UpdatePontoonCoefficients()
```

[Разбор связанной реализации](symbols-0355.md#sym-354562)

<a id="sym-355632"></a>

## UBuoyancyComponent::ComputeWaterForce

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 61 · prototype

```
UE_API FVector UBuoyancyComponent::ComputeWaterForce(const float DeltaTime,const FVector LinearVelocity) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354563)

<a id="sym-355633"></a>

## UBuoyancyComponent::ComputeLinearDragForce

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 62 · prototype

```
UE_API FVector UBuoyancyComponent::ComputeLinearDragForce(const FVector & PhyiscsVelocity) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354564)

<a id="sym-355634"></a>

## UBuoyancyComponent::ComputeAngularDragTorque

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 63 · prototype

```
UE_API FVector UBuoyancyComponent::ComputeAngularDragTorque(const FVector & AngularVelocity) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354565)

<a id="sym-355635"></a>

## UBuoyancyComponent::EnteredWaterBody

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 65 · prototype

```
UE_API void UBuoyancyComponent::EnteredWaterBody(UWaterBodyComponent * WaterBodyComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354548)

<a id="sym-355636"></a>

## UBuoyancyComponent::ExitedWaterBody

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 66 · prototype

```
UE_API void UBuoyancyComponent::ExitedWaterBody(UWaterBodyComponent * WaterBodyComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354549)

<a id="sym-355637"></a>

## UBuoyancyComponent::GetCurrentWaterBodyComponents

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 69 · function

```
const TArray<UWaterBodyComponent * > & UBuoyancyComponent::GetCurrentWaterBodyComponents() const
```

Границы Ctags · строки 69–69

```
69 Возвращает CurrentWaterBodyComponents
```

<a id="sym-355638"></a>

## UBuoyancyComponent::GetCurrentWaterBodyComponents

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 70 · function

```
TArray<TObjectPtr<UWaterBodyComponent>> & UBuoyancyComponent::GetCurrentWaterBodyComponents()
```

Границы Ctags · строки 70–70

```
70 Возвращает CurrentWaterBodyComponents
```

<a id="sym-355639"></a>

## UBuoyancyComponent::IsOverlappingWaterBody

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 73 · function

```
bool UBuoyancyComponent::IsOverlappingWaterBody() const
```

AST · строки 73–73

```
73 Возвращает bIsOverlappingWaterBody
```

<a id="sym-355640"></a>

## UBuoyancyComponent::IsActive

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 75 · function

```
bool UBuoyancyComponent::IsActive() const
```

AST · строки 75–75

```
75 Возвращает bCanBeActive && IsOverlappingWaterBody()
```

<a id="sym-355641"></a>

## UBuoyancyComponent::SetCanBeActive

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 77 · function

```
void UBuoyancyComponent::SetCanBeActive(bool bInCanBeActive)
```

Выполняет присваивание bCanBeActive из bInCanBeActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в bCanBeActive значение bInCanBeActive
```

<a id="sym-355642"></a>

## UBuoyancyComponent::IsInWaterBody

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 80 · function

```
bool UBuoyancyComponent::IsInWaterBody() const
```

AST · строки 80–80

```
80 Возвращает bIsInWaterBody
```

<a id="sym-355643"></a>

## UBuoyancyComponent::GetWaterSplineKey

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 85 · prototype

```
UE_API void UBuoyancyComponent::GetWaterSplineKey(FVector Location,TMap<const UWaterBodyComponent *,float> & OutMap,TMap<const UWaterBodyComponent *,float> & OutSegmentMap) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354556)

<a id="sym-355644"></a>

## UBuoyancyComponent::GetWaterHeight

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 86 · prototype

```
UE_API float UBuoyancyComponent::GetWaterHeight(FVector Position,const TMap<const UWaterBodyComponent *,float> & SplineKeyMap,float DefaultHeight,UWaterBodyComponent * & OutWaterBodyComponent,float & OutWaterDepth,FVector & OutWaterPlaneLocation,FVector & OutWaterPlaneNormal,FVector & OutWaterSurfacePosition,FVector & OutWaterVelocity,int32 & OutWaterBodyIdx,bool bShouldIncludeWaves=true)
```

[Разбор связанной реализации](symbols-0355.md#sym-354557)

<a id="sym-355645"></a>

## UBuoyancyComponent::GetWaterHeight

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 87 · prototype

```
UE_API float UBuoyancyComponent::GetWaterHeight(FVector Position,const TMap<const UWaterBodyComponent *,float> & SplineKeyMap,float DefaultHeight,bool bShouldIncludeWaves=true)
```

[Разбор связанной реализации](symbols-0355.md#sym-354558)

<a id="sym-355646"></a>

## UBuoyancyComponent::OnPontoonEnteredWater

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 90 · prototype

```
UE_API void UBuoyancyComponent::OnPontoonEnteredWater(const FSphericalPontoon & Pontoon)
```

[Разбор связанной реализации](symbols-0355.md#sym-354559)

<a id="sym-355647"></a>

## UBuoyancyComponent::OnPontoonExitedWater

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 93 · prototype

```
UE_API void UBuoyancyComponent::OnPontoonExitedWater(const FSphericalPontoon & Pontoon)
```

[Разбор связанной реализации](symbols-0355.md#sym-354560)

<a id="sym-355648"></a>

## UBuoyancyComponent::GetLastWaterSurfaceInfo

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 102 · prototype

```
UE_API void UBuoyancyComponent::GetLastWaterSurfaceInfo(FVector & OutWaterPlaneLocation,FVector & OutWaterPlaneNormal,FVector & OutWaterSurfacePosition,float & OutWaterDepth,int32 & OutWaterBodyIdx,FVector & OutWaterVelocity)
```

[Разбор связанной реализации](symbols-0355.md#sym-354561)

<a id="sym-355649"></a>

## UBuoyancyComponent::ApplyBuoyancy

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 109 · prototype

```
UE_API void UBuoyancyComponent::ApplyBuoyancy(UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354550)

<a id="sym-355650"></a>

## UBuoyancyComponent::ComputeBuoyancy

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 110 · prototype

```
UE_API void UBuoyancyComponent::ComputeBuoyancy(FSphericalPontoon & Pontoon,float ForwardSpeedKmh)
```

[Разбор связанной реализации](symbols-0355.md#sym-354551)

<a id="sym-355651"></a>

## UBuoyancyComponent::ComputePontoonCoefficients

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 111 · prototype

```
UE_API void UBuoyancyComponent::ComputePontoonCoefficients()
```

[Разбор связанной реализации](symbols-0355.md#sym-354553)

<a id="sym-355652"></a>

## UBuoyancyComponent::FAsyncOutputWrapper::FAsyncOutputWrapper

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponent.h, строка 133 · function

```
UBuoyancyComponent::FAsyncOutputWrapper::FAsyncOutputWrapper()
```

AST · строки 133–137

```
134 Инициализирует — : Idx(INDEX_NONE) , Timestamp(INDEX_NONE)
136 Пустое тело функции.
```

<a id="sym-355653"></a>

## FBuoyancyPhysicsState::FBuoyancyPhysicsState

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 13 · function

```
FBuoyancyPhysicsState::FBuoyancyPhysicsState()
```

AST · строки 13–25

```
14 Инициализирует — : UpDir(FVector::UpVector) , ForwardDir(FVector::ForwardVector) , RightDir(FVector::RightVector) , LinearVelocity(FVector::ZeroVector) , AngularVelocityRad(FVector::ZeroVector) , ForwardSpeed(0.f) , ForwardSpeedKmh(0.f) , RightSpeed(0.f) , NumPontoonsInWater(0) , RiverPontoonIndex(-1) , bIsInWaterBody(false)
25 Пустое тело функции.
```

<a id="sym-355654"></a>

## FBuoyancyComponentBaseAsyncAux::FBuoyancyComponentBaseAsyncAux

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 46 · function

```
FBuoyancyComponentBaseAsyncAux::FBuoyancyComponentBaseAsyncAux()
```

AST · строки 46–47

```
47 Пустое тело функции.
```

<a id="sym-355655"></a>

## FBuoyancyComponentBaseAsyncInput::FBuoyancyComponentBaseAsyncInput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 55 · function

```
FBuoyancyComponentBaseAsyncInput::FBuoyancyComponentBaseAsyncInput()
```

AST · строки 55–57

```
56 Инициализирует — : FBuoyancyComponentAsyncInput(EAsyncBuoyancyComponentDataType::AsyncBuoyancyBase)
57 Пустое тело функции.
```

<a id="sym-355656"></a>

## FBuoyancyComponentBaseAsyncInput::FBuoyancyComponentBaseAsyncInput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 59 · function

```
FBuoyancyComponentBaseAsyncInput::FBuoyancyComponentBaseAsyncInput(EAsyncBuoyancyComponentDataType InType)
```

AST · строки 59–61

```
60 Инициализирует — : FBuoyancyComponentAsyncInput(InType)
61 Пустое тело функции.
```

<a id="sym-355657"></a>

## FBuoyancyComponentBaseAsyncInput::PreSimulate

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 63 · prototype

```
TUniquePtr<struct FBuoyancyComponentAsyncOutput> FBuoyancyComponentBaseAsyncInput::PreSimulate(UWorld * World,const float DeltaSeconds,const float TotalSeconds,FBuoyancyComponentAsyncAux * Aux,const TMap<UWaterBodyComponent *,TUniquePtr<FSolverSafeWaterBodyData>> & WaterBodyComponentData) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354573)

<a id="sym-355658"></a>

## FBuoyancyComponentBaseAsyncInput::~FBuoyancyComponentBaseAsyncInput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 64 · prototype

```
FBuoyancyComponentBaseAsyncInput::~FBuoyancyComponentBaseAsyncInput()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-355659"></a>

## FBuoyancySimOutput::FBuoyancySimOutput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 69 · prototype

```
FBuoyancySimOutput::FBuoyancySimOutput()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-355660"></a>

## FBuoyancySimOutput::FBuoyancySimOutput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 71 · function

```
FBuoyancySimOutput::FBuoyancySimOutput(const FBuoyancyPhysicsState & State)
```

AST · строки 71–74

```
72 Инициализирует — : bIsInWaterBody(State.bIsInWaterBody) , Events(State.Events)
74 Пустое тело функции.
```

<a id="sym-355661"></a>

## FBuoyancyComponentBaseAsyncOutput::FBuoyancyComponentBaseAsyncOutput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 84 · function

```
FBuoyancyComponentBaseAsyncOutput::FBuoyancyComponentBaseAsyncOutput()
```

AST · строки 84–86

```
85 Инициализирует — : FBuoyancyComponentAsyncOutput(EAsyncBuoyancyComponentDataType::AsyncBuoyancyBase)
86 Пустое тело функции.
```

<a id="sym-355662"></a>

## FBuoyancyComponentBaseAsyncOutput::FBuoyancyComponentBaseAsyncOutput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 88 · function

```
FBuoyancyComponentBaseAsyncOutput::FBuoyancyComponentBaseAsyncOutput(EAsyncBuoyancyComponentDataType InType)
```

AST · строки 88–90

```
89 Инициализирует — : FBuoyancyComponentAsyncOutput(InType)
90 Пустое тело функции.
```

<a id="sym-355663"></a>

## FBuoyancyComponentSim::FBuoyancyComponentSim

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 99 · function

```
FBuoyancyComponentSim::FBuoyancyComponentSim()
```

AST · строки 99–100

```
100 Пустое тело функции.
```

<a id="sym-355664"></a>

## FBuoyancyComponentSim::Update

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 103 · function

```
void FBuoyancyComponentSim::Update(const float DeltaSeconds,const float TotalSeconds,const UWorld * World,TBody * Body,const FBuoyancyData & BuoyancyData,TAux & Aux,const TMap<UWaterBodyComponent *,TUniquePtr<FSolverSafeWaterBodyData>> & WaterBodyComponentData,TOut & Out)
```

AST · строки 103–156

```
105 Объявляет — FBuoyancyPhysicsState State;
106 Вызывает FBuoyancyComponentSim::UpdatePhysicsState(Body, State)
107 Вызывает FBuoyancyComponentSim::UpdateBuoyancy(Body, State, BuoyancyData, Aux, WaterBodyComponentData)
110 Если (BuoyancyData.bApplyDragForcesInWater)
112   Вызывает FBuoyancyComponentSim::ApplyLinearDrag(Body, BuoyancyData, State)
113   Вызывает FBuoyancyComponentSim::ApplyAngularDrag(Body, BuoyancyData, State)
116 Вызывает FBuoyancyComponentSim::ApplyBuoyancy(Body, Aux, State)
118 Если (BuoyancyData.bApplyRiverForces)
120   Записывает в State.RiverPontoonIndex значение -1
123   Если (Aux.Pontoons.Num() > BuoyancyData.RiverPontoonIndex)
125     Объявляет — const FSolverSafeWaterBodyData* WaterBody = Aux.Pontoons[BuoyancyData.RiverPontoonIndex].SolverWaterBody;
126     Если (WaterBody && WaterBody->WaterBodyType == EWaterBodyType::River)
128       Записывает в State.RiverPontoonIndex значение BuoyancyData.RiverPontoonIndex
133   Если (State.RiverPontoonIndex == -1)
135     Цикл — for (int i = 0; i < Aux.Pontoons.Num(); ++i)
137       Объявляет — const FSolverSafeWaterBodyData* WaterBody = Aux.Pontoons[i].SolverWaterBody;
138       Если (WaterBody && WaterBody->WaterBodyType == EWaterBodyType::River)
140         Записывает в State.RiverPontoonIndex значение i
141         Выходит из ближайшего цикла или switch — break;
146   Если (BuoyancyData.bApplyDownstreamAngularRotation)
148     Вызывает FBuoyancyComponentSim::ApplyTorqueForDownstreamAngularRotation(DeltaSeconds, Body, State, BuoyancyData, Aux)
151   Вызывает FBuoyancyComponentSim::ApplyWaterForce(Body, BuoyancyData, State, Aux, DeltaSeconds)
155 Записывает в Out значение TOut(State)
```

<a id="sym-355665"></a>

## FBuoyancyComponentSim::ApplyTorqueForDownstreamAngularRotation

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 161 · function

```
void FBuoyancyComponentSim::ApplyTorqueForDownstreamAngularRotation(const float DeltaSeconds,TBody * Body,TState & State,const FBuoyancyData & BuoyancyData,TAux & Aux)
```

AST · строки 161–189

```
163 Объявляет — FVector AddedTorque(FVector::ZeroVector);
165 Если (State.RiverPontoonIndex != -1 && Aux.Pontoons.Num() > State.RiverPontoonIndex)
167   Объявляет — const float RotationModifier = BuoyancyData.DownstreamRotationStrength;
168   Объявляет — const float Stiffness = BuoyancyData.DownstreamRotationStiffness;
169   Объявляет — const float Damping = BuoyancyData.DownstreamRotationAngularDamping;
170   Объявляет — const float MaxAccel = BuoyancyData.DownstreamMaxAcceleration;
172   Объявляет — const FVector DownstreamWaterVelocity = Aux.Pontoons[State.RiverPontoonIndex].WaterVelocity;
173   Объявляет — const FVector DesiredRotation = GetWorldTM(Body).TransformVectorNoScale(BuoyancyData.DownstreamAxisOfRotation);
174   Объявляет — const FVector AxisOfAlignment = DesiredRotation;
175   Объявляет — const FQuat CurUpToTargetUp = FQuat::FindBetweenNormals(AxisOfAlignment, DownstreamWaterVelocity);
176   Объявляет — const FVector Axis = CurUpToTargetUp.GetRotationAxis();
178   Объявляет — float Angle = CurUpToTargetUp.GetAngle();
179   Записывает в Angle значение FMath::RadiansToDegrees(FMath::UnwindRadians(Angle))
181   Объявляет — float Strength = (Angle * Stiffness - FVector::DotProduct(State.AngularVelocityRad, Axis) * Damping);
182   Обновляет Strength операцией *= с RotationModifier
183   Записывает в Strength значение FMath::Clamp(Strength, -MaxAccel, MaxAccel)
185   Записывает в AddedTorque значение Axis * Strength
188 Вызывает AddTorque(Body, AddedTorque)
```

<a id="sym-355666"></a>

## FBuoyancyComponentSim::GetWaterHeight

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 191 · function

```
float FBuoyancyComponentSim::GetWaterHeight(const TArray<FSolverSafeWaterBodyData * > & WaterBodies,FVector Position,float InWaveReferenceTime,const TMap<const FSolverSafeWaterBodyData *,float> & SplineKeyMap,float DefaultHeight,FSolverSafeWaterBodyData * & OutWaterBody,float & OutWaterDepth,FVector & OutWaterPlaneLocation,FVector & OutWaterPlaneNormal,FVector & OutWaterSurfacePosition,FVector & OutWaterVelocity,int32 & OutWaterBodyIdx,bool bShouldIncludeWaves=true)
```

AST · строки 191–237

```
193 Объявляет — float WaterHeight = DefaultHeight;
194 Записывает в OutWaterBody значение nullptr
195 Записывает в OutWaterDepth значение 0.f
196 Записывает в OutWaterPlaneLocation значение FVector::ZeroVector
197 Записывает в OutWaterPlaneNormal значение FVector::UpVector
199 Объявляет — float MaxImmersionDepth = -1.f;
200 Перебор — for (FSolverSafeWaterBodyData* CurrentWaterBody : WaterBodies)
202   Если (CurrentWaterBody)
204     Объявляет — const float SplineInputKey = SplineKeyMap.FindRef(CurrentWaterBody);
206     Объявляет — EWaterBodyQueryFlags QueryFlags = EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeNormal | EWaterBodyQueryFlags::ComputeImmersionDepth | EWaterBodyQueryFlags::ComputeVelocity;
212     Если (bShouldIncludeWaves)
214       Обновляет QueryFlags операцией |= с EWaterBodyQueryFlags::IncludeWaves
217     Объявляет — FWaterBodyQueryResult QueryResult = CurrentWaterBody->QueryWaterInfoClosestToWorldLocation(Position, QueryFlags, InWaveReferenceTime, SplineInputKey);
218     Если (QueryResult.IsInWater() && QueryResult.GetImmersionDepth() > MaxImmersionDepth)
220       Вызывает check(!QueryResult.IsInExclusionVolume())
221       Записывает в WaterHeight значение Position.Z + QueryResult.GetImmersionDepth()
222       Записывает в OutWaterBody значение CurrentWaterBody
223       Если (EnumHasAnyFlags(QueryResult.GetQueryFlags(), EWaterBodyQueryFlags::ComputeDepth))
225         Записывает в OutWaterDepth значение QueryResult.GetWaterSurfaceDepth()
227       Записывает в OutWaterPlaneLocation значение QueryResult.GetWaterPlaneLocation()
228       Записывает в OutWaterPlaneNormal значение QueryResult.GetWaterPlaneNormal()
229       Записывает в OutWaterSurfacePosition значение QueryResult.GetWaterSurfaceLocation()
230       Записывает в OutWaterVelocity значение QueryResult.GetVelocity()
231       Записывает в OutWaterBodyIdx значение CurrentWaterBody ? CurrentWaterBody->WaterBodyIndex : 0
232       Записывает в MaxImmersionDepth значение QueryResult.GetImmersionDepth()
236 Возвращает WaterHeight
```

<a id="sym-355667"></a>

## FBuoyancyComponentSim::ComputeWaterForce

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 239 · function

```
FVector FBuoyancyComponentSim::ComputeWaterForce(FSphericalPontoon & Pontoon,const FBuoyancyData & BuoyancyData,const FVector & BodyVelocity,float DeltaTime)
```

AST · строки 239–304

```
241 Объявляет — FVector FinalAcceleration = FVector::ZeroVector;
243 Объявляет — const FSolverSafeWaterBodyData* WaterBody = Pontoon.SolverWaterBody;
244 Если (WaterBody && WaterBody->WaterBodyType == EWaterBodyType::River)
246   Объявляет — float InputKey = Pontoon.SolverSplineInputKeys[Pontoon.SolverWaterBody];
247   Объявляет — const FVector SplinePointLocation = WaterBody->WaterSpline.GetLocationAtSplineInputKey(InputKey);
248   Объявляет — FVector LateralPushDirection = FVector::ZeroVector;
250   Объявляет — float LateralDistanceScale = 1.0f;
252   Если (BuoyancyData.WaterShorePushFactor >= 0.0f)
254     Объявляет — const FVector ShoreDirection = (Pontoon.CenterLocation - SplinePointLocation).GetSafeNormal2D();
255     Записывает в LateralPushDirection значение ShoreDirection
257   Иначе
259     Объявляет — const FVector CenterRiverLocation = FVector(SplinePointLocation.X, SplinePointLocation.Y, 0);
260     Объявляет — const FVector CenterPontoonLocation = FVector(Pontoon.CenterLocation.X, Pontoon.CenterLocation.Y, 0);
261     Объявляет — const FVector CenterRiverDirection = (CenterRiverLocation - CenterPontoonLocation).GetSafeNormal2D();
262     Записывает в LateralPushDirection значение CenterRiverDirection
264     Объявляет — const float DistanceFromCenter = FVector::Distance(CenterRiverLocation, CenterPontoonLocation);
265     Объявляет — const float DistanceFromPath = DistanceFromCenter - BuoyancyData.RiverTraversalPathWidth;
267     Если (DistanceFromPath > 0)
270       Записывает в LateralDistanceScale значение FMath::Lerp(0.0f, 1.0f, DistanceFromPath / BuoyancyData.RiverTraversalPathWidth)
272     Иначе
275       Объявляет — const float BodySpeedInLateralDir = FVector::DotProduct(BodyVelocity, LateralPushDirection.GetSafeNormal());
276       Объявляет — const float BodySpeedLateralDrag = -FMath::Lerp(0.0f, 1.0f, BodySpeedInLateralDir / BuoyancyData.MaxWaterForce);
277       Объявляет — const float CentralProximityDragMultiplier = FMath::Lerp(0.0f, 1.0f, (2.0f * DistanceFromCenter) / BuoyancyData.RiverTraversalPathWidth);
278       Записывает в LateralDistanceScale значение BodySpeedLateralDrag * CentralProximityDragMultiplier
283   Объявляет — const FVector WaterVelocity = WaterBody->GetWaterVelocityVectorAtSplineInputKey(InputKey) * BuoyancyData.WaterVelocityStrength;
284   Объявляет — const float RiverWaterSpeed = WaterBody->GetWaterVelocityAtSplineInputKey(InputKey);
285   Объявляет — const float BodySpeedInWater = FVector::DotProduct(BodyVelocity, WaterVelocity.GetSafeNormal());
286   Объявляет — const float BodySpeedInWaterDir = BuoyancyData.bAllowCurrentWhenMovingFastUpstream ? BodySpeedInWater : FMath::Abs(BodySpeedInWater);
287   Объявляет — const bool bApplyRiverForces = (BodySpeedInWaterDir < RiverWaterSpeed);
289   Если (bApplyRiverForces || BuoyancyData.bAlwaysAllowLateralPush)
291     Объявляет — const FVector LateralVelocity = LateralPushDirection * LateralDistanceScale * FMath::Abs(BuoyancyData.WaterShorePushFactor);
292     Объявляет — const FVector LateralAcceleration = LateralVelocity / DeltaTime;
293     Записывает в FinalAcceleration значение FinalAcceleration + LateralAcceleration.GetClampedToSize(-BuoyancyData.MaxShorePushForce, BuoyancyData.MaxShorePushForce)
296   Если (bApplyRiverForces)
298     Объявляет — const FVector WaterAcceleration = (WaterVelocity / DeltaTime);
299     Записывает в FinalAcceleration значение FinalAcceleration + WaterAcceleration.GetClampedToSize(-BuoyancyData.MaxWaterForce, BuoyancyData.MaxWaterForce)
303 Возвращает FinalAcceleration
```

<a id="sym-355668"></a>

## FBuoyancyComponentSim::ComputeBuoyancy

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 306 · function

```
void FBuoyancyComponentSim::ComputeBuoyancy(const FBuoyancyData & BuoyancyData,FSphericalPontoon & Pontoon,float ForwardSpeedKmh,float VelocityZ)
```

AST · строки 306–342

```
308 Объявляет — auto ComputeBuoyantForce = [&](FVector CenterLocation, float Radius, float InBuoyancyCoefficient, float CurrentWaterLevel) -> float { const float Bottom = CenterLocation.Z - Radius; const float SubDiff = FMath::Clamp(CurrentWaterLevel - Bottom, 0.f, 2.f * Radius); // The following was obtained by integrating the volume of a sphere // over a linear section of SubmersionDiff length. static const float Pi = (float)PI; const float SubDiffSq = SubDiff * SubDiff; const float SubVolume = (Pi / 3.f) * SubDiffSq * ((3.f * Radius) - SubDiff); //#if ENABLE_DRAW_DEBUG // if (CVarWaterDebugBuoyancy.GetValueOnAnyThread()) // { // const FVector WaterPoint = FVector(CenterLocation.X, CenterLocation.Y, CurrentWaterLevel); // DrawDebugLine(GetWorld(), WaterPoint - 50.f * FVector::ForwardVector, WaterPoint + 50.f * FVector::ForwardVector, FColor::Blue, false, -1.f, 0, 3.f); // DrawDebugLine(GetWorld(), WaterPoint - 50.f * FVector::RightVector, WaterPoint + 50.f * FVector::RightVector, FColor::Blue, false, -1.f, 0, 3.f); // } //#endif const float FirstOrderDrag = BuoyancyData.BuoyancyDamp * VelocityZ; const float SecondOrderDrag = FMath::Sign(VelocityZ) * BuoyancyData.BuoyancyDamp2 * VelocityZ * VelocityZ; const float DampingFactor = -FMath::Max(FirstOrderDrag + SecondOrderDrag, 0.f); // The buoyant force scales with submersed volume return SubVolume * (InBuoyancyCoefficient)+DampingFactor; };
334 Объявляет — const float MinVelocity = BuoyancyData.BuoyancyRampMinVelocity;
335 Объявляет — const float MaxVelocity = BuoyancyData.BuoyancyRampMaxVelocity;
336 Объявляет — const float RampFactor = FMath::Clamp((ForwardSpeedKmh - MinVelocity) / (MaxVelocity - MinVelocity), 0.f, 1.f);
337 Объявляет — const float BuoyancyRamp = RampFactor * (BuoyancyData.BuoyancyRampMax - 1);
338 Объявляет — float BuoyancyCoefficientWithRamp = BuoyancyData.BuoyancyCoefficient * (1 + BuoyancyRamp);
340 Объявляет — const float BuoyantForce = FMath::Clamp(ComputeBuoyantForce(Pontoon.CenterLocation, Pontoon.Radius, BuoyancyCoefficientWithRamp, Pontoon.WaterHeight), 0.f, BuoyancyData.MaxBuoyantForce);
341 Записывает в Pontoon.LocalForce значение FVector::UpVector * BuoyantForce * Pontoon.PontoonCoefficient
```

<a id="sym-355669"></a>

## FBuoyancyComponentSim::ComputeBuoyancy::__anon7d6fe17e0102

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 309 · function

```
float FBuoyancyComponentSim::ComputeBuoyancy::__anon7d6fe17e0102(FVector CenterLocation, float Radius, float InBuoyancyCoefficient, float CurrentWaterLevel)
```

Лямбда AST · строки 309–332

```
308 Захват лямбды — [&]
310 Объявляет — const float Bottom = CenterLocation.Z - Radius;
311 Объявляет — const float SubDiff = FMath::Clamp(CurrentWaterLevel - Bottom, 0.f, 2.f * Radius);
315 Объявляет — static const float Pi = (float)PI;
316 Объявляет — const float SubDiffSq = SubDiff * SubDiff;
317 Объявляет — const float SubVolume = (Pi / 3.f) * SubDiffSq * ((3.f * Radius) - SubDiff);
327 Объявляет — const float FirstOrderDrag = BuoyancyData.BuoyancyDamp * VelocityZ;
328 Объявляет — const float SecondOrderDrag = FMath::Sign(VelocityZ) * BuoyancyData.BuoyancyDamp2 * VelocityZ * VelocityZ;
329 Объявляет — const float DampingFactor = -FMath::Max(FirstOrderDrag + SecondOrderDrag, 0.f);
331 Возвращает SubVolume * (InBuoyancyCoefficient)+DampingFactor
```

<a id="sym-355670"></a>

## FBuoyancyComponentSim::UpdateBuoyancy

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 345 · function

```
void FBuoyancyComponentSim::UpdateBuoyancy(const TBody * Body,TState & State,const FBuoyancyData & BuoyancyData,TAux & Aux,const TMap<UWaterBodyComponent *,TUniquePtr<FSolverSafeWaterBodyData>> & WaterBodyComponentData)
```

AST · строки 345–482

```
347 Записывает в State.NumPontoonsInWater значение 0
349 Объявляет — TArray<FSolverSafeWaterBodyData*> SolverWaterBodies;
350 Перебор — for (const UWaterBodyComponent* WaterBodyComponent : Aux.WaterBodyComponents)
352   Если (const TUniquePtr<FSolverSafeWaterBodyData>* WaterDataPtrPtr = WaterBodyComponentData.Find(WaterBodyComponent))
354     Объявляет — FSolverSafeWaterBodyData& SolverWaterBody = **WaterDataPtrPtr;
355     Вызывает SolverWaterBodies.Add(&SolverWaterBody)
359 Объявляет — int PontoonIndex = 0;
360 Перебор — for (FSphericalPontoon& Pontoon : Aux.Pontoons)
364   Объявляет — const Chaos::FRigidTransform3 CurrentTransform = TParticleUtilities::GetActorWorldTransform(Body);
365   Если (Pontoon.bUseCenterSocket)
367     Записывает в Pontoon.CenterLocation значение CurrentTransform.TransformPosition(Pontoon.SocketTransform.GetLocation()) + Pontoon.Offset
368     Записывает в Pontoon.SocketRotation значение CurrentTransform.TransformRotation(Pontoon.SocketTransform.GetRotation())
370   Иначе
372     Записывает в Pontoon.CenterLocation значение CurrentTransform.TransformPosition(Pontoon.RelativeLocation)
377   Вызывает Pontoon.SolverSplineInputKeys.Reset()
378   Перебор — for (const FSolverSafeWaterBodyData* WaterBody : SolverWaterBodies)
380     Если (WaterBody && WaterBody->WaterBodyType == EWaterBodyType::River)
382       Объявляет — float SplineInputKey;
389       Записывает в SplineInputKey значение WaterBody->WaterSpline.FindInputKeyClosestToWorldLocation(Pontoon.CenterLocation)
391       Вызывает Pontoon.SolverSplineInputKeys.Add(WaterBody, SplineInputKey)
396   Объявляет — const FVector PontoonBottom = Pontoon.CenterLocation - FVector(0, 0, Pontoon.Radius);
397   Объявляет — const float DefaultHeight = -100000.f;
399   Записывает в Pontoon.WaterHeight значение GetWaterHeight(SolverWaterBodies, PontoonBottom - FVector::UpVector * 100.f, Aux.SmoothedWorldTimeSeconds, Pontoon.SolverSplineInputKeys, DefaultHeight, Pontoon.SolverWaterBody, Pontoon.WaterDepth, Pontoon.WaterPlaneLocation, Pontoon.WaterPlaneNormal, Pontoon.WaterSurfacePosition, Pontoon.WaterVelocity, Pontoon.WaterBodyIndex)
401   Объявляет — const bool bPrevIsInWater = Pontoon.bIsInWater;
402   Объявляет — const float ImmersionDepth = Pontoon.WaterHeight - PontoonBottom.Z;
404   Если (ImmersionDepth >= 0.f)
406     Записывает в Pontoon.bIsInWater значение true
407     Записывает в Pontoon.ImmersionDepth значение ImmersionDepth
408     Операция — State.NumPontoonsInWater++
410   Иначе
412     Записывает в Pontoon.bIsInWater значение false
413     Записывает в Pontoon.ImmersionDepth значение 0.f
416   Вызывает ComputeBuoyancy(BuoyancyData, Pontoon, State.ForwardSpeedKmh, State.LinearVelocity.Z)
418   Если (Pontoon.bIsInWater && !bPrevIsInWater)
420     Вызывает Pontoon.SplineSegments.Reset()
423     Вызывает State.Events.Add(MakeTuple(Pontoon, EBuoyancyEvent::EnteredWaterBody))
425   Если (!Pontoon.bIsInWater && bPrevIsInWater)
427     Вызывает Pontoon.SplineSegments.Reset()
428     Вызывает State.Events.Add(MakeTuple(Pontoon, EBuoyancyEvent::ExitedWaterBody))
432   Операция — PontoonIndex++
434 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
435   Если (CVarWaterDebugBuoyancy.GetValueOnAnyThread())
437     Объявляет — const float NumPoints = CVarWaterBuoyancyDebugPoints.GetValueOnAnyThread();
438     Объявляет — const float Size = CVarWaterBuoyancyDebugSize.GetValueOnAnyThread();
439     Объявляет — const float StartOffset = NumPoints * 0.5f;
440     Объявляет — const float Scale = Size / NumPoints;
441     Объявляет — TMap<const FSolverSafeWaterBodyData*, float> DebugSplineKeyMap;
442     Вызывает Chaos::FDebugDrawQueue::GetInstance().SetEnabled(true)
443     Цикл — for (int i = 0; i < NumPoints; ++i)
445       Цикл — for (int j = 0; j < NumPoints; ++j)
447         Объявляет — FVector Location = TParticleUtilities::GetCoMWorldPosition(Body) + (FVector::RightVector * (i - StartOffset) * Scale) + (FVector::ForwardVector * (j - StartOffset) * Scale);
449         Объявляет — FSphericalPontoon DummyPontoon;
450         Перебор — for (const FSolverSafeWaterBodyData* WaterBody : SolverWaterBodies)
452           Если (WaterBody && WaterBody->WaterBodyType == EWaterBodyType::River)
454             Объявляет — float SplineInputKey;
461             Записывает в SplineInputKey значение WaterBody->WaterSpline.FindInputKeyClosestToWorldLocation(Location)
463             Вызывает DummyPontoon.SolverSplineInputKeys.Add(WaterBody, SplineInputKey)
468         Объявляет — const float WaterHeight = GetWaterHeight(SolverWaterBodies, Location - FVector::UpVector * 100.f, Aux.SmoothedWorldTimeSeconds, DummyPontoon.SolverSplineInputKeys, /*DefaultHeight*/-100000.f, DummyPontoon.SolverWaterBody, DummyPontoon.WaterDepth, DummyPontoon.WaterPlaneLocation, DummyPontoon.WaterPlaneNormal, DummyPontoon.WaterSurfacePosition, DummyPontoon.WaterVelocity, DummyPontoon.WaterBodyIndex);
469         Объявляет — const FVector DebugPoint(Location.X, Location.Y, WaterHeight);
470         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugPoint(DebugPoint, FColor::Green, false, -1.f, 0, 5.f)
474     Перебор — for (FSphericalPontoon& Pontoon : Aux.Pontoons)
476       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(Pontoon.CenterLocation, Pontoon.Radius, 16, Pontoon.bIsInWater ? FColor::Blue : FColor::Red, false, -1.f, 0, 1.f)
481 Записывает в State.bIsInWaterBody значение State.NumPontoonsInWater > 0
```

<a id="sym-355671"></a>

## FBuoyancyComponentSim::ApplyBuoyancy

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 485 · function

```
void FBuoyancyComponentSim::ApplyBuoyancy(TBody * Body,TAux & Aux,const TState & State)
```

AST · строки 485–496

```
488 Перебор — for (const FSphericalPontoon& Pontoon : Aux.Pontoons)
492   Вызывает AddForceAtPositionWorld(Body, Pontoon.LocalForce, Pontoon.CenterLocation)
```

<a id="sym-355672"></a>

## FBuoyancyComponentSim::UpdatePhysicsState

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 499 · function

```
void FBuoyancyComponentSim::UpdatePhysicsState(const TBody * Body,TState & State)
```

AST · строки 499–511

```
501 Записывает в State.LinearVelocity значение GetVelocity(Body)
502 Записывает в State.AngularVelocityRad значение GetAngularVelocity(Body)
503 Записывает в State.LinearSpeed значение State.LinearVelocity.Size()
504 Записывает в State.LinearSpeedKmh значение ToKmH(State.LinearSpeed)
505 Записывает в State.ForwardDir значение GetWorldTM(Body).GetUnitAxis(EAxis::X)
506 Записывает в State.RightDir значение GetWorldTM(Body).GetUnitAxis(EAxis::Y)
507 Записывает в State.UpDir значение GetWorldTM(Body).GetUnitAxis(EAxis::Z)
508 Записывает в State.ForwardSpeed значение FVector::DotProduct(State.ForwardDir, State.LinearVelocity)
509 Записывает в State.ForwardSpeedKmh значение ToKmH(State.ForwardSpeed)
510 Записывает в State.RightSpeed значение FVector::DotProduct(State.RightDir, State.LinearVelocity)
```

<a id="sym-355673"></a>

## FBuoyancyComponentSim::GetVelocity

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 514 · function

```
FVector FBuoyancyComponentSim::GetVelocity(const TBody * Body)
```

Возвращает результат Body->V без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает Body->V()
```

<a id="sym-355674"></a>

## FBuoyancyComponentSim::GetAngularVelocity

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 520 · function

```
FVector FBuoyancyComponentSim::GetAngularVelocity(const TBody * Body)
```

Возвращает результат Body->W без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает Body->W()
```

<a id="sym-355675"></a>

## FBuoyancyComponentSim::ToKmH

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 525 · function

```
float FBuoyancyComponentSim::ToKmH(float Speed)
```

AST · строки 525–528

```
527 Возвращает Speed * 0.036f
```

<a id="sym-355676"></a>

## FBuoyancyComponentSim::GetWorldTM

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 531 · function

```
FTransform FBuoyancyComponentSim::GetWorldTM(const TBody * Body)
```

Возвращает результат TParticleUtilities::GetActorWorldTransform с аргументами Body. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–535

```
534 Возвращает TParticleUtilities::GetActorWorldTransform(Body)
```

<a id="sym-355677"></a>

## FBuoyancyComponentSim::AddForce

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 538 · function

```
void FBuoyancyComponentSim::AddForce(TBody * Body,const FVector & Force)
```

AST · строки 538–544

```
540 Если (ensure(!Force.ContainsNaN()))
542   Вызывает Body->AddForce((Force * Body->M()))
```

<a id="sym-355678"></a>

## FBuoyancyComponentSim::AddForceAtPositionWorld

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 547 · function

```
void FBuoyancyComponentSim::AddForceAtPositionWorld(TBody * Body,const FVector & WorldForce,const FVector & WorldPosition)
```

AST · строки 547–556

```
549 Если (ensure(!WorldForce.ContainsNaN() && !WorldPosition.ContainsNaN()))
551   Объявляет — const Chaos::FVec3 WorldCOM = TParticleUtilities::GetCoMWorldPosition(Body);
552   Объявляет — const Chaos::FVec3 WorldTorque = Chaos::FVec3::CrossProduct(WorldPosition - WorldCOM, WorldForce);
553   Вызывает Body->AddForce(WorldForce)
554   Вызывает Body->AddTorque(WorldTorque)
```

<a id="sym-355679"></a>

## FBuoyancyComponentSim::AddTorque

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 559 · function

```
void FBuoyancyComponentSim::AddTorque(TBody * Body,const FVector & TorqueRadians)
```

AST · строки 559–565

```
561 Если (ensure(!TorqueRadians.ContainsNaN()))
563   Вызывает Body->AddTorque((TParticleUtilities::GetWorldInertia(Body) * TorqueRadians))
```

<a id="sym-355680"></a>

## FBuoyancyComponentSim::ApplyWaterForce

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 568 · function

```
void FBuoyancyComponentSim::ApplyWaterForce(TBody * Body,const FBuoyancyData & BuoyancyData,const TState & State,TAux & Aux,float DeltaSeconds)
```

AST · строки 568–578

```
570 Объявляет — FVector WaterForce = FVector::ZeroVector;
572 Если (State.RiverPontoonIndex != -1 && Aux.Pontoons.Num() > State.RiverPontoonIndex)
574   Записывает в WaterForce значение ComputeWaterForce(Aux.Pontoons[State.RiverPontoonIndex], BuoyancyData, State.LinearVelocity, DeltaSeconds)
577 Вызывает AddForce(Body, WaterForce)
```

<a id="sym-355681"></a>

## FBuoyancyComponentSim::ApplyLinearDrag

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 581 · function

```
void FBuoyancyComponentSim::ApplyLinearDrag(TBody * Body,const FBuoyancyData & BuoyancyData,const TState & State)
```

AST · строки 581–600

```
583 Если (State.bIsInWaterBody)
585   Объявляет — FVector DragForce = FVector::ZeroVector;
587   Объявляет — FVector PlaneVelocity = State.LinearVelocity;
588   Записывает в PlaneVelocity.Z значение 0
589   Объявляет — const FVector VelocityDir = PlaneVelocity.GetSafeNormal();
590   Объявляет — const float SpeedKmh = ToKmH(PlaneVelocity.Size());
591   Объявляет — const float ClampedSpeed = FMath::Clamp(SpeedKmh, -BuoyancyData.MaxDragSpeed, BuoyancyData.MaxDragSpeed);
593   Объявляет — const float Resistance = ClampedSpeed * BuoyancyData.DragCoefficient;
594   Обновляет DragForce операцией += с -Resistance * VelocityDir
596   Объявляет — const float Resistance2 = ClampedSpeed * ClampedSpeed * BuoyancyData.DragCoefficient2;
597   Обновляет DragForce операцией += с -Resistance2 * VelocityDir * FMath::Sign(SpeedKmh)
598   Вызывает AddForce(Body, DragForce)
```

<a id="sym-355682"></a>

## FBuoyancyComponentSim::ApplyAngularDrag

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyComponentSimulation.h, строка 603 · function

```
void FBuoyancyComponentSim::ApplyAngularDrag(TBody * Body,const FBuoyancyData & BuoyancyData,const TState & State)
```

AST · строки 603–610

```
605 Если (State.bIsInWaterBody)
607   Объявляет — const FVector DragTorque = -State.AngularVelocityRad * BuoyancyData.AngularDragCoefficient;
608   Вызывает AddTorque(Body, DragTorque)
```

<a id="sym-355683"></a>

## FBuoyancyManagerAsyncCallback::GetFNameForStatId

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 23 · prototype

```
FName FBuoyancyManagerAsyncCallback::GetFNameForStatId() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354586)

<a id="sym-355684"></a>

## FBuoyancyManagerAsyncCallback::CreateAsyncAux_External

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 25 · prototype

```
void FBuoyancyManagerAsyncCallback::CreateAsyncAux_External(Chaos::FUniqueIdx UniqueIndex,TUniquePtr<FBuoyancyComponentAsyncAux> && Aux)
```

[Разбор связанной реализации](symbols-0355.md#sym-354587)

<a id="sym-355685"></a>

## FBuoyancyManagerAsyncCallback::ClearAsyncAux_External

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 26 · prototype

```
void FBuoyancyManagerAsyncCallback::ClearAsyncAux_External(Chaos::FUniqueIdx UniqueIndex)
```

[Разбор связанной реализации](symbols-0355.md#sym-354589)

<a id="sym-355686"></a>

## FBuoyancyManagerAsyncCallback::OnPreSimulate_Internal

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 29 · prototype

```
void FBuoyancyManagerAsyncCallback::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-0355.md#sym-354591)

<a id="sym-355687"></a>

## ABuoyancyManager::Get

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 41 · prototype

```
UE_API ABuoyancyManager * ABuoyancyManager::Get(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0355.md#sym-354575)

<a id="sym-355688"></a>

## ABuoyancyManager::GetBuoyancyComponentManager

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 44 · prototype

```
UE_API bool ABuoyancyManager::GetBuoyancyComponentManager(const UObject * WorldContextObject,ABuoyancyManager * & Manager)
```

[Разбор связанной реализации](symbols-0355.md#sym-354579)

<a id="sym-355689"></a>

## ABuoyancyManager::OnCreatePhysics

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 46 · prototype

```
UE_API void ABuoyancyManager::OnCreatePhysics(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0355.md#sym-354576)

<a id="sym-355690"></a>

## ABuoyancyManager::OnDestroyPhysics

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 47 · prototype

```
UE_API void ABuoyancyManager::OnDestroyPhysics(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0355.md#sym-354577)

<a id="sym-355691"></a>

## ABuoyancyManager::ClearAsyncInputs

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 49 · prototype

```
UE_API void ABuoyancyManager::ClearAsyncInputs(UBuoyancyComponent * Component)
```

[Разбор связанной реализации](symbols-0355.md#sym-354578)

<a id="sym-355692"></a>

## ABuoyancyManager::Register

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 51 · prototype

```
UE_API void ABuoyancyManager::Register(UBuoyancyComponent * BuoyancyComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354580)

<a id="sym-355693"></a>

## ABuoyancyManager::Unregister

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 52 · prototype

```
UE_API void ABuoyancyManager::Unregister(UBuoyancyComponent * BuoyancyComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354581)

<a id="sym-355694"></a>

## ABuoyancyManager::Update

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 54 · prototype

```
UE_API void ABuoyancyManager::Update(FPhysScene * PhysScene,float DeltaTime)
```

[Разбор связанной реализации](symbols-0355.md#sym-354582)

<a id="sym-355695"></a>

## ABuoyancyManager::ShouldImport

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 58 · function

```
bool ABuoyancyManager::ShouldImport(FStringView ActorPropString,bool IsMovingLevel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-355696"></a>

## ABuoyancyManager::CanChangeIsSpatiallyLoadedFlag

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 60 · function

```
bool ABuoyancyManager::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-355697"></a>

## ABuoyancyManager::IsSelectable

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 62 · function

```
bool ABuoyancyManager::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-355698"></a>

## ABuoyancyManager::InitializeAsyncAux

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 65 · prototype

```
UE_API void ABuoyancyManager::InitializeAsyncAux(UBuoyancyComponent * Component)
```

[Разбор связанной реализации](symbols-0355.md#sym-354583)

<a id="sym-355699"></a>

## ABuoyancyManager::BeginPlay

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 66 · prototype

```
UE_API void ABuoyancyManager::BeginPlay()
```

[Разбор связанной реализации](symbols-0355.md#sym-354584)

<a id="sym-355700"></a>

## ABuoyancyManager::EndPlay

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyManager.h, строка 67 · prototype

```
UE_API void ABuoyancyManager::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0355.md#sym-354585)

<a id="sym-355701"></a>

## FSphericalPontoon::FSphericalPontoon

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 94 · function

```
FSphericalPontoon::FSphericalPontoon()
```

AST · строки 94–117

```
95 Инициализирует — : RelativeLocation(FVector::ZeroVector) , Radius(100.f) , LocalForce(FVector::ZeroVector) , CenterLocation(FVector::ZeroVector) , SocketRotation(FQuat::Identity) , Offset(FVector::ZeroVector) , PontoonCoefficient(1.f) , WaterHeight(-10000.f) , WaterDepth(0.f) , ImmersionDepth(0.f) , WaterPlaneLocation(FVector::ZeroVector) , WaterPlaneNormal(FVector::UpVector) , WaterSurfacePosition(FVector::ZeroVector) , WaterVelocity(FVector::ZeroVector) , WaterBodyIndex(0) , bIsInWater(false) , SocketTransform(FTransform::Identity) , bEnabled(true) , bUseCenterSocket(false) , CurrentWaterBodyComponent(nullptr) , SolverWaterBody(nullptr)
116 Пустое тело функции.
```

<a id="sym-355702"></a>

## FSphericalPontoon::CopyDataFromPT

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 119 · function

```
void FSphericalPontoon::CopyDataFromPT(const FSphericalPontoon & PTPontoon)
```

AST · строки 119–134

```
121 Записывает в LocalForce значение PTPontoon.LocalForce
122 Записывает в CenterLocation значение PTPontoon.CenterLocation
123 Записывает в SocketRotation значение PTPontoon.SocketRotation
124 Записывает в WaterHeight значение PTPontoon.WaterHeight
125 Записывает в bIsInWater значение PTPontoon.bIsInWater
126 Записывает в ImmersionDepth значение PTPontoon.ImmersionDepth
127 Записывает в WaterDepth значение PTPontoon.WaterDepth
128 Записывает в WaterPlaneLocation значение PTPontoon.WaterPlaneLocation
129 Записывает в WaterPlaneNormal значение PTPontoon.WaterPlaneNormal
130 Записывает в WaterSurfacePosition значение PTPontoon.WaterSurfacePosition
131 Записывает в WaterVelocity значение PTPontoon.WaterVelocity
132 Записывает в WaterBodyIndex значение PTPontoon.WaterBodyIndex
133 Записывает в CurrentWaterBodyComponent значение PTPontoon.CurrentWaterBodyComponent
```

<a id="sym-355703"></a>

## FSphericalPontoon::Serialize

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 148 · function

```
void FSphericalPontoon::Serialize(FArchive & Ar)
```

AST · строки 148–174

```
150 Операция — Ar << CenterSocket
151 Операция — Ar << RelativeLocation
152 Операция — Ar << Radius
153 Операция — Ar << LocalForce
154 Операция — Ar << CenterLocation
155 Операция — Ar << SocketRotation
156 Операция — Ar << Offset
157 Операция — Ar << PontoonCoefficient
158 Операция — Ar << WaterHeight
159 Операция — Ar << WaterDepth
160 Операция — Ar << ImmersionDepth
161 Операция — Ar << WaterPlaneLocation
162 Операция — Ar << WaterPlaneNormal
163 Операция — Ar << WaterSurfacePosition
164 Операция — Ar << WaterVelocity
165 Операция — Ar << WaterBodyIndex
166 Операция — Ar << bIsInWater
167 Операция — Ar << SocketTransform
168 Объявляет — uint8 Enabled = bEnabled;
169 Объявляет — uint8 UseCenterSocket = bUseCenterSocket;
170 Операция — Ar << Enabled
171 Операция — Ar << UseCenterSocket
172 Записывает в bEnabled значение Enabled
173 Записывает в bUseCenterSocket значение UseCenterSocket
```

<a id="sym-355704"></a>

## FBuoyancyData::FBuoyancyData

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 297 · function

```
FBuoyancyData::FBuoyancyData()
```

AST · строки 297–312

```
298 Инициализирует — : BuoyancyCoefficient(0.1f) , BuoyancyDamp(1000.f) , BuoyancyDamp2(1.f) , BuoyancyRampMinVelocity(20.f) , BuoyancyRampMaxVelocity(50.f) , BuoyancyRampMax(1.f) , MaxBuoyantForce(5000000.f) , WaterShorePushFactor(0.3f) , RiverTraversalPathWidth(300.0f) , MaxShorePushForce(300.0f) , WaterVelocityStrength(0.01f) , MaxWaterForce(10000.f) , DownstreamAxisOfRotation(FVector::ZeroVector)
311 Пустое тело функции.
```

<a id="sym-355705"></a>

## FBuoyancyData::Serialize

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 314 · function

```
void FBuoyancyData::Serialize(FArchive & Ar)
```

AST · строки 314–352

```
316 Объявляет — int32 NumPontoons = Pontoons.Num();
317 Операция — Ar << NumPontoons
318 Если (Ar.IsLoading())
320   Вызывает Pontoons.SetNum(NumPontoons)
322 Цикл — for (int32 Index = 0; Index < NumPontoons; ++Index)
324   Вызывает Pontoons[Index].Serialize(Ar)
326 Операция — Ar << RiverPontoonIndex
327 Операция — Ar << BuoyancyCoefficient
328 Операция — Ar << BuoyancyDamp
329 Операция — Ar << BuoyancyDamp2
330 Операция — Ar << BuoyancyRampMinVelocity
331 Операция — Ar << BuoyancyRampMaxVelocity
332 Операция — Ar << BuoyancyRampMax
333 Операция — Ar << MaxBuoyantForce
334 Операция — Ar << bApplyDragForcesInWater
335 Операция — Ar << DragCoefficient
336 Операция — Ar << DragCoefficient2
337 Операция — Ar << AngularDragCoefficient
338 Операция — Ar << MaxDragSpeed
339 Операция — Ar << bApplyRiverForces
340 Операция — Ar << WaterShorePushFactor
341 Операция — Ar << WaterVelocityStrength
342 Операция — Ar << MaxWaterForce
343 Операция — Ar << bAlwaysAllowLateralPush
344 Операция — Ar << bAllowCurrentWhenMovingFastUpstream
345 Операция — Ar << RiverTraversalPathWidth
346 Операция — Ar << bApplyDownstreamAngularRotation
347 Операция — Ar << DownstreamAxisOfRotation
348 Операция — Ar << DownstreamRotationStrength
349 Операция — Ar << DownstreamRotationStiffness
350 Операция — Ar << DownstreamRotationAngularDamping
351 Операция — Ar << DownstreamMaxAcceleration
```

<a id="sym-355706"></a>

## FBuoyancyAuxData::FBuoyancyAuxData

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 374 · function

```
FBuoyancyAuxData::FBuoyancyAuxData()
```

AST · строки 374–376

```
375 Инициализирует — : SmoothedWorldTimeSeconds(0.f)
376 Пустое тело функции.
```

<a id="sym-355707"></a>

## FBuoyancyComponentAsyncAux::FBuoyancyComponentAsyncAux

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 388 · prototype

```
FBuoyancyComponentAsyncAux::FBuoyancyComponentAsyncAux()
```

Явное объявление · строки 388–388

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-355708"></a>

## FBuoyancyComponentAsyncAux::~FBuoyancyComponentAsyncAux

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 389 · prototype

```
FBuoyancyComponentAsyncAux::~FBuoyancyComponentAsyncAux()
```

Явное объявление · строки 389–389

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-355709"></a>

## FBuoyancyComponentAsyncInput::PreSimulate

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 399 · prototype

```
TUniquePtr<struct FBuoyancyComponentAsyncOutput> FBuoyancyComponentAsyncInput::PreSimulate(UWorld * World,const float DeltaSeconds,const float TotalSeconds,FBuoyancyComponentAsyncAux * Aux,const TMap<UWaterBodyComponent *,TUniquePtr<FSolverSafeWaterBodyData>> & WaterBodyComponentData) const
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-355710"></a>

## FBuoyancyComponentAsyncInput::FBuoyancyComponentAsyncInput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 401 · function

```
FBuoyancyComponentAsyncInput::FBuoyancyComponentAsyncInput(EAsyncBuoyancyComponentDataType InType=EAsyncBuoyancyComponentDataType::AsyncBuoyancyInvalid)
```

AST · строки 401–406

```
402 Инициализирует — : Type(InType) , BuoyancyComponent(nullptr)
405 Записывает в Proxy значение nullptr
```

<a id="sym-355711"></a>

## FBuoyancyComponentAsyncInput::~FBuoyancyComponentAsyncInput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 408 · prototype

```
FBuoyancyComponentAsyncInput::~FBuoyancyComponentAsyncInput()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-355712"></a>

## FBuoyancyManagerAsyncInput::Reset

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 418 · function

```
void FBuoyancyManagerAsyncInput::Reset()
```

AST · строки 418–423

```
420 Вызывает Inputs.Reset()
421 Вызывает World.Reset()
422 Вызывает WaterBodyComponentToSolverData.Reset()
```

<a id="sym-355713"></a>

## FBuoyancyComponentAsyncOutput::FBuoyancyComponentAsyncOutput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 431 · function

```
FBuoyancyComponentAsyncOutput::FBuoyancyComponentAsyncOutput(EAsyncBuoyancyComponentDataType InType=EAsyncBuoyancyComponentDataType::AsyncBuoyancyInvalid)
```

AST · строки 431–434

```
432 Инициализирует — : Type(InType) , bValid(false)
434 Пустое тело функции.
```

<a id="sym-355714"></a>

## FBuoyancyComponentAsyncOutput::~FBuoyancyComponentAsyncOutput

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 436 · prototype

```
FBuoyancyComponentAsyncOutput::~FBuoyancyComponentAsyncOutput()
```

Явное объявление · строки 436–436

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-355715"></a>

## FBuoyancyManagerAsyncOutput::Reset

Plugins/Experimental/Water/Source/Runtime/Public/BuoyancyTypes.h, строка 444 · function

```
void FBuoyancyManagerAsyncOutput::Reset()
```

Передаёт управление Outputs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 444–447

```
446 Вызывает Outputs.Reset()
```

<a id="sym-355716"></a>

## UEnvQueryTest_InsideWaterBody::RunTest

Plugins/Experimental/Water/Source/Runtime/Public/EnvQueryTest_InsideWaterBody.h, строка 25 · prototype

```
void UEnvQueryTest_InsideWaterBody::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354593)

<a id="sym-355717"></a>

## UEnvQueryTest_InsideWaterBody::GetDescriptionDetails

Plugins/Experimental/Water/Source/Runtime/Public/EnvQueryTest_InsideWaterBody.h, строка 27 · prototype

```
FText UEnvQueryTest_InsideWaterBody::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354595)

<a id="sym-355718"></a>

## UGerstnerWaterWaveSubsystem::UGerstnerWaterWaveSubsystem

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaveSubsystem.h, строка 19 · prototype

```
UGerstnerWaterWaveSubsystem::UGerstnerWaterWaveSubsystem()
```

[Разбор связанной реализации](symbols-0355.md#sym-354596)

<a id="sym-355719"></a>

## UGerstnerWaterWaveSubsystem::Initialize

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaveSubsystem.h, строка 22 · prototype

```
void UGerstnerWaterWaveSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0355.md#sym-354597)

Комментарий исходника

```
UEngineSubsystem implementation
```

<a id="sym-355720"></a>

## UGerstnerWaterWaveSubsystem::Deinitialize

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaveSubsystem.h, строка 23 · prototype

```
void UGerstnerWaterWaveSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0355.md#sym-354598)

<a id="sym-355721"></a>

## UGerstnerWaterWaveSubsystem::Register

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaveSubsystem.h, строка 25 · prototype

```
void UGerstnerWaterWaveSubsystem::Register(FWaterViewExtension * ViewExtension)
```

[Разбор связанной реализации](symbols-0355.md#sym-354599)

<a id="sym-355722"></a>

## UGerstnerWaterWaveSubsystem::Unregister

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaveSubsystem.h, строка 26 · prototype

```
void UGerstnerWaterWaveSubsystem::Unregister(FWaterViewExtension * ViewExtension)
```

[Разбор связанной реализации](symbols-0355.md#sym-354600)

<a id="sym-355723"></a>

## UGerstnerWaterWaveSubsystem::RebuildGPUData

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaveSubsystem.h, строка 28 · function

```
void UGerstnerWaterWaveSubsystem::RebuildGPUData()
```

Выполняет присваивание bRebuildGPUData из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bRebuildGPUData значение true
```

<a id="sym-355724"></a>

## UGerstnerWaterWaveSubsystem::GetResourceSizeEx

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaveSubsystem.h, строка 31 · prototype

```
void UGerstnerWaterWaveSubsystem::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0355.md#sym-354601)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-355725"></a>

## UGerstnerWaterWaveSubsystem::BeginFrameCallback

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaveSubsystem.h, строка 35 · prototype

```
void UGerstnerWaterWaveSubsystem::BeginFrameCallback()
```

[Разбор связанной реализации](symbols-0355.md#sym-354602)

<a id="sym-355726"></a>

## FGerstnerWave::Recompute

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 16 · prototype

```
void FGerstnerWave::Recompute()
```

[Разбор связанной реализации](symbols-0355.md#sym-354603)

Комментарий исходника

```
Manually call Recompute to recompute FGerstnerWave's internals after one of its properties has changed :
```

<a id="sym-355727"></a>

## UGerstnerWaterWaveGeneratorBase::GenerateGerstnerWaves

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 87 · prototype

```
void UGerstnerWaterWaveGeneratorBase::GenerateGerstnerWaves(TArray<FGerstnerWave> & OutWaves) const
```

Явное объявление · строки 87–87

```
87 Событие UGerstnerWaterWaveGeneratorBase::GenerateGerstnerWaves допускает переопределение в Blueprint. Нативная точка реализации — GenerateGerstnerWaves_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0356.md#sym-355728)

<a id="sym-355728"></a>

## UGerstnerWaterWaveGeneratorBase::GenerateGerstnerWaves_Implementation

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 89 · function

```
void UGerstnerWaterWaveGeneratorBase::GenerateGerstnerWaves_Implementation(TArray<FGerstnerWave> & OutWaves) const
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-355729"></a>

## UGerstnerWaterWaveGeneratorSimple::GenerateGerstnerWaves_Implementation

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 101 · prototype

```
void UGerstnerWaterWaveGeneratorSimple::GenerateGerstnerWaves_Implementation(TArray<FGerstnerWave> & OutWaves) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354612)

<a id="sym-355730"></a>

## UGerstnerWaterWaveGeneratorSpectrum::GenerateGerstnerWaves_Implementation

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 156 · prototype

```
void UGerstnerWaterWaveGeneratorSpectrum::GenerateGerstnerWaves_Implementation(TArray<FGerstnerWave> & OutWaves) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354613)

<a id="sym-355731"></a>

## UGerstnerWaterWaves::UGerstnerWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 177 · prototype

```
UGerstnerWaterWaves::UGerstnerWaterWaves()
```

[Разбор связанной реализации](symbols-0355.md#sym-354604)

<a id="sym-355732"></a>

## UGerstnerWaterWaves::GetMaxWaveHeight

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 180 · function

```
float UGerstnerWaterWaves::GetMaxWaveHeight() const
```

AST · строки 180–180

```
180 Возвращает MaxWaveHeight
```

<a id="sym-355733"></a>

## UGerstnerWaterWaves::GetWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 183 · prototype

```
float UGerstnerWaterWaves::GetWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime,FVector & OutNormal) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354608)

Комментарий исходника

```
Computes the raw wave perturbation of the water height/normal
```

<a id="sym-355734"></a>

## UGerstnerWaterWaves::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 186 · prototype

```
float UGerstnerWaterWaves::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354609)

Комментарий исходника

```
Computes the raw wave perturbation of the water height only (simple version : faster computation)
```

<a id="sym-355735"></a>

## UGerstnerWaterWaves::GetWaveAttenuationFactor

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 190 · prototype

```
float UGerstnerWaterWaves::GetWaveAttenuationFactor(const FVector & InPosition,float InWaterDepth,float InTargetWaveMaskDepth) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354610)

Комментарий исходника

```
Computes the attenuation factor to apply to the raw wave perturbation. Attenuates : normal/wave height/max wave height. 
Should match the GPU version (ComputeWaveDepthAttenuationFactor)
```

<a id="sym-355736"></a>

## UGerstnerWaterWaves::GetGerstnerWaves

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 203 · function

```
const TArray<FGerstnerWave> & UGerstnerWaterWaves::GetGerstnerWaves() const
```

Границы Ctags · строки 203–203

```
203 Возвращает GerstnerWaves
```

<a id="sym-355737"></a>

## UGerstnerWaterWaves::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 205 · prototype

```
void UGerstnerWaterWaves::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0355.md#sym-354605)

<a id="sym-355738"></a>

## UGerstnerWaterWaves::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 207 · prototype

```
void UGerstnerWaterWaves::PostEditUndo()
```

[Разбор связанной реализации](symbols-0355.md#sym-354606)

<a id="sym-355739"></a>

## UGerstnerWaterWaves::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 208 · prototype

```
void UGerstnerWaterWaves::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354607)

<a id="sym-355740"></a>

## UGerstnerWaterWaves::RecomputeWaves

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaterWaves.h, строка 212 · prototype

```
void UGerstnerWaterWaves::RecomputeWaves(bool bAllowBPScript)
```

[Разбор связанной реализации](symbols-0355.md#sym-354611)

Комментарий исходника

```
Call RecomputeWaves whenever wave data changes, so that all cached data can be recomputed (do not call OnPostLoad... can call BP script internally)
```

<a id="sym-355741"></a>

## GerstnerWaveEvaluation::GetWaveOffsetAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaveEvaluation.h, строка 21 · prototype

```
FVector GerstnerWaveEvaluation::GetWaveOffsetAtPosition(const FGerstnerWave & InWaveParams,const FVector & InPosition,float InTime,FVector & OutNormal,float & OutOffset1D,bool bBlendLWCTiles=false)
```

[Разбор связанной реализации](symbols-0355.md#sym-354615)

Комментарий исходника

```
Per-wave offset (XYZ displacement + normal contribution + 1D horizontal offset).
```

<a id="sym-355742"></a>

## GerstnerWaveEvaluation::GetSimpleWaveOffsetAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaveEvaluation.h, строка 26 · prototype

```
float GerstnerWaveEvaluation::GetSimpleWaveOffsetAtPosition(const FGerstnerWave & InWaveParams,const FVector & InPosition,float InTime,bool bBlendLWCTiles=false)
```

[Разбор связанной реализации](symbols-0355.md#sym-354616)

Комментарий исходника

```
Per-wave simple offset (height only, no normal).
```

<a id="sym-355743"></a>

## GerstnerWaveEvaluation::GetWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaveEvaluation.h, строка 30 · prototype

```
float GerstnerWaveEvaluation::GetWaveHeightAtPosition(TArrayView<const FGerstnerWave> WaveParams,const FVector & InPosition,float InTime,FVector & OutNormal,bool bBlendLWCTiles=false)
```

[Разбор связанной реализации](symbols-0355.md#sym-354617)

Комментарий исходника

```
Aggregate wave height over array (steepness two-sample lerp for Q != 0).
```

<a id="sym-355744"></a>

## GerstnerWaveEvaluation::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaveEvaluation.h, строка 34 · prototype

```
float GerstnerWaveEvaluation::GetSimpleWaveHeightAtPosition(TArrayView<const FGerstnerWave> WaveParams,const FVector & InPosition,float InTime,bool bBlendLWCTiles=false)
```

[Разбор связанной реализации](symbols-0355.md#sym-354618)

Комментарий исходника

```
Aggregate simple wave height over array (height only).
```

<a id="sym-355745"></a>

## GerstnerWaveEvaluation::GetWaveAttenuationFactor

Plugins/Experimental/Water/Source/Runtime/Public/GerstnerWaveEvaluation.h, строка 38 · prototype

```
float GerstnerWaveEvaluation::GetWaveAttenuationFactor(float InWaterDepth,float InTargetWaveMaskDepth)
```

[Разбор связанной реализации](symbols-0355.md#sym-354619)

Комментарий исходника

```
Pure attenuation formula (shore dampening).
```

<a id="sym-355746"></a>

## ULakeCollisionComponent::UpdateCollision

Plugins/Experimental/Water/Source/Runtime/Public/LakeCollisionComponent.h, строка 17 · prototype

```
UE_API void ULakeCollisionComponent::UpdateCollision(FVector InBoxExtent,bool bSplinePointsChanged)
```

[Разбор связанной реализации](symbols-0355.md#sym-354621)

<a id="sym-355747"></a>

## ULakeCollisionComponent::IsZeroExtent

Plugins/Experimental/Water/Source/Runtime/Public/LakeCollisionComponent.h, строка 19 · function

```
bool ULakeCollisionComponent::IsZeroExtent() const
```

Возвращает результат BoxExtent.IsZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает BoxExtent.IsZero()
```

<a id="sym-355748"></a>

## ULakeCollisionComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Public/LakeCollisionComponent.h, строка 20 · prototype

```
UE_API FBoxSphereBounds ULakeCollisionComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354629)

<a id="sym-355749"></a>

## ULakeCollisionComponent::GetBodySetup

Plugins/Experimental/Water/Source/Runtime/Public/LakeCollisionComponent.h, строка 21 · prototype

```
UE_API UBodySetup * ULakeCollisionComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0355.md#sym-354639)

<a id="sym-355750"></a>

## ULakeCollisionComponent::CreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Public/LakeCollisionComponent.h, строка 25 · prototype

```
UE_API FPrimitiveSceneProxy * ULakeCollisionComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0355.md#sym-354622)

Комментарий исходника

```
The scene proxy is only for debug purposes :
```

<a id="sym-355751"></a>

## ULakeCollisionComponent::DoCustomNavigableGeometryExport

Plugins/Experimental/Water/Source/Runtime/Public/LakeCollisionComponent.h, строка 31 · prototype

```
UE_API bool ULakeCollisionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354640)

Комментарий исходника

```
Collects custom navigable geometry of component.
  Substract the MaxWaveHeight to the Lake collision so nav mesh geometry is exported a ground level
@return true if regular navigable geometry exporting should be run as well
```

<a id="sym-355752"></a>

## ULakeCollisionComponent::UpdateBodySetup

Plugins/Experimental/Water/Source/Runtime/Public/LakeCollisionComponent.h, строка 34 · prototype

```
UE_API void ULakeCollisionComponent::UpdateBodySetup()
```

[Разбор связанной реализации](symbols-0355.md#sym-354637)

<a id="sym-355753"></a>

## ULakeCollisionComponent::CreateLakeBodySetupIfNeeded

Plugins/Experimental/Water/Source/Runtime/Public/LakeCollisionComponent.h, строка 35 · prototype

```
UE_API void ULakeCollisionComponent::CreateLakeBodySetupIfNeeded()
```

[Разбор связанной реализации](symbols-0355.md#sym-354630)

<a id="sym-355754"></a>

## UNiagaraDataInterfaceWater::PostInitProperties

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 17 · prototype

```
UE_API void UNiagaraDataInterfaceWater::PostInitProperties()
```

[Разбор связанной реализации](symbols-0355.md#sym-354644)

<a id="sym-355755"></a>

## UNiagaraDataInterfaceWater::CanBeInCluster

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 18 · function

```
bool UNiagaraDataInterfaceWater::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-355756"></a>

## UNiagaraDataInterfaceWater::GetVMExternalFunction

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 21 · prototype

```
UE_API void UNiagaraDataInterfaceWater::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0355.md#sym-354648)

Комментарий исходника

```
UNiagaraDataInterface interface
```

<a id="sym-355757"></a>

## UNiagaraDataInterfaceWater::Equals

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 22 · prototype

```
UE_API bool UNiagaraDataInterfaceWater::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354649)

<a id="sym-355758"></a>

## UNiagaraDataInterfaceWater::CopyToInternal

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 23 · prototype

```
UE_API bool UNiagaraDataInterfaceWater::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354650)

<a id="sym-355759"></a>

## UNiagaraDataInterfaceWater::PerInstanceDataSize

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 25 · prototype

```
UE_API int32 UNiagaraDataInterfaceWater::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354651)

<a id="sym-355760"></a>

## UNiagaraDataInterfaceWater::InitPerInstanceData

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 26 · prototype

```
UE_API bool UNiagaraDataInterfaceWater::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0355.md#sym-354652)

<a id="sym-355761"></a>

## UNiagaraDataInterfaceWater::DestroyPerInstanceData

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 27 · prototype

```
UE_API void UNiagaraDataInterfaceWater::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0355.md#sym-354653)

<a id="sym-355762"></a>

## UNiagaraDataInterfaceWater::PerInstanceTick

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 28 · prototype

```
UE_API bool UNiagaraDataInterfaceWater::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0355.md#sym-354654)

<a id="sym-355763"></a>

## UNiagaraDataInterfaceWater::HasPreSimulateTick

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 29 · function

```
bool UNiagaraDataInterfaceWater::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-355764"></a>

## UNiagaraDataInterfaceWater::CanExecuteOnTarget

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 30 · function

```
bool UNiagaraDataInterfaceWater::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::CPUSim.

AST · строки 30–30

```
30 Возвращает Target == ENiagaraSimTarget::CPUSim
```

<a id="sym-355765"></a>

## UNiagaraDataInterfaceWater::UpgradeFunctionCall

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 33 · prototype

```
UE_API bool UNiagaraDataInterfaceWater::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0355.md#sym-354655)

<a id="sym-355766"></a>

## UNiagaraDataInterfaceWater::DrawDebugHud

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 37 · prototype

```
UE_API void UNiagaraDataInterfaceWater::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354656)

<a id="sym-355767"></a>

## UNiagaraDataInterfaceWater::GetWaterDataAtPoint

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 40 · prototype

```
UE_API void UNiagaraDataInterfaceWater::GetWaterDataAtPoint(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0355.md#sym-354657)

<a id="sym-355768"></a>

## UNiagaraDataInterfaceWater::GetWaveParamLookupTableOffset

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 42 · prototype

```
UE_API void UNiagaraDataInterfaceWater::GetWaveParamLookupTableOffset(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0355.md#sym-354658)

<a id="sym-355769"></a>

## UNiagaraDataInterfaceWater::SetWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 45 · prototype

```
UE_API void UNiagaraDataInterfaceWater::SetWaterBodyComponent(UWaterBodyComponent * InWaterBodyComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354659)

Комментарий исходника

```
Sets the current water body to be used by this data interface
```

<a id="sym-355770"></a>

## UNiagaraDataInterfaceWater::GetFunctionsInternal

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraDataInterfaceWater.h, строка 49 · prototype

```
UE_API void UNiagaraDataInterfaceWater::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354645)

<a id="sym-355771"></a>

## UNiagaraWaterFunctionLibrary::SetWaterBody

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraWaterFunctionLibrary.h, строка 20 · function

```
void UNiagaraWaterFunctionLibrary::SetWaterBody(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,AWaterBody * WaterBody)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-355772"></a>

## UNiagaraWaterFunctionLibrary::SetWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/NiagaraWaterFunctionLibrary.h, строка 24 · prototype

```
void UNiagaraWaterFunctionLibrary::SetWaterBodyComponent(UNiagaraComponent * NiagaraSystem,const FString & OverrideName,UWaterBodyComponent * WaterBodyComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354660)

Комментарий исходника

```
Sets the water body component on the Niagra water data interface on a Niagara particle system
```

<a id="sym-355773"></a>

## UOceanCollisionComponent::InitializeFromConvexElements

Plugins/Experimental/Water/Source/Runtime/Public/OceanCollisionComponent.h, строка 20 · prototype

```
UE_API void UOceanCollisionComponent::InitializeFromConvexElements(const TArray<FKConvexElem> & ConvexElements)
```

[Разбор связанной реализации](symbols-0355.md#sym-354662)

<a id="sym-355774"></a>

## UOceanCollisionComponent::IsZeroExtent

Plugins/Experimental/Water/Source/Runtime/Public/OceanCollisionComponent.h, строка 22 · function

```
bool UOceanCollisionComponent::IsZeroExtent() const
```

AST · строки 22–22

```
22 Возвращает BoundingBox.GetExtent().IsZero()
```

<a id="sym-355775"></a>

## UOceanCollisionComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Public/OceanCollisionComponent.h, строка 23 · prototype

```
UE_API FBoxSphereBounds UOceanCollisionComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354663)

<a id="sym-355776"></a>

## UOceanCollisionComponent::GetBodySetup

Plugins/Experimental/Water/Source/Runtime/Public/OceanCollisionComponent.h, строка 24 · prototype

```
UE_API UBodySetup * UOceanCollisionComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0355.md#sym-354666)

<a id="sym-355777"></a>

## UOceanCollisionComponent::CreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Public/OceanCollisionComponent.h, строка 28 · prototype

```
UE_API FPrimitiveSceneProxy * UOceanCollisionComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0355.md#sym-354667)

Комментарий исходника

```
The scene proxy is only for debug purposes :
```

<a id="sym-355778"></a>

## UOceanCollisionComponent::DoCustomNavigableGeometryExport

Plugins/Experimental/Water/Source/Runtime/Public/OceanCollisionComponent.h, строка 34 · prototype

```
UE_API bool UOceanCollisionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354674)

Комментарий исходника

```
Collects custom navigable geometry of component.
  Substract the MaxWaveHeight to the Ocean collision so nav mesh geometry is exported a ground level
@return true if regular navigable geometry exporting should be run as well
```

<a id="sym-355779"></a>

## UOceanCollisionComponent::UpdateBodySetup

Plugins/Experimental/Water/Source/Runtime/Public/OceanCollisionComponent.h, строка 37 · prototype

```
UE_API void UOceanCollisionComponent::UpdateBodySetup(const TArray<FKConvexElem> & ConvexElements)
```

[Разбор связанной реализации](symbols-0355.md#sym-354665)

<a id="sym-355780"></a>

## UOceanCollisionComponent::CreateOceanBodySetupIfNeeded

Plugins/Experimental/Water/Source/Runtime/Public/OceanCollisionComponent.h, строка 38 · prototype

```
UE_API void UOceanCollisionComponent::CreateOceanBodySetupIfNeeded()
```

[Разбор связанной реализации](symbols-0355.md#sym-354664)

<a id="sym-355781"></a>

## UOceanBoxCollisionComponent::DoCustomNavigableGeometryExport

Plugins/Experimental/Water/Source/Runtime/Public/OceanCollisionComponent.h, строка 53 · prototype

```
UE_API bool UOceanBoxCollisionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354676)

<a id="sym-355782"></a>

## AWaterBody::AffectsLandscape

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 53 · function

```
bool AWaterBody::AffectsLandscape() const
```

Возвращает результат WaterBodyComponent->AffectsLandscape без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает WaterBodyComponent->AffectsLandscape()
```

<a id="sym-355783"></a>

## AWaterBody::AffectsWaterMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 54 · function

```
bool AWaterBody::AffectsWaterMesh() const
```

Возвращает результат WaterBodyComponent->AffectsWaterMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает WaterBodyComponent->AffectsWaterMesh()
```

<a id="sym-355784"></a>

## AWaterBody::CanEverAffectWaterMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 55 · function

```
bool AWaterBody::CanEverAffectWaterMesh() const
```

Возвращает результат WaterBodyComponent->CanEverAffectWaterMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает WaterBodyComponent->CanEverAffectWaterMesh()
```

<a id="sym-355785"></a>

## AWaterBody::CanEverAffectWaterInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 56 · function

```
bool AWaterBody::CanEverAffectWaterInfo() const
```

Возвращает результат WaterBodyComponent->CanEverAffectWaterInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает WaterBodyComponent->CanEverAffectWaterInfo()
```

<a id="sym-355786"></a>

## AWaterBody::GetWaterCurveSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 59 · function

```
const FWaterCurveSettings & AWaterBody::GetWaterCurveSettings() const
```

Возвращает результат WaterBodyComponent->GetWaterCurveSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–59

```
59 Возвращает WaterBodyComponent->GetWaterCurveSettings()
```

<a id="sym-355787"></a>

## AWaterBody::GetWaterHeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 60 · function

```
const FWaterBodyHeightmapSettings & AWaterBody::GetWaterHeightmapSettings() const
```

Возвращает результат WaterBodyComponent->GetWaterHeightmapSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–60

```
60 Возвращает WaterBodyComponent->GetWaterHeightmapSettings()
```

<a id="sym-355788"></a>

## AWaterBody::GetLayerWeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 61 · function

```
const TMap<FName,FWaterBodyWeightmapSettings> & AWaterBody::GetLayerWeightmapSettings() const
```

Возвращает результат WaterBodyComponent->GetLayerWeightmapSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–61

```
61 Возвращает WaterBodyComponent->GetLayerWeightmapSettings()
```

<a id="sym-355789"></a>

## AWaterBody::GetBrushRenderTargetFormat

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 62 · function

```
ETextureRenderTargetFormat AWaterBody::GetBrushRenderTargetFormat() const
```

Возвращает результат WaterBodyComponent->GetBrushRenderTargetFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает WaterBodyComponent->GetBrushRenderTargetFormat()
```

<a id="sym-355790"></a>

## AWaterBody::GetBrushRenderDependencies

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 63 · function

```
void AWaterBody::GetBrushRenderDependencies(TSet<UObject * > & OutDependencies) const
```

Возвращает результат WaterBodyComponent->GetBrushRenderDependencies с аргументами OutDependencies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает WaterBodyComponent->GetBrushRenderDependencies(OutDependencies)
```

<a id="sym-355791"></a>

## AWaterBody::GetBrushRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 64 · function

```
TArray<UPrimitiveComponent * > AWaterBody::GetBrushRenderableComponents() const
```

Возвращает результат WaterBodyComponent->GetBrushRenderableComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает WaterBodyComponent->GetBrushRenderableComponents()
```

<a id="sym-355792"></a>

## AWaterBody::NotifyActorBeginOverlap

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 69 · prototype

```
UE_API void AWaterBody::NotifyActorBeginOverlap(AActor * OtherActor)
```

[Разбор связанной реализации](symbols-0355.md#sym-354679)

Комментарий исходника

```
Actor Interface
```

<a id="sym-355793"></a>

## AWaterBody::NotifyActorEndOverlap

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 70 · prototype

```
UE_API void AWaterBody::NotifyActorEndOverlap(AActor * OtherActor)
```

[Разбор связанной реализации](symbols-0355.md#sym-354680)

<a id="sym-355794"></a>

## AWaterBody::PreRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 71 · prototype

```
UE_API void AWaterBody::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354678)

<a id="sym-355795"></a>

## AWaterBody::UnregisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 72 · prototype

```
UE_API void AWaterBody::UnregisterAllComponents(bool bForReregister=false)
```

[Разбор связанной реализации](symbols-0355.md#sym-354706)

<a id="sym-355796"></a>

## AWaterBody::PreInitializeComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 73 · prototype

```
UE_API void AWaterBody::PreInitializeComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354681)

<a id="sym-355797"></a>

## AWaterBody::PostInitProperties

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 74 · prototype

```
UE_API void AWaterBody::PostInitProperties()
```

[Разбор связанной реализации](symbols-0355.md#sym-354694)

<a id="sym-355798"></a>

## AWaterBody::Serialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 75 · prototype

```
UE_API void AWaterBody::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0355.md#sym-354695)

<a id="sym-355799"></a>

## AWaterBody::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 76 · prototype

```
UE_API void AWaterBody::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354696)

<a id="sym-355800"></a>

## AWaterBody::PostRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 77 · prototype

```
UE_API void AWaterBody::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354697)

<a id="sym-355801"></a>

## AWaterBody::IsHLODRelevant

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 78 · prototype

```
UE_API bool AWaterBody::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354698)

<a id="sym-355802"></a>

## AWaterBody::IsComponentRelevantForNavigation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 79 · prototype

```
UE_API bool AWaterBody::IsComponentRelevantForNavigation(UActorComponent * Component) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354699)

<a id="sym-355803"></a>

## AWaterBody::SetActorHiddenInGame

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 82 · prototype

```
UE_API void AWaterBody::SetActorHiddenInGame(bool bNewHidden)
```

[Разбор связанной реализации](symbols-0355.md#sym-354701)

<a id="sym-355804"></a>

## AWaterBody::SetIsTemporarilyHiddenInEditor

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 83 · prototype

```
UE_API void AWaterBody::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

[Разбор связанной реализации](symbols-0355.md#sym-354702)

<a id="sym-355805"></a>

## AWaterBody::SetIsHiddenEdLayer

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 84 · prototype

```
UE_API bool AWaterBody::SetIsHiddenEdLayer(bool bIsHiddenEdLayer)
```

[Разбор связанной реализации](symbols-0355.md#sym-354703)

<a id="sym-355806"></a>

## AWaterBody::GetActorDescProperties

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 85 · prototype

```
UE_API void AWaterBody::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354704)

<a id="sym-355807"></a>

## AWaterBody::PostActorCreated

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 87 · prototype

```
UE_API void AWaterBody::PostActorCreated()
```

[Разбор связанной реализации](symbols-0355.md#sym-354705)

<a id="sym-355808"></a>

## AWaterBody::PreDuplicateFromRoot

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 89 · prototype

```
UE_API void AWaterBody::PreDuplicateFromRoot(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354700)

<a id="sym-355809"></a>

## AWaterBody::PostEditMove

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 91 · prototype

```
UE_API void AWaterBody::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0355.md#sym-354682)

<a id="sym-355810"></a>

## AWaterBody::PreEditChange

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 92 · prototype

```
UE_API void AWaterBody::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0355.md#sym-354683)

<a id="sym-355811"></a>

## AWaterBody::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 93 · prototype

```
UE_API void AWaterBody::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354684)

<a id="sym-355812"></a>

## AWaterBody::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 94 · prototype

```
UE_API void AWaterBody::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0355.md#sym-354685)

<a id="sym-355813"></a>

## AWaterBody::GetWaterBodyType

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 99 · function

```
EWaterBodyType AWaterBody::GetWaterBodyType() const
```

AST · строки 99–99

```
99 Возвращает IsTemplate() ? WaterBodyType : GetClass()->GetDefaultObject<AWaterBody>()->WaterBodyType
```

<a id="sym-355814"></a>

## AWaterBody::GetWaterSpline

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 103 · function

```
UWaterSplineComponent * AWaterBody::GetWaterSpline() const
```

AST · строки 103–103

```
103 Возвращает SplineComp
```

<a id="sym-355815"></a>

## AWaterBody::GetWaterSplineMetadata

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 105 · function

```
UWaterSplineMetadata * AWaterBody::GetWaterSplineMetadata()
```

AST · строки 105–105

```
105 Возвращает WaterSplineMetadata
```

<a id="sym-355816"></a>

## AWaterBody::GetWaterSplineMetadata

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 107 · function

```
const UWaterSplineMetadata * AWaterBody::GetWaterSplineMetadata() const
```

AST · строки 107–107

```
107 Возвращает WaterSplineMetadata
```

<a id="sym-355817"></a>

## AWaterBody::SetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 110 · prototype

```
UE_API void AWaterBody::SetWaterWaves(UWaterWavesBase * InWaterWaves)
```

[Разбор связанной реализации](symbols-0355.md#sym-354686)

<a id="sym-355818"></a>

## AWaterBody::GetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 111 · function

```
UWaterWavesBase * AWaterBody::GetWaterWaves() const
```

AST · строки 111–111

```
111 Возвращает WaterWaves
```

<a id="sym-355819"></a>

## AWaterBody::GetWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 115 · function

```
UWaterBodyComponent * AWaterBody::GetWaterBodyComponent() const
```

AST · строки 115–115

```
115 Возвращает WaterBodyComponent
```

<a id="sym-355820"></a>

## AWaterBody::InitializeBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 119 · prototype

```
UE_API void AWaterBody::InitializeBody()
```

[Разбор связанной реализации](symbols-0355.md#sym-354692)

Комментарий исходника

```
Initializes the water body by creating the respective component for this water body type.
```

<a id="sym-355821"></a>

## AWaterBody::DeprecateData

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 121 · prototype

```
UE_API void AWaterBody::DeprecateData()
```

[Разбор связанной реализации](symbols-0355.md#sym-354693)

<a id="sym-355822"></a>

## AWaterBody::SetWaterWavesInternal

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 153 · prototype

```
UE_API void AWaterBody::SetWaterWavesInternal(UWaterWavesBase * InWaterWaves)
```

[Разбор связанной реализации](symbols-0355.md#sym-354687)

<a id="sym-355823"></a>

## AWaterBody::GetWaterBodyStaticMeshComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 155 · function

```
const TArray<TObjectPtr<UWaterBodyStaticMeshComponent>> & AWaterBody::GetWaterBodyStaticMeshComponents() const
```

Границы Ctags · строки 155–155

```
155 Возвращает WaterBodyStaticMeshComponents
```

<a id="sym-355824"></a>

## AWaterBody::CleanupInvalidStaticMeshComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 158 · prototype

```
UE_API void AWaterBody::CleanupInvalidStaticMeshComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354688)

Комментарий исходника

```
Removes all invalid references in the WaterBodyStaticMeshComponents list.
```

<a id="sym-355825"></a>

## AWaterBody::SetWaterBodyStaticMeshComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 161 · prototype

```
UE_API void AWaterBody::SetWaterBodyStaticMeshComponents(TArrayView<TObjectPtr<UWaterBodyStaticMeshComponent>> NewComponentList,TConstArrayView<TObjectPtr<UWaterBodyStaticMeshComponent>> ComponentsToUnregister={})
```

[Разбор связанной реализации](symbols-0355.md#sym-354690)

Комментарий исходника

```
Sets up a new list of water body static mesh components.
```

<a id="sym-355826"></a>

## AWaterBody::GetRiverToLakeTransitionMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 182 · function

```
UMaterialInstanceDynamic * AWaterBody::GetRiverToLakeTransitionMaterialInstance()
```

Возвращает результат WaterBodyComponent->GetRiverToLakeTransitionMaterialInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает WaterBodyComponent->GetRiverToLakeTransitionMaterialInstance()
```

<a id="sym-355827"></a>

## AWaterBody::GetRiverToOceanTransitionMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 186 · function

```
UMaterialInstanceDynamic * AWaterBody::GetRiverToOceanTransitionMaterialInstance()
```

Возвращает результат WaterBodyComponent->GetRiverToOceanTransitionMaterialInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает WaterBodyComponent->GetRiverToOceanTransitionMaterialInstance()
```

<a id="sym-355828"></a>

## AWaterBody::SetWaterMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 190 · function

```
void AWaterBody::SetWaterMaterial(UMaterialInterface * InMaterial)
```

Передаёт управление WaterBodyComponent->SetWaterMaterial с аргументами InMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 190–190

```
190 Вызывает WaterBodyComponent->SetWaterMaterial(InMaterial)
```

<a id="sym-355829"></a>

## AWaterBody::GetWaterMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 194 · function

```
UMaterialInstanceDynamic * AWaterBody::GetWaterMaterialInstance()
```

Возвращает результат WaterBodyComponent->GetWaterMaterialInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает WaterBodyComponent->GetWaterMaterialInstance()
```

<a id="sym-355830"></a>

## AWaterBody::GetWaterVelocityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 198 · function

```
float AWaterBody::GetWaterVelocityAtSplineInputKey(float InKey) const
```

Возвращает результат WaterBodyComponent->GetWaterVelocityAtSplineInputKey с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает WaterBodyComponent->GetWaterVelocityAtSplineInputKey(InKey)
```

<a id="sym-355831"></a>

## AWaterBody::GetWaterVelocityVectorAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 202 · function

```
FVector AWaterBody::GetWaterVelocityVectorAtSplineInputKey(float InKey) const
```

Возвращает результат WaterBodyComponent->GetWaterVelocityVectorAtSplineInputKey с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает WaterBodyComponent->GetWaterVelocityVectorAtSplineInputKey(InKey)
```

<a id="sym-355832"></a>

## AWaterBody::GetAudioIntensityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 206 · function

```
float AWaterBody::GetAudioIntensityAtSplineInputKey(float InKey) const
```

Возвращает результат WaterBodyComponent->GetAudioIntensityAtSplineInputKey с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает WaterBodyComponent->GetAudioIntensityAtSplineInputKey(InKey)
```

<a id="sym-355833"></a>

## AWaterBody::GetIslands

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 210 · function

```
TArray<AWaterBodyIsland * > AWaterBody::GetIslands() const
```

Возвращает результат WaterBodyComponent->GetIslands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает WaterBodyComponent->GetIslands()
```

<a id="sym-355834"></a>

## AWaterBody::GetExclusionVolumes

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 214 · function

```
TArray<AWaterBodyExclusionVolume * > AWaterBody::GetExclusionVolumes() const
```

Возвращает результат WaterBodyComponent->GetExclusionVolumes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает WaterBodyComponent->GetExclusionVolumes()
```

<a id="sym-355835"></a>

## AWaterBody::OnWaterBodyChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyActor.h, строка 218 · function

```
void AWaterBody::OnWaterBodyChanged(bool bShapeOrPositionChanged,bool bWeightmapSettingsChanged=false)
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-355836"></a>

## FUnderwaterPostProcessSettings::FUnderwaterPostProcessSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 46 · function

```
FUnderwaterPostProcessSettings::FUnderwaterPostProcessSettings()
```

AST · строки 46–52

```
47 Инициализирует — : bEnabled(true) , Priority(0) , BlendRadius(100.f) , BlendWeight(1.0f) , UnderwaterPostProcessMaterial_DEPRECATED(nullptr)
52 Пустое тело функции.
```

<a id="sym-355837"></a>

## FOnWaterBodyChangedParams::FOnWaterBodyChangedParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 92 · function

```
FOnWaterBodyChangedParams::FOnWaterBodyChangedParams(const FPropertyChangedEvent & InPropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

AST · строки 92–94

```
93 Инициализирует — : PropertyChangedEvent(InPropertyChangedEvent)
94 Пустое тело функции.
```

<a id="sym-355838"></a>

## UWaterBodyComponent::AffectsLandscape

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 121 · prototype

```
bool UWaterBodyComponent::AffectsLandscape() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354725)

<a id="sym-355839"></a>

## UWaterBodyComponent::AffectsWaterMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 122 · prototype

```
bool UWaterBodyComponent::AffectsWaterMesh() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354726)

<a id="sym-355840"></a>

## UWaterBodyComponent::AffectsWaterInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 123 · prototype

```
bool UWaterBodyComponent::AffectsWaterInfo() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354727)

<a id="sym-355841"></a>

## UWaterBodyComponent::CanEverAffectWaterMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 124 · function

```
bool UWaterBodyComponent::CanEverAffectWaterMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-355842"></a>

## UWaterBodyComponent::CanEverAffectWaterInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 125 · function

```
bool UWaterBodyComponent::CanEverAffectWaterInfo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-355843"></a>

## UWaterBodyComponent::UpdateAll

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 127 · prototype

```
void UWaterBodyComponent::UpdateAll(const FOnWaterBodyChangedParams & InParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354801)

<a id="sym-355844"></a>

## UWaterBodyComponent::GetWaterCurveSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 130 · function

```
const FWaterCurveSettings & UWaterBodyComponent::GetWaterCurveSettings() const
```

Границы Ctags · строки 130–130

```
130 Возвращает CurveSettings
```

<a id="sym-355845"></a>

## UWaterBodyComponent::GetWaterHeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 131 · function

```
const FWaterBodyHeightmapSettings & UWaterBodyComponent::GetWaterHeightmapSettings() const
```

Границы Ctags · строки 131–131

```
131 Возвращает WaterHeightmapSettings
```

<a id="sym-355846"></a>

## UWaterBodyComponent::GetLayerWeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 132 · function

```
const TMap<FName,FWaterBodyWeightmapSettings> & UWaterBodyComponent::GetLayerWeightmapSettings() const
```

Границы Ctags · строки 132–132

```
132 Возвращает LayerWeightmapSettings
```

<a id="sym-355847"></a>

## UWaterBodyComponent::GetBrushRenderTargetFormat

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 133 · prototype

```
ETextureRenderTargetFormat UWaterBodyComponent::GetBrushRenderTargetFormat() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354728)

<a id="sym-355848"></a>

## UWaterBodyComponent::GetBrushRenderDependencies

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 134 · prototype

```
void UWaterBodyComponent::GetBrushRenderDependencies(TSet<UObject * > & OutDependencies) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354729)

<a id="sym-355849"></a>

## UWaterBodyComponent::GetBrushRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 135 · function

```
TArray<UPrimitiveComponent * > UWaterBodyComponent::GetBrushRenderableComponents() const
```

AST · строки 135–135

```
135 Возвращает TArray<UPrimitiveComponent*>()
```

<a id="sym-355850"></a>

## UWaterBodyComponent::UpdateWaterSpriteComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 137 · prototype

```
void UWaterBodyComponent::UpdateWaterSpriteComponent()
```

[Разбор связанной реализации](symbols-0355.md#sym-354833)

<a id="sym-355851"></a>

## UWaterBodyComponent::GetHLODMeshDescription

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 139 · prototype

```
FMeshDescription UWaterBodyComponent::GetHLODMeshDescription() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354835)

<a id="sym-355852"></a>

## UWaterBodyComponent::GetHLODMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 140 · prototype

```
UMaterialInterface * UWaterBodyComponent::GetHLODMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354836)

<a id="sym-355853"></a>

## UWaterBodyComponent::SetHLODMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 141 · prototype

```
void UWaterBodyComponent::SetHLODMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0355.md#sym-354837)

<a id="sym-355854"></a>

## UWaterBodyComponent::UpdateWaterBodyRenderData

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 143 · prototype

```
void UWaterBodyComponent::UpdateWaterBodyRenderData()
```

[Разбор связанной реализации](symbols-0355.md#sym-354827)

<a id="sym-355855"></a>

## UWaterBodyComponent::SetWaterBodyStaticMeshEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 146 · prototype

```
void UWaterBodyComponent::SetWaterBodyStaticMeshEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0355.md#sym-354826)

<a id="sym-355856"></a>

## UWaterBodyComponent::IsWaveSupported

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 150 · prototype

```
bool UWaterBodyComponent::IsWaveSupported() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354714)

Комментарий исходника

```
Returns whether the body supports waves
```

<a id="sym-355857"></a>

## UWaterBodyComponent::HasWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 153 · prototype

```
bool UWaterBodyComponent::HasWaves() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354715)

Комментарий исходника

```
Returns true if there are valid water waves
```

<a id="sym-355858"></a>

## UWaterBodyComponent::IsBodyDynamic

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 156 · function

```
bool UWaterBodyComponent::IsBodyDynamic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–156

```
156 Возвращает false
```

<a id="sym-355859"></a>

## UWaterBodyComponent::GetCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 160 · function

```
TArray<UPrimitiveComponent * > UWaterBodyComponent::GetCollisionComponents(bool bInOnlyEnabledComponents=true) const
```

AST · строки 160–160

```
160 Возвращает TArray<UPrimitiveComponent*>()
```

<a id="sym-355860"></a>

## UWaterBodyComponent::GetStandardRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 164 · function

```
TArray<UPrimitiveComponent * > UWaterBodyComponent::GetStandardRenderableComponents() const
```

AST · строки 164–164

```
164 Возвращает {}
```

<a id="sym-355861"></a>

## UWaterBodyComponent::GetCollisionComponentBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 167 · prototype

```
FBox UWaterBodyComponent::GetCollisionComponentBounds() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354716)

Комментарий исходника

```
Returns the body's collision component bounds
```

<a id="sym-355862"></a>

## UWaterBodyComponent::GetWaterBodyType

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 170 · function

```
EWaterBodyType UWaterBodyComponent::GetWaterBodyType() const
```

Границы Ctags · строки 170–173

```
173 Возвращает FVector::ZeroVector
```

<a id="sym-355863"></a>

## UWaterBodyComponent::GetPhysicalMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 176 · prototype

```
UPhysicalMaterial * UWaterBodyComponent::GetPhysicalMaterial() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354717)

Комментарий исходника

```
Returns the physical material of this water body.
```

<a id="sym-355864"></a>

## UWaterBodyComponent::SetHeightOffset

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 179 · function

```
void UWaterBodyComponent::SetHeightOffset(float InHeightOffset)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает check(false)
```

<a id="sym-355865"></a>

## UWaterBodyComponent::GetHeightOffset

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 182 · function

```
float UWaterBodyComponent::GetHeightOffset() const
```

AST · строки 182–182

```
182 Возвращает 0.f
```

<a id="sym-355866"></a>

## UWaterBodyComponent::SetWaterMeshOverride

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 185 · prototype

```
void UWaterBodyComponent::SetWaterMeshOverride(UStaticMesh * InMesh)
```

[Разбор связанной реализации](symbols-0355.md#sym-354718)

Комментарий исходника

```
Sets a static mesh to use as a replacement for the water mesh (for water bodies that are being rendered by the water mesh)
```

<a id="sym-355867"></a>

## UWaterBodyComponent::GetRiverToLakeTransitionMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 189 · function

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetRiverToLakeTransitionMaterialInstance()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 189–189

```
189 Возвращает nullptr
```

<a id="sym-355868"></a>

## UWaterBodyComponent::GetRiverToOceanTransitionMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 193 · function

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetRiverToOceanTransitionMaterialInstance()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 193–193

```
193 Возвращает nullptr
```

<a id="sym-355869"></a>

## UWaterBodyComponent::GetWaterBodyActor

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 197 · prototype

```
AWaterBody * UWaterBodyComponent::GetWaterBodyActor() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354719)

Комментарий исходника

```
Returns the WaterBodyActor who owns this component
```

<a id="sym-355870"></a>

## UWaterBodyComponent::GetWaterSpline

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 201 · prototype

```
UWaterSplineComponent * UWaterBodyComponent::GetWaterSpline() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354720)

Комментарий исходника

```
Returns water spline component
```

<a id="sym-355871"></a>

## UWaterBodyComponent::GetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 204 · prototype

```
UWaterWavesBase * UWaterBodyComponent::GetWaterWaves() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354824)

<a id="sym-355872"></a>

## UWaterBodyComponent::GetWaterBodyIndex

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 207 · function

```
int32 UWaterBodyComponent::GetWaterBodyIndex() const
```

AST · строки 207–207

```
207 Возвращает WaterBodyIndex
```

<a id="sym-355873"></a>

## UWaterBodyComponent::GetWaterMeshOverride

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 210 · function

```
UStaticMesh * UWaterBodyComponent::GetWaterMeshOverride() const
```

AST · строки 210–210

```
210 Возвращает WaterMeshOverride
```

<a id="sym-355874"></a>

## UWaterBodyComponent::GetWaterMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 214 · function

```
UMaterialInterface * UWaterBodyComponent::GetWaterMaterial() const
```

AST · строки 214–214

```
214 Возвращает WaterMaterial
```

<a id="sym-355875"></a>

## UWaterBodyComponent::GetRiverToLakeTransitionMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 218 · function

```
UMaterialInterface * UWaterBodyComponent::GetRiverToLakeTransitionMaterial() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 218–218

```
218 Возвращает nullptr
```

<a id="sym-355876"></a>

## UWaterBodyComponent::GetRiverToOceanTransitionMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 222 · function

```
UMaterialInterface * UWaterBodyComponent::GetRiverToOceanTransitionMaterial() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 222–222

```
222 Возвращает nullptr
```

<a id="sym-355877"></a>

## UWaterBodyComponent::GetWaterStaticMeshMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 225 · function

```
UMaterialInterface * UWaterBodyComponent::GetWaterStaticMeshMaterial() const
```

AST · строки 225–225

```
225 Возвращает WaterStaticMeshMaterial
```

<a id="sym-355878"></a>

## UWaterBodyComponent::SetWaterMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 229 · prototype

```
void UWaterBodyComponent::SetWaterMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0355.md#sym-354730)

Комментарий исходника

```
Sets water material
```

<a id="sym-355879"></a>

## UWaterBodyComponent::SetWaterInfoMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 233 · prototype

```
void UWaterBodyComponent::SetWaterInfoMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0355.md#sym-354731)

Комментарий исходника

```
Sets the material used to draw the Water Info Texture for this water body
```

<a id="sym-355880"></a>

## UWaterBodyComponent::SetWaterStaticMeshMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 237 · prototype

```
void UWaterBodyComponent::SetWaterStaticMeshMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0355.md#sym-354732)

Комментарий исходника

```
Sets water static mesh material
```

<a id="sym-355881"></a>

## UWaterBodyComponent::GetWaterMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 241 · prototype

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetWaterMaterialInstance()
```

[Разбор связанной реализации](symbols-0355.md#sym-354733)

Комментарий исходника

```
Returns water MID
```

<a id="sym-355882"></a>

## UWaterBodyComponent::GetWaterStaticMeshMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 245 · prototype

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetWaterStaticMeshMaterialInstance()
```

[Разбор связанной реализации](symbols-0355.md#sym-354736)

Комментарий исходника

```
Returns water static mesh MID
```

<a id="sym-355883"></a>

## UWaterBodyComponent::GetWaterLODMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 250 · function

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetWaterLODMaterialInstance()
```

Возвращает результат GetWaterStaticMeshMaterialInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает GetWaterStaticMeshMaterialInstance()
```

<a id="sym-355884"></a>

## UWaterBodyComponent::GetUnderwaterPostProcessMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 254 · prototype

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetUnderwaterPostProcessMaterialInstance()
```

[Разбор связанной реализации](symbols-0355.md#sym-354734)

Комментарий исходника

```
Returns under water post process MID
```

<a id="sym-355885"></a>

## UWaterBodyComponent::GetWaterInfoMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 258 · prototype

```
UMaterialInstanceDynamic * UWaterBodyComponent::GetWaterInfoMaterialInstance()
```

[Разбор связанной реализации](symbols-0355.md#sym-354735)

Комментарий исходника

```
Returns water info MID
```

<a id="sym-355886"></a>

## UWaterBodyComponent::SetUnderwaterPostProcessMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 262 · prototype

```
void UWaterBodyComponent::SetUnderwaterPostProcessMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0355.md#sym-354737)

Комментарий исходника

```
Sets under water post process material
```

<a id="sym-355887"></a>

## UWaterBodyComponent::SetWaterAndUnderWaterPostProcessMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 265 · prototype

```
void UWaterBodyComponent::SetWaterAndUnderWaterPostProcessMaterial(UMaterialInterface * InWaterMaterial,UMaterialInterface * InUnderWaterPostProcessMaterial)
```

[Разбор связанной реализации](symbols-0355.md#sym-354738)

<a id="sym-355888"></a>

## UWaterBodyComponent::GetWaterSplineMetadata

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 268 · function

```
UWaterSplineMetadata * UWaterBodyComponent::GetWaterSplineMetadata()
```

AST · строки 268–268

```
268 Возвращает WaterSplineMetadata
```

<a id="sym-355889"></a>

## UWaterBodyComponent::GetWaterSplineMetadata

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 271 · function

```
const UWaterSplineMetadata * UWaterBodyComponent::GetWaterSplineMetadata() const
```

AST · строки 271–271

```
271 Возвращает WaterSplineMetadata
```

<a id="sym-355890"></a>

## UWaterBodyComponent::ShouldGenerateWaterMeshTile

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 274 · prototype

```
bool UWaterBodyComponent::ShouldGenerateWaterMeshTile() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354739)

Комментарий исходника

```
Is this water body rendered with the WaterMeshComponent, with the quadtree-based water renderer?
```

<a id="sym-355891"></a>

## UWaterBodyComponent::GetWaterNavCollisionOffset

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 277 · function

```
FVector UWaterBodyComponent::GetWaterNavCollisionOffset() const
```

AST · строки 277–277

```
277 Возвращает FVector(0.0f, 0.0f, -GetMaxWaveHeight())
```

<a id="sym-355892"></a>

## UWaterBodyComponent::GetOverlapMaterialPriority

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 280 · function

```
int32 UWaterBodyComponent::GetOverlapMaterialPriority() const
```

AST · строки 280–280

```
280 Возвращает OverlapMaterialPriority
```

<a id="sym-355893"></a>

## UWaterBodyComponent::GetChannelDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 283 · function

```
float UWaterBodyComponent::GetChannelDepth() const
```

AST · строки 283–283

```
283 Возвращает CurveSettings.ChannelDepth
```

<a id="sym-355894"></a>

## UWaterBodyComponent::AddIsland

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 285 · prototype

```
void UWaterBodyComponent::AddIsland(AWaterBodyIsland * Island)
```

[Разбор связанной реализации](symbols-0355.md#sym-354740)

<a id="sym-355895"></a>

## UWaterBodyComponent::RemoveIsland

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 286 · prototype

```
void UWaterBodyComponent::RemoveIsland(AWaterBodyIsland * Island)
```

[Разбор связанной реализации](symbols-0355.md#sym-354741)

<a id="sym-355896"></a>

## UWaterBodyComponent::UpdateIslands

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 287 · prototype

```
void UWaterBodyComponent::UpdateIslands()
```

[Разбор связанной реализации](symbols-0355.md#sym-354742)

<a id="sym-355897"></a>

## UWaterBodyComponent::AddExclusionVolume

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 290 · prototype

```
void UWaterBodyComponent::AddExclusionVolume(AWaterBodyExclusionVolume * InExclusionVolume)
```

[Разбор связанной реализации](symbols-0355.md#sym-354743)

Комментарий исходника

```
Adds WaterBody exclusion volume
```

<a id="sym-355898"></a>

## UWaterBodyComponent::RemoveExclusionVolume

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 293 · prototype

```
void UWaterBodyComponent::RemoveExclusionVolume(AWaterBodyExclusionVolume * InExclusionVolume)
```

[Разбор связанной реализации](symbols-0355.md#sym-354744)

Комментарий исходника

```
Removes WaterBody exclusion volume
```

<a id="sym-355899"></a>

## UWaterBodyComponent::GetPostProcessProperties

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 296 · prototype

```
FPostProcessVolumeProperties UWaterBodyComponent::GetPostProcessProperties() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354750)

Комментарий исходника

```
Returns post process properties
```

<a id="sym-355900"></a>

## UWaterBodyComponent::TryQueryWaterInfoClosestToWorldLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 303 · prototype

```
TValueOrError<FWaterBodyQueryResult,EWaterBodyQueryError> UWaterBodyComponent::TryQueryWaterInfoClosestToWorldLocation(const FVector & InWorldLocation,EWaterBodyQueryFlags InQueryFlags,const TOptional<float> & InSplineInputKey=TOptional<float> ()) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354759)

Комментарий исходника

```
Returns the requested water info closest to this world location
- InWorldLocation: world-space location closest to which the function returns the water info
- InQueryFlags: flags to indicate which info is to be computed
- InSplineInputKey: (optional) location on the spline, in case it has already been computed.
```

<a id="sym-355901"></a>

## UWaterBodyComponent::QueryWaterInfoClosestToWorldLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 306 · prototype

```
FWaterBodyQueryResult UWaterBodyComponent::QueryWaterInfoClosestToWorldLocation(const FVector & InWorldLocation,EWaterBodyQueryFlags InQueryFlags,const TOptional<float> & InSplineInputKey=TOptional<float> ()) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354760)

<a id="sym-355902"></a>

## UWaterBodyComponent::GetWaterSurfaceInfoAtLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 309 · prototype

```
bool UWaterBodyComponent::GetWaterSurfaceInfoAtLocation(const FVector & InLocation,FVector & OutWaterSurfaceLocation,FVector & OutWaterSurfaceNormal,FVector & OutWaterVelocity,float & OutWaterDepth,bool bIncludeDepth=false) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354761)

<a id="sym-355903"></a>

## UWaterBodyComponent::FindInputKeyClosestToWorldLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 312 · prototype

```
float UWaterBodyComponent::FindInputKeyClosestToWorldLocation(const FVector & WorldLocation) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354752)

Комментарий исходника

```
Spline query helper. It's faster to get the spline key once then query properties using that key, rather than querying repeatedly by location etc.
```

<a id="sym-355904"></a>

## UWaterBodyComponent::GetWaterVelocityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 318 · prototype

```
float UWaterBodyComponent::GetWaterVelocityAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354762)

Комментарий исходника

```
Spline queries specific to metadata type
```

<a id="sym-355905"></a>

## UWaterBodyComponent::GetWaterVelocityVectorAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 321 · prototype

```
FVector UWaterBodyComponent::GetWaterVelocityVectorAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354763)

<a id="sym-355906"></a>

## UWaterBodyComponent::GetAudioIntensityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 324 · prototype

```
float UWaterBodyComponent::GetAudioIntensityAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354764)

<a id="sym-355907"></a>

## UWaterBodyComponent::SetWaterVelocityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 328 · prototype

```
void UWaterBodyComponent::SetWaterVelocityAtSplineInputKey(float InKey,float InVelocity)
```

[Разбор связанной реализации](symbols-0355.md#sym-354765)

<a id="sym-355908"></a>

## UWaterBodyComponent::SetAudioIntensityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 331 · prototype

```
void UWaterBodyComponent::SetAudioIntensityAtSplineInputKey(float InKey,float InAudioIntensity)
```

[Разбор связанной реализации](symbols-0355.md#sym-354766)

<a id="sym-355909"></a>

## UWaterBodyComponent::GetIslands

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 337 · prototype

```
TArray<AWaterBodyIsland * > UWaterBodyComponent::GetIslands() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354769)

Комментарий исходника

```
Gets the islands that influence this water body
```

<a id="sym-355910"></a>

## UWaterBodyComponent::ContainsIsland

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 339 · function

```
bool UWaterBodyComponent::ContainsIsland(TSoftObjectPtr<AWaterBodyIsland> Island) const
```

Возвращает результат WaterBodyIslands.Contains с аргументами Island. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–339

```
339 Возвращает WaterBodyIslands.Contains(Island)
```

<a id="sym-355911"></a>

## UWaterBodyComponent::GetExclusionVolumes

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 345 · prototype

```
TArray<AWaterBodyExclusionVolume * > UWaterBodyComponent::GetExclusionVolumes() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354770)

Комментарий исходника

```
Gets the exclusion volume that influence this water body
```

<a id="sym-355912"></a>

## UWaterBodyComponent::ContainsExclusionVolume

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 347 · function

```
bool UWaterBodyComponent::ContainsExclusionVolume(TSoftObjectPtr<AWaterBodyExclusionVolume> InExclusionVolume) const
```

Возвращает результат WaterBodyExclusionVolumes.Contains с аргументами InExclusionVolume. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает WaterBodyExclusionVolumes.Contains(InExclusionVolume)
```

<a id="sym-355913"></a>

## UWaterBodyComponent::OnRegister

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 350 · prototype

```
void UWaterBodyComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0355.md#sym-354767)

Комментарий исходника

```
Component interface
```

<a id="sym-355914"></a>

## UWaterBodyComponent::OnUnregister

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 351 · prototype

```
void UWaterBodyComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0355.md#sym-354768)

<a id="sym-355915"></a>

## UWaterBodyComponent::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 352 · prototype

```
void UWaterBodyComponent::PostDuplicate(bool bDuplicateForPie)
```

[Разбор связанной реализации](symbols-0355.md#sym-354751)

<a id="sym-355916"></a>

## UWaterBodyComponent::OnWaterBodyChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 354 · prototype

```
void UWaterBodyComponent::OnWaterBodyChanged(const FOnWaterBodyChangedParams & InParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354804)

<a id="sym-355917"></a>

## UWaterBodyComponent::GetWaveInfoAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 362 · prototype

```
bool UWaterBodyComponent::GetWaveInfoAtPosition(const FVector & InPosition,float InWaterDepth,bool bInSimpleWaves,FWaveInfo & InOutWaveInfo) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354817)

Комментарий исходника

```
Fills wave-related information at the given world position and for this water depth.
- InPosition : water surface position at which to query the wave information
- InWaterDepth : water depth at this location
- bSimpleWaves : true for the simple version (faster computation, lesser accuracy, doesn't perturb the normal)
- FWaveInfo : input/output : the structure's field must be initialized prior to the call (e.g. InOutWaveInfo.Normal is the unperturbed normal)
Returns true if waves are supported, false otherwise.
```

<a id="sym-355918"></a>

## UWaterBodyComponent::GetMaxWaveHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 366 · prototype

```
float UWaterBodyComponent::GetMaxWaveHeight() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354818)

Комментарий исходника

```
Returns the max height that this water body's waves can hit. Can be called regardless of whether the water body supports waves or not
```

<a id="sym-355919"></a>

## UWaterBodyComponent::SetDynamicParametersOnMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 369 · prototype

```
bool UWaterBodyComponent::SetDynamicParametersOnMID(UMaterialInstanceDynamic * InMID)
```

[Разбор связанной реализации](symbols-0355.md#sym-354813)

Комментарий исходника

```
Sets the dynamic parameters needed by the material instance for rendering. Returns true if the operation was successfull
```

<a id="sym-355920"></a>

## UWaterBodyComponent::SetDynamicParametersOnUnderwaterPostProcessMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 372 · prototype

```
bool UWaterBodyComponent::SetDynamicParametersOnUnderwaterPostProcessMID(UMaterialInstanceDynamic * InMID)
```

[Разбор связанной реализации](symbols-0355.md#sym-354814)

Комментарий исходника

```
Sets the dynamic parameters needed by the underwater post process material instance for rendering. Returns true if the operation was successfull
```

<a id="sym-355921"></a>

## UWaterBodyComponent::SetDynamicParametersOnWaterInfoMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 375 · prototype

```
bool UWaterBodyComponent::SetDynamicParametersOnWaterInfoMID(UMaterialInstanceDynamic * InMID)
```

[Разбор связанной реализации](symbols-0355.md#sym-354815)

Комментарий исходника

```
Sets the dynamic parameters needed by the material instance for rendering the water info texture. Returns true if the operation was successfull
```

<a id="sym-355922"></a>

## UWaterBodyComponent::IsWorldLocationInExclusionVolume

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 378 · prototype

```
bool UWaterBodyComponent::IsWorldLocationInExclusionVolume(const FVector & InWorldLocation) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354758)

Комментарий исходника

```
Returns true if the location is within one of this water body's exclusion volumes
```

<a id="sym-355923"></a>

## UWaterBodyComponent::UpdateVisibility

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 381 · prototype

```
void UWaterBodyComponent::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0355.md#sym-354780)

Комментарий исходника

```
Updates the bVisible/bHiddenInGame flags on the component and eventually the child renderable components (e.g. custom water body)
```

<a id="sym-355924"></a>

## UWaterBodyComponent::UpdateMaterialInstances

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 384 · prototype

```
void UWaterBodyComponent::UpdateMaterialInstances()
```

[Разбор связанной реализации](symbols-0355.md#sym-354772)

Комментарий исходника

```
Creates/Destroys/Updates necessary MIDS
```

<a id="sym-355925"></a>

## UWaterBodyComponent::GetWaveReferenceTime

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 387 · prototype

```
float UWaterBodyComponent::GetWaveReferenceTime() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354816)

Комментарий исходника

```
Returns the time basis to use in waves computation (must be unique for all water bodies currently, to ensure proper transitions between water tiles)
```

<a id="sym-355926"></a>

## UWaterBodyComponent::GetSurfaceMinMaxZ

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 390 · prototype

```
void UWaterBodyComponent::GetSurfaceMinMaxZ(float & OutMinZ,float & OutMaxZ) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354756)

Комментарий исходника

```
Returns the minimum and maximum Z of the water surface, including waves
```

<a id="sym-355927"></a>

## UWaterBodyComponent::FindLandscape

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 392 · prototype

```
ALandscapeProxy * UWaterBodyComponent::FindLandscape() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354779)

<a id="sym-355928"></a>

## UWaterBodyComponent::GetConstantDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 396 · prototype

```
float UWaterBodyComponent::GetConstantDepth() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354754)

Комментарий исходника

```
Returns what can be considered the single water depth of the water surface.
Only really make sense for EWaterBodyType::Transition water bodies for which we don't really have a way to evaluate depth.
```

<a id="sym-355929"></a>

## UWaterBodyComponent::GetConstantVelocity

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 400 · prototype

```
FVector UWaterBodyComponent::GetConstantVelocity() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354755)

Комментарий исходника

```
Returns what can be considered the single water velocity of the water surface.
Only really make sense for EWaterBodyType::Transition water bodies for which we don't really have a way to evaluate velocity.
```

<a id="sym-355930"></a>

## UWaterBodyComponent::GetConstantSurfaceZ

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 404 · prototype

```
float UWaterBodyComponent::GetConstantSurfaceZ() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354753)

Комментарий исходника

```
Returns what can be considered the single base Z of the water surface.
Doesn't really make sense for non-flat water bodies like EWaterBodyType::Transition or EWaterBodyType::River but can still be useful when using FixedZ for post-process, for example.
```

<a id="sym-355931"></a>

## UWaterBodyComponent::Reset

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 406 · function

```
void UWaterBodyComponent::Reset()
```

AST · строки 406–406

```
406 Пустое тело функции.
```

<a id="sym-355932"></a>

## UWaterBodyComponent::GetWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 409 · prototype

```
AWaterZone * UWaterBodyComponent::GetWaterZone() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354747)

Комментарий исходника

```
Gets the water zone to which this component belongs
```

<a id="sym-355933"></a>

## UWaterBodyComponent::SetWaterZoneOverride

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 413 · prototype

```
void UWaterBodyComponent::SetWaterZoneOverride(const TSoftObjectPtr<AWaterZone> & InWaterZoneOverride)
```

[Разбор связанной реализации](symbols-0355.md#sym-354749)

Комментарий исходника

```
Override the default behavior of water bodies finding their water zone based on bounds and set a specific water zone to which this water body should register.
```

<a id="sym-355934"></a>

## UWaterBodyComponent::UpdateWaterZones

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 420 · prototype

```
void UWaterBodyComponent::UpdateWaterZones(bool bAllowChangesDuringCook=false)
```

[Разбор связанной реализации](symbols-0355.md#sym-354746)

Комментарий исходника

```
Registers or this water body with corresponding overlapping water zones and unregisters it from any old zones if they are no longer overlapping.

@param bAllowChangesDuringCook When disabled, this function will not make any changes during cook and just trust that the serialized pointer is correct.
```

<a id="sym-355935"></a>

## UWaterBodyComponent::SetNavAreaClass

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 423 · function

```
void UWaterBodyComponent::SetNavAreaClass(TSubclassOf<UNavAreaBase> NewWaterNavAreaClass)
```

Выполняет присваивание WaterNavAreaClass из NewWaterNavAreaClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 423–423

```
423 Записывает в WaterNavAreaClass значение NewWaterNavAreaClass
```

<a id="sym-355936"></a>

## UWaterBodyComponent::GenerateWaterBodyMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 426 · prototype

```
bool UWaterBodyComponent::GenerateWaterBodyMesh(UE::Geometry::FDynamicMesh3 & OutMesh,UE::Geometry::FDynamicMesh3 * OutDilatedMesh=nullptr) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354825)

Комментарий исходника

```
Generates the mesh representation of the water body
```

<a id="sym-355937"></a>

## UWaterBodyComponent::GetWaterInfoMeshComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 428 · prototype

```
UWaterBodyInfoMeshComponent * UWaterBodyComponent::GetWaterInfoMeshComponent() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354721)

<a id="sym-355938"></a>

## UWaterBodyComponent::GetDilatedWaterInfoMeshComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 429 · prototype

```
UWaterBodyInfoMeshComponent * UWaterBodyComponent::GetDilatedWaterInfoMeshComponent() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354722)

<a id="sym-355939"></a>

## UWaterBodyComponent::GetWaterBodyStaticMeshSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 431 · function

```
const FWaterBodyStaticMeshSettings & UWaterBodyComponent::GetWaterBodyStaticMeshSettings() const
```

Границы Ctags · строки 431–431

```
431 Возвращает StaticMeshSettings
```

<a id="sym-355940"></a>

## UWaterBodyComponent::OnWaterBodyChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 435 · function

```
void UWaterBodyComponent::OnWaterBodyChanged(bool bShapeOrPositionChanged,bool bWeightmapSettingsChanged=false,bool bUserTriggeredChanged=false)
```

AST · строки 435–435

```
435 Пустое тело функции.
```

<a id="sym-355941"></a>

## UWaterBodyComponent::GetBakedShallowWaterSimulation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 438 · function

```
UBakedShallowWaterSimulationComponent * UWaterBodyComponent::GetBakedShallowWaterSimulation() const
```

Возвращает результат BakedShallowWaterSim.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–438

```
438 Возвращает BakedShallowWaterSim.Get()
```

<a id="sym-355942"></a>

## UWaterBodyComponent::SetBakedShallowWaterSimulation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 441 · function

```
void UWaterBodyComponent::SetBakedShallowWaterSimulation(TObjectPtr<UBakedShallowWaterSimulationComponent> BakedSim)
```

Выполняет присваивание BakedShallowWaterSim из BakedSim. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 441–441

```
441 Записывает в BakedShallowWaterSim значение BakedSim
```

<a id="sym-355943"></a>

## UWaterBodyComponent::SetUseBakedSimulationForQueriesAndPhysics

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 444 · function

```
void UWaterBodyComponent::SetUseBakedSimulationForQueriesAndPhysics(bool bUseBakedSimulation)
```

Выполняет присваивание bUseBakedSimForQueriesAndPhysics из bUseBakedSimulation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 444–444

```
444 Записывает в bUseBakedSimForQueriesAndPhysics значение bUseBakedSimulation
```

<a id="sym-355944"></a>

## UWaterBodyComponent::UseBakedSimulationForQueriesAndPhysics

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 447 · function

```
bool UWaterBodyComponent::UseBakedSimulationForQueriesAndPhysics() const
```

AST · строки 447–447

```
447 Возвращает bUseBakedSimForQueriesAndPhysics && BakedShallowWaterSim.IsValid() && BakedShallowWaterSim->BakedSimulationData != nullptr && BakedShallowWaterSim->BakedSimulationData->HasValidData()
```

<a id="sym-355945"></a>

## UWaterBodyComponent::MarkOwningWaterZoneForRebuild

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 453 · prototype

```
void UWaterBodyComponent::MarkOwningWaterZoneForRebuild(EWaterZoneRebuildFlags InRebuildFlags,bool bInOnlyWithinWaterBodyBounds=true) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354748)

Комментарий исходника

```
Marks the owning water zone for rebuild. 
If bOnlyWithinWaterBodyBounds is set, updates to the water zone that aren't relevant within the bounds of the water body are suppressed.
```

<a id="sym-355946"></a>

## UWaterBodyComponent::IsHLODRelevant

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 457 · prototype

```
bool UWaterBodyComponent::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354710)

Комментарий исходника

```
~ Begin UActorComponent interface.
```

<a id="sym-355947"></a>

## UWaterBodyComponent::OnVisibilityChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 461 · prototype

```
void UWaterBodyComponent::OnVisibilityChanged()
```

[Разбор связанной реализации](symbols-0355.md#sym-354711)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-355948"></a>

## UWaterBodyComponent::OnHiddenInGameChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 462 · prototype

```
void UWaterBodyComponent::OnHiddenInGameChanged()
```

[Разбор связанной реализации](symbols-0355.md#sym-354712)

<a id="sym-355949"></a>

## UWaterBodyComponent::IsFlatSurface

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 466 · prototype

```
bool UWaterBodyComponent::IsFlatSurface() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354713)

Комментарий исходника

```
Returns whether the body has a flat surface or not
```

<a id="sym-355950"></a>

## UWaterBodyComponent::IsWaterSplineClosedLoop

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 469 · prototype

```
bool UWaterBodyComponent::IsWaterSplineClosedLoop() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354723)

Комментарий исходника

```
Returns whether the body's spline is closed
```

<a id="sym-355951"></a>

## UWaterBodyComponent::IsHeightOffsetSupported

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 472 · prototype

```
bool UWaterBodyComponent::IsHeightOffsetSupported() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354724)

Комментарий исходника

```
Returns whether the body support a height offset
```

<a id="sym-355952"></a>

## UWaterBodyComponent::BeginUpdateWaterBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 475 · prototype

```
void UWaterBodyComponent::BeginUpdateWaterBody()
```

[Разбор связанной реализации](symbols-0355.md#sym-354799)

Комментарий исходника

```
Called every time UpdateAll is called on WaterBody (prior to UpdateWaterBody)
```

<a id="sym-355953"></a>

## UWaterBodyComponent::UpdateWaterBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 478 · prototype

```
void UWaterBodyComponent::UpdateWaterBody(bool bWithExclusionVolumes)
```

[Разбор связанной реализации](symbols-0355.md#sym-354800)

Комментарий исходника

```
Updates WaterBody (called 1st with bWithExclusionVolumes = false, then with true
```

<a id="sym-355954"></a>

## UWaterBodyComponent::OnUpdateBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 480 · function

```
void UWaterBodyComponent::OnUpdateBody(bool bWithExclusionVolumes)
```

AST · строки 480–480

```
480 Пустое тело функции.
```

<a id="sym-355955"></a>

## UWaterBodyComponent::OnPostRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 483 · prototype

```
void UWaterBodyComponent::OnPostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354802)

Комментарий исходника

```
Called when the WaterBodyActor has had all its components registered.
```

<a id="sym-355956"></a>

## UWaterBodyComponent::GetNavAreaClass

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 486 · function

```
TSubclassOf<UNavAreaBase> UWaterBodyComponent::GetNavAreaClass() const
```

AST · строки 486–486

```
486 Возвращает WaterNavAreaClass
```

<a id="sym-355957"></a>

## UWaterBodyComponent::CopySharedCollisionSettingsToComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 489 · prototype

```
void UWaterBodyComponent::CopySharedCollisionSettingsToComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354819)

Комментарий исходника

```
Copies the relevant collision settings from the water body component to the component passed in parameter (useful when using external components for collision)
```

<a id="sym-355958"></a>

## UWaterBodyComponent::CopySharedNavigationSettingsToComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 492 · prototype

```
void UWaterBodyComponent::CopySharedNavigationSettingsToComponent(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354820)

Комментарий исходника

```
Copies the relevant navigation settings from the water body component to the component passed in parameter (useful when using external components for navigation)
```

<a id="sym-355959"></a>

## UWaterBodyComponent::GetWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 495 · prototype

```
float UWaterBodyComponent::GetWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime,FVector & OutNormal) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354821)

Комментарий исходника

```
Computes the raw wave perturbation of the water height/normal
```

<a id="sym-355960"></a>

## UWaterBodyComponent::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 498 · prototype

```
float UWaterBodyComponent::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354822)

Комментарий исходника

```
Computes the raw wave perturbation of the water height only (simple version : faster computation)
```

<a id="sym-355961"></a>

## UWaterBodyComponent::GetWaveAttenuationFactor

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 501 · prototype

```
float UWaterBodyComponent::GetWaveAttenuationFactor(const FVector & InPosition,float InWaterDepth) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354823)

Комментарий исходника

```
Computes the attenuation factor to apply to the raw wave perturbation. Attenuates : normal/wave height/max wave height.
```

<a id="sym-355962"></a>

## UWaterBodyComponent::OnPostActorCreated

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 504 · function

```
void UWaterBodyComponent::OnPostActorCreated()
```

AST · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-355963"></a>

## UWaterBodyComponent::OnPostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 508 · prototype

```
void UWaterBodyComponent::OnPostEditChangeProperty(FOnWaterBodyChangedParams & InOutOnWaterBodyChangedParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354784)

Комментарий исходника

```
Called by UWaterBodyComponent::PostEditChangeProperty.
```

<a id="sym-355964"></a>

## UWaterBodyComponent::CheckForErrors

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 511 · prototype

```
void UWaterBodyComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-0355.md#sym-354786)

Комментарий исходника

```
Validates this component's data
```

<a id="sym-355965"></a>

## UWaterBodyComponent::CheckWaterBodyStatus

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 513 · prototype

```
TArray<TSharedRef<FTokenizedMessage>> UWaterBodyComponent::CheckWaterBodyStatus()
```

[Разбор связанной реализации](symbols-0355.md#sym-354785)

<a id="sym-355966"></a>

## UWaterBodyComponent::GetWaterSpriteTextureName

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 515 · function

```
const TCHAR * UWaterBodyComponent::GetWaterSpriteTextureName() const
```

Возвращает результат TEXT с аргументами "/Water/Icons/WaterSprite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–515

```
515 Возвращает TEXT("/Water/Icons/WaterSprite")
```

<a id="sym-355967"></a>

## UWaterBodyComponent::IsIconVisible

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 517 · function

```
bool UWaterBodyComponent::IsIconVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 517–517

```
517 Возвращает true
```

<a id="sym-355968"></a>

## UWaterBodyComponent::GetWaterSpriteLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 519 · function

```
FVector UWaterBodyComponent::GetWaterSpriteLocation() const
```

Возвращает результат GetComponentLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–519

```
519 Возвращает GetComponentLocation()
```

<a id="sym-355969"></a>

## UWaterBodyComponent::OnWaterBodyRenderDataUpdated

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 521 · prototype

```
void UWaterBodyComponent::OnWaterBodyRenderDataUpdated()
```

[Разбор связанной реализации](symbols-0355.md#sym-354828)

<a id="sym-355970"></a>

## UWaterBodyComponent::FixupEditorTransform

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 524 · prototype

```
void UWaterBodyComponent::FixupEditorTransform()
```

[Разбор связанной реализации](symbols-0355.md#sym-354831)

Комментарий исходника

```
Fixup any invalid transformations made to the water body in the editor that may have been made through the transform gizmo or property changes.
```

<a id="sym-355971"></a>

## UWaterBodyComponent::CheckAndAjustQueryFlags

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 527 · prototype

```
EWaterBodyQueryFlags UWaterBodyComponent::CheckAndAjustQueryFlags(EWaterBodyQueryFlags InQueryFlags) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354757)

<a id="sym-355972"></a>

## UWaterBodyComponent::UpdateSplineComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 528 · prototype

```
void UWaterBodyComponent::UpdateSplineComponent()
```

[Разбор связанной реализации](symbols-0355.md#sym-354803)

<a id="sym-355973"></a>

## UWaterBodyComponent::UpdateExclusionVolumes

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 529 · prototype

```
void UWaterBodyComponent::UpdateExclusionVolumes()
```

[Разбор связанной реализации](symbols-0355.md#sym-354745)

<a id="sym-355974"></a>

## UWaterBodyComponent::UpdateWaterHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 530 · prototype

```
bool UWaterBodyComponent::UpdateWaterHeight()
```

[Разбор связанной реализации](symbols-0355.md#sym-354773)

<a id="sym-355975"></a>

## UWaterBodyComponent::CreateOrUpdateWaterMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 531 · prototype

```
void UWaterBodyComponent::CreateOrUpdateWaterMID()
```

[Разбор связанной реализации](symbols-0355.md#sym-354774)

<a id="sym-355976"></a>

## UWaterBodyComponent::CreateOrUpdateWaterStaticMeshMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 532 · prototype

```
void UWaterBodyComponent::CreateOrUpdateWaterStaticMeshMID()
```

[Разбор связанной реализации](symbols-0355.md#sym-354777)

<a id="sym-355977"></a>

## UWaterBodyComponent::CreateOrUpdateUnderwaterPostProcessMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 533 · prototype

```
void UWaterBodyComponent::CreateOrUpdateUnderwaterPostProcessMID()
```

[Разбор связанной реализации](symbols-0355.md#sym-354775)

<a id="sym-355978"></a>

## UWaterBodyComponent::CreateOrUpdateWaterInfoMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 534 · prototype

```
void UWaterBodyComponent::CreateOrUpdateWaterInfoMID()
```

[Разбор связанной реализации](symbols-0355.md#sym-354776)

<a id="sym-355979"></a>

## UWaterBodyComponent::PrepareCurrentPostProcessSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 535 · prototype

```
void UWaterBodyComponent::PrepareCurrentPostProcessSettings()
```

[Разбор связанной реализации](symbols-0355.md#sym-354778)

<a id="sym-355980"></a>

## UWaterBodyComponent::ApplyNavigationSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 536 · prototype

```
void UWaterBodyComponent::ApplyNavigationSettings()
```

[Разбор связанной реализации](symbols-0355.md#sym-354797)

<a id="sym-355981"></a>

## UWaterBodyComponent::ApplyCollisionSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 537 · prototype

```
void UWaterBodyComponent::ApplyCollisionSettings()
```

[Разбор связанной реализации](symbols-0355.md#sym-354796)

<a id="sym-355982"></a>

## UWaterBodyComponent::RequestGPUWaveDataUpdate

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 538 · prototype

```
void UWaterBodyComponent::RequestGPUWaveDataUpdate()
```

[Разбор связанной реализации](symbols-0355.md#sym-354798)

<a id="sym-355983"></a>

## UWaterBodyComponent::GetTransientMIDFlags

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 539 · prototype

```
EObjectFlags UWaterBodyComponent::GetTransientMIDFlags() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354771)

<a id="sym-355984"></a>

## UWaterBodyComponent::DeprecateData

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 540 · prototype

```
void UWaterBodyComponent::DeprecateData()
```

[Разбор связанной реализации](symbols-0355.md#sym-354808)

<a id="sym-355985"></a>

## UWaterBodyComponent::Serialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 542 · prototype

```
void UWaterBodyComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0355.md#sym-354805)

<a id="sym-355986"></a>

## UWaterBodyComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 543 · prototype

```
void UWaterBodyComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354806)

<a id="sym-355987"></a>

## UWaterBodyComponent::OnComponentDestroyed

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 544 · prototype

```
void UWaterBodyComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0355.md#sym-354809)

<a id="sym-355988"></a>

## UWaterBodyComponent::OnComponentCollisionSettingsChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 545 · prototype

```
void UWaterBodyComponent::OnComponentCollisionSettingsChanged(bool bUpdateOverlaps)
```

[Разбор связанной реализации](symbols-0355.md#sym-354810)

<a id="sym-355989"></a>

## UWaterBodyComponent::OnGenerateOverlapEventsChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 546 · prototype

```
void UWaterBodyComponent::OnGenerateOverlapEventsChanged()
```

[Разбор связанной реализации](symbols-0355.md#sym-354811)

<a id="sym-355990"></a>

## UWaterBodyComponent::GetResourceSizeEx

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 547 · prototype

```
void UWaterBodyComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0355.md#sym-354812)

<a id="sym-355991"></a>

## UWaterBodyComponent::PreEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 550 · prototype

```
void UWaterBodyComponent::PreEditUndo()
```

[Разбор связанной реализации](symbols-0355.md#sym-354781)

<a id="sym-355992"></a>

## UWaterBodyComponent::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 551 · prototype

```
void UWaterBodyComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0355.md#sym-354782)

<a id="sym-355993"></a>

## UWaterBodyComponent::PostEditImport

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 552 · prototype

```
void UWaterBodyComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0355.md#sym-354783)

<a id="sym-355994"></a>

## UWaterBodyComponent::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 553 · prototype

```
void UWaterBodyComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354787)

<a id="sym-355995"></a>

## UWaterBodyComponent::OnWaterSplineDataChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 554 · prototype

```
void UWaterBodyComponent::OnWaterSplineDataChanged(const FOnWaterSplineDataChangedParams & InParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354788)

<a id="sym-355996"></a>

## UWaterBodyComponent::RegisterOnUpdateWavesData

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 555 · prototype

```
void UWaterBodyComponent::RegisterOnUpdateWavesData(UWaterWavesBase * InWaterWaves,bool bRegister)
```

[Разбор связанной реализации](symbols-0355.md#sym-354789)

<a id="sym-355997"></a>

## UWaterBodyComponent::OnWavesDataUpdated

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 556 · prototype

```
void UWaterBodyComponent::OnWavesDataUpdated(UWaterWavesBase * InWaterWaves,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-0355.md#sym-354790)

<a id="sym-355998"></a>

## UWaterBodyComponent::OnWaterSplineMetadataChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 557 · prototype

```
void UWaterBodyComponent::OnWaterSplineMetadataChanged(const FOnWaterSplineMetadataChangedParams & InParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354791)

<a id="sym-355999"></a>

## UWaterBodyComponent::RegisterOnChangeWaterSplineData

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 558 · prototype

```
void UWaterBodyComponent::RegisterOnChangeWaterSplineData(bool bRegister)
```

[Разбор связанной реализации](symbols-0355.md#sym-354792)

<a id="sym-356000"></a>

## UWaterBodyComponent::CreateWaterSpriteComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 560 · prototype

```
void UWaterBodyComponent::CreateWaterSpriteComponent()
```

[Разбор связанной реализации](symbols-0355.md#sym-354832)

