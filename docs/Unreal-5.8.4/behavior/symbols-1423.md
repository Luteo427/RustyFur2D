# Записи 1422001–1423000

[По модулям](README.md) · [Предыдущий том](symbols-1422.md) · [Следующий том](symbols-1424.md)

<a id="sym-1422001"></a>

## FGeometryCollectionSceneProxy::GetMaterial

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 334 · prototype

```
FMaterialRenderProxy * FGeometryCollectionSceneProxy::GetMaterial(FMeshElementCollector & Collector,int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421912)

Комментарий исходника

```
Get material proxy from material ID
```

<a id="sym-1422002"></a>

## FGeometryCollectionSceneProxy::GetVertexFactory

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 336 · prototype

```
FVertexFactory const * FGeometryCollectionSceneProxy::GetVertexFactory() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421913)

Комментарий исходника

```
Get the standard or debug vertex factory dependent on current state.
```

<a id="sym-1422003"></a>

## FGeometryCollectionSceneProxy::ShowCollisionMeshes

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 339 · prototype

```
bool FGeometryCollectionSceneProxy::ShowCollisionMeshes(const FEngineShowFlags & EngineShowFlags) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421914)

<a id="sym-1422004"></a>

## FNaniteGeometryCollectionSceneProxy::FNaniteGeometryCollectionSceneProxy

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 348 · prototype

```
FNaniteGeometryCollectionSceneProxy::FNaniteGeometryCollectionSceneProxy(UGeometryCollectionComponent * Component)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421922)

<a id="sym-1422005"></a>

## FNaniteGeometryCollectionSceneProxy::~FNaniteGeometryCollectionSceneProxy

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 349 · prototype

```
FNaniteGeometryCollectionSceneProxy::~FNaniteGeometryCollectionSceneProxy()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421923)

<a id="sym-1422006"></a>

## FNaniteGeometryCollectionSceneProxy::CreateRenderThreadResources

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 353 · prototype

```
void FNaniteGeometryCollectionSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421924)

Комментарий исходника

```
FPrimitiveSceneProxy interface.
```

<a id="sym-1422007"></a>

## FNaniteGeometryCollectionSceneProxy::DestroyRenderThreadResources

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 354 · prototype

```
void FNaniteGeometryCollectionSceneProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421925)

<a id="sym-1422008"></a>

## FNaniteGeometryCollectionSceneProxy::GetPreSkinnedLocalBounds

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 355 · prototype

```
void FNaniteGeometryCollectionSceneProxy::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421927)

<a id="sym-1422009"></a>

## FNaniteGeometryCollectionSceneProxy::GetTypeHash

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 356 · prototype

```
SIZE_T FNaniteGeometryCollectionSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421926)

<a id="sym-1422010"></a>

## FNaniteGeometryCollectionSceneProxy::GetViewRelevance

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 357 · prototype

```
FPrimitiveViewRelevance FNaniteGeometryCollectionSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421928)

<a id="sym-1422011"></a>

## FNaniteGeometryCollectionSceneProxy::GetDynamicMeshElements

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 358 · prototype

```
void FNaniteGeometryCollectionSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421939)

<a id="sym-1422012"></a>

## FNaniteGeometryCollectionSceneProxy::CreateHitProxies

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 360 · prototype

```
HHitProxy * FNaniteGeometryCollectionSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421929)

<a id="sym-1422013"></a>

## FNaniteGeometryCollectionSceneProxy::DrawStaticElements

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 362 · prototype

```
void FNaniteGeometryCollectionSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421930)

<a id="sym-1422014"></a>

## FNaniteGeometryCollectionSceneProxy::GetMemoryFootprint

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 364 · function

```
uint32 FNaniteGeometryCollectionSceneProxy::GetMemoryFootprint() const
```

AST · строки 364–364

```
364 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1422015"></a>

## FNaniteGeometryCollectionSceneProxy::GetAllocatedSize

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 365 · prototype

```
uint32 FNaniteGeometryCollectionSceneProxy::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421931)

<a id="sym-1422016"></a>

## FNaniteGeometryCollectionSceneProxy::GetResourceMeshInfo

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 368 · prototype

```
Nanite::FResourceMeshInfo FNaniteGeometryCollectionSceneProxy::GetResourceMeshInfo() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421932)

Комментарий исходника

```
FSceneProxyBase interface.
```

<a id="sym-1422017"></a>

## FNaniteGeometryCollectionSceneProxy::GetResourcePrimitiveInfo

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 369 · prototype

```
Nanite::FResourcePrimitiveInfo FNaniteGeometryCollectionSceneProxy::GetResourcePrimitiveInfo() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421933)

<a id="sym-1422018"></a>

## FNaniteGeometryCollectionSceneProxy::SetDynamicData_RenderThread

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 372 · prototype

```
void FNaniteGeometryCollectionSceneProxy::SetDynamicData_RenderThread(FRHICommandListBase & RHICmdList,FGeometryCollectionDynamicData * NewDynamicData,const FMatrix & PrimitiveLocalToWorld)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421935)

Комментарий исходника

```
Called on render thread to setup dynamic geometry for rendering
```

<a id="sym-1422019"></a>

## FNaniteGeometryCollectionSceneProxy::FlushGPUSceneUpdate_GameThread

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 374 · prototype

```
void FNaniteGeometryCollectionSceneProxy::FlushGPUSceneUpdate_GameThread()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421936)

<a id="sym-1422020"></a>

## FNaniteGeometryCollectionSceneProxy::SetRequiresGPUSceneUpdate_RenderThread

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 376 · function

```
void FNaniteGeometryCollectionSceneProxy::SetRequiresGPUSceneUpdate_RenderThread(bool bRequireUpdate)
```

Выполняет присваивание bRequiresGPUSceneUpdate из bRequireUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 376–379

```
378 Записывает в bRequiresGPUSceneUpdate значение bRequireUpdate
```

<a id="sym-1422021"></a>

## FNaniteGeometryCollectionSceneProxy::GetRequiresGPUSceneUpdate_RenderThread

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 381 · function

```
bool FNaniteGeometryCollectionSceneProxy::GetRequiresGPUSceneUpdate_RenderThread() const
```

AST · строки 381–384

```
383 Возвращает bRequiresGPUSceneUpdate
```

<a id="sym-1422022"></a>

## FNaniteGeometryCollectionSceneProxy::GetLCIs

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 386 · function

```
void FNaniteGeometryCollectionSceneProxy::GetLCIs(FLCIArray & LCIs)
```

AST · строки 386–390

```
388 Объявляет — FLightCacheInterface* LCI = &EmptyLightCacheInfo;
389 Вызывает LCIs.Add(LCI)
```

<a id="sym-1422023"></a>

## FNaniteGeometryCollectionSceneProxy::IsRayTracingRelevant

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 393 · function

```
bool FNaniteGeometryCollectionSceneProxy::IsRayTracingRelevant() const
```

Возвращает результат FGeometryCollectionSceneProxyBase::IsRayTracingRelevant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–393

```
393 Возвращает FGeometryCollectionSceneProxyBase::IsRayTracingRelevant()
```

<a id="sym-1422024"></a>

## FNaniteGeometryCollectionSceneProxy::IsRayTracingStaticRelevant

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 394 · function

```
bool FNaniteGeometryCollectionSceneProxy::IsRayTracingStaticRelevant() const
```

Возвращает результат FGeometryCollectionSceneProxyBase::IsRayTracingStaticRelevant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает FGeometryCollectionSceneProxyBase::IsRayTracingStaticRelevant()
```

<a id="sym-1422025"></a>

## FNaniteGeometryCollectionSceneProxy::HasRayTracingRepresentation

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 395 · function

```
bool FNaniteGeometryCollectionSceneProxy::HasRayTracingRepresentation() const
```

Возвращает результат FGeometryCollectionSceneProxyBase::HasRayTracingRepresentation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–395

```
395 Возвращает FGeometryCollectionSceneProxyBase::HasRayTracingRepresentation()
```

<a id="sym-1422026"></a>

## FNaniteGeometryCollectionSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 396 · function

```
void FNaniteGeometryCollectionSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 396–396

```
396 Возвращает FGeometryCollectionSceneProxyBase::GetDynamicRayTracingInstances(Collector, GetLocalToWorld(), GetUniformBuffer(), bAnyMaterialHasWorldPositionOffset)
```

<a id="sym-1422027"></a>

## FNaniteGeometryCollectionSceneProxy::GetRayTracingPrimitiveFlags

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 397 · prototype

```
ERayTracingPrimitiveFlags FNaniteGeometryCollectionSceneProxy::GetRayTracingPrimitiveFlags()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421940)

<a id="sym-1422028"></a>

## FNaniteGeometryCollectionSceneProxy::GetStaticRayTracingInstances

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 398 · function

```
void FNaniteGeometryCollectionSceneProxy::GetStaticRayTracingInstances(FStaticRayTracingInstances & OutRayTracingInstances)
```

AST · строки 398–398

```
398 Возвращает FGeometryCollectionSceneProxyBase::GetStaticRayTracingInstances(OutRayTracingInstances, GetUniformBuffer())
```

<a id="sym-1422029"></a>

## FNaniteGeometryCollectionSceneProxy::GetRayTracingGeometryGroupHandle

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 399 · function

```
RayTracing::FGeometryGroupHandle FNaniteGeometryCollectionSceneProxy::GetRayTracingGeometryGroupHandle() const
```

Возвращает результат FGeometryCollectionSceneProxyBase::GetRayTracingGeometryGroupHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–399

```
399 Возвращает FGeometryCollectionSceneProxyBase::GetRayTracingGeometryGroupHandle()
```

<a id="sym-1422030"></a>

## FNaniteGeometryCollectionSceneProxy::FEmptyLightCacheInfo::GetInteraction

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 432 · prototype

```
FLightInteraction FNaniteGeometryCollectionSceneProxy::FEmptyLightCacheInfo::GetInteraction(const FLightSceneProxy * LightSceneProxy) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421946)

Комментарий исходника

```
FLightCacheInterface.
```

<a id="sym-1422031"></a>

## FNaniteGeometryCollectionSceneProxy::UpdateInstanceSceneDataBuffers

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 436 · prototype

```
void FNaniteGeometryCollectionSceneProxy::UpdateInstanceSceneDataBuffers(const FMatrix & PrimitiveLocalToWorld)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421934)

<a id="sym-1422032"></a>

## FNaniteGeometryCollectionSceneProxy::ShowCollisionMeshes

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/GeometryCollectionSceneProxy.h, строка 438 · prototype

```
bool FNaniteGeometryCollectionSceneProxy::ShowCollisionMeshes(const FEngineShowFlags & EngineShowFlags) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421938)

<a id="sym-1422033"></a>

## FPhysicsAssetSimulationUtil::BuildParams

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/PhysicsAssetSimulation.cpp, строка 29 · function

```
void FPhysicsAssetSimulationUtil::BuildParams(const UObject * Caller,const AActor * OwningActor,const USkeletalMeshComponent * SkelMeshComponent,const UPhysicsAsset * PhysicsAsset,FSkeletalMeshPhysicsProxyParams & Params)
```

AST · строки 29–371

```
31 Записывает в Params.LocalToWorld значение Params.InitialTransform = OwningActor->GetTransform()
33 Объявляет — FVector ActorOriginVec, ActorBoxExtentVec;
34 Вызывает OwningActor->GetActorBounds(true, ActorOriginVec, ActorBoxExtentVec)
35 Объявляет — Chaos::FVec3 ActorOrigin(ActorOriginVec);
36 Объявляет — Chaos::FVec3 ActorBoxExtent(ActorBoxExtentVec);
38 Объявляет — const USkeletalMesh* SkeletalMesh = SkelMeshComponent->GetSkeletalMeshAsset();
39 Если (!SkeletalMesh)
41   Завершает вызов без значения
44 Объявляет — const USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
45 Объявляет — const FSkeletalMeshRenderData* SkelMeshRenderData = SkeletalMesh->GetResourceForRendering();
46 Если (!PhysicsAsset || !Skeleton || !SkelMeshRenderData || !SkelMeshRenderData->LODRenderData.Num())
48   Завершает вызов без значения
51 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Skeleton->GetReferenceSkeleton();
52 Объявляет — const TArray<FBoneIndexType>& SkeletalBoneMap = SkelMeshRenderData->LODRenderData[0].RenderSections[0].BoneMap;
54 Объявляет — const TArray<USkeletalBodySetup*> &SkeletalBodySetups = PhysicsAsset->SkeletalBodySetups;
55 Вызывает Params.BoneHierarchy.InitPreAdd(SkeletalBodySetups.Num())
57 Объявляет — TArray<int32> ParentIds;
59 Перебор — for (USkeletalBodySetup* Setup : SkeletalBodySetups)
61   Если (!Setup)
62     Переходит к следующей итерации — continue;
64   Объявляет — TUniquePtr<FAnalyticImplicitGroup> AnalyticShapeGroup( new FAnalyticImplicitGroup( Setup->BoneName, ReferenceSkeleton.FindBoneIndex(Setup->BoneName)));
68   Вызывает check(ReferenceSkeleton.IsValidIndex(AnalyticShapeGroup->GetBoneIndex()))
74   Объявляет — FTransform InitialBoneWorldXf = FTransform::Identity;
75   Если (ReferenceSkeleton.IsValidIndex(AnalyticShapeGroup->GetBoneIndex()))
77     Объявляет — int32 BoneId = AnalyticShapeGroup->GetBoneIndex();
78     Объявляет — int32 ParentId = ReferenceSkeleton.GetParentIndex(BoneId);
79     Вызывает AnalyticShapeGroup->SetParentBoneIndex(ParentId)
80     Записывает в AnalyticShapeGroup->RefBoneXf значение ReferenceSkeleton.GetRefBonePose()[BoneId]
81     Вызывает ParentIds.AddUnique(ParentId)
83     Записывает в InitialBoneWorldXf значение AnalyticShapeGroup->RefBoneXf
84     Цикл с условием — while (ParentId != INDEX_NONE)
86       Обновляет InitialBoneWorldXf операцией *= с ReferenceSkeleton.GetRefBonePose()[ParentId]
87       Записывает в ParentId значение ReferenceSkeleton.GetParentIndex(ParentId)
89     Обновляет InitialBoneWorldXf операцией *= с Params.InitialTransform
91   Объявляет — const Chaos::FVec3 Scale3D = InitialBoneWorldXf.GetScale3D();
96   Выбор ветви — switch (Setup->PhysicsType)
98     Ветка EPhysicsType::PhysType_Default
99       Вызывает AnalyticShapeGroup->SetRigidBodyState(EObjectStateTypeEnum::Chaos_Object_UserDefined)
100       Выходит из ближайшего цикла или switch — break;
101     Ветка EPhysicsType::PhysType_Kinematic
102       Вызывает AnalyticShapeGroup->SetRigidBodyState(EObjectStateTypeEnum::Chaos_Object_Kinematic)
103       Выходит из ближайшего цикла или switch — break;
104     Ветка EPhysicsType::PhysType_Simulated
105       Вызывает AnalyticShapeGroup->SetRigidBodyState(EObjectStateTypeEnum::Chaos_Object_Dynamic)
106       Выходит из ближайшего цикла или switch — break;
113   Объявляет — FKAggregateGeom& AggGeom = Setup->AggGeom;
114   Объявляет — const TArray<FKSphereElem> &FKSphereElems = AggGeom.SphereElems;
115   Объявляет — const TArray<FKBoxElem> &FKBoxElems = AggGeom.BoxElems;
116   Объявляет — const TArray<FKSphylElem> &FKSphylElems = AggGeom.SphylElems;
117   Объявляет — const TArray<FKTaperedCapsuleElem> &FKTaperedCapsuleElems = AggGeom.TaperedCapsuleElems;
118   Объявляет — const TArray<FKConvexElem> &FKConvexElems = AggGeom.ConvexElems;
120   Объявляет — const int32 NumElems = FKSphereElems.Num() + FKBoxElems.Num() + FKSphylElems.Num() + FKTaperedCapsuleElems.Num() + FKConvexElems.Num();
121   Объявляет — const int32 NumImplicits = NumElems + FKTaperedCapsuleElems.Num() * 2;
123   Объявляет — const bool DoCollisionGeom = Params.CollisionType == ECollisionTypeEnum::Chaos_Surface_Volumetric;
124   Вызывает AnalyticShapeGroup->Init(NumImplicits, DoCollisionGeom)
127   Если (const int32 NumSpheres = FKSphereElems.Num() + FKTaperedCapsuleElems.Num() * 2)
129     Вызывает AnalyticShapeGroup->Spheres.Reserve(NumSpheres)
130     Перебор — for (const FKSphereElem &Elem : FKSphereElems)
133       Вызывает check(FMath::Abs(Scale3D[0] - Scale3D[1]) < KINDA_SMALL_NUMBER && FMath::Abs(Scale3D[0] - Scale3D[2]) < KINDA_SMALL_NUMBER)
135       Объявляет — const Chaos::FReal Radius = Elem.Radius * Scale3D[0];
136       Если (Radius < SMALL_NUMBER)
137         Переходит к следующей итерации — continue;
138       Объявляет — const FTransform Xf = Elem.GetTransform();
141       Вызывает AnalyticShapeGroup->Add( Xf, new Chaos::FSphere(Chaos::FVec3(0), Radius))
145       Вызывает UE_LOGF(USkeletalMeshSimulationComponentLogging, Log, "USkeletalMeshSimulationComponent::OnCreatePhysicsState() - Caller: %p Actor: '%ls' - " "ADDED SPHERE", Caller, &OwningActor->GetName()[0])
151   Если (const int32 NumBoxes = FKBoxElems.Num())
153     Вызывает AnalyticShapeGroup->Boxes.Reserve(NumBoxes)
154     Перебор — for (const FKBoxElem &Elem : FKBoxElems)
156       Объявляет — const FKBoxElem ScaledElem = Elem.GetFinalScaled(Scale3D, FTransform::Identity);
157       Если (ScaledElem.X < SMALL_NUMBER || ScaledElem.Y < SMALL_NUMBER || ScaledElem.Z < SMALL_NUMBER)
158         Переходит к следующей итерации — continue;
159       Объявляет — const FTransform Xf = Elem.GetTransform();
162       Объявляет — const FVector HalfExtents(ScaledElem.X / 2, ScaledElem.Y / 2, ScaledElem.Z / 2);
163       Вызывает AnalyticShapeGroup->Add( Xf, new Chaos::TBox<Chaos::FReal, 3>(-HalfExtents, HalfExtents))
167       Вызывает UE_LOGF(USkeletalMeshSimulationComponentLogging, Log, "USkeletalMeshSimulationComponent::OnCreatePhysicsState() - Caller: %p Actor: '%ls' - " "ADDED BOX - Extents: %g, %g, %g", Caller, &OwningActor->GetName()[0], ScaledElem.X, ScaledElem.Y, ScaledElem.Z)
173   Если (const int32 NumCapsules = FKSphylElems.Num())
176     Ветка препроцессора — #if 0
177       Вызывает AnalyticShapeGroup->Capsules.Reserve(NumCapsules)
178       Перебор — for (const FKSphylElem &Elem : FKSphylElems)
180         Объявляет — const Chaos::FReal Radius = Elem.GetScaledRadius(Scale3D);
181         Если (Radius < SMALL_NUMBER)
182           Переходит к следующей итерации — continue;
184         Объявляет — const FTransform Xf = Elem.GetTransform();
187         Объявляет — const Chaos::FReal HalfHeight = Elem.GetScaledHalfLength(Scale3D) - Radius;
188         Вызывает AnalyticShapeGroup->Add( Xf, new Chaos::FCapsule( Chaos::FVec3(0.f, 0.f, -HalfHeight), // Min Chaos::FVec3(0.f, 0.f, HalfHeight), // Max Radius))
195         Вызывает UE_LOGF(USkeletalMeshSimulationComponentLogging, Log, "USkeletalMeshSimulationComponent::OnCreatePhysicsState() - Caller: %p Actor: '%ls' - " "ADDED CAPSULE - height: %g radius: %g", Caller, &OwningActor->GetName()[0], HalfHeight * 2, Radius)
200     Вызывает AnalyticShapeGroup->Spheres.Reserve(NumCapsules)
201     Перебор — for (const FKSphylElem& Elem : FKSphylElems)
204       Вызывает check(FMath::Abs(Scale3D[0] - Scale3D[1]) < KINDA_SMALL_NUMBER && FMath::Abs(Scale3D[0] - Scale3D[2]) < KINDA_SMALL_NUMBER)
206       Объявляет — const Chaos::FReal Radius = Elem.Radius * Scale3D[0];
207       Если (Radius < SMALL_NUMBER)
208         Переходит к следующей итерации — continue;
209       Объявляет — const FTransform Xf = Elem.GetTransform();
212       Вызывает AnalyticShapeGroup->Add( Xf, new Chaos::FSphere(Chaos::FVec3(0), Radius))
216       Вызывает UE_LOGF(USkeletalMeshSimulationComponentLogging, Log, "USkeletalMeshSimulationComponent::OnCreatePhysicsState() - Caller: %p Actor: '%ls' - " "ADDED SPHERE", Caller, &OwningActor->GetName()[0])
222   Если (const int32 NumTaperedCapsules = FKTaperedCapsuleElems.Num())
224     Вызывает AnalyticShapeGroup->TaperedCylinders.Reserve(NumTaperedCapsules)
225     Перебор — for (const FKTaperedCapsuleElem &Elem : FKTaperedCapsuleElems)
227       Объявляет — float Radius0, Radius1;
228       Вызывает Elem.GetScaledRadii(Scale3D, Radius0, Radius1)
229       Если (Radius0 < SMALL_NUMBER && Radius1 < SMALL_NUMBER)
230         Переходит к следующей итерации — continue;
232       Объявляет — const FTransform Xf = Elem.GetTransform();
234       Объявляет — const Chaos::FReal HalfHeight = Elem.GetScaledCylinderLength(Scale3D) / 2;
235       Объявляет — const Chaos::FVec3 Pt(0, 0, HalfHeight);
236       Вызывает AnalyticShapeGroup->Add( Xf, new Chaos::FTaperedCylinder(-Pt, Pt, Radius0, Radius1))
240       Если (Radius0 > KINDA_SMALL_NUMBER)
242         Объявляет — FTransform SphereXf = FTransform(Elem.Center - Pt) * Xf;
243         Вызывает AnalyticShapeGroup->Add(SphereXf, new Chaos::FSphere(Chaos::FVec3(0), Radius0))
245       Если (Radius1 > KINDA_SMALL_NUMBER)
247         Объявляет — FTransform SphereXf = FTransform(Elem.Center + Pt) * Xf;
248         Вызывает AnalyticShapeGroup->Add(SphereXf, new Chaos::FSphere(Chaos::FVec3(0), Radius1))
251       Вызывает UE_LOG(USkeletalMeshSimulationComponentLogging, Log, TEXT("USkeletalMeshSimulationComponent::OnCreatePhysicsState() - Caller: %p Actor: '%s' - " "ADDED TAPERED CYLINDER"), Caller, &OwningActor->GetName()[0])
257   Если (const int32 NumConvexHulls = FKConvexElems.Num())
259     Вызывает AnalyticShapeGroup->ConvexHulls.Reserve(NumConvexHulls)
260     Перебор — for (const FKConvexElem &Elem : FKConvexElems)
262       Объявляет — const int32 NumPoints = Elem.VertexData.Num();
263       Если (NumPoints < 4)
264         Переходит к следующей итерации — continue;
267       Объявляет — FTransform Xf = Elem.GetTransform();
268       Вызывает Xf.SetScale3D( FVector(Scale3D[0] * Xf.GetScale3D()[0], Scale3D[1] * Xf.GetScale3D()[1], Scale3D[2] * Xf.GetScale3D()[2]))
273       Объявляет — TArray<Chaos::FVec3> Points;
274       Вызывает Points.SetNumUninitialized(NumPoints)
275       Объявляет — FBox Bounds(ForceInitToZero);
276       Цикл — for (int32 i = 0; i < NumPoints; i++)
278         Записывает в Points[i] значение Elem.VertexData[i]
279         Обновляет Bounds операцией += с Points[i]
283       Вызывает CHAOS_ENSURE(false)
286   Вызывает Params.BoneHierarchy.Add(MoveTemp(AnalyticShapeGroup))
290 Объявляет — int32 Index = 0;
291 Цикл — for (; Index < ParentIds.Num(); Index++)
293   Объявляет — const int32 ParentId = ParentIds[Index];
294   Если (ParentId != INDEX_NONE)
296     Если (!Params.BoneHierarchy.HasBoneIndex(ParentId))
298       Вызывает check(ReferenceSkeleton.IsValidIndex(ParentId))
300       Объявляет — TUniquePtr<FAnalyticImplicitGroup> AnalyticShapeGroup( new FAnalyticImplicitGroup( ReferenceSkeleton.GetBoneName(ParentId), ParentId));
304       Объявляет — const int32 NewParentId = ReferenceSkeleton.GetParentIndex(ParentId);
305       Вызывает AnalyticShapeGroup->SetParentBoneIndex(NewParentId)
307       Вызывает Params.BoneHierarchy.Add(MoveTemp(AnalyticShapeGroup))
309       Вызывает UE_LOGF(USkeletalMeshSimulationComponentLogging, Log, "USkeletalMeshSimulationComponent::OnCreatePhysicsState() - Caller: %p Actor: '%ls' - " "ADDED PARENT BONE", Caller, &OwningActor->GetName()[0])
313       Если (NewParentId != INDEX_NONE)
315         Вызывает ParentIds.AddUnique(NewParentId)
320 Вызывает check(Index == ParentIds.Num())
323 Вызывает Params.BoneHierarchy.InitPostAdd()
326 Вызывает Params.BoneHierarchy.PrepareForUpdate()
327 Вызывает Params.BoneHierarchy.SetActorWorldSpaceTransform(OwningActor->GetTransform())
328 Объявляет — const TArray<int32>& BoneIndices = Params.BoneHierarchy.GetBoneIndices();
329 Перебор — for (const int32 BoneIndex : BoneIndices)
343   Объявляет — FTransform BoneXf = FTransform::Identity;
344   Объявляет — int32 TmpBoneIndex = BoneIndex;
345   Объявляет — int32 SocketIndex = INDEX_NONE;
346   Если (USkeletalMeshSocket const* Socket = SkelMeshComponent->GetSkeletalMeshAsset()->FindSocketInfo( Params.BoneHierarchy.GetAnalyticShapeGroup(BoneIndex)->GetBoneName(), BoneXf, TmpBoneIndex, SocketIndex))
353     Вызывает Params.BoneHierarchy.SetSocketIndexForBone(BoneIndex, SocketIndex)
355   Иначе
357     Вызывает Params.BoneHierarchy.SetAnimLocalSpaceTransform( BoneIndex, SkelMeshComponent->GetSocketTransform( Params.BoneHierarchy.GetAnalyticShapeGroup(BoneIndex)->GetBoneName(), ERelativeTransformSpace::RTS_ParentBoneSpace))
364 Вызывает Params.BoneHierarchy.PrepareAnimWorldSpaceTransforms()
366 Вызывает UE_LOGF(USkeletalMeshSimulationComponentLogging, Log, "USkeletalMeshSimulationComponent::OnCreatePhysicsState() - Caller: %p Actor: '%ls' - " "Bone hierarchy, num shape groups: %d", Caller, &OwningActor->GetName()[0], Params.BoneHierarchy.GetAnalyticShapeGroups().Num())
```

<a id="sym-1422034"></a>

## FPhysicsAssetSimulationUtil::UpdateAnimState

Source/Runtime/Experimental/GeometryCollectionEngine/Private/GeometryCollection/PhysicsAssetSimulation.cpp, строка 373 · function

```
bool FPhysicsAssetSimulationUtil::UpdateAnimState(const UObject * Caller,const AActor * OwningActor,const USkeletalMeshComponent * SkelMeshComponent,const float Dt,FSkeletalMeshPhysicsProxyParams & Params)
```

AST · строки 373–433

```
375 Объявляет — int32 UpdatedBones = 0;
377 Объявляет — const USkeletalMesh* SkeletalMesh = SkelMeshComponent->GetSkeletalMeshAsset();
379 Если (!SkeletalMesh)
381   Возвращает false
384 Объявляет — const FSkeletalMeshRenderData* SkelMeshRenderData = SkeletalMesh->GetResourceForRendering();
385 Если (!SkelMeshRenderData || !SkelMeshRenderData->LODRenderData.Num())
387   Возвращает false
398 Вызывает Params.BoneHierarchy.PrepareForUpdate()
401 Вызывает Params.BoneHierarchy.SetActorWorldSpaceTransform(OwningActor->GetTransform())
406 Объявляет — TArray<FTransform> BoneSpaceTransforms = const_cast<USkeletalMeshComponent*>(SkelMeshComponent)->GetBoneSpaceTransforms();
407 Объявляет — const TArray<int32>& BoneIndices = Params.BoneHierarchy.GetBoneIndices();
408 Перебор — for (const int32 BoneIndex : BoneIndices)
410   Если (BoneSpaceTransforms.IsValidIndex(BoneIndex))
412     Объявляет — const int32 SocketIndex = Params.BoneHierarchy.GetSocketIndexForBone(BoneIndex);
413     Если (SocketIndex != INDEX_NONE)
415       Объявляет — USkeletalMeshSocket *Socket = SkelMeshComponent->GetSkeletalMeshAsset()->GetSocketByIndex(SocketIndex);
416       Вызывает Params.BoneHierarchy.SetAnimLocalSpaceTransform( BoneIndex, Socket->GetSocketLocalTransform())
420     Иначе
422       Вызывает Params.BoneHierarchy.SetAnimLocalSpaceTransform( BoneIndex, SkelMeshComponent->GetSocketTransform( Params.BoneHierarchy.GetAnalyticShapeGroup(BoneIndex)->GetBoneName(), ERelativeTransformSpace::RTS_ParentBoneSpace))
428     Операция — UpdatedBones++
432 Возвращает (UpdatedBones > 0)
```

<a id="sym-1422035"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 23 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnChaosCollisionEvents,const TArray<FChaosCollisionEventData> &,CollisionEvents)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChaosCollisionEvents,const TArray<FChaosCollisionEventData> &,CollisionEvents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1422036"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 28 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnChaosBreakingEvents,const TArray<FChaosBreakingEventData> &,BreakingEvents)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChaosBreakingEvents,const TArray<FChaosBreakingEventData> &,BreakingEvents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1422037"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 33 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnChaosTrailingEvents,const TArray<FChaosTrailingEventData> &,TrailingEvents)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChaosTrailingEvents,const TArray<FChaosTrailingEventData> &,TrailingEvents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1422038"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 38 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnChaosRemovalEvents,const TArray<FChaosRemovalEventData> &,RemovalEvents)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChaosRemovalEvents,const TArray<FChaosRemovalEventData> &,RemovalEvents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1422039"></a>

## UChaosDestructionListener::PostEditChangeProperty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 50 · prototype

```
void UChaosDestructionListener::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421066)

<a id="sym-1422040"></a>

## UChaosDestructionListener::BeginPlay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 55 · prototype

```
void UChaosDestructionListener::BeginPlay()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421069)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-1422041"></a>

## UChaosDestructionListener::EndPlay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 56 · prototype

```
void UChaosDestructionListener::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421070)

<a id="sym-1422042"></a>

## UChaosDestructionListener::TickComponent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 57 · prototype

```
void UChaosDestructionListener::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421071)

<a id="sym-1422043"></a>

## UChaosDestructionListener::AddChaosSolverActor

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 102 · prototype

```
void UChaosDestructionListener::AddChaosSolverActor(AChaosSolverActor * ChaosSolverActor)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421072)

Комментарий исходника

```
Dynamically adds a chaos solver to the listener
```

<a id="sym-1422044"></a>

## UChaosDestructionListener::RemoveChaosSolverActor

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 106 · prototype

```
void UChaosDestructionListener::RemoveChaosSolverActor(AChaosSolverActor * ChaosSolverActor)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421073)

Комментарий исходника

```
Dynamically removes a chaos solver from the listener
```

<a id="sym-1422045"></a>

## UChaosDestructionListener::AddGeometryCollectionActor

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 110 · prototype

```
void UChaosDestructionListener::AddGeometryCollectionActor(AGeometryCollectionActor * GeometryCollectionActor)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421074)

Комментарий исходника

```
Dynamically adds a chaos solver to the listener
```

<a id="sym-1422046"></a>

## UChaosDestructionListener::RemoveGeometryCollectionActor

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 114 · prototype

```
void UChaosDestructionListener::RemoveGeometryCollectionActor(AGeometryCollectionActor * GeometryCollectionActor)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421075)

Комментарий исходника

```
Dynamically removes a chaos solver from the listener
```

<a id="sym-1422047"></a>

## UChaosDestructionListener::SetCollisionEventRequestSettings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 118 · prototype

```
void UChaosDestructionListener::SetCollisionEventRequestSettings(const FChaosCollisionEventRequestSettings & InSettings)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421076)

Комментарий исходника

```
Sets collision event request settings dynamically
```

<a id="sym-1422048"></a>

## UChaosDestructionListener::SetBreakingEventRequestSettings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 122 · prototype

```
void UChaosDestructionListener::SetBreakingEventRequestSettings(const FChaosBreakingEventRequestSettings & InSettings)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421077)

Комментарий исходника

```
Sets breaking event request settings dynamically
```

<a id="sym-1422049"></a>

## UChaosDestructionListener::SetTrailingEventRequestSettings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 126 · prototype

```
void UChaosDestructionListener::SetTrailingEventRequestSettings(const FChaosTrailingEventRequestSettings & InSettings)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421078)

Комментарий исходника

```
Sets trailing event request settings dynamically
```

<a id="sym-1422050"></a>

## UChaosDestructionListener::SetRemovalEventRequestSettings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 130 · prototype

```
void UChaosDestructionListener::SetRemovalEventRequestSettings(const FChaosRemovalEventRequestSettings & InSettings)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421079)

Комментарий исходника

```
Sets removal event request settings dynamically
```

<a id="sym-1422051"></a>

## UChaosDestructionListener::SetCollisionEventEnabled

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 134 · prototype

```
void UChaosDestructionListener::SetCollisionEventEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421080)

Комментарий исходника

```
Enables or disables collision event listening
```

<a id="sym-1422052"></a>

## UChaosDestructionListener::SetBreakingEventEnabled

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 138 · prototype

```
void UChaosDestructionListener::SetBreakingEventEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421081)

Комментарий исходника

```
Enables or disables breaking event listening
```

<a id="sym-1422053"></a>

## UChaosDestructionListener::SetTrailingEventEnabled

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 142 · prototype

```
void UChaosDestructionListener::SetTrailingEventEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421082)

Комментарий исходника

```
Enables or disables trailing event listening
```

<a id="sym-1422054"></a>

## UChaosDestructionListener::SetRemovalEventEnabled

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 146 · prototype

```
void UChaosDestructionListener::SetRemovalEventEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421083)

Комментарий исходника

```
Enables or disables removal event listening
```

<a id="sym-1422055"></a>

## UChaosDestructionListener::IsEventListening

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 150 · prototype

```
bool UChaosDestructionListener::IsEventListening() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421067)

Комментарий исходника

```
Returns if the destruction listener is listening to any events
```

<a id="sym-1422056"></a>

## UChaosDestructionListener::SortCollisionEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 170 · prototype

```
void UChaosDestructionListener::SortCollisionEvents(TArray<FChaosCollisionEventData> & CollisionEvents,EChaosCollisionSortMethod SortMethod)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421084)

Комментарий исходника

```
Sorts collision events according to the given sort method
```

<a id="sym-1422057"></a>

## UChaosDestructionListener::SortBreakingEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 174 · prototype

```
void UChaosDestructionListener::SortBreakingEvents(TArray<FChaosBreakingEventData> & BreakingEvents,EChaosBreakingSortMethod SortMethod)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421085)

Комментарий исходника

```
Sorts breaking events according to the given sort method
```

<a id="sym-1422058"></a>

## UChaosDestructionListener::SortTrailingEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 178 · prototype

```
void UChaosDestructionListener::SortTrailingEvents(TArray<FChaosTrailingEventData> & TrailingEvents,EChaosTrailingSortMethod SortMethod)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421086)

Комментарий исходника

```
Sorts trailing events according to the given sort method
```

<a id="sym-1422059"></a>

## UChaosDestructionListener::SortRemovalEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 182 · prototype

```
void UChaosDestructionListener::SortRemovalEvents(TArray<FChaosRemovalEventData> & RemovalEvents,EChaosRemovalSortMethod SortMethod)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421087)

Комментарий исходника

```
Sorts removal events according to the given sort method
```

<a id="sym-1422060"></a>

## UChaosDestructionListener::UpdateTransformSettings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 186 · prototype

```
void UChaosDestructionListener::UpdateTransformSettings()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421068)

Комментарий исходника

```
Updates the scene component transform settings
```

<a id="sym-1422061"></a>

## UChaosDestructionListener::GetDataFromSolvers

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 189 · prototype

```
void UChaosDestructionListener::GetDataFromSolvers()
```

Комментарий исходника

```
Retrieves data from solvers
```

<a id="sym-1422062"></a>

## UChaosDestructionListener::ClearEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 191 · prototype

```
void UChaosDestructionListener::ClearEvents()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421064)

<a id="sym-1422063"></a>

## UChaosDestructionListener::UpdateEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 192 · prototype

```
void UChaosDestructionListener::UpdateEvents()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421065)

<a id="sym-1422064"></a>

## UChaosDestructionListener::SetCollisionFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 237 · function

```
void UChaosDestructionListener::SetCollisionFilter(TSharedPtr<FChaosCollisionEventFilter> InCollisionFilter)
```

Выполняет присваивание ChaosCollisionFilter из InCollisionFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–240

```
239 Записывает в ChaosCollisionFilter значение InCollisionFilter
```

<a id="sym-1422065"></a>

## UChaosDestructionListener::SetBreakingFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 242 · function

```
void UChaosDestructionListener::SetBreakingFilter(TSharedPtr<FChaosBreakingEventFilter> InBreakingFilter)
```

Выполняет присваивание ChaosBreakingFilter из InBreakingFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–245

```
244 Записывает в ChaosBreakingFilter значение InBreakingFilter
```

<a id="sym-1422066"></a>

## UChaosDestructionListener::SetTrailingFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 247 · function

```
void UChaosDestructionListener::SetTrailingFilter(TSharedPtr<FChaosTrailingEventFilter> InTrailingFilter)
```

Выполняет присваивание ChaosTrailingFilter из InTrailingFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–250

```
249 Записывает в ChaosTrailingFilter значение InTrailingFilter
```

<a id="sym-1422067"></a>

## UChaosDestructionListener::SetRemovalFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 252 · function

```
void UChaosDestructionListener::SetRemovalFilter(TSharedPtr<FChaosRemovalEventFilter> InRemovalFilter)
```

Выполняет присваивание ChaosRemovalFilter из InRemovalFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–255

```
254 Записывает в ChaosRemovalFilter значение InRemovalFilter
```

<a id="sym-1422068"></a>

## UChaosDestructionListener::RegisterChaosEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 257 · prototype

```
void UChaosDestructionListener::RegisterChaosEvents(FPhysScene * Scene)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421088)

<a id="sym-1422069"></a>

## UChaosDestructionListener::UnregisterChaosEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 258 · prototype

```
void UChaosDestructionListener::UnregisterChaosEvents(FPhysScene * Scene)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421089)

<a id="sym-1422070"></a>

## UChaosDestructionListener::RegisterChaosEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 260 · prototype

```
void UChaosDestructionListener::RegisterChaosEvents(TSharedPtr<FPhysScene_Chaos> Scene)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421090)

<a id="sym-1422071"></a>

## UChaosDestructionListener::UnregisterChaosEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 261 · prototype

```
void UChaosDestructionListener::UnregisterChaosEvents(TSharedPtr<FPhysScene_Chaos> Scene)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421091)

<a id="sym-1422072"></a>

## UChaosDestructionListener::HandleCollisionEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 265 · prototype

```
void UChaosDestructionListener::HandleCollisionEvents(const Chaos::FCollisionEventData & CollisionData)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421092)

Комментарий исходника

```
Chaos Event Handlers
```

<a id="sym-1422073"></a>

## UChaosDestructionListener::HandleBreakingEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 266 · prototype

```
void UChaosDestructionListener::HandleBreakingEvents(const Chaos::FBreakingEventData & BreakingData)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421093)

<a id="sym-1422074"></a>

## UChaosDestructionListener::HandleTrailingEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 267 · prototype

```
void UChaosDestructionListener::HandleTrailingEvents(const Chaos::FTrailingEventData & TrailingData)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421094)

<a id="sym-1422075"></a>

## UChaosDestructionListener::HandleRemovalEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBlueprint.h, строка 268 · prototype

```
void UChaosDestructionListener::HandleRemovalEvents(const Chaos::FRemovalEventData & RemovalData)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421095)

<a id="sym-1422076"></a>

## FChaosBreakingEventData::GENERATED_USTRUCT_BODY

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBreakingEventFilter.h, строка 14 · prototype

```
FChaosBreakingEventData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1422077"></a>

## FChaosBreakingEventData::FChaosBreakingEventData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBreakingEventFilter.h, строка 28 · function

```
FChaosBreakingEventData::FChaosBreakingEventData()
```

AST · строки 28–33

```
29 Инициализирует — : Location(FVector::ZeroVector) , Velocity(FVector::ZeroVector) , Mass(0.0f)
32 Пустое тело функции.
```

<a id="sym-1422078"></a>

## FChaosBreakingEventRequestSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBreakingEventFilter.h, строка 52 · prototype

```
FChaosBreakingEventRequestSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1422079"></a>

## FChaosBreakingEventRequestSettings::FChaosBreakingEventRequestSettings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBreakingEventFilter.h, строка 78 · function

```
FChaosBreakingEventRequestSettings::FChaosBreakingEventRequestSettings()
```

AST · строки 78–85

```
79 Инициализирует — : MaxNumberOfResults(0) , MinRadius(0.0f) , MinSpeed(0.0f) , MinMass(0.0f) , MaxDistance(0.0f) , SortMethod(EChaosBreakingSortMethod::SortByHighestMass)
85 Пустое тело функции.
```

<a id="sym-1422080"></a>

## FChaosBreakingEventFilter::FChaosBreakingEventFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBreakingEventFilter.h, строка 91 · function

```
FChaosBreakingEventFilter::FChaosBreakingEventFilter(FChaosBreakingEventRequestSettings * FilterSettingsIn)
```

AST · строки 91–91

```
91 Инициализирует — : BreakingEventRequestSettings(FilterSettingsIn)
91 Пустое тело функции.
```

<a id="sym-1422081"></a>

## FChaosBreakingEventFilter::FilterEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBreakingEventFilter.h, строка 93 · prototype

```
void FChaosBreakingEventFilter::FilterEvents(const FTransform & ChaosComponentTransform,const Chaos::FBreakingDataArray & RawBreakingDataArray)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421096)

<a id="sym-1422082"></a>

## FChaosBreakingEventFilter::SortEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBreakingEventFilter.h, строка 95 · prototype

```
void FChaosBreakingEventFilter::SortEvents(TArray<FChaosBreakingEventData> & InOutBreakingEvents,EChaosBreakingSortMethod SortMethod,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421097)

<a id="sym-1422083"></a>

## FChaosBreakingEventFilter::FChaosBreakingEventFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosBreakingEventFilter.h, строка 98 · function

```
FChaosBreakingEventFilter::FChaosBreakingEventFilter()
```

AST · строки 98–98

```
98 Инициализирует — : BreakingEventRequestSettings(nullptr)
98 Пустое тело функции.
```

<a id="sym-1422084"></a>

## FChaosCollisionEventData::GENERATED_USTRUCT_BODY

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosCollisionEventFilter.h, строка 14 · prototype

```
FChaosCollisionEventData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1422085"></a>

## FChaosCollisionEventData::FChaosCollisionEventData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosCollisionEventFilter.h, строка 44 · function

```
FChaosCollisionEventData::FChaosCollisionEventData()
```

AST · строки 44–53

```
45 Инициализирует — : Location(FVector::ZeroVector) , Normal(FVector::ZeroVector) , Velocity1(FVector::ZeroVector) , Velocity2(FVector::ZeroVector) , Mass1(0.0f) , Mass2(0.0f) , Impulse(FVector::ZeroVector)
52 Пустое тело функции.
```

<a id="sym-1422086"></a>

## FChaosCollisionEventRequestSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosCollisionEventFilter.h, строка 73 · prototype

```
FChaosCollisionEventRequestSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1422087"></a>

## FChaosCollisionEventRequestSettings::FChaosCollisionEventRequestSettings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosCollisionEventFilter.h, строка 99 · function

```
FChaosCollisionEventRequestSettings::FChaosCollisionEventRequestSettings()
```

AST · строки 99–106

```
100 Инициализирует — : MaxNumberResults(0) , MinMass(0.0f) , MinSpeed(0.0f) , MinImpulse(0.0f) , MaxDistance(0.0f) , SortMethod(EChaosCollisionSortMethod::SortByHighestMass)
106 Пустое тело функции.
```

<a id="sym-1422088"></a>

## FChaosCollisionEventFilter::FChaosCollisionEventFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosCollisionEventFilter.h, строка 113 · function

```
FChaosCollisionEventFilter::FChaosCollisionEventFilter(FChaosCollisionEventRequestSettings * FilterSettingsIn)
```

AST · строки 113–113

```
113 Инициализирует — : CollisionEventRequestSettings(FilterSettingsIn)
113 Пустое тело функции.
```

<a id="sym-1422089"></a>

## FChaosCollisionEventFilter::FilterEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosCollisionEventFilter.h, строка 115 · prototype

```
void FChaosCollisionEventFilter::FilterEvents(const FTransform & ChaosComponentTransform,const Chaos::FCollisionDataArray & RawCollisionDataArray)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421102)

<a id="sym-1422090"></a>

## FChaosCollisionEventFilter::SortEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosCollisionEventFilter.h, строка 116 · prototype

```
void FChaosCollisionEventFilter::SortEvents(TArray<FChaosCollisionEventData> & InOutCollisionEvents,EChaosCollisionSortMethod SortMethod,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421103)

<a id="sym-1422091"></a>

## FChaosCollisionEventFilter::FChaosCollisionEventFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosCollisionEventFilter.h, строка 119 · function

```
FChaosCollisionEventFilter::FChaosCollisionEventFilter()
```

AST · строки 119–119

```
119 Инициализирует — : CollisionEventRequestSettings(nullptr)
119 Вызывает check(false)
```

<a id="sym-1422092"></a>

## IChaosEventFilter::~IChaosEventFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosFilter.h, строка 14 · prototype

```
IChaosEventFilter::~IChaosEventFilter()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1422093"></a>

## IChaosEventFilter::FilterEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosFilter.h, строка 19 · prototype

```
void IChaosEventFilter::FilterEvents(const FTransform & ChaosComponentTransform,const SourceType & RawInputDataArray)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422094"></a>

## IChaosEventFilter::FilterEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosFilter.h, строка 24 · function

```
void IChaosEventFilter::FilterEvents(const SourceType & RawInputDataArray)
```

Границы Ctags · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1422095"></a>

## IChaosEventFilter::SortEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosFilter.h, строка 29 · prototype

```
void IChaosEventFilter::SortEvents(DestinationType & InOutFilteredEvents,SortMethodType SortMethod,const FTransform & InTransform)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422096"></a>

## IChaosEventFilter::GetFilteredResults

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosFilter.h, строка 35 · function

```
const DestinationType & IChaosEventFilter::GetFilteredResults() const
```

Границы Ctags · строки 35–35

```
35 Возвращает FilteredDataArray
```

<a id="sym-1422097"></a>

## IChaosEventFilter::GetNumEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosFilter.h, строка 40 · function

```
int32 IChaosEventFilter::GetNumEvents() const
```

Возвращает результат FilteredDataArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает FilteredDataArray.Num()
```

<a id="sym-1422098"></a>

## IChaosEventFilter::SetTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosFilter.h, строка 42 · function

```
void IChaosEventFilter::SetTransform(const FTransform & TransformIn)
```

Выполняет присваивание Transform из TransformIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в Transform значение TransformIn
```

<a id="sym-1422099"></a>

## FChaosRemovalEventData::GENERATED_USTRUCT_BODY

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosRemovalEventFilter.h, строка 14 · prototype

```
FChaosRemovalEventData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1422100"></a>

## FChaosRemovalEventData::FChaosRemovalEventData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosRemovalEventFilter.h, строка 28 · function

```
FChaosRemovalEventData::FChaosRemovalEventData()
```

AST · строки 28–33

```
29 Инициализирует — : Location(FVector::ZeroVector) , Mass(0.0f) , ParticleIndex(INDEX_NONE)
32 Пустое тело функции.
```

<a id="sym-1422101"></a>

## FChaosRemovalEventRequestSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosRemovalEventFilter.h, строка 50 · prototype

```
FChaosRemovalEventRequestSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1422102"></a>

## FChaosRemovalEventRequestSettings::FChaosRemovalEventRequestSettings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosRemovalEventFilter.h, строка 68 · function

```
FChaosRemovalEventRequestSettings::FChaosRemovalEventRequestSettings()
```

AST · строки 68–74

```
69 Инициализирует — : MaxNumberOfResults(0) , MinMass(0.0f) , MaxDistance(0.0f) , SortMethod(EChaosRemovalSortMethod::SortByHighestMass)
73 Пустое тело функции.
```

<a id="sym-1422103"></a>

## FChaosRemovalEventFilter::FChaosRemovalEventFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosRemovalEventFilter.h, строка 81 · function

```
FChaosRemovalEventFilter::FChaosRemovalEventFilter(FChaosRemovalEventRequestSettings * FilterSettingsIn)
```

AST · строки 81–81

```
81 Инициализирует — : RemovalEventRequestSettings(FilterSettingsIn)
81 Пустое тело функции.
```

<a id="sym-1422104"></a>

## FChaosRemovalEventFilter::FilterEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosRemovalEventFilter.h, строка 83 · prototype

```
void FChaosRemovalEventFilter::FilterEvents(const FTransform & ChaosComponentTransform,const Chaos::FRemovalDataArray & RawRemovalDataArray)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421109)

<a id="sym-1422105"></a>

## FChaosRemovalEventFilter::SortEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosRemovalEventFilter.h, строка 85 · prototype

```
void FChaosRemovalEventFilter::SortEvents(TArray<FChaosRemovalEventData> & InOutRemovalEvents,EChaosRemovalSortMethod SortMethod,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421110)

<a id="sym-1422106"></a>

## FChaosRemovalEventFilter::FChaosRemovalEventFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosRemovalEventFilter.h, строка 88 · function

```
FChaosRemovalEventFilter::FChaosRemovalEventFilter()
```

AST · строки 88–88

```
88 Инициализирует — : RemovalEventRequestSettings(nullptr)
88 Пустое тело функции.
```

<a id="sym-1422107"></a>

## FChaosTrailingEventData::GENERATED_USTRUCT_BODY

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosTrailingEventFilter.h, строка 14 · prototype

```
FChaosTrailingEventData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1422108"></a>

## FChaosTrailingEventData::FChaosTrailingEventData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosTrailingEventFilter.h, строка 36 · function

```
FChaosTrailingEventData::FChaosTrailingEventData()
```

AST · строки 36–43

```
37 Инициализирует — : Location(FVector::ZeroVector) , Velocity(FVector::ZeroVector) , AngularVelocity(FVector::ZeroVector) , Mass(0.0f) , ParticleIndex(INDEX_NONE)
42 Пустое тело функции.
```

<a id="sym-1422109"></a>

## FChaosTrailingEventRequestSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosTrailingEventFilter.h, строка 61 · prototype

```
FChaosTrailingEventRequestSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1422110"></a>

## FChaosTrailingEventRequestSettings::FChaosTrailingEventRequestSettings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosTrailingEventFilter.h, строка 87 · function

```
FChaosTrailingEventRequestSettings::FChaosTrailingEventRequestSettings()
```

AST · строки 87–95

```
88 Инициализирует — : MaxNumberOfResults(0) , MinMass(0.0f) , MinSpeed(0.0f) , MinAngularSpeed(0.0f) , MaxDistance(0.0f) , SortMethod(EChaosTrailingSortMethod::SortByHighestMass)
94 Пустое тело функции.
```

<a id="sym-1422111"></a>

## FChaosTrailingEventFilter::FChaosTrailingEventFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosTrailingEventFilter.h, строка 102 · function

```
FChaosTrailingEventFilter::FChaosTrailingEventFilter(FChaosTrailingEventRequestSettings * FilterSettingsIn)
```

AST · строки 102–102

```
102 Инициализирует — : TrailingEventRequestSettings(FilterSettingsIn)
102 Пустое тело функции.
```

<a id="sym-1422112"></a>

## FChaosTrailingEventFilter::FilterEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosTrailingEventFilter.h, строка 104 · prototype

```
void FChaosTrailingEventFilter::FilterEvents(const FTransform & ChaosComponentTransform,const Chaos::FTrailingDataArray & RawTrailingDataArray)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421114)

<a id="sym-1422113"></a>

## FChaosTrailingEventFilter::SortEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosTrailingEventFilter.h, строка 106 · prototype

```
void FChaosTrailingEventFilter::SortEvents(TArray<FChaosTrailingEventData> & InOutTrailingEvents,EChaosTrailingSortMethod SortMethod,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421115)

<a id="sym-1422114"></a>

## FChaosTrailingEventFilter::FChaosTrailingEventFilter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/ChaosTrailingEventFilter.h, строка 109 · function

```
FChaosTrailingEventFilter::FChaosTrailingEventFilter()
```

AST · строки 109–109

```
109 Инициализирует — : TrailingEventRequestSettings(nullptr)
109 Пустое тело функции.
```

<a id="sym-1422115"></a>

## FDerivedDataGeometryCollectionCooker::FDerivedDataGeometryCollectionCooker

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 17 · prototype

```
FDerivedDataGeometryCollectionCooker::FDerivedDataGeometryCollectionCooker(UGeometryCollection & InGeometryCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421120)

<a id="sym-1422116"></a>

## FDerivedDataGeometryCollectionCooker::GetPluginName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 19 · function

```
const TCHAR * FDerivedDataGeometryCollectionCooker::GetPluginName() const
```

Возвращает результат TEXT с аргументами "GeometryCollection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TEXT("GeometryCollection")
```

<a id="sym-1422117"></a>

## FDerivedDataGeometryCollectionCooker::GetVersionString

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 24 · prototype

```
const TCHAR * FDerivedDataGeometryCollectionCooker::GetVersionString() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421123)

<a id="sym-1422118"></a>

## FDerivedDataGeometryCollectionCooker::GetPluginSpecificCacheKeySuffix

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 27 · prototype

```
FString FDerivedDataGeometryCollectionCooker::GetPluginSpecificCacheKeySuffix() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421124)

<a id="sym-1422119"></a>

## FDerivedDataGeometryCollectionCooker::IsBuildThreadsafe

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 30 · function

```
bool FDerivedDataGeometryCollectionCooker::IsBuildThreadsafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-1422120"></a>

## FDerivedDataGeometryCollectionCooker::IsDeterministic

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 35 · function

```
bool FDerivedDataGeometryCollectionCooker::IsDeterministic() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-1422121"></a>

## FDerivedDataGeometryCollectionCooker::GetDebugContextString

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 40 · prototype

```
FString FDerivedDataGeometryCollectionCooker::GetDebugContextString() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421121)

<a id="sym-1422122"></a>

## FDerivedDataGeometryCollectionCooker::Build

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 42 · prototype

```
bool FDerivedDataGeometryCollectionCooker::Build(TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421122)

<a id="sym-1422123"></a>

## FDerivedDataGeometryCollectionCooker::CanBuild

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 45 · function

```
bool FDerivedDataGeometryCollectionCooker::CanBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-1422124"></a>

## FDerivedDataGeometryCollectionRenderDataCooker::FDerivedDataGeometryCollectionRenderDataCooker

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 58 · function

```
FDerivedDataGeometryCollectionRenderDataCooker::FDerivedDataGeometryCollectionRenderDataCooker(UGeometryCollection & InGeometryCollection)
```

AST · строки 58–58

```
58 Инициализирует — : GeometryCollection(InGeometryCollection)
58 Пустое тело функции.
```

<a id="sym-1422125"></a>

## FDerivedDataGeometryCollectionRenderDataCooker::GetPluginName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 60 · function

```
const TCHAR * FDerivedDataGeometryCollectionRenderDataCooker::GetPluginName() const
```

Возвращает результат TEXT с аргументами "GeometryCollectionRenderData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает TEXT("GeometryCollectionRenderData")
```

<a id="sym-1422126"></a>

## FDerivedDataGeometryCollectionRenderDataCooker::GetVersionString

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 61 · prototype

```
const TCHAR * FDerivedDataGeometryCollectionRenderDataCooker::GetVersionString() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421127)

<a id="sym-1422127"></a>

## FDerivedDataGeometryCollectionRenderDataCooker::GetPluginSpecificCacheKeySuffix

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 62 · prototype

```
FString FDerivedDataGeometryCollectionRenderDataCooker::GetPluginSpecificCacheKeySuffix() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421128)

<a id="sym-1422128"></a>

## FDerivedDataGeometryCollectionRenderDataCooker::IsBuildThreadsafe

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 63 · function

```
bool FDerivedDataGeometryCollectionRenderDataCooker::IsBuildThreadsafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1422129"></a>

## FDerivedDataGeometryCollectionRenderDataCooker::IsDeterministic

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 64 · function

```
bool FDerivedDataGeometryCollectionRenderDataCooker::IsDeterministic() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-1422130"></a>

## FDerivedDataGeometryCollectionRenderDataCooker::GetDebugContextString

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 65 · prototype

```
FString FDerivedDataGeometryCollectionRenderDataCooker::GetDebugContextString() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421125)

<a id="sym-1422131"></a>

## FDerivedDataGeometryCollectionRenderDataCooker::Build

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 66 · prototype

```
bool FDerivedDataGeometryCollectionRenderDataCooker::Build(TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421126)

<a id="sym-1422132"></a>

## FDerivedDataGeometryCollectionRenderDataCooker::CanBuild

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/DerivedDataGeometryCollectionCooker.h, строка 68 · function

```
bool FDerivedDataGeometryCollectionRenderDataCooker::CanBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-1422133"></a>

## AGeometryCollectionActor::GetReferencedContentObjects

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionActor.h, строка 25 · prototype

```
bool AGeometryCollectionActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421133)

<a id="sym-1422134"></a>

## AGeometryCollectionActor::GetGeometryCollectionComponent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionActor.h, строка 31 · function

```
UGeometryCollectionComponent * AGeometryCollectionActor::GetGeometryCollectionComponent() const
```

AST · строки 31–31

```
31 Возвращает GeometryCollectionComponent
```

<a id="sym-1422135"></a>

## AGeometryCollectionActor::RaycastSingle

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionActor.h, строка 40 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool AGeometryCollectionActor::RaycastSingle(FVector Start,FVector End,FHitResult & OutHit) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421132)

<a id="sym-1422136"></a>

## UGeometryCollectionBlueprintLibrary::SetCustomInstanceDataByIndex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionBlueprintLibrary.h, строка 26 · prototype

```
UE_API void UGeometryCollectionBlueprintLibrary::SetCustomInstanceDataByIndex(UGeometryCollectionComponent * GeometryCollectionComponent,int32 CustomDataIndex,float CustomDataValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421135)

Комментарий исходника

```
Set a custom instance data value for all instances associated with a geometry collection. 
This assumes that the geometry collection is using a custom renderer that supports IGeometryCollectionCustomDataInterface.
@param GeometryCollectionComponent	The Geometry Collection Component that we want to set custom instance data on.
@param CustomDataIndex	The index of the custom instance data slot that we want to set.
@param CustomDataValue	The value to set to the custom instance data slot.
```

<a id="sym-1422137"></a>

## UGeometryCollectionBlueprintLibrary::SetCustomInstanceDataByName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionBlueprintLibrary.h, строка 36 · prototype

```
UE_API void UGeometryCollectionBlueprintLibrary::SetCustomInstanceDataByName(UGeometryCollectionComponent * GeometryCollectionComponent,FName CustomDataName,float CustomDataValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421136)

Комментарий исходника

```
Set a custom instance data value for all instances associated with a geometry collection. 
This assumes that the geometry collection is using a custom renderer that supports IGeometryCollectionCustomDataInterface.
@param GeometryCollectionComponent	The Geometry Collection Component that we want to set custom instance data on.
@param CustomDataName	The name of the custom instance data slot that we want to set.
@param CustomDataValue	The value to set to the custom instance data slot.
```

<a id="sym-1422138"></a>

## UGeometryCollectionBlueprintLibrary::SetCustomDepthStencil

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionBlueprintLibrary.h, строка 46 · prototype

```
UE_API void UGeometryCollectionBlueprintLibrary::SetCustomDepthStencil(UGeometryCollectionComponent * GeometryCollectionComponent,bool bEnable,int32 CustomStencilValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421138)

Комментарий исходника

```
Specify custom depth and a value to write during the custom depth pass for all instances associated with a geometry collection. 
This assumes that the geometry collection is using a custom renderer that supports IGeometryCollectionCustomDataInterface.
@param GeometryCollectionComponent	The Geometry Collection Component that we want to set custom depth data on.
@param bEnable	Enable or disable custom depth writing.
@param CustomStencilValue	The value which will be written to the stencil buffer during the custom depth pass if bEnable is true.
```

<a id="sym-1422139"></a>

## UGeometryCollectionBlueprintLibrary::SetISMPoolCustomInstanceData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionBlueprintLibrary.h, строка 50 · prototype

```
UE_API void UGeometryCollectionBlueprintLibrary::SetISMPoolCustomInstanceData(UGeometryCollectionComponent * GeometryCollectionComponent,int32 CustomDataIndex,float CustomDataValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421137)

<a id="sym-1422140"></a>

## UGeometryCollectionBlueprintLibrary::AddGeometryCollectionsToBlueprint

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionBlueprintLibrary.h, строка 53 · prototype

```
UE_API bool UGeometryCollectionBlueprintLibrary::AddGeometryCollectionsToBlueprint(UBlueprint * Blueprint,const TArray<UObject * > & Collections)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421139)

<a id="sym-1422141"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeometryCollectionCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1422142"></a>

## UGeometryCollectionCache::SetFromRawTrack

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 30 · prototype

```
void UGeometryCollectionCache::SetFromRawTrack(const FRecordedTransformTrack & InTrack)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421141)

Комментарий исходника

```
Given a raw track with transforms per-particle on each frame record, set to this cache
and strip out any data we don't need (transform repeats and disabled particles etc.)
```

<a id="sym-1422143"></a>

## UGeometryCollectionCache::SetFromTrack

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 33 · prototype

```
void UGeometryCollectionCache::SetFromTrack(const FRecordedTransformTrack & InTrack)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421142)

Комментарий исходника

```
Set directly from a track, does not do any data stripping.
```

<a id="sym-1422144"></a>

## UGeometryCollectionCache::SetSupportedCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 36 · prototype

```
void UGeometryCollectionCache::SetSupportedCollection(const UGeometryCollection * InCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421143)

Комментарий исходника

```
Sets the geometry collection that this cache supports, empties the recorded data in this cache
```

<a id="sym-1422145"></a>

## UGeometryCollectionCache::GetAssetRegistryTags

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 39 · prototype

```
void UGeometryCollectionCache::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421145)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1422146"></a>

## UGeometryCollectionCache::GetAssetRegistryTags

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 41 · prototype

```
void UGeometryCollectionCache::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421144)

<a id="sym-1422147"></a>

## UGeometryCollectionCache::GetData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 45 · function

```
const FRecordedTransformTrack * UGeometryCollectionCache::GetData() const
```

Применяет унарный оператор & к RecordedData и возвращает результат.

AST · строки 45–45

```
45 Возвращает &RecordedData
```

<a id="sym-1422148"></a>

## UGeometryCollectionCache::CreateCacheForCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 48 · prototype

```
UGeometryCollectionCache * UGeometryCollectionCache::CreateCacheForCollection(const UGeometryCollection * InCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421146)

Комментарий исходника

```
Given a collection, create an empty compatible cache for it
```

<a id="sym-1422149"></a>

## UGeometryCollectionCache::GetCompatibleStateGuid

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 51 · function

```
FGuid UGeometryCollectionCache::GetCompatibleStateGuid() const
```

AST · строки 51–51

```
51 Возвращает CompatibleCollectionState
```

<a id="sym-1422150"></a>

## UGeometryCollectionCache::CompatibleWithForRecord

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 54 · prototype

```
bool UGeometryCollectionCache::CompatibleWithForRecord(const UGeometryCollection * InCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421147)

Комментарий исходника

```
Tests whether a cache is compatible with a provided collection
```

<a id="sym-1422151"></a>

## UGeometryCollectionCache::CompatibleWithForPlayback

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 55 · prototype

```
bool UGeometryCollectionCache::CompatibleWithForPlayback(const UGeometryCollection * InCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421148)

<a id="sym-1422152"></a>

## UGeometryCollectionCache::ProcessRawRecordedDataInternal

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 59 · prototype

```
void UGeometryCollectionCache::ProcessRawRecordedDataInternal(const FRecordedTransformTrack & InTrack)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421149)

<a id="sym-1422153"></a>

## ITargetCacheProvider::GetFeatureName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 83 · function

```
FName ITargetCacheProvider::GetFeatureName()
```

AST · строки 83–83

```
83 Возвращает "GeometryCollectionTargetCacheProvider"
```

<a id="sym-1422154"></a>

## ITargetCacheProvider::GetCacheForCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCache.h, строка 84 · prototype

```
UGeometryCollectionCache * ITargetCacheProvider::GetCacheForCollection(const UGeometryCollection * InCollection)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422155"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 53 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnChaosBreakEvent,const FChaosBreakEvent &,BreakEvent)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChaosBreakEvent,const FChaosBreakEvent &,BreakEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1422156"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 55 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnChaosRemovalEvent,const FChaosRemovalEvent &,RemovalEvent)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChaosRemovalEvent,const FChaosRemovalEvent &,RemovalEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1422157"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 57 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnChaosCrumblingEvent,const FChaosCrumblingEvent &,CrumbleEvent)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChaosCrumblingEvent,const FChaosCrumblingEvent &,CrumbleEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1422158"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 59 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnGeometryCollectionFullyDecayedEvent)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGeometryCollectionFullyDecayedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1422159"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 61 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnGeometryCollectionRootMovedEvent)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGeometryCollectionRootMovedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1422160"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 62 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGeometryCollectionRootMovedNativeEvent,UGeometryCollectionComponent *)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGeometryCollectionRootMovedNativeEvent,UGeometryCollectionComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1422161"></a>

## FGeomComponentCacheParameters::FGeomComponentCacheParameters

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 86 · prototype

```
FGeomComponentCacheParameters::FGeomComponentCacheParameters()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421179)

<a id="sym-1422162"></a>

## GeometryCollection::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 187 · prototype

```
GeometryCollection::ENUM_CLASS_FLAGS(EEditUpdate)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1422163"></a>

## FGeometryCollectionEdit::FGeometryCollectionEdit

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 209 · prototype

```
FGeometryCollectionEdit::FGeometryCollectionEdit(UGeometryCollectionComponent * InComponent,GeometryCollection::EEditUpdate EditUpdate=GeometryCollection::EEditUpdate::RestPhysicsDynamic,bool bShapeIsUnchanged=false,bool bPropagateToAllMatchingComponents=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421390)

Комментарий исходника

```
@param InComponent					The component to edit
@param EditUpdate					What parts of the geometry collection to update
@param bShapeIsUnchanged				Override indicating the overall shape of the geometry and clusters is unchanged, even if the rest collection changed.  Useful to e.g., not re-compute convex hulls when we don't need to.
@param bPropagateAcrossComponents	Propagate updates to all components with the same underlying Rest Collection
```

<a id="sym-1422164"></a>

## FGeometryCollectionEdit::~FGeometryCollectionEdit

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 210 · prototype

```
FGeometryCollectionEdit::~FGeometryCollectionEdit()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421392)

<a id="sym-1422165"></a>

## FGeometryCollectionEdit::GetRestCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 212 · prototype

```
UGeometryCollection * FGeometryCollectionEdit::GetRestCollection()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421394)

<a id="sym-1422166"></a>

## FScopedColorEdit::FScopedColorEdit

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 226 · prototype

```
FScopedColorEdit::FScopedColorEdit(UGeometryCollectionComponent * InComponent,bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421395)

<a id="sym-1422167"></a>

## FScopedColorEdit::~FScopedColorEdit

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 227 · prototype

```
FScopedColorEdit::~FScopedColorEdit()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421396)

<a id="sym-1422168"></a>

## FScopedColorEdit::SetShowBoneColors

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 229 · prototype

```
void FScopedColorEdit::SetShowBoneColors(bool ShowBoneColorsIn)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421397)

<a id="sym-1422169"></a>

## FScopedColorEdit::GetShowBoneColors

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 230 · prototype

```
bool FScopedColorEdit::GetShowBoneColors() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421398)

<a id="sym-1422170"></a>

## FScopedColorEdit::SetEnableBoneSelection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 232 · prototype

```
void FScopedColorEdit::SetEnableBoneSelection(bool ShowSelectedBonesIn)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421399)

<a id="sym-1422171"></a>

## FScopedColorEdit::GetEnableBoneSelection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 233 · prototype

```
bool FScopedColorEdit::GetEnableBoneSelection() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421400)

<a id="sym-1422172"></a>

## FScopedColorEdit::IsBoneSelected

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 235 · prototype

```
bool FScopedColorEdit::IsBoneSelected(int BoneIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421401)

<a id="sym-1422173"></a>

## FScopedColorEdit::Sanitize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 236 · prototype

```
void FScopedColorEdit::Sanitize()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421402)

<a id="sym-1422174"></a>

## FScopedColorEdit::SetSelectedBones

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 237 · prototype

```
void FScopedColorEdit::SetSelectedBones(const TArray<int32> & SelectedBonesIn)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421405)

<a id="sym-1422175"></a>

## FScopedColorEdit::AppendSelectedBones

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 238 · prototype

```
void FScopedColorEdit::AppendSelectedBones(const TArray<int32> & SelectedBonesIn)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421406)

<a id="sym-1422176"></a>

## FScopedColorEdit::ToggleSelectedBones

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 239 · prototype

```
void FScopedColorEdit::ToggleSelectedBones(const TArray<int32> & SelectedBonesIn,bool bAdd,bool bSnapToLevel=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421407)

<a id="sym-1422177"></a>

## FScopedColorEdit::AddSelectedBone

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 240 · prototype

```
void FScopedColorEdit::AddSelectedBone(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421408)

<a id="sym-1422178"></a>

## FScopedColorEdit::ClearSelectedBone

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 241 · prototype

```
void FScopedColorEdit::ClearSelectedBone(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421409)

<a id="sym-1422179"></a>

## FScopedColorEdit::GetSelectedBones

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 242 · prototype

```
const TArray<int32> & FScopedColorEdit::GetSelectedBones() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421410)

<a id="sym-1422180"></a>

## FScopedColorEdit::ResetBoneSelection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 243 · prototype

```
void FScopedColorEdit::ResetBoneSelection()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421413)

<a id="sym-1422181"></a>

## FScopedColorEdit::SelectBones

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 244 · prototype

```
void FScopedColorEdit::SelectBones(GeometryCollection::ESelectionMode SelectionMode)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421415)

<a id="sym-1422182"></a>

## FScopedColorEdit::FilterSelectionToLevel

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 245 · prototype

```
void FScopedColorEdit::FilterSelectionToLevel(bool bPreferLowestOnly=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421414)

<a id="sym-1422183"></a>

## FScopedColorEdit::GetMaxSelectedLevel

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 246 · prototype

```
int32 FScopedColorEdit::GetMaxSelectedLevel(bool bOnlyRigid) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421411)

<a id="sym-1422184"></a>

## FScopedColorEdit::IsSelectionValidAtLevel

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 247 · prototype

```
bool FScopedColorEdit::IsSelectionValidAtLevel(int32 TargetLevel) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421412)

<a id="sym-1422185"></a>

## FScopedColorEdit::IsBoneHighlighted

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 249 · prototype

```
bool FScopedColorEdit::IsBoneHighlighted(int BoneIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421419)

<a id="sym-1422186"></a>

## FScopedColorEdit::SetHighlightedBones

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 250 · prototype

```
void FScopedColorEdit::SetHighlightedBones(const TArray<int32> & HighlightedBonesIn,bool bHighlightChildren=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421420)

<a id="sym-1422187"></a>

## FScopedColorEdit::AddHighlightedBone

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 251 · prototype

```
void FScopedColorEdit::AddHighlightedBone(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421421)

<a id="sym-1422188"></a>

## FScopedColorEdit::GetHighlightedBones

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 252 · prototype

```
const TArray<int32> & FScopedColorEdit::GetHighlightedBones() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421422)

<a id="sym-1422189"></a>

## FScopedColorEdit::ResetHighlightedBones

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 253 · prototype

```
void FScopedColorEdit::ResetHighlightedBones()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421423)

<a id="sym-1422190"></a>

## FScopedColorEdit::SetLevelViewMode

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 255 · prototype

```
void FScopedColorEdit::SetLevelViewMode(int ViewLevel)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421424)

<a id="sym-1422191"></a>

## FScopedColorEdit::GetViewLevel

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 256 · prototype

```
int FScopedColorEdit::GetViewLevel()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421425)

<a id="sym-1422192"></a>

## FScopedColorEdit::UpdateBoneColors

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 259 · prototype

```
void FScopedColorEdit::UpdateBoneColors()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421426)

<a id="sym-1422193"></a>

## FGeometryCollectionClusterRep::FClusterState::SetMaskedValue

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 305 · function

```
void FGeometryCollectionClusterRep::FClusterState::SetMaskedValue(uint8 Val,uint8 Mask,uint8 Offset)
```

AST · строки 305–309

```
307 Обновляет Value операцией &= с ~Mask
308 Обновляет Value операцией |= с ((Val & Mask) << Offset)
```

<a id="sym-1422194"></a>

## FGeometryCollectionClusterRep::FClusterState::GetMaskedValue

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 311 · function

```
uint8 FGeometryCollectionClusterRep::FClusterState::GetMaskedValue(uint8 Mask,uint8 Offset) const
```

AST · строки 311–314

```
313 Возвращает (Value >> Offset) & Mask
```

<a id="sym-1422195"></a>

## FGeometryCollectionClusterRep::FClusterState::SetObjectState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 316 · function

```
void FGeometryCollectionClusterRep::FClusterState::SetObjectState(Chaos::EObjectStateType State)
```

AST · строки 316–319

```
318 Вызывает SetMaskedValue((uint8)State, StateMask, StateOffset)
```

<a id="sym-1422196"></a>

## FGeometryCollectionClusterRep::FClusterState::SetInternalCluster

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 321 · function

```
void FGeometryCollectionClusterRep::FClusterState::SetInternalCluster(bool bInternalCluster)
```

Передаёт управление SetMaskedValue с аргументами bInternalCluster?1:0, InternalClusterMask, InternalClusterOffset. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает SetMaskedValue(bInternalCluster?1:0, InternalClusterMask, InternalClusterOffset)
```

<a id="sym-1422197"></a>

## FGeometryCollectionClusterRep::FClusterState::GetObjectState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 326 · function

```
Chaos::EObjectStateType FGeometryCollectionClusterRep::FClusterState::GetObjectState()
```

AST · строки 326–329

```
328 Возвращает (Chaos::EObjectStateType)GetMaskedValue(StateMask, StateOffset)
```

<a id="sym-1422198"></a>

## FGeometryCollectionClusterRep::FClusterState::IsInternalCluster

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 331 · function

```
bool FGeometryCollectionClusterRep::FClusterState::IsInternalCluster() const
```

AST · строки 331–334

```
333 Возвращает (bool)GetMaskedValue(InternalClusterMask, InternalClusterOffset)
```

<a id="sym-1422199"></a>

## FGeometryCollectionClusterRep::ClusterChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 346 · function

```
bool FGeometryCollectionClusterRep::ClusterChanged(const FGeometryCollectionClusterRep & Other) const
```

AST · строки 346–354

```
348 Возвращает Other.ClusterState.Value != ClusterState.Value || Other.ClusterIdx != ClusterIdx || Other.Position != Position || Other.LinearVelocity != LinearVelocity || Other.AngularVelocity != AngularVelocity || Other.Rotation != Rotation
```

<a id="sym-1422200"></a>

## FGeometryCollectionActivatedCluster::FGeometryCollectionActivatedCluster

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 359 · prototype

```
FGeometryCollectionActivatedCluster::FGeometryCollectionActivatedCluster()
```

Явное объявление · строки 359–359

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1422201"></a>

## FGeometryCollectionActivatedCluster::FGeometryCollectionActivatedCluster

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 360 · function

```
FGeometryCollectionActivatedCluster::FGeometryCollectionActivatedCluster(uint16 Index,const FVector & InitialLinearVel,const FVector & InitialAngularVel)
```

AST · строки 360–364

```
361 Инициализирует — : ActivatedIndex(Index) , InitialLinearVelocity(InitialLinearVel) , InitialAngularVelocity(InitialAngularVel)
364 Пустое тело функции.
```

<a id="sym-1422202"></a>

## FGeometryCollectionActivatedCluster::operator ==

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 370 · function

```
bool FGeometryCollectionActivatedCluster::operator ==(const FGeometryCollectionActivatedCluster & Other) const
```

Результат определяет оператор == для левого операнда ActivatedIndex и правого операнда Other.ActivatedIndex.

AST · строки 370–373

```
372 Возвращает ActivatedIndex == Other.ActivatedIndex
```

<a id="sym-1422203"></a>

## operator <<

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 376 · function

```
FArchive & operator <<(FArchive & Ar,FGeometryCollectionActivatedCluster & ActivatedCluster)
```

Границы Ctags · строки 376–383

```
378 Операция — Ar << ActivatedCluster.ActivatedIndex
379 Операция — Ar << ActivatedCluster.InitialLinearVelocity
380 Операция — Ar << ActivatedCluster.InitialAngularVelocity
382 Возвращает Ar
```

<a id="sym-1422204"></a>

## FGeometryCollectionRepData::FGeometryCollectionRepData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 394 · function

```
FGeometryCollectionRepData::FGeometryCollectionRepData()
```

AST · строки 394–398

```
395 Инициализирует — : Version(0), ServerFrame(0), bIsRootAnchored(false)
396 Пустое тело функции.
```

<a id="sym-1422205"></a>

## FGeometryCollectionRepData::Identical

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 420 · prototype

```
bool FGeometryCollectionRepData::Identical(const FGeometryCollectionRepData * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421157)

Комментарий исходника

```
Just test version to skip having to traverse the whole pose array for replication
```

<a id="sym-1422206"></a>

## FGeometryCollectionRepData::NetSerialize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 421 · prototype

```
bool FGeometryCollectionRepData::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421161)

<a id="sym-1422207"></a>

## FGeometryCollectionRepData::HasChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 424 · prototype

```
bool FGeometryCollectionRepData::HasChanged(const FGeometryCollectionRepData & BaseData) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421158)

Комментарий исходника

```
Check if the data has changed
```

<a id="sym-1422208"></a>

## FGeometryCollectionRepData::Reset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 426 · function

```
void FGeometryCollectionRepData::Reset()
```

AST · строки 426–430

```
428 Вызывает OneOffActivated.Reset()
429 Вызывает Clusters.Reset()
```

<a id="sym-1422209"></a>

## FGeometryCollectionRepStateData::FGeometryCollectionRepStateData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 454 · function

```
FGeometryCollectionRepStateData::FGeometryCollectionRepStateData()
```

AST · строки 454–458

```
455 Инициализирует — : Version(0) , bIsRootAnchored(false)
457 Пустое тело функции.
```

<a id="sym-1422210"></a>

## FGeometryCollectionRepStateData::SetBroken

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 461 · prototype

```
bool FGeometryCollectionRepStateData::SetBroken(int32 TransformIndex,int32 NumTransforms,bool bDisabled,const FVector & LinV,const FVector & AngVInRadiansPerSecond)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421162)

Комментарий исходника

```
mark a transform as broken nd return true if this was a state change
```

<a id="sym-1422211"></a>

## FGeometryCollectionRepStateData::Identical

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 485 · prototype

```
bool FGeometryCollectionRepStateData::Identical(const FGeometryCollectionRepStateData * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421164)

Комментарий исходника

```
Just test version to skip having to traverse the whole pose array for replication
```

<a id="sym-1422212"></a>

## FGeometryCollectionRepStateData::NetSerialize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 486 · prototype

```
bool FGeometryCollectionRepStateData::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421167)

<a id="sym-1422213"></a>

## FGeometryCollectionRepStateData::HasChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 489 · prototype

```
bool FGeometryCollectionRepStateData::HasChanged(const FGeometryCollectionRepStateData & BaseData) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421165)

Комментарий исходника

```
Check if the data has changed
```

<a id="sym-1422214"></a>

## FGeometryCollectionRepStateData::Reset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 491 · function

```
void FGeometryCollectionRepStateData::Reset()
```

AST · строки 491–496

```
493 Вызывает BrokenState.Reset()
494 Записывает в bIsRootAnchored значение 0
495 Вызывает ReleasedData.Reset()
```

<a id="sym-1422215"></a>

## FGeometryCollectionRepDynamicData::FClusterData::IsEqualPositionsAndVelocities

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 532 · prototype

```
bool FGeometryCollectionRepDynamicData::FClusterData::IsEqualPositionsAndVelocities(const FClusterData & Data) const
```

Комментарий исходника

```
comp
```

<a id="sym-1422216"></a>

## FGeometryCollectionRepDynamicData::FGeometryCollectionRepDynamicData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 535 · function

```
FGeometryCollectionRepDynamicData::FGeometryCollectionRepDynamicData()
```

AST · строки 535–537

```
536 Инициализирует — : Version(0)
537 Пустое тело функции.
```

<a id="sym-1422217"></a>

## FGeometryCollectionRepDynamicData::SetData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 543 · prototype

```
bool FGeometryCollectionRepDynamicData::SetData(const FClusterData & Data)
```

Комментарий исходника

```
return true if the data has changed from stored one
```

<a id="sym-1422218"></a>

## FGeometryCollectionRepDynamicData::RemoveOutOfDateClusterData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 546 · prototype

```
bool FGeometryCollectionRepDynamicData::RemoveOutOfDateClusterData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421171)

Комментарий исходника

```
return true if any entries was removed
```

<a id="sym-1422219"></a>

## FGeometryCollectionRepDynamicData::Identical

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 549 · prototype

```
bool FGeometryCollectionRepDynamicData::Identical(const FGeometryCollectionRepDynamicData * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421173)

Комментарий исходника

```
Just test version to skip having to traverse the whole pose array for replication
```

<a id="sym-1422220"></a>

## FGeometryCollectionRepDynamicData::NetSerialize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 550 · prototype

```
bool FGeometryCollectionRepDynamicData::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421177)

<a id="sym-1422221"></a>

## FGeometryCollectionRepDynamicData::HasChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 553 · prototype

```
bool FGeometryCollectionRepDynamicData::HasChanged(const FGeometryCollectionRepDynamicData & BaseData) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421174)

Комментарий исходника

```
Check if the data has changed
```

<a id="sym-1422222"></a>

## FGeometryCollectionRepDynamicData::Reset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 555 · function

```
void FGeometryCollectionRepDynamicData::Reset()
```

Передаёт управление ClusterData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 555–558

```
557 Вызывает ClusterData.Reset()
```

<a id="sym-1422223"></a>

## UGeometryCollectionComponent::~UGeometryCollectionComponent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 589 · prototype

```
UGeometryCollectionComponent::~UGeometryCollectionComponent()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421186)

<a id="sym-1422224"></a>

## UGeometryCollectionComponent::Serialize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 595 · prototype

```
void UGeometryCollectionComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421496)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1422225"></a>

## UGeometryCollectionComponent::ShouldCreateRenderState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 599 · prototype

```
bool UGeometryCollectionComponent::ShouldCreateRenderState() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421214)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1422226"></a>

## UGeometryCollectionComponent::CreateRenderState_Concurrent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 600 · prototype

```
void UGeometryCollectionComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421215)

<a id="sym-1422227"></a>

## UGeometryCollectionComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 601 · prototype

```
void UGeometryCollectionComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421382)

<a id="sym-1422228"></a>

## UGeometryCollectionComponent::SetRenderStateDirty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 604 · function

```
void UGeometryCollectionComponent::SetRenderStateDirty()
```

AST · строки 604–604

```
604 Пустое тело функции.
```

<a id="sym-1422229"></a>

## UGeometryCollectionComponent::SetCollisionObjectType

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 606 · prototype

```
void UGeometryCollectionComponent::SetCollisionObjectType(ECollisionChannel Channel)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421383)

<a id="sym-1422230"></a>

## UGeometryCollectionComponent::OnActorEnableCollisionChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 607 · prototype

```
void UGeometryCollectionComponent::OnActorEnableCollisionChanged()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421384)

<a id="sym-1422231"></a>

## UGeometryCollectionComponent::BeginPlay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 608 · prototype

```
void UGeometryCollectionComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421188)

<a id="sym-1422232"></a>

## UGeometryCollectionComponent::EndPlay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 609 · prototype

```
void UGeometryCollectionComponent::EndPlay(const EEndPlayReason::Type ReasonEnd)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421189)

<a id="sym-1422233"></a>

## UGeometryCollectionComponent::OnVisibilityChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 610 · prototype

```
void UGeometryCollectionComponent::OnVisibilityChanged()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421190)

<a id="sym-1422234"></a>

## UGeometryCollectionComponent::OnActorVisibilityChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 611 · prototype

```
void UGeometryCollectionComponent::OnActorVisibilityChanged()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421191)

<a id="sym-1422235"></a>

## UGeometryCollectionComponent::OnHiddenInGameChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 612 · prototype

```
void UGeometryCollectionComponent::OnHiddenInGameChanged()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421192)

<a id="sym-1422236"></a>

## UGeometryCollectionComponent::GetLifetimeReplicatedProps

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 613 · prototype

```
void UGeometryCollectionComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421193)

<a id="sym-1422237"></a>

## UGeometryCollectionComponent::GetResourceSizeEx

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 614 · prototype

```
void UGeometryCollectionComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421257)

<a id="sym-1422238"></a>

## UGeometryCollectionComponent::OnComponentDestroyed

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 615 · prototype

```
void UGeometryCollectionComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421194)

<a id="sym-1422239"></a>

## UGeometryCollectionComponent::PostEditChangeChainProperty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 618 · prototype

```
void UGeometryCollectionComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421261)

<a id="sym-1422240"></a>

## UGeometryCollectionComponent::PostEditChangeProperty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 619 · prototype

```
void UGeometryCollectionComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421262)

<a id="sym-1422241"></a>

## UGeometryCollectionComponent::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 621 · prototype

```
UGeometryCollectionComponent::DECLARE_MULTICAST_DELEGATE(FOnGeometryCollectionPropertyChangedMulticaster)
```

Явное объявление · строки 621–621

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGeometryCollectionPropertyChangedMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1422242"></a>

## UGeometryCollectionComponent::RegisterOnGeometryCollectionPropertyChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 626 · prototype

```
FDelegateHandle UGeometryCollectionComponent::RegisterOnGeometryCollectionPropertyChanged(const FOnGeometryCollectionPropertyChanged & Delegate)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421259)

Комментарий исходника

```
Register / Unregister delegates called when the skeletal mesh property is changed
```

<a id="sym-1422243"></a>

## UGeometryCollectionComponent::UnregisterOnGeometryCollectionPropertyChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 627 · prototype

```
void UGeometryCollectionComponent::UnregisterOnGeometryCollectionPropertyChanged(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421260)

<a id="sym-1422244"></a>

## UGeometryCollectionComponent::IsNavigationRelevant

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 632 · prototype

```
bool UGeometryCollectionComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421258)

Комментарий исходника

```
~ Begin INavRelevantInterface Interface
```

<a id="sym-1422245"></a>

## UGeometryCollectionComponent::CalcBounds

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 636 · prototype

```
FBoxSphereBounds UGeometryCollectionComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421204)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-1422246"></a>

## UGeometryCollectionComponent::CalcLocalBounds

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 637 · function

```
FBoxSphereBounds UGeometryCollectionComponent::CalcLocalBounds() const
```

AST · строки 637–637

```
637 Возвращает ComponentSpaceBounds
```

<a id="sym-1422247"></a>

## UGeometryCollectionComponent::HasAnySockets

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 639 · prototype

```
bool UGeometryCollectionComponent::HasAnySockets() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421318)

<a id="sym-1422248"></a>

## UGeometryCollectionComponent::DoesSocketExist

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 640 · prototype

```
bool UGeometryCollectionComponent::DoesSocketExist(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421319)

<a id="sym-1422249"></a>

## UGeometryCollectionComponent::GetSocketTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 641 · prototype

```
FTransform UGeometryCollectionComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421320)

<a id="sym-1422250"></a>

## UGeometryCollectionComponent::QuerySupportedSockets

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 642 · prototype

```
void UGeometryCollectionComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421321)

<a id="sym-1422251"></a>

## UGeometryCollectionComponent::TickComponent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 644 · prototype

```
void UGeometryCollectionComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421324)

<a id="sym-1422252"></a>

## UGeometryCollectionComponent::AsyncPhysicsTickComponent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 645 · prototype

```
void UGeometryCollectionComponent::AsyncPhysicsTickComponent(float DeltaTime,float SimTime)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421326)

<a id="sym-1422253"></a>

## UGeometryCollectionComponent::CreateSceneProxy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 651 · prototype

```
FPrimitiveSceneProxy * UGeometryCollectionComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421216)

<a id="sym-1422254"></a>

## UGeometryCollectionComponent::OnRegister

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 652 · prototype

```
void UGeometryCollectionComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421327)

<a id="sym-1422255"></a>

## UGeometryCollectionComponent::OnUnregister

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 653 · prototype

```
void UGeometryCollectionComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421328)

<a id="sym-1422256"></a>

## UGeometryCollectionComponent::GetBodyInstance

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 654 · prototype

```
FBodyInstance * UGeometryCollectionComponent::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=-1) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421228)

<a id="sym-1422257"></a>

## UGeometryCollectionComponent::SetNotifyRigidBodyCollision

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 655 · prototype

```
void UGeometryCollectionComponent::SetNotifyRigidBodyCollision(bool bNewNotifyRigidBodyCollision)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421229)

<a id="sym-1422258"></a>

## UGeometryCollectionComponent::CanEditSimulatePhysics

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 656 · prototype

```
bool UGeometryCollectionComponent::CanEditSimulatePhysics()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421230)

<a id="sym-1422259"></a>

## UGeometryCollectionComponent::SetSimulatePhysics

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 657 · prototype

```
void UGeometryCollectionComponent::SetSimulatePhysics(bool bEnabled)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421231)

<a id="sym-1422260"></a>

## UGeometryCollectionComponent::SetEnableGravity

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 658 · prototype

```
void UGeometryCollectionComponent::SetEnableGravity(bool bGravityEnabled)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421232)

<a id="sym-1422261"></a>

## UGeometryCollectionComponent::AddForce

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 659 · prototype

```
void UGeometryCollectionComponent::AddForce(FVector Force,FName BoneName=NAME_None,bool bAccelChange=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421233)

<a id="sym-1422262"></a>

## UGeometryCollectionComponent::AddForceAtLocation

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 660 · prototype

```
void UGeometryCollectionComponent::AddForceAtLocation(FVector Force,FVector WorldLocation,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421234)

<a id="sym-1422263"></a>

## UGeometryCollectionComponent::AddImpulse

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 661 · prototype

```
void UGeometryCollectionComponent::AddImpulse(FVector Impulse,FName BoneName=NAME_None,bool bVelChange=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421235)

<a id="sym-1422264"></a>

## UGeometryCollectionComponent::AddImpulseAtLocation

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 662 · prototype

```
void UGeometryCollectionComponent::AddImpulseAtLocation(FVector Impulse,FVector WorldLocation,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421236)

<a id="sym-1422265"></a>

## UGeometryCollectionComponent::AddRadialForce

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 663 · prototype

```
void UGeometryCollectionComponent::AddRadialForce(FVector Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff,bool bAccelChange=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421238)

<a id="sym-1422266"></a>

## UGeometryCollectionComponent::AddRadialImpulse

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 664 · prototype

```
void UGeometryCollectionComponent::AddRadialImpulse(FVector Origin,float Radius,float Strength,enum ERadialImpulseFalloff Falloff,bool bVelChange=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421239)

<a id="sym-1422267"></a>

## UGeometryCollectionComponent::AddTorqueInRadians

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 665 · prototype

```
void UGeometryCollectionComponent::AddTorqueInRadians(FVector Torque,FName BoneName=NAME_None,bool bAccelChange=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421240)

<a id="sym-1422268"></a>

## UGeometryCollectionComponent::PostLoad

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 666 · prototype

```
void UGeometryCollectionComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421497)

<a id="sym-1422269"></a>

## UGeometryCollectionComponent::SetPhysMaterialOverride

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 667 · prototype

```
void UGeometryCollectionComponent::SetPhysMaterialOverride(UPhysicalMaterial * NewPhysMaterial)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421499)

<a id="sym-1422270"></a>

## UGeometryCollectionComponent::SetLinearDamping

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 668 · prototype

```
void UGeometryCollectionComponent::SetLinearDamping(float InDamping)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421500)

<a id="sym-1422271"></a>

## UGeometryCollectionComponent::SetAngularDamping

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 669 · prototype

```
void UGeometryCollectionComponent::SetAngularDamping(float InDamping)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421502)

<a id="sym-1422272"></a>

## UGeometryCollectionComponent::OnComponentCollisionSettingsChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 672 · prototype

```
void UGeometryCollectionComponent::OnComponentCollisionSettingsChanged(bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421511)

<a id="sym-1422273"></a>

## UGeometryCollectionComponent::CanBeUsedInPhysicsReplication

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 673 · prototype

```
bool UGeometryCollectionComponent::CanBeUsedInPhysicsReplication(const FName BoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421512)

<a id="sym-1422274"></a>

## UGeometryCollectionComponent::SetLinearDampingPerTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 677 · prototype

```
void UGeometryCollectionComponent::SetLinearDampingPerTransform(const TArray<int32> & TransformIndices,float InDamping)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421501)

<a id="sym-1422275"></a>

## UGeometryCollectionComponent::SetAngularDampingPerTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 680 · prototype

```
void UGeometryCollectionComponent::SetAngularDampingPerTransform(const TArray<int32> & TransformIndices,float InDamping)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421503)

<a id="sym-1422276"></a>

## UGeometryCollectionComponent::GetNumMaterials

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 684 · prototype

```
int32 UGeometryCollectionComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421442)

<a id="sym-1422277"></a>

## UGeometryCollectionComponent::GetMaterial

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 685 · prototype

```
UMaterialInterface * UGeometryCollectionComponent::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421443)

<a id="sym-1422278"></a>

## UGeometryCollectionComponent::GetUsedMaterials

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 686 · prototype

```
void UGeometryCollectionComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421444)

<a id="sym-1422279"></a>

## UGeometryCollectionComponent::GetMaterialRelevance

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 688 · prototype

```
FMaterialRelevance UGeometryCollectionComponent::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421445)

<a id="sym-1422280"></a>

## UGeometryCollectionComponent::GetMaterialRelevance

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 689 · prototype

```
FMaterialRelevance UGeometryCollectionComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421446)

<a id="sym-1422281"></a>

## UGeometryCollectionComponent::GetLocalBounds

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 702 · function

```
FBox UGeometryCollectionComponent::GetLocalBounds() const
```

AST · строки 702–702

```
702 Возвращает ComponentSpaceBounds
```

<a id="sym-1422282"></a>

## UGeometryCollectionComponent::ApplyExternalStrain

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 714 · prototype

```
void UGeometryCollectionComponent::ApplyExternalStrain(int32 ItemIndex,const FVector & Location,float Radius=0,int32 PropagationDepth=0,float PropagationFactor=1,float Strain=0)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421467)

Комментарий исходника

```
Apply an external strain to specific piece of the geometry collection
@param ItemIndex item index ( from HitResult) of the piece to apply strain on
@param Location world location of where to apply the strain
@param Radius radius from the location point to apply the strain to ( using the center of mass of the pieces )
@param PropagationDepth How many level of connection to follow to propagate the strain through
@param PropagationFactor when using propagation, the factor to multiply the strain from one level to the other, allowing falloff effect
@param Strain strain / damage to apply
```

<a id="sym-1422283"></a>

## UGeometryCollectionComponent::ApplyInternalStrain

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 726 · prototype

```
void UGeometryCollectionComponent::ApplyInternalStrain(int32 ItemIndex,const FVector & Location,float Radius=0,int32 PropagationDepth=0,float PropagationFactor=1,float Strain=0)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421468)

Комментарий исходника

```
Apply an internal strain to specific piece of the geometry collection
@param ItemIndex item index ( from HitResult) of the piece to apply strain on
@param Location world location of where to apply the strain
@param Radius radius from the location point to apply the strain to ( using the center of mass of the pieces )
@param PropagationDepth How many level of connection to follow to propagate the strain through
@param PropagationFactor when using propagation, the factor to multiply the strain from one level to the other, allowing falloff effect
@param Strain strain / damage to apply
```

<a id="sym-1422284"></a>

## UGeometryCollectionComponent::CrumbleCluster

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 733 · prototype

```
void UGeometryCollectionComponent::CrumbleCluster(int32 ItemIndex)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421469)

Комментарий исходника

```
Crumbe a cluster into all its pieces
@param ItemIndex item index ( from HitResult) of the cluster to crumble
```

<a id="sym-1422285"></a>

## UGeometryCollectionComponent::CrumbleActiveClusters

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 740 · prototype

```
void UGeometryCollectionComponent::CrumbleActiveClusters()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421470)

Комментарий исходника

```
Crumbe active clusters for this entire geometry collection
this will apply to internal and regular clusters
```

<a id="sym-1422286"></a>

## UGeometryCollectionComponent::SetAnchoredByIndex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 746 · prototype

```
void UGeometryCollectionComponent::SetAnchoredByIndex(int32 Index,bool bAnchored)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421471)

Комментарий исходника

```
Set a piece or cluster to be anchored or not
```

<a id="sym-1422287"></a>

## UGeometryCollectionComponent::SetAnchoredByBox

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 752 · prototype

```
void UGeometryCollectionComponent::SetAnchoredByBox(FBox WorldSpaceBox,bool bAnchored,int32 MaxLevel=-1)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421472)

Комментарий исходника

```
Set all pieces within a world space bounding box to be anchored or not
```

<a id="sym-1422288"></a>

## UGeometryCollectionComponent::SetAnchoredByTransformedBox

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 758 · prototype

```
void UGeometryCollectionComponent::SetAnchoredByTransformedBox(FBox Box,FTransform Transform,bool bAnchored,int32 MaxLevel=-1)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421473)

Комментарий исходника

```
Set all pieces within a world transformed bounding box to be anchored or not
```

<a id="sym-1422289"></a>

## UGeometryCollectionComponent::RemoveAllAnchors

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 764 · prototype

```
void UGeometryCollectionComponent::RemoveAllAnchors()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421474)

Комментарий исходника

```
this will remove anchors on all the pieces ( including the static and kinematic initial states ones ) of the geometry colection
```

<a id="sym-1422290"></a>

## UGeometryCollectionComponent::ApplyBreakingLinearVelocity

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 773 · prototype

```
void UGeometryCollectionComponent::ApplyBreakingLinearVelocity(int32 ItemIndex,const FVector & LinearVelocity)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421475)

Комментарий исходника

```
Apply linear velocity on breaking pieces for a specific cluster
If ItemIndex does not represent a cluster this will do nothing  
@param ItemIndex item index ( from HitResult) of the cluster owning the breaking pieces to apply velocity on
@param LinearVelocity linear velocity to apply
```

<a id="sym-1422291"></a>

## UGeometryCollectionComponent::ApplyBreakingAngularVelocity

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 782 · prototype

```
void UGeometryCollectionComponent::ApplyBreakingAngularVelocity(int32 ItemIndex,const FVector & AngularVelocity)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421476)

Комментарий исходника

```
Apply linear velocity on breaking pieces for a specific cluster
If ItemIndex does not represent a cluster this will do nothing  
@param ItemIndex item index ( from HitResult) of the cluster owning the breaking pieces to apply velocity on
@param AngularVelocity linear velocity to apply
```

<a id="sym-1422292"></a>

## UGeometryCollectionComponent::ApplyLinearVelocity

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 790 · prototype

```
void UGeometryCollectionComponent::ApplyLinearVelocity(int32 ItemIndex,const FVector & LinearVelocity)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421477)

Комментарий исходника

```
Apply linear velocity on specific piece 
@param ItemIndex item index ( from HitResult) of the piece to apply velocity on
@param LinearVelocity linear velocity to apply
```

<a id="sym-1422293"></a>

## UGeometryCollectionComponent::ApplyAngularVelocity

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 798 · prototype

```
void UGeometryCollectionComponent::ApplyAngularVelocity(int32 ItemIndex,const FVector & AngularVelocity)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421478)

Комментарий исходника

```
Apply angular velocity on specific piece 
@param ItemIndex item index ( from HitResult) of the piece to apply velocity on
@param AngularVelocity linear velocity to apply
```

<a id="sym-1422294"></a>

## UGeometryCollectionComponent::GetInitialLevel

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 807 · prototype

```
int32 UGeometryCollectionComponent::GetInitialLevel(int32 ItemIndex)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421479)

Комментарий исходника

```
Get the initial level of a specific piece
Initial level means the level as it is in the unbroken state 
@param ItemIndex item index ( from HitResult) of the cluster to get level from
@param Level of the piece ( 0 for root level and positive for the rest )
```

<a id="sym-1422295"></a>

## UGeometryCollectionComponent::GetRootIndex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 811 · prototype

```
int32 UGeometryCollectionComponent::GetRootIndex() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421480)

Комментарий исходника

```
Get the root item index of the hierarchy
```

<a id="sym-1422296"></a>

## UGeometryCollectionComponent::GetRootInitialTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 815 · prototype

```
FTransform UGeometryCollectionComponent::GetRootInitialTransform() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421481)

Комментарий исходника

```
Get the root item initial transform in world space
```

<a id="sym-1422297"></a>

## UGeometryCollectionComponent::GetRootCurrentTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 819 · prototype

```
FTransform UGeometryCollectionComponent::GetRootCurrentTransform() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421482)

Комментарий исходника

```
Get the root item current world transform
```

<a id="sym-1422298"></a>

## UGeometryCollectionComponent::GetRootCurrentComponentSpaceTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 821 · prototype

```
FTransform UGeometryCollectionComponent::GetRootCurrentComponentSpaceTransform() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421483)

<a id="sym-1422299"></a>

## UGeometryCollectionComponent::GetRootParticleMassOffset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 823 · prototype

```
FTransform UGeometryCollectionComponent::GetRootParticleMassOffset() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421484)

<a id="sym-1422300"></a>

## UGeometryCollectionComponent::IsRootBroken

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 827 · function

```
bool UGeometryCollectionComponent::IsRootBroken() const
```

Возвращает результат BrokenAndDecayedStates.GetIsRootBroken без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–827

```
827 Возвращает BrokenAndDecayedStates.GetIsRootBroken()
```

<a id="sym-1422301"></a>

## UGeometryCollectionComponent::GetInitialLocalRestTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 834 · prototype

```
TArray<FTransform> UGeometryCollectionComponent::GetInitialLocalRestTransforms() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421485)

Комментарий исходника

```
Get the initial rest transforms in component (local) space  space, 
they are the transforms as defined in the rest collection asset
```

<a id="sym-1422302"></a>

## UGeometryCollectionComponent::GetLocalRestTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 842 · prototype

```
TArray<FTransform> UGeometryCollectionComponent::GetLocalRestTransforms(bool bInitialTransforms=false) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421486)

Комментарий исходника

```
Get the rest transforms in component (local) space  space,
if none have been set by SetLocalRestTransforms or if RestTransform property is empty , then the initial ones are returned
@param bInitialTransform force the initial transforms to be returned ( false by default )
```

<a id="sym-1422303"></a>

## UGeometryCollectionComponent::SetLocalRestTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 849 · prototype

```
void UGeometryCollectionComponent::SetLocalRestTransforms(const TArray<FTransform> & Transforms,bool bOnlyLeaves)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421487)

Комментарий исходника

```
Set the local rest transform, this may be different from the rest collection 
If the geometry collection is already simulating those matrices will be overriden by the physics state updates
```

<a id="sym-1422304"></a>

## UGeometryCollectionComponent::GetMassAndExtents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 857 · prototype

```
void UGeometryCollectionComponent::GetMassAndExtents(int32 ItemIndex,float & OutMass,FBox & OutExtents)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421491)

Комментарий исходника

```
Get mass and extent of a specific piece
@param ItemIndex item index ( from HitResult) of the cluster to get level from
@param Level of the piece ( 0 for root level and positive for the rest )
```

<a id="sym-1422305"></a>

## UGeometryCollectionComponent::GetMass

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 860 · prototype

```
float UGeometryCollectionComponent::GetMass() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421493)

Комментарий исходника

```
Returns the mass of this component in kg.
```

<a id="sym-1422306"></a>

## UGeometryCollectionComponent::CalculateMass

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 863 · prototype

```
float UGeometryCollectionComponent::CalculateMass(FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421494)

Комментарий исходника

```
Returns the calculated mass in kg. This is not 100% exactly the mass physx will calculate, but it is very close ( difference < 0.1kg ).
```

<a id="sym-1422307"></a>

## UGeometryCollectionComponent::SetRestCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 867 · prototype

```
void UGeometryCollectionComponent::SetRestCollection(const UGeometryCollection * RestCollectionIn,bool bApplyAssetDefaults=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421387)

Комментарий исходника

```
RestCollection
```

<a id="sym-1422308"></a>

## UGeometryCollectionComponent::ResetState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 871 · prototype

```
void UGeometryCollectionComponent::ResetState()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421388)

Комментарий исходника

```
Reset the state of the component : object will be rest to be unbroken and physics will reset accordingly
```

<a id="sym-1422309"></a>

## UGeometryCollectionComponent::GetDebugInfo

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 875 · prototype

```
FString UGeometryCollectionComponent::GetDebugInfo()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421389)

Комментарий исходника

```
RestCollection
```

<a id="sym-1422310"></a>

## UGeometryCollectionComponent::GetRestCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 877 · function

```
const UGeometryCollection * UGeometryCollectionComponent::GetRestCollection() const
```

AST · строки 877–877

```
877 Возвращает RestCollection
```

<a id="sym-1422311"></a>

## UGeometryCollectionComponent::EditRestCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 879 · function

```
FGeometryCollectionEdit UGeometryCollectionComponent::EditRestCollection(GeometryCollection::EEditUpdate EditUpdate=GeometryCollection::EEditUpdate::RestPhysicsDynamic,bool bShapeIsUnchanged=false)
```

Возвращает результат FGeometryCollectionEdit с аргументами this, EditUpdate, bShapeIsUnchanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–879

```
879 Возвращает FGeometryCollectionEdit(this, EditUpdate, bShapeIsUnchanged)
```

<a id="sym-1422312"></a>

## UGeometryCollectionComponent::EditBoneSelection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 881 · function

```
FScopedColorEdit UGeometryCollectionComponent::EditBoneSelection(bool bForceUpdate=false)
```

Возвращает результат FScopedColorEdit с аргументами this, bForceUpdate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–881

```
881 Возвращает FScopedColorEdit(this, bForceUpdate)
```

<a id="sym-1422313"></a>

## UGeometryCollectionComponent::SelectEmbeddedGeometry

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 884 · prototype

```
void UGeometryCollectionComponent::SelectEmbeddedGeometry()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421447)

Комментарий исходника

```
Propagate bone selection to embedded geometry components.
```

<a id="sym-1422314"></a>

## UGeometryCollectionComponent::SetEnableDamageFromCollision

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 888 · prototype

```
void UGeometryCollectionComponent::SetEnableDamageFromCollision(bool bValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421510)

<a id="sym-1422315"></a>

## UGeometryCollectionComponent::SetAbandonedParticleCollisionProfileName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 892 · prototype

```
void UGeometryCollectionComponent::SetAbandonedParticleCollisionProfileName(FName CollisionProfile)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421368)

<a id="sym-1422316"></a>

## UGeometryCollectionComponent::SetPerLevelCollisionProfileNames

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 895 · prototype

```
void UGeometryCollectionComponent::SetPerLevelCollisionProfileNames(const TArray<FName> & ProfileNames)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421369)

<a id="sym-1422317"></a>

## UGeometryCollectionComponent::SetPerParticleCollisionProfileName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 898 · prototype

```
void UGeometryCollectionComponent::SetPerParticleCollisionProfileName(const TArray<int32> & BoneIds,FName ProfileName)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421374)

<a id="sym-1422318"></a>

## UGeometryCollectionComponent::SetPerParticleCollisionProfileName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 900 · prototype

```
void UGeometryCollectionComponent::SetPerParticleCollisionProfileName(const TSet<int32> & BoneIds,FName ProfileName)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421371)

<a id="sym-1422319"></a>

## UGeometryCollectionComponent::SetParticleCollisionProfileName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 902 · prototype

```
void UGeometryCollectionComponent::SetParticleCollisionProfileName(int32 BoneId,FName ProfileName,FGCCollisionProfileScopedTransaction & InProfileNameUpdateTransaction)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421373)

<a id="sym-1422320"></a>

## UGeometryCollectionComponent::UpdatePerParticleCollisionProfilesNum

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 906 · prototype

```
bool UGeometryCollectionComponent::UpdatePerParticleCollisionProfilesNum()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421372)

<a id="sym-1422321"></a>

## UGeometryCollectionComponent::GetNumElements

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 911 · prototype

```
int32 UGeometryCollectionComponent::GetNumElements(FName Group) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421205)

Комментарий исходника

```
API for getting at geometry collection data
```

<a id="sym-1422322"></a>

## UGeometryCollectionComponent::UpdateCachedBounds

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 914 · prototype

```
void UGeometryCollectionComponent::UpdateCachedBounds()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421213)

Комментарий исходника

```
Update cached bounds; used e.g. when updating the exploded view of the geometry collection
```

<a id="sym-1422323"></a>

## UGeometryCollectionComponent::GetParent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 954 · prototype

```
COPY_ON_WRITE_ATTRIBUTES int32 UGeometryCollectionComponent::GetParent(int32 Index) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421182)

<a id="sym-1422324"></a>

## UGeometryCollectionComponent::GetParentArrayRest

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 955 · prototype

```
const TManagedArray<int32> & UGeometryCollectionComponent::GetParentArrayRest() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421183)

<a id="sym-1422325"></a>

## UGeometryCollectionComponent::ApplyAssetDefaults

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 962 · prototype

```
void UGeometryCollectionComponent::ApplyAssetDefaults()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421386)

Комментарий исходника

```
Apply default values from asset ( damage related data and physics material )
```

<a id="sym-1422326"></a>

## UGeometryCollectionComponent::SetGravityGroupIndex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 980 · prototype

```
void UGeometryCollectionComponent::SetGravityGroupIndex(int32 InGravityGroupIndex)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421207)

<a id="sym-1422327"></a>

## UGeometryCollectionComponent::SetOneWayInteractionLevel

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 988 · prototype

```
void UGeometryCollectionComponent::SetOneWayInteractionLevel(int32 InOneWayInteractionLevel)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421208)

<a id="sym-1422328"></a>

## UGeometryCollectionComponent::SetDensityFromPhysicsMaterial

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 995 · prototype

```
void UGeometryCollectionComponent::SetDensityFromPhysicsMaterial(bool bInDensityFromPhysicsMaterial)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421212)

<a id="sym-1422329"></a>

## UGeometryCollectionComponent::SetDamageModel

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1027 · prototype

```
void UGeometryCollectionComponent::SetDamageModel(EDamageModelTypeEnum InDamageModel)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421206)

<a id="sym-1422330"></a>

## UGeometryCollectionComponent::GetDamageThreshold

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1033 · function

```
TArray<float> UGeometryCollectionComponent::GetDamageThreshold() const
```

AST · строки 1033–1033

```
1033 Возвращает DamageThreshold
```

<a id="sym-1422331"></a>

## UGeometryCollectionComponent::SetDamageThreshold

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1036 · prototype

```
void UGeometryCollectionComponent::SetDamageThreshold(const TArray<float> & InDamageThreshold)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421209)

<a id="sym-1422332"></a>

## UGeometryCollectionComponent::SetUseMaterialDamageModifiers

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1047 · prototype

```
void UGeometryCollectionComponent::SetUseMaterialDamageModifiers(bool bInUseMaterialDamageModifiers)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421211)

<a id="sym-1422333"></a>

## UGeometryCollectionComponent::SetDamagePropagationData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1054 · prototype

```
void UGeometryCollectionComponent::SetDamagePropagationData(const FGeometryCollectionDamagePropagationData & InDamagePropagationData)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421210)

<a id="sym-1422334"></a>

## UGeometryCollectionComponent::ApplyKinematicField

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1124 · prototype

```
void UGeometryCollectionComponent::ApplyKinematicField(float Radius,FVector Position)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421427)

Комментарий исходника

```
SetDynamicState
   This function will dispatch a command to the physics thread to apply
   a kinematic to dynamic state change for the geo collection particles within the field.

 @param Radius Radial influence from the position
   @param Position The location of the command
```

<a id="sym-1422335"></a>

## UGeometryCollectionComponent::ApplyPhysicsField

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1141 · prototype

```
void UGeometryCollectionComponent::ApplyPhysicsField(bool Enabled,EGeometryCollectionPhysicsTypeEnum Target,UFieldSystemMetaData * MetaData,UFieldNodeBase * Field)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421428)

Комментарий исходника

```
AddPhysicsField
   This function will dispatch a command to the physics thread to apply
   a generic evaluation of a user defined transient field network. See documentation,
   for examples of how to recreate variations of the above generic
   fields using field networks

 @param Enabled Is this force enabled for evaluation.
   @param Target Type of field supported by the solver.
   @param MetaData Meta data used to assist in evaluation
   @param Field Base evaluation node for the field network.
```

<a id="sym-1422336"></a>

## UGeometryCollectionComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1150 · prototype

```
UGeometryCollectionComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FNotifyGeometryCollectionPhysicsStateChange,UGeometryCollectionComponent *,FracturedComponent)
```

Явное объявление · строки 1150–1150

```
Объявляет многоадресный делегат. Аргументы объявления — (FNotifyGeometryCollectionPhysicsStateChange,UGeometryCollectionComponent *,FracturedComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1422337"></a>

## UGeometryCollectionComponent::GetIsObjectDynamic

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1155 · prototype

```
bool UGeometryCollectionComponent::GetIsObjectDynamic() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421429)

<a id="sym-1422338"></a>

## UGeometryCollectionComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1157 · prototype

```
UGeometryCollectionComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FNotifyGeometryCollectionPhysicsLoadingStateChange,UGeometryCollectionComponent *,FracturedComponent)
```

Явное объявление · строки 1157–1157

```
Объявляет многоадресный делегат. Аргументы объявления — (FNotifyGeometryCollectionPhysicsLoadingStateChange,UGeometryCollectionComponent *,FracturedComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1422339"></a>

## UGeometryCollectionComponent::GetIsObjectLoading

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1161 · function

```
bool UGeometryCollectionComponent::GetIsObjectLoading()
```

AST · строки 1161–1161

```
1161 Возвращает IsObjectLoading
```

<a id="sym-1422340"></a>

## UGeometryCollectionComponent::GetNotifyTrailing

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1168 · function

```
bool UGeometryCollectionComponent::GetNotifyTrailing() const
```

AST · строки 1168–1168

```
1168 Возвращает bNotifyTrailing
```

<a id="sym-1422341"></a>

## UGeometryCollectionComponent::SetShowBoneColors

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1170 · function

```
void UGeometryCollectionComponent::SetShowBoneColors(bool ShowBoneColorsIn)
```

Выполняет присваивание bShowBoneColors из ShowBoneColorsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1170–1170

```
1170 Записывает в bShowBoneColors значение ShowBoneColorsIn
```

<a id="sym-1422342"></a>

## UGeometryCollectionComponent::GetShowBoneColors

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1171 · function

```
bool UGeometryCollectionComponent::GetShowBoneColors() const
```

AST · строки 1171–1171

```
1171 Возвращает bShowBoneColors
```

<a id="sym-1422343"></a>

## UGeometryCollectionComponent::GetEnableBoneSelection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1172 · function

```
bool UGeometryCollectionComponent::GetEnableBoneSelection() const
```

AST · строки 1172–1172

```
1172 Возвращает bEnableBoneSelection
```

<a id="sym-1422344"></a>

## UGeometryCollectionComponent::GetSuppressSelectionMaterial

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1174 · prototype

```
bool UGeometryCollectionComponent::GetSuppressSelectionMaterial() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421432)

<a id="sym-1422345"></a>

## UGeometryCollectionComponent::GetBoneSelectedMaterialID

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1177 · function

```
const int UGeometryCollectionComponent::GetBoneSelectedMaterialID() const
```

AST · строки 1177–1180

```
1179 Возвращает INDEX_NONE
```

<a id="sym-1422346"></a>

## UGeometryCollectionComponent::GetSelectedBones

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1183 · function

```
const TArray<int32> & UGeometryCollectionComponent::GetSelectedBones() const
```

Границы Ctags · строки 1183–1183

```
1183 Возвращает SelectedBones
```

<a id="sym-1422347"></a>

## UGeometryCollectionComponent::GetHighlightedBones

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1184 · function

```
const TArray<int32> & UGeometryCollectionComponent::GetHighlightedBones() const
```

Границы Ctags · строки 1184–1184

```
1184 Возвращает HighlightedBones
```

<a id="sym-1422348"></a>

## UGeometryCollectionComponent::GetInnerChaosScene

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1187 · prototype

```
FPhysScene_Chaos * UGeometryCollectionComponent::GetInnerChaosScene() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421433)

<a id="sym-1422349"></a>

## UGeometryCollectionComponent::GetPhysicsSolverActor

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1188 · prototype

```
AChaosSolverActor * UGeometryCollectionComponent::GetPhysicsSolverActor() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421434)

<a id="sym-1422350"></a>

## UGeometryCollectionComponent::GetPhysicsProxy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1190 · function

```
const FGeometryCollectionPhysicsProxy * UGeometryCollectionComponent::GetPhysicsProxy() const
```

AST · строки 1190–1190

```
1190 Возвращает PhysicsProxy
```

<a id="sym-1422351"></a>

## UGeometryCollectionComponent::GetPhysicsProxy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1191 · function

```
FGeometryCollectionPhysicsProxy * UGeometryCollectionComponent::GetPhysicsProxy()
```

AST · строки 1191–1191

```
1191 Возвращает PhysicsProxy
```

<a id="sym-1422352"></a>

## UGeometryCollectionComponent::EnableTransformSelectionMode

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1195 · prototype

```
void UGeometryCollectionComponent::EnableTransformSelectionMode(bool bEnable)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421449)

Комментарий исходника

```
Enable/disable the scene proxy per transform selection mode. When disabled the per material id default selection is used instead.
```

<a id="sym-1422353"></a>

## UGeometryCollectionComponent::GetIsTransformSelectionMode

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1196 · function

```
bool UGeometryCollectionComponent::GetIsTransformSelectionMode() const
```

AST · строки 1196–1196

```
1196 Возвращает bIsTransformSelectionModeEnabled
```

<a id="sym-1422354"></a>

## UGeometryCollectionComponent::ForceRenderUpdateConstantData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1201 · function

```
void UGeometryCollectionComponent::ForceRenderUpdateConstantData()
```

Передаёт управление MarkRenderStateDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1201–1201

```
1201 Вызывает MarkRenderStateDirty()
```

<a id="sym-1422355"></a>

## UGeometryCollectionComponent::ForceRenderUpdateDynamicData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1204 · function

```
void UGeometryCollectionComponent::ForceRenderUpdateDynamicData()
```

Передаёт управление MarkRenderDynamicDataDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1204–1204

```
1204 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1422356"></a>

## UGeometryCollectionComponent::GetDisabledFlags

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1209 · function

```
const TArray<bool> & UGeometryCollectionComponent::GetDisabledFlags() const
```

Границы Ctags · строки 1209–1209

```
1209 Возвращает DisabledFlags
```

<a id="sym-1422357"></a>

## UGeometryCollectionComponent::OnCreatePhysicsState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1211 · prototype

```
void UGeometryCollectionComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421335)

<a id="sym-1422358"></a>

## UGeometryCollectionComponent::RegisterAndInitializePhysicsProxy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1212 · prototype

```
void UGeometryCollectionComponent::RegisterAndInitializePhysicsProxy()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421337)

<a id="sym-1422359"></a>

## UGeometryCollectionComponent::OnDestroyPhysicsState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1213 · prototype

```
void UGeometryCollectionComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421378)

<a id="sym-1422360"></a>

## UGeometryCollectionComponent::ShouldCreatePhysicsState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1214 · prototype

```
bool UGeometryCollectionComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421217)

<a id="sym-1422361"></a>

## UGeometryCollectionComponent::HasValidPhysicsState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1215 · prototype

```
bool UGeometryCollectionComponent::HasValidPhysicsState() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421218)

<a id="sym-1422362"></a>

## UGeometryCollectionComponent::MoveComponentImpl

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1217 · prototype

```
bool UGeometryCollectionComponent::MoveComponentImpl(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * Hit,EMoveComponentFlags MoveFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421316)

<a id="sym-1422363"></a>

## UGeometryCollectionComponent::OnUpdateTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1218 · prototype

```
void UGeometryCollectionComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421317)

<a id="sym-1422364"></a>

## UGeometryCollectionComponent::SetNotifyBreaks

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1228 · prototype

```
void UGeometryCollectionComponent::SetNotifyBreaks(bool bNewNotifyBreaks)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421219)

Комментарий исходника

```
Changes whether or not this component will get future break notifications.
```

<a id="sym-1422365"></a>

## UGeometryCollectionComponent::SetNotifyRemovals

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1232 · prototype

```
void UGeometryCollectionComponent::SetNotifyRemovals(bool bNewNotifyRemovals)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421220)

Комментарий исходника

```
Changes whether or not this component will get future removal notifications.
```

<a id="sym-1422366"></a>

## UGeometryCollectionComponent::SetNotifyCrumblings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1236 · prototype

```
void UGeometryCollectionComponent::SetNotifyCrumblings(bool bNewNotifyCrumblings,bool bNewCrumblingEventIncludesChildren=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421221)

Комментарий исходника

```
Changes whether or not this component will get future crumbling notifications.
```

<a id="sym-1422367"></a>

## UGeometryCollectionComponent::SetNotifyTrailings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1240 · prototype

```
void UGeometryCollectionComponent::SetNotifyTrailings(bool bNewNotifyTrailings)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421222)

Комментарий исходника

```
Changes whether or not this component will get future trailing notifications.
```

<a id="sym-1422368"></a>

## UGeometryCollectionComponent::SetNotifyGlobalBreaks

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1244 · prototype

```
void UGeometryCollectionComponent::SetNotifyGlobalBreaks(bool bNewNotifyGlobalBreaks)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421223)

Комментарий исходника

```
Changes whether or not this component will get future global break notifications.
```

<a id="sym-1422369"></a>

## UGeometryCollectionComponent::SetNotifyGlobalCollision

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1248 · prototype

```
void UGeometryCollectionComponent::SetNotifyGlobalCollision(bool bNewNotifyGlobalCollisions)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421224)

Комментарий исходника

```
Changes whether or not this component will get future global collision notifications.
```

<a id="sym-1422370"></a>

## UGeometryCollectionComponent::SetNotifyGlobalRemovals

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1252 · prototype

```
void UGeometryCollectionComponent::SetNotifyGlobalRemovals(bool bNewNotifyGlobalRemovals)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421225)

Комментарий исходника

```
Changes whether or not this component will get future global removal notifications.
```

<a id="sym-1422371"></a>

## UGeometryCollectionComponent::SetNotifyGlobalCrumblings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1256 · prototype

```
void UGeometryCollectionComponent::SetNotifyGlobalCrumblings(bool bNewNotifyGlobalCrumblings,bool bGlobalNewCrumblingEventIncludesChildren)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421226)

Комментарий исходника

```
Changes whether or not this component will get future global crumbling notifications.
```

<a id="sym-1422372"></a>

## UGeometryCollectionComponent::SetNotifyGlobalTrailings

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1260 · prototype

```
void UGeometryCollectionComponent::SetNotifyGlobalTrailings(bool bNewNotifyGlobalTrailings)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421227)

Комментарий исходника

```
Changes whether or not this component will get future global trailing notifications.
```

<a id="sym-1422373"></a>

## UGeometryCollectionComponent::NotifyBreak

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1263 · function

```
void UGeometryCollectionComponent::NotifyBreak(const FChaosBreakEvent & Event)
```

Границы Ctags · строки 1263–1263

```
1263 Пустое тело функции.
```

<a id="sym-1422374"></a>

## UGeometryCollectionComponent::NotifyRemoval

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1266 · function

```
void UGeometryCollectionComponent::NotifyRemoval(const FChaosRemovalEvent & Event)
```

Границы Ctags · строки 1266–1266

```
1266 Пустое тело функции.
```

<a id="sym-1422375"></a>

## UGeometryCollectionComponent::IsFullyDecayed

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1284 · prototype

```
bool UGeometryCollectionComponent::IsFullyDecayed() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421241)

<a id="sym-1422376"></a>

## UGeometryCollectionComponent::DispatchBreakEvent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1286 · prototype

```
void UGeometryCollectionComponent::DispatchBreakEvent(const FChaosBreakEvent & Event)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421244)

<a id="sym-1422377"></a>

## UGeometryCollectionComponent::DispatchRemovalEvent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1288 · prototype

```
void UGeometryCollectionComponent::DispatchRemovalEvent(const FChaosRemovalEvent & Event)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421245)

<a id="sym-1422378"></a>

## UGeometryCollectionComponent::DispatchCrumblingEvent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1290 · prototype

```
void UGeometryCollectionComponent::DispatchCrumblingEvent(const FChaosCrumblingEvent & Event)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421246)

<a id="sym-1422379"></a>

## UGeometryCollectionComponent::DoCustomNavigableGeometryExport

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1298 · prototype

```
bool UGeometryCollectionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421247)

<a id="sym-1422380"></a>

## UGeometryCollectionComponent::GetPhysicalMaterial

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1301 · prototype

```
UPhysicalMaterial * UGeometryCollectionComponent::GetPhysicalMaterial() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421249)

Комментарий исходника

```
Gets the physical material to use for this geometry collection, taking into account instance overrides and render materials
```

<a id="sym-1422381"></a>

## UGeometryCollectionComponent::InitializeEmbeddedGeometry

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1304 · prototype

```
void UGeometryCollectionComponent::InitializeEmbeddedGeometry()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421452)

Комментарий исходника

```
Update component structure to reflect any changes to the embedded geometry
```

<a id="sym-1422382"></a>

## UGeometryCollectionComponent::RefreshEmbeddedGeometry

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1307 · prototype

```
void UGeometryCollectionComponent::RefreshEmbeddedGeometry()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421250)

Комментарий исходника

```
Update instanced static mesh components to reflect internal embedded geometry state.
```

<a id="sym-1422383"></a>

## UGeometryCollectionComponent::SetEmbeddedGeometrySelectable

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1310 · prototype

```
void UGeometryCollectionComponent::SetEmbeddedGeometrySelectable(bool bSelectableIn)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421251)

<a id="sym-1422384"></a>

## UGeometryCollectionComponent::ForceNativeRendering

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1311 · prototype

```
void UGeometryCollectionComponent::ForceNativeRendering(bool bForce)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421252)

<a id="sym-1422385"></a>

## UGeometryCollectionComponent::EmbeddedIndexToTransformIndex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1312 · prototype

```
int32 UGeometryCollectionComponent::EmbeddedIndexToTransformIndex(const UInstancedStaticMeshComponent * ISMComponent,int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421253)

<a id="sym-1422386"></a>

## UGeometryCollectionComponent::GetBoneColors

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1313 · prototype

```
void UGeometryCollectionComponent::GetBoneColors(TArray<FColor> & OutColors) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421311)

<a id="sym-1422387"></a>

## UGeometryCollectionComponent::GetHiddenTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1314 · prototype

```
void UGeometryCollectionComponent::GetHiddenTransforms(TArray<bool> & OutHiddenTransforms) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421313)

<a id="sym-1422388"></a>

## UGeometryCollectionComponent::GetRestTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1317 · prototype

```
void UGeometryCollectionComponent::GetRestTransforms(TArray<FMatrix44f> & OutRestTransforms) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421314)

<a id="sym-1422389"></a>

## UGeometryCollectionComponent::GetRunTimeDataCollector

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1320 · prototype

```
const FDamageCollector * UGeometryCollectionComponent::GetRunTimeDataCollector() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421377)

<a id="sym-1422390"></a>

## UGeometryCollectionComponent::SetRestState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1324 · prototype

```
void UGeometryCollectionComponent::SetRestState(TArray<FTransform> && InRestTransforms)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421255)

Комментарий исходника

```
#todo should this only be available in editor?
```

<a id="sym-1422391"></a>

## UGeometryCollectionComponent::ResetRestTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1327 · prototype

```
void UGeometryCollectionComponent::ResetRestTransforms()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421254)

Комментарий исходника

```
this reset the rest transform to use the rest collection asset ones
```

<a id="sym-1422392"></a>

## UGeometryCollectionComponent::SetDynamicState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1330 · prototype

```
void UGeometryCollectionComponent::SetDynamicState(const Chaos::EObjectStateType & NewDynamicState)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421308)

Комментарий исходника

```
Set the dynamic state for all bodies in the DynamicCollection.
```

<a id="sym-1422393"></a>

## UGeometryCollectionComponent::SetInitialTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1333 · prototype

```
void UGeometryCollectionComponent::SetInitialTransforms(const TArray<FTransform> & InitialTransforms)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421309)

Комментарий исходника

```
Set transforms for all bodies in the DynamicCollection.
```

<a id="sym-1422394"></a>

## UGeometryCollectionComponent::SetInitialClusterBreaks

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1336 · prototype

```
void UGeometryCollectionComponent::SetInitialClusterBreaks(const TArray<int32> & ReleaseIndices)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421310)

Комментарий исходника

```
Modify DynamicCollection transform hierarchy to effect cluster breaks releasing the specified indices.
```

<a id="sym-1422395"></a>

## UGeometryCollectionComponent::GetGlobalMatrices

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1340 · function

```
TArray<FMatrix> UGeometryCollectionComponent::GetGlobalMatrices()
```

Возвращает результат ComputeGlobalMatricesFromComponentSpaceTransforms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1340–1340

```
1340 Возвращает ComputeGlobalMatricesFromComponentSpaceTransforms()
```

<a id="sym-1422396"></a>

## UGeometryCollectionComponent::GetComponentSpaceTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1343 · prototype

```
TArray<FTransform> UGeometryCollectionComponent::GetComponentSpaceTransforms()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421266)

<a id="sym-1422397"></a>

## UGeometryCollectionComponent::GetComponentSpaceTransforms3f

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1345 · prototype

```
const TArray<FTransform3f> & UGeometryCollectionComponent::GetComponentSpaceTransforms3f()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421268)

<a id="sym-1422398"></a>

## UGeometryCollectionComponent::GetCurrentTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1352 · prototype

```
TArray<FTransform> UGeometryCollectionComponent::GetCurrentTransforms()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421488)

Комментарий исходника

```
Get current transforms
The transforms are representing the center of mass of each piece and are in component space
```

<a id="sym-1422399"></a>

## UGeometryCollectionComponent::GetCurrentTransformsFromIndices

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1359 · prototype

```
TArray<FTransform> UGeometryCollectionComponent::GetCurrentTransformsFromIndices(const TArray<int32> & TransformIndices)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421489)

Комментарий исходника

```
Get current transforms from a specific list of indices
The transforms are representing the center of mass of each piece and are in component space
```

<a id="sym-1422400"></a>

## UGeometryCollectionComponent::GetDynamicCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1361 · prototype

```
const FGeometryDynamicCollection * UGeometryCollectionComponent::GetDynamicCollection() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421269)

<a id="sym-1422401"></a>

## UGeometryCollectionComponent::GetDynamicCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1362 · prototype

```
FGeometryDynamicCollection * UGeometryCollectionComponent::GetDynamicCollection()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421270)

<a id="sym-1422402"></a>

## UGeometryCollectionComponent::SetUpdateNavigationInTick

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1364 · function

```
void UGeometryCollectionComponent::SetUpdateNavigationInTick(const bool bUpdateInTick)
```

Выполняет присваивание bUpdateNavigationInTick из bUpdateInTick. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1364–1364

```
1364 Записывает в bUpdateNavigationInTick значение bUpdateInTick
```

<a id="sym-1422403"></a>

## UGeometryCollectionComponent::SetUseRootProxyForNavigation

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1366 · function

```
void UGeometryCollectionComponent::SetUseRootProxyForNavigation(const bool bUseRootProxyForNav)
```

Выполняет присваивание bUseRootProxyForNavigation из bUseRootProxyForNav. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1366–1366

```
1366 Записывает в bUseRootProxyForNavigation значение bUseRootProxyForNav
```

<a id="sym-1422404"></a>

## UGeometryCollectionComponent::GetUseStaticMeshCollisionForTraces

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1370 · function

```
bool UGeometryCollectionComponent::GetUseStaticMeshCollisionForTraces() const
```

AST · строки 1370–1370

```
1370 Возвращает bUseStaticMeshCollisionForTraces
```

<a id="sym-1422405"></a>

## UGeometryCollectionComponent::SetUseStaticMeshCollisionForTraces

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1374 · prototype

```
void UGeometryCollectionComponent::SetUseStaticMeshCollisionForTraces(bool bInUseStaticMeshCollisionForTraces)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421461)

Комментарий исходника

```
todo(chaos): Remove this and move to a cook time approach of the SM data based on the GC property
```

<a id="sym-1422406"></a>

## UGeometryCollectionComponent::GetCustomRenderer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1377 · function

```
IGeometryCollectionExternalRenderInterface * UGeometryCollectionComponent::GetCustomRenderer()
```

Возвращает результат CustomRenderer.GetInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1377–1377

```
1377 Возвращает CustomRenderer.GetInterface()
```

<a id="sym-1422407"></a>

## UGeometryCollectionComponent::ForceBrokenForCustomRenderer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1381 · prototype

```
void UGeometryCollectionComponent::ForceBrokenForCustomRenderer(bool bForceBroken)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421453)

Комментарий исходника

```
Force any custom renderer to render using the broken/decayed path. This can be set at runtime
```

<a id="sym-1422408"></a>

## UGeometryCollectionComponent::IsForceBrokenForCustomRenderer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1383 · function

```
bool UGeometryCollectionComponent::IsForceBrokenForCustomRenderer() const
```

AST · строки 1383–1383

```
1383 Возвращает bForceBrokenForCustomRenderer
```

<a id="sym-1422409"></a>

## UGeometryCollectionComponent::FindLeafTransformByLineTrace

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1394 · prototype

```
bool UGeometryCollectionComponent::FindLeafTransformByLineTrace(const FVector Start,const FVector End,int32 & LeafTransformIndex,FName & LeafTransformName) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421242)

Комментарий исходника

```
Find a leaf transform from a line trace
@param Start Start position for the line trace
@param End position for the line trace
@param LeafTransformIndex the index of leaf transform found by the line trace
@param LeafTransformName the name of leaf transform found by the line trace
@return true if a leaf was found
```

<a id="sym-1422410"></a>

## UGeometryCollectionComponent::SetRootProxyComponentSpaceTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1402 · prototype

```
void UGeometryCollectionComponent::SetRootProxyComponentSpaceTransform(int32 Index,const FTransform & RootProxyTransform)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421454)

Комментарий исходника

```
blueprint function to set a specific root proxy local transform 
warning: when called from C++ and calling it on multiple root proxies it is recommended to use SetRootProxyLocalTransform instead and then call RefreshCustomRenderer
to avoid the cost of refreshing the renderer each time
```

<a id="sym-1422411"></a>

## UGeometryCollectionComponent::SetRootProxyLocalTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1405 · prototype

```
void UGeometryCollectionComponent::SetRootProxyLocalTransform(int32 Index,const FTransform3f & RootProxyTransform)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421455)

Комментарий исходника

```
Set a specific root proxy local transform
```

<a id="sym-1422412"></a>

## UGeometryCollectionComponent::ClearRootProxyLocalTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1408 · prototype

```
void UGeometryCollectionComponent::ClearRootProxyLocalTransforms()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421456)

Комментарий исходника

```
clear all the root proxies local transforms - all proxies will now have the same default transform
```

<a id="sym-1422413"></a>

## UGeometryCollectionComponent::ReregisterAllCustomRenderers

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1411 · prototype

```
void UGeometryCollectionComponent::ReregisterAllCustomRenderers()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421332)

Комментарий исходника

```
Force all GC components to reregister their custom renderer objects.
```

<a id="sym-1422414"></a>

## UGeometryCollectionComponent::SetUpdateCustomRendererOnPostPhysicsSync

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1414 · function

```
void UGeometryCollectionComponent::SetUpdateCustomRendererOnPostPhysicsSync(bool bValue)
```

Выполняет присваивание bUpdateCustomRendererOnPostPhysicsSync из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1414–1414

```
1414 Записывает в bUpdateCustomRendererOnPostPhysicsSync значение bValue
```

<a id="sym-1422415"></a>

## UGeometryCollectionComponent::GetUpdateCustomRendererOnPostPhysicsSync

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1415 · function

```
bool UGeometryCollectionComponent::GetUpdateCustomRendererOnPostPhysicsSync() const
```

AST · строки 1415–1415

```
1415 Возвращает bUpdateCustomRendererOnPostPhysicsSync
```

<a id="sym-1422416"></a>

## UGeometryCollectionComponent::SetUpdateCustomRenderer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1418 · function

```
void UGeometryCollectionComponent::SetUpdateCustomRenderer(bool bValue)
```

AST · строки 1418–1418

```
1418 Пустое тело функции.
```

<a id="sym-1422417"></a>

## UGeometryCollectionComponent::EnableRootProxyForCustomRenderer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1422 · function

```
void UGeometryCollectionComponent::EnableRootProxyForCustomRenderer(bool bEnable)
```

Передаёт управление ForceBrokenForCustomRenderer с аргументами !bEnable. Сам вызов записан как отдельная инструкция.

AST · строки 1422–1422

```
1422 Вызывает ForceBrokenForCustomRenderer(!bEnable)
```

<a id="sym-1422418"></a>

## UGeometryCollectionComponent::ShouldUpdateComponentTransformToRootBone

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1424 · function

```
bool UGeometryCollectionComponent::ShouldUpdateComponentTransformToRootBone() const
```

AST · строки 1424–1424

```
1424 Возвращает bUpdateComponentTransformToRootBone
```

<a id="sym-1422419"></a>

## UGeometryCollectionComponent::GetRootBrokenElapsedTimeInMs

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1426 · function

```
double UGeometryCollectionComponent::GetRootBrokenElapsedTimeInMs() const
```

Возвращает результат BrokenAndDecayedStates.GetRootBrokenElapsedTimeInMs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1426–1426

```
1426 Возвращает BrokenAndDecayedStates.GetRootBrokenElapsedTimeInMs()
```

<a id="sym-1422420"></a>

## UGeometryCollectionComponent::SetEnableReplication

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1429 · function

```
void UGeometryCollectionComponent::SetEnableReplication(bool bInEnableReplication)
```

Выполняет присваивание bEnableReplication из bInEnableReplication. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1429–1429

```
1429 Записывает в bEnableReplication значение bInEnableReplication
```

<a id="sym-1422421"></a>

## UGeometryCollectionComponent::SetReplicationAbandonAfterLevel

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1430 · function

```
void UGeometryCollectionComponent::SetReplicationAbandonAfterLevel(int32 InReplicationAbandonAfterLevel)
```

Выполняет присваивание ReplicationAbandonAfterLevel из InReplicationAbandonAfterLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1430–1430

```
1430 Записывает в ReplicationAbandonAfterLevel значение InReplicationAbandonAfterLevel
```

<a id="sym-1422422"></a>

## UGeometryCollectionComponent::SetReplicationMaxPositionAndVelocityCorrectionLevel

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1431 · function

```
void UGeometryCollectionComponent::SetReplicationMaxPositionAndVelocityCorrectionLevel(int32 InReplicationMaxPositionAndVelocityCorrectionLevel)
```

Выполняет присваивание ReplicationMaxPositionAndVelocityCorrectionLevel из InReplicationMaxPositionAndVelocityCorrectionLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1431–1431

```
1431 Записывает в ReplicationMaxPositionAndVelocityCorrectionLevel значение InReplicationMaxPositionAndVelocityCorrectionLevel
```

<a id="sym-1422423"></a>

## UGeometryCollectionComponent::GetPreviousComponentToWorld

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1433 · prototype

```
const FTransform & UGeometryCollectionComponent::GetPreviousComponentToWorld() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421513)

<a id="sym-1422424"></a>

## UGeometryCollectionComponent::ReceivePhysicsCollision

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1439 · prototype

```
void UGeometryCollectionComponent::ReceivePhysicsCollision(const FChaosPhysicsCollisionInfo & CollisionInfo)
```

Явное объявление · строки 1439–1439

```
1439 Объявляет событие UGeometryCollectionComponent::ReceivePhysicsCollision для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1422425"></a>

## UGeometryCollectionComponent::DispatchChaosPhysicsCollisionBlueprintEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1442 · prototype

```
void UGeometryCollectionComponent::DispatchChaosPhysicsCollisionBlueprintEvents(const FChaosPhysicsCollisionInfo & CollisionInfo)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421271)

Комментарий исходника

```
IChaosNotifyHandlerInterface
```

<a id="sym-1422426"></a>

## UGeometryCollectionComponent::CheckFullyDecayed

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1570 · prototype

```
void UGeometryCollectionComponent::CheckFullyDecayed()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421325)

<a id="sym-1422427"></a>

## UGeometryCollectionComponent::CollectPSOPrecacheData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1591 · prototype

```
void UGeometryCollectionComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421498)

Комментарий исходника

```
Collect all the PSO precache data used by the geometry collection
```

<a id="sym-1422428"></a>

## UGeometryCollectionComponent::InitDynamicData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1594 · prototype

```
FGeometryCollectionDynamicData * UGeometryCollectionComponent::InitDynamicData(bool bInitialization=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421315)

Комментарий исходника

```
Populate the dynamic particle data for the render thread.
```

<a id="sym-1422429"></a>

## UGeometryCollectionComponent::ResetDynamicCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1597 · prototype

```
void UGeometryCollectionComponent::ResetDynamicCollection()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421334)

Комментарий исходника

```
Reset the dynamic collection from the current rest state.
```

<a id="sym-1422430"></a>

## UGeometryCollectionComponent::GetInitializationCommands

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1600 · prototype

```
void UGeometryCollectionComponent::GetInitializationCommands(TArray<FFieldSystemCommand> & CombinedCommmands)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421431)

Комментарий исходника

```
Combine the commands from the input field assets
```

<a id="sym-1422431"></a>

## UGeometryCollectionComponent::DispatchFieldCommand

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1603 · prototype

```
void UGeometryCollectionComponent::DispatchFieldCommand(const FFieldSystemCommand & InCommand)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421430)

Комментарий исходника

```
Issue a field command for the physics thread
```

<a id="sym-1422432"></a>

## UGeometryCollectionComponent::GetSolver

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1605 · prototype

```
Chaos::FPhysicsSolver * UGeometryCollectionComponent::GetSolver(const UGeometryCollectionComponent & GeometryCollectionComponent)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421187)

<a id="sym-1422433"></a>

## UGeometryCollectionComponent::CalculateLocalBounds

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1608 · function

```
void UGeometryCollectionComponent::CalculateLocalBounds()
```

Границы Ctags · строки 1608–1608

```
1608 Пустое тело функции.
```

<a id="sym-1422434"></a>

## UGeometryCollectionComponent::ComputeBoundsFromGlobalMatrices

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1611 · prototype

```
FBox UGeometryCollectionComponent::ComputeBoundsFromGlobalMatrices(const FMatrix & LocalToWorldWithScale,const TArray<FMatrix> & GlobalMatricesArray) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421199)

<a id="sym-1422435"></a>

## UGeometryCollectionComponent::ComputeBoundsFromComponentSpaceTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1613 · prototype

```
FBox UGeometryCollectionComponent::ComputeBoundsFromComponentSpaceTransforms(const FTransform & LocalToWorldWithScale,const TArray<FTransform> & ComponentSpaceTransformsArray) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421200)

<a id="sym-1422436"></a>

## UGeometryCollectionComponent::ComputeBoundsFromComponentSpaceTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1614 · prototype

```
FBox UGeometryCollectionComponent::ComputeBoundsFromComponentSpaceTransforms(const FTransform & LocalToWorldWithScale,const TArray<FTransform3f> & ComponentSpaceTransformsArray) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421201)

<a id="sym-1422437"></a>

## UGeometryCollectionComponent::ComputeBounds

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1617 · prototype

```
FBox UGeometryCollectionComponent::ComputeBounds(const FMatrix & LocalToWorldWithScale) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421202)

<a id="sym-1422438"></a>

## UGeometryCollectionComponent::ComputeBounds

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1619 · prototype

```
FBox UGeometryCollectionComponent::ComputeBounds(const FTransform & LocalToWorldWithScale) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421203)

<a id="sym-1422439"></a>

## UGeometryCollectionComponent::RegisterForEvents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1621 · prototype

```
void UGeometryCollectionComponent::RegisterForEvents()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421272)

<a id="sym-1422440"></a>

## UGeometryCollectionComponent::UpdateRBCollisionEventRegistration

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1622 · prototype

```
void UGeometryCollectionComponent::UpdateRBCollisionEventRegistration()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421281)

<a id="sym-1422441"></a>

## UGeometryCollectionComponent::UpdateGlobalCollisionEventRegistration

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1623 · prototype

```
void UGeometryCollectionComponent::UpdateGlobalCollisionEventRegistration()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421282)

<a id="sym-1422442"></a>

## UGeometryCollectionComponent::UpdateGlobalRemovalEventRegistration

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1624 · prototype

```
void UGeometryCollectionComponent::UpdateGlobalRemovalEventRegistration()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421283)

<a id="sym-1422443"></a>

## UGeometryCollectionComponent::OnRep_RepData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1668 · prototype

```
void UGeometryCollectionComponent::OnRep_RepData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421365)

Комментарий исходника

```
Called post solve to allow authoritative components to update their replication data
```

<a id="sym-1422444"></a>

## UGeometryCollectionComponent::OnRep_RepStateData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1671 · prototype

```
void UGeometryCollectionComponent::OnRep_RepStateData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421366)

<a id="sym-1422445"></a>

## UGeometryCollectionComponent::OnRep_RepDynamicData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1674 · prototype

```
void UGeometryCollectionComponent::OnRep_RepDynamicData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421367)

<a id="sym-1422446"></a>

## UGeometryCollectionComponent::RequestUpdateRepData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1676 · prototype

```
void UGeometryCollectionComponent::RequestUpdateRepData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421363)

<a id="sym-1422447"></a>

## UGeometryCollectionComponent::UpdateRepData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1677 · prototype

```
void UGeometryCollectionComponent::UpdateRepData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421286)

<a id="sym-1422448"></a>

## UGeometryCollectionComponent::UpdateRepStateAndDynamicData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1678 · prototype

```
void UGeometryCollectionComponent::UpdateRepStateAndDynamicData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421287)

<a id="sym-1422449"></a>

## UGeometryCollectionComponent::ResetRepData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1681 · prototype

```
void UGeometryCollectionComponent::ResetRepData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421285)

Комментарий исходника

```
Clear all rep data, this is required if the physics proxy has been recreated
```

<a id="sym-1422450"></a>

## UGeometryCollectionComponent::ProcessRepData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1684 · prototype

```
void UGeometryCollectionComponent::ProcessRepData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421289)

<a id="sym-1422451"></a>

## UGeometryCollectionComponent::ProcessRepData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1686 · prototype

```
bool UGeometryCollectionComponent::ProcessRepData(float DeltaTime,float SimTime)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421299)

<a id="sym-1422452"></a>

## UGeometryCollectionComponent::ProcessRepDataOnPT

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1697 · prototype

```
void UGeometryCollectionComponent::ProcessRepDataOnPT()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421302)

<a id="sym-1422453"></a>

## UGeometryCollectionComponent::ProcessRepStateDataOnPT

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1698 · prototype

```
void UGeometryCollectionComponent::ProcessRepStateDataOnPT()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421304)

<a id="sym-1422454"></a>

## UGeometryCollectionComponent::ProcessRepDynamicDataOnPT

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1699 · prototype

```
void UGeometryCollectionComponent::ProcessRepDynamicDataOnPT()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421306)

<a id="sym-1422455"></a>

## UGeometryCollectionComponent::InitializeRemovalDynamicAttributesIfNeeded

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1700 · prototype

```
void UGeometryCollectionComponent::InitializeRemovalDynamicAttributesIfNeeded()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421333)

<a id="sym-1422456"></a>

## UGeometryCollectionComponent::SendDynamicDataToSceneProxy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1701 · prototype

```
void UGeometryCollectionComponent::SendDynamicDataToSceneProxy()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421379)

<a id="sym-1422457"></a>

## UGeometryCollectionComponent::RestTransformsChanged

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1705 · prototype

```
void UGeometryCollectionComponent::RestTransformsChanged()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421256)

Комментарий исходника

```
called when the rest transform are updated from SetRestState / ResetRestTransforms
this updates only the renderer, the dynamic collection should be initialized when calling this function
```

<a id="sym-1422458"></a>

## UGeometryCollectionComponent::GetCurrentTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1709 · prototype

```
FTransform3f UGeometryCollectionComponent::GetCurrentTransform(int32 Index) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421438)

Комментарий исходника

```
return the most actual transforms
this can be the rest collection ones, the overridden RestTransforms or the dynamic collection ones
```

<a id="sym-1422459"></a>

## UGeometryCollectionComponent::ComputeCurrentGlobalsMatrices

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1710 · prototype

```
void UGeometryCollectionComponent::ComputeCurrentGlobalsMatrices(TArray<FTransform3f> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421439)

<a id="sym-1422460"></a>

## UGeometryCollectionComponent::FComponentSpaceTransforms::FComponentSpaceTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1740 · function

```
UGeometryCollectionComponent::FComponentSpaceTransforms::FComponentSpaceTransforms(const UGeometryCollectionComponent * InComponent=nullptr)
```

AST · строки 1740–1746

```
1741 Инициализирует — : RootIndex(INDEX_NONE) , Component(InComponent)
1744 Записывает в bIsRootDirty значение 1
1745 Записывает в bIsDirty значение 1
```

<a id="sym-1422461"></a>

## UGeometryCollectionComponent::FComponentSpaceTransforms::Reset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1748 · function

```
void UGeometryCollectionComponent::FComponentSpaceTransforms::Reset(int32 NumTransforms,int32 InRootIndex)
```

AST · строки 1748–1753

```
1750 Вызывает Transforms.SetNumUninitialized(NumTransforms)
1751 Записывает в RootIndex значение InRootIndex
1752 Вызывает MarkDirty()
```

<a id="sym-1422462"></a>

## UGeometryCollectionComponent::FComponentSpaceTransforms::MarkDirty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1755 · function

```
void UGeometryCollectionComponent::FComponentSpaceTransforms::MarkDirty()
```

AST · строки 1755–1759

```
1757 Записывает в bIsRootDirty значение true
1758 Записывает в bIsDirty значение true
```

<a id="sym-1422463"></a>

## UGeometryCollectionComponent::FComponentSpaceTransforms::Num

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1761 · function

```
int32 UGeometryCollectionComponent::FComponentSpaceTransforms::Num() const
```

Возвращает результат Transforms.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1761–1761

```
1761 Возвращает Transforms.Num()
```

<a id="sym-1422464"></a>

## UGeometryCollectionComponent::FComponentSpaceTransforms::GetAllocatedSize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1763 · function

```
SIZE_T UGeometryCollectionComponent::FComponentSpaceTransforms::GetAllocatedSize() const
```

Возвращает результат Transforms.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1763–1763

```
1763 Возвращает Transforms.GetAllocatedSize()
```

<a id="sym-1422465"></a>

## UGeometryCollectionComponent::FComponentSpaceTransforms::RequestAllTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1767 · prototype

```
const TArray<FTransform3f> & UGeometryCollectionComponent::FComponentSpaceTransforms::RequestAllTransforms() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421441)

Комментарий исходника

```
request all transform to be update
this will trigger an update if it is still marked dirty
```

<a id="sym-1422466"></a>

## UGeometryCollectionComponent::FComponentSpaceTransforms::RequestRootTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1770 · prototype

```
const FTransform3f & UGeometryCollectionComponent::FComponentSpaceTransforms::RequestRootTransform() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421440)

Комментарий исходника

```
request the root transform, this may compute it if it is still marked dirty
```

<a id="sym-1422467"></a>

## UGeometryCollectionComponent::SwitchRenderModels

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1806 · prototype

```
void UGeometryCollectionComponent::SwitchRenderModels(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421448)

<a id="sym-1422468"></a>

## UGeometryCollectionComponent::IsEmbeddedGeometryValid

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1825 · prototype

```
bool UGeometryCollectionComponent::IsEmbeddedGeometryValid() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421450)

<a id="sym-1422469"></a>

## UGeometryCollectionComponent::ClearEmbeddedGeometry

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1826 · prototype

```
void UGeometryCollectionComponent::ClearEmbeddedGeometry()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421451)

<a id="sym-1422470"></a>

## UGeometryCollectionComponent::IsCustomRendererAvailable

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1829 · prototype

```
bool UGeometryCollectionComponent::IsCustomRendererAvailable() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421458)

Комментарий исходника

```
return true if a custom renderer has been set and the feature is enabled
```

<a id="sym-1422471"></a>

## UGeometryCollectionComponent::IsUsingCustomRenderer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1831 · prototype

```
bool UGeometryCollectionComponent::IsUsingCustomRenderer() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421459)

Комментарий исходника

```
return true if a custom renderer is active
```

<a id="sym-1422472"></a>

## UGeometryCollectionComponent::InitializeCustomRenderer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1833 · prototype

```
void UGeometryCollectionComponent::InitializeCustomRenderer()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421329)

<a id="sym-1422473"></a>

## UGeometryCollectionComponent::RegisterCustomRenderer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1834 · prototype

```
void UGeometryCollectionComponent::RegisterCustomRenderer()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421330)

<a id="sym-1422474"></a>

## UGeometryCollectionComponent::UnregisterCustomRenderer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1835 · prototype

```
void UGeometryCollectionComponent::UnregisterCustomRenderer()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421331)

<a id="sym-1422475"></a>

## UGeometryCollectionComponent::RefreshCustomRenderer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1839 · prototype

```
void UGeometryCollectionComponent::RefreshCustomRenderer()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421460)

Комментарий исходника

```
Updates the custom renderer to the reflect the current state of the Geometry Collection
```

<a id="sym-1422476"></a>

## UGeometryCollectionComponent::RefreshRootProxies

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1842 · prototype

```
void UGeometryCollectionComponent::RefreshRootProxies()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421457)

Комментарий исходника

```
Refresh root proxies whether they are drawn through the custom renderer or normal static mesh components
```

<a id="sym-1422477"></a>

## UGeometryCollectionComponent::CanRunSimulationInEditor

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1847 · prototype

```
bool UGeometryCollectionComponent::CanRunSimulationInEditor() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421436)

Комментарий исходника

```
Return true if the simulation can be run in editor
```

<a id="sym-1422478"></a>

## UGeometryCollectionComponent::GetSolverActor

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1851 · function

```
AChaosSolverActor * UGeometryCollectionComponent::GetSolverActor() const
```

AST · строки 1851–1851

```
1851 Возвращает ChaosSolverActor
```

<a id="sym-1422479"></a>

## UGeometryCollectionComponent::SetSolverActor

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1855 · prototype

```
void UGeometryCollectionComponent::SetSolverActor(AChaosSolverActor * InSolverActor)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421435)

Комментарий исходника

```
BP internal function to set the solver actor
```

<a id="sym-1422480"></a>

## UGeometryCollectionComponent::IncrementSleepTimer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1857 · prototype

```
void UGeometryCollectionComponent::IncrementSleepTimer(float DeltaTime)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421465)

<a id="sym-1422481"></a>

## UGeometryCollectionComponent::IncrementBreakTimer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1858 · prototype

```
void UGeometryCollectionComponent::IncrementBreakTimer(float DeltaTime)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421466)

<a id="sym-1422482"></a>

## UGeometryCollectionComponent::CalculateInnerSphere

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1859 · prototype

```
bool UGeometryCollectionComponent::CalculateInnerSphere(int32 TransformIndex,UE::Math::TSphere<double> & SphereOut) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421495)

<a id="sym-1422483"></a>

## UGeometryCollectionComponent::UpdateDecay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1860 · prototype

```
void UGeometryCollectionComponent::UpdateDecay(int32 TransformIdx,float UpdatedDecay,bool UseClusterCrumbling,bool HasDynamicInternalClusterParent,FGeometryCollectionDecayContext & ContextInOut)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421464)

<a id="sym-1422484"></a>

## UGeometryCollectionComponent::UpdateAttachedChildrenTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1862 · prototype

```
void UGeometryCollectionComponent::UpdateAttachedChildrenTransform() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421322)

<a id="sym-1422485"></a>

## UGeometryCollectionComponent::UpdateRenderSystemsIfNeeded

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1864 · prototype

```
void UGeometryCollectionComponent::UpdateRenderSystemsIfNeeded(bool bDynamicCollectionDirty)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421359)

<a id="sym-1422486"></a>

## UGeometryCollectionComponent::UpdateNavigationDataIfNeeded

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1865 · prototype

```
void UGeometryCollectionComponent::UpdateNavigationDataIfNeeded(bool bDynamicCollectionDirty)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421360)

<a id="sym-1422487"></a>

## UGeometryCollectionComponent::UpdateRemovalIfNeeded

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1866 · prototype

```
void UGeometryCollectionComponent::UpdateRemovalIfNeeded()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421361)

<a id="sym-1422488"></a>

## UGeometryCollectionComponent::BuildInitialFilterData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1868 · prototype

```
void UGeometryCollectionComponent::BuildInitialFilterData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421385)

<a id="sym-1422489"></a>

## UGeometryCollectionComponent::LoadCollisionProfiles

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1870 · prototype

```
void UGeometryCollectionComponent::LoadCollisionProfiles()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421375)

<a id="sym-1422490"></a>

## UGeometryCollectionComponent::OnPostPhysicsSync

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1872 · prototype

```
void UGeometryCollectionComponent::OnPostPhysicsSync()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421357)

<a id="sym-1422491"></a>

## UGeometryCollectionComponent::OnPostCreateParticles

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1874 · prototype

```
void UGeometryCollectionComponent::OnPostCreateParticles()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421356)

<a id="sym-1422492"></a>

## UGeometryCollectionComponent::HasVisibleGeometry

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1876 · prototype

```
bool UGeometryCollectionComponent::HasVisibleGeometry() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421323)

<a id="sym-1422493"></a>

## UGeometryCollectionComponent::ComputeGlobalMatricesFromComponentSpaceTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1879 · prototype

```
TArray<FMatrix> UGeometryCollectionComponent::ComputeGlobalMatricesFromComponentSpaceTransforms() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421490)

Комментарий исходника

```
backward compatibility method, until we can remove GlobalMatrices
```

<a id="sym-1422494"></a>

## UGeometryCollectionComponent::ComputeMassScaleRelativeToAsset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1881 · prototype

```
float UGeometryCollectionComponent::ComputeMassScaleRelativeToAsset() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421492)

<a id="sym-1422495"></a>

## UGeometryCollectionComponent::MoveComponentToRootTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1883 · prototype

```
void UGeometryCollectionComponent::MoveComponentToRootTransform()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421358)

<a id="sym-1422496"></a>

## UGeometryCollectionComponent::OnTransformsDirty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1886 · prototype

```
void UGeometryCollectionComponent::OnTransformsDirty()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421355)

Комментарий исходника

```
called when the dynamic collection is found to be dirty
```

<a id="sym-1422497"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::Reset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1905 · prototype

```
void UGeometryCollectionComponent::FBrokenAndDecayedStates::Reset(int32 NumTransforms)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421348)

<a id="sym-1422498"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::GetIsRootBroken

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1907 · function

```
bool UGeometryCollectionComponent::FBrokenAndDecayedStates::GetIsRootBroken() const
```

AST · строки 1907–1907

```
1907 Возвращает bIsRootBroken
```

<a id="sym-1422499"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::GetIsBroken

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1908 · prototype

```
bool UGeometryCollectionComponent::FBrokenAndDecayedStates::GetIsBroken(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421344)

<a id="sym-1422500"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::GetHasDecayed

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1909 · prototype

```
bool UGeometryCollectionComponent::FBrokenAndDecayedStates::GetHasDecayed(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421345)

<a id="sym-1422501"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::GetRootBrokenEventTimeInMs

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1910 · prototype

```
double UGeometryCollectionComponent::FBrokenAndDecayedStates::GetRootBrokenEventTimeInMs() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421346)

<a id="sym-1422502"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::GetRootBrokenElapsedTimeInMs

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1911 · prototype

```
double UGeometryCollectionComponent::FBrokenAndDecayedStates::GetRootBrokenElapsedTimeInMs() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421347)

<a id="sym-1422503"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::SetRootIsBroken

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1913 · prototype

```
void UGeometryCollectionComponent::FBrokenAndDecayedStates::SetRootIsBroken(bool bIsBroken)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421349)

<a id="sym-1422504"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::SetIsBroken

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1914 · prototype

```
void UGeometryCollectionComponent::FBrokenAndDecayedStates::SetIsBroken(int32 TransformIndex)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421350)

<a id="sym-1422505"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::SetHasDecayed

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1915 · prototype

```
void UGeometryCollectionComponent::FBrokenAndDecayedStates::SetHasDecayed(int32 TransformIndex)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421351)

<a id="sym-1422506"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::SetHasDecayedRecursive

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1916 · prototype

```
void UGeometryCollectionComponent::FBrokenAndDecayedStates::SetHasDecayedRecursive(int32 TransformIndex,const TArray<TSet<int32>> & Children)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421352)

<a id="sym-1422507"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::HasAnyDecaying

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1919 · prototype

```
bool UGeometryCollectionComponent::FBrokenAndDecayedStates::HasAnyDecaying() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421353)

Комментарий исходника

```
return true if any broken piece is not yet decayed
```

<a id="sym-1422508"></a>

## UGeometryCollectionComponent::FBrokenAndDecayedStates::HasFullyDecayed

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1921 · prototype

```
bool UGeometryCollectionComponent::FBrokenAndDecayedStates::HasFullyDecayed() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421354)

<a id="sym-1422509"></a>

## UGeometryCollectionComponent::UpdateBrokenAndDecayedStates

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1934 · prototype

```
void UGeometryCollectionComponent::UpdateBrokenAndDecayedStates()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421342)

<a id="sym-1422510"></a>

## UGeometryCollectionComponent::ShouldCreateRootProxyComponents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1936 · prototype

```
bool UGeometryCollectionComponent::ShouldCreateRootProxyComponents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1422511"></a>

## UGeometryCollectionComponent::FlushNetDormancyIfNeeded

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1949 · prototype

```
void UGeometryCollectionComponent::FlushNetDormancyIfNeeded() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421504)

Комментарий исходника

```
Flushes the net dormancy of our owner if this action is enabled and we are dormant
```

<a id="sym-1422512"></a>

## UGeometryCollectionComponent::GetDesiredNetAwakeningMode

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1951 · prototype

```
ENetAwakeningMode UGeometryCollectionComponent::GetDesiredNetAwakeningMode() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421505)

<a id="sym-1422513"></a>

## UGeometryCollectionComponent::GetPhysicsObjectById

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1955 · prototype

```
Chaos::FPhysicsObject * UGeometryCollectionComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421506)

<a id="sym-1422514"></a>

## UGeometryCollectionComponent::GetPhysicsObjectByName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1956 · prototype

```
Chaos::FPhysicsObject * UGeometryCollectionComponent::GetPhysicsObjectByName(const FName & Name) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421507)

<a id="sym-1422515"></a>

## UGeometryCollectionComponent::GetAllPhysicsObjects

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1957 · prototype

```
TArray<Chaos::FPhysicsObject * > UGeometryCollectionComponent::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421508)

<a id="sym-1422516"></a>

## UGeometryCollectionComponent::GetIdFromGTParticle

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1958 · prototype

```
Chaos::FPhysicsObjectId UGeometryCollectionComponent::GetIdFromGTParticle(Chaos::FGeometryParticle * Particle) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421509)

<a id="sym-1422517"></a>

## UGeometryCollectionComponent::IsHLODRelevant

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1963 · prototype

```
bool UGeometryCollectionComponent::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421514)

Комментарий исходника

```
~ Begin UActorComponent interface.
```

<a id="sym-1422518"></a>

## UGeometryCollectionComponent::GetHLODProxyComponents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1964 · prototype

```
TArray<UActorComponent * > UGeometryCollectionComponent::GetHLODProxyComponents() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421515)

<a id="sym-1422519"></a>

## UGeometryCollectionComponent::RebaseDynamicCollectionTransformsOnNewWorldTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1974 · prototype

```
void UGeometryCollectionComponent::RebaseDynamicCollectionTransformsOnNewWorldTransform()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421517)

Комментарий исходника

```
Currently, component space transforms for every particle is compute relative to the component transform.
By default, this means that when the component transform changes, every particle is shifted along with the component.
However, there are times when you may change the component transform but instead want every particle to stay in the same world position.
In those cases, RebaseDynamicCollectionTransformsOnNewWorldTransform can be called.
```

<a id="sym-1422520"></a>

## FGCCollisionProfileScopedTransaction::FGCCollisionProfileScopedTransaction

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1984 · function

```
FGCCollisionProfileScopedTransaction::FGCCollisionProfileScopedTransaction(UGeometryCollectionComponent * InGCComponentInstance)
```

AST · строки 1984–1992

```
1984 Инициализирует — : GCComponentInstance(InGCComponentInstance)
1986 Если (!ensure(GCComponentInstance))
1988   Завершает вызов без значения
1991 Записывает в bHasChanged значение InGCComponentInstance->UpdatePerParticleCollisionProfilesNum()
```

<a id="sym-1422521"></a>

## FGCCollisionProfileScopedTransaction::~FGCCollisionProfileScopedTransaction

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 1994 · function

```
FGCCollisionProfileScopedTransaction::~FGCCollisionProfileScopedTransaction()
```

AST · строки 1994–2005

```
1996 Если (!GCComponentInstance)
1998   Завершает вызов без значения
2001 Если (bHasChanged)
2003   Вызывает GCComponentInstance->LoadCollisionProfiles()
```

<a id="sym-1422522"></a>

## FGCCollisionProfileScopedTransaction::operator =

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 2007 · prototype

```
FGCCollisionProfileScopedTransaction & FGCCollisionProfileScopedTransaction::operator =(const FGCCollisionProfileScopedTransaction & Other)
```

Явное объявление · строки 2007–2007

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1422523"></a>

## FGCCollisionProfileScopedTransaction::operator =

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 2008 · prototype

```
FGCCollisionProfileScopedTransaction & FGCCollisionProfileScopedTransaction::operator =(FGCCollisionProfileScopedTransaction && Other)
```

Явное объявление · строки 2008–2008

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1422524"></a>

## FGCCollisionProfileScopedTransaction::FGCCollisionProfileScopedTransaction

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 2009 · prototype

```
FGCCollisionProfileScopedTransaction::FGCCollisionProfileScopedTransaction(FGCCollisionProfileScopedTransaction && Other)
```

Явное объявление · строки 2009–2009

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1422525"></a>

## FGCCollisionProfileScopedTransaction::FGCCollisionProfileScopedTransaction

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 2010 · prototype

```
FGCCollisionProfileScopedTransaction::FGCCollisionProfileScopedTransaction(FGCCollisionProfileScopedTransaction & Other)
```

Явное объявление · строки 2010–2010

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1422526"></a>

## FGCCollisionProfileScopedTransaction::MarkDirty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 2013 · function

```
void FGCCollisionProfileScopedTransaction::MarkDirty()
```

Выполняет присваивание bHasChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2013–2016

```
2015 Записывает в bHasChanged значение true
```

<a id="sym-1422527"></a>

## FGCCollisionProfileScopedTransaction::IsValid

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponent.h, строка 2018 · function

```
bool FGCCollisionProfileScopedTransaction::IsValid() const
```

Результат определяет оператор != для левого операнда GCComponentInstance и правого операнда nullptr.

AST · строки 2018–2018

```
2018 Возвращает GCComponentInstance != nullptr
```

<a id="sym-1422528"></a>

## IGeometryCollectionComponentPlugin::Get

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponentPlugin.h, строка 24 · function

```
IGeometryCollectionComponentPlugin & IGeometryCollectionComponentPlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IGeometryCollectionComponentPlugin >( "GeometryCollectionEngine" )
```

<a id="sym-1422529"></a>

## IGeometryCollectionComponentPlugin::IsAvailable

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionComponentPlugin.h, строка 34 · function

```
bool IGeometryCollectionComponentPlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "GeometryCollectionEngine" )
```

<a id="sym-1422530"></a>

## FGeometryCollectionCreationParameters::FGeometryCollectionCreationParameters

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCreationParameters.h, строка 12 · prototype

```
FGeometryCollectionCreationParameters::FGeometryCollectionCreationParameters(FGeometryCollection & GeometryCollection,bool ReCalculateNormalsIn=false,bool ReCalculateTangetsIn=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421522)

<a id="sym-1422531"></a>

## FGeometryCollectionCreationParameters::~FGeometryCollectionCreationParameters

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionCreationParameters.h, строка 13 · prototype

```
FGeometryCollectionCreationParameters::~FGeometryCollectionCreationParameters()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421523)

<a id="sym-1422532"></a>

## GeometryCollectionDebugDraw::DrawSolid

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionDebugDraw.h, строка 14 · prototype

```
void GeometryCollectionDebugDraw::DrawSolid(const FGeometryCollection & Collection,const FTransform & CollectionWorldTransform,FMeshElementCollector & MeshCollector,int32 ViewIndex,const FMaterialRenderProxy * MaterialProxy)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421531)

<a id="sym-1422533"></a>

## GeometryCollectionDebugDraw::DrawWireframe

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionDebugDraw.h, строка 15 · prototype

```
void GeometryCollectionDebugDraw::DrawWireframe(const FGeometryCollection & Collection,const FTransform & CollectionWorldTransform,FMeshElementCollector & MeshCollector,int32 ViewIndex,const FColor & Color)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421532)

<a id="sym-1422534"></a>

## FGeometryCollectionDebugDrawActorSelectedRigidBody::FGeometryCollectionDebugDrawActorSelectedRigidBody

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionDebugDrawActor.h, строка 57 · function

```
GENERATED_USTRUCT_BODY () FGeometryCollectionDebugDrawActorSelectedRigidBody::FGeometryCollectionDebugDrawActorSelectedRigidBody(int32 InId=-1)
```

AST · строки 57–57

```
57 Инициализирует — : Id(InId), Solver(nullptr), GeometryCollection(nullptr)
57 Пустое тело функции.
```

<a id="sym-1422535"></a>

## FGeometryCollectionDebugDrawActorSelectedRigidBody::GetSolverName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionDebugDrawActor.h, строка 74 · prototype

```
FString FGeometryCollectionDebugDrawActorSelectedRigidBody::GetSolverName() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421534)

Комментарий исходника

```
Return the name of selected solver, or "None" if none is selected.
```

<a id="sym-1422536"></a>

## FGeometryCollectionEngineConversion::AppendMaterials

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 40 · prototype

```
int32 FGeometryCollectionEngineConversion::AppendMaterials(const TArray<UMaterialInterface * > & Materials,UGeometryCollection * GeometryCollectionObject,bool bAddInteriorCopy)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421548)

Комментарий исходника

```
Appends materials to a GeometryCollectionComponent.
@param Materials : Materials fetched from the StaticMeshComponent used to configure this geometry
@param GeometryCollection  : Collection to append the mesh into.
```

<a id="sym-1422537"></a>

## FGeometryCollectionEngineConversion::AppendAutoInstanceMeshIndices

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 49 · prototype

```
void FGeometryCollectionEngineConversion::AppendAutoInstanceMeshIndices(UGeometryCollection * GeometryCollectionObject,int32 FromTransformIndex,const UStaticMesh * StaticMesh,const TArray<UMaterialInterface * > & Materials)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421549)

Комментарий исходника

```
Appends instanced mesh indices 
@param GeometryCollectionObject geometry collection to add to 
@param FromTransformIndex transform index to start from 
@param StaticMesh  static mesh to add reference to 
@param Materials materials corresponding to the static mesh instance to get the index from
```

<a id="sym-1422538"></a>

## FGeometryCollectionEngineConversion::AppendMeshDescription

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 61 · prototype

```
void FGeometryCollectionEngineConversion::AppendMeshDescription(const FMeshDescription * MeshDescription,const FString & Name,int32 StartMaterialIndex,const FTransform & StaticMeshTransform,FGeometryCollection * GeometryCollection,UBodySetup * BodySetup=nullptr,bool bReindexMaterials=true,bool bAddInternalMaterials=true,bool bSetInternalFromMaterialIndex=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421544)

Комментарий исходника

```
Appends a MeshDescription to a GeometryCollection.
@param MeshDescription : Const mesh description to read vertex/normals/index data from
@param Name : A name to use for the Mesh, e.g. from the source UObject's GetName()
@param StartMaterialIndex : Index of materials to be used, e.g. as returned by AppendMaterials() (see below)
@param StaticMeshTransform : Mesh transform.
@param GeometryCollection  : Collection to append the mesh into.
@param BodySetup : Optional collision setup to transfer to the geometry collection
@param bReindexMaterials	: Whether to reindex materials -- if appending multiple meshes, pass false and call ReindexMaterials afterwards
```

<a id="sym-1422539"></a>

## FGeometryCollectionEngineConversion::GetMaxResMeshDescriptionWithNormalsAndTangents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 68 · prototype

```
FMeshDescription * FGeometryCollectionEngineConversion::GetMaxResMeshDescriptionWithNormalsAndTangents(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421547)

Комментарий исходника

```
Get a HiRes (or LOD 0 if no HiRes available) MeshDescription for the given static mesh, and make sure it includes normals and tangents.
(i.e., to pass to AppendMeshDescription)
```

<a id="sym-1422540"></a>

## FGeometryCollectionEngineConversion::AppendStaticMesh

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 79 · prototype

```
bool FGeometryCollectionEngineConversion::AppendStaticMesh(const UStaticMesh * StaticMesh,const TArray<UMaterialInterface * > & Materials,const FTransform & StaticMeshTransform,UGeometryCollection * GeometryCollectionObject,bool bReindexMaterials=true,bool bAddInternalMaterials=true,bool bSplitComponents=false,bool bSetInternalFromMaterialIndex=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421550)

Комментарий исходника

```
Appends a static mesh to a GeometryCollectionComponent.
@param StaticMesh : Const mesh to read vertex/normals/index data from
@param Materials : Materials fetched from the StaticMeshComponent used to configure this geometry
@param StaticMeshTransform : Mesh transform.
@param GeometryCollection  : Collection to append the mesh into.
@param bReindexMaterials	: Whether to reindex materials -- if appending multiple meshes, pass false and call ReindexMaterials afterwards
@return true if succeeded in appending a mesh
```

<a id="sym-1422541"></a>

## FGeometryCollectionEngineConversion::AppendStaticMesh

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 96 · prototype

```
bool FGeometryCollectionEngineConversion::AppendStaticMesh(const UStaticMesh * StaticMesh,int32 StartMaterialIndex,const FTransform & StaticMeshTransform,FGeometryCollection * GeometryCollection,bool bReindexMaterials=true,bool bAddInternalMaterials=true,bool bSplitComponents=false,bool bSetInternalFromMaterialIndex=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421551)

Комментарий исходника

```
Appends a static mesh to a GeometryCollectionComponent.
@param StaticMesh : Const mesh to read vertex/normals/index data from
@param StartMaterialIndex : Index of materials to be used, e.g. as returned by AppendMaterials() (see below)
@param StaticMeshTransform : Mesh transform.
@param GeometryCollection  : Collection to append the mesh into.
@param bReindexMaterials	: Whether to reindex materials -- if appending multiple meshes, pass false and call ReindexMaterials afterwards
@return true if succeeded in appending a mesh
```

<a id="sym-1422542"></a>

## FGeometryCollectionEngineConversion::AppendStaticMesh

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 105 · prototype

```
void FGeometryCollectionEngineConversion::AppendStaticMesh(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,const FTransform & StaticMeshTransform,UGeometryCollection * GeometryCollection,bool bReindexMaterials=true,bool bAddInternalMaterials=true,bool bSplitComponents=false,bool bSetInternalFromMaterialIndex=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421554)

Комментарий исходника

```
Appends a static mesh to a GeometryCollectionComponent.
 @param StaticMeshComponent : Const mesh to read vertex/normals/index data from
 @param StaticMeshTransform : Mesh transform.
 @param GeometryCollection  : Collection to append the mesh into.
```

<a id="sym-1422543"></a>

## FGeometryCollectionEngineConversion::AppendSkeletalMesh

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 114 · prototype

```
void FGeometryCollectionEngineConversion::AppendSkeletalMesh(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,const FTransform & SkeletalMeshTransform,UGeometryCollection * GeometryCollection,bool bReindexMaterials=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421562)

Комментарий исходника

```
Appends a skeletal mesh to a GeometryCollectionComponent.
 @param SkeletalMeshComponent : Const mesh to read vertex/normals/index data from
 @param SkeletalMeshTransform : Mesh transform.
 @param GeometryCollection    : Collection to append the mesh into.
```

<a id="sym-1422544"></a>

## FGeometryCollectionEngineConversion::AppendSkeletalMesh

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 123 · prototype

```
bool FGeometryCollectionEngineConversion::AppendSkeletalMesh(const USkeletalMesh * SkeletalMesh,int32 MaterialStartIndex,const FTransform & SkeletalMeshTransform,FManagedArrayCollection * InCollection,bool bReindexMaterials=true,bool bImportTransformOnly=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421558)

Комментарий исходника

```
Appends a skeletal mesh to a GeometryCollection.
 @param SkeletalMesh : Const mesh to read vertex/normals/index data from
 @param MaterialStartIndex : First index of materials to use, as returned by AppendSkeletalMeshMaterials
 @param SkeletalMeshTransform : Mesh transform.
 @param GeometryCollection    : Collection to append the mesh into.
```

<a id="sym-1422545"></a>

## FGeometryCollectionEngineConversion::AppendSkeleton

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 131 · prototype

```
void FGeometryCollectionEngineConversion::AppendSkeleton(const USkeleton * Skeleton,const FTransform & SkeletalMeshTransform,FManagedArrayCollection * InCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421560)

Комментарий исходника

```
Appends a skeleton mesh to a GeometryCollection.
 @param USkeleton : Const mesh to read vertex/normals/index data from
 @param SkeletalMeshTransform : Mesh transform.
 @param GeometryCollection    : Collection to append the mesh into.
```

<a id="sym-1422546"></a>

## FGeometryCollectionEngineConversion::AppendSkeletalMeshMaterials

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 139 · prototype

```
int32 FGeometryCollectionEngineConversion::AppendSkeletalMeshMaterials(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,UGeometryCollection * GeometryCollectionObject)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421563)

Комментарий исходника

```
Appends a skeletal mesh to a GeometryCollectionComponent.
 @param SkeletalMeshComponent : Const mesh to read vertex/normals/index data from
 @param SkeletalMeshTransform : Mesh transform.
 @param GeometryCollection    : Collection to append the mesh into.
```

<a id="sym-1422547"></a>

## FGeometryCollectionEngineConversion::GetSkeletalMeshLOD

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 141 · prototype

```
const FSkeletalMeshLODRenderData * FGeometryCollectionEngineConversion::GetSkeletalMeshLOD(const USkeletalMesh * SkeletalMesh,int32 LOD)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421561)

<a id="sym-1422548"></a>

## FGeometryCollectionEngineConversion::AppendGeometryCollectionMaterials

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 143 · prototype

```
int32 FGeometryCollectionEngineConversion::AppendGeometryCollectionMaterials(const UGeometryCollection * SourceGeometryCollection,const UGeometryCollectionComponent * GeometryCollectionComponent,UGeometryCollection * TargetGeometryCollectionObject)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421555)

<a id="sym-1422549"></a>

## FGeometryCollectionEngineConversion::AppendGeometryCollectionInstancedMeshes

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 145 · prototype

```
void FGeometryCollectionEngineConversion::AppendGeometryCollectionInstancedMeshes(const UGeometryCollection * SourceGeometryCollectionObject,UGeometryCollection * TargetGeometryCollectionObject,int32 TargetTransformStartIndex)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421556)

<a id="sym-1422550"></a>

## FGeometryCollectionEngineConversion::AppendGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 156 · prototype

```
bool FGeometryCollectionEngineConversion::AppendGeometryCollection(const FGeometryCollection * SourceGeometryCollection,int32 MaterialStartIndex,const FTransform & GeometryCollectionTransform,FGeometryCollection * TargetGeometryCollection,bool bReindexMaterials=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421552)

Комментарий исходника

```
Appends a GeometryCollection to another GeometryCollection.
@param SourceGeometryCollection : Const GeometryCollection to read vertex/normals/index data from
@param MaterialStartIndex : First index of materials to use
@param GeometryCollectionTransform : GeometryCollection transform.
@param TargetGeometryCollection  : Collection to append the GeometryCollection into.
@param bReindexMaterials	: Whether to reindex materials -- if appending multiple meshes, pass false and call ReindexMaterials afterwards
@return true if succeeded in appending a geometry collection
```

<a id="sym-1422551"></a>

## FGeometryCollectionEngineConversion::AppendGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 165 · prototype

```
void FGeometryCollectionEngineConversion::AppendGeometryCollection(const UGeometryCollection * SourceGeometryCollection,const TArray<UMaterialInterface * > & Materials,const FTransform & GeometryCollectionTransform,UGeometryCollection * TargetGeometryCollectionObject,bool ReindexMaterials=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421553)

Комментарий исходника

```
Appends a GeometryCollection to a GeometryCollectionComponent.
 @param SourceGeometryCollection : Const GeometryCollection to read vertex/normals/index data from
 @param Materials : Materials fetched from the GeometryCollectionComponent used to configure this geometry
 @param GeometryCollectionTransform : GeometryCollection transform.
 @param TargetGeometryCollection  : Collection to append the GeometryCollection into.
```

<a id="sym-1422552"></a>

## FGeometryCollectionEngineConversion::AppendGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 173 · prototype

```
void FGeometryCollectionEngineConversion::AppendGeometryCollection(const UGeometryCollection * SourceGeometryCollection,const UGeometryCollectionComponent * GeometryCollectionComponent,const FTransform & GeometryCollectionTransform,UGeometryCollection * TargetGeometryCollectionObject,bool ReindexMaterials=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421557)

Комментарий исходника

```
Appends a GeometryCollection to a GeometryCollectionComponent.
 @param GeometryCollectionComponent : Const GeometryCollection to read vertex/normals/index data from
 @param GeometryCollectionTransform : GeometryCollection transform.
 @param TargetGeometryCollection  : Collection to append the GeometryCollection into.
```

<a id="sym-1422553"></a>

## FGeometryCollectionEngineConversion::AppendGeometryCollectionSource

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 181 · prototype

```
void FGeometryCollectionEngineConversion::AppendGeometryCollectionSource(const FGeometryCollectionSource & GeometryCollectionSource,FGeometryCollection & GeometryCollectionInOut,TArray<UMaterial * > & MaterialsInOut,bool ReindexMaterials=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421564)

Комментарий исходника

```
Appends a GeometryCollectionSource to a GeometryCollection
 @param GeometryCollectionSource : geometry collection source object ( from UGeometryCollection collection asset ) 
 @param GeometryCollectionInOut : GeometryCollection to append to 
 @param MaterialsInOut  : array of materials to append to
```

<a id="sym-1422554"></a>

## FGeometryCollectionEngineConversion::AppendGeometryCollectionSource

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 182 · prototype

```
void FGeometryCollectionEngineConversion::AppendGeometryCollectionSource(const FGeometryCollectionSource & GeometryCollectionSource,FGeometryCollection & GeometryCollectionInOut,TArray<UMaterialInterface * > & MaterialInstancesInOut,bool ReindexMaterials=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421565)

<a id="sym-1422555"></a>

## FGeometryCollectionEngineConversion::ConvertStaticMeshToGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 193 · prototype

```
void FGeometryCollectionEngineConversion::ConvertStaticMeshToGeometryCollection(const TObjectPtr<UStaticMesh> StaticMesh,FManagedArrayCollection & OutCollection,TArray<TObjectPtr<UMaterial>> & OutMaterials,TArray<FGeometryCollectionAutoInstanceMesh> & OutInstancedMeshes,bool bSetInternalFromMaterialIndex=true,bool bSplitComponents=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421567)

Комментарий исходника

```
Converts a StaticMesh to a GeometryCollection
 @param StaticMesh : Const mesh to read vertex/normals/index data from
 @param OutCollection : FGeometryCollection output
 @param OutMaterials : materials from the StaticMesh
 @param OutInstancedMeshes : InstancedMeshes
 @param bSetInternalFromMaterialIndex : Set the internal faces using the materials
 @param bSplitComponents : Split the components
```

<a id="sym-1422556"></a>

## FGeometryCollectionEngineConversion::ConvertStaticMeshToGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 194 · prototype

```
void FGeometryCollectionEngineConversion::ConvertStaticMeshToGeometryCollection(const TObjectPtr<UStaticMesh> StaticMesh,FManagedArrayCollection & OutCollection,TArray<TObjectPtr<UMaterialInterface>> & OutMaterialInstances,TArray<FGeometryCollectionAutoInstanceMesh> & OutInstancedMeshes,bool bSetInternalFromMaterialIndex=true,bool bSplitComponents=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421568)

<a id="sym-1422557"></a>

## FGeometryCollectionEngineConversion::ConvertStaticMeshToGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 195 · prototype

```
void FGeometryCollectionEngineConversion::ConvertStaticMeshToGeometryCollection(const TObjectPtr<UStaticMesh> StaticMesh,const FTransform & MeshTransform,FManagedArrayCollection & OutCollection,TArray<TObjectPtr<UMaterialInterface>> & OutMaterialInstances,TArray<FGeometryCollectionAutoInstanceMesh> & OutInstancedMeshes,bool bSetInternalFromMaterialIndex=true,bool bSplitComponents=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421569)

<a id="sym-1422558"></a>

## FGeometryCollectionEngineConversion::ConvertGeometryCollectionToGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 204 · prototype

```
void FGeometryCollectionEngineConversion::ConvertGeometryCollectionToGeometryCollection(const TObjectPtr<UGeometryCollection> InGeometryCollectionAssetPtr,FManagedArrayCollection & OutCollection,TArray<TObjectPtr<UMaterial>> & OutMaterials,TArray<FGeometryCollectionAutoInstanceMesh> & OutInstancedMeshes)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421570)

Комментарий исходника

```
Converts a UGeometryCollection asset to an FManagedArrayCollection, and arrays of materials and instanced meshes
 @param GeometryCollection : UGeometryCollection input to convert
 @param OutCollection : FGeometryCollection output
 @param OutMaterials : Materials from the UGeometryCollection
 @param OutInstancedMeshes : InstancedMeshes
```

<a id="sym-1422559"></a>

## FGeometryCollectionEngineConversion::ConvertGeometryCollectionToGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 205 · prototype

```
void FGeometryCollectionEngineConversion::ConvertGeometryCollectionToGeometryCollection(const TObjectPtr<UGeometryCollection> InGeometryCollectionAssetPtr,FManagedArrayCollection & OutCollection,TArray<TObjectPtr<UMaterialInterface>> & OutMaterialInstances,TArray<FGeometryCollectionAutoInstanceMesh> & OutInstancedMeshes)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421571)

<a id="sym-1422560"></a>

## FGeometryCollectionEngineConversion::ConvertActorToGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 215 · prototype

```
void FGeometryCollectionEngineConversion::ConvertActorToGeometryCollection(const AActor * Actor,FManagedArrayCollection & OutCollection,TArray<TObjectPtr<UMaterial>> & OutMaterials,TArray<FGeometryCollectionAutoInstanceMesh> & OutInstancedMeshes,const FSkeletalMeshToCollectionConversionParameters & ConversionParameters,bool bSplitComponents=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421572)

Комментарий исходника

```
Converts an actor to an FManagedArrayCollection, and arrays of materials and instanced meshes
 @param Actor : actor input to convert
 @param OutCollection : FGeometryCollection output
 @param OutMaterials : Materials from the UGeometryCollection
 @param OutInstancedMeshes : InstancedMeshes
 @param bSplitComponents : Split the components
```

<a id="sym-1422561"></a>

## FGeometryCollectionEngineConversion::ConvertActorToGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 216 · prototype

```
void FGeometryCollectionEngineConversion::ConvertActorToGeometryCollection(const AActor * Actor,FManagedArrayCollection & OutCollection,TArray<TObjectPtr<UMaterialInterface>> & OutMaterialInstances,TArray<FGeometryCollectionAutoInstanceMesh> & OutInstancedMeshes,const FSkeletalMeshToCollectionConversionParameters & ConversionParameters,bool bSplitComponents=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421573)

<a id="sym-1422562"></a>

## FGeometryCollectionEngineConversion::ConvertCollectionToSkeleton

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 224 · prototype

```
void FGeometryCollectionEngineConversion::ConvertCollectionToSkeleton(const FManagedArrayCollection & InCollection,USkeleton * OutSkeleton,TArray<int32> & OutIndexRemap,bool bCenterBonesOnGeometry=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421574)

Комментарий исходника

```
Converts an FManagedArrayCollection to a USkeleton
 @param InManagedArrayCollection : Collection that supports transform hierarchy
 @param OutSkeleton : USkeleton to populate
 @param OutIndexRemap : Remapping from Collection transforms to skeletal transforms.
```

<a id="sym-1422563"></a>

## FGeometryCollectionEngineConversion::ConvertCollectionToSkeletalMesh

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 232 · prototype

```
void FGeometryCollectionEngineConversion::ConvertCollectionToSkeletalMesh(const FManagedArrayCollection & InCollection,const TArray<TObjectPtr<UMaterialInterface>> InMaterials,USkeletalMesh & OutSkeletalMesh,USkeleton & OutSkeleton)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421579)

Комментарий исходника

```
Converts a Geometry collection to a SkeletalMesh
 @param InCollection: Geometry collection to convert to a skeletal mesh
 @param OutSkeletalMesh : skeletal mesh asset to export to
 @param OutSkeleton : Skeleton asset to export the bone hierarchy to
```

<a id="sym-1422564"></a>

## FGeometryCollectionEngineConversion::GetMaterialsFromInstances

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 235 · prototype

```
void FGeometryCollectionEngineConversion::GetMaterialsFromInstances(const TArray<TObjectPtr<UMaterialInterface>> & MaterialInstances,TArray<TObjectPtr<UMaterial>> & OutMaterials)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421580)

Комментарий исходника

```
utility function to convert an array of material instances to an array of material
```

<a id="sym-1422565"></a>

## FGeometryCollectionEngineConversion::AppendGeometryCollectionSourceNoMaterial

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineConversion.h, строка 245 · prototype

```
bool FGeometryCollectionEngineConversion::AppendGeometryCollectionSourceNoMaterial(const FGeometryCollectionSource & GeometryCollectionSource,FGeometryCollection & GeometryCollectionInOut,int32 StartMaterialIndex,bool ReindexMaterials=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421566)

Комментарий исходника

```
Appends a GeometryCollectionSource to a GeometryCollection ignoring the materials
 this is meant to be used by the AppendGeometryCollectionSource variants
 @param GeometryCollectionSource : geometry collection source object ( from UGeometryCollection collection asset )
 @param GeometryCollectionInOut : GeometryCollection to append to
 @return true if the source was added successfully ( valid object )
```

<a id="sym-1422566"></a>

## FGeometryCollectionRemoveOnBreakDynamicFacade::FGeometryCollectionRemoveOnBreakDynamicFacade

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 28 · prototype

```
FGeometryCollectionRemoveOnBreakDynamicFacade::FGeometryCollectionRemoveOnBreakDynamicFacade(FGeometryDynamicCollection & InCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421581)

<a id="sym-1422567"></a>

## FGeometryCollectionRemoveOnBreakDynamicFacade::IsValid

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 34 · prototype

```
bool FGeometryCollectionRemoveOnBreakDynamicFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421582)

Комментарий исходника

```
returns true if all the necessary attributes are present
if not then the API can be used to create
```

<a id="sym-1422568"></a>

## FGeometryCollectionRemoveOnBreakDynamicFacade::IsConst

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 37 · prototype

```
bool FGeometryCollectionRemoveOnBreakDynamicFacade::IsConst() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421583)

Комментарий исходника

```
Is this facade const access
```

<a id="sym-1422569"></a>

## FGeometryCollectionRemoveOnBreakDynamicFacade::DefineSchema

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 40 · prototype

```
void FGeometryCollectionRemoveOnBreakDynamicFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421584)

Комментарий исходника

```
Add the relevant attributes
```

<a id="sym-1422570"></a>

## FGeometryCollectionRemoveOnBreakDynamicFacade::SetAttributeValues

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 46 · prototype

```
void FGeometryCollectionRemoveOnBreakDynamicFacade::SetAttributeValues(const GeometryCollection::Facades::FCollectionRemoveOnBreakFacade & RemoveOnBreakFacade)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421585)

Комментарий исходника

```
Add the necessary attributes if they are missing and initialize them if necessary
@param RemoveOnBreakFacade remove on break facade from the rest collection that contain the original user set attributes
```

<a id="sym-1422571"></a>

## FGeometryCollectionRemoveOnBreakDynamicFacade::IsRemovalActive

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 49 · prototype

```
bool FGeometryCollectionRemoveOnBreakDynamicFacade::IsRemovalActive(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421586)

Комментарий исходника

```
true if the removal is active for a specific piece
```

<a id="sym-1422572"></a>

## FGeometryCollectionRemoveOnBreakDynamicFacade::UseClusterCrumbling

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 52 · prototype

```
bool FGeometryCollectionRemoveOnBreakDynamicFacade::UseClusterCrumbling(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421587)

Комментарий исходника

```
true if a specific transform uses cluster crumbling
```

<a id="sym-1422573"></a>

## FGeometryCollectionRemoveOnBreakDynamicFacade::UpdateBreakTimerAndComputeDecay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 60 · prototype

```
float FGeometryCollectionRemoveOnBreakDynamicFacade::UpdateBreakTimerAndComputeDecay(int32 TransformIndex,float DeltaTime)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421588)

Комментарий исходника

```
Update break timer and return the matching decay  
@param TransformIndex index of the transform to update
@param DeltaTime elapsed time since the last update in second
@return decay value computed from the timer and duration ( [0,1] range )
```

<a id="sym-1422574"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::FGeometryCollectionRemoveOnSleepDynamicFacade

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 82 · prototype

```
FGeometryCollectionRemoveOnSleepDynamicFacade::FGeometryCollectionRemoveOnSleepDynamicFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421589)

<a id="sym-1422575"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::IsValid

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 88 · prototype

```
bool FGeometryCollectionRemoveOnSleepDynamicFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421590)

Комментарий исходника

```
returns true if all the necessary attributes are present
if not then the API can be used to create
```

<a id="sym-1422576"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::IsConst

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 91 · prototype

```
bool FGeometryCollectionRemoveOnSleepDynamicFacade::IsConst() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421591)

Комментарий исходника

```
Is this facade const access
```

<a id="sym-1422577"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::DefineSchema

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 94 · prototype

```
void FGeometryCollectionRemoveOnSleepDynamicFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421592)

Комментарий исходника

```
Add the relevant attributes
```

<a id="sym-1422578"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::GetSleepRemovalDuration

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 96 · prototype

```
float FGeometryCollectionRemoveOnSleepDynamicFacade::GetSleepRemovalDuration(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421593)

<a id="sym-1422579"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::GetMaxSleepTime

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 97 · prototype

```
float FGeometryCollectionRemoveOnSleepDynamicFacade::GetMaxSleepTime(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421594)

<a id="sym-1422580"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::SetSleepRemovalDuration

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 99 · prototype

```
void FGeometryCollectionRemoveOnSleepDynamicFacade::SetSleepRemovalDuration(int32 TransformIndex,float SleepRemovalDuration)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421595)

<a id="sym-1422581"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::SetMaxSleepTime

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 100 · prototype

```
void FGeometryCollectionRemoveOnSleepDynamicFacade::SetMaxSleepTime(int32 TransformIndex,float MaxSleepTime)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421596)

<a id="sym-1422582"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::SetAttributeValues

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 107 · prototype

```
void FGeometryCollectionRemoveOnSleepDynamicFacade::SetAttributeValues(const FVector2D & MaximumSleepTime,const FVector2D & RemovalDuration)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421597)

Комментарий исходника

```
Add the necessary attributes if they are missing and initialize them if necessary
@param MaximumSleepTime range of time to initialize the sleep duration
@param RemovalDuration range of time to initialize the removal duration
```

<a id="sym-1422583"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::IsRemovalActive

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 110 · prototype

```
bool FGeometryCollectionRemoveOnSleepDynamicFacade::IsRemovalActive(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421598)

Комментарий исходника

```
true if the removal is active for a specific piece
```

<a id="sym-1422584"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::ComputeSlowMovingState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 119 · prototype

```
bool FGeometryCollectionRemoveOnSleepDynamicFacade::ComputeSlowMovingState(int32 TransformIndex,const FVector & Position,float DeltaTime,FVector::FReal VelocityThreshold)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421599)

Комментарий исходника

```
Compute the slow moving state and update from the last position
After calling this method, LastPosition will be updated with Position
@param Position Current world position
@param DeltaTime elapsed time since last update
@return true if the piece if the piece is considered slow moving
```

<a id="sym-1422585"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::UpdateSleepTimer

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 126 · prototype

```
void FGeometryCollectionRemoveOnSleepDynamicFacade::UpdateSleepTimer(int32 TransformIndex,float DeltaTime)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421600)

Комментарий исходника

```
Update the sleep timer
@param TransformIndex index of the transform to update
@param DeltaTime elapsed time since last update
```

<a id="sym-1422586"></a>

## FGeometryCollectionRemoveOnSleepDynamicFacade::ComputeDecay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 129 · prototype

```
float FGeometryCollectionRemoveOnSleepDynamicFacade::ComputeDecay(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421601)

Комментарий исходника

```
Compute decay from elapsed timer and duration attributes
```

<a id="sym-1422587"></a>

## FGeometryCollectionDecayDynamicFacade::FGeometryCollectionDecayDynamicFacade

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 152 · prototype

```
FGeometryCollectionDecayDynamicFacade::FGeometryCollectionDecayDynamicFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421602)

<a id="sym-1422588"></a>

## FGeometryCollectionDecayDynamicFacade::IsValid

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 158 · prototype

```
bool FGeometryCollectionDecayDynamicFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421603)

Комментарий исходника

```
returns true if all the necessary attributes are present
if not then the API can be used to create
```

<a id="sym-1422589"></a>

## FGeometryCollectionDecayDynamicFacade::AddAttributes

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 161 · prototype

```
void FGeometryCollectionDecayDynamicFacade::AddAttributes()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421604)

Комментарий исходника

```
Add the necessary attributes if they are missing and initialize them if necessary
```

<a id="sym-1422590"></a>

## FGeometryCollectionDecayDynamicFacade::GetDecay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 164 · prototype

```
float FGeometryCollectionDecayDynamicFacade::GetDecay(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421605)

Комментарий исходника

```
Get decay value for a specific transform index
```

<a id="sym-1422591"></a>

## FGeometryCollectionDecayDynamicFacade::SetDecay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 167 · prototype

```
void FGeometryCollectionDecayDynamicFacade::SetDecay(int32 TransformIndex,float DecayValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421606)

Комментарий исходника

```
Set decay value for a specific transform index
```

<a id="sym-1422592"></a>

## FGeometryCollectionDecayDynamicFacade::GetDecayAttributeSize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineRemoval.h, строка 170 · prototype

```
int32 FGeometryCollectionDecayDynamicFacade::GetDecayAttributeSize() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421607)

Комментарий исходника

```
Get the size of the decay attribute - this should match the number of transforms of the collection
```

<a id="sym-1422593"></a>

## GeometryCollection::SizeSpecific::UsesImplicitCollisionType

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineSizeSpecificUtility.h, строка 15 · prototype

```
bool GeometryCollection::SizeSpecific::UsesImplicitCollisionType(const TArray<FGeometryCollectionSizeSpecificData> & SizeSpecificData,EImplicitTypeEnum ImplicitType)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421608)

Комментарий исходника

```

Return if true/false if this size specific object uses the specified collision type.
```

<a id="sym-1422594"></a>

## GeometryCollection::SizeSpecific::SetImplicitCollisionType

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineSizeSpecificUtility.h, строка 20 · prototype

```
void GeometryCollection::SizeSpecific::SetImplicitCollisionType(TArray<FGeometryCollectionSizeSpecificData> & SizeSpecificData,EImplicitTypeEnum ImplicitTypeTo,EImplicitTypeEnum ImplicitTypeFrom=EImplicitTypeEnum::Chaos_Implicit_None)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421609)

Комментарий исходника

```

Set the collision types for a size specific data, also will only set the types matching ImplicitTypeFrom if specified.
```

<a id="sym-1422595"></a>

## GetCollectionAttributeName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineTypes.h, строка 24 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FName GetCollectionAttributeName(ECollectionAttributeEnum TypeIn)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421610)

<a id="sym-1422596"></a>

## GetCollectionGroupName

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineTypes.h, строка 37 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FName GetCollectionGroupName(ECollectionGroupEnum TypeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1422597"></a>

## GeometryCollectionEngineUtility::PrintDetailedStatistics

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineUtility.h, строка 13 · prototype

```
void GeometryCollectionEngineUtility::PrintDetailedStatistics(const FGeometryCollection * GeometryCollection,const UGeometryCollectionCache * InCache)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421613)

<a id="sym-1422598"></a>

## GeometryCollectionEngineUtility::PrintDetailedStatisticsSummary

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineUtility.h, строка 15 · prototype

```
void GeometryCollectionEngineUtility::PrintDetailedStatisticsSummary(const TArray<const FGeometryCollection * > GeometryCollectionArray)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421614)

<a id="sym-1422599"></a>

## GeometryCollectionEngineUtility::ComputeNormals

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineUtility.h, строка 17 · prototype

```
void GeometryCollectionEngineUtility::ComputeNormals(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421615)

<a id="sym-1422600"></a>

## GeometryCollectionEngineUtility::ComputeTangents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineUtility.h, строка 19 · prototype

```
void GeometryCollectionEngineUtility::ComputeTangents(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421616)

<a id="sym-1422601"></a>

## GeometryCollectionEngineUtility::GenerateConnectedComponents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionEngineUtility.h, строка 33 · prototype

```
void GeometryCollectionEngineUtility::GenerateConnectedComponents(const USkeletalMesh * InSkeletalMesh,TArray<TArray<FIntVector>> & ComponentIndices,TArray<TArray<FIntVector2>> & TrangleComponentMap,TArray<int32> & VertexComponentMap,int32 & TriangleCount,int32 & VertexCount)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421619)

<a id="sym-1422602"></a>

## IGeometryCollectionExternalRenderInterface::ShouldUseNativeFallback

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 31 · function

```
bool IGeometryCollectionExternalRenderInterface::ShouldUseNativeFallback(uint32 InStateFlags) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1422603"></a>

## IGeometryCollectionExternalRenderInterface::CanEverUseNativeFallback

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 33 · function

```
bool IGeometryCollectionExternalRenderInterface::CanEverUseNativeFallback() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-1422604"></a>

## IGeometryCollectionExternalRenderInterface::OnRegisterGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 36 · prototype

```
void IGeometryCollectionExternalRenderInterface::OnRegisterGeometryCollection(UGeometryCollectionComponent & InComponent)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422605"></a>

## IGeometryCollectionExternalRenderInterface::OnUnregisterGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 38 · prototype

```
void IGeometryCollectionExternalRenderInterface::OnUnregisterGeometryCollection()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422606"></a>

## IGeometryCollectionExternalRenderInterface::UpdateState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 44 · prototype

```
void IGeometryCollectionExternalRenderInterface::UpdateState(UGeometryCollection const & InGeometryCollection,FTransform const & InComponentTransform,uint32 InStateFlags)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422607"></a>

## IGeometryCollectionExternalRenderInterface::UpdateRootTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 50 · prototype

```
void IGeometryCollectionExternalRenderInterface::UpdateRootTransform(UGeometryCollection const & InGeometryCollection,FTransform const & InRootTransform)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422608"></a>

## IGeometryCollectionExternalRenderInterface::UpdateRootTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 58 · function

```
void IGeometryCollectionExternalRenderInterface::UpdateRootTransforms(UGeometryCollection const & InGeometryCollection,FTransform const & InRootTransform,TArrayView<const FTransform3f> InRootLocalTransforms)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает check(false)
```

<a id="sym-1422609"></a>

## IGeometryCollectionExternalRenderInterface::UpdateTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 63 · prototype

```
void IGeometryCollectionExternalRenderInterface::UpdateTransforms(UGeometryCollection const & InGeometryCollection,TArrayView<const FTransform3f> InTransforms)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422610"></a>

## IGeometryCollectionExternalRenderInterface::UpdateState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 66 · function

```
void IGeometryCollectionExternalRenderInterface::UpdateState(UGeometryCollection const & InGeometryCollection,FTransform const & InComponentTransform,bool bInIsBroken,bool bInIsVisible)
```

AST · строки 66–72

```
68 Объявляет — uint32 StateFlags = 0;
69 Обновляет StateFlags операцией |= с bInIsVisible ? IGeometryCollectionExternalRenderInterface::EState_Visible : 0
70 Обновляет StateFlags операцией |= с bInIsBroken ? IGeometryCollectionExternalRenderInterface::EState_Broken : 0
71 Возвращает UpdateState(InGeometryCollection, InComponentTransform, StateFlags)
```

<a id="sym-1422611"></a>

## IGeometryCollectionExternalRenderInterface::UpdateTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 74 · function

```
void IGeometryCollectionExternalRenderInterface::UpdateTransforms(UGeometryCollection const & InGeometryCollection,TArrayView<const FMatrix> InMatrices)
```

Границы Ctags · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1422612"></a>

## IGeometryCollectionCustomDataInterface::SetCustomInstanceData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 90 · prototype

```
void IGeometryCollectionCustomDataInterface::SetCustomInstanceData(int32 CustomDataIndex,float CustomDataValue)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422613"></a>

## IGeometryCollectionCustomDataInterface::SetCustomInstanceData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 93 · prototype

```
void IGeometryCollectionCustomDataInterface::SetCustomInstanceData(FName CustomDataName,float CustomDataValue)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422614"></a>

## IGeometryCollectionCustomDataInterface::SetRenderCustomDepthStencil

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionExternalRenderInterface.h, строка 96 · prototype

```
void IGeometryCollectionCustomDataInterface::SetRenderCustomDepthStencil(bool bEnable,int32 CustomStencilValue)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1422615"></a>

## HGeometryCollection::DECLARE_HIT_PROXY

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionHitProxy.h, строка 13 · prototype

```
HGeometryCollection::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1422616"></a>

## HGeometryCollection::HGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionHitProxy.h, строка 18 · function

```
HGeometryCollection::HGeometryCollection(UGeometryCollectionComponent * InGeometryCollectionComponent,int32 InBoneIndex)
```

AST · строки 18–21

```
19 Инициализирует — : Component(InGeometryCollectionComponent) , BoneIndex(InBoneIndex)
21 Пустое тело функции.
```

<a id="sym-1422617"></a>

## HGeometryCollection::AddReferencedObjects

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionHitProxy.h, строка 23 · function

```
void HGeometryCollection::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Collector.AddReferencedObject(Component)
```

<a id="sym-1422618"></a>

## AGeometryCollectionISMPoolActor::GetISMPoolComp

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolActor.h, строка 29 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UGeometryCollectionISMPoolComponent * AGeometryCollectionISMPoolActor::GetISMPoolComp() const
```

AST · строки 29–29

```
29 Возвращает ISMPoolComp
```

<a id="sym-1422619"></a>

## FInstanceGroups::FInstanceGroupRange::FInstanceGroupRange

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 29 · function

```
FInstanceGroups::FInstanceGroupRange::FInstanceGroupRange(int32 InStart,int32 InCount)
```

AST · строки 29–33

```
30 Инициализирует — : Start(InStart) , Count(InCount)
32 Пустое тело функции.
```

<a id="sym-1422620"></a>

## FInstanceGroups::Reset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 40 · function

```
void FInstanceGroups::Reset()
```

AST · строки 40–46

```
42 Записывает в TotalInstanceCount значение 0
43 Записывает в TotalFreeInstanceCount значение 0
44 Вызывает GroupRanges.Empty()
45 Вызывает FreeList.Empty()
```

<a id="sym-1422621"></a>

## FInstanceGroups::IsEmpty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 49 · function

```
bool FInstanceGroups::IsEmpty() const
```

AST · строки 49–52

```
51 Возвращает GroupRanges.Num() == FreeList.Num()
```

<a id="sym-1422622"></a>

## FInstanceGroups::GetMaxInstanceIndex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 55 · function

```
int32 FInstanceGroups::GetMaxInstanceIndex() const
```

AST · строки 55–58

```
57 Возвращает TotalInstanceCount
```

<a id="sym-1422623"></a>

## FInstanceGroups::AddGroup

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 61 · function

```
FInstanceGroupId FInstanceGroups::AddGroup(int32 Count)
```

AST · строки 61–81

```
64 Цикл — for (int32 Index = 0; Index < FreeList.Num(); ++Index)
66   Объявляет — const FInstanceGroupId GroupId = FreeList[Index];
68   Если (Count == GroupRanges[GroupId].Count)
70     Обновляет TotalFreeInstanceCount операцией -= с Count
71     Вызывает FreeList.RemoveAtSwap(Index, EAllowShrinking::No)
72     Возвращает GroupId
77 Объявляет — const int32 StartIndex = TotalInstanceCount;
78 Обновляет TotalInstanceCount операцией += с Count
79 Объявляет — const FInstanceGroupId GroupId = GroupRanges.Add(FInstanceGroupRange(StartIndex, Count));
80 Возвращает GroupId
```

<a id="sym-1422624"></a>

## FInstanceGroups::RemoveGroup

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 84 · function

```
void FInstanceGroups::RemoveGroup(FInstanceGroupId GroupId)
```

AST · строки 84–90

```
88 Обновляет TotalFreeInstanceCount операцией += с GroupRanges[GroupId].Count
89 Вызывает FreeList.Add(GroupId)
```

<a id="sym-1422625"></a>

## FISMComponentDescription::operator ==

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 129 · function

```
bool FISMComponentDescription::operator ==(const FISMComponentDescription & Other) const
```

AST · строки 129–141

```
131 Возвращает Flags == Other.Flags && NumCustomDataFloats == Other.NumCustomDataFloats && Position == Other.Position && StartCullDistance == Other.StartCullDistance && EndCullDistance == Other.EndCullDistance && MinLod == Other.MinLod && LodScale == Other.LodScale && Tags == Other.Tags && GroupHash == Other.GroupHash && StatsCategory == Other.StatsCategory
```

<a id="sym-1422626"></a>

## GetTypeHash

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 144 · function

```
uint32 GetTypeHash(const FISMComponentDescription & Desc)
```

AST · строки 144–155

```
146 Объявляет — uint32 Hash = HashCombineFast(GetTypeHash(Desc.Flags), GetTypeHash(Desc.NumCustomDataFloats));
147 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.Position))
148 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.StartCullDistance))
149 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.EndCullDistance))
150 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.MinLod))
151 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.LodScale))
152 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.GroupHash))
153 Записывает в Hash значение HashCombineFast(Hash, GetArrayHash(Desc.Tags.GetData(), Desc.Tags.Num()))
154 Возвращает HashCombineFast(Hash, GetTypeHash(Desc.StatsCategory))
```

<a id="sym-1422627"></a>

## FGeometryCollectionStaticMeshInstance::operator ==

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 168 · function

```
bool FGeometryCollectionStaticMeshInstance::operator ==(const FGeometryCollectionStaticMeshInstance & Other) const
```

AST · строки 168–202

```
170 Если (!(Desc == Other.Desc))
172   Возвращает false
174 Если (!StaticMesh.HasSameIndexAndSerialNumber(Other.StaticMesh))
176   Возвращает false
178 Если (MaterialsOverrides.Num() != Other.MaterialsOverrides.Num())
180   Возвращает false
182 Цикл — for (int32 MatIndex = 0; MatIndex < MaterialsOverrides.Num(); MatIndex++)
184   Если (!MaterialsOverrides[MatIndex].HasSameIndexAndSerialNumber(Other.MaterialsOverrides[MatIndex]))
186     Возвращает false
189 Если (CustomPrimitiveData.Num() != Other.CustomPrimitiveData.Num())
191   Возвращает false
193 Цикл — for (int32 DataIndex = 0; DataIndex < CustomPrimitiveData.Num(); DataIndex++)
195   Если (CustomPrimitiveData[DataIndex] != Other.CustomPrimitiveData[DataIndex])
197     Возвращает false
201 Возвращает true
```

<a id="sym-1422628"></a>

## GetTypeHash

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 205 · function

```
uint32 GetTypeHash(const FGeometryCollectionStaticMeshInstance & MeshInstance)
```

AST · строки 205–219

```
207 Объявляет — uint32 CombinedHash = GetTypeHash(MeshInstance.StaticMesh);
208 Записывает в CombinedHash значение HashCombineFast(CombinedHash, GetTypeHash(MeshInstance.MaterialsOverrides.Num()))
209 Перебор — for (const TWeakObjectPtr<UMaterialInterface> Material: MeshInstance.MaterialsOverrides)
211   Записывает в CombinedHash значение HashCombineFast(CombinedHash, GetTypeHash(Material))
213 Перебор — for (const float CustomFloat : MeshInstance.CustomPrimitiveData)
215   Записывает в CombinedHash значение HashCombineFast(CombinedHash, GetTypeHash(CustomFloat))
217 Записывает в CombinedHash значение HashCombineFast(CombinedHash, GetTypeHash(MeshInstance.Desc))
218 Возвращает CombinedHash
```

<a id="sym-1422629"></a>

## FGeometryCollectionMeshInfo::CustomDataSlice

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 228 · prototype

```
TArrayView<const float> FGeometryCollectionMeshInfo::CustomDataSlice(int32 InstanceIndex,int32 NumCustomDataFloatsPerInstance)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421623)

<a id="sym-1422630"></a>

## FGeometryCollectionMeshInfo::ShadowCopyCustomData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 229 · prototype

```
void FGeometryCollectionMeshInfo::ShadowCopyCustomData(int32 InstanceCount,int32 NumCustomDataFloatsPerInstance,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421622)

<a id="sym-1422631"></a>

## FGeometryCollectionMeshGroup::AddMesh

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 243 · prototype

```
FMeshId FGeometryCollectionMeshGroup::AddMesh(const FGeometryCollectionStaticMeshInstance & MeshInstance,int32 InstanceCount,const FGeometryCollectionMeshInfo & ISMInstanceInfo,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421624)

Комментарий исходника

```
Adds a new mesh with instance count. We expect to only add a unique mesh instance once to each group. Returns a ID that can be used to update the instances.
```

<a id="sym-1422632"></a>

## FGeometryCollectionMeshGroup::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 245 · prototype

```
bool FGeometryCollectionMeshGroup::BatchUpdateInstancesTransforms(FGeometryCollectionISMPool & ISMPool,FMeshId MeshId,int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421625)

Комментарий исходника

```
Update instance transforms for a group of instances.
```

<a id="sym-1422633"></a>

## FGeometryCollectionMeshGroup::BatchUpdateInstanceCustomData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 246 · prototype

```
void FGeometryCollectionMeshGroup::BatchUpdateInstanceCustomData(FGeometryCollectionISMPool & ISMPool,int32 CustomFloatIndex,float CustomFloatValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421626)

<a id="sym-1422634"></a>

## FGeometryCollectionMeshGroup::RemoveAllMeshes

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 249 · prototype

```
void FGeometryCollectionMeshGroup::RemoveAllMeshes(FGeometryCollectionISMPool & ISMPool)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421627)

Комментарий исходника

```
Remove all of our managed meshes and associated instances.
```

<a id="sym-1422635"></a>

## FGeometryCollectionISM::CreateISM

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 262 · prototype

```
void FGeometryCollectionISM::CreateISM(USceneComponent * InOwningComponent)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421628)

Комментарий исходника

```
Create the ISMComponent according to settings on the mesh instance.
```

<a id="sym-1422636"></a>

## FGeometryCollectionISM::InitISM

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 264 · prototype

```
void FGeometryCollectionISM::InitISM(const FGeometryCollectionStaticMeshInstance & InMeshInstance,bool bKeepAlive,bool bOverrideTransformUpdates=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421629)

Комментарий исходника

```
Initialize the ISMComponent according to settings on the mesh instance.
```

<a id="sym-1422637"></a>

## FGeometryCollectionISM::AddInstanceGroup

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 266 · prototype

```
FInstanceGroups::FInstanceGroupId FGeometryCollectionISM::AddInstanceGroup(int32 InstanceCount,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421630)

Комментарий исходника

```
Add a group to the ISM. Returns the group index.
```

<a id="sym-1422638"></a>

## FGeometryCollectionISMPool::FGeometryCollectionISMPool

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 283 · prototype

```
FGeometryCollectionISMPool::FGeometryCollectionISMPool()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421631)

<a id="sym-1422639"></a>

## FGeometryCollectionISMPool::GetOrAddISM

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 287 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FISMIndex FGeometryCollectionISMPool::GetOrAddISM(UGeometryCollectionISMPoolComponent * OwningComponent,const FGeometryCollectionStaticMeshInstance & MeshInstance,bool & bOutISMCreated)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421632)

<a id="sym-1422640"></a>

## FGeometryCollectionISMPool::RemoveISM

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 291 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FGeometryCollectionISMPool::RemoveISM(FISMIndex ISMIndex,bool bKeepAlive,bool bRecycle)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421637)

Комментарий исходника

```
Remove an ISM.
```

<a id="sym-1422641"></a>

## FGeometryCollectionISMPool::AddInstancesToISM

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 294 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGeometryCollectionMeshInfo FGeometryCollectionISMPool::AddInstancesToISM(UGeometryCollectionISMPoolComponent * OwningComponent,const FGeometryCollectionStaticMeshInstance & MeshInstance,int32 InstanceCount,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421633)

<a id="sym-1422642"></a>

## FGeometryCollectionISMPool::RemoveInstancesFromISM

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 298 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FGeometryCollectionISMPool::RemoveInstancesFromISM(const FGeometryCollectionMeshInfo & MeshInfo)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421636)

Комментарий исходника

```
Remove instances from an ISM.
```

<a id="sym-1422643"></a>

## FGeometryCollectionISMPool::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 300 · prototype

```
bool FGeometryCollectionISMPool::BatchUpdateInstancesTransforms(FGeometryCollectionMeshInfo & MeshInfo,int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport,bool bAllowPerInstanceRemoval)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421634)

Комментарий исходника

```
Update ISM contents.
```

<a id="sym-1422644"></a>

## FGeometryCollectionISMPool::BatchUpdateInstanceCustomData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 301 · prototype

```
void FGeometryCollectionISMPool::BatchUpdateInstanceCustomData(FGeometryCollectionMeshInfo const & MeshInfo,int32 CustomFloatIndex,float CustomFloatValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421635)

<a id="sym-1422645"></a>

## FGeometryCollectionISMPool::Clear

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 304 · prototype

```
void FGeometryCollectionISMPool::Clear()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421638)

Комментарий исходника

```
Clear all ISM components and associated data.
```

<a id="sym-1422646"></a>

## FGeometryCollectionISMPool::Tick

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 308 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FGeometryCollectionISMPool::Tick(UGeometryCollectionISMPoolComponent * OwningComponent)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421643)

<a id="sym-1422647"></a>

## FGeometryCollectionISMPool::RequestPreallocateMeshInstance

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 312 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FGeometryCollectionISMPool::RequestPreallocateMeshInstance(const FGeometryCollectionStaticMeshInstance & MeshInstances)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421639)

Комментарий исходника

```
Add an ISM description to the preallocation queue.
```

<a id="sym-1422648"></a>

## FGeometryCollectionISMPool::ProcessPreallocationRequests

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 315 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FGeometryCollectionISMPool::ProcessPreallocationRequests(UGeometryCollectionISMPoolComponent * OwningComponent,int32 MaxPreallocations)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421641)

<a id="sym-1422649"></a>

## FGeometryCollectionISMPool::UpdateAbsoluteTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 318 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FGeometryCollectionISMPool::UpdateAbsoluteTransforms(const FTransform & BaseTransform,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421642)

<a id="sym-1422650"></a>

## UGeometryCollectionISMPoolComponent::TickComponent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 358 · prototype

```
void UGeometryCollectionISMPoolComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421645)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1422651"></a>

## UGeometryCollectionISMPoolComponent::GetResourceSizeEx

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 359 · prototype

```
void UGeometryCollectionISMPoolComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421656)

<a id="sym-1422652"></a>

## UGeometryCollectionISMPoolComponent::CreateMeshGroup

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 367 · prototype

```
FMeshGroupId UGeometryCollectionISMPoolComponent::CreateMeshGroup(bool bAllowPerInstanceRemoval=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421646)

Комментарий исходника

```
Create an Mesh group which represent an arbitrary set of mesh with their instance 
no resources are created until the meshes are added for this group 
return a mesh group Id used to add and update instances
```

<a id="sym-1422653"></a>

## UGeometryCollectionISMPoolComponent::DestroyMeshGroup

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 370 · prototype

```
void UGeometryCollectionISMPoolComponent::DestroyMeshGroup(FMeshGroupId MeshGroupId)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421647)

Комментарий исходника

```
Destroy  a mesh group and its associated resources
```

<a id="sym-1422654"></a>

## UGeometryCollectionISMPoolComponent::AddMeshToGroup

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 373 · prototype

```
FMeshId UGeometryCollectionISMPoolComponent::AddMeshToGroup(FMeshGroupId MeshGroupId,const FGeometryCollectionStaticMeshInstance & MeshInstance,int32 InstanceCount,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421648)

Комментарий исходника

```
Add a static mesh for a mesh group
```

<a id="sym-1422655"></a>

## UGeometryCollectionISMPoolComponent::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 376 · prototype

```
bool UGeometryCollectionISMPoolComponent::BatchUpdateInstancesTransforms(FMeshGroupId MeshGroupId,FMeshId MeshId,int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421650)

Комментарий исходника

```
Update transforms for a mesh group
```

<a id="sym-1422656"></a>

## UGeometryCollectionISMPoolComponent::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 379 · prototype

```
bool UGeometryCollectionISMPoolComponent::BatchUpdateInstancesTransforms(FMeshGroupId MeshGroupId,FMeshId MeshId,int32 StartInstanceIndex,const TArray<FTransform> & NewInstancesTransforms,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421649)

<a id="sym-1422657"></a>

## UGeometryCollectionISMPoolComponent::BatchUpdateInstanceCustomData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 382 · prototype

```
bool UGeometryCollectionISMPoolComponent::BatchUpdateInstanceCustomData(FMeshGroupId MeshGroupId,int32 CustomFloatIndex,float CustomFloatValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421651)

Комментарий исходника

```
Update a single slot of custom instance data for all instances in a mesh group
```

<a id="sym-1422658"></a>

## UGeometryCollectionISMPoolComponent::PreallocateMeshInstance

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 388 · prototype

```
void UGeometryCollectionISMPoolComponent::PreallocateMeshInstance(const FGeometryCollectionStaticMeshInstance & MeshInstance)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421652)

Комментарий исходника

```
Preallocate an ISM in the pool. 
Doing this early for known mesh instance descriptions can reduce the component registration cost of AddMeshToGroup() for newly discovered mesh descriptions.
```

<a id="sym-1422659"></a>

## UGeometryCollectionISMPoolComponent::SetTickablePoolManagement

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 390 · prototype

```
void UGeometryCollectionISMPoolComponent::SetTickablePoolManagement(bool bEnablePoolManagement)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421653)

<a id="sym-1422660"></a>

## UGeometryCollectionISMPoolComponent::SetOverrideTransformUpdates

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 392 · prototype

```
void UGeometryCollectionISMPoolComponent::SetOverrideTransformUpdates(bool bOverrideUpdates)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421654)

<a id="sym-1422661"></a>

## UGeometryCollectionISMPoolComponent::UpdateAbsoluteTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolComponent.h, строка 394 · prototype

```
void UGeometryCollectionISMPoolComponent::UpdateAbsoluteTransforms(const FTransform & BaseTransform,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421655)

<a id="sym-1422662"></a>

## __anone1737a9b0102

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 30 · function

```
__anone1737a9b0102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — []
30 Вызывает UGeometryCollectionISMPoolDebugDrawComponent::UpdateAllTickEnabled()
```

<a id="sym-1422663"></a>

## __anone1737a9b0202

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 39 · function

```
__anone1737a9b0202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Вызывает UGeometryCollectionISMPoolDebugDrawComponent::UpdateAllTickEnabled()
39 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1422664"></a>

## FGeometryCollectionISMPoolDebugDrawSceneProxy::GetTypeHash

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 46 · function

```
SIZE_T FGeometryCollectionISMPoolDebugDrawSceneProxy::GetTypeHash() const
```

AST · строки 46–50

```
48 Объявляет — static size_t UniquePointer;
49 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1422665"></a>

## FGeometryCollectionISMPoolDebugDrawSceneProxy::FGeometryCollectionISMPoolDebugDrawSceneProxy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 53 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGeometryCollectionISMPoolDebugDrawSceneProxy::FGeometryCollectionISMPoolDebugDrawSceneProxy(UGeometryCollectionISMPoolDebugDrawComponent const * InComponent)
```

AST · строки 53–57

```
54 Инициализирует — : FDebugRenderSceneProxy(InComponent)
56 Записывает в DrawType значение FDebugRenderSceneProxy::SolidAndWireMeshes
```

<a id="sym-1422666"></a>

## FGeometryCollectionISMPoolDebugDrawSceneProxy::GetViewRelevance

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 60 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FPrimitiveViewRelevance FGeometryCollectionISMPoolDebugDrawSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 60–67

```
62 Объявляет — FPrimitiveViewRelevance Result;
63 Записывает в Result.bDrawRelevance значение true
64 Записывает в Result.bDynamicRelevance значение true
65 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = true
66 Возвращает Result
```

<a id="sym-1422667"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::UGeometryCollectionISMPoolDebugDrawComponent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 70 · function

```
UGeometryCollectionISMPoolDebugDrawComponent::UGeometryCollectionISMPoolDebugDrawComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 70–79

```
71 Инициализирует — : Super(ObjectInitializer)
73 Записывает в bIsEditorOnly значение false
74 Записывает в bSelectable значение false
76 Записывает в PrimaryComponentTick.bCanEverTick значение true
77 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
78 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
```

<a id="sym-1422668"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::UpdateTickEnabled

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 81 · function

```
void UGeometryCollectionISMPoolDebugDrawComponent::UpdateTickEnabled()
```

AST · строки 81–86

```
83 Объявляет — const bool bForceShowStats = CVarISMPoolStats.GetValueOnAnyThread() != 0;
84 Объявляет — const bool bForceShowBounds = CVarISMPoolDebugDraw.GetValueOnAnyThread() != 0;
85 Вызывает PrimaryComponentTick.SetTickFunctionEnable(bShowStats || bForceShowStats || bShowBounds || bForceShowBounds)
```

<a id="sym-1422669"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::UpdateAllTickEnabled

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 88 · function

```
void UGeometryCollectionISMPoolDebugDrawComponent::UpdateAllTickEnabled()
```

AST с фрагментами · строки 88–96

```
90 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (TObjectIterator<UGeometryCollectionISMPoolDebugDrawComponent> It;
91 Операция — It
91 Фрагмент с неоднозначным синтаксисом — ++It)
93 Вызывает It->UpdateTickEnabled()
95 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1422670"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::BeginPlay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 98 · function

```
void UGeometryCollectionISMPoolDebugDrawComponent::BeginPlay()
```

AST · строки 98–105

```
100 Вызывает Super::BeginPlay()
101 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
102   Записывает в OnScreenMessagesHandle значение FCoreDelegates::OnGetOnScreenMessages.AddUObject(this, &UGeometryCollectionISMPoolDebugDrawComponent::GetOnScreenMessages)
104 Вызывает UpdateTickEnabled()
```

<a id="sym-1422671"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::EndPlay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 107 · function

```
void UGeometryCollectionISMPoolDebugDrawComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 107–113

```
109 Вызывает Super::EndPlay(EndPlayReason)
110 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
111   Вызывает FCoreDelegates::OnGetOnScreenMessages.Remove(OnScreenMessagesHandle)
```

<a id="sym-1422672"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::CalcBounds

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 115 · function

```
FBoxSphereBounds UGeometryCollectionISMPoolDebugDrawComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 115–118

```
117 Возвращает SelectedComponent ? SelectedComponent->CalcBounds(LocalToWorld) : FBox(ForceInitToZero)
```

<a id="sym-1422673"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::PostEditChangeProperty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 121 · function

```
void UGeometryCollectionISMPoolDebugDrawComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 121–133

```
123 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
125 Если (PropertyChangedEvent.Property)
127   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UGeometryCollectionISMPoolDebugDrawComponent, bShowStats) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UGeometryCollectionISMPoolDebugDrawComponent, bShowBounds))
130     Вызывает UpdateTickEnabled()
```

<a id="sym-1422674"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::TickComponent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 136 · function

```
void UGeometryCollectionISMPoolDebugDrawComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 136–228

```
138 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
140 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
141   Объявляет — UInstancedStaticMeshComponent const* FoundISM = nullptr;
143   Объявляет — const bool bForceShowStats = CVarISMPoolStats.GetValueOnAnyThread() != 0;
144   Объявляет — const bool bForceShowBounds = CVarISMPoolDebugDraw.GetValueOnAnyThread() != 0;
145   Если (bShowStats || bForceShowStats || bShowBounds || bForceShowBounds)
147     Ветка препроцессора — #if WITH_EDITOR
148       Если (GCurrentLevelEditingViewportClient)
150         Объявляет — FViewport* Viewport = GCurrentLevelEditingViewportClient->Viewport;
151         Объявляет — HHitProxy* HitResult = Viewport->GetHitProxy(Viewport->GetMouseX(), Viewport->GetMouseY());
152         Если (HActor* HitActor = HitProxyCast<HActor>(HitResult))
154           Записывает в FoundISM значение Cast<UInstancedStaticMeshComponent>(HitActor->PrimComponent)
158     Если (FoundISM == nullptr)
160       Если (UWorld* World = GetWorld())
162         Объявляет — APlayerController const* Controller = nullptr;
163         Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
165           Объявляет — APlayerController* PC = Iterator->Get();
166           Если (PC && PC->IsLocalController())
168             Записывает в Controller значение PC
172         Если (Controller != nullptr)
174           Объявляет — FVector CamLoc;
175           Объявляет — FRotator CamRot;
176           Вызывает Controller->GetPlayerViewPoint(CamLoc, CamRot)
177           Объявляет — const FVector CamForward = CamRot.Vector();
178           Объявляет — const FVector TraceStart = CamLoc;
179           Объявляет — const FVector TraceEnd = TraceStart + CamForward * 20000;
181           Объявляет — FHitResult HitResult(ForceInit);
182           Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(ChaosDebugVisibilityTrace), true, Controller->GetPawn());
183           Объявляет — const bool bHit = World->LineTraceSingleByChannel(HitResult, TraceStart, TraceEnd, ECC_Visibility, TraceParams);
184           Если (bHit && HitResult.GetComponent() != nullptr)
186             Если (UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(HitResult.GetComponent()))
188               Записывает в FoundISM значение ISMComponent
196   Если (FoundISM != nullptr && FoundISM->GetOuter() != GetOuter())
198     Записывает в FoundISM значение nullptr
201   Если (SelectedComponent != FoundISM)
203     Объявляет — bool bChangeSelection = (SelectedComponent == nullptr) || SelectTimer < 0.f;
204     Если (bChangeSelection)
206       Ветка препроцессора — #if WITH_EDITOR
207         Если (SelectedComponent)
209           Вызывает ((UInstancedStaticMeshComponent*)SelectedComponent)->PushHoveredToProxy(false)
212       Записывает в SelectedComponent значение FoundISM
213       Ветка препроцессора — #if WITH_EDITOR
214         Если (SelectedComponent)
216           Вызывает ((UInstancedStaticMeshComponent*)SelectedComponent)->PushHoveredToProxy(true)
219       Записывает в SelectTimer значение 0.3f
220       Вызывает MarkRenderStateDirty()
222     Иначе
224       Обновляет SelectTimer операцией -= с DeltaTime
```

<a id="sym-1422675"></a>

## DrawBoxAndChildren

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 232 · function

```
void DrawBoxAndChildren(FDebugRenderSceneProxy * DebugProxy,FTransform const & LocalToWorldTransform,TArray<FClusterNode> const & Nodes,int32 NodeIndex,int32 LevelIndex)
```

AST · строки 232–250

```
234 Объявляет — FClusterNode const& Node = Nodes[NodeIndex];
236 Объявляет — const FBox LocalBounds(FBox(Node.BoundMin, Node.BoundMax));
238 Объявляет — static TArray<FColor> Colors = { FColorList::VeryLightGrey, FColorList::CoolCopper, FColorList::GreenYellow, FColorList::CornFlowerBlue, FColorList::DustyRose, FColorList::Red, FColorList::Magenta };
239 Объявляет — const FColor LevelColor = Colors[FMath::Min(LevelIndex, Colors.Num() - 1)];
241 Вызывает DebugProxy->Boxes.Add(FDebugRenderSceneProxy::FDebugBox(LocalBounds, LevelColor, LocalToWorldTransform))
243 Если (Node.FirstChild > 0)
245   Цикл — for (int32 ChildIndex = Node.FirstChild; ChildIndex <= Node.LastChild; ChildIndex++)
247     Вызывает DrawBoxAndChildren(DebugProxy, LocalToWorldTransform, Nodes, ChildIndex, LevelIndex + 1)
```

<a id="sym-1422676"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::CreateDebugSceneProxy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 253 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDebugRenderSceneProxy * UGeometryCollectionISMPoolDebugDrawComponent::CreateDebugSceneProxy()
```

Границы Ctags · строки 253–279

```
256 Объявляет — const bool bForceShowBounds = CVarISMPoolDebugDraw.GetValueOnAnyThread() != 0;
257 Если (!(SelectedComponent && (bShowBounds || bForceShowBounds)))
259   Возвращает nullptr
262 Объявляет — FDebugRenderSceneProxy* DebugProxy = new FGeometryCollectionISMPoolDebugDrawSceneProxy(this);
264 Если (const UHierarchicalInstancedStaticMeshComponent* HISMComponent = Cast<UHierarchicalInstancedStaticMeshComponent>(SelectedComponent))
266   Объявляет — const FTransform LocalToWorldTransform = HISMComponent->GetComponentTransform();
267   Объявляет — TArray<FClusterNode> TreeNodes;
268   Вызывает HISMComponent->GetTree(TreeNodes)
269   Вызывает DrawBoxAndChildren(DebugProxy, LocalToWorldTransform, TreeNodes, 0, 0)
271 Иначе
271   Если (const UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(SelectedComponent))
273     Объявляет — const FBox LocalBounds = ISMComponent->CalcBounds(FTransform::Identity).GetBox();
274     Объявляет — const FTransform LocalToWorldTransform = ISMComponent->GetComponentTransform();
275     Вызывает DebugProxy->Boxes.Add(FDebugRenderSceneProxy::FDebugBox(LocalBounds, FColorList::CornFlowerBlue, LocalToWorldTransform))
278 Возвращает DebugProxy
```

<a id="sym-1422677"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::GetOnScreenMessages

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.cpp, строка 281 · function

```
void UGeometryCollectionISMPoolDebugDrawComponent::GetOnScreenMessages(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity,FText> & OutMessages)
```

AST с фрагментами · строки 281–370

```
283 Объявляет — const bool bForceShowStats = CVarISMPoolStats.GetValueOnAnyThread() != 0;
284 Если (!bShowStats && !bShowGlobalStats && !bForceShowStats)
286   Завершает вызов без значения
289 Если (bShowGlobalStats || bForceShowStats)
291   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AGeometryCollectionISMPoolActor const* ISMPoolActor = Cast<AGeometryCollectionISMPoolActor>(GetOuter());
293   Объявляет — UGeometryCollectionISMPoolComponent const* ISMPoolComponent = ISMPoolActor ? ISMPoolActor->GetISMPoolComp() : nullptr;
294   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
339 Если ((bShowStats || bForceShowStats) && SelectedComponent)
341   Объявляет — TCHAR const* ISMType = SelectedComponent->IsA(UHierarchicalInstancedStaticMeshComponent::StaticClass()) ? TEXT("HISM") : TEXT("ISM");
343   Объявляет — FVector BoundsMin, BoundsMax;
344   Вызывает SelectedComponent->GetLocalBounds(BoundsMin, BoundsMax)
345   Объявляет — const FVector BoundsSize = BoundsMax - BoundsMin;
347   Объявляет — const int32 NumInstances = SelectedComponent->GetNumRenderInstances();
348   Объявляет — const int32 NumCustomDataFloats = SelectedComponent->NumCustomDataFloats;
349   Объявляет — const int32 StartCullDistance = SelectedComponent->InstanceStartCullDistance;
350   Объявляет — const int32 EndCullDistance = SelectedComponent->InstanceEndCullDistance;
351   Объявляет — const int32 NumMaterials = SelectedComponent->GetNumMaterials();
353   Объявляет — UStaticMesh const* StaticMesh = SelectedComponent->GetStaticMesh();
354   Объявляет — const int32 NumLods = StaticMesh ? StaticMesh->GetNumLODs() : 0;
356   Объявляет — FString ISMDescription = FString::Printf(TEXT("Type=%s   Count=%d   Bounds=(%f., %f., %f.)   CullDistance=(%d - %d)   NumLods= %d    NumMaterials=%d   CustomDataSize=%d"), ISMType, NumInstances, BoundsSize.X, BoundsSize.Z, BoundsSize.Z, StartCullDistance, EndCullDistance, NumLods, NumMaterials, NumCustomDataFloats);
359   Цикл — for (int32 LodIndex = 0; LodIndex < NumLods; ++LodIndex)
361     Объявляет — const int32 NumVertices = StaticMesh->GetNumVertices(LodIndex);
362     Объявляет — const int32 NumTriangles = StaticMesh->GetNumTriangles(LodIndex);
363     Обновляет ISMDescription операцией += с FString::Printf(TEXT("\nLod %d: Vertices=%d, Triangles=%d."), LodIndex, NumVertices, NumTriangles)
366   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(*GetOwner()->GetPathName()))
367   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(*SelectedComponent->GetName()))
368   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(ISMDescription))
```

<a id="sym-1422678"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::BeginPlay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.h, строка 32 · prototype

```
void UGeometryCollectionISMPoolDebugDrawComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422670)

<a id="sym-1422679"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::EndPlay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.h, строка 33 · prototype

```
void UGeometryCollectionISMPoolDebugDrawComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422671)

<a id="sym-1422680"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::TickComponent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.h, строка 34 · prototype

```
void UGeometryCollectionISMPoolDebugDrawComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422674)

<a id="sym-1422681"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::CalcBounds

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.h, строка 35 · prototype

```
FBoxSphereBounds UGeometryCollectionISMPoolDebugDrawComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1423.md#sym-1422672)

<a id="sym-1422682"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::PostEditChangeProperty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.h, строка 38 · prototype

```
void UGeometryCollectionISMPoolDebugDrawComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422673)

<a id="sym-1422683"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::UpdateTickEnabled

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.h, строка 41 · prototype

```
void UGeometryCollectionISMPoolDebugDrawComponent::UpdateTickEnabled()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422668)

<a id="sym-1422684"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::CreateDebugSceneProxy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.h, строка 44 · prototype

```
FDebugRenderSceneProxy * UGeometryCollectionISMPoolDebugDrawComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422676)

<a id="sym-1422685"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::GetDebugDrawDelegateHelper

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.h, строка 47 · function

```
FDebugDrawDelegateHelper & UGeometryCollectionISMPoolDebugDrawComponent::GetDebugDrawDelegateHelper()
```

Границы Ctags · строки 47–47

```
47 Возвращает DebugDrawDelegateHelper
```

<a id="sym-1422686"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::GetOnScreenMessages

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.h, строка 50 · prototype

```
void UGeometryCollectionISMPoolDebugDrawComponent::GetOnScreenMessages(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity,FText> & OutMessages)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422677)

<a id="sym-1422687"></a>

## UGeometryCollectionISMPoolDebugDrawComponent::UpdateAllTickEnabled

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolDebugDrawComponent.h, строка 54 · prototype

```
void UGeometryCollectionISMPoolDebugDrawComponent::UpdateAllTickEnabled()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422669)

<a id="sym-1422688"></a>

## UGeometryCollectionISMPoolSubSystem::UGeometryCollectionISMPoolSubSystem

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolSubSystem.h, строка 20 · prototype

```
UGeometryCollectionISMPoolSubSystem::UGeometryCollectionISMPoolSubSystem()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421683)

<a id="sym-1422689"></a>

## UGeometryCollectionISMPoolSubSystem::Initialize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolSubSystem.h, строка 23 · prototype

```
void UGeometryCollectionISMPoolSubSystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421684)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-1422690"></a>

## UGeometryCollectionISMPoolSubSystem::Deinitialize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolSubSystem.h, строка 24 · prototype

```
void UGeometryCollectionISMPoolSubSystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421685)

<a id="sym-1422691"></a>

## UGeometryCollectionISMPoolSubSystem::FindISMPoolActor

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolSubSystem.h, строка 29 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AGeometryCollectionISMPoolActor * UGeometryCollectionISMPoolSubSystem::FindISMPoolActor(ULevel * Level)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421686)

<a id="sym-1422692"></a>

## UGeometryCollectionISMPoolSubSystem::GetISMPoolActors

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolSubSystem.h, строка 34 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void UGeometryCollectionISMPoolSubSystem::GetISMPoolActors(TArray<AGeometryCollectionISMPoolActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421688)

<a id="sym-1422693"></a>

## UGeometryCollectionISMPoolSubSystem::OnActorEndPlay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionISMPoolSubSystem.h, строка 39 · prototype

```
void UGeometryCollectionISMPoolSubSystem::OnActorEndPlay(AActor * InSource,EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421687)

<a id="sym-1422694"></a>

## FGeometryCollectionSource::FGeometryCollectionSource

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 34 · function

```
FGeometryCollectionSource::FGeometryCollectionSource()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1422695"></a>

## FGeometryCollectionSource::FGeometryCollectionSource

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 35 · function

```
FGeometryCollectionSource::FGeometryCollectionSource(const FSoftObjectPath & SourceSoftObjectPath,const FTransform & ComponentTransform,const TArray<TObjectPtr<UMaterialInterface>> & SourceMaterials,bool bSplitComponents=false,bool bSetInternalFromMaterialIndex=false)
```

AST · строки 35–39

```
36 Инициализирует — : SourceGeometryObject(SourceSoftObjectPath), LocalTransform(ComponentTransform), SourceMaterial(SourceMaterials), bAddInternalMaterials(false), bSplitComponents(bSplitComponents), bSetInternalFromMaterialIndex(bSetInternalFromMaterialIndex)
37 Пустое тело функции.
```

<a id="sym-1422696"></a>

## FGeometryCollectionAutoInstanceMesh::GetNumDataPerInstance

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 91 · prototype

```
int32 FGeometryCollectionAutoInstanceMesh::GetNumDataPerInstance() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421758)

<a id="sym-1422697"></a>

## FGeometryCollectionAutoInstanceMesh::operator ==

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 93 · prototype

```
bool FGeometryCollectionAutoInstanceMesh::operator ==(const FGeometryCollectionAutoInstanceMesh & Other) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421759)

<a id="sym-1422698"></a>

## FGeometryCollectionEmbeddedExemplar::FGeometryCollectionEmbeddedExemplar

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 101 · function

```
FGeometryCollectionEmbeddedExemplar::FGeometryCollectionEmbeddedExemplar()
```

AST · строки 101–106

```
102 Инициализирует — : StaticMeshExemplar(FString("None")) , StartCullDistance(0.0f) , EndCullDistance(0.0f) , InstanceCount(0)
106 Пустое тело функции.
```

<a id="sym-1422699"></a>

## FGeometryCollectionEmbeddedExemplar::FGeometryCollectionEmbeddedExemplar

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 108 · function

```
FGeometryCollectionEmbeddedExemplar::FGeometryCollectionEmbeddedExemplar(FSoftObjectPath NewExemplar)
```

AST · строки 108–113

```
109 Инициализирует — : StaticMeshExemplar(NewExemplar) , StartCullDistance(0.0f) , EndCullDistance(0.0f) , InstanceCount(0)
113 Пустое тело функции.
```

<a id="sym-1422700"></a>

## FGeometryCollectionLevelSetData::FGeometryCollectionLevelSetData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 133 · prototype

```
FGeometryCollectionLevelSetData::FGeometryCollectionLevelSetData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421692)

<a id="sym-1422701"></a>

## FGeometryCollectionCollisionParticleData::FGeometryCollectionCollisionParticleData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 166 · prototype

```
FGeometryCollectionCollisionParticleData::FGeometryCollectionCollisionParticleData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421693)

<a id="sym-1422702"></a>

## FGeometryCollectionCollisionTypeData::FGeometryCollectionCollisionTypeData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 188 · prototype

```
FGeometryCollectionCollisionTypeData::FGeometryCollectionCollisionTypeData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421694)

<a id="sym-1422703"></a>

## FGeometryCollectionSizeSpecificData::FGeometryCollectionSizeSpecificData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 236 · prototype

```
FGeometryCollectionSizeSpecificData::FGeometryCollectionSizeSpecificData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421695)

<a id="sym-1422704"></a>

## FGeometryCollectionSizeSpecificData::Serialize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 310 · prototype

```
bool FGeometryCollectionSizeSpecificData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421696)

<a id="sym-1422705"></a>

## FGeometryCollectionSizeSpecificData::PostSerialize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 312 · prototype

```
void FGeometryCollectionSizeSpecificData::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421697)

<a id="sym-1422706"></a>

## FGeometryCollectionProxyMeshData::GetMeshTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 362 · prototype

```
const FTransform3f & FGeometryCollectionProxyMeshData::GetMeshTransform(int32 MeshIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421698)

<a id="sym-1422707"></a>

## FGeometryCollectionProxyMeshData::Reset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 364 · prototype

```
void FGeometryCollectionProxyMeshData::Reset()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421699)

<a id="sym-1422708"></a>

## UGeometryCollection::UGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 397 · prototype

```
UGeometryCollection::UGeometryCollection(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1422.md#sym-1421691)

<a id="sym-1422709"></a>

## UGeometryCollection::PostEditChangeProperty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 401 · prototype

```
void UGeometryCollection::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421767)

<a id="sym-1422710"></a>

## UGeometryCollection::PostEditUndo

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 402 · prototype

```
void UGeometryCollection::PostEditUndo()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421766)

<a id="sym-1422711"></a>

## UGeometryCollection::Modify

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 403 · prototype

```
bool UGeometryCollection::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421768)

<a id="sym-1422712"></a>

## UGeometryCollection::PostInitProperties

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 405 · prototype

```
void UGeometryCollection::PostInitProperties()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421710)

<a id="sym-1422713"></a>

## UGeometryCollection::PreSave

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 406 · prototype

```
void UGeometryCollection::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421773)

<a id="sym-1422714"></a>

## UGeometryCollection::PostLoad

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 407 · prototype

```
void UGeometryCollection::PostLoad()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421774)

<a id="sym-1422715"></a>

## UGeometryCollection::BeginDestroy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 408 · prototype

```
void UGeometryCollection::BeginDestroy()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421777)

<a id="sym-1422716"></a>

## UGeometryCollection::IsReadyForFinishDestroy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 409 · prototype

```
bool UGeometryCollection::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421778)

<a id="sym-1422717"></a>

## UGeometryCollection::Serialize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 412 · prototype

```
void UGeometryCollection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421735)

<a id="sym-1422718"></a>

## UGeometryCollection::AppendToClassSchema

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 415 · prototype

```
void UGeometryCollection::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421769)

<a id="sym-1422719"></a>

## UGeometryCollection::EnsureDataIsCooked

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 416 · prototype

```
void UGeometryCollection::EnsureDataIsCooked(bool bInitResources,bool bIsTransacting,bool bIsPersistent,bool bAllowCopyFromDDC=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421770)

<a id="sym-1422720"></a>

## UGeometryCollection::SetGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 420 · function

```
void UGeometryCollection::SetGeometryCollection(TSharedPtr<FGeometryCollection,ESPMode::ThreadSafe> GeometryCollectionIn)
```

Выполняет присваивание GeometryCollection из GeometryCollectionIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 420–420

```
420 Записывает в GeometryCollection значение GeometryCollectionIn
```

<a id="sym-1422721"></a>

## UGeometryCollection::GetGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 421 · function

```
TSharedPtr<FGeometryCollection,ESPMode::ThreadSafe> UGeometryCollection::GetGeometryCollection()
```

AST · строки 421–421

```
421 Возвращает GeometryCollection
```

<a id="sym-1422722"></a>

## UGeometryCollection::GetGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 422 · function

```
const TSharedPtr<FGeometryCollection,ESPMode::ThreadSafe> UGeometryCollection::GetGeometryCollection() const
```

AST · строки 422–422

```
422 Возвращает GeometryCollection
```

<a id="sym-1422723"></a>

## UGeometryCollection::IsEmpty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 425 · prototype

```
bool UGeometryCollection::IsEmpty() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421715)

Комментарий исходника

```
Return true if the collection is "Empty" ( has no transforms at all )
```

<a id="sym-1422724"></a>

## UGeometryCollection::Reset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 428 · prototype

```
void UGeometryCollection::Reset()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421716)

Комментарий исходника

```
Return collection to initial (ie. empty) state.
```

<a id="sym-1422725"></a>

## UGeometryCollection::ResetFrom

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 431 · prototype

```
void UGeometryCollection::ResetFrom(const FManagedArrayCollection & InCollection,const TArray<UMaterial * > & InMaterials,bool bHasInternalMaterials)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421718)

Комментарий исходника

```
Reset the collection from another set of attributes and materials.
```

<a id="sym-1422726"></a>

## UGeometryCollection::ResetFrom

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 432 · prototype

```
void UGeometryCollection::ResetFrom(const FManagedArrayCollection & InCollection,const TArray<UMaterialInterface * > & InMaterialInstances,bool bHasInternalMaterials)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421719)

<a id="sym-1422727"></a>

## UGeometryCollection::AppendGeometry

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 434 · prototype

```
int32 UGeometryCollection::AppendGeometry(const UGeometryCollection & Element,bool ReindexAllMaterials=false,const FTransform & TransformRoot=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421720)

<a id="sym-1422728"></a>

## UGeometryCollection::NumElements

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 435 · prototype

```
int32 UGeometryCollection::NumElements(const FName & Group) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421721)

<a id="sym-1422729"></a>

## UGeometryCollection::RemoveElements

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 436 · prototype

```
void UGeometryCollection::RemoveElements(const FName & Group,const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421722)

<a id="sym-1422730"></a>

## UGeometryCollection::HasMeshData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 439 · prototype

```
bool UGeometryCollection::HasMeshData() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421779)

Комментарий исходника

```
Has data for static mesh rendering.
```

<a id="sym-1422731"></a>

## UGeometryCollection::HasNaniteData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 441 · prototype

```
bool UGeometryCollection::HasNaniteData() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421780)

Комментарий исходника

```
Has data for nanite rendering.
```

<a id="sym-1422732"></a>

## UGeometryCollection::GetNaniteResourceID

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 443 · prototype

```
uint32 UGeometryCollection::GetNaniteResourceID() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421781)

<a id="sym-1422733"></a>

## UGeometryCollection::GetNaniteHierarchyOffset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 444 · prototype

```
uint32 UGeometryCollection::GetNaniteHierarchyOffset() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421782)

<a id="sym-1422734"></a>

## UGeometryCollection::GetNaniteHierarchyOffset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 445 · prototype

```
uint32 UGeometryCollection::GetNaniteHierarchyOffset(int32 GeometryIndex,bool bFlattened=false) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421783)

<a id="sym-1422735"></a>

## UGeometryCollection::ReindexMaterialSections

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 448 · prototype

```
void UGeometryCollection::ReindexMaterialSections()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421726)

Комментарий исходника

```
ReindexMaterialSections
```

<a id="sym-1422736"></a>

## UGeometryCollection::InitializeMaterials

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 451 · prototype

```
void UGeometryCollection::InitializeMaterials(bool bHasLegacyInternalMaterialsPairs=false)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421728)

Комментарий исходника

```
appends the standard materials to this UObject
```

<a id="sym-1422737"></a>

## UGeometryCollection::AddNewMaterialSlot

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 454 · prototype

```
int32 UGeometryCollection::AddNewMaterialSlot(bool bCopyLastMaterial=true)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421729)

Комментарий исходника

```
Add a material to the materials array and update the selected bone material to be at the end of the array
```

<a id="sym-1422738"></a>

## UGeometryCollection::RemoveLastMaterialSlot

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 457 · prototype

```
bool UGeometryCollection::RemoveLastMaterialSlot()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421730)

Комментарий исходника

```
Remove a material from the materials array, keeping the selected bone material at the end of the array. Returns false if materials could not be removed (e.g. because there were too few).
```

<a id="sym-1422739"></a>

## UGeometryCollection::HasVisibleGeometry

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 461 · prototype

```
bool UGeometryCollection::HasVisibleGeometry() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421731)

Комментарий исходника

```
Returns true if there is anything to render
```

<a id="sym-1422740"></a>

## UGeometryCollection::InvalidateCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 464 · prototype

```
void UGeometryCollection::InvalidateCollection()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421754)

Комментарий исходника

```
Invalidates this collection signaling a structural change and renders any previously recorded caches unable to play with this collection
```

<a id="sym-1422741"></a>

## UGeometryCollection::IsSimulationDataDirty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 467 · prototype

```
bool UGeometryCollection::IsSimulationDataDirty() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421755)

Комментарий исходника

```
Check to see if Simulation Data requires regeneration
```

<a id="sym-1422742"></a>

## UGeometryCollection::AttachEmbeddedGeometryExemplar

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 470 · prototype

```
int32 UGeometryCollection::AttachEmbeddedGeometryExemplar(const UStaticMesh * Exemplar)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421756)

Комментарий исходника

```
Attach a Static Mesh exemplar for embedded geometry, if that mesh has not already been attached. Return the exemplar index.
```

<a id="sym-1422743"></a>

## UGeometryCollection::RemoveExemplars

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 473 · prototype

```
void UGeometryCollection::RemoveExemplars(const TArray<int32> & SortedRemovalIndices)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421757)

Комментарий исходника

```
Remove embedded geometry exemplars with indices matching the sorted removal list.
```

<a id="sym-1422744"></a>

## UGeometryCollection::GetAutoInstanceMesh

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 476 · prototype

```
const FGeometryCollectionAutoInstanceMesh & UGeometryCollection::GetAutoInstanceMesh(int32 AutoInstanceMeshIndex) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421760)

Комментарий исходника

```
find or add a auto instance mesh and return its index
```

<a id="sym-1422745"></a>

## UGeometryCollection::SetAutoInstanceMeshes

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 482 · prototype

```
void UGeometryCollection::SetAutoInstanceMeshes(const TArray<FGeometryCollectionAutoInstanceMesh> & InAutoInstanceMeshes)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421763)

Комментарий исходника

```
Assign an auto instanced meshes array
if there's duplicate entry in the array , they will be collapsed as one and the index attribute will be adjusted acoordingly
```

<a id="sym-1422746"></a>

## UGeometryCollection::FindOrAddAutoInstanceMesh

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 485 · prototype

```
int32 UGeometryCollection::FindOrAddAutoInstanceMesh(const FGeometryCollectionAutoInstanceMesh & AutoInstanceMesh)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421761)

Комментарий исходника

```
find or add a auto instance mesh from another one and return its index
```

<a id="sym-1422747"></a>

## UGeometryCollection::FindOrAddAutoInstanceMesh

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 488 · prototype

```
int32 UGeometryCollection::FindOrAddAutoInstanceMesh(const UStaticMesh * StaticMesh,const TArray<UMaterialInterface * > & Materials)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421762)

Комментарий исходника

```
find or add a auto instance mesh from a mesh and alist of material and return its index
```

<a id="sym-1422748"></a>

## UGeometryCollection::GenerateMinimalGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 491 · prototype

```
TSharedPtr<FGeometryCollection,ESPMode::ThreadSafe> UGeometryCollection::GenerateMinimalGeometryCollection() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421749)

Комментарий исходника

```
Produce a deep copy of GeometryCollection member, stripped of data unecessary for gameplay.
```

<a id="sym-1422749"></a>

## UGeometryCollection::CopyCollectionAndRemoveGeometry

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 494 · prototype

```
TSharedPtr<FGeometryCollection,ESPMode::ThreadSafe> UGeometryCollection::CopyCollectionAndRemoveGeometry(const TSharedPtr<const FGeometryCollection,ESPMode::ThreadSafe> & CollectionToCopy)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421750)

Комментарий исходника

```
copy a collection and remove geometry from it
```

<a id="sym-1422750"></a>

## UGeometryCollection::GetRenderResourceSizeInfo

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 497 · prototype

```
FGeometryCollectionRenderResourceSizeInfo UGeometryCollection::GetRenderResourceSizeInfo() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421751)

Комментарий исходника

```
get the size of the render data resources associated with this collection
```

<a id="sym-1422751"></a>

## UGeometryCollection::CreateSimulationData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 508 · prototype

```
void UGeometryCollection::CreateSimulationData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421741)

Комментарий исходника

```
Create the simulation data that can be shared among all instances (mass, volume, etc...) 
Note : this does not check if the simulation data is drty or not and will cause a load from the DDC
use CreateSimulationDataIfNeeded() for avoiding extra runtime cost
```

<a id="sym-1422752"></a>

## UGeometryCollection::CreateSimulationDataIfNeeded

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 511 · prototype

```
void UGeometryCollection::CreateSimulationDataIfNeeded()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421742)

Комментарий исходника

```
Create the simulation data ( calls CreateSimulationData) only if the simulation data is dirty
```

<a id="sym-1422753"></a>

## UGeometryCollection::RebuildRenderData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 514 · prototype

```
void UGeometryCollection::RebuildRenderData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421744)

Комментарий исходника

```
Rebuild the render data.
```

<a id="sym-1422754"></a>

## UGeometryCollection::PropagateMarkDirtyToComponents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 517 · prototype

```
void UGeometryCollection::PropagateMarkDirtyToComponents() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421746)

Комментарий исходника

```
Propogate render state dirty to components
```

<a id="sym-1422755"></a>

## UGeometryCollection::PropagateTransformUpdateToComponents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 520 · prototype

```
void UGeometryCollection::PropagateTransformUpdateToComponents() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421747)

Комментарий исходника

```
Propogate the fact that transform have been updated to all components
```

<a id="sym-1422756"></a>

## UGeometryCollection::SetRootProxiesFromGeometrySources

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 523 · prototype

```
void UGeometryCollection::SetRootProxiesFromGeometrySources()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421748)

Комментарий исходника

```
Create root proxies from geometryt sources
```

<a id="sym-1422757"></a>

## UGeometryCollection::InitResources

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 527 · prototype

```
void UGeometryCollection::InitResources()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421752)

<a id="sym-1422758"></a>

## UGeometryCollection::ReleaseResources

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 528 · prototype

```
void UGeometryCollection::ReleaseResources()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421753)

<a id="sym-1422759"></a>

## UGeometryCollection::GetSharedSimulationParams

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 531 · prototype

```
void UGeometryCollection::GetSharedSimulationParams(FSharedSimulationParameters & OutParams) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421714)

Комментарий исходника

```
Fills params struct with parameters used for precomputing content.
```

<a id="sym-1422760"></a>

## UGeometryCollection::GetMassOrDensity

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 538 · prototype

```
float UGeometryCollection::GetMassOrDensity(bool & bOutIsDensity) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421712)

Комментарий исходника

```
Get Mass or density as set by the asset ( this is the value used by to compute the cached attributes )
Mass is return in Kg and Density is returned in Kg/Cm3
@param bOutIsDensity  is set to true by the function if the returned value is to be treated as a density
```

<a id="sym-1422761"></a>

## UGeometryCollection::CacheMaterialDensity

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 544 · prototype

```
void UGeometryCollection::CacheMaterialDensity()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421711)

Комментарий исходника

```
cache the material density used to compute attribute
Warning : this should only be called after recomputing the mass based on those values
```

<a id="sym-1422762"></a>

## UGeometryCollection::GetIdGuid

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 547 · prototype

```
FGuid UGeometryCollection::GetIdGuid() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421764)

Комментарий исходника

```
Accessors for the two guids used to identify this collection
```

<a id="sym-1422763"></a>

## UGeometryCollection::GetStateGuid

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 548 · prototype

```
FGuid UGeometryCollection::GetStateGuid() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421765)

<a id="sym-1422764"></a>

## UGeometryCollection::GetRootIndex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 551 · function

```
int32 UGeometryCollection::GetRootIndex() const
```

AST · строки 551–551

```
551 Возвращает RootIndex
```

<a id="sym-1422765"></a>

## UGeometryCollection::SetEnableNanite

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 648 · prototype

```
void UGeometryCollection::SetEnableNanite(bool bValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421737)

<a id="sym-1422766"></a>

## UGeometryCollection::SetConvertVertexColorsToSRGB

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 669 · prototype

```
void UGeometryCollection::SetConvertVertexColorsToSRGB(bool bValue)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421738)

<a id="sym-1422767"></a>

## UGeometryCollection::GetDefaultSizeSpecificDataIndex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 824 · prototype

```
int UGeometryCollection::GetDefaultSizeSpecificDataIndex() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421723)

<a id="sym-1422768"></a>

## UGeometryCollection::GetDefaultSizeSpecificData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 825 · prototype

```
FGeometryCollectionSizeSpecificData & UGeometryCollection::GetDefaultSizeSpecificData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421724)

<a id="sym-1422769"></a>

## UGeometryCollection::GetDefaultSizeSpecificData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 826 · prototype

```
const FGeometryCollectionSizeSpecificData & UGeometryCollection::GetDefaultSizeSpecificData() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421725)

<a id="sym-1422770"></a>

## UGeometryCollection::GeometryCollectionSizeSpecificDataDefaults

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 827 · prototype

```
FGeometryCollectionSizeSpecificData UGeometryCollection::GeometryCollectionSizeSpecificDataDefaults()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421701)

<a id="sym-1422771"></a>

## UGeometryCollection::GetBoneSelectedMaterialIndex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 842 · function

```
const int32 UGeometryCollection::GetBoneSelectedMaterialIndex() const
```

AST · строки 842–842

```
842 Возвращает BoneSelectedMaterialIndex
```

<a id="sym-1422772"></a>

## UGeometryCollection::GetBoneSelectedMaterial

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 845 · prototype

```
UMaterialInterface * UGeometryCollection::GetBoneSelectedMaterial()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421727)

Комментарий исходника

```
Get the material to use for rendering bone selections in the editor, or nullptr
```

<a id="sym-1422773"></a>

## UGeometryCollection::GetSelectedMaterialPath

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 848 · prototype

```
const TCHAR * UGeometryCollection::GetSelectedMaterialPath()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421736)

Комментарий исходника

```
Returns the asset path for the automatically populated selected material.
```

<a id="sym-1422774"></a>

## UGeometryCollection::UpdateConvexGeometry

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 863 · prototype

```
void UGeometryCollection::UpdateConvexGeometry()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421709)

Комментарий исходника

```
Update the convex geometry on the collection.
```

<a id="sym-1422775"></a>

## UGeometryCollection::UpdateConvexGeometryIfMissing

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 864 · prototype

```
void UGeometryCollection::UpdateConvexGeometryIfMissing()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421708)

<a id="sym-1422776"></a>

## UGeometryCollection::UpdateGeometryDependentProperties

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 869 · prototype

```
void UGeometryCollection::UpdateGeometryDependentProperties()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421707)

Комментарий исходника

```
Update properties that depend on the geometry and clustering: Proximity, Convex Hulls, Volume and Size data.
```

<a id="sym-1422777"></a>

## UGeometryCollection::AddAssetUserData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 873 · prototype

```
void UGeometryCollection::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421784)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1422778"></a>

## UGeometryCollection::RemoveUserDataOfClass

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 874 · prototype

```
void UGeometryCollection::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421786)

<a id="sym-1422779"></a>

## UGeometryCollection::GetAssetUserDataOfClass

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 875 · prototype

```
UAssetUserData * UGeometryCollection::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421785)

<a id="sym-1422780"></a>

## UGeometryCollection::GetAssetUserDataArray

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 876 · prototype

```
const TArray<UAssetUserData * > * UGeometryCollection::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421787)

<a id="sym-1422781"></a>

## UGeometryCollection::SetDataflowAsset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 899 · prototype

```
void UGeometryCollection::SetDataflowAsset(UDataflow * InDataflowAsset)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421788)

<a id="sym-1422782"></a>

## UGeometryCollection::GetDataflowAsset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 902 · prototype

```
UDataflow * UGeometryCollection::GetDataflowAsset() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421789)

<a id="sym-1422783"></a>

## UGeometryCollection::GetDataflowInstance

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 905 · function

```
const FDataflowInstance & UGeometryCollection::GetDataflowInstance() const
```

Границы Ctags · строки 905–905

```
905 Возвращает DataflowInstance
```

<a id="sym-1422784"></a>

## UGeometryCollection::GetDataflowInstance

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 906 · function

```
FDataflowInstance & UGeometryCollection::GetDataflowInstance()
```

Границы Ctags · строки 906–906

```
906 Возвращает DataflowInstance
```

<a id="sym-1422785"></a>

## UGeometryCollection::CreateDataflowContent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 910 · prototype

```
TObjectPtr<UDataflowBaseContent> UGeometryCollection::CreateDataflowContent()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421790)

Комментарий исходника

```
~ Begin IDataflowContentOwner interface
```

<a id="sym-1422786"></a>

## UGeometryCollection::WriteDataflowContent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 911 · prototype

```
void UGeometryCollection::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421791)

<a id="sym-1422787"></a>

## UGeometryCollection::ReadDataflowContent

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 912 · prototype

```
void UGeometryCollection::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421792)

<a id="sym-1422788"></a>

## UGeometryCollection::GetBreadthFirstTransformIndices

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 915 · function

```
const TArray<int32> & UGeometryCollection::GetBreadthFirstTransformIndices() const
```

Границы Ctags · строки 915–915

```
915 Возвращает BreadthFirstTransformIndices
```

<a id="sym-1422789"></a>

## UGeometryCollection::GetAutoInstanceTransformRemapIndices

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 917 · function

```
const TArray<int32> & UGeometryCollection::GetAutoInstanceTransformRemapIndices() const
```

Границы Ctags · строки 917–917

```
917 Возвращает AutoInstanceTransformRemapIndices
```

<a id="sym-1422790"></a>

## UGeometryCollection::CanEditChange

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 920 · prototype

```
bool UGeometryCollection::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421793)

<a id="sym-1422791"></a>

## UGeometryCollection::CreateSimulationDataImp

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 925 · prototype

```
void UGeometryCollection::CreateSimulationDataImp(bool bCopyFromDDC)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421740)

<a id="sym-1422792"></a>

## UGeometryCollection::CreateRenderDataImp

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 926 · prototype

```
void UGeometryCollection::CreateRenderDataImp(bool bCopyFromDDC)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421743)

<a id="sym-1422793"></a>

## UGeometryCollection::EnsureSimulationDataIsCooked

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 928 · prototype

```
void UGeometryCollection::EnsureSimulationDataIsCooked(bool bIsTransacting,bool bAllowCopyFromDDC)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421771)

<a id="sym-1422794"></a>

## UGeometryCollection::EnsureRenderDataIsCooked

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 929 · prototype

```
void UGeometryCollection::EnsureRenderDataIsCooked(bool bInitResources)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421772)

<a id="sym-1422795"></a>

## UGeometryCollection::ValidateSizeSpecificDataDefaults

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 937 · prototype

```
void UGeometryCollection::ValidateSizeSpecificDataDefaults()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421702)

Комментарий исходника

```
Used to transfer deprecated properties to the size specific structures during serialization
and to add back the default size specific data when deleted.
```

<a id="sym-1422796"></a>

## UGeometryCollection::UpdateRootIndex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 940 · prototype

```
void UGeometryCollection::UpdateRootIndex()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421704)

Комментарий исходника

```
update cached root index using the current hierarchy setup
```

<a id="sym-1422797"></a>

## UGeometryCollection::FillAutoInstanceMeshesInstancesIfNeeded

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 943 · prototype

```
void UGeometryCollection::FillAutoInstanceMeshesInstancesIfNeeded()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421739)

Комментарий исходника

```
fill instanced mesh instance count from geometry collection data if not done yet
```

<a id="sym-1422798"></a>

## UGeometryCollection::CacheBreadthFirstTransformIndices

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 945 · prototype

```
void UGeometryCollection::CacheBreadthFirstTransformIndices()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421705)

<a id="sym-1422799"></a>

## UGeometryCollection::CacheAutoInstanceTransformRemapIndices

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 946 · prototype

```
void UGeometryCollection::CacheAutoInstanceTransformRemapIndices()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421706)

<a id="sym-1422800"></a>

## UGeometryCollection::GetMassOrDensityInternal

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 1011 · prototype

```
float UGeometryCollection::GetMassOrDensityInternal(bool & bOutIsDensity,bool bCached) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421713)

<a id="sym-1422801"></a>

## UGeometryCollection::MigrateDeprecatedRootProxyData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 1013 · prototype

```
void UGeometryCollection::MigrateDeprecatedRootProxyData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421775)

<a id="sym-1422802"></a>

## UGeometryCollection::MigrateDeprecatedDataflowData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 1014 · prototype

```
void UGeometryCollection::MigrateDeprecatedDataflowData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421776)

<a id="sym-1422803"></a>

## UGeometryCollection::GetAssetRegistryTags

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionObject.h, строка 1016 · prototype

```
void UGeometryCollection::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421794)

<a id="sym-1422804"></a>

## FGeometryCollectionParticlesData::FGeometryCollectionParticlesData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 70 · prototype

```
FGeometryCollectionParticlesData::FGeometryCollectionParticlesData()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421796)

Комментарий исходника

```
Constructor.
```

<a id="sym-1422805"></a>

## FGeometryCollectionParticlesData::SetDataSyncFlag

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 73 · function

```
void FGeometryCollectionParticlesData::SetDataSyncFlag(EGeometryCollectionParticlesData Data) const
```

AST · строки 73–73

```
73 Вызывает BufferedData.GetGameDataForRead().SetDataSyncFlag(Data)
```

<a id="sym-1422806"></a>

## FGeometryCollectionParticlesData::SetAllDataSyncFlag

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 76 · function

```
void FGeometryCollectionParticlesData::SetAllDataSyncFlag() const
```

AST · строки 76–76

```
76 Вызывает BufferedData.GetGameDataForRead().SetAllDataSyncFlag()
```

<a id="sym-1422807"></a>

## FGeometryCollectionParticlesData::HasSyncedData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 79 · function

```
bool FGeometryCollectionParticlesData::HasSyncedData(EGeometryCollectionParticlesData Data) const
```

AST · строки 79–79

```
79 Возвращает BufferedData.GetGameDataForRead().HasSyncedData(Data)
```

<a id="sym-1422808"></a>

## FGeometryCollectionParticlesData::RequestSyncedData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 82 · function

```
bool FGeometryCollectionParticlesData::RequestSyncedData(EGeometryCollectionParticlesData Data) const
```

AST · строки 82–82

```
82 Вызывает SetDataSyncFlag(Data)
82 Возвращает HasSyncedData(Data)
```

<a id="sym-1422809"></a>

## FGeometryCollectionParticlesData::Sync

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 86 · prototype

```
void FGeometryCollectionParticlesData::Sync(Chaos::FPhysicsSolver * Solver,const TManagedArray<FGuid> & RigidBodyIds)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421797)

Комментарий исходника

```
void Sync(const Chaos::FPhysicsSolver* Solver, const TManagedArray<int32>& RigidBodyIds);
```

<a id="sym-1422810"></a>

## FGeometryCollectionParticlesData::GetX

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 88 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetX(int32 Index) const
```

Границы Ctags · строки 88–88

```
88 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::X ))
88 Возвращает BufferedData.GetGameDataForRead().X [Index]
```

<a id="sym-1422811"></a>

## FGeometryCollectionParticlesData::GetR

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 89 · function

```
const Chaos::FRotation3 & FGeometryCollectionParticlesData::GetR(int32 Index) const
```

Границы Ctags · строки 89–89

```
89 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::R ))
89 Возвращает BufferedData.GetGameDataForRead().R [Index]
```

<a id="sym-1422812"></a>

## FGeometryCollectionParticlesData::GetGeometry

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 90 · function

```
const Chaos::FImplicitObject * const & FGeometryCollectionParticlesData::GetGeometry(int32 Index) const
```

Границы Ctags · строки 90–90

```
90 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::Geometry ))
90 Возвращает BufferedData.GetGameDataForRead().Geometry [Index]
```

<a id="sym-1422813"></a>

## FGeometryCollectionParticlesData::GetGeometryType

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 91 · function

```
const Chaos::EImplicitObjectType & FGeometryCollectionParticlesData::GetGeometryType(int32 Index) const
```

Границы Ctags · строки 91–91

```
91 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::GeometryType ))
91 Возвращает BufferedData.GetGameDataForRead().GeometryType [Index]
```

<a id="sym-1422814"></a>

## FGeometryCollectionParticlesData::IsGeometryConvex

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 92 · function

```
const bool & FGeometryCollectionParticlesData::IsGeometryConvex(int32 Index) const
```

Границы Ctags · строки 92–92

```
92 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::GeometryIsConvex ))
92 Возвращает BufferedData.GetGameDataForRead().GeometryIsConvex [Index]
```

<a id="sym-1422815"></a>

## FGeometryCollectionParticlesData::HasGeometryBoundingBoxm

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 93 · function

```
const bool & FGeometryCollectionParticlesData::HasGeometryBoundingBoxm(int32 Index) const
```

Границы Ctags · строки 93–93

```
93 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::GeometryHasBoundingBox))
93 Возвращает BufferedData.GetGameDataForRead().GeometryHasBoundingBox[Index]
```

<a id="sym-1422816"></a>

## FGeometryCollectionParticlesData::GetGeometryBoxMin

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 94 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetGeometryBoxMin(int32 Index) const
```

Границы Ctags · строки 94–94

```
94 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::GeometryBoxMin ))
94 Возвращает BufferedData.GetGameDataForRead().GeometryBoxMin [Index]
```

<a id="sym-1422817"></a>

## FGeometryCollectionParticlesData::GetGeometryBoxMax

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 95 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetGeometryBoxMax(int32 Index) const
```

Границы Ctags · строки 95–95

```
95 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::GeometryBoxMax ))
95 Возвращает BufferedData.GetGameDataForRead().GeometryBoxMax [Index]
```

<a id="sym-1422818"></a>

## FGeometryCollectionParticlesData::GetGeometrySphereCenter

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 96 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetGeometrySphereCenter(int32 Index) const
```

Границы Ctags · строки 96–96

```
96 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::GeometrySphereCenter ))
96 Возвращает BufferedData.GetGameDataForRead().GeometrySphereCenter [Index]
```

<a id="sym-1422819"></a>

## FGeometryCollectionParticlesData::GetGeometrySphereRadius

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 97 · function

```
const Chaos::FReal & FGeometryCollectionParticlesData::GetGeometrySphereRadius(int32 Index) const
```

Границы Ctags · строки 97–97

```
97 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::GeometrySphereRadius ))
97 Возвращает BufferedData.GetGameDataForRead().GeometrySphereRadius [Index]
```

<a id="sym-1422820"></a>

## FGeometryCollectionParticlesData::GetGeometryLevelSetGrid

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 98 · function

```
const Chaos::TUniformGrid<Chaos::FReal,3> & FGeometryCollectionParticlesData::GetGeometryLevelSetGrid(int32 Index) const
```

Границы Ctags · строки 98–98

```
98 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::GeometryLevelSetGrid ))
98 Возвращает BufferedData.GetGameDataForRead().GeometryLevelSetGrid [Index]
```

<a id="sym-1422821"></a>

## FGeometryCollectionParticlesData::GetV

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 99 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetV(int32 Index) const
```

Границы Ctags · строки 99–99

```
99 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::V ))
99 Возвращает BufferedData.GetGameDataForRead().V [Index]
```

<a id="sym-1422822"></a>

## FGeometryCollectionParticlesData::GetW

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 100 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetW(int32 Index) const
```

Границы Ctags · строки 100–100

```
100 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::W ))
100 Возвращает BufferedData.GetGameDataForRead().W [Index]
```

<a id="sym-1422823"></a>

## FGeometryCollectionParticlesData::GetF

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 101 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetF(int32 Index) const
```

Границы Ctags · строки 101–101

```
101 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::F ))
101 Возвращает BufferedData.GetGameDataForRead().F [Index]
```

<a id="sym-1422824"></a>

## FGeometryCollectionParticlesData::GetTorque

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 102 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetTorque(int32 Index) const
```

Границы Ctags · строки 102–102

```
102 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::Torque ))
102 Возвращает BufferedData.GetGameDataForRead().Torque [Index]
```

<a id="sym-1422825"></a>

## FGeometryCollectionParticlesData::GetI

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 103 · function

```
const Chaos::FMatrix33 & FGeometryCollectionParticlesData::GetI(int32 Index) const
```

Границы Ctags · строки 103–103

```
103 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::I ))
103 Возвращает BufferedData.GetGameDataForRead().I [Index]
```

<a id="sym-1422826"></a>

## FGeometryCollectionParticlesData::GetInvI

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 104 · function

```
const Chaos::FMatrix33 & FGeometryCollectionParticlesData::GetInvI(int32 Index) const
```

Границы Ctags · строки 104–104

```
104 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::InvI ))
104 Возвращает BufferedData.GetGameDataForRead().InvI [Index]
```

<a id="sym-1422827"></a>

## FGeometryCollectionParticlesData::GetM

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 105 · function

```
const Chaos::FReal & FGeometryCollectionParticlesData::GetM(int32 Index) const
```

Границы Ctags · строки 105–105

```
105 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::M ))
105 Возвращает BufferedData.GetGameDataForRead().M [Index]
```

<a id="sym-1422828"></a>

## FGeometryCollectionParticlesData::GetInvM

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 106 · function

```
const Chaos::FReal & FGeometryCollectionParticlesData::GetInvM(int32 Index) const
```

Границы Ctags · строки 106–106

```
106 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::InvM ))
106 Возвращает BufferedData.GetGameDataForRead().InvM [Index]
```

<a id="sym-1422829"></a>

## FGeometryCollectionParticlesData::GetCollisionParticlesSize

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 107 · function

```
const int32 & FGeometryCollectionParticlesData::GetCollisionParticlesSize(int32 Index) const
```

Границы Ctags · строки 107–107

```
107 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::CollisionParticlesSize))
107 Возвращает BufferedData.GetGameDataForRead().CollisionParticlesSize[Index]
```

<a id="sym-1422830"></a>

## FGeometryCollectionParticlesData::IsDisabled

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 108 · function

```
const bool & FGeometryCollectionParticlesData::IsDisabled(int32 Index) const
```

Границы Ctags · строки 108–108

```
108 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::Disabled ))
108 Возвращает BufferedData.GetGameDataForRead().Disabled [Index]
```

<a id="sym-1422831"></a>

## FGeometryCollectionParticlesData::IsSleeping

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 109 · function

```
const bool & FGeometryCollectionParticlesData::IsSleeping(int32 Index) const
```

Границы Ctags · строки 109–109

```
109 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::Sleeping ))
109 Возвращает BufferedData.GetGameDataForRead().Sleeping [Index]
```

<a id="sym-1422832"></a>

## FGeometryCollectionParticlesData::GetIsland

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 110 · function

```
const int32 & FGeometryCollectionParticlesData::GetIsland(int32 Index) const
```

Границы Ctags · строки 110–110

```
110 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::Island ))
110 Возвращает BufferedData.GetGameDataForRead().Island [Index]
```

<a id="sym-1422833"></a>

## FGeometryCollectionParticlesData::GetP

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 111 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetP(int32 Index) const
```

Границы Ctags · строки 111–111

```
111 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::P ))
111 Возвращает BufferedData.GetGameDataForRead().P [Index]
```

<a id="sym-1422834"></a>

## FGeometryCollectionParticlesData::GetQ

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 112 · function

```
const Chaos::FRotation3 & FGeometryCollectionParticlesData::GetQ(int32 Index) const
```

Границы Ctags · строки 112–112

```
112 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::Q ))
112 Возвращает BufferedData.GetGameDataForRead().Q [Index]
```

<a id="sym-1422835"></a>

## FGeometryCollectionParticlesData::GetPreV

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 113 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetPreV(int32 Index) const
```

Границы Ctags · строки 113–113

```
113 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::PreV ))
113 Возвращает BufferedData.GetGameDataForRead().PreV [Index]
```

<a id="sym-1422836"></a>

## FGeometryCollectionParticlesData::GetPreW

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 114 · function

```
const Chaos::FVec3 & FGeometryCollectionParticlesData::GetPreW(int32 Index) const
```

Границы Ctags · строки 114–114

```
114 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::PreW ))
114 Возвращает BufferedData.GetGameDataForRead().PreW [Index]
```

<a id="sym-1422837"></a>

## FGeometryCollectionParticlesData::GetConnectivityEdges

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 115 · function

```
const TArray<Chaos::TConnectivityEdge<Chaos::FReal>> & FGeometryCollectionParticlesData::GetConnectivityEdges(int32 Index) const
```

Границы Ctags · строки 115–115

```
115 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::ConnectivityEdges ))
115 Возвращает BufferedData.GetGameDataForRead().ConnectivityEdges [Index]
```

<a id="sym-1422838"></a>

## FGeometryCollectionParticlesData::GetChildToParentMap

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 116 · function

```
const Chaos::FRigidTransform3 & FGeometryCollectionParticlesData::GetChildToParentMap(int32 Index) const
```

Границы Ctags · строки 116–116

```
116 Вызывает check(HasSyncedData(EGeometryCollectionParticlesData::ChildToParentMap ))
116 Возвращает BufferedData.GetGameDataForRead().ChildToParentMap [Index]
```

<a id="sym-1422839"></a>

## FGeometryCollectionParticlesData::ToString

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 119 · function

```
FString FGeometryCollectionParticlesData::ToString(int32 Index,const TCHAR * Separator=TEXT (", ")) const
```

AST · строки 119–119

```
119 Возвращает BufferedData.GetGameDataForRead().ToString(Index, Separator)
```

<a id="sym-1422840"></a>

## FGeometryCollectionParticlesData::FData::SetDataSyncFlag

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 161 · function

```
void FGeometryCollectionParticlesData::FData::SetDataSyncFlag(EGeometryCollectionParticlesData Data) const
```

AST · строки 161–161

```
161 Записывает в RequiredDataFlags[uint32(Data)] значение true
```

<a id="sym-1422841"></a>

## FGeometryCollectionParticlesData::FData::SetAllDataSyncFlag

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 164 · prototype

```
void FGeometryCollectionParticlesData::FData::SetAllDataSyncFlag() const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421799)

Комментарий исходника

```
Set all data type to copy at the next sync.
```

<a id="sym-1422842"></a>

## FGeometryCollectionParticlesData::FData::HasSyncedData

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 167 · function

```
bool FGeometryCollectionParticlesData::FData::HasSyncedData(EGeometryCollectionParticlesData Data) const
```

AST · строки 167–167

```
167 Возвращает SyncedDataFlags[uint32(Data)]
```

<a id="sym-1422843"></a>

## FGeometryCollectionParticlesData::FData::Reset

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 170 · prototype

```
void FGeometryCollectionParticlesData::FData::Reset(EGeometryCollectionParticlesData Data)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421800)

Комментарий исходника

```
Deallocate the array containing the specified particle information.
```

<a id="sym-1422844"></a>

## FGeometryCollectionParticlesData::FData::Copy

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 173 · prototype

```
void FGeometryCollectionParticlesData::FData::Copy(EGeometryCollectionParticlesData Data,const Chaos::FPhysicsSolver * Solver,const TManagedArray<FGuid> & RigidBodyIds)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421801)

Комментарий исходника

```
Copy the specified particle information for the specified range of rigid body id.
```

<a id="sym-1422845"></a>

## FGeometryCollectionParticlesData::FData::ToString

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionParticlesData.h, строка 176 · prototype

```
FString FGeometryCollectionParticlesData::FData::ToString(int32 Index,const TCHAR * Separator) const
```

[Разбор связанной реализации](symbols-1422.md#sym-1421810)

Комментарий исходника

```
Return a string with the entire set of value for the synced data of the specified particle.
```

<a id="sym-1422846"></a>

## AGeometryCollectionRenderLevelSetActor::FindOrCreate

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRenderLevelSetActor.h, строка 64 · prototype

```
AGeometryCollectionRenderLevelSetActor * AGeometryCollectionRenderLevelSetActor::FindOrCreate(UWorld * World)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421866)

Комментарий исходника

```
Find/create the level set renderer singleton actor as required. Return whether the found or created actor.
```

<a id="sym-1422847"></a>

## AGeometryCollectionRenderLevelSetActor::SetLevelSetToRender

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRenderLevelSetActor.h, строка 67 · prototype

```
bool AGeometryCollectionRenderLevelSetActor::SetLevelSetToRender(const Chaos::FLevelSet & LevelSet,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421872)

Комментарий исходника

```
Load a new level set to render
```

<a id="sym-1422848"></a>

## AGeometryCollectionRenderLevelSetActor::SyncLevelSetTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRenderLevelSetActor.h, строка 70 · prototype

```
void AGeometryCollectionRenderLevelSetActor::SyncLevelSetTransform(const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421871)

Комментарий исходника

```
Sync level set transform to the render material
```

<a id="sym-1422849"></a>

## AGeometryCollectionRenderLevelSetActor::BeginPlay

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRenderLevelSetActor.h, строка 73 · prototype

```
void AGeometryCollectionRenderLevelSetActor::BeginPlay()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421868)

Комментарий исходника

```
Some initialization happens in here
```

<a id="sym-1422850"></a>

## AGeometryCollectionRenderLevelSetActor::PostEditChangeProperty

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRenderLevelSetActor.h, строка 77 · prototype

```
void AGeometryCollectionRenderLevelSetActor::PostEditChangeProperty(struct FPropertyChangedEvent & e)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421869)

Комментарий исходника

```
Allowed for live updates to parameters from inside the editor when ejected
```

<a id="sym-1422851"></a>

## AGeometryCollectionRenderLevelSetActor::SetEnabled

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRenderLevelSetActor.h, строка 81 · function

```
void AGeometryCollectionRenderLevelSetActor::SetEnabled(bool enabled)
```

AST · строки 81–85

```
83 Записывает в Enabled значение enabled
84 Записывает в PostProcessComponent->bEnabled значение Enabled
```

<a id="sym-1422852"></a>

## AGeometryCollectionRenderLevelSetActor::SyncMaterialParameters

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRenderLevelSetActor.h, строка 101 · prototype

```
void AGeometryCollectionRenderLevelSetActor::SyncMaterialParameters()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421870)

Комментарий исходника

```
Synchronizes the state of this actor class with the post process render material
```

<a id="sym-1422853"></a>

## UGeometryCollectionRootProxyRenderer::OnRegisterGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 23 · prototype

```
void UGeometryCollectionRootProxyRenderer::OnRegisterGeometryCollection(UGeometryCollectionComponent & InComponent)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421874)

Комментарий исходника

```
~ Begin IGeometryCollectionExternalRenderInterface Interface.
```

<a id="sym-1422854"></a>

## UGeometryCollectionRootProxyRenderer::OnUnregisterGeometryCollection

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 24 · prototype

```
void UGeometryCollectionRootProxyRenderer::OnUnregisterGeometryCollection()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421875)

<a id="sym-1422855"></a>

## UGeometryCollectionRootProxyRenderer::UpdateState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 25 · prototype

```
void UGeometryCollectionRootProxyRenderer::UpdateState(UGeometryCollection const & InGeometryCollection,FTransform const & InComponentTransform,uint32 InStateFlags)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421876)

<a id="sym-1422856"></a>

## UGeometryCollectionRootProxyRenderer::UpdateRootTransform

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 26 · prototype

```
void UGeometryCollectionRootProxyRenderer::UpdateRootTransform(UGeometryCollection const & InGeometryCollection,FTransform const & InRootTransform)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421877)

<a id="sym-1422857"></a>

## UGeometryCollectionRootProxyRenderer::UpdateRootTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 27 · prototype

```
void UGeometryCollectionRootProxyRenderer::UpdateRootTransforms(UGeometryCollection const & InGeometryCollection,FTransform const & InRootTransform,TArrayView<const FTransform3f> InRootLocalTransforms)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421878)

<a id="sym-1422858"></a>

## UGeometryCollectionRootProxyRenderer::UpdateTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 28 · prototype

```
void UGeometryCollectionRootProxyRenderer::UpdateTransforms(UGeometryCollection const & InGeometryCollection,TArrayView<const FTransform3f> InTransforms)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421879)

<a id="sym-1422859"></a>

## UGeometryCollectionRootProxyRenderer::ShouldUseNativeFallback

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 29 · function

```
bool UGeometryCollectionRootProxyRenderer::ShouldUseNativeFallback(uint32 InStateFlags) const
```

AST · строки 29–29

```
29 Возвращает (InStateFlags & EState_Broken) != 0
```

<a id="sym-1422860"></a>

## UGeometryCollectionRootProxyRenderer::CanEverUseNativeFallback

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 30 · function

```
bool UGeometryCollectionRootProxyRenderer::CanEverUseNativeFallback() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-1422861"></a>

## UGeometryCollectionRootProxyRenderer::CreateRootProxyComponents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 38 · prototype

```
void UGeometryCollectionRootProxyRenderer::CreateRootProxyComponents(UGeometryCollectionComponent & InComponent)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421880)

<a id="sym-1422862"></a>

## UGeometryCollectionRootProxyRenderer::UpdateRootProxyTransforms

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 39 · prototype

```
void UGeometryCollectionRootProxyRenderer::UpdateRootProxyTransforms(UGeometryCollection const & InGeometryCollection,FTransform const & InRootTransform,TArrayView<const FTransform3f> InLocalRootTransforms)
```

[Разбор связанной реализации](symbols-1422.md#sym-1421881)

<a id="sym-1422863"></a>

## UGeometryCollectionRootProxyRenderer::ClearRootProxyComponents

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/GeometryCollectionRootProxyRenderer.h, строка 40 · prototype

```
void UGeometryCollectionRootProxyRenderer::ClearRootProxyComponents()
```

[Разбор связанной реализации](symbols-1422.md#sym-1421882)

<a id="sym-1422864"></a>

## FPhysicsAssetSimulationUtil::BuildParams

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/PhysicsAssetSimulation.h, строка 19 · prototype

```
void FPhysicsAssetSimulationUtil::BuildParams(const UObject * Caller,const AActor * OwningActor,const USkeletalMeshComponent * SkelMeshComponent,const UPhysicsAsset * PhysicsAsset,FSkeletalMeshPhysicsProxyParams & OutParams)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422033)

<a id="sym-1422865"></a>

## FPhysicsAssetSimulationUtil::UpdateAnimState

Source/Runtime/Experimental/GeometryCollectionEngine/Public/GeometryCollection/PhysicsAssetSimulation.h, строка 20 · prototype

```
bool FPhysicsAssetSimulationUtil::UpdateAnimState(const UObject * Caller,const AActor * OwningActor,const USkeletalMeshComponent * SkelMeshComponent,const float Dt,FSkeletalMeshPhysicsProxyParams & OutParams)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422034)

<a id="sym-1422866"></a>

## AISMPoolActor::AISMPoolActor

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolActor.cpp, строка 9 · function

```
AISMPoolActor::AISMPoolActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–23

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в ISMPoolComp значение CreateDefaultSubobject<UISMPoolComponent>(TEXT("ISMPoolComp"))
13 Записывает в RootComponent значение ISMPoolComp
15 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
16   Записывает в ISMPoolDebugDrawComp значение CreateDefaultSubobject<UISMPoolDebugDrawComponent>(TEXT("ISMPoolDebug"))
17   Вызывает ISMPoolDebugDrawComp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
18   Вызывает ISMPoolDebugDrawComp->SetCanEverAffectNavigation(false)
19   Записывает в ISMPoolDebugDrawComp->CanCharacterStepUpOn значение ECanBeCharacterBase::ECB_No
20   Вызывает ISMPoolDebugDrawComp->SetGenerateOverlapEvents(false)
21   Вызывает ISMPoolDebugDrawComp->SetupAttachment(ISMPoolComp)
```

<a id="sym-1422867"></a>

## ISMPoolComponent_EnableTicksForPoolManagedComponents

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 13 · function

```
void ISMPoolComponent_EnableTicksForPoolManagedComponents(IConsoleVariable *)
```

AST · строки 13–26

```
16 Объявляет — constexpr EObjectFlags ExclusionFlags = RF_ClassDefaultObject;
17 Объявляет — constexpr EInternalObjectFlags InternalExclusionFlags = EInternalObjectFlags::Garbage;
19 Объявляет — constexpr bool bIncludeDerivedClasses = true;
21 Цикл — for (TObjectIterator<UISMPoolComponent> It(ExclusionFlags, bIncludeDerivedClasses, InternalExclusionFlags); It; ++It)
24   Вызывает It->EnableComponentTickIfPoolManagementEnabled()
```

<a id="sym-1422868"></a>

## FISMPoolMeshInfo::ShadowCopyCustomData

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 74 · function

```
void FISMPoolMeshInfo::ShadowCopyCustomData(int32 InstanceCount,int32 NumCustomDataFloatsPerInstance,TArrayView<const float> CustomDataFloats)
```

AST · строки 74–83

```
76 Вызывает CustomData.SetNum(InstanceCount * NumCustomDataFloatsPerInstance + NumCustomDataFloatsPerInstance)
78 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceCount; ++InstanceIndex)
80   Объявляет — int32 Offset = InstanceIndex * NumCustomDataFloatsPerInstance;
81   Вызывает FMemory::Memcpy(&CustomData[Offset], CustomDataFloats.GetData() + Offset, NumCustomDataFloatsPerInstance * CustomDataFloats.GetTypeSize())
```

<a id="sym-1422869"></a>

## FISMPoolMeshInfo::CustomDataSlice

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 85 · function

```
TArrayView<const float> FISMPoolMeshInfo::CustomDataSlice(int32 InstanceIndex,int32 NumCustomDataFloatsPerInstance)
```

AST · строки 85–89

```
87 Объявляет — TArrayView<const float> DataView = CustomData;
88 Возвращает DataView.Slice(InstanceIndex * NumCustomDataFloatsPerInstance, NumCustomDataFloatsPerInstance)
```

<a id="sym-1422870"></a>

## FISMPoolMeshGroup::AddMesh

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 91 · function

```
FISMPoolMeshGroup::FMeshId FISMPoolMeshGroup::AddMesh(const FISMPoolStaticMeshInstance & MeshInstance,int32 InstanceCount,const FISMPoolMeshInfo & ISMInstanceInfo,TArrayView<const float> CustomDataFloats)
```

AST · строки 91–102

```
93 Объявляет — const FMeshId MeshInfoIndex = MeshInfos.Emplace(ISMInstanceInfo);
95 Если (bAllowPerInstanceRemoval && GShadowCopyCustomData)
97   Объявляет — FISMPoolMeshInfo& MeshInfo = MeshInfos[MeshInfoIndex];
98   Вызывает MeshInfo.ShadowCopyCustomData(InstanceCount, MeshInstance.Desc.NumCustomDataFloats, CustomDataFloats)
101 Возвращает MeshInfoIndex
```

<a id="sym-1422871"></a>

## FISMPoolMeshGroup::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 104 · function

```
bool FISMPoolMeshGroup::BatchUpdateInstancesTransforms(FISMPool & ISMPool,FMeshId MeshId,int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 104–112

```
106 Если (MeshInfos.IsValidIndex(MeshId))
108   Возвращает ISMPool.BatchUpdateInstancesTransforms(MeshInfos[MeshId], StartInstanceIndex, NewInstancesTransforms, bWorldSpace, bMarkRenderStateDirty, bTeleport, bAllowPerInstanceRemoval)
110 Вызывает UE_LOGF(LogChaos, Warning, "UISMPoolComponent : Invalid mesh Id (%d) for this mesh group", MeshId)
111 Возвращает false
```

<a id="sym-1422872"></a>

## FISMPoolMeshGroup::BatchUpdateInstanceCustomData

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 114 · function

```
void FISMPoolMeshGroup::BatchUpdateInstanceCustomData(FISMPool & ISMPool,int32 CustomFloatIndex,float CustomFloatValue)
```

AST · строки 114–120

```
116 Перебор — for (const FISMPoolMeshInfo& MeshInfo : MeshInfos)
118   Вызывает ISMPool.BatchUpdateInstanceCustomData(MeshInfo, CustomFloatIndex, CustomFloatValue)
```

<a id="sym-1422873"></a>

## FISMPoolMeshGroup::RemoveAllMeshes

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 122 · function

```
void FISMPoolMeshGroup::RemoveAllMeshes(FISMPool & ISMPool)
```

AST · строки 122–129

```
124 Перебор — for (const FISMPoolMeshInfo& MeshInfo: MeshInfos)
126   Вызывает ISMPool.RemoveInstancesFromISM(MeshInfo)
128 Вызывает MeshInfos.Empty()
```

<a id="sym-1422874"></a>

## FISMPoolISM::CreateISM

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 131 · function

```
void FISMPoolISM::CreateISM(USceneComponent * InOwningComponent)
```

AST · строки 131–154

```
133 Вызывает check(InOwningComponent)
135 Объявляет — AActor* OwningActor = InOwningComponent->GetOwner();
136 Объявляет — USceneComponent* RootComponent = OwningActor->GetRootComponent();
138 Записывает в ISMComponent значение NewObject<UInstancedStaticMeshComponent>(InOwningComponent, NAME_None, RF_Transient | RF_DuplicateTransient)
140 Вызывает ISMComponent->SetRemoveSwap()
141 Вызывает ISMComponent->SetCanEverAffectNavigation(false)
142 Вызывает ISMComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
143 Вызывает ISMComponent->SetupAttachment(RootComponent)
144 Вызывает ISMComponent->RegisterComponent()
146 Ветка препроцессора — #if WITH_EDITOR
147   Объявляет — UWorld const* World = InOwningComponent->GetWorld();
148   Объявляет — const bool bShowInWorldOutliner = World && World->IsGameWorld();
149   Если (bShowInWorldOutliner)
151     Вызывает OwningActor->AddInstanceComponent(ISMComponent)
```

<a id="sym-1422875"></a>

## FISMPoolISM::InitISM

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 156 · function

```
void FISMPoolISM::InitISM(const FISMPoolStaticMeshInstance & InMeshInstance,bool bKeepAlive,bool bOverrideTransformUpdates)
```

AST · строки 156–256

```
158 Записывает в MeshInstance значение InMeshInstance
159 Вызывает check(ISMComponent != nullptr)
161 Объявляет — UStaticMesh* StaticMesh = MeshInstance.StaticMesh.Get();
163 Вызывает ensureMsgf(StaticMesh != nullptr, TEXT("StaticMesh is not valid."))
165 Ветка препроцессора — #if WITH_EDITOR
166   Объявляет — const FName MeshName = StaticMesh != nullptr ? StaticMesh->GetFName() : NAME_None;
167   Объявляет — const FName ISMName = MakeUniqueObjectName(ISMComponent->GetOwner(), UInstancedStaticMeshComponent::StaticClass(), MeshName);
168   Объявляет — const FString ISMNameString = ISMName.ToString();
169   Вызывает ISMComponent->Rename(*ISMNameString)
172 Записывает в ISMComponent->bUseAttachParentBound значение bOverrideTransformUpdates
173 Вызывает ISMComponent->SetAbsolute(bOverrideTransformUpdates, bOverrideTransformUpdates, bOverrideTransformUpdates)
175 Объявляет — bool bDisallowNanite = false;
177 Вызывает ISMComponent->EmptyOverrideMaterials()
178 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MeshInstance.MaterialsOverrides.Num(); MaterialIndex++)
180   Объявляет — UMaterialInterface* Material = MeshInstance.MaterialsOverrides[MaterialIndex].Get();
182   Вызывает check(Material != nullptr)
183   Вызывает ISMComponent->SetMaterial(MaterialIndex, Material)
186   Обновляет bDisallowNanite операцией |= с Material->GetBlendMode() == BLEND_Translucent
189 Вызывает ISMComponent->SetMobility((MeshInstance.Desc.Flags & FISMPoolComponentDescription::StaticMobility) != 0 ? EComponentMobility::Static : EComponentMobility::Movable)
191 Записывает в ISMComponent->NumCustomDataFloats значение MeshInstance.Desc.NumCustomDataFloats
192 Цикл — for (int32 DataIndex = 0; DataIndex < MeshInstance.CustomPrimitiveData.Num(); DataIndex++)
194   Вызывает ISMComponent->SetDefaultCustomPrimitiveDataFloat(DataIndex, MeshInstance.CustomPrimitiveData[DataIndex])
197 Объявляет — const bool bReverseCulling = (MeshInstance.Desc.Flags & FISMPoolComponentDescription::ReverseCulling) != 0;
200 Объявляет — const FVector Scale = bReverseCulling ? FVector(-1, 1, 1) : FVector(1, 1, 1);
202 Если (bOverrideTransformUpdates)
204   Объявляет — FTransform TempTm = ISMComponent->GetAttachParent() ? ISMComponent->GetAttachParent()->GetComponentToWorld() : FTransform::Identity;
209   Вызывает TempTm.SetScale3D(TempTm.GetScale3D() * Scale)
211   Вызывает ISMComponent->SetComponentToWorld(TempTm)
212   Вызывает ISMComponent->UpdateComponentTransform(EUpdateTransformFlags::None, ETeleportType::None)
213   Вызывает ISMComponent->MarkRenderTransformDirty()
215 Иначе
217   Объявляет — const FTransform NewRelativeTransform(FQuat::Identity, MeshInstance.Desc.Position, Scale);
219   Если (!ISMComponent->GetRelativeTransform().Equals(NewRelativeTransform))
222     Вызывает ISMComponent->SetRelativeTransform(FTransform(FQuat::Identity, MeshInstance.Desc.Position, Scale))
226 Если ((MeshInstance.Desc.Flags & FISMPoolComponentDescription::DistanceCullPrimitive) != 0)
228   Вызывает ISMComponent->SetCachedMaxDrawDistance(MeshInstance.Desc.EndCullDistance)
231 Вызывает ISMComponent->SetCullDistances(MeshInstance.Desc.StartCullDistance, MeshInstance.Desc.EndCullDistance)
232 Вызывает ISMComponent->SetCastShadow((MeshInstance.Desc.Flags & FISMPoolComponentDescription::AffectShadow) != 0)
233 Записывает в ISMComponent->bAffectDynamicIndirectLighting значение (MeshInstance.Desc.Flags & FISMPoolComponentDescription::AffectDynamicIndirectLighting) != 0
234 Записывает в ISMComponent->bAffectDistanceFieldLighting значение (MeshInstance.Desc.Flags & FISMPoolComponentDescription::AffectDistanceFieldLighting) != 0
235 Записывает в ISMComponent->bCastFarShadow значение (MeshInstance.Desc.Flags & FISMPoolComponentDescription::AffectFarShadow) != 0
236 Записывает в ISMComponent->bWorldPositionOffsetWritesVelocity значение (MeshInstance.Desc.Flags & FISMPoolComponentDescription::WorldPositionOffsetWritesVelocity) != 0
237 Записывает в ISMComponent->bEvaluateWorldPositionOffset значение (MeshInstance.Desc.Flags & FISMPoolComponentDescription::EvaluateWorldPositionOffset) != 0
238 Записывает в ISMComponent->bUseGpuLodSelection значение (MeshInstance.Desc.Flags & FISMPoolComponentDescription::GpuLodSelection) != 0
239 Записывает в ISMComponent->bOverrideMinLOD значение MeshInstance.Desc.MinLod > 0
240 Записывает в ISMComponent->MinLOD значение MeshInstance.Desc.MinLod
241 Вызывает ISMComponent->SetLODDistanceScale(MeshInstance.Desc.LodScale)
242 Вызывает ISMComponent->SetUseConservativeBounds(true)
243 Записывает в ISMComponent->bComputeFastLocalBounds значение true
244 Записывает в ISMComponent->bDisallowNanite значение bDisallowNanite
245 Вызывает ISMComponent->SetMeshDrawCommandStatsCategory(MeshInstance.Desc.StatsCategory)
246 Записывает в ISMComponent->ComponentTags значение MeshInstance.Desc.Tags
247 Вызывает ISMComponent->SetRenderCustomDepth(MeshInstance.Desc.Flags & FISMPoolComponentDescription::UsesCustomDepthStencil)
248 Вызывает ISMComponent->SetCustomDepthStencilValue(MeshInstance.Desc.CustomDepthStencilValue)
252 Записывает в ISMComponent->InstancingRandomSeed значение 1
255 Вызывает ISMComponent->SetStaticMesh(StaticMesh)
```

<a id="sym-1422876"></a>

## FISMPoolISM::AddInstanceGroup

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 258 · function

```
FISMPoolInstanceGroups::FInstanceGroupId FISMPoolISM::AddInstanceGroup(int32 InstanceCount,TArrayView<const float> CustomDataFloats)
```

AST · строки 258–293

```
261 Объявляет — const FISMPoolInstanceGroups::FInstanceGroupId InstanceGroupIndex = InstanceGroups.AddGroup(InstanceCount);
262 Объявляет — const FISMPoolInstanceGroups::FInstanceGroupRange& NewInstanceGroup = InstanceGroups.GroupRanges[InstanceGroupIndex];
265 Вызывает InstanceIds.SetNum(InstanceGroups.GetMaxInstanceIndex(), EAllowShrinking::No)
267 Объявляет — FTransform ZeroScaleTransform;
268 Вызывает ZeroScaleTransform.SetIdentityZeroScale()
269 Объявляет — TArray<FTransform> ZeroScaleTransforms;
270 Вызывает ZeroScaleTransforms.Init(ZeroScaleTransform, InstanceCount)
272 Вызывает ISMComponent->PreAllocateInstancesMemory(InstanceCount)
273 Объявляет — TArray<FPrimitiveInstanceId> AddedInstanceIds = ISMComponent->AddInstancesById(ZeroScaleTransforms, true, true);
274 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceCount; ++InstanceIndex)
276   Записывает в InstanceIds[NewInstanceGroup.Start + InstanceIndex] значение AddedInstanceIds[InstanceIndex]
280 Если (CustomDataFloats.Num())
282   Объявляет — const int32 NumCustomDataFloats = ISMComponent->NumCustomDataFloats;
283   Если (ensure(NumCustomDataFloats * InstanceCount == CustomDataFloats.Num()))
285     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceCount; ++InstanceIndex)
287       Вызывает ISMComponent->SetCustomDataById(AddedInstanceIds[InstanceIndex], CustomDataFloats.Slice(InstanceIndex * NumCustomDataFloats, NumCustomDataFloats))
292 Возвращает InstanceGroupIndex
```

<a id="sym-1422877"></a>

## FISMPool::FISMPool

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 295 · function

```
FISMPool::FISMPool()
```

AST · строки 295–299

```
296 Инициализирует — : bCachedKeepAlive(GComponentKeepAlive) , bCachedRecycle(GComponentRecycle)
298 Пустое тело функции.
```

<a id="sym-1422878"></a>

## FISMPool::GetOrAddISM

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 301 · function

```
FISMPool::FISMIndex FISMPool::GetOrAddISM(UISMPoolComponent * OwningComponent,const FISMPoolStaticMeshInstance & MeshInstance,bool & bOutISMCreated)
```

AST · строки 301–334

```
303 Объявляет — FISMIndex* ISMIndexPtr = MeshToISMIndex.Find(MeshInstance);
304 Если (ISMIndexPtr != nullptr)
306   Записывает в bOutISMCreated значение false
307   Возвращает *ISMIndexPtr
311 Объявляет — FISMIndex ISMIndex = INDEX_NONE;
312 Если (FreeListISM.Num())
314   Записывает в ISMIndex значение FreeListISM.Last()
315   Вызывает FreeListISM.RemoveAt(FreeListISM.Num() - 1)
317 Иначе
317   Если (FreeList.Num())
319     Записывает в ISMIndex значение FreeList.Last()
320     Вызывает FreeList.RemoveAt(FreeList.Num() - 1)
321     Вызывает ISMs[ISMIndex].CreateISM(OwningComponent)
323   Иначе
325     Записывает в ISMIndex значение ISMs.AddDefaulted()
326     Вызывает ISMs[ISMIndex].CreateISM(OwningComponent)
329 Вызывает ISMs[ISMIndex].InitISM(MeshInstance, bCachedKeepAlive, bDisableBoundsAndTransformUpdate)
331 Записывает в bOutISMCreated значение true
332 Вызывает MeshToISMIndex.Add(MeshInstance, ISMIndex)
333 Возвращает ISMIndex
```

<a id="sym-1422879"></a>

## FISMPool::AddInstancesToISM

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 336 · function

```
FISMPoolMeshInfo FISMPool::AddInstancesToISM(UISMPoolComponent * OwningComponent,const FISMPoolStaticMeshInstance & MeshInstance,int32 InstanceCount,TArrayView<const float> CustomDataFloats)
```

AST · строки 336–343

```
338 Объявляет — bool bISMCreated = false;
339 Объявляет — FISMPoolMeshInfo Info;
340 Записывает в Info.ISMIndex значение GetOrAddISM(OwningComponent, MeshInstance, bISMCreated)
341 Записывает в Info.InstanceGroupIndex значение ISMs[Info.ISMIndex].AddInstanceGroup(InstanceCount, CustomDataFloats)
342 Возвращает Info
```

<a id="sym-1422880"></a>

## FISMPool::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 345 · function

```
bool FISMPool::BatchUpdateInstancesTransforms(FISMPoolMeshInfo & MeshInfo,int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport,bool bAllowPerInstanceRemoval)
```

AST · строки 345–401

```
347 Если (!ISMs.IsValidIndex(MeshInfo.ISMIndex))
349   Вызывает UE_LOGF(LogChaos, Warning, "UISMPoolComponent : Invalid ISM Id (%d) when updating the transform ", MeshInfo.ISMIndex)
350   Возвращает false
353 Объявляет — FISMPoolISM& ISM = ISMs[MeshInfo.ISMIndex];
354 Объявляет — const FISMPoolInstanceGroups::FInstanceGroupRange& InstanceGroup = ISM.InstanceGroups.GroupRanges[MeshInfo.InstanceGroupIndex];
356 Обновляет bWorldSpace операцией &= с !ISM.ISMComponent->GetComponentTransform().Equals(FTransform::Identity, 0.f)
360 Вызывает ensure(StartInstanceIndex + NewInstancesTransforms.Num() <= InstanceGroup.Count)
361 Объявляет — const int32 NumTransforms = FMath::Min(NewInstancesTransforms.Num(), InstanceGroup.Count - StartInstanceIndex);
366 Цикл — for (int InstanceIndex = StartInstanceIndex; InstanceIndex < StartInstanceIndex + NumTransforms; ++InstanceIndex)
368   Объявляет — FPrimitiveInstanceId InstanceId = ISM.InstanceIds[InstanceGroup.Start + InstanceIndex];
369   Объявляет — FTransform const& Transform = NewInstancesTransforms[InstanceIndex];
371   Если (bAllowPerInstanceRemoval)
373     Если (Transform.GetScale3D().IsZero() && InstanceId.IsValid())
376       Вызывает ISM.ISMComponent->RemoveInstanceById(InstanceId)
377       Записывает в ISM.InstanceIds[InstanceGroup.Start + InstanceIndex] значение FPrimitiveInstanceId()
378       Переходит к следующей итерации — continue;
380     Иначе
380       Если (!Transform.GetScale3D().IsZero() && !InstanceId.IsValid())
383         Объявляет — FPrimitiveInstanceId Id = ISM.ISMComponent->AddInstanceById(Transform, bWorldSpace);
384         Записывает в ISM.InstanceIds[InstanceGroup.Start + InstanceIndex] значение Id
386         Если (MeshInfo.CustomData.Num())
388           Вызывает ISM.ISMComponent->SetCustomDataById(Id, MeshInfo.CustomDataSlice(InstanceIndex, ISM.ISMComponent->NumCustomDataFloats))
390         Переходит к следующей итерации — continue;
394   Если (InstanceId.IsValid())
396     Вызывает ISM.ISMComponent->UpdateInstanceTransformById(InstanceId, Transform, bWorldSpace, bTeleport)
400 Возвращает true
```

<a id="sym-1422881"></a>

## FISMPool::BatchUpdateInstanceCustomData

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 403 · function

```
void FISMPool::BatchUpdateInstanceCustomData(FISMPoolMeshInfo const & MeshInfo,int32 CustomFloatIndex,float CustomFloatValue)
```

AST · строки 403–425

```
405 Если (!ISMs.IsValidIndex(MeshInfo.ISMIndex))
407   Завершает вызов без значения
410 Объявляет — FISMPoolISM& ISM = ISMs[MeshInfo.ISMIndex];
411 Если (!ensure(CustomFloatIndex < ISM.MeshInstance.Desc.NumCustomDataFloats))
413   Завершает вызов без значения
416 Объявляет — const FISMPoolInstanceGroups::FInstanceGroupRange& InstanceGroup = ISM.InstanceGroups.GroupRanges[MeshInfo.InstanceGroupIndex];
417 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceGroup.Count; ++InstanceIndex)
419   Объявляет — const FPrimitiveInstanceId InstanceId = ISM.InstanceIds[InstanceGroup.Start + InstanceIndex];
420   Если (InstanceId.IsValid())
422     Вызывает ISM.ISMComponent->SetCustomDataValueById(InstanceId, CustomFloatIndex, CustomFloatValue)
```

<a id="sym-1422882"></a>

## FISMPool::RemoveInstancesFromISM

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 427 · function

```
void FISMPool::RemoveInstancesFromISM(const FISMPoolMeshInfo & MeshInfo)
```

AST · строки 427–469

```
429 Если (ISMs.IsValidIndex(MeshInfo.ISMIndex))
431   Объявляет — FISMPoolISM& ISM = ISMs[MeshInfo.ISMIndex];
432   Объявляет — const FISMPoolInstanceGroups::FInstanceGroupRange& InstanceGroup = ISM.InstanceGroups.GroupRanges[MeshInfo.InstanceGroupIndex];
434   Цикл — for (int32 Index = 0; Index < InstanceGroup.Count; ++Index)
436     Объявляет — FPrimitiveInstanceId InstanceId = ISM.InstanceIds[InstanceGroup.Start + Index];
437     Если (InstanceId.IsValid())
440       Вызывает ISM.ISMComponent->RemoveInstanceById(InstanceId)
444   Ветка препроцессора — #if DO_CHECK
446     Цикл — for (int32 Index = 0; Index < InstanceGroup.Count; ++Index)
448       Записывает в ISM.InstanceIds[InstanceGroup.Start + Index] значение FPrimitiveInstanceId()
451   Вызывает ISM.InstanceGroups.RemoveGroup(MeshInfo.InstanceGroupIndex)
453   Если (ISM.InstanceGroups.IsEmpty())
455     Вызывает ensure(ISM.ISMComponent->PerInstanceSMData.Num() == 0)
458     Вызывает ISM.InstanceGroups.Reset()
459     Вызывает ISM.InstanceIds.Reset()
461     Вызывает RemoveISM(MeshInfo.ISMIndex, bCachedKeepAlive, bCachedRecycle)
463     Если (!bCachedKeepAlive)
465       Вызывает MeshToISMIndex.Remove(ISM.MeshInstance)
```

<a id="sym-1422883"></a>

## FISMPool::RemoveISM

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 471 · function

```
void FISMPool::RemoveISM(FISMIndex ISMIndex,bool bKeepAlive,bool bRecycle)
```

AST · строки 471–503

```
473 Объявляет — FISMPoolISM& ISM = ISMs[ISMIndex];
474 Вызывает ensure(ISM.InstanceGroups.IsEmpty())
475 Вызывает ensure(ISM.InstanceIds.IsEmpty())
477 Если (bKeepAlive)
481 Иначе
481   Если (bRecycle)
484     Ветка препроцессора — #if WITH_EDITOR
485       Вызывает ISM.ISMComponent->Rename(nullptr)
488     Если (GISMPoolClearComponentMeshOnRecycle)
490       Вызывает check(ISM.ISMComponent)
491       Вызывает ISM.ISMComponent->SetStaticMesh(nullptr)
493     Вызывает FreeListISM.Add(ISMIndex)
495   Иначе
498     Вызывает ISM.ISMComponent->DestroyComponent()
499     Записывает в ISM.ISMComponent значение nullptr
501     Вызывает FreeList.Add(ISMIndex)
```

<a id="sym-1422884"></a>

## FISMPool::Clear

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 505 · function

```
void FISMPool::Clear()
```

AST · строки 505–522

```
507 Вызывает MeshToISMIndex.Reset()
508 Вызывает PrellocationQueue.Reset()
509 Вызывает FreeList.Reset()
510 Вызывает FreeListISM.Reset()
511 Если (ISMs.Num() > 0)
513   Если (AActor* OwningActor = ISMs[0].ISMComponent->GetOwner())
515     Перебор — for(FISMPoolISM& ISM : ISMs)
517       Вызывает ISM.ISMComponent->DestroyComponent()
520   Вызывает ISMs.Reset()
```

<a id="sym-1422885"></a>

## FISMPool::RequestPreallocateMeshInstance

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 524 · function

```
void FISMPool::RequestPreallocateMeshInstance(const FISMPoolStaticMeshInstance & MeshInstance)
```

AST · строки 524–535

```
527 Если (bCachedKeepAlive)
529   Объявляет — uint32 KeyHash = GetTypeHash(MeshInstance);
530   Если (MeshToISMIndex.FindByHash(KeyHash, MeshInstance) == nullptr)
532     Вызывает PrellocationQueue.AddByHash(KeyHash, MeshInstance)
```

<a id="sym-1422886"></a>

## AreWeakPointersValid

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 537 · function

```
bool AreWeakPointersValid(FISMPoolStaticMeshInstance & InMeshInstance)
```

AST · строки 537–553

```
539 Если (!InMeshInstance.StaticMesh.IsValid())
541   Возвращает false
544 Перебор — for (TWeakObjectPtr<UMaterialInterface> Material : InMeshInstance.MaterialsOverrides)
546   Если (!Material.IsValid())
548     Возвращает false
552 Возвращает true
```

<a id="sym-1422887"></a>

## FISMPool::ProcessPreallocationRequests

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 555 · function

```
void FISMPool::ProcessPreallocationRequests(UISMPoolComponent * OwningComponent,int32 MaxPreallocations)
```

AST · строки 555–578

```
557 Объявляет — int32 NumAdded = 0;
558 Цикл — for (TSet<FISMPoolStaticMeshInstance>::TIterator It(PrellocationQueue); It; ++It)
560   Объявляет — bool bISMCreated = false;
563   Если (AreWeakPointersValid(*It))
565     Вызывает GetOrAddISM(OwningComponent, *It, bISMCreated)
568   Вызывает It.RemoveCurrent()
570   Если (bISMCreated)
572     Если (++NumAdded >= MaxPreallocations)
574       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1422888"></a>

## FISMPool::UpdateAbsoluteTransforms

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 580 · function

```
void FISMPool::UpdateAbsoluteTransforms(const FTransform & BaseTransform,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 580–609

```
582 Перебор — for(const FISMPoolISM& GcIsm : ISMs)
584   Объявляет — const bool bReverseCulling = (GcIsm.MeshInstance.Desc.Flags & FISMPoolComponentDescription::ReverseCulling) != 0;
585   Вызывает check(GcIsm.MeshInstance.Desc.Position == FVector::ZeroVector)
587   Если (UInstancedStaticMeshComponent* Ism = GcIsm.ISMComponent)
589     Если (bReverseCulling)
593       Объявляет — FVector BaseScale = BaseTransform.GetScale3D();
594       Записывает в BaseScale.X значение -BaseScale.X
595       Объявляет — FTransform Flipped = BaseTransform;
596       Вызывает Flipped.SetScale3D(BaseScale)
598       Вызывает Ism->SetComponentToWorld(Flipped)
600     Иначе
602       Вызывает Ism->SetComponentToWorld(BaseTransform)
605     Вызывает Ism->UpdateComponentTransform(UpdateTransformFlags | EUpdateTransformFlags::SkipPhysicsUpdate, Teleport)
606     Вызывает Ism->MarkRenderTransformDirty()
```

<a id="sym-1422889"></a>

## FISMPool::RequiresTick

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 611 · function

```
bool FISMPool::RequiresTick() const
```

AST · строки 611–614

```
613 Возвращает !PrellocationQueue.IsEmpty() || (FreeListISM.Num() > GComponentFreeListTargetSize)
```

<a id="sym-1422890"></a>

## FISMPool::Tick

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 616 · function

```
void FISMPool::Tick(UISMPoolComponent * OwningComponent)
```

AST · строки 616–662

```
619 Объявляет — const bool bRemovedKeepAlive = bCachedKeepAlive && !GComponentKeepAlive;
620 Объявляет — const bool bRemovedReycle = bCachedRecycle && !GComponentRecycle;
621 Записывает в bCachedKeepAlive значение GComponentKeepAlive
622 Записывает в bCachedRecycle значение GComponentRecycle
625 Если (bRemovedKeepAlive)
627   Цикл — for (int32 ISMIndex = 0; ISMIndex < ISMs.Num(); ++ISMIndex)
629     Объявляет — FISMPoolISM& ISM = ISMs[ISMIndex];
630     Если (ISM.ISMComponent && ISM.InstanceGroups.IsEmpty())
633       Вызывает RemoveISM(ISMIndex, false, bCachedRecycle)
634       Вызывает MeshToISMIndex.Remove(ISM.MeshInstance)
640 Если (!bCachedKeepAlive)
642   Вызывает PrellocationQueue.Reset()
644 Иначе
644   Если (!PrellocationQueue.IsEmpty())
647     Объявляет — const int32 PreallocateCountPerTick = 2;
648     Вызывает ProcessPreallocationRequests(OwningComponent, PreallocateCountPerTick)
651 Если (FreeListISM.Num() > 0)
654   Объявляет — const int32 RemoveCountPerTick = 1;
655   Объявляет — const int32 FreeListTargetSize = bRemovedReycle ? 0 : FMath::Max(FMath::Max(FreeListISM.Num() - RemoveCountPerTick, GComponentFreeListTargetSize), 0);
656   Цикл с условием — while (FreeListISM.Num() > FreeListTargetSize)
658     Объявляет — const int32 ISMIndex = FreeListISM.Pop(EAllowShrinking::No);
659     Вызывает RemoveISM(ISMIndex, false, false)
```

<a id="sym-1422891"></a>

## UISMPoolComponent::UISMPoolComponent

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 665 · function

```
UISMPoolComponent::UISMPoolComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 665–672

```
666 Инициализирует — : NextMeshGroupId(0)
668 Записывает в PrimaryComponentTick.bCanEverTick значение true
669 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
670 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
671 Записывает в PrimaryComponentTick.TickInterval значение 0.25f
```

<a id="sym-1422892"></a>

## UISMPoolComponent::TickComponent

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 674 · function

```
void UISMPoolComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 674–679

```
676 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
677 Вызывает Pool.Tick(this)
678 Вызывает SetComponentTickEnabled(Pool.RequiresTick())
```

<a id="sym-1422893"></a>

## UISMPoolComponent::CreateMeshGroup

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 681 · function

```
UISMPoolComponent::FMeshGroupId UISMPoolComponent::CreateMeshGroup(bool bAllowPerInstanceRemoval)
```

AST · строки 681–687

```
683 Объявляет — FISMPoolMeshGroup Group;
684 Записывает в Group.bAllowPerInstanceRemoval значение bAllowPerInstanceRemoval
685 Вызывает MeshGroups.Add(NextMeshGroupId, Group)
686 Возвращает NextMeshGroupId++
```

<a id="sym-1422894"></a>

## UISMPoolComponent::DestroyMeshGroup

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 689 · function

```
void UISMPoolComponent::DestroyMeshGroup(FMeshGroupId MeshGroupId)
```

AST · строки 689–696

```
691 Если (FISMPoolMeshGroup* MeshGroup = MeshGroups.Find(MeshGroupId))
693   Вызывает MeshGroup->RemoveAllMeshes(Pool)
694   Вызывает MeshGroups.Remove(MeshGroupId)
```

<a id="sym-1422895"></a>

## UISMPoolComponent::AddMeshToGroup

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 698 · function

```
UISMPoolComponent::FMeshId UISMPoolComponent::AddMeshToGroup(FMeshGroupId MeshGroupId,const FISMPoolStaticMeshInstance & MeshInstance,int32 InstanceCount,TArrayView<const float> CustomDataFloats)
```

AST · строки 698–707

```
700 Если (FISMPoolMeshGroup* MeshGroup = MeshGroups.Find(MeshGroupId))
702   Объявляет — const FISMPoolMeshInfo ISMInstanceInfo = Pool.AddInstancesToISM(this, MeshInstance, InstanceCount, CustomDataFloats);
703   Возвращает MeshGroup->AddMesh(MeshInstance, InstanceCount, ISMInstanceInfo, CustomDataFloats)
705 Вызывает UE_LOGF(LogChaos, Warning, "UISMPoolComponent : Trying to add a mesh to a mesh group (%d) that does not exists", MeshGroupId)
706 Возвращает INDEX_NONE
```

<a id="sym-1422896"></a>

## UISMPoolComponent::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 709 · function

```
bool UISMPoolComponent::BatchUpdateInstancesTransforms(FMeshGroupId MeshGroupId,FMeshId MeshId,int32 StartInstanceIndex,const TArray<FTransform> & NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 709–712

```
711 Возвращает BatchUpdateInstancesTransforms(MeshGroupId, MeshId, StartInstanceIndex, MakeArrayView(NewInstancesTransforms), bWorldSpace, bMarkRenderStateDirty, bTeleport)
```

<a id="sym-1422897"></a>

## UISMPoolComponent::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 714 · function

```
bool UISMPoolComponent::BatchUpdateInstancesTransforms(FMeshGroupId MeshGroupId,FMeshId MeshId,int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 714–722

```
716 Если (FISMPoolMeshGroup* MeshGroup = MeshGroups.Find(MeshGroupId))
718   Возвращает MeshGroup->BatchUpdateInstancesTransforms(Pool, MeshId, StartInstanceIndex, NewInstancesTransforms, bWorldSpace, bMarkRenderStateDirty, bTeleport)
720 Вызывает UE_LOGF(LogChaos, Warning, "%ls's ISMPoolComponent is trying to update instance with mesh group (%d) that not exists", GetOwner() ? *GetOwner()->GetName() : TEXT(""), MeshGroupId)
721 Возвращает false
```

<a id="sym-1422898"></a>

## UISMPoolComponent::BatchUpdateInstanceCustomData

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 724 · function

```
bool UISMPoolComponent::BatchUpdateInstanceCustomData(FMeshGroupId MeshGroupId,int32 CustomFloatIndex,float CustomFloatValue)
```

AST · строки 724–733

```
726 Если (FISMPoolMeshGroup* MeshGroup = MeshGroups.Find(MeshGroupId))
728   Вызывает MeshGroup->BatchUpdateInstanceCustomData(Pool, CustomFloatIndex, CustomFloatValue)
729   Возвращает true
731 Вызывает UE_LOGF(LogChaos, Warning, "%ls's ISMPoolComponent is trying to update instance with mesh group (%d) that not exists", GetOwner() ? *GetOwner()->GetName() : TEXT(""), MeshGroupId)
732 Возвращает false
```

<a id="sym-1422899"></a>

## UISMPoolComponent::PreallocateMeshInstance

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 735 · function

```
void UISMPoolComponent::PreallocateMeshInstance(const FISMPoolStaticMeshInstance & MeshInstance)
```

AST · строки 735–739

```
737 Вызывает Pool.RequestPreallocateMeshInstance(MeshInstance)
738 Вызывает SetComponentTickEnabled(Pool.RequiresTick())
```

<a id="sym-1422900"></a>

## UISMPoolComponent::SetTickablePoolManagement

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 741 · function

```
void UISMPoolComponent::SetTickablePoolManagement(bool bEnablePoolManagement)
```

AST · строки 741–753

```
743 Записывает в bIsPoolManagementEnabled значение bEnablePoolManagement
744 Если (!bEnablePoolManagement)
748   Записывает в Pool.bCachedKeepAlive значение false
749   Записывает в Pool.bCachedRecycle значение false
752 Вызывает PrimaryComponentTick.SetTickFunctionEnable(bEnablePoolManagement)
```

<a id="sym-1422901"></a>

## UISMPoolComponent::EnableComponentTickIfPoolManagementEnabled

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 755 · function

```
void UISMPoolComponent::EnableComponentTickIfPoolManagementEnabled()
```

AST · строки 755–761

```
757 Если (bIsPoolManagementEnabled)
759   Вызывает SetComponentTickEnabled(true)
```

<a id="sym-1422902"></a>

## UISMPoolComponent::SetOverrideTransformUpdates

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 763 · function

```
void UISMPoolComponent::SetOverrideTransformUpdates(bool bOverrideUpdates)
```

Выполняет присваивание Pool.bDisableBoundsAndTransformUpdate из bOverrideUpdates. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 763–766

```
765 Записывает в Pool.bDisableBoundsAndTransformUpdate значение bOverrideUpdates
```

<a id="sym-1422903"></a>

## UISMPoolComponent::UpdateAbsoluteTransforms

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 768 · function

```
void UISMPoolComponent::UpdateAbsoluteTransforms(const FTransform & BaseTransform,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

Передаёт управление Pool.UpdateAbsoluteTransforms с аргументами BaseTransform, UpdateTransformFlags, Teleport. Сам вызов записан как отдельная инструкция.

AST · строки 768–771

```
770 Вызывает Pool.UpdateAbsoluteTransforms(BaseTransform, UpdateTransformFlags, Teleport)
```

<a id="sym-1422904"></a>

## UISMPoolComponent::GetResourceSizeEx

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolComponent.cpp, строка 773 · function

```
void UISMPoolComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 773–792

```
775 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
777 Объявляет — int32 SizeBytes = MeshGroups.GetAllocatedSize() + Pool.MeshToISMIndex.GetAllocatedSize() + Pool.ISMs.GetAllocatedSize() + Pool.FreeList.GetAllocatedSize() + Pool.FreeListISM.GetAllocatedSize();
784 Перебор — for (FISMPoolISM ISM : Pool.ISMs)
786   Обновляет SizeBytes операцией += с ISM.InstanceIds.GetAllocatedSize() + ISM.InstanceGroups.GroupRanges.GetAllocatedSize() + ISM.InstanceGroups.FreeList.GetAllocatedSize()
791 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(SizeBytes)
```

<a id="sym-1422905"></a>

## UISMPoolSubSystem::UISMPoolSubSystem

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolSubSystem.cpp, строка 12 · function

```
UISMPoolSubSystem::UISMPoolSubSystem()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1422906"></a>

## UISMPoolSubSystem::Initialize

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolSubSystem.cpp, строка 16 · function

```
void UISMPoolSubSystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 16–20

```
18 Вызывает Super::Initialize(Collection)
19 Вызывает Collection.InitializeDependency<UISMPoolSubSystem>()
```

<a id="sym-1422907"></a>

## UISMPoolSubSystem::Deinitialize

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolSubSystem.cpp, строка 22 · function

```
void UISMPoolSubSystem::Deinitialize()
```

AST · строки 22–26

```
24 Вызывает PerLevelISMPoolActors.Reset()
25 Вызывает Super::Deinitialize()
```

<a id="sym-1422908"></a>

## UISMPoolSubSystem::FindISMPoolActor

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolSubSystem.cpp, строка 28 · function

```
AISMPoolActor * UISMPoolSubSystem::FindISMPoolActor(ULevel * Level)
```

AST · строки 28–54

```
30 Объявляет — AISMPoolActor* ISMPoolActor = nullptr;
33 Объявляет — TObjectPtr<AISMPoolActor>* ISMPoolActorInLevel = PerLevelISMPoolActors.Find(Level);
34 Если (ISMPoolActorInLevel)
36   Записывает в ISMPoolActor значение ISMPoolActorInLevel->Get()
38 Иначе
41   Объявляет — FActorSpawnParameters Params;
42   Записывает в Params.ObjectFlags значение EObjectFlags::RF_DuplicateTransient | EObjectFlags::RF_Transient
43   Записывает в Params.OverrideLevel значение Level
44   Записывает в ISMPoolActor значение GetWorld()->SpawnActor<AISMPoolActor>(Params)
46   Если (ISMPoolActor)
48     Вызывает PerLevelISMPoolActors.Add(Level, ISMPoolActor)
50     Вызывает ISMPoolActor->OnEndPlay.AddDynamic(this, &UISMPoolSubSystem::OnActorEndPlay)
53 Возвращает ISMPoolActor
```

<a id="sym-1422909"></a>

## UISMPoolSubSystem::OnActorEndPlay

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolSubSystem.cpp, строка 56 · function

```
void UISMPoolSubSystem::OnActorEndPlay(AActor * InSource,EEndPlayReason::Type Reason)
```

AST · строки 56–62

```
58 Если (ULevel* ActorLevel = InSource->GetLevel())
60   Вызывает PerLevelISMPoolActors.Remove(ActorLevel)
```

<a id="sym-1422910"></a>

## UISMPoolSubSystem::GetISMPoolActors

Source/Runtime/Experimental/ISMPool/Private/ISMPool/ISMPoolSubSystem.cpp, строка 64 · function

```
void UISMPoolSubSystem::GetISMPoolActors(TArray<AISMPoolActor * > & OutActors) const
```

AST · строки 64–73

```
66 Перебор — for (const auto& MapEntry : PerLevelISMPoolActors)
68   Если (MapEntry.Value != nullptr)
70     Вызывает OutActors.Add(MapEntry.Value)
```

<a id="sym-1422911"></a>

## AISMPoolActor::GetISMPoolComp

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolActor.h, строка 25 · function

```
UISMPoolComponent * AISMPoolActor::GetISMPoolComp() const
```

AST · строки 25–25

```
25 Возвращает ISMPoolComp
```

<a id="sym-1422912"></a>

## FISMPoolInstanceGroups::FInstanceGroupRange::FInstanceGroupRange

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 29 · function

```
FISMPoolInstanceGroups::FInstanceGroupRange::FInstanceGroupRange(int32 InStart,int32 InCount)
```

AST · строки 29–33

```
30 Инициализирует — : Start(InStart) , Count(InCount)
32 Пустое тело функции.
```

<a id="sym-1422913"></a>

## FISMPoolInstanceGroups::Reset

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 40 · function

```
void FISMPoolInstanceGroups::Reset()
```

AST · строки 40–46

```
42 Записывает в TotalInstanceCount значение 0
43 Записывает в TotalFreeInstanceCount значение 0
44 Вызывает GroupRanges.Empty()
45 Вызывает FreeList.Empty()
```

<a id="sym-1422914"></a>

## FISMPoolInstanceGroups::IsEmpty

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 49 · function

```
bool FISMPoolInstanceGroups::IsEmpty() const
```

AST · строки 49–52

```
51 Возвращает GroupRanges.Num() == FreeList.Num()
```

<a id="sym-1422915"></a>

## FISMPoolInstanceGroups::GetMaxInstanceIndex

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 55 · function

```
int32 FISMPoolInstanceGroups::GetMaxInstanceIndex() const
```

AST · строки 55–58

```
57 Возвращает TotalInstanceCount
```

<a id="sym-1422916"></a>

## FISMPoolInstanceGroups::AddGroup

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 61 · function

```
FInstanceGroupId FISMPoolInstanceGroups::AddGroup(int32 Count)
```

AST · строки 61–81

```
64 Цикл — for (int32 Index = 0; Index < FreeList.Num(); ++Index)
66   Объявляет — const FInstanceGroupId GroupId = FreeList[Index];
68   Если (Count == GroupRanges[GroupId].Count)
70     Обновляет TotalFreeInstanceCount операцией -= с Count
71     Вызывает FreeList.RemoveAtSwap(Index, EAllowShrinking::No)
72     Возвращает GroupId
77 Объявляет — const int32 StartIndex = TotalInstanceCount;
78 Обновляет TotalInstanceCount операцией += с Count
79 Объявляет — const FInstanceGroupId GroupId = GroupRanges.Add(FInstanceGroupRange(StartIndex, Count));
80 Возвращает GroupId
```

<a id="sym-1422917"></a>

## FISMPoolInstanceGroups::RemoveGroup

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 84 · function

```
void FISMPoolInstanceGroups::RemoveGroup(FInstanceGroupId GroupId)
```

AST · строки 84–90

```
88 Обновляет TotalFreeInstanceCount операцией += с GroupRanges[GroupId].Count
89 Вызывает FreeList.Add(GroupId)
```

<a id="sym-1422918"></a>

## FISMPoolComponentDescription::operator ==

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 131 · function

```
bool FISMPoolComponentDescription::operator ==(const FISMPoolComponentDescription & Other) const
```

AST · строки 131–144

```
133 Возвращает Flags == Other.Flags && NumCustomDataFloats == Other.NumCustomDataFloats && Position == Other.Position && StartCullDistance == Other.StartCullDistance && EndCullDistance == Other.EndCullDistance && MinLod == Other.MinLod && CustomDepthStencilValue == Other.CustomDepthStencilValue && LodScale == Other.LodScale && Tags == Other.Tags && GroupHash == Other.GroupHash && StatsCategory == Other.StatsCategory
```

<a id="sym-1422919"></a>

## GetTypeHash

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 147 · function

```
uint32 GetTypeHash(const FISMPoolComponentDescription & Desc)
```

AST · строки 147–159

```
149 Объявляет — uint32 Hash = HashCombineFast(GetTypeHash(Desc.Flags), GetTypeHash(Desc.NumCustomDataFloats));
150 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.Position))
151 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.StartCullDistance))
152 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.EndCullDistance))
153 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.MinLod))
154 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.CustomDepthStencilValue))
155 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.LodScale))
156 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Desc.GroupHash))
157 Записывает в Hash значение HashCombineFast(Hash, GetArrayHash(Desc.Tags.GetData(), Desc.Tags.Num()))
158 Возвращает HashCombineFast(Hash, GetTypeHash(Desc.StatsCategory))
```

<a id="sym-1422920"></a>

## FISMPoolStaticMeshInstance::operator ==

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 172 · function

```
bool FISMPoolStaticMeshInstance::operator ==(const FISMPoolStaticMeshInstance & Other) const
```

AST · строки 172–206

```
174 Если (!(Desc == Other.Desc))
176   Возвращает false
178 Если (!StaticMesh.HasSameIndexAndSerialNumber(Other.StaticMesh))
180   Возвращает false
182 Если (MaterialsOverrides.Num() != Other.MaterialsOverrides.Num())
184   Возвращает false
186 Цикл — for (int32 MatIndex = 0; MatIndex < MaterialsOverrides.Num(); MatIndex++)
188   Если (!MaterialsOverrides[MatIndex].HasSameIndexAndSerialNumber(Other.MaterialsOverrides[MatIndex]))
190     Возвращает false
193 Если (CustomPrimitiveData.Num() != Other.CustomPrimitiveData.Num())
195   Возвращает false
197 Цикл — for (int32 DataIndex = 0; DataIndex < CustomPrimitiveData.Num(); DataIndex++)
199   Если (CustomPrimitiveData[DataIndex] != Other.CustomPrimitiveData[DataIndex])
201     Возвращает false
205 Возвращает true
```

<a id="sym-1422921"></a>

## GetTypeHash

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 209 · function

```
uint32 GetTypeHash(const FISMPoolStaticMeshInstance & MeshInstance)
```

AST · строки 209–223

```
211 Объявляет — uint32 CombinedHash = GetTypeHash(MeshInstance.StaticMesh);
212 Записывает в CombinedHash значение HashCombineFast(CombinedHash, GetTypeHash(MeshInstance.MaterialsOverrides.Num()))
213 Перебор — for (const TWeakObjectPtr<UMaterialInterface> Material: MeshInstance.MaterialsOverrides)
215   Записывает в CombinedHash значение HashCombineFast(CombinedHash, GetTypeHash(Material))
217 Перебор — for (const float CustomFloat : MeshInstance.CustomPrimitiveData)
219   Записывает в CombinedHash значение HashCombineFast(CombinedHash, GetTypeHash(CustomFloat))
221 Записывает в CombinedHash значение HashCombineFast(CombinedHash, GetTypeHash(MeshInstance.Desc))
222 Возвращает CombinedHash
```

<a id="sym-1422922"></a>

## FISMPoolMeshInfo::CustomDataSlice

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 232 · prototype

```
TArrayView<const float> FISMPoolMeshInfo::CustomDataSlice(int32 InstanceIndex,int32 NumCustomDataFloatsPerInstance)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422869)

<a id="sym-1422923"></a>

## FISMPoolMeshInfo::ShadowCopyCustomData

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 233 · prototype

```
void FISMPoolMeshInfo::ShadowCopyCustomData(int32 InstanceCount,int32 NumCustomDataFloatsPerInstance,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422868)

<a id="sym-1422924"></a>

## FISMPoolMeshGroup::AddMesh

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 247 · prototype

```
FMeshId FISMPoolMeshGroup::AddMesh(const FISMPoolStaticMeshInstance & MeshInstance,int32 InstanceCount,const FISMPoolMeshInfo & ISMInstanceInfo,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422870)

Комментарий исходника

```
Adds a new mesh with instance count. We expect to only add a unique mesh instance once to each group. Returns a ID that can be used to update the instances.
```

<a id="sym-1422925"></a>

## FISMPoolMeshGroup::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 249 · prototype

```
bool FISMPoolMeshGroup::BatchUpdateInstancesTransforms(FISMPool & ISMPool,FMeshId MeshId,int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422871)

Комментарий исходника

```
Update instance transforms for a group of instances.
```

<a id="sym-1422926"></a>

## FISMPoolMeshGroup::BatchUpdateInstanceCustomData

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 250 · prototype

```
void FISMPoolMeshGroup::BatchUpdateInstanceCustomData(FISMPool & ISMPool,int32 CustomFloatIndex,float CustomFloatValue)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422872)

<a id="sym-1422927"></a>

## FISMPoolMeshGroup::RemoveAllMeshes

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 253 · prototype

```
void FISMPoolMeshGroup::RemoveAllMeshes(FISMPool & ISMPool)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422873)

Комментарий исходника

```
Remove all of our managed meshes and associated instances.
```

<a id="sym-1422928"></a>

## FISMPoolISM::CreateISM

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 266 · prototype

```
void FISMPoolISM::CreateISM(USceneComponent * InOwningComponent)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422874)

Комментарий исходника

```
Create the ISMComponent according to settings on the mesh instance.
```

<a id="sym-1422929"></a>

## FISMPoolISM::InitISM

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 268 · prototype

```
void FISMPoolISM::InitISM(const FISMPoolStaticMeshInstance & InMeshInstance,bool bKeepAlive,bool bOverrideTransformUpdates=false)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422875)

Комментарий исходника

```
Initialize the ISMComponent according to settings on the mesh instance.
```

<a id="sym-1422930"></a>

## FISMPoolISM::AddInstanceGroup

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 270 · prototype

```
FISMPoolInstanceGroups::FInstanceGroupId FISMPoolISM::AddInstanceGroup(int32 InstanceCount,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422876)

Комментарий исходника

```
Add a group to the ISM. Returns the group index.
```

<a id="sym-1422931"></a>

## FISMPool::FISMPool

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 288 · prototype

```
FISMPool::FISMPool()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422877)

<a id="sym-1422932"></a>

## FISMPool::GetOrAddISM

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 291 · prototype

```
FISMIndex FISMPool::GetOrAddISM(UISMPoolComponent * OwningComponent,const FISMPoolStaticMeshInstance & MeshInstance,bool & bOutISMCreated)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422878)

Комментарий исходника

```
Find or add an ISM and return an ISM index handle.
```

<a id="sym-1422933"></a>

## FISMPool::RemoveISM

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 293 · prototype

```
void FISMPool::RemoveISM(FISMIndex ISMIndex,bool bKeepAlive,bool bRecycle)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422883)

Комментарий исходника

```
Remove an ISM.
```

<a id="sym-1422934"></a>

## FISMPool::AddInstancesToISM

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 295 · prototype

```
FISMPoolMeshInfo FISMPool::AddInstancesToISM(UISMPoolComponent * OwningComponent,const FISMPoolStaticMeshInstance & MeshInstance,int32 InstanceCount,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422879)

Комментарий исходника

```
Add instances to ISM and return a mesh info handle.
```

<a id="sym-1422935"></a>

## FISMPool::RemoveInstancesFromISM

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 297 · prototype

```
void FISMPool::RemoveInstancesFromISM(const FISMPoolMeshInfo & MeshInfo)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422882)

Комментарий исходника

```
Remove instances from an ISM.
```

<a id="sym-1422936"></a>

## FISMPool::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 299 · prototype

```
bool FISMPool::BatchUpdateInstancesTransforms(FISMPoolMeshInfo & MeshInfo,int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport,bool bAllowPerInstanceRemoval)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422880)

Комментарий исходника

```
Update ISM contents.
```

<a id="sym-1422937"></a>

## FISMPool::BatchUpdateInstanceCustomData

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 300 · prototype

```
void FISMPool::BatchUpdateInstanceCustomData(FISMPoolMeshInfo const & MeshInfo,int32 CustomFloatIndex,float CustomFloatValue)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422881)

<a id="sym-1422938"></a>

## FISMPool::Clear

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 303 · prototype

```
void FISMPool::Clear()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422884)

Комментарий исходника

```
Clear all ISM components and associated data.
```

<a id="sym-1422939"></a>

## FISMPool::Tick

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 306 · prototype

```
void FISMPool::Tick(UISMPoolComponent * OwningComponent)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422890)

Комментарий исходника

```
Tick maintenance of free list and preallocation.
```

<a id="sym-1422940"></a>

## FISMPool::RequestPreallocateMeshInstance

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 309 · prototype

```
void FISMPool::RequestPreallocateMeshInstance(const FISMPoolStaticMeshInstance & MeshInstances)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422885)

Комментарий исходника

```
Add an ISM description to the preallocation queue.
```

<a id="sym-1422941"></a>

## FISMPool::ProcessPreallocationRequests

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 311 · prototype

```
void FISMPool::ProcessPreallocationRequests(UISMPoolComponent * OwningComponent,int32 MaxPreallocations)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422887)

Комментарий исходника

```
Process the preallocation queue. Processing is timesliced so that only some of the queue will be processed in every call.
```

<a id="sym-1422942"></a>

## FISMPool::UpdateAbsoluteTransforms

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 313 · prototype

```
void FISMPool::UpdateAbsoluteTransforms(const FTransform & BaseTransform,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422888)

<a id="sym-1422943"></a>

## FISMPool::RequiresTick

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 315 · prototype

```
bool FISMPool::RequiresTick() const
```

[Разбор связанной реализации](symbols-1423.md#sym-1422889)

<a id="sym-1422944"></a>

## UISMPoolComponent::TickComponent

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 353 · prototype

```
void UISMPoolComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422892)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1422945"></a>

## UISMPoolComponent::GetResourceSizeEx

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 354 · prototype

```
void UISMPoolComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422904)

<a id="sym-1422946"></a>

## UISMPoolComponent::CreateMeshGroup

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 362 · prototype

```
FMeshGroupId UISMPoolComponent::CreateMeshGroup(bool bAllowPerInstanceRemoval=false)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422893)

Комментарий исходника

```
Create an Mesh group which represent an arbitrary set of mesh with their instance 
no resources are created until the meshes are added for this group 
return a mesh group Id used to add and update instances
```

<a id="sym-1422947"></a>

## UISMPoolComponent::DestroyMeshGroup

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 365 · prototype

```
void UISMPoolComponent::DestroyMeshGroup(FMeshGroupId MeshGroupId)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422894)

Комментарий исходника

```
Destroy  a mesh group and its associated resources
```

<a id="sym-1422948"></a>

## UISMPoolComponent::AddMeshToGroup

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 368 · prototype

```
FMeshId UISMPoolComponent::AddMeshToGroup(FMeshGroupId MeshGroupId,const FISMPoolStaticMeshInstance & MeshInstance,int32 InstanceCount,TArrayView<const float> CustomDataFloats)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422895)

Комментарий исходника

```
Add a static mesh for a mesh group
```

<a id="sym-1422949"></a>

## UISMPoolComponent::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 371 · prototype

```
bool UISMPoolComponent::BatchUpdateInstancesTransforms(FMeshGroupId MeshGroupId,FMeshId MeshId,int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422897)

Комментарий исходника

```
Update transforms for a mesh group
```

<a id="sym-1422950"></a>

## UISMPoolComponent::BatchUpdateInstancesTransforms

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 374 · prototype

```
bool UISMPoolComponent::BatchUpdateInstancesTransforms(FMeshGroupId MeshGroupId,FMeshId MeshId,int32 StartInstanceIndex,const TArray<FTransform> & NewInstancesTransforms,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422896)

<a id="sym-1422951"></a>

## UISMPoolComponent::BatchUpdateInstanceCustomData

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 377 · prototype

```
bool UISMPoolComponent::BatchUpdateInstanceCustomData(FMeshGroupId MeshGroupId,int32 CustomFloatIndex,float CustomFloatValue)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422898)

Комментарий исходника

```
Update a single slot of custom instance data for all instances in a mesh group
```

<a id="sym-1422952"></a>

## UISMPoolComponent::PreallocateMeshInstance

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 383 · prototype

```
void UISMPoolComponent::PreallocateMeshInstance(const FISMPoolStaticMeshInstance & MeshInstance)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422899)

Комментарий исходника

```
Preallocate an ISM in the pool. 
Doing this early for known mesh instance descriptions can reduce the component registration cost of AddMeshToGroup() for newly discovered mesh descriptions.
```

<a id="sym-1422953"></a>

## UISMPoolComponent::SetTickablePoolManagement

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 385 · prototype

```
void UISMPoolComponent::SetTickablePoolManagement(bool bEnablePoolManagement)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422900)

<a id="sym-1422954"></a>

## UISMPoolComponent::SetOverrideTransformUpdates

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 387 · prototype

```
void UISMPoolComponent::SetOverrideTransformUpdates(bool bOverrideUpdates)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422902)

<a id="sym-1422955"></a>

## UISMPoolComponent::UpdateAbsoluteTransforms

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 389 · prototype

```
void UISMPoolComponent::UpdateAbsoluteTransforms(const FTransform & BaseTransform,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422903)

<a id="sym-1422956"></a>

## UISMPoolComponent::EnableComponentTickIfPoolManagementEnabled

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolComponent.h, строка 391 · prototype

```
void UISMPoolComponent::EnableComponentTickIfPoolManagementEnabled()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422901)

<a id="sym-1422957"></a>

## __anona706b2030102

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 29 · function

```
__anona706b2030102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Вызывает UISMPoolDebugDrawComponent::UpdateAllTickEnabled()
```

<a id="sym-1422958"></a>

## __anona706b2030202

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 36 · function

```
__anona706b2030202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Вызывает UISMPoolDebugDrawComponent::UpdateAllTickEnabled()
36 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1422959"></a>

## FISMPoolDebugDrawSceneProxy::GetTypeHash

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 43 · function

```
SIZE_T FISMPoolDebugDrawSceneProxy::GetTypeHash() const
```

AST · строки 43–47

```
45 Объявляет — static size_t UniquePointer;
46 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1422960"></a>

## FISMPoolDebugDrawSceneProxy::FISMPoolDebugDrawSceneProxy

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 49 · function

```
FISMPoolDebugDrawSceneProxy::FISMPoolDebugDrawSceneProxy(UISMPoolDebugDrawComponent const * InComponent)
```

AST · строки 49–53

```
50 Инициализирует — : FDebugRenderSceneProxy(InComponent)
52 Записывает в DrawType значение FDebugRenderSceneProxy::SolidAndWireMeshes
```

<a id="sym-1422961"></a>

## FISMPoolDebugDrawSceneProxy::GetViewRelevance

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 55 · function

```
FPrimitiveViewRelevance FISMPoolDebugDrawSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 55–62

```
57 Объявляет — FPrimitiveViewRelevance Result;
58 Записывает в Result.bDrawRelevance значение true
59 Записывает в Result.bDynamicRelevance значение true
60 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = true
61 Возвращает Result
```

<a id="sym-1422962"></a>

## UISMPoolDebugDrawComponent::UISMPoolDebugDrawComponent

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 66 · function

```
UISMPoolDebugDrawComponent::UISMPoolDebugDrawComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 66–75

```
67 Инициализирует — : Super(ObjectInitializer)
69 Записывает в bIsEditorOnly значение false
70 Записывает в bSelectable значение false
72 Записывает в PrimaryComponentTick.bCanEverTick значение true
73 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
74 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
```

<a id="sym-1422963"></a>

## UISMPoolDebugDrawComponent::UpdateTickEnabled

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 77 · function

```
void UISMPoolDebugDrawComponent::UpdateTickEnabled()
```

AST · строки 77–82

```
79 Объявляет — const bool bForceShowStats = CVarISMPoolStats.GetValueOnAnyThread() != 0;
80 Объявляет — const bool bForceShowBounds = CVarISMPoolDebugDraw.GetValueOnAnyThread() != 0;
81 Вызывает PrimaryComponentTick.SetTickFunctionEnable(bShowStats || bForceShowStats || bShowBounds || bForceShowBounds)
```

<a id="sym-1422964"></a>

## UISMPoolDebugDrawComponent::UpdateAllTickEnabled

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 84 · function

```
void UISMPoolDebugDrawComponent::UpdateAllTickEnabled()
```

AST · строки 84–90

```
86 Цикл — for (TObjectIterator<UISMPoolDebugDrawComponent> It; It; ++It)
88   Вызывает It->UpdateTickEnabled()
```

<a id="sym-1422965"></a>

## UISMPoolDebugDrawComponent::BeginPlay

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 92 · function

```
void UISMPoolDebugDrawComponent::BeginPlay()
```

AST · строки 92–99

```
94 Вызывает Super::BeginPlay()
95 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
96   Записывает в OnScreenMessagesHandle значение FCoreDelegates::OnGetOnScreenMessages.AddUObject(this, &UISMPoolDebugDrawComponent::GetOnScreenMessages)
98 Вызывает UpdateTickEnabled()
```

<a id="sym-1422966"></a>

## UISMPoolDebugDrawComponent::EndPlay

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 101 · function

```
void UISMPoolDebugDrawComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 101–107

```
103 Вызывает Super::EndPlay(EndPlayReason)
104 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
105   Вызывает FCoreDelegates::OnGetOnScreenMessages.Remove(OnScreenMessagesHandle)
```

<a id="sym-1422967"></a>

## UISMPoolDebugDrawComponent::CalcBounds

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 109 · function

```
FBoxSphereBounds UISMPoolDebugDrawComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 109–112

```
111 Возвращает SelectedComponent ? SelectedComponent->CalcBounds(LocalToWorld) : FBox(ForceInitToZero)
```

<a id="sym-1422968"></a>

## UISMPoolDebugDrawComponent::PostEditChangeProperty

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 115 · function

```
void UISMPoolDebugDrawComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 115–127

```
117 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
119 Если (PropertyChangedEvent.Property)
121   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UISMPoolDebugDrawComponent, bShowStats) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UISMPoolDebugDrawComponent, bShowBounds))
124     Вызывает UpdateTickEnabled()
```

<a id="sym-1422969"></a>

## UISMPoolDebugDrawComponent::TickComponent

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 130 · function

```
void UISMPoolDebugDrawComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 130–222

```
132 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
134 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
135   Объявляет — UInstancedStaticMeshComponent const* FoundISM = nullptr;
137   Объявляет — const bool bForceShowStats = CVarISMPoolStats.GetValueOnAnyThread() != 0;
138   Объявляет — const bool bForceShowBounds = CVarISMPoolDebugDraw.GetValueOnAnyThread() != 0;
139   Если (bShowStats || bForceShowStats || bShowBounds || bForceShowBounds)
141     Ветка препроцессора — #if WITH_EDITOR
142       Если (GCurrentLevelEditingViewportClient)
144         Объявляет — FViewport* Viewport = GCurrentLevelEditingViewportClient->Viewport;
145         Объявляет — HHitProxy* HitResult = Viewport->GetHitProxy(Viewport->GetMouseX(), Viewport->GetMouseY());
146         Если (HActor* HitActor = HitProxyCast<HActor>(HitResult))
148           Записывает в FoundISM значение Cast<UInstancedStaticMeshComponent>(HitActor->PrimComponent)
152     Если (FoundISM == nullptr)
154       Если (UWorld* World = GetWorld())
156         Объявляет — APlayerController const* Controller = nullptr;
157         Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
159           Объявляет — APlayerController* PC = Iterator->Get();
160           Если (PC && PC->IsLocalController())
162             Записывает в Controller значение PC
166         Если (Controller != nullptr)
168           Объявляет — FVector CamLoc;
169           Объявляет — FRotator CamRot;
170           Вызывает Controller->GetPlayerViewPoint(CamLoc, CamRot)
171           Объявляет — const FVector CamForward = CamRot.Vector();
172           Объявляет — const FVector TraceStart = CamLoc;
173           Объявляет — const FVector TraceEnd = TraceStart + CamForward * 20000;
175           Объявляет — FHitResult HitResult(ForceInit);
176           Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(ChaosDebugVisibilityTrace), true, Controller->GetPawn());
177           Объявляет — const bool bHit = World->LineTraceSingleByChannel(HitResult, TraceStart, TraceEnd, ECC_Visibility, TraceParams);
178           Если (bHit && HitResult.GetComponent() != nullptr)
180             Если (UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(HitResult.GetComponent()))
182               Записывает в FoundISM значение ISMComponent
190   Если (FoundISM != nullptr && FoundISM->GetOuter() != GetOuter())
192     Записывает в FoundISM значение nullptr
195   Если (SelectedComponent != FoundISM)
197     Объявляет — bool bChangeSelection = (SelectedComponent == nullptr) || SelectTimer < 0.f;
198     Если (bChangeSelection)
200       Ветка препроцессора — #if WITH_EDITOR
201         Если (SelectedComponent)
203           Вызывает ((UInstancedStaticMeshComponent*)SelectedComponent)->PushHoveredToProxy(false)
206       Записывает в SelectedComponent значение FoundISM
207       Ветка препроцессора — #if WITH_EDITOR
208         Если (SelectedComponent)
210           Вызывает ((UInstancedStaticMeshComponent*)SelectedComponent)->PushHoveredToProxy(true)
213       Записывает в SelectTimer значение 0.3f
214       Вызывает MarkRenderStateDirty()
216     Иначе
218       Обновляет SelectTimer операцией -= с DeltaTime
```

<a id="sym-1422970"></a>

## DrawBoxAndChildren

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 226 · function

```
void DrawBoxAndChildren(FDebugRenderSceneProxy * DebugProxy,FTransform const & LocalToWorldTransform,TArray<FClusterNode> const & Nodes,int32 NodeIndex,int32 LevelIndex)
```

AST · строки 226–244

```
228 Объявляет — FClusterNode const& Node = Nodes[NodeIndex];
230 Объявляет — const FBox LocalBounds(FBox(Node.BoundMin, Node.BoundMax));
232 Объявляет — static TArray<FColor> Colors = { FColorList::VeryLightGrey, FColorList::CoolCopper, FColorList::GreenYellow, FColorList::CornFlowerBlue, FColorList::DustyRose, FColorList::Red, FColorList::Magenta };
233 Объявляет — const FColor LevelColor = Colors[FMath::Min(LevelIndex, Colors.Num() - 1)];
235 Вызывает DebugProxy->Boxes.Add(FDebugRenderSceneProxy::FDebugBox(LocalBounds, LevelColor, LocalToWorldTransform))
237 Если (Node.FirstChild > 0)
239   Цикл — for (int32 ChildIndex = Node.FirstChild; ChildIndex <= Node.LastChild; ChildIndex++)
241     Вызывает DrawBoxAndChildren(DebugProxy, LocalToWorldTransform, Nodes, ChildIndex, LevelIndex + 1)
```

<a id="sym-1422971"></a>

## UISMPoolDebugDrawComponent::CreateDebugSceneProxy

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 246 · function

```
FDebugRenderSceneProxy * UISMPoolDebugDrawComponent::CreateDebugSceneProxy()
```

AST · строки 246–271

```
248 Объявляет — const bool bForceShowBounds = CVarISMPoolDebugDraw.GetValueOnAnyThread() != 0;
249 Если (!(SelectedComponent && (bShowBounds || bForceShowBounds)))
251   Возвращает nullptr
254 Объявляет — FDebugRenderSceneProxy* DebugProxy = new FISMPoolDebugDrawSceneProxy(this);
256 Если (const UHierarchicalInstancedStaticMeshComponent* HISMComponent = Cast<UHierarchicalInstancedStaticMeshComponent>(SelectedComponent))
258   Объявляет — const FTransform LocalToWorldTransform = HISMComponent->GetComponentTransform();
259   Объявляет — TArray<FClusterNode> TreeNodes;
260   Вызывает HISMComponent->GetTree(TreeNodes)
261   Вызывает DrawBoxAndChildren(DebugProxy, LocalToWorldTransform, TreeNodes, 0, 0)
263 Иначе
263   Если (const UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(SelectedComponent))
265     Объявляет — const FBox LocalBounds = ISMComponent->CalcBounds(FTransform::Identity).GetBox();
266     Объявляет — const FTransform LocalToWorldTransform = ISMComponent->GetComponentTransform();
267     Вызывает DebugProxy->Boxes.Add(FDebugRenderSceneProxy::FDebugBox(LocalBounds, FColorList::CornFlowerBlue, LocalToWorldTransform))
270 Возвращает DebugProxy
```

<a id="sym-1422972"></a>

## UISMPoolDebugDrawComponent::GetOnScreenMessages

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.cpp, строка 273 · function

```
void UISMPoolDebugDrawComponent::GetOnScreenMessages(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity,FText> & OutMessages)
```

AST · строки 273–358

```
275 Объявляет — const bool bForceShowStats = CVarISMPoolStats.GetValueOnAnyThread() != 0;
276 Если (!bShowStats && !bShowGlobalStats && !bForceShowStats)
278   Завершает вызов без значения
281 Если (bShowGlobalStats || bForceShowStats)
283   Объявляет — AISMPoolActor const* ISMPoolActor = Cast<AISMPoolActor>(GetOuter());
284   Объявляет — UISMPoolComponent const* ISMPoolComponent = ISMPoolActor ? ISMPoolActor->GetISMPoolComp() : nullptr;
286   Если (ISMPoolComponent)
288     Объявляет — int32 NumISMs = 0;
289     Объявляет — int32 NumHISMs = 0;
290     Объявляет — int32 NumInstancesTotal = 0;
291     Объявляет — TArray<int32> NumInstancesPerISM;
292     Вызывает NumInstancesPerISM.Reserve(ISMPoolComponent->Pool.ISMs.Num())
294     Перебор — for (FISMPoolISM const& ISM : ISMPoolComponent->Pool.ISMs)
296       Если (ISM.ISMComponent != nullptr)
298         Объявляет — const bool bIsHISM = ISM.ISMComponent->IsA(UHierarchicalInstancedStaticMeshComponent::StaticClass());
299         Обновляет NumISMs операцией += с bIsHISM ? 0 : 1
300         Обновляет NumHISMs операцией += с bIsHISM ? 1 : 0
302         Объявляет — const int32 NumInstances = ISM.ISMComponent->GetNumRenderInstances();
303         Обновляет NumInstancesTotal операцией += с NumInstances
304         Вызывает NumInstancesPerISM.Add(NumInstances)
308     Если (NumInstancesTotal > 0)
310       Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(*GetOwner()->GetPathName()))
311       Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(FString::Printf(TEXT("Num ISMS %d"), NumISMs)))
312       Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(FString::Printf(TEXT("Num HISMS %d"), NumHISMs)))
313       Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(FString::Printf(TEXT("Num Instances %d"), NumInstancesTotal)))
314       Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(FString::Printf(TEXT("Average Instances Per ISM %f"), (float)NumInstancesTotal / (float)(NumISMs + NumHISMs))))
316       Вызывает NumInstancesPerISM.Sort()
317       Цикл — for (int32 Index = 0; Index < 10; ++Index)
319         Объявляет — const int32 Percentile = (Index + 1) * 10;
320         Объявляет — const int32 PercentileIndex = FMath::Min(NumInstancesPerISM.Num() * (Index + 1) / 10, NumInstancesPerISM.Num() - 1);
321         Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(FString::Printf(TEXT("Num Instances at %d percentile: %d"), Percentile, NumInstancesPerISM[PercentileIndex])))
327 Если ((bShowStats || bForceShowStats) && SelectedComponent)
329   Объявляет — TCHAR const* ISMType = SelectedComponent->IsA(UHierarchicalInstancedStaticMeshComponent::StaticClass()) ? TEXT("HISM") : TEXT("ISM");
331   Объявляет — FVector BoundsMin, BoundsMax;
332   Вызывает SelectedComponent->GetLocalBounds(BoundsMin, BoundsMax)
333   Объявляет — const FVector BoundsSize = BoundsMax - BoundsMin;
335   Объявляет — const int32 NumInstances = SelectedComponent->GetNumRenderInstances();
336   Объявляет — const int32 NumCustomDataFloats = SelectedComponent->NumCustomDataFloats;
337   Объявляет — const int32 StartCullDistance = SelectedComponent->InstanceStartCullDistance;
338   Объявляет — const int32 EndCullDistance = SelectedComponent->InstanceEndCullDistance;
339   Объявляет — const int32 NumMaterials = SelectedComponent->GetNumMaterials();
341   Объявляет — UStaticMesh const* StaticMesh = SelectedComponent->GetStaticMesh();
342   Объявляет — const int32 NumLods = StaticMesh ? StaticMesh->GetNumLODs() : 0;
344   Объявляет — FString ISMDescription = FString::Printf(TEXT("Type=%s   Count=%d   Bounds=(%f., %f., %f.)   CullDistance=(%d - %d)   NumLods= %d    NumMaterials=%d   CustomDataSize=%d"), ISMType, NumInstances, BoundsSize.X, BoundsSize.Z, BoundsSize.Z, StartCullDistance, EndCullDistance, NumLods, NumMaterials, NumCustomDataFloats);
347   Цикл — for (int32 LodIndex = 0; LodIndex < NumLods; ++LodIndex)
349     Объявляет — const int32 NumVertices = StaticMesh->GetNumVertices(LodIndex);
350     Объявляет — const int32 NumTriangles = StaticMesh->GetNumTriangles(LodIndex);
351     Обновляет ISMDescription операцией += с FString::Printf(TEXT("\nLod %d: Vertices=%d, Triangles=%d."), LodIndex, NumVertices, NumTriangles)
354   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(*GetOwner()->GetPathName()))
355   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::FromString(*SelectedComponent->GetName()))
356   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromString(ISMDescription))
```

<a id="sym-1422973"></a>

## UISMPoolDebugDrawComponent::BeginPlay

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.h, строка 34 · prototype

```
UE_API void UISMPoolDebugDrawComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422965)

<a id="sym-1422974"></a>

## UISMPoolDebugDrawComponent::EndPlay

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.h, строка 35 · prototype

```
UE_API void UISMPoolDebugDrawComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422966)

<a id="sym-1422975"></a>

## UISMPoolDebugDrawComponent::TickComponent

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.h, строка 36 · prototype

```
UE_API void UISMPoolDebugDrawComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422969)

<a id="sym-1422976"></a>

## UISMPoolDebugDrawComponent::CalcBounds

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.h, строка 37 · prototype

```
UE_API FBoxSphereBounds UISMPoolDebugDrawComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1423.md#sym-1422967)

<a id="sym-1422977"></a>

## UISMPoolDebugDrawComponent::PostEditChangeProperty

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.h, строка 40 · prototype

```
UE_API void UISMPoolDebugDrawComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422968)

<a id="sym-1422978"></a>

## UISMPoolDebugDrawComponent::UpdateTickEnabled

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.h, строка 43 · prototype

```
UE_API void UISMPoolDebugDrawComponent::UpdateTickEnabled()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422963)

<a id="sym-1422979"></a>

## UISMPoolDebugDrawComponent::CreateDebugSceneProxy

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.h, строка 46 · prototype

```
UE_API FDebugRenderSceneProxy * UISMPoolDebugDrawComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422971)

<a id="sym-1422980"></a>

## UISMPoolDebugDrawComponent::GetDebugDrawDelegateHelper

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.h, строка 49 · function

```
FDebugDrawDelegateHelper & UISMPoolDebugDrawComponent::GetDebugDrawDelegateHelper()
```

Границы Ctags · строки 49–49

```
49 Возвращает DebugDrawDelegateHelper
```

<a id="sym-1422981"></a>

## UISMPoolDebugDrawComponent::GetOnScreenMessages

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.h, строка 52 · prototype

```
UE_API void UISMPoolDebugDrawComponent::GetOnScreenMessages(TMultiMap<FCoreDelegates::EOnScreenMessageSeverity,FText> & OutMessages)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422972)

<a id="sym-1422982"></a>

## UISMPoolDebugDrawComponent::UpdateAllTickEnabled

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolDebugDrawComponent.h, строка 56 · prototype

```
UE_API void UISMPoolDebugDrawComponent::UpdateAllTickEnabled()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422964)

<a id="sym-1422983"></a>

## UISMPoolSubSystem::UISMPoolSubSystem

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolSubSystem.h, строка 19 · prototype

```
UISMPoolSubSystem::UISMPoolSubSystem()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422905)

<a id="sym-1422984"></a>

## UISMPoolSubSystem::Initialize

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolSubSystem.h, строка 22 · prototype

```
void UISMPoolSubSystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422906)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-1422985"></a>

## UISMPoolSubSystem::Deinitialize

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolSubSystem.h, строка 23 · prototype

```
void UISMPoolSubSystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1423.md#sym-1422907)

<a id="sym-1422986"></a>

## UISMPoolSubSystem::FindISMPoolActor

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolSubSystem.h, строка 27 · prototype

```
AISMPoolActor * UISMPoolSubSystem::FindISMPoolActor(ULevel * Level)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422908)

Комментарий исходника

```
Finds or creates an actor.
```

<a id="sym-1422987"></a>

## UISMPoolSubSystem::GetISMPoolActors

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolSubSystem.h, строка 30 · prototype

```
void UISMPoolSubSystem::GetISMPoolActors(TArray<AISMPoolActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-1423.md#sym-1422910)

Комментарий исходника

```
Get all actors managed by the subsystem.
```

<a id="sym-1422988"></a>

## UISMPoolSubSystem::OnActorEndPlay

Source/Runtime/Experimental/ISMPool/Public/ISMPool/ISMPoolSubSystem.h, строка 34 · prototype

```
void UISMPoolSubSystem::OnActorEndPlay(AActor * InSource,EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-1423.md#sym-1422909)

<a id="sym-1422989"></a>

## Experimental::FGenericIndexedCacheStorage::SupportsIndexedCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 13 · function

```
bool Experimental::FGenericIndexedCacheStorage::SupportsIndexedCacheStorage()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 13–16

```
15 Возвращает false
```

<a id="sym-1422990"></a>

## Experimental::FGenericIndexedCacheStorage::GetNumIndexedCacheStorages

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 18 · function

```
uint32 Experimental::FGenericIndexedCacheStorage::GetNumIndexedCacheStorages()
```

AST · строки 18–21

```
20 Возвращает 0
```

<a id="sym-1422991"></a>

## Experimental::FGenericIndexedCacheStorage::CreateCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 23 · function

```
bool Experimental::FGenericIndexedCacheStorage::CreateCacheStorage(uint64 InRequestNumberOfBytes,int32 CacheStorageIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-1422992"></a>

## Experimental::FGenericIndexedCacheStorage::DestroyCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 28 · function

```
bool Experimental::FGenericIndexedCacheStorage::DestroyCacheStorage(int32 InCacheStorageIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-1422993"></a>

## Experimental::FGenericIndexedCacheStorage::EnumerateCacheStorages

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 33 · function

```
void Experimental::FGenericIndexedCacheStorage::EnumerateCacheStorages(TArray<int32> & OutCacheStorageIndices)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1422994"></a>

## Experimental::FGenericIndexedCacheStorage::GetCacheStorageInfo

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 37 · function

```
void Experimental::FGenericIndexedCacheStorage::GetCacheStorageInfo(int32 InCacheStorageIndex,uint64 & OutCacheStorageDataSize,uint64 & OutCacheStorageJournalSize)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1422995"></a>

## Experimental::FGenericIndexedCacheStorage::GetCacheStorageMountPath

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 41 · function

```
void Experimental::FGenericIndexedCacheStorage::GetCacheStorageMountPath(FString & OutPlatformMountPath,const FString & InMountName)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1422996"></a>

## Experimental::FGenericIndexedCacheStorage::MountCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 45 · function

```
bool Experimental::FGenericIndexedCacheStorage::MountCacheStorage(FString & OutPlatformMountPath,int32 InCacheStorageIndex,const FString & InMountName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-1422997"></a>

## Experimental::FGenericIndexedCacheStorage::UnmountCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 50 · function

```
void Experimental::FGenericIndexedCacheStorage::UnmountCacheStorage(const FString & InMountName)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1422998"></a>

## Experimental::FGenericIndexedCacheStorage::GetPersistentDownloadDirEarlyStartupSize

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 54 · function

```
uint64 Experimental::FGenericIndexedCacheStorage::GetPersistentDownloadDirEarlyStartupSize()
```

AST · строки 54–57

```
56 Возвращает 0
```

<a id="sym-1422999"></a>

## Experimental::FGenericIndexedCacheStorage::GetCacheStorageJournalSize

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 59 · function

```
uint64 Experimental::FGenericIndexedCacheStorage::GetCacheStorageJournalSize(uint64 CacheDataSize,uint32 CacheIndex)
```

AST · строки 59–62

```
61 Возвращает 0
```

<a id="sym-1423000"></a>

## Experimental::IIndexedCacheStorage::GetOrCreateIndexedCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 71 · function

```
IIndexedCacheStorage & Experimental::IIndexedCacheStorage::GetOrCreateIndexedCacheStorage()
```

Границы Ctags · строки 71–75

```
73 Объявляет — static FGenericIndexedCacheStorage Instance;
74 Возвращает Instance
```

