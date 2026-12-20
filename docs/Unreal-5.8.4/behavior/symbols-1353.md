# Записи 1352001–1353000

[По модулям](README.md) · [Предыдущий том](symbols-1352.md) · [Следующий том](symbols-1354.md)

<a id="sym-1352001"></a>

## FSkinnedMeshSceneProxyDesc::ShouldDrawDebugSkeleton

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 98 · function

```
bool FSkinnedMeshSceneProxyDesc::ShouldDrawDebugSkeleton() const
```

AST · строки 98–101

```
100 Возвращает bDrawDebugSkeleton
```

<a id="sym-1352002"></a>

## FSkinnedMeshSceneProxyDesc::GetDebugDrawColor

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 103 · function

```
const TOptional<FLinearColor> & FSkinnedMeshSceneProxyDesc::GetDebugDrawColor() const
```

Границы Ctags · строки 103–106

```
105 Возвращает DebugDrawColor
```

<a id="sym-1352003"></a>

## FSkinnedMeshSceneProxyDesc::GetMeshDeformerInstanceForLOD

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 109 · function

```
UMeshDeformerInstance * FSkinnedMeshSceneProxyDesc::GetMeshDeformerInstanceForLOD(int32 LODIndex) const
```

AST · строки 109–125

```
111 Если ((!MeshDeformerInstances) || !MeshDeformerInstances->InstanceIndexForLOD.IsValidIndex(LODIndex))
113   Возвращает nullptr
116 Объявляет — const int8 InstanceIndex = MeshDeformerInstances->InstanceIndexForLOD[LODIndex];
117 Если (InstanceIndex == INDEX_NONE)
120   Возвращает nullptr
123 Вызывает check(MeshDeformerInstances->DeformerInstances.IsValidIndex(InstanceIndex))
124 Возвращает MeshDeformerInstances->DeformerInstances[InstanceIndex]
```

<a id="sym-1352004"></a>

## FSkinnedMeshSceneProxyDesc::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 127 · function

```
void FSkinnedMeshSceneProxyDesc::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

AST · строки 127–139

```
129 Если (GetSkinnedAsset())
132   Записывает в OutBounds значение GetSkinnedAsset()->GetBounds()
134 Иначе
137   Записывает в OutBounds значение FBoxSphereBounds(ForceInitToZero)
```

<a id="sym-1352005"></a>

## FSkinnedMeshSceneProxyDesc::GetBoneIndex

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 141 · function

```
int32 FSkinnedMeshSceneProxyDesc::GetBoneIndex(FName BoneName) const
```

AST · строки 141–144

```
143 Возвращает (BoneName != NAME_None && GetSkinnedAsset()) ? GetSkinnedAsset()->GetRefSkeleton().FindBoneIndex(BoneName) : INDEX_NONE
```

<a id="sym-1352006"></a>

## FSkinnedMeshSceneProxyDesc::GetMaterialRelevance

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 147 · function

```
FMaterialRelevance FSkinnedMeshSceneProxyDesc::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 147–150

```
149 Возвращает GetMaterialRelevance(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1352007"></a>

## FSkinnedMeshSceneProxyDesc::GetMaterialRelevance

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 152 · function

```
FMaterialRelevance FSkinnedMeshSceneProxyDesc::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

AST · строки 152–155

```
154 Возвращает MaterialRelevance
```

<a id="sym-1352008"></a>

## FSkinnedMeshSceneProxyDesc::GetOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 157 · function

```
float FSkinnedMeshSceneProxyDesc::GetOverlayMaterialMaxDrawDistance() const
```

AST · строки 157–160

```
159 Возвращает OverlayMaterialMaxDrawDistance
```

<a id="sym-1352009"></a>

## FSkinnedMeshSceneProxyDesc::GetOverlayMaterial

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 161 · function

```
UMaterialInterface * FSkinnedMeshSceneProxyDesc::GetOverlayMaterial() const
```

AST · строки 161–164

```
163 Возвращает OverlayMaterial
```

<a id="sym-1352010"></a>

## FSkinnedMeshSceneProxyDesc::GetMaterial

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 166 · function

```
UMaterialInterface * FSkinnedMeshSceneProxyDesc::GetMaterial(int32 MaterialIndex) const
```

Возвращает результат FSkinnedMeshComponentHelper::GetMaterial с аргументами *this, MaterialIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FSkinnedMeshComponentHelper::GetMaterial(*this, MaterialIndex)
```

<a id="sym-1352011"></a>

## FSkinnedMeshSceneProxyDesc::GetUsedMaterials

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 171 · function

```
void FSkinnedMeshSceneProxyDesc::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 171–215

```
173 Если (GetSkinnedAsset())
176   Объявляет — const int32 NumMaterials = FMath::Max(GetSkinnedAsset()->GetMaterials().Num(), OverrideMaterials.Num() );
177   Цикл — for( int32 MatIdx = 0; MatIdx < NumMaterials; ++MatIdx )
180     Объявляет — UMaterialInterface* MaterialInterface = GetMaterial( MatIdx );
181     Вызывает OutMaterials.Add( MaterialInterface )
184   Объявляет — bool bUseGlobalMeshOverlayMaterial = false;
185   Вызывает FMaterialOverlayHelper::AppendAllOverlayMaterial(MaterialSlotsOverlayMaterial, OutMaterials, bUseGlobalMeshOverlayMaterial)
186   Если (bUseGlobalMeshOverlayMaterial)
188     Объявляет — UMaterialInterface* OverlayMaterialInterface = GetOverlayMaterial();
189     Если (OverlayMaterialInterface != nullptr)
191       Вызывает OutMaterials.Add(OverlayMaterialInterface)
196 Если (bGetDebugMaterials)
198   Ветка препроцессора — #if WITH_EDITOR
199     Если (UPhysicsAsset* PhysicsAssetForDebug = GetPhysicsAsset())
201       Вызывает PhysicsAssetForDebug->GetUsedMaterials(OutMaterials)
205   Ветка препроцессора — #if WITH_EDITORONLY_DATA
206     Если (bClothPainting)
208       Вызывает OutMaterials.Add(GEngine->ClothPaintMaterialInstance)
209       Вызывает OutMaterials.Add(GEngine->ClothPaintMaterialWireframeInstance)
210       Вызывает OutMaterials.Add(GEngine->ClothPaintOpaqueMaterialInstance)
211       Вызывает OutMaterials.Add(GEngine->ClothPaintOpaqueMaterialWireframeInstance)
```

<a id="sym-1352012"></a>

## ShouldRenderNaniteSkinnedMeshes

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 217 · prototype

```
bool ShouldRenderNaniteSkinnedMeshes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1352013"></a>

## FSkinnedMeshSceneProxyDesc::HasValidNaniteData

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 219 · function

```
bool FSkinnedMeshSceneProxyDesc::HasValidNaniteData() const
```

Возвращает результат FSkinnedMeshComponentHelper::HasValidNaniteData с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает FSkinnedMeshComponentHelper::HasValidNaniteData(*this)
```

<a id="sym-1352014"></a>

## FSkinnedMeshSceneProxyDesc::ShouldNaniteSkin

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 224 · function

```
bool FSkinnedMeshSceneProxyDesc::ShouldNaniteSkin() const
```

Возвращает результат FSkinnedMeshComponentHelper::ShouldNaniteSkin с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает FSkinnedMeshComponentHelper::ShouldNaniteSkin(*this)
```

<a id="sym-1352015"></a>

## FSkinnedMeshSceneProxyDesc::CreateMeshObject

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 229 · function

```
FSkeletalMeshObject * FSkinnedMeshSceneProxyDesc::CreateMeshObject(const FSkinnedMeshSceneProxyDesc & Desc)
```

AST · строки 229–263

```
231 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = Desc.GetSkinnedAsset()->GetResourceForRendering();
232 Объявляет — const int32 MinLODIndex = SkelMeshRenderData->LODRenderData.Num()-1;
233 Если (Desc.ShouldNaniteSkin() && !Desc.ShouldCPUSkin() /* Needed for calls to GetCPUSkinnedVertices() */)
235   Объявляет — FSkeletalMeshObjectNanite* NaniteMeshObject = ::new FSkeletalMeshObjectNanite(Desc, SkelMeshRenderData, Desc.FeatureLevel);
236   Если (NaniteMeshObject->HasValidMaterials())
238     Возвращает NaniteMeshObject
240   Иначе
244     Ветка препроцессора — #if WITH_STATE_STREAM
245       Вызывает NaniteMeshObject->ReleaseResources()
248     Операция — delete NaniteMeshObject
252 Если (Desc.bRenderStatic)
255   Возвращает ::new FSkeletalMeshObjectStatic(Desc, SkelMeshRenderData, Desc.FeatureLevel)
257 Иначе
257   Если (Desc.ShouldCPUSkin())
259     Возвращает ::new FSkeletalMeshObjectCPUSkin(Desc, SkelMeshRenderData, Desc.FeatureLevel)
262 Возвращает ::new FSkeletalMeshObjectGPUSkin(Desc, SkelMeshRenderData, Desc.FeatureLevel)
```

<a id="sym-1352016"></a>

## FSkinnedMeshSceneProxyDesc::CreateSceneProxy

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 265 · function

```
FPrimitiveSceneProxy * FSkinnedMeshSceneProxyDesc::CreateSceneProxy(const FSkinnedMeshSceneProxyDesc & Desc,bool bHideSkin)
```

AST · строки 265–292

```
267 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
268 Объявляет — ERHIFeatureLevel::Type SceneFeatureLevel = Desc.FeatureLevel;
269 Объявляет — FPrimitiveSceneProxy* Result = nullptr;
270 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = Desc.GetSkinnedAsset()->GetResourceForRendering();
272 Объявляет — FSkeletalMeshObject* MeshObject = Desc.MeshObject;
275 Если (SkelMeshRenderData && SkelMeshRenderData->LODRenderData.IsValidIndex(Desc.PredictedLODLevel) && !bHideSkin && MeshObject)
280   Если (MeshObject->IsNaniteMesh())
282     Вызывает check(MeshObject->GetNaniteMaterials())
283     Записывает в Result значение ::new Nanite::FSkinnedSceneProxy(*MeshObject->GetNaniteMaterials(), Desc, SkelMeshRenderData)
285   Иначе
287     Записывает в Result значение ::new FSkeletalMeshSceneProxy(Desc, SkelMeshRenderData)
291 Возвращает Result
```

<a id="sym-1352017"></a>

## FSkinnedMeshSceneProxyDesc::IsSkinCacheAllowed

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 294 · function

```
bool FSkinnedMeshSceneProxyDesc::IsSkinCacheAllowed(int32 LodIdx) const
```

AST · строки 294–343

```
296 Объявляет — const bool bGlobalDefault = GetSkinCacheDefaultBehavior() == ESkinCacheDefaultBehavior::Inclusive;
298 Если (!Scene || !Scene->GetGPUSkinCache() || !FGPUSkinCache::IsGPUSkinCacheEnabled(Scene->GetFeatureLevel()))
300   Возвращает false
303 Если (GetMeshDeformerInstanceForLOD(LodIdx) != nullptr)
307   Возвращает false
310 Если (!GetSkinnedAsset())
312   Возвращает bGlobalDefault
315 Если (FSkeletalMeshRenderData* SkelMeshRenderData = GetSkinnedAsset()->GetResourceForRendering())
317   Если (SkelMeshRenderData->bSupportRayTracing && FGPUSkinCache::IsGPUSkinCacheRayTracingSupported(Scene->GetFeatureLevel()) && IsRayTracingEnabled())
319     Возвращает true
323 Объявляет — FSkeletalMeshLODInfo* LodInfo = GetSkinnedAsset()->GetLODInfo(LodIdx);
324 Если (!LodInfo)
326   Возвращает bGlobalDefault
329 Объявляет — bool bLodEnabled = LodInfo->SkinCacheUsage == ESkinCacheUsage::Auto ? bGlobalDefault : LodInfo->SkinCacheUsage == ESkinCacheUsage::Enabled;
333 Если (!SkinCacheUsage.IsValidIndex(LodIdx))
335   Возвращает bLodEnabled
338 Объявляет — bool bComponentEnabled = SkinCacheUsage[LodIdx] == ESkinCacheUsage::Auto ? bLodEnabled : SkinCacheUsage[LodIdx] == ESkinCacheUsage::Enabled;
342 Возвращает bComponentEnabled
```

<a id="sym-1352018"></a>

## FSkinnedMeshSceneProxyDesc::GetMeshDeformerInstance

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 345 · function

```
UMeshDeformerInstance * FSkinnedMeshSceneProxyDesc::GetMeshDeformerInstance() const
```

AST · строки 345–348

```
347 Возвращает (MeshDeformerInstances && MeshDeformerInstances->DeformerInstances.Num() > 0)? MeshDeformerInstances->DeformerInstances[0] : nullptr
```

<a id="sym-1352019"></a>

## FSkinnedMeshSceneProxyDynamicData::IsSkinCacheAllowed

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 350 · function

```
bool FSkinnedMeshSceneProxyDynamicData::IsSkinCacheAllowed(int32 LodIdx,const USkinnedAsset * InSkinnedAsset) const
```

AST · строки 350–399

```
352 Объявляет — const bool bGlobalDefault = GetSkinCacheDefaultBehavior() == ESkinCacheDefaultBehavior::Inclusive;
354 Если (!FGPUSkinCache::IsGPUSkinCacheEnabled(GMaxRHIFeatureLevel))
356   Возвращает false
359 Если (bHasMeshDeformerInstance)
363   Возвращает false
366 Если (!InSkinnedAsset)
368   Возвращает bGlobalDefault
371 Если (FSkeletalMeshRenderData* SkelMeshRenderData = InSkinnedAsset->GetResourceForRendering())
373   Если (SkelMeshRenderData->bSupportRayTracing && FGPUSkinCache::IsGPUSkinCacheRayTracingSupported(GMaxRHIFeatureLevel) && IsRayTracingEnabled())
375     Возвращает true
379 Объявляет — const FSkeletalMeshLODInfo* LodInfo = InSkinnedAsset->GetLODInfo(LodIdx);
380 Если (!LodInfo)
382   Возвращает bGlobalDefault
385 Объявляет — bool bLodEnabled = LodInfo->SkinCacheUsage == ESkinCacheUsage::Auto ? bGlobalDefault : LodInfo->SkinCacheUsage == ESkinCacheUsage::Enabled;
389 Если (!SkinCacheUsage.IsValidIndex(LodIdx))
391   Возвращает bLodEnabled
394 Объявляет — bool bComponentEnabled = SkinCacheUsage[LodIdx] == ESkinCacheUsage::Auto ? bLodEnabled : SkinCacheUsage[LodIdx] == ESkinCacheUsage::Enabled;
398 Возвращает bComponentEnabled
```

<a id="sym-1352020"></a>

## FSkinnedMeshSceneProxyDynamicData::GetMeshDeformerMaxLOD

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 403 · function

```
int32 FSkinnedMeshSceneProxyDynamicData::GetMeshDeformerMaxLOD() const
```

AST · строки 403–407

```
405 Объявляет — const int32 MaxLod = CVarMeshDeformerMaxLod.GetValueOnGameThread();
406 Возвращает MaxLod >= 0 ? MaxLod : GetNumLODs() - 1
```

<a id="sym-1352021"></a>

## FSkinnedMeshSceneProxyDynamicData::GetMeshDeformerInstanceForLOD

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 409 · function

```
UMeshDeformerInstance * FSkinnedMeshSceneProxyDynamicData::GetMeshDeformerInstanceForLOD(int32 LODIndex) const
```

AST · строки 409–425

```
411 Если (MeshDeformerInstances == nullptr || !MeshDeformerInstances->InstanceIndexForLOD.IsValidIndex(LODIndex))
413   Возвращает nullptr
416 Объявляет — const int8 InstanceIndex = MeshDeformerInstances->InstanceIndexForLOD[LODIndex];
417 Если (InstanceIndex == INDEX_NONE)
420   Возвращает nullptr
423 Вызывает check(MeshDeformerInstances->DeformerInstances.IsValidIndex(InstanceIndex))
424 Возвращает MeshDeformerInstances->DeformerInstances[InstanceIndex]
```

<a id="sym-1352022"></a>

## FSkinnedMeshSceneProxyDynamicData::FSkinnedMeshSceneProxyDynamicData

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 427 · function

```
FSkinnedMeshSceneProxyDynamicData::FSkinnedMeshSceneProxyDynamicData(const USkinnedMeshComponent * InSkinnedMeshComponent)
```

AST · строки 427–429

```
428 Инициализирует — : FSkinnedMeshSceneProxyDynamicData(InSkinnedMeshComponent, InSkinnedMeshComponent->LeaderPoseComponent.Get())
429 Пустое тело функции.
```

<a id="sym-1352023"></a>

## FSkinnedMeshSceneProxyDynamicData::FSkinnedMeshSceneProxyDynamicData

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 430 · function

```
FSkinnedMeshSceneProxyDynamicData::FSkinnedMeshSceneProxyDynamicData(const USkinnedMeshComponent * InSkinnedMeshComponent,const USkinnedMeshComponent * InLeaderPoseComponent)
```

AST · строки 430–459

```
431 Инициализирует — : Name(InSkinnedMeshComponent->GetFName()) , ClothSimulDataProvider(InSkinnedMeshComponent) , MeshDeformerInstances(&InSkinnedMeshComponent->GetMeshDeformerInstances()) , RefPoseOverride(InSkinnedMeshComponent->GetRefPoseOverride()) , ExternalMorphSets(InSkinnedMeshComponent->ExternalMorphSets) , ComponentSpaceTransforms(InLeaderPoseComponent != nullptr ? InLeaderPoseComponent->GetComponentSpaceTransforms() : InSkinnedMeshComponent->GetComponentSpaceTransforms()) , PreviousComponentSpaceTransforms(InLeaderPoseComponent != nullptr ? InLeaderPoseComponent->GetPreviousComponentTransformsArray() : InSkinnedMeshComponent->GetPreviousComponentTransformsArray() ) , BoneVisibilityStates(InLeaderPoseComponent != nullptr ? InLeaderPoseComponent->GetBoneVisibilityStates() : InSkinnedMeshComponent->GetBoneVisibilityStates()) , PreviousBoneVisibilityStates(InLeaderPoseComponent != nullptr ? InLeaderPoseComponent->GetPreviousBoneVisibilityStates() : InSkinnedMeshComponent->GetPreviousBoneVisibilityStates()) , LeaderBoneMap(InSkinnedMeshComponent->GetLeaderBoneMap()) , LeaderValidMeshPoseTransforms(InLeaderPoseComponent != nullptr ? &InLeaderPoseComponent->GetValidMeshPoseTransforms() : nullptr) , SkinCacheUsage(InSkinnedMeshComponent->SkinCacheUsage) , ComponentWorldTransform(InSkinnedMeshComponent->GetComponentTransform()) , CurrentBoneTransformRevisionNumber(InSkinnedMeshComponent->GetBoneTransformRevisionNumber()) , PreviousBoneTransformRevisionNumber(InSkinnedMeshComponent->GetPreviousBoneTransformRevisionNumber()) , CurrentBoneTransformFrame(InSkinnedMeshComponent->GetCurrentBoneTransformFrame()) , NumLODs(static_cast<uint16>(InSkinnedMeshComponent->GetNumLODs())) , bHasLeaderPoseComponent(InLeaderPoseComponent != nullptr) , bHasMeshDeformerInstance(InSkinnedMeshComponent->GetMeshDeformerInstance() != nullptr) , bRenderStateRecreating(InSkinnedMeshComponent->IsRenderStateRecreating()) , bDrawInGame(InSkinnedMeshComponent->IsVisible()) , bCastsHiddenShadow(InSkinnedMeshComponent->CastShadow && InSkinnedMeshComponent->bCastHiddenShadow) , bAffectIndirectLightingWhileHidden(InSkinnedMeshComponent->bAffectIndirectLightingWhileHidden)
455 Вызывает ensureMsgf(InLeaderPoseComponent == nullptr || InSkinnedMeshComponent->GetLeaderBoneMap().Num() == InSkinnedMeshComponent->GetSkinnedAsset()->GetRefSkeleton().GetNum(), TEXT("Leader pose component skeleton doesn't match follower. LeaderPoseComponent: %s SkinnedMeshComponent: %s"), InLeaderPoseComponent ? *InLeaderPoseComponent->GetFullName() : *FString("NULL"), InSkinnedMeshComponent ? *InSkinnedMeshComponent->GetFullName() : *FString("NULL"))
```

<a id="sym-1352024"></a>

## FSkinnedMeshSceneProxyDynamicData::FSkinnedMeshSceneProxyDynamicData

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 461 · function

```
FSkinnedMeshSceneProxyDynamicData::FSkinnedMeshSceneProxyDynamicData()
```

AST · строки 461–461

```
461 Пустое тело функции.
```

<a id="sym-1352025"></a>

## FSkinnedMeshSceneProxyDynamicData::IsValidExternalMorphSetLODIndex

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 463 · function

```
bool FSkinnedMeshSceneProxyDynamicData::IsValidExternalMorphSetLODIndex(uint32 InLODIndex) const
```

Возвращает результат ExternalMorphSets.IsValidIndex с аргументами InLODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает ExternalMorphSets.IsValidIndex(InLODIndex)
```

<a id="sym-1352026"></a>

## FSkinnedMeshSceneProxyDynamicData::GetExternalMorphSets

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 468 · function

```
const FExternalMorphSets & FSkinnedMeshSceneProxyDynamicData::GetExternalMorphSets(uint32 InLODIndex) const
```

Возвращает результат индексирования ExternalMorphSets значением InLODIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ExternalMorphSets.

Границы Ctags · строки 468–471

```
470 Возвращает ExternalMorphSets[InLODIndex]
```

<a id="sym-1352027"></a>

## FSkinningSceneExtensionProxy::FSkinningSceneExtensionProxy

Source/Runtime/Engine/Private/SkinningSceneExtensionProxy.cpp, строка 14 · function

```
FSkinningSceneExtensionProxy::FSkinningSceneExtensionProxy(const FSkeletalMeshObject * InMeshObject,const USkinnedAsset * InSkinnedAsset,bool bAllowScaling,bool bInIncludeSocketsInBoneMap)
```

AST · строки 14–36

```
19 Инициализирует — : SkinnedAsset(InSkinnedAsset) , MeshObject(InMeshObject)
22 Объявляет — FSkeletalMeshRenderData& RenderData = MeshObject->GetSkeletalMeshRenderData();
23 Записывает в MaxBoneInfluenceCount значение RenderData.GetNumBoneInfluences()
24 Записывает в BoneTransformStorageMode значение MeshObject->GetBoneTransformStorageMode()
25 Записывает в bHasUnifiedBoneMap значение RenderData.HasUnifiedBoneMap()
26 Записывает в bHasSocketsInBoneMap значение bInIncludeSocketsInBoneMap
28 Если (BoneTransformStorageMode == EBoneTransformStorageMode::Direct)
30   Вызывает InitForDirectStorage(bAllowScaling)
32 Иначе
32   Если (bHasUnifiedBoneMap)
34     Вызывает InitForBoneMapStorage()
```

<a id="sym-1352028"></a>

## FSkinningSceneExtensionProxy::InitForDirectStorage

Source/Runtime/Engine/Private/SkinningSceneExtensionProxy.cpp, строка 38 · function

```
void FSkinningSceneExtensionProxy::InitForDirectStorage(bool bAllowScaling)
```

AST · строки 38–112

```
40 Вызывает check(BoneTransformStorageMode == EBoneTransformStorageMode::Direct)
41 Объявляет — const FReferenceSkeleton& RefSkeleton = SkinnedAsset->GetRefSkeleton();
42 Объявляет — const TArray<FTransform>& RefBonePose = RefSkeleton.GetRawRefBonePose();
44 Объявляет — TArray<FTransform> ComponentTransforms;
45 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(RefSkeleton, RefBonePose, ComponentTransforms)
47 Объявляет — const uint16 MaxRawBoneCount = uint16(RefSkeleton.GetRawBoneNum());
48 Записывает в MaxBoneTransformCount значение MaxRawBoneCount
50 Вызывает BoneHierarchy.SetNumUninitialized(MaxRawBoneCount)
52 Записывает в bHasScale значение false
54 Объявляет — const bool bRemoveScale = !bAllowScaling;
56 Цикл — for (int32 BoneIndex = 0; BoneIndex < MaxRawBoneCount; ++BoneIndex)
58   Объявляет — struct FPackedBone { uint32 BoneParent : 16; uint32 BoneDepth : 16; } Packed;
65   Объявляет — const int32 ParentBoneIndex = RefSkeleton.GetRawParentIndex(BoneIndex);
66   Объявляет — const int32 BoneDepth = RefSkeleton.GetDepthBetweenBones(BoneIndex, 0);
67   Записывает в Packed.BoneParent значение uint16(ParentBoneIndex)
68   Записывает в Packed.BoneDepth значение uint16(BoneDepth)
69   Записывает в BoneHierarchy[BoneIndex] значение *reinterpret_cast<uint32*>(&Packed)
71   Если (bRemoveScale)
73     Вызывает ComponentTransforms[BoneIndex].RemoveScaling()
75   Иначе
75     Если (!bHasScale && !FMath::IsNearlyEqual((float)ComponentTransforms[BoneIndex].GetDeterminant(), 1.0f, UE_KINDA_SMALL_NUMBER))
77       Записывает в bHasScale значение true
84 Объявляет — const uint32 FloatCount = GetObjectSpaceFloatCount();
85 Вызывает BoneObjectSpace.SetNumUninitialized(MaxRawBoneCount * FloatCount)
86 Объявляет — float* WritePtr = BoneObjectSpace.GetData();
87 Цикл — for (int32 BoneIndex = 0; BoneIndex < MaxRawBoneCount; ++BoneIndex)
89   Объявляет — const FTransform& Transform = ComponentTransforms[BoneIndex];
90   Объявляет — const FQuat& Rotation = Transform.GetRotation();
91   Объявляет — const FVector& Translation = Transform.GetTranslation();
93   Записывает в WritePtr[0] значение (float)Rotation.X
94   Записывает в WritePtr[1] значение (float)Rotation.Y
95   Записывает в WritePtr[2] значение (float)Rotation.Z
96   Записывает в WritePtr[3] значение (float)Rotation.W
98   Записывает в WritePtr[4] значение (float)Translation.X
99   Записывает в WritePtr[5] значение (float)Translation.Y
100   Записывает в WritePtr[6] значение (float)Translation.Z
102   Если (bHasScale)
104     Объявляет — const FVector& Scale = Transform.GetScale3D();
105     Записывает в WritePtr[7] значение (float)Scale.X
106     Записывает в WritePtr[8] значение (float)Scale.Y
107     Записывает в WritePtr[9] значение (float)Scale.Z
110   Обновляет WritePtr операцией += с FloatCount
```

<a id="sym-1352029"></a>

## FSkinningSceneExtensionProxy::GetSocketBoneIndices

Source/Runtime/Engine/Private/SkinningSceneExtensionProxy.cpp, строка 114 · function

```
void FSkinningSceneExtensionProxy::GetSocketBoneIndices(const USkinnedAsset * InSkinnedAsset,TArray<FBoneIndexType> & OutBoneIndices)
```

AST · строки 114–136

```
116 Если (!InSkinnedAsset)
118   Завершает вызов без значения
121 Объявляет — const FReferenceSkeleton& RefSkeleton = InSkinnedAsset->GetRefSkeleton();
122 Объявляет — const int32 NumRawBones = RefSkeleton.GetRawBoneNum();
123 Объявляет — const TArray<USkeletalMeshSocket*> Sockets = InSkinnedAsset->GetActiveSocketList();
125 Перебор — for (const USkeletalMeshSocket* Socket : Sockets)
127   Если (Socket)
129     Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(Socket->BoneName);
130     Если (BoneIndex != INDEX_NONE && BoneIndex < NumRawBones)
132       Вызывает OutBoneIndices.AddUnique(BoneIndex)
```

<a id="sym-1352030"></a>

## FSkinningSceneExtensionProxy::InitForBoneMapStorage

Source/Runtime/Engine/Private/SkinningSceneExtensionProxy.cpp, строка 138 · function

```
void FSkinningSceneExtensionProxy::InitForBoneMapStorage()
```

AST · строки 138–187

```
140 Вызывает check(BoneTransformStorageMode == EBoneTransformStorageMode::BoneMap)
141 Объявляет — TConstArrayView<FSkelMeshRenderSection> Sections = MeshObject->GetRenderSections(bHasUnifiedBoneMap ? MeshObject->MinLODLevel : LODIndex);
142 Вызывает check(!Sections.IsEmpty())
144 Записывает в MaxBoneTransformCount значение 0
145 Перебор — for (const FSkelMeshRenderSection& Section : Sections)
147   Если (Section.IsValid())
149     Обновляет MaxBoneTransformCount операцией += с Section.BoneMap.Num()
152     Если (bHasUnifiedBoneMap)
154       Выходит из ближайшего цикла или switch — break;
158 Вызывает BoneMap.Empty(MaxBoneTransformCount)
160 Перебор — for (const FSkelMeshRenderSection& Section : Sections)
162   Если (Section.IsValid())
164     Вызывает BoneMap.Append(Section.BoneMap)
167     Если (bHasUnifiedBoneMap)
169       Выходит из ближайшего цикла или switch — break;
175 Если (bHasSocketsInBoneMap)
177   Объявляет — TArray<FBoneIndexType> SocketBones;
178   Вызывает GetSocketBoneIndices(SkinnedAsset, SocketBones)
179   Перебор — for (const FBoneIndexType BoneIndex : SocketBones)
181     Вызывает BoneMap.AddUnique(BoneIndex)
183   Записывает в MaxBoneTransformCount значение BoneMap.Num()
186 Вызывает check(MaxBoneTransformCount > 0)
```

<a id="sym-1352031"></a>

## FSkinningSceneExtensionProxy::GetTransformProviderId

Source/Runtime/Engine/Private/SkinningSceneExtensionProxy.cpp, строка 189 · function

```
const FGuid & FSkinningSceneExtensionProxy::GetTransformProviderId() const
```

Границы Ctags · строки 189–193

```
191 Объявляет — static FGuid MeshObjectProviderId(ANIM_MESH_OBJECT_TRANSFORM_PROVIDER_GUID);
192 Возвращает MeshObjectProviderId
```

<a id="sym-1352032"></a>

## FInstancedSkinningSceneExtensionProxy::FInstancedSkinningSceneExtensionProxy

Source/Runtime/Engine/Private/SkinningSceneExtensionProxy.cpp, строка 195 · function

```
FInstancedSkinningSceneExtensionProxy::FInstancedSkinningSceneExtensionProxy(const UTransformProviderData * TransformProvider,const FSkeletalMeshObject * InMeshObject,const USkinnedAsset * InSkinnedAsset,bool bAllowScaling,bool bInIncludeSocketsInBoneMap)
```

AST · строки 195–229

```
201 Инициализирует — : FSkinningSceneExtensionProxy(InMeshObject, InSkinnedAsset, bAllowScaling, bInIncludeSocketsInBoneMap)
203 Записывает в bUseInstancing значение true
205 Объявляет — bool bSucceeded = false;
207 Объявляет — const bool bForceRefPose = CVarInstancedSkinnedMeshesForceRefPose.GetValueOnAnyThread() != 0;
208 Если (!bForceRefPose && GetSkinnedAsset() && TransformProvider != nullptr && TransformProvider->IsEnabled())
210   Записывает в TransformProviderProxy значение TransformProvider->CreateRenderProxy(this)
212   Если (TransformProviderProxy)
214     Записывает в TransformProviderId значение TransformProvider->GetTransformProviderID()
215     Записывает в bUseSkeletonBatching значение TransformProvider->UsesSkeletonBatching()
216     Вызывает SetUniqueAnimationCount(TransformProvider->GetUniqueAnimationCount())
217     Записывает в bSucceeded значение true
221 Если (!bSucceeded)
223   Записывает в UniqueAnimationCount значение 1
224   Записывает в bUseSkeletonBatching значение false
226   Объявляет — static FGuid RefPoseProviderId(REF_POSE_TRANSFORM_PROVIDER_GUID);
227   Записывает в TransformProviderId значение RefPoseProviderId
```

<a id="sym-1352033"></a>

## FInstancedSkinningSceneExtensionProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/SkinningSceneExtensionProxy.cpp, строка 231 · function

```
void FInstancedSkinningSceneExtensionProxy::CreateRenderThreadResources(FSceneInterface & Scene,FRHICommandListBase & RHICmdList)
```

AST · строки 231–237

```
233 Если (TransformProviderProxy)
235   Вызывает TransformProviderProxy->CreateRenderThreadResources(Scene, RHICmdList)
```

<a id="sym-1352034"></a>

## FInstancedSkinningSceneExtensionProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Private/SkinningSceneExtensionProxy.cpp, строка 239 · function

```
void FInstancedSkinningSceneExtensionProxy::DestroyRenderThreadResources()
```

AST · строки 239–247

```
241 Если (TransformProviderProxy)
243   Вызывает TransformProviderProxy->DestroyRenderThreadResources()
244   Операция — delete TransformProviderProxy
245   Записывает в TransformProviderProxy значение nullptr
```

<a id="sym-1352035"></a>

## FInstancedSkinningSceneExtensionProxy::GetTransformProviderId

Source/Runtime/Engine/Private/SkinningSceneExtensionProxy.cpp, строка 249 · function

```
const FGuid & FInstancedSkinningSceneExtensionProxy::GetTransformProviderId() const
```

Границы Ctags · строки 249–252

```
251 Возвращает TransformProviderId
```

<a id="sym-1352036"></a>

## UButtonStyleAsset::UButtonStyleAsset

Source/Runtime/Engine/Private/Slate/ButtonStyleAsset.cpp, строка 7 · function

```
UButtonStyleAsset::UButtonStyleAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1352037"></a>

## UCheckBoxStyleAsset::UCheckBoxStyleAsset

Source/Runtime/Engine/Private/Slate/CheckboxStyleAsset.cpp, строка 7 · function

```
UCheckBoxStyleAsset::UCheckBoxStyleAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1352038"></a>

## FSlateCanvasRenderTarget::GetSizeXY

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 31 · function

```
FIntPoint FSlateCanvasRenderTarget::GetSizeXY() const
```

AST · строки 31–41

```
33 Если (IsInRenderingThread())
35   Возвращает ViewRect_RenderThread.Size()
37 Иначе
39   Возвращает ViewRect_GameThread.Size()
```

<a id="sym-1352039"></a>

## FSlateCanvasRenderTarget::SetRenderTargetTexture

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 44 · function

```
void FSlateCanvasRenderTarget::SetRenderTargetTexture(FRDGTexture * InRDGTexture)
```

Выполняет присваивание RDGTexture из InRDGTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в RDGTexture значение InRDGTexture
```

<a id="sym-1352040"></a>

## FSlateCanvasRenderTarget::ClearRenderTargetTexture

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 50 · function

```
void FSlateCanvasRenderTarget::ClearRenderTargetTexture()
```

Выполняет присваивание RDGTexture из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в RDGTexture значение nullptr
```

<a id="sym-1352041"></a>

## FSlateCanvasRenderTarget::GetRenderTargetTexture

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 55 · function

```
const FTextureRHIRef & FSlateCanvasRenderTarget::GetRenderTargetTexture() const
```

Границы Ctags · строки 55–59

```
57 Объявляет — static FTextureRHIRef NullRef;
58 Возвращает NullRef
```

<a id="sym-1352042"></a>

## FSlateCanvasRenderTarget::GetRenderTargetTexture

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 61 · function

```
FRDGTextureRef FSlateCanvasRenderTarget::GetRenderTargetTexture(FRDGBuilder &) const
```

AST · строки 61–64

```
63 Возвращает RDGTexture
```

<a id="sym-1352043"></a>

## FSlateCanvasRenderTarget::SetViewRect_GameThread

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 66 · function

```
void FSlateCanvasRenderTarget::SetViewRect_GameThread(const FIntRect & InViewRect)
```

Выполняет присваивание ViewRect_GameThread из InViewRect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в ViewRect_GameThread значение InViewRect
```

<a id="sym-1352044"></a>

## FSlateCanvasRenderTarget::SetViewRect_RenderThread

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 71 · function

```
void FSlateCanvasRenderTarget::SetViewRect_RenderThread(const FIntRect & InViewRect)
```

Выполняет присваивание ViewRect_RenderThread из InViewRect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в ViewRect_RenderThread значение InViewRect
```

<a id="sym-1352045"></a>

## FSlateCanvasRenderTarget::GetViewRect_GameThread

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 77 · function

```
const FIntRect & FSlateCanvasRenderTarget::GetViewRect_GameThread() const
```

Границы Ctags · строки 77–80

```
79 Возвращает ViewRect_GameThread
```

<a id="sym-1352046"></a>

## FSlateCanvasRenderTarget::GetViewRect_RenderThread

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 82 · function

```
const FIntRect & FSlateCanvasRenderTarget::GetViewRect_RenderThread() const
```

Границы Ctags · строки 82–85

```
84 Возвращает ViewRect_RenderThread
```

<a id="sym-1352047"></a>

## FDebugCanvasDrawer::FDebugCanvasDrawer

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 95 · function

```
FDebugCanvasDrawer::FDebugCanvasDrawer()
```

AST · строки 95–106

```
96 Инициализирует — : GameThreadCanvas( NULL ) , RenderThreadCanvas( NULL ) , RenderTarget( new FSlateCanvasRenderTarget ) , LayerID(INVALID_LAYER_ID)
102 Если (FEngineFontServices::IsInitialized())
104   Вызывает FEngineFontServices::Get().OnReleaseResources().AddRaw(this, &FDebugCanvasDrawer::HandleReleaseFontResources)
```

<a id="sym-1352048"></a>

## FDebugCanvasDrawer::ReleaseInternalTexture

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 108 · function

```
void FDebugCanvasDrawer::ReleaseInternalTexture()
```

AST · строки 108–126

```
110 Вызывает check(IsInGameThread())
112 Если (IsValid(LayerTexture))
114   Вызывает LayerTexture->ReleaseResource()
115   Записывает в LayerTexture значение nullptr
118 Если (LayerID != INVALID_LAYER_ID && GEngine && GEngine->StereoRenderingDevice.IsValid() && GEngine->StereoRenderingDevice->GetStereoLayers())
123   Вызывает GEngine->StereoRenderingDevice->GetStereoLayers()->DestroyLayer(LayerID)
124   Записывает в LayerID значение INVALID_LAYER_ID
```

<a id="sym-1352049"></a>

## FDebugCanvasDrawer::HandleReleaseFontResources

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 128 · function

```
void FDebugCanvasDrawer::HandleReleaseFontResources(const class FSlateFontCache & InFontCache)
```

AST · строки 128–151

```
130 Вызывает check(IsInGameThread())
134 Если (RenderThreadCanvas)
136   Вызывает ENQUEUE_RENDER_COMMAND(FlushFontResourcesCommand)( [this](FRHICommandListImmediate& RHICmdList) { RenderThreadCanvas->Flush_RenderThread(RHICmdList, true); })
142   Вызывает FlushRenderingCommands()
147 Если (GameThreadCanvas)
149   Вызывает GameThreadCanvas->ClearBatchesToRender()
```

<a id="sym-1352050"></a>

## FDebugCanvasDrawer::HandleReleaseFontResources::__anonf5bfe9230102

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 138 · function

```
FDebugCanvasDrawer::HandleReleaseFontResources::__anonf5bfe9230102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [this]
139 Вызывает RenderThreadCanvas->Flush_RenderThread(RHICmdList, true)
```

<a id="sym-1352051"></a>

## FDebugCanvasDrawer::AddReferencedObjects

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 153 · function

```
void FDebugCanvasDrawer::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами LayerTexture. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает Collector.AddReferencedObject(LayerTexture)
```

<a id="sym-1352052"></a>

## FDebugCanvasDrawer::~FDebugCanvasDrawer

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 158 · function

```
FDebugCanvasDrawer::~FDebugCanvasDrawer()
```

AST · строки 158–187

```
161 Если (FEngineFontServices::IsInitialized())
163   Вызывает FEngineFontServices::Get().OnReleaseResources().RemoveAll(this)
166 Операция — delete RenderTarget
168 Вызывает ReleaseInternalTexture()
171 Если ( GameThreadCanvas.IsValid() && RenderThreadCanvas != GameThreadCanvas )
173   Вызывает GameThreadCanvas.Reset()
176 Если ( RenderThreadCanvas.IsValid() )
179   Объявляет — FCanvasPtr RTCanvas = RenderThreadCanvas;
180   Вызывает ENQUEUE_RENDER_COMMAND(DeleteDebugRenderThreadCanvas)( [RTCanvas](FRHICommandListImmediate& RHICmdList) { })
185   Записывает в RenderThreadCanvas значение nullptr
```

<a id="sym-1352053"></a>

## FDebugCanvasDrawer::~FDebugCanvasDrawer::__anonf5bfe9230202

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 182 · function

```
FDebugCanvasDrawer::~FDebugCanvasDrawer::__anonf5bfe9230202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 182–183

```
181 Захват лямбды — [RTCanvas]
182 Пустое тело функции.
```

<a id="sym-1352054"></a>

## FDebugCanvasDrawer::GetGameThreadDebugCanvas

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 189 · function

```
FCanvas * FDebugCanvasDrawer::GetGameThreadDebugCanvas()
```

Возвращает результат GameThreadCanvas.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает GameThreadCanvas.Get()
```

<a id="sym-1352055"></a>

## FDebugCanvasDrawer::BeginRenderingCanvas

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 194 · function

```
void FDebugCanvasDrawer::BeginRenderingCanvas(const FIntRect & CanvasRect)
```

AST · строки 194–241

```
196 Если ( CanvasRect.Size().X > 0 && CanvasRect.Size().Y > 0 )
198   Записывает в bCanvasRenderedLastFrame значение true
199   Объявляет — FDebugCanvasDrawer* CanvasDrawer = this;
200   Объявляет — FCanvasPtr CanvasToRender = GameThreadCanvas;
201   Объявляет — FTextureRenderTargetResource* XLayerResource = nullptr;
202   Если (LayerTexture)
204     Вызывает LayerTexture->ResizeTarget(CanvasRect.Width(), CanvasRect.Height())
205     Записывает в XLayerResource значение LayerTexture->GameThread_GetRenderTargetResource()
209   Если (CanvasToRender.IsValid() && CanvasToRender->IsUsingInternalTexture())
211     Вызывает RenderTarget->SetViewRect_GameThread(FIntRect(FIntPoint(0, 0), CanvasToRender->GetParentCanvasSize()))
213   Иначе
215     Вызывает RenderTarget->SetViewRect_GameThread(CanvasRect)
218   Вызывает ENQUEUE_RENDER_COMMAND(BeginRenderingDebugCanvas)( [CanvasDrawer, CanvasToRender, XLayerResource, CanvasRect = CanvasRect](FRHICommandListImmediate& RHICmdList) { FCanvasPtr LocalCanvasToRender = CanvasToRender; // Delete the old rendering thread canvas if( CanvasDrawer->GetRenderThreadCanvas().IsValid() && LocalCanvasToRender.IsValid() ) { CanvasDrawer->DeleteRenderThreadCanvas(); } if (!LocalCanvasToRender.IsValid()) { LocalCanvasToRender = CanvasDrawer->GetRenderThreadCanvas(); } CanvasDrawer->SetRenderThreadCanvas( CanvasRect, LocalCanvasToRender, XLayerResource ); } )
239   Записывает в GameThreadCanvas значение nullptr
```

<a id="sym-1352056"></a>

## FDebugCanvasDrawer::BeginRenderingCanvas::__anonf5bfe9230302

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 220 · function

```
FDebugCanvasDrawer::BeginRenderingCanvas::__anonf5bfe9230302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 220–235

```
219 Захват лямбды — [CanvasDrawer, CanvasToRender, XLayerResource, CanvasRect = CanvasRect]
221 Объявляет — FCanvasPtr LocalCanvasToRender = CanvasToRender;
224 Если ( CanvasDrawer->GetRenderThreadCanvas().IsValid() && LocalCanvasToRender.IsValid() )
226   Вызывает CanvasDrawer->DeleteRenderThreadCanvas()
229 Если (!LocalCanvasToRender.IsValid())
231   Записывает в LocalCanvasToRender значение CanvasDrawer->GetRenderThreadCanvas()
234 Вызывает CanvasDrawer->SetRenderThreadCanvas( CanvasRect, LocalCanvasToRender, XLayerResource )
```

<a id="sym-1352057"></a>

## FDebugCanvasDrawer::InitDebugCanvas

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 244 · function

```
void FDebugCanvasDrawer::InitDebugCanvas(FViewportClient * ViewportClient,UWorld * InWorld)
```

AST · строки 244–298

```
246 Объявляет — const bool bIsStereoscopic3D = GEngine && GEngine->IsStereoscopic3D();
247 Объявляет — IStereoLayers* const StereoLayers = (bIsStereoscopic3D && GEngine && GEngine->StereoRenderingDevice.IsValid()) ? GEngine->StereoRenderingDevice->GetStereoLayers() : nullptr;
248 Объявляет — const bool bUseInternalTexture = StereoLayers && bIsStereoscopic3D;
254 Если (FSlateApplication::Get().IsNormalExecution())
256   Объявляет — const float DPIScale = bUseInternalTexture ? 1.0f : ViewportClient->GetDPIScale();
257   Записывает в GameThreadCanvas значение MakeShared<FCanvas, ESPMode::ThreadSafe>(RenderTarget, nullptr, InWorld, InWorld ? InWorld->GetFeatureLevel() : GMaxRHIFeatureLevel, FCanvas::CDM_DeferDrawing, DPIScale)
260   Вызывает GameThreadCanvas->SetAllowedModes(FCanvas::Allow_DeleteOnRender)
263 Если (GameThreadCanvas.IsValid())
265   Вызывает GameThreadCanvas->SetUseInternalTexture(bUseInternalTexture)
267   Если (bUseInternalTexture)
269     Если (!IsValid(LayerTexture) && bCanvasRenderedLastFrame)
271       Записывает в LayerTexture значение NewObject<UTextureRenderTarget2D>()
272       Записывает в LayerTexture->ClearColor значение FLinearColor::Transparent
275     Если (StereoLayers && (bCanvasRenderedLastFrame || LayerID != INVALID_LAYER_ID))
277       Объявляет — IStereoLayers::FLayerDesc StereoLayerDesc = StereoLayers->GetDebugCanvasLayerDesc(LayerTexture);
278       Обновляет StereoLayerDesc.Flags операцией |= с !bCanvasRenderedLastFrame ? IStereoLayers::LAYER_FLAG_HIDDEN : 0
279       Обновляет StereoLayerDesc.Flags операцией |= с IStereoLayers::LAYER_FLAG_DEBUG
281       Если (LayerID == INVALID_LAYER_ID && bCanvasRenderedLastFrame)
283         Записывает в LayerID значение StereoLayers->CreateLayer(StereoLayerDesc)
285       Иначе
285         Если (LayerID != INVALID_LAYER_ID)
287           Вызывает StereoLayers->SetLayerDesc(LayerID, StereoLayerDesc)
291   Иначе
293     Вызывает ReleaseInternalTexture()
296   Записывает в bCanvasRenderedLastFrame значение false
```

<a id="sym-1352058"></a>

## FDebugCanvasDrawer::Draw_RenderThread

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 300 · function

```
void FDebugCanvasDrawer::Draw_RenderThread(FRDGBuilder & GraphBuilder,const FDrawPassInputs & Inputs)
```

AST · строки 300–337

```
302 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "DrawDebugCanvas")
303 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DrawDebugCanvas)
305 Если (RenderThreadCanvas.IsValid())
307   Объявляет — FRDGTexture* OutputTexture = Inputs.OutputTexture;
309   Если (RenderThreadCanvas->IsUsingInternalTexture())
311     Если (LayerResource && LayerResource->GetRenderTargetTexture())
313       Записывает в OutputTexture значение RegisterExternalTexture(GraphBuilder, LayerResource->GetRenderTargetTexture(), TEXT("HMDDebugLayerTexture"))
314       Вызывает AddClearRenderTargetPass(GraphBuilder, OutputTexture)
316     Иначе
318       Вызывает UE_LOGF(LogProfilingDebugging, Warning, "No layer resource or HMD swapchain available for stereo debug layer")
322   Вызывает RenderTarget->SetRenderTargetTexture(OutputTexture)
324   Если (RenderThreadCanvas->IsUsingInternalTexture())
326     Вызывает RenderThreadCanvas->SetRenderTargetRect(FIntRect(FIntPoint::ZeroValue, OutputTexture->Desc.Extent))
328   Иначе
330     Вызывает RenderThreadCanvas->SetRenderTargetRect(RenderTarget->GetViewRect_RenderThread())
333   Вызывает RenderThreadCanvas->Flush_RenderThread(GraphBuilder, true)
335   Вызывает RenderTarget->ClearRenderTargetTexture()
```

<a id="sym-1352059"></a>

## FDebugCanvasDrawer::GetRenderThreadCanvas

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 339 · function

```
FCanvasPtr FDebugCanvasDrawer::GetRenderThreadCanvas()
```

AST · строки 339–343

```
341 Вызывает check( IsInRenderingThread() )
342 Возвращает RenderThreadCanvas
```

<a id="sym-1352060"></a>

## FDebugCanvasDrawer::DeleteRenderThreadCanvas

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 345 · function

```
void FDebugCanvasDrawer::DeleteRenderThreadCanvas()
```

AST · строки 345–349

```
347 Вызывает check( IsInRenderingThread() )
348 Вызывает RenderThreadCanvas.Reset()
```

<a id="sym-1352061"></a>

## FDebugCanvasDrawer::SetRenderThreadCanvas

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 351 · function

```
void FDebugCanvasDrawer::SetRenderThreadCanvas(const FIntRect & InCanvasRect,FCanvasPtr & Canvas,FTextureRenderTargetResource * InLayerResource)
```

AST · строки 351–364

```
353 Вызывает check( IsInRenderingThread() )
354 Если (Canvas->IsUsingInternalTexture())
356   Вызывает RenderTarget->SetViewRect_RenderThread(FIntRect(FIntPoint(0, 0), Canvas->GetParentCanvasSize()))
358 Иначе
360   Вызывает RenderTarget->SetViewRect_RenderThread(InCanvasRect)
362 Записывает в RenderThreadCanvas значение Canvas
363 Записывает в LayerResource значение InLayerResource
```

<a id="sym-1352062"></a>

## SDebugCanvas::SDebugCanvas

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 366 · function

```
SDebugCanvas::SDebugCanvas()
```

AST · строки 366–370

```
368 Вызывает SetCanTick(false)
369 Записывает в bCanSupportFocus значение false
```

<a id="sym-1352063"></a>

## SDebugCanvas::Construct

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 372 · function

```
void SDebugCanvas::Construct(const FArguments & InArgs)
```

AST · строки 372–376

```
374 Записывает в SceneViewport значение InArgs._SceneViewport
375 Записывает в bHasCustomPrepass значение true
```

<a id="sym-1352064"></a>

## SDebugCanvas::CustomPrepass

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 378 · function

```
bool SDebugCanvas::CustomPrepass(float LayoutScaleMultiplier)
```

AST · строки 378–382

```
380 Вызывает SetIsProjectContent(false)
381 Возвращает false
```

<a id="sym-1352065"></a>

## SDebugCanvas::OnPaint

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 384 · function

```
int32 SDebugCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 384–394

```
386 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SlatePaintDebugCanvas)
387 Объявляет — const FSceneViewport* Viewport = SceneViewport.Get();
388 Если (Viewport)
390   Вызывает Viewport->PaintDebugCanvas(AllottedGeometry, OutDrawElements, LayerId)
393 Возвращает LayerId
```

<a id="sym-1352066"></a>

## SDebugCanvas::ComputeDesiredSize

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 396 · function

```
FVector2D SDebugCanvas::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 396–407

```
398 Объявляет — const FSceneViewport* Viewport = SceneViewport.Get();
399 Если (Viewport)
401   Возвращает Viewport->GetSizeXY()
403 Иначе
405   Возвращает FVector2D::ZeroVector
```

<a id="sym-1352067"></a>

## SDebugCanvas::SetSceneViewport

Source/Runtime/Engine/Private/Slate/DebugCanvas.cpp, строка 409 · function

```
void SDebugCanvas::SetSceneViewport(FSceneViewport * InSceneViewport)
```

AST · строки 409–425

```
411 Объявляет — FSceneViewport* CurrentSceneViewport = SceneViewport.Get();
412 Если (CurrentSceneViewport)
415   Вызывает CurrentSceneViewport->SetDebugCanvas(nullptr)
418 Записывает в SceneViewport значение InSceneViewport
420 Если (InSceneViewport)
423   Вызывает InSceneViewport->SetDebugCanvas(SharedThis(this))
```

<a id="sym-1352068"></a>

## FDeferredCleanupSlateBrush::CreateBrush

Source/Runtime/Engine/Private/Slate/DeferredCleanupSlateBrush.cpp, строка 6 · function

```
TSharedRef<FDeferredCleanupSlateBrush> FDeferredCleanupSlateBrush::CreateBrush(const FSlateBrush & Brush)
```

AST · строки 6–9

```
8 Возвращает MakeShareable(new FDeferredCleanupSlateBrush(Brush), [](FDeferredCleanupSlateBrush* ObjectToDelete) { BeginCleanup(ObjectToDelete); })
```

<a id="sym-1352069"></a>

## FDeferredCleanupSlateBrush::CreateBrush::__anon0423d5060102

Source/Runtime/Engine/Private/Slate/DeferredCleanupSlateBrush.cpp, строка 8 · function

```
FDeferredCleanupSlateBrush::CreateBrush::__anon0423d5060102(FDeferredCleanupSlateBrush* ObjectToDelete)
```

Лямбда AST · строки 8–8

```
8 Захват лямбды — []
8 Вызывает BeginCleanup(ObjectToDelete)
```

<a id="sym-1352070"></a>

## FDeferredCleanupSlateBrush::CreateBrush

Source/Runtime/Engine/Private/Slate/DeferredCleanupSlateBrush.cpp, строка 11 · function

```
TSharedRef<FDeferredCleanupSlateBrush> FDeferredCleanupSlateBrush::CreateBrush(UTexture * InTexture,const FLinearColor & InTint,ESlateBrushTileType::Type InTiling,ESlateBrushImageType::Type InImageType,ESlateBrushDrawType::Type InDrawType,const FMargin & InMargin)
```

AST · строки 11–29

```
19 Объявляет — FSlateBrush Brush;
20 Вызывает Brush.SetResourceObject(InTexture)
21 Записывает в Brush.ImageSize значение FVector2f(InTexture->GetSurfaceWidth(), InTexture->GetSurfaceHeight())
22 Записывает в Brush.TintColor значение InTint
23 Записывает в Brush.Margin значение InMargin
24 Записывает в Brush.Tiling значение InTiling
25 Записывает в Brush.ImageType значение InImageType
26 Записывает в Brush.DrawAs значение InDrawType
28 Возвращает MakeShareable(new FDeferredCleanupSlateBrush(Brush), [](FDeferredCleanupSlateBrush* ObjectToDelete) { BeginCleanup(ObjectToDelete); })
```

<a id="sym-1352071"></a>

## FDeferredCleanupSlateBrush::CreateBrush::__anon0423d5060202

Source/Runtime/Engine/Private/Slate/DeferredCleanupSlateBrush.cpp, строка 28 · function

```
FDeferredCleanupSlateBrush::CreateBrush::__anon0423d5060202(FDeferredCleanupSlateBrush* ObjectToDelete)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — []
28 Вызывает BeginCleanup(ObjectToDelete)
```

<a id="sym-1352072"></a>

## FDeferredCleanupSlateBrush::CreateBrush

Source/Runtime/Engine/Private/Slate/DeferredCleanupSlateBrush.cpp, строка 31 · function

```
TSharedRef<FDeferredCleanupSlateBrush> FDeferredCleanupSlateBrush::CreateBrush(UObject * InResource,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FLinearColor & InTint,ESlateBrushTileType::Type InTiling,ESlateBrushImageType::Type InImageType,ESlateBrushDrawType::Type InDrawType,const FMargin & InMargin)
```

AST · строки 31–50

```
40 Объявляет — FSlateBrush Brush;
41 Вызывает Brush.SetResourceObject(InResource)
42 Записывает в Brush.ImageSize значение InImageSize
43 Записывает в Brush.TintColor значение InTint
44 Записывает в Brush.Margin значение InMargin
45 Записывает в Brush.Tiling значение InTiling
46 Записывает в Brush.ImageType значение InImageType
47 Записывает в Brush.DrawAs значение InDrawType
49 Возвращает MakeShareable(new FDeferredCleanupSlateBrush(Brush), [](FDeferredCleanupSlateBrush* ObjectToDelete) { BeginCleanup(ObjectToDelete); })
```

<a id="sym-1352073"></a>

## FDeferredCleanupSlateBrush::CreateBrush::__anon0423d5060302

Source/Runtime/Engine/Private/Slate/DeferredCleanupSlateBrush.cpp, строка 49 · function

```
FDeferredCleanupSlateBrush::CreateBrush::__anon0423d5060302(FDeferredCleanupSlateBrush* ObjectToDelete)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Вызывает BeginCleanup(ObjectToDelete)
```

<a id="sym-1352074"></a>

## FDeferredCleanupSlateBrush::AddReferencedObjects

Source/Runtime/Engine/Private/Slate/DeferredCleanupSlateBrush.cpp, строка 52 · function

```
void FDeferredCleanupSlateBrush::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление InternalBrush.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает InternalBrush.AddReferencedObjects(Collector)
```

<a id="sym-1352075"></a>

## FDeferredCleanupSlateBrush::GetReferencerName

Source/Runtime/Engine/Private/Slate/DeferredCleanupSlateBrush.cpp, строка 57 · function

```
FString FDeferredCleanupSlateBrush::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDeferredCleanupSlateBrush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает TEXT("FDeferredCleanupSlateBrush")
```

<a id="sym-1352076"></a>

## HandlePerUserHitTestingToggled

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 36 · function

```
void HandlePerUserHitTestingToggled(IConsoleVariable * CVar)
```

AST · строки 36–39

```
38 Вызывает FSlateApplication::Get().InvalidateAllWidgets(false)
```

<a id="sym-1352077"></a>

## SGameLayerManager::SGameLayerManager

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 94 · function

```
SGameLayerManager::SGameLayerManager()
```

AST · строки 94–100

```
95 Инициализирует — : DefaultWindowTitleBarHeight(64.0f) , bIsGameUsingBorderlessWindow(false) , bUseScaledDPI(false) , CachedInverseDPIScale(0.0f)
99 Пустое тело функции.
```

<a id="sym-1352078"></a>

## SGameLayerManager::Construct

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 102 · function

```
void SGameLayerManager::Construct(const SGameLayerManager::FArguments & InArgs)
```

AST · строки 102–254

```
104 Записывает в bHasCustomPrepass значение true
105 Записывает в SceneViewport значение InArgs._SceneViewport
108 Если (GIsEditor)
110   Записывает в bEnablePerUserHitTesting значение false
113 Объявляет — TSharedRef<SDPIScaler> DPIScaler = SNew(SDPIScaler) .DPIScale(this, &SGameLayerManager::GetGameViewportDPIScale) [ // All user widgets live inside this vertical box. SAssignNew(WidgetHost, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TitleBarAreaVerticalBox, SWindowTitleBarArea) [ SAssignNew(WindowTitleBarVerticalBox, SBox) ] ] + SVerticalBox::Slot() [ SAssignNew(WindowOverlay, SOverlay) + SOverlay::Slot(static_cast<int32>(EGameLayerOrder::Player)) [ SAssignNew(PlayerCanvas, SCanvas) ] + SOverlay::Slot(static_cast<int32>(EGameLayerOrder::Viewport)) [ SAssignNew(ViewportSlotContainer, SBox) [ InArgs._Content.Widget ] ] + SOverlay::Slot(static_cast<int32>(EGameLayerOrder::TitleBar)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TitleBarAreaOverlay, SWindowTitleBarArea) [ SAssignNew(WindowTitleBarOverlay, SBox) ] ] ] + SOverlay::Slot(static_cast<int32>(EGameLayerOrder::Tooltip)) [ SNew(SPopup) [ SAssignNew(TooltipPresenter, STooltipPresenter) ] ] + SOverlay::Slot(static_cast<int32>(EGameLayerOrder::Debug)) [ SAssignNew(DebugCanvas, SDebugCanvas) .SceneViewport(InArgs._SceneViewport) .AddMetaData<FInvisibleToWidgetReflectorMetaData>(FInvisibleToWidgetReflectorMetaData()) ] ] ];
176 Операция — ChildSlot [ DPIScaler ]
181 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
182 Если (GameEngine != nullptr)
184   Объявляет — TSharedPtr<SWindow> GameViewportWindow = GameEngine->GameViewportWindow.Pin();
185   Если (GameViewportWindow.IsValid())
187     Вызывает TitleBarAreaOverlay->SetGameWindow(GameViewportWindow)
188     Вызывает TitleBarAreaVerticalBox->SetGameWindow(GameViewportWindow)
192 Записывает в DefaultTitleBarContentWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox).HeightOverride(this, &SGameLayerManager::GetDefaultWindowTitleBarHeight) ]
200 Вызывает TitleBarAreaOverlay->SetRequestToggleFullscreenCallback(FSimpleDelegate::CreateSP(this, &SGameLayerManager::RequestToggleFullscreen))
201 Вызывает TitleBarAreaVerticalBox->SetRequestToggleFullscreenCallback(FSimpleDelegate::CreateSP(this, &SGameLayerManager::RequestToggleFullscreen))
203 Вызывает SetWindowTitleBarState(nullptr, EWindowTitleBarMode::Overlay, false, false, false)
205 Записывает в bIsGameUsingBorderlessWindow значение GetDefault<UGeneralProjectSettings>()->bUseBorderlessWindow && PLATFORM_WINDOWS
207 Ветка препроцессора — #if UE_SLATE_WITH_GAMELAYER_CANVAS_VISIBILITY_COMMANDS
208   Вызывает CanvasVisibility::GameLayerManagerInstances.Add(this)
209   Если (!CanvasVisibility::CanvasVisibilityCVarOnChangedBound)
211     Объявляет — auto ShowHUD = [](IConsoleVariable* Variable, CanvasVisibility::CanvasType CanvasType) { bool bVisible = Variable->GetBool(); for (int32 Index = 0; Index < CanvasVisibility::GameLayerManagerInstances.Num(); ++Index) { if (SGameLayerManager* GameManagerInstance = CanvasVisibility::GameLayerManagerInstances[Index]) { switch (CanvasType) { case CanvasVisibility::CanvasType::PlayerCanvas: GameManagerInstance->ShowPlayerCanvas(bVisible); break; case CanvasVisibility::CanvasType::DebugCanvas: GameManagerInstance->ShowDebugCanvas(bVisible); break; case CanvasVisibility::CanvasType::Viewport: GameManagerInstance->ShowViewportSlot(bVisible); break; case CanvasVisibility::CanvasType::AllCanvases: GameManagerInstance->ShowViewportSlot(bVisible); GameManagerInstance->ShowDebugCanvas(bVisible); GameManagerInstance->ShowPlayerCanvas(bVisible); CanvasVisibility::ViewportSlotVisibilityConsoleValue = bVisible; CanvasVisibility::PlayerCanvasVisibilityConsoleValue = bVisible; CanvasVisibility::DebugCanvasVisibilityConsoleValue = bVisible; break; default: break; } } }; };
243     Вызывает CVarShowAllCanvases->AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda(ShowHUD, CanvasVisibility::CanvasType::AllCanvases))
244     Вызывает CVarShowPlayerCanvas->AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda(ShowHUD, CanvasVisibility::CanvasType::PlayerCanvas))
245     Вызывает CVarShowDebugCanvas->AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda(ShowHUD, CanvasVisibility::CanvasType::DebugCanvas))
246     Вызывает CVarShowViewportSlot->AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda(ShowHUD, CanvasVisibility::CanvasType::Viewport))
247     Записывает в CanvasVisibility::CanvasVisibilityCVarOnChangedBound значение true
250   Вызывает ShowViewportSlot(CanvasVisibility::ViewportSlotVisibilityConsoleValue)
251   Вызывает ShowDebugCanvas(CanvasVisibility::DebugCanvasVisibilityConsoleValue)
252   Вызывает ShowPlayerCanvas(CanvasVisibility::PlayerCanvasVisibilityConsoleValue)
```

<a id="sym-1352079"></a>

## SGameLayerManager::Construct::__anon3bb37a650102

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 212 · function

```
SGameLayerManager::Construct::__anon3bb37a650102(IConsoleVariable* Variable, CanvasVisibility::CanvasType CanvasType)
```

Лямбда AST · строки 212–242

```
211 Захват лямбды — []
213 Объявляет — bool bVisible = Variable->GetBool();
214 Цикл — for (int32 Index = 0; Index < CanvasVisibility::GameLayerManagerInstances.Num(); ++Index)
216   Если (SGameLayerManager* GameManagerInstance = CanvasVisibility::GameLayerManagerInstances[Index])
218     Выбор ветви — switch (CanvasType)
220       Ветка CanvasVisibility::CanvasType::PlayerCanvas
221         Вызывает GameManagerInstance->ShowPlayerCanvas(bVisible)
222         Выходит из ближайшего цикла или switch — break;
223       Ветка CanvasVisibility::CanvasType::DebugCanvas
224         Вызывает GameManagerInstance->ShowDebugCanvas(bVisible)
225         Выходит из ближайшего цикла или switch — break;
226       Ветка CanvasVisibility::CanvasType::Viewport
227         Вызывает GameManagerInstance->ShowViewportSlot(bVisible)
228         Выходит из ближайшего цикла или switch — break;
229       Ветка CanvasVisibility::CanvasType::AllCanvases
230         Вызывает GameManagerInstance->ShowViewportSlot(bVisible)
231         Вызывает GameManagerInstance->ShowDebugCanvas(bVisible)
232         Вызывает GameManagerInstance->ShowPlayerCanvas(bVisible)
233         Записывает в CanvasVisibility::ViewportSlotVisibilityConsoleValue значение bVisible
234         Записывает в CanvasVisibility::PlayerCanvasVisibilityConsoleValue значение bVisible
235         Записывает в CanvasVisibility::DebugCanvasVisibilityConsoleValue значение bVisible
236         Выходит из ближайшего цикла или switch — break;
237       Ветка default
238         Выходит из ближайшего цикла или switch — break;
241 Операция — ;
```

<a id="sym-1352080"></a>

## SGameLayerManager::SetSceneViewport

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 256 · function

```
void SGameLayerManager::SetSceneViewport(FSceneViewport * InSceneViewport)
```

AST · строки 256–260

```
258 Записывает в SceneViewport значение InSceneViewport
259 Вызывает DebugCanvas->SetSceneViewport(InSceneViewport)
```

<a id="sym-1352081"></a>

## SGameLayerManager::GetViewportWidgetHostGeometry

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 262 · function

```
FGeometry SGameLayerManager::GetViewportWidgetHostGeometry() const
```

Возвращает результат WidgetHost->GetTickSpaceGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает WidgetHost->GetTickSpaceGeometry()
```

<a id="sym-1352082"></a>

## SGameLayerManager::GetViewportWidgetHostPaintGeometry

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 267 · function

```
FGeometry SGameLayerManager::GetViewportWidgetHostPaintGeometry() const
```

Возвращает результат WidgetHost->GetPaintSpaceGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает WidgetHost->GetPaintSpaceGeometry()
```

<a id="sym-1352083"></a>

## SGameLayerManager::GetPlayerWidgetHostGeometry

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 272 · function

```
FGeometry SGameLayerManager::GetPlayerWidgetHostGeometry(ULocalPlayer * Player) const
```

AST · строки 272–282

```
274 Объявляет — TSharedPtr<FPlayerLayer> PlayerLayer = PlayerLayers.FindRef(Player);
275 Если ( PlayerLayer.IsValid() )
277   Возвращает PlayerLayer->Widget->GetTickSpaceGeometry()
280 Объявляет — static FGeometry Identity;
281 Возвращает Identity
```

<a id="sym-1352084"></a>

## SGameLayerManager::NotifyPlayerAdded

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 284 · function

```
void SGameLayerManager::NotifyPlayerAdded(int32 PlayerIndex,ULocalPlayer * AddedPlayer)
```

Передаёт управление UpdateLayout без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает UpdateLayout()
```

<a id="sym-1352085"></a>

## SGameLayerManager::NotifyPlayerRemoved

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 289 · function

```
void SGameLayerManager::NotifyPlayerRemoved(int32 PlayerIndex,ULocalPlayer * RemovedPlayer)
```

Передаёт управление UpdateLayout без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает UpdateLayout()
```

<a id="sym-1352086"></a>

## SGameLayerManager::AddWidgetForPlayer

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 294 · function

```
void SGameLayerManager::AddWidgetForPlayer(ULocalPlayer * Player,TSharedRef<SWidget> ViewportContent,const int32 ZOrder)
```

AST · строки 294–302

```
296 Объявляет — TSharedPtr<FPlayerLayer> PlayerLayer = FindOrCreatePlayerLayer(Player);
298 Операция — PlayerLayer->Widget->AddSlot(ZOrder) [ ViewportContent ]
```

<a id="sym-1352087"></a>

## SGameLayerManager::RemoveWidgetForPlayer

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 304 · function

```
void SGameLayerManager::RemoveWidgetForPlayer(ULocalPlayer * Player,TSharedRef<SWidget> ViewportContent)
```

AST · строки 304–322

```
306 Если (TSharedPtr<FPlayerLayer> PlayerLayer = PlayerLayers.FindRef(Player) )
308   Вызывает PlayerLayer->Widget->RemoveSlot(ViewportContent)
310 Иначе
313   Перебор — for (auto& PlayerLayerEntry : PlayerLayers)
315     Объявляет — const TSharedPtr<FPlayerLayer>& PlayerLayerRef = PlayerLayerEntry.Value;
316     Если (PlayerLayerRef->Widget->RemoveSlot(ViewportContent))
318       Завершает вызов без значения
```

<a id="sym-1352088"></a>

## SGameLayerManager::ClearWidgetsForPlayer

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 324 · function

```
void SGameLayerManager::ClearWidgetsForPlayer(ULocalPlayer * Player)
```

AST · строки 324–331

```
326 Объявляет — TSharedPtr<FPlayerLayer> PlayerLayer = PlayerLayers.FindRef(Player);
327 Если ( PlayerLayer.IsValid() )
329   Вызывает PlayerLayer->Widget->ClearChildren()
```

<a id="sym-1352089"></a>

## SGameLayerManager::FindLayerForPlayer

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 333 · function

```
TSharedPtr<IGameLayer> SGameLayerManager::FindLayerForPlayer(ULocalPlayer * Player,const FName & LayerName)
```

AST · строки 333–342

```
335 Объявляет — TSharedPtr<FPlayerLayer> PlayerLayer = PlayerLayers.FindRef(Player);
336 Если ( PlayerLayer.IsValid() )
338   Возвращает PlayerLayer->Layers.FindRef(LayerName)
341 Возвращает TSharedPtr<IGameLayer>()
```

<a id="sym-1352090"></a>

## SGameLayerManager::AddLayerForPlayer

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 344 · function

```
bool SGameLayerManager::AddLayerForPlayer(ULocalPlayer * Player,const FName & LayerName,TSharedRef<IGameLayer> Layer,int32 ZOrder)
```

AST · строки 344–366

```
346 Объявляет — TSharedPtr<FPlayerLayer> PlayerLayer = FindOrCreatePlayerLayer(Player);
347 Если ( PlayerLayer.IsValid() )
349   Объявляет — TSharedPtr<IGameLayer> ExistingLayer = PlayerLayer->Layers.FindRef(LayerName);
350   Если ( ExistingLayer.IsValid() )
352     Возвращает false
355   Вызывает PlayerLayer->Layers.Add(LayerName, Layer)
357   Операция — PlayerLayer->Widget->AddSlot(ZOrder) [ Layer->AsWidget() ]
362   Возвращает true
365 Возвращает false
```

<a id="sym-1352091"></a>

## SGameLayerManager::ClearWidgets

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 368 · function

```
void SGameLayerManager::ClearWidgets()
```

AST · строки 368–398

```
370 Вызывает PlayerCanvas->ClearChildren()
372 Перебор — for (const TWeakPtr<SWidget>& GameLayerWeak : GameLayers)
374   Если (const TSharedPtr<SWidget>& GameLayer = GameLayerWeak.Pin())
376     Вызывает WindowOverlay->RemoveSlot(GameLayer.ToSharedRef())
380 Вызывает GameLayers.Empty()
384 Цикл с условием — while (PlayerLayers.Num())
386   Объявляет — const auto LayerIt = PlayerLayers.CreateIterator();
387   Объявляет — const TSharedPtr<FPlayerLayer> Layer = LayerIt.Value();
389   Если (Layer.IsValid())
391     Записывает в Layer->Slot значение nullptr
394   Вызывает PlayerLayers.Remove(LayerIt.Key())
397 Вызывает SetWindowTitleBarState(nullptr, EWindowTitleBarMode::Overlay, false, false, false)
```

<a id="sym-1352092"></a>

## SGameLayerManager::AddGameLayer

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 400 · function

```
void SGameLayerManager::AddGameLayer(TSharedRef<SWidget> ViewportContent,int32 ZOrder)
```

AST · строки 400–410

```
402 Вызывает GameLayers.Add(ViewportContent)
404 Вызывает ensure(!WindowOverlay->HasSlotWithZOrder(ZOrder))
406 Операция — WindowOverlay->AddSlot(ZOrder) [ ViewportContent ]
```

<a id="sym-1352093"></a>

## SGameLayerManager::RemoveGameLayer

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 412 · function

```
void SGameLayerManager::RemoveGameLayer(TSharedRef<SWidget> ViewportContent)
```

Передаёт управление WindowOverlay->RemoveSlot с аргументами ViewportContent. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает WindowOverlay->RemoveSlot(ViewportContent)
```

<a id="sym-1352094"></a>

## SGameLayerManager::Tick

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 417 · function

```
void SGameLayerManager::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 417–424

```
421 Записывает в CachedGeometry значение AllottedGeometry
422 Вызывает UpdateLayout()
```

<a id="sym-1352095"></a>

## SGameLayerManager::OnPaint

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 426 · function

```
int32 SGameLayerManager::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 426–447

```
428 Вызывает SCOPED_NAMED_EVENT_TEXT("Paint: Game UI", FColor::Green)
429 Ветка препроцессора — #if WITH_EDITOR
430   Если (GIntraFrameDebuggingGameThread)
436     Возвращает FMath::Max(GetPersistentState().OutgoingLayerId, LayerId)
440 Объявляет — int32 ResultLayer = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
442 Ветка препроцессора — #if WITH_SLATE_NAVIGATION_DEBUGGING
443   Записывает в ResultLayer значение FSlateNavigationDebugger::Get().Paint(OutDrawElements, ResultLayer)
446 Возвращает ResultLayer
```

<a id="sym-1352096"></a>

## SGameLayerManager::OnVisualizeTooltip

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 449 · function

```
bool SGameLayerManager::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

AST · строки 449–454

```
451 Вызывает TooltipPresenter->SetContent(TooltipContent)
453 Возвращает true
```

<a id="sym-1352097"></a>

## SGameLayerManager::SetUseFixedDPIValue

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 456 · function

```
void SGameLayerManager::SetUseFixedDPIValue(const bool bInUseFixedDPI,const FIntPoint ViewportSize)
```

AST · строки 456–460

```
458 Записывает в bUseScaledDPI значение bInUseFixedDPI
459 Записывает в ScaledDPIViewportReference значение ViewportSize
```

<a id="sym-1352098"></a>

## SGameLayerManager::IsUsingFixedDPIValue

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 462 · function

```
bool SGameLayerManager::IsUsingFixedDPIValue() const
```

AST · строки 462–465

```
464 Возвращает bUseScaledDPI
```

<a id="sym-1352099"></a>

## SGameLayerManager::GetGameViewportDPIScale

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 467 · function

```
float SGameLayerManager::GetGameViewportDPIScale() const
```

AST · строки 467–499

```
469 Объявляет — const FSceneViewport* Viewport = SceneViewport.Get();
471 Если (Viewport == nullptr)
473   Возвращает 1
476 Объявляет — const UUserInterfaceSettings* UserInterfaceSettings = GetDefault<UUserInterfaceSettings>();
477 Объявляет — const FIntPoint ViewportSize = Viewport->GetSize();
478 Объявляет — float GameUIScale;
480 Если (bUseScaledDPI)
482   Объявляет — float DPIValue = UserInterfaceSettings->GetDPIScaleBasedOnSize(ScaledDPIViewportReference);
483   Объявляет — float ViewportScale = FMath::Min((float)ViewportSize.X / (float)ScaledDPIViewportReference.X, (float)ViewportSize.Y / (float)ScaledDPIViewportReference.Y);
485   Записывает в GameUIScale значение DPIValue * ViewportScale
487 Иначе
489   Записывает в GameUIScale значение UserInterfaceSettings->GetDPIScaleBasedOnSize(ViewportSize)
496 Объявляет — const float FinalUIScale = GameUIScale / Viewport->GetCachedGeometry().Scale;
498 Возвращает FinalUIScale
```

<a id="sym-1352100"></a>

## SGameLayerManager::GetDefaultWindowTitleBarHeight

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 501 · function

```
FOptionalSize SGameLayerManager::GetDefaultWindowTitleBarHeight() const
```

AST · строки 501–504

```
503 Возвращает DefaultWindowTitleBarHeight
```

<a id="sym-1352101"></a>

## SGameLayerManager::UpdateLayout

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 506 · function

```
void SGameLayerManager::UpdateLayout()
```

AST · строки 506–527

```
508 Если ( const FSceneViewport* Viewport = SceneViewport.Get() )
510   Если ( UWorld* World = Viewport->GetClient()->GetWorld() )
512     Если ( World->IsGameWorld() == false )
514       Вызывает PlayerLayers.Reset()
515       Завершает вызов без значения
518     Если ( UGameViewportClient* ViewportClient = World->GetGameViewport() )
520       Объявляет — const TArray<ULocalPlayer*>& GamePlayers = GEngine->GetGamePlayers(World);
522       Вызывает RemoveMissingPlayerLayers(GamePlayers)
523       Вызывает AddOrUpdatePlayerLayers(CachedGeometry, ViewportClient, GamePlayers)
```

<a id="sym-1352102"></a>

## SPlayerLayer::SLATE_BEGIN_ARGS

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 531 · function

```
SPlayerLayer::SLATE_BEGIN_ARGS(SPlayerLayer)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–534

```
533 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1352103"></a>

## SPlayerLayer::Construct

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 538 · function

```
void SPlayerLayer::Construct(const FArguments & InArgs,ULocalPlayer * InOwningPlayer)
```

AST · строки 538–543

```
540 Записывает в OwningPlayer значение InOwningPlayer
542 Вызывает SOverlay::Construct(SOverlay::FArguments())
```

<a id="sym-1352104"></a>

## SPlayerLayer::OnPaint

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 545 · function

```
int32 SPlayerLayer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 545–559

```
547 Объявляет — const int32 UserIndex = bEnablePerUserHitTesting && OwningPlayer.IsValid() ? FSlateApplication::Get().GetUserIndexForController(OwningPlayer->GetControllerId()) : INDEX_NONE;
550 Объявляет — const int32 OldUserIndex = Args.GetHittestGrid().GetUserIndex();
551 Вызывает Args.GetHittestGrid().SetUserIndex(UserIndex)
553 Объявляет — const int32 OutgoingLayer = SOverlay::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
556 Вызывает Args.GetHittestGrid().SetUserIndex(OldUserIndex)
558 Возвращает OutgoingLayer
```

<a id="sym-1352105"></a>

## SGameLayerManager::FindOrCreatePlayerLayer

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 564 · function

```
TSharedPtr<SGameLayerManager::FPlayerLayer> SGameLayerManager::FindOrCreatePlayerLayer(ULocalPlayer * LocalPlayer)
```

AST · строки 564–600

```
566 Объявляет — TSharedPtr<FPlayerLayer>* PlayerLayerPtr = PlayerLayers.Find(LocalPlayer);
567 Если ( PlayerLayerPtr == nullptr )
570   Объявляет — TSharedRef<FNavigationMetaData> StopNavigation = MakeShareable(new FNavigationMetaData());
571   Вызывает StopNavigation->SetNavigationStop(EUINavigation::Up)
572   Вызывает StopNavigation->SetNavigationStop(EUINavigation::Down)
573   Вызывает StopNavigation->SetNavigationStop(EUINavigation::Left)
574   Вызывает StopNavigation->SetNavigationStop(EUINavigation::Right)
575   Вызывает StopNavigation->SetNavigationStop(EUINavigation::Previous)
576   Вызывает StopNavigation->SetNavigationStop(EUINavigation::Next)
579   Объявляет — TSharedPtr<FPlayerLayer> NewLayer = MakeShareable(new FPlayerLayer());
582   Записывает в NewLayer->Widget значение SNew(SPlayerLayer, LocalPlayer) .AddMetaData(StopNavigation) .Clipping(EWidgetClipping::ClipToBoundsAlways)
588   Операция — PlayerCanvas->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Expose(NewLayer->Slot) [ NewLayer->Widget.ToSharedRef() ]
596   Записывает в PlayerLayerPtr значение &PlayerLayers.Add(LocalPlayer, NewLayer)
599 Возвращает *PlayerLayerPtr
```

<a id="sym-1352106"></a>

## SGameLayerManager::RemoveMissingPlayerLayers

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 602 · function

```
void SGameLayerManager::RemoveMissingPlayerLayers(const TArray<ULocalPlayer * > & GamePlayers)
```

AST · строки 602–615

```
605 Цикл — for (auto PlayerLayerIt = PlayerLayers.CreateIterator(); PlayerLayerIt; ++PlayerLayerIt)
607   Объявляет — ULocalPlayer* Key = Cast<ULocalPlayer>(PlayerLayerIt.Key().ResolveObjectPtr());
608   Если ((Key == nullptr) || !GamePlayers.Contains(Key))
610     Объявляет — const TSharedPtr<FPlayerLayer> Layer = PlayerLayerIt.Value();
611     Вызывает PlayerCanvas->RemoveSlot(Layer->Widget.ToSharedRef())
612     Вызывает PlayerLayerIt.RemoveCurrent()
```

<a id="sym-1352107"></a>

## SGameLayerManager::RemovePlayerWidgets

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 617 · function

```
void SGameLayerManager::RemovePlayerWidgets(ULocalPlayer * LocalPlayer)
```

AST · строки 617–625

```
619 Объявляет — TSharedPtr<FPlayerLayer> Layer;
620 Объявляет — const FObjectKey LocalPlayerKey(LocalPlayer);
621 Если (PlayerLayers.RemoveAndCopyValue(LocalPlayerKey, Layer))
623   Вызывает PlayerCanvas->RemoveSlot(Layer->Widget.ToSharedRef())
```

<a id="sym-1352108"></a>

## SGameLayerManager::AddOrUpdatePlayerLayers

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 627 · function

```
void SGameLayerManager::AddOrUpdatePlayerLayers(const FGeometry & AllottedGeometry,UGameViewportClient * ViewportClient,const TArray<ULocalPlayer * > & GamePlayers)
```

AST · строки 627–695

```
629 Если (GamePlayers.Num() == 0)
631   Завершает вызов без значения
634 Объявляет — ESplitScreenType::Type SplitType = ViewportClient->GetCurrentSplitscreenConfiguration();
635 Объявляет — TArray<struct FSplitscreenData>& SplitInfo = ViewportClient->SplitscreenInfo;
637 Объявляет — const float InverseDPIScale = ViewportClient->Viewport ? 1.0f / GetGameViewportDPIScale() : 1.0f;
639 Если (CachedInverseDPIScale != InverseDPIScale)
641   Вызывает Invalidate(EInvalidateWidget::Prepass)
642   Записывает в CachedInverseDPIScale значение InverseDPIScale
646 Цикл — for ( int32 PlayerIndex = 0; PlayerIndex < GamePlayers.Num(); PlayerIndex++ )
648   Объявляет — ULocalPlayer* Player = GamePlayers[PlayerIndex];
650   Если ( SplitType < SplitInfo.Num() )
653     Объявляет — FVector2D Position(0.0, 0.0);
654     Объявляет — FVector2D Size(0.0, 0.0);
656     Объявляет — TSharedPtr<FPlayerLayer> PlayerLayer = FindOrCreatePlayerLayer(Player);
657     Если (PlayerIndex < SplitInfo[SplitType].PlayerData.Num())
659       Объявляет — FPerPlayerSplitscreenData& SplitData = SplitInfo[SplitType].PlayerData[PlayerIndex];
660       Записывает в Size значение FVector2D(SplitData.SizeX, SplitData.SizeY)
662     Иначе
662       Если (SplitType == ESplitScreenType::None && GetDefault<UGameMapsSettings>()->bShowAllPlayerWidgetsWhenSplitscreenDisabled )
665         Объявляет — FPerPlayerSplitscreenData& SplitData = SplitInfo[SplitType].PlayerData[0];
666         Записывает в Size значение FVector2D(SplitData.SizeX, SplitData.SizeY)
669     Вызывает GetNormalizeRect(Player, Position, Size)
670     Записывает в Size значение Size * AllottedGeometry.GetLocalSize() * InverseDPIScale
671     Записывает в Position значение Position * AllottedGeometry.GetLocalSize() * InverseDPIScale
673     Если (WindowTitleBarState.Mode == EWindowTitleBarMode::VerticalBox && Size.Y > WindowTitleBarVerticalBox->GetDesiredSize().Y)
675       Обновляет Size.Y операцией -= с WindowTitleBarVerticalBox->GetDesiredSize().Y
678     Вызывает PlayerLayer->Slot->SetSize(Size)
679     Вызывает PlayerLayer->Slot->SetPosition(Position)
681   Иначе
683     Объявляет — TSharedPtr<FPlayerLayer> PlayerLayer = PlayerLayers.FindRef(Player);
684     Если (PlayerLayer.IsValid())
687       Объявляет — FVector2D Position(0.0, 0.0);
688       Объявляет — FVector2D Size(0.0, 0.0);
690       Вызывает PlayerLayer->Slot->SetSize(Size)
691       Вызывает PlayerLayer->Slot->SetPosition(Position)
```

<a id="sym-1352109"></a>

## SGameLayerManager::GetNormalizeRect

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 697 · function

```
bool SGameLayerManager::GetNormalizeRect(ULocalPlayer * LocalPlayer,FVector2D & OutPosition,FVector2D & OutSize) const
```

AST · строки 697–722

```
699 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SGameLayerManager_GetAspectRatioInset)
700 Если ( LocalPlayer )
702   Объявляет — FSceneViewProjectionData ProjectionData;
703   Если (LocalPlayer->GetProjectionData(LocalPlayer->ViewportClient->Viewport, ProjectionData))
705     Объявляет — const FIntRect ViewRect = ProjectionData.GetViewRect();
706     Объявляет — const FIntRect ConstrainedViewRect = ProjectionData.GetConstrainedViewRect();
708     Объявляет — const FIntPoint ViewportSize = LocalPlayer->ViewportClient->Viewport->GetSizeXY();
711     Записывает в OutPosition.X значение ConstrainedViewRect.Min.X / (float)ViewportSize.X
712     Записывает в OutPosition.Y значение ConstrainedViewRect.Min.Y / (float)ViewportSize.Y
714     Записывает в OutSize.X значение ConstrainedViewRect.Width() / (float)ViewportSize.X
715     Записывает в OutSize.Y значение ConstrainedViewRect.Height() / (float)ViewportSize.Y
717     Возвращает true
721 Возвращает false
```

<a id="sym-1352110"></a>

## SGameLayerManager::SetDefaultWindowTitleBarHeight

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 724 · function

```
void SGameLayerManager::SetDefaultWindowTitleBarHeight(float Height)
```

Выполняет присваивание DefaultWindowTitleBarHeight из Height. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 724–727

```
726 Записывает в DefaultWindowTitleBarHeight значение Height
```

<a id="sym-1352111"></a>

## SGameLayerManager::SetWindowTitleBarState

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 729 · function

```
void SGameLayerManager::SetWindowTitleBarState(const TSharedPtr<SWidget> & TitleBarContent,EWindowTitleBarMode Mode,bool bTitleBarDragEnabled,bool bWindowButtonsVisible,bool bTitleBarVisible)
```

AST · строки 729–742

```
731 Вызывает UE_LOGF(LogSlate, Log, "Updating window title bar state: %ls mode, drag %ls, window buttons %ls, title bar %ls", Mode == EWindowTitleBarMode::Overlay ? TEXT("overlay") : TEXT("vertical box"), bTitleBarDragEnabled ? TEXT("enabled") : TEXT("disabled"), bWindowButtonsVisible ? TEXT("visible") : TEXT("hidden"), bTitleBarVisible ? TEXT("visible") : TEXT("hidden"))
736 Записывает в WindowTitleBarState.ContentWidget значение TitleBarContent.IsValid() ? TitleBarContent : DefaultTitleBarContentWidget
737 Записывает в WindowTitleBarState.Mode значение Mode
738 Записывает в WindowTitleBarState.bTitleBarDragEnabled значение bTitleBarDragEnabled
739 Записывает в WindowTitleBarState.bWindowButtonsVisible значение bWindowButtonsVisible
740 Записывает в WindowTitleBarState.bTitleBarVisible значение bTitleBarVisible && bIsGameUsingBorderlessWindow
741 Вызывает UpdateWindowTitleBar()
```

<a id="sym-1352112"></a>

## SGameLayerManager::RestorePreviousWindowTitleBarState

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 744 · function

```
void SGameLayerManager::RestorePreviousWindowTitleBarState()
```

Передаёт управление SetWindowTitleBarState с аргументами nullptr, EWindowTitleBarMode::Overlay, false, false, false. Сам вызов записан как отдельная инструкция.

AST · строки 744–748

```
747 Вызывает SetWindowTitleBarState(nullptr, EWindowTitleBarMode::Overlay, false, false, false)
```

<a id="sym-1352113"></a>

## SGameLayerManager::SetWindowTitleBarVisibility

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 750 · function

```
void SGameLayerManager::SetWindowTitleBarVisibility(bool bIsVisible)
```

AST · строки 750–754

```
752 Записывает в WindowTitleBarState.bTitleBarVisible значение bIsVisible && bIsGameUsingBorderlessWindow
753 Вызывает UpdateWindowTitleBarVisibility()
```

<a id="sym-1352114"></a>

## SGameLayerManager::AsWidget

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 756 · function

```
TSharedRef<SWidget> SGameLayerManager::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает AsShared()
```

<a id="sym-1352115"></a>

## SGameLayerManager::CustomPrepass

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 761 · function

```
bool SGameLayerManager::CustomPrepass(float LayoutScaleMultiplier)
```

AST · строки 761–765

```
763 Вызывает SetIsProjectContentParent(true)
764 Возвращает true
```

<a id="sym-1352116"></a>

## SGameLayerManager::UpdateWindowTitleBar

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 767 · function

```
void SGameLayerManager::UpdateWindowTitleBar()
```

AST · строки 767–784

```
769 Если (WindowTitleBarState.ContentWidget.IsValid())
771   Если (WindowTitleBarState.Mode == EWindowTitleBarMode::Overlay)
773     Вызывает WindowTitleBarOverlay->SetContent(WindowTitleBarState.ContentWidget.ToSharedRef())
774     Вызывает TitleBarAreaOverlay->SetWindowButtonsVisibility(WindowTitleBarState.bWindowButtonsVisible)
776   Иначе
776     Если (WindowTitleBarState.Mode == EWindowTitleBarMode::VerticalBox)
778       Вызывает WindowTitleBarVerticalBox->SetContent(WindowTitleBarState.ContentWidget.ToSharedRef())
779       Вызывает TitleBarAreaVerticalBox->SetWindowButtonsVisibility(WindowTitleBarState.bWindowButtonsVisible)
783 Вызывает UpdateWindowTitleBarVisibility()
```

<a id="sym-1352117"></a>

## SGameLayerManager::UpdateWindowTitleBarVisibility

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 786 · function

```
void SGameLayerManager::UpdateWindowTitleBarVisibility()
```

AST · строки 786–799

```
788 Объявляет — const EVisibility VisibilityWhenEnabled = WindowTitleBarState.bTitleBarDragEnabled ? EVisibility::Visible : EVisibility::SelfHitTestInvisible;
789 Если (WindowTitleBarState.Mode == EWindowTitleBarMode::Overlay)
791   Вызывает TitleBarAreaOverlay->SetVisibility(WindowTitleBarState.bTitleBarVisible ? VisibilityWhenEnabled : EVisibility::Collapsed)
792   Вызывает TitleBarAreaVerticalBox->SetVisibility(EVisibility::Collapsed)
794 Иначе
794   Если (WindowTitleBarState.Mode == EWindowTitleBarMode::VerticalBox)
796     Вызывает TitleBarAreaOverlay->SetVisibility(EVisibility::Collapsed)
797     Вызывает TitleBarAreaVerticalBox->SetVisibility(WindowTitleBarState.bTitleBarVisible ? VisibilityWhenEnabled : EVisibility::Collapsed)
```

<a id="sym-1352118"></a>

## SGameLayerManager::RequestToggleFullscreen

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 801 · function

```
void SGameLayerManager::RequestToggleFullscreen()
```

AST · строки 801–808

```
804 Если (GEngine)
806   Вызывает GEngine->DeferredCommands.Add(TEXT("TOGGLE_FULLSCREEN"))
```

<a id="sym-1352119"></a>

## SGameLayerManager::ShowPlayerCanvas

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 810 · function

```
void SGameLayerManager::ShowPlayerCanvas(bool bIsVisible)
```

Передаёт управление PlayerCanvas->SetVisibility с аргументами bIsVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed. Сам вызов записан как отдельная инструкция.

AST · строки 810–813

```
812 Вызывает PlayerCanvas->SetVisibility(bIsVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed)
```

<a id="sym-1352120"></a>

## SGameLayerManager::ShowDebugCanvas

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 815 · function

```
void SGameLayerManager::ShowDebugCanvas(bool bIsVisible)
```

Передаёт управление DebugCanvas->SetVisibility с аргументами bIsVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed. Сам вызов записан как отдельная инструкция.

AST · строки 815–818

```
817 Вызывает DebugCanvas->SetVisibility(bIsVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed)
```

<a id="sym-1352121"></a>

## SGameLayerManager::ShowViewportSlot

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 820 · function

```
void SGameLayerManager::ShowViewportSlot(bool bIsVisible)
```

Передаёт управление ViewportSlotContainer->SetVisibility с аргументами bIsVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed. Сам вызов записан как отдельная инструкция.

AST · строки 820–823

```
822 Вызывает ViewportSlotContainer->SetVisibility(bIsVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed)
```

<a id="sym-1352122"></a>

## SGameLayerManager::~SGameLayerManager

Source/Runtime/Engine/Private/Slate/SGameLayerManager.cpp, строка 825 · function

```
SGameLayerManager::~SGameLayerManager()
```

AST · строки 825–830

```
827 Ветка препроцессора — #if UE_SLATE_WITH_GAMELAYER_CANVAS_VISIBILITY_COMMANDS
828   Вызывает CanvasVisibility::GameLayerManagerInstances.RemoveSingleSwap(this)
```

<a id="sym-1352123"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogViewport)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1352124"></a>

## GetWindowModeType

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 34 · prototype

```
EWindowMode::Type GetWindowModeType(EWindowMode::Type WindowMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1352125"></a>

## FSceneViewport::FSceneViewport

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 36 · function

```
FSceneViewport::FSceneViewport(FViewportClient * const InClient,const TSharedPtr<SViewport> & Widget)
```

AST · строки 36–46

```
37 Инициализирует — : FSceneViewport(Widget)
39 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ViewportClient = InClient;
41 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352126"></a>

## FSceneViewport::FSceneViewport

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 48 · function

```
FSceneViewport::FSceneViewport(UScriptViewportClient * const InClient,const TSharedPtr<SViewport> & Widget)
```

AST · строки 48–59

```
49 Инициализирует — : FSceneViewport(Widget)
51 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ViewportClient = InClient;
53 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Client = InClient;
55 Если (InClient)
57   Вызывает InClient->AddAssociation(*this)
```

<a id="sym-1352127"></a>

## FSceneViewport::FSceneViewport

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 61 · function

```
FSceneViewport::FSceneViewport(const TSharedPtr<SViewport> & InViewportWidget)
```

AST · строки 61–97

```
62 Инициализирует — : CurrentReplyState( FReply::Unhandled() ) , CachedCursorPos(-1, -1) , PreCaptureCursorPos(-1, -1) , SoftwareCursorPosition( 0, 0 ) , bIsSoftwareCursorVisible( false ) , DebugCanvasDrawer( new FDebugCanvasDrawer ) , ViewportWidget( InViewportWidget ) , NumMouseSamplesX( 0 ) , NumMouseSamplesY( 0 ) , MouseDelta( 0, 0 ) , bIsCursorVisible( true ) , bShouldCaptureMouseOnActivate( true ) , bRequiresVsync( false ) , bCameraCut( false ) , bUseSeparateRenderTarget( InViewportWidget.IsValid() ? !InViewportWidget->ShouldRenderDirectly() : true ) , bForceSeparateRenderTarget( false ) , bIsResizing( false ) , bForceViewportSize(false) , bPlayInEditorIsSimulate( false ) , bCursorHiddenDueToCapture( false ) , bHDRViewport(false) , MousePosBeforeHiddenDueToCapture( -1, -1 ) , RTTSize( 0, 0 ) , SceneTargetFormat( EPixelFormat::PF_A2B10G10R10 ) , NumTouches(0) , DisplayColorGamut(EDisplayColorGamut::sRGB_D65) , DisplayOutputFormat(EDisplayOutputFormat::SDR_sRGB) , MinimumLuminanceInNits(0.f) , MaximumLuminanceInNits(100.f) , MaximumFullFrameLuminanceInNits(100.f) , HDRPaperWhiteInNits(203.f) , LimitingColorSpace(UE::Color::EColorSpace::sRGB)
95 Записывает в bIsSlateViewport значение true
96 Записывает в RenderThreadSlateTexture значение new FSlateRenderTargetRHI(nullptr, 0, 0)
```

<a id="sym-1352128"></a>

## FSceneViewport::~FSceneViewport

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 99 · function

```
FSceneViewport::~FSceneViewport()
```

AST · строки 99–104

```
101 Вызывает Destroy()
103 Вызывает FlushRenderingCommands()
```

<a id="sym-1352129"></a>

## FSceneViewport::HasMouseCapture

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 106 · function

```
bool FSceneViewport::HasMouseCapture() const
```

AST · строки 106–109

```
108 Возвращает ViewportWidget.IsValid() && ViewportWidget.Pin()->HasMouseCapture()
```

<a id="sym-1352130"></a>

## FSceneViewport::HasFocus

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 111 · function

```
bool FSceneViewport::HasFocus() const
```

AST · строки 111–114

```
113 Возвращает FSlateApplication::Get().GetUserFocusedWidget(0) == ViewportWidget.Pin()
```

<a id="sym-1352131"></a>

## FSceneViewport::CaptureMouse

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 116 · function

```
void FSceneViewport::CaptureMouse(bool bCapture)
```

AST · строки 116–126

```
118 Если ( bCapture )
120   Вызывает CurrentReplyState.UseHighPrecisionMouseMovement( ViewportWidget.Pin().ToSharedRef() )
122 Иначе
124   Вызывает CurrentReplyState.ReleaseMouseCapture()
```

<a id="sym-1352132"></a>

## FSceneViewport::LockMouseToViewport

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 128 · function

```
void FSceneViewport::LockMouseToViewport(bool bLock)
```

AST · строки 128–138

```
130 Если ( bLock )
132   Вызывает CurrentReplyState.LockMouseToWidget( ViewportWidget.Pin().ToSharedRef() )
134 Иначе
136   Вызывает CurrentReplyState.ReleaseMouseLock()
```

<a id="sym-1352133"></a>

## FSceneViewport::ShowCursor

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 140 · function

```
void FSceneViewport::ShowCursor(bool bVisible)
```

AST · строки 140–173

```
142 Если ( bVisible && !bIsCursorVisible )
144   Если ( bIsSoftwareCursorVisible )
147     Объявляет — const int32 ClampedMouseX = FMath::Clamp<int32>(SoftwareCursorPosition.X, 1, SizeX - 2);
148     Объявляет — const int32 ClampedMouseY = FMath::Clamp<int32>(SoftwareCursorPosition.Y, 1, SizeY - 2);
150     Объявляет — const FVector2D NormalizedLocalMousePosition = FVector2D(ClampedMouseX, ClampedMouseY) / GetSizeXY();
151     Объявляет — const FVector2D AbsolutePosition = CachedGeometry.LocalToAbsolute(NormalizedLocalMousePosition * CachedGeometry.GetLocalSize());
153     Вызывает CurrentReplyState.SetMousePos(AbsolutePosition.IntPoint())
155     Вызывает CachedUnboundedCursorPos.Reset()
157   Иначе
160     Вызывает CurrentReplyState.SetMousePos( PreCaptureCursorPos )
161     Вызывает CachedUnboundedCursorPos.Reset()
164   Вызывает SetPreCaptureMousePosFromSlateCursor()
165   Записывает в bIsCursorVisible значение true
167 Иначе
167   Если ( !bVisible && bIsCursorVisible )
170     Вызывает SetPreCaptureMousePosFromSlateCursor()
171     Записывает в bIsCursorVisible значение false
```

<a id="sym-1352134"></a>

## FSceneViewport::SetUserFocus

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 175 · function

```
bool FSceneViewport::SetUserFocus(bool bFocus)
```

AST · строки 175–187

```
177 Если (bFocus)
179   Вызывает CurrentReplyState.SetUserFocus(ViewportWidget.Pin().ToSharedRef(), EFocusCause::SetDirectly, true)
181 Иначе
183   Вызывает CurrentReplyState.ClearUserFocus(true)
186 Возвращает bFocus
```

<a id="sym-1352135"></a>

## FSceneViewport::KeyState

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 189 · function

```
bool FSceneViewport::KeyState(FKey Key) const
```

Возвращает результат KeyStateMap.FindRef с аргументами  Key . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает KeyStateMap.FindRef( Key )
```

<a id="sym-1352136"></a>

## FSceneViewport::Destroy

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 194 · function

```
void FSceneViewport::Destroy()
```

AST · строки 194–201

```
196 Вызывает check(IsInGameThread())
198 Вызывает SetViewportClient(TStrongPtrVariant<FViewportClient>(nullptr))
200 Вызывает UpdateViewportRHI( true, 0, 0, EWindowMode::Windowed, PF_Unknown )
```

<a id="sym-1352137"></a>

## FSceneViewport::GetMouseX

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 203 · function

```
int32 FSceneViewport::GetMouseX() const
```

AST · строки 203–206

```
205 Возвращает CachedCursorPos.X
```

<a id="sym-1352138"></a>

## FSceneViewport::GetMouseY

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 208 · function

```
int32 FSceneViewport::GetMouseY() const
```

AST · строки 208–211

```
210 Возвращает CachedCursorPos.Y
```

<a id="sym-1352139"></a>

## FSceneViewport::GetMousePos

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 213 · function

```
void FSceneViewport::GetMousePos(FIntPoint & MousePosition,const bool bLocalPosition)
```

AST · строки 213–225

```
215 Если (bLocalPosition)
217   Записывает в MousePosition значение CachedCursorPos
219 Иначе
221   Объявляет — const FVector2D AbsoluteMousePos = CachedGeometry.LocalToAbsolute(FVector2D(CachedCursorPos.X / CachedGeometry.Scale, CachedCursorPos.Y / CachedGeometry.Scale));
222   Записывает в MousePosition.X значение AbsoluteMousePos.X
223   Записывает в MousePosition.Y значение AbsoluteMousePos.Y
```

<a id="sym-1352140"></a>

## FSceneViewport::GetUnboundedMousePos

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 227 · function

```
void FSceneViewport::GetUnboundedMousePos(FIntPoint & OutUnboundedMousePosition,const bool bLocalPosition)
```

AST · строки 227–246

```
229 Если (const FIntPoint* UnboundedPosition = CachedUnboundedCursorPos.GetPtrOrNull())
231   Если (bLocalPosition)
233     Записывает в OutUnboundedMousePosition значение *UnboundedPosition
235   Иначе
237     Объявляет — const FVector2D AbsoluteMousePos = CachedGeometry.LocalToAbsolute(FVector2D(UnboundedPosition->X / CachedGeometry.Scale, UnboundedPosition->Y / CachedGeometry.Scale));
238     Записывает в OutUnboundedMousePosition.X значение AbsoluteMousePos.X
239     Записывает в OutUnboundedMousePosition.Y значение AbsoluteMousePos.Y
242 Иначе
244   Вызывает GetMousePos(OutUnboundedMousePosition, bLocalPosition)
```

<a id="sym-1352141"></a>

## FSceneViewport::SetMouse

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 248 · function

```
void FSceneViewport::SetMouse(int32 X,int32 Y)
```

AST · строки 248–254

```
250 Объявляет — const FVector2D NormalizedLocalMousePosition = FVector2D(X, Y) / GetSizeXY();
251 Объявляет — FVector2D AbsolutePos = CachedGeometry.LocalToAbsolute(NormalizedLocalMousePosition * CachedGeometry.GetLocalSize());
252 Вызывает FSlateApplication::Get().SetCursorPos( AbsolutePos.RoundToVector() )
253 Записывает в CachedUnboundedCursorPos значение CachedCursorPos = FIntPoint(X, Y)
```

<a id="sym-1352142"></a>

## FSceneViewport::ProcessInput

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 256 · function

```
void FSceneViewport::ProcessInput(float DeltaTime)
```

AST · строки 256–259

```
257 Пустое тело функции.
```

<a id="sym-1352143"></a>

## FSceneViewport::UpdateCachedCursorPos

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 261 · function

```
void FSceneViewport::UpdateCachedCursorPos(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,bool bIsMoveEvent)
```

AST · строки 261–303

```
263 Объявляет — const FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetUserForInputDevice(InMouseEvent.GetInputDeviceId());
264 Если (UserId == FSlateApplication::SlateAppPrimaryPlatformUser)
266   Объявляет — FVector2D LocalPixelMousePos = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
268   Объявляет — const FVector2D ToViewportPixelScale = UE::Slate::Viewport::GetViewportLocalToPixelScale(InGeometry, FVector2D(SizeX, SizeY));
270   Записывает в LocalPixelMousePos.X значение FMath::Clamp(LocalPixelMousePos.X * ToViewportPixelScale.X, (double)TNumericLimits<int32>::Min(), (double)TNumericLimits<int32>::Max())
271   Записывает в LocalPixelMousePos.Y значение FMath::Clamp(LocalPixelMousePos.Y * ToViewportPixelScale.Y, (double)TNumericLimits<int32>::Min(), (double)TNumericLimits<int32>::Max())
273   Объявляет — const FIntPoint NewPos = LocalPixelMousePos.IntPoint();
274   Объявляет — const FIntPoint Delta = NewPos - CachedCursorPos;
276   Объявляет — const int32 PixelWidth = FMath::RoundToInt32(FMath::Clamp(InGeometry.Size.X * ToViewportPixelScale.X, (double)TNumericLimits<int32>::Min(), (double)TNumericLimits<int32>::Max()));
277   Объявляет — const int32 PixelHeight = FMath::RoundToInt32(FMath::Clamp(InGeometry.Size.Y * ToViewportPixelScale.Y, (double)TNumericLimits<int32>::Min(), (double)TNumericLimits<int32>::Max()));
279   Записывает в CachedCursorPos значение NewPos
281   Если (CachedUnboundedCursorPos.IsSet())
283     Если (NewPos.X > 0 && NewPos.X < PixelWidth - 1 && NewPos.Y > 0 && NewPos.Y < PixelHeight - 1)
286       Записывает в CachedUnboundedCursorPos значение CachedUnboundedCursorPos.GetValue() + Delta
288     Иначе
288       Если (bIsMoveEvent)
293         Объявляет — const FIntPoint UnboundDelta = (InMouseEvent.GetCursorDelta() * ToViewportPixelScale).IntPoint();
294         Записывает в CachedUnboundedCursorPos значение CachedUnboundedCursorPos.GetValue() + UnboundDelta
297   Иначе
300     Записывает в CachedUnboundedCursorPos значение CachedCursorPos
```

<a id="sym-1352144"></a>

## FSceneViewport::UpdateCachedGeometry

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 305 · function

```
void FSceneViewport::UpdateCachedGeometry(const FGeometry & InGeometry)
```

Выполняет присваивание CachedGeometry из InGeometry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в CachedGeometry значение InGeometry
```

<a id="sym-1352145"></a>

## FSceneViewport::UpdateModifierKeys

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 310 · function

```
void FSceneViewport::UpdateModifierKeys(const FPointerEvent & InMouseEvent)
```

AST · строки 310–320

```
312 Вызывает KeyStateMap.Add(EKeys::LeftAlt, InMouseEvent.IsLeftAltDown())
313 Вызывает KeyStateMap.Add(EKeys::RightAlt, InMouseEvent.IsRightAltDown())
314 Вызывает KeyStateMap.Add(EKeys::LeftControl, InMouseEvent.IsLeftControlDown())
315 Вызывает KeyStateMap.Add(EKeys::RightControl, InMouseEvent.IsRightControlDown())
316 Вызывает KeyStateMap.Add(EKeys::LeftShift, InMouseEvent.IsLeftShiftDown())
317 Вызывает KeyStateMap.Add(EKeys::RightShift, InMouseEvent.IsRightShiftDown())
318 Вызывает KeyStateMap.Add(EKeys::LeftCommand, InMouseEvent.IsLeftCommandDown())
319 Вызывает KeyStateMap.Add(EKeys::RightCommand, InMouseEvent.IsRightCommandDown())
```

<a id="sym-1352146"></a>

## FSceneViewport::ApplyModifierKeys

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 322 · function

```
void FSceneViewport::ApplyModifierKeys(const FModifierKeysState & InKeysState,const uint64 Timestamp)
```

AST с фрагментами · строки 322–359

```
324 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
326 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue)
329 Объявляет — const FInputDeviceId DefaultInputDevice = IPlatformInputDeviceMapper::Get().GetDefaultInputDevice();
332 Объявляет — FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
334 Если (InKeysState.IsLeftAltDown())
336   Вызывает ClientPtr->InputKey(FInputKeyEventArgs(this, DefaultInputDevice, EKeys::LeftAlt, IE_Pressed, Timestamp))
338 Если (InKeysState.IsRightAltDown())
340   Вызывает ClientPtr->InputKey(FInputKeyEventArgs(this, DefaultInputDevice, EKeys::RightAlt, IE_Pressed, Timestamp))
342 Если (InKeysState.IsLeftControlDown())
344   Вызывает ClientPtr->InputKey(FInputKeyEventArgs(this, DefaultInputDevice, EKeys::LeftControl, IE_Pressed, Timestamp))
346 Если (InKeysState.IsRightControlDown())
348   Вызывает ClientPtr->InputKey(FInputKeyEventArgs(this, DefaultInputDevice, EKeys::RightControl, IE_Pressed, Timestamp))
350 Если (InKeysState.IsLeftShiftDown())
352   Вызывает ClientPtr->InputKey(FInputKeyEventArgs(this, DefaultInputDevice, EKeys::LeftShift, IE_Pressed, Timestamp))
354 Если (InKeysState.IsRightShiftDown())
356   Вызывает ClientPtr->InputKey(FInputKeyEventArgs(this, DefaultInputDevice, EKeys::RightShift, IE_Pressed, Timestamp))
```

<a id="sym-1352147"></a>

## FSceneViewport::ProcessAccumulatedPointerInput

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 361 · function

```
void FSceneViewport::ProcessAccumulatedPointerInput()
```

AST с фрагментами · строки 361–424

```
363 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
365 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!ClientPtr)
368 Завершает вызов без значения
372 Объявляет — FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
374 Объявляет — const bool bViewportHasCapture = ViewportWidget.IsValid() && ViewportWidget.Pin()->HasMouseCapture();
376 Вызывает ClientPtr->ProcessAccumulatedPointerInput(this)
378 Если (NumMouseSamplesX > 0 || NumMouseSamplesY > 0)
380   Объявляет — const float DeltaTime = FApp::GetDeltaTime();
381   Объявляет — FInputDeviceId DefaultInputDevice = IPlatformInputDeviceMapper::Get().GetDefaultInputDevice();
383   Объявляет — const uint64 MoseRecentMouseTimestamp = 0u;
385   Объявляет — FInputKeyEventArgs MouseXArgs (this, DefaultInputDevice, EKeys::MouseX, MouseDelta.X, DeltaTime, NumMouseSamplesX, MoseRecentMouseTimestamp);
386   Вызывает ClientPtr->InputAxis(MouseXArgs)
388   Объявляет — FInputKeyEventArgs MouseYArgs (this, DefaultInputDevice, EKeys::MouseY, MouseDelta.Y, DeltaTime, NumMouseSamplesY, MoseRecentMouseTimestamp);
389   Вызывает ClientPtr->InputAxis(MouseYArgs)
392 Если ( bCursorHiddenDueToCapture )
394   Выбор ветви — switch (ClientPtr->GetMouseCaptureMode())
396     Ветка EMouseCaptureMode::NoCapture
397     Ветка EMouseCaptureMode::CaptureDuringMouseDown
398     Ветка EMouseCaptureMode::CaptureDuringRightMouseDown
399       Если ( !bViewportHasCapture )
401         Объявляет — bool bShouldMouseBeVisible = ClientPtr->GetCursor(this, GetMouseX(), GetMouseY()) != EMouseCursor::None;
403         Объявляет — UWorld* World = ClientPtr->GetWorld();
404         Если ( World && World->IsGameWorld() && World->GetGameInstance() )
406           Объявляет — APlayerController* PC = World->GetGameInstance()->GetFirstLocalPlayerController();
407           Обновляет bShouldMouseBeVisible операцией &= с PC && PC->ShouldShowMouseCursor()
410         Если ( bShouldMouseBeVisible )
412           Записывает в bCursorHiddenDueToCapture значение false
413           Вызывает CurrentReplyState.SetMousePos(MousePosBeforeHiddenDueToCapture)
414           Записывает в MousePosBeforeHiddenDueToCapture значение FIntPoint(-1, -1)
417       Выходит из ближайшего цикла или switch — break;
421 Записывает в MouseDelta значение FIntPoint::ZeroValue
422 Записывает в NumMouseSamplesX значение 0
423 Записывает в NumMouseSamplesY значение 0
```

<a id="sym-1352148"></a>

## FSceneViewport::VirtualDesktopPixelToViewport

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 426 · function

```
FVector2D FSceneViewport::VirtualDesktopPixelToViewport(FIntPoint VirtualDesktopPointPx) const
```

AST · строки 426–433

```
429 Объявляет — const FVector2D TransformedPoint = CachedGeometry.AbsoluteToLocal(FVector2D(VirtualDesktopPointPx.X, VirtualDesktopPointPx.Y));
432 Возвращает FVector2D( TransformedPoint.X / SizeX * CachedGeometry.Scale, TransformedPoint.Y / SizeY * CachedGeometry.Scale)
```

<a id="sym-1352149"></a>

## FSceneViewport::ViewportToVirtualDesktopPixel

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 435 · function

```
FIntPoint FSceneViewport::ViewportToVirtualDesktopPixel(FVector2D ViewportCoordinate) const
```

AST · строки 435–444

```
438 Объявляет — const FVector2D LocalCoordinateInSu = FVector2D( ViewportCoordinate.X * SizeX, ViewportCoordinate.Y * SizeY );
440 Объявляет — const FVector2D TransformedPoint = FVector2D( CachedGeometry.LocalToAbsolute( LocalCoordinateInSu ) );
443 Возвращает FIntPoint( FMath::TruncToInt(TransformedPoint.X / CachedGeometry.Scale), FMath::TruncToInt(TransformedPoint.Y / CachedGeometry.Scale) )
```

<a id="sym-1352150"></a>

## RetrieveStereoRenderTargetManager

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 446 · function

```
IStereoRenderTargetManager * RetrieveStereoRenderTargetManager(bool bIsStereoRenderingAllowed)
```

AST · строки 446–452

```
448 Возвращает (bIsStereoRenderingAllowed && GEngine->StereoRenderingDevice.IsValid() && GEngine->StereoRenderingDevice->IsStereoEnabledOnNextFrame()) ? GEngine->StereoRenderingDevice->GetRenderTargetManager() : nullptr
```

<a id="sym-1352151"></a>

## ComputeSceneViewportHDRMetaData

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 454 · function

```
void ComputeSceneViewportHDRMetaData(FHDRMetaData & OutHDRMetaData,const FVector2D & WindowTopLeft,const FVector2D & WindowBottomRight,void * OSWindow,bool bIsStereoRenderingAllowed)
```

AST · строки 454–474

```
457 Объявляет — IStereoRenderTargetManager* const StereoRenderTargetManager = RetrieveStereoRenderTargetManager(bIsStereoRenderingAllowed);
458 Если (StereoRenderTargetManager && StereoRenderTargetManager->HDRGetMetaDataForStereo(OutHDRMetaData.DisplayOutputFormat, OutHDRMetaData.DisplayColorGamut, OutHDRMetaData.bHDRSupported))
461   Записывает в OutHDRMetaData.MinimumLuminanceInNits значение OutHDRMetaData.bHDRSupported ? .1f : 0.f
462   Записывает в OutHDRMetaData.MaximumLuminanceInNits значение OutHDRMetaData.bHDRSupported ? 1000.f : 100.f
463   Записывает в OutHDRMetaData.MaximumFullFrameLuminanceInNits значение OutHDRMetaData.bHDRSupported ? 600.f : 100.f
464   Записывает в OutHDRMetaData.HDRPaperWhiteInNits значение 203.f
465   Записывает в OutHDRMetaData.LimitingColorSpace значение OutHDRMetaData.bHDRSupported ? UE::Color::FColorSpace::GetP3D65() : UE::Color::FColorSpace::GetSRGB()
466   Завершает вызов без значения
469 Вызывает HDRGetMetaDataForWindow( OutHDRMetaData, WindowTopLeft, WindowBottomRight, OSWindow)
```

<a id="sym-1352152"></a>

## UE::Private::__anonf4c2da2e0111::FSceneViewportPaintScope::FSceneViewportPaintScope

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 485 · function

```
UE::Private::__anonf4c2da2e0111::FSceneViewportPaintScope::FSceneViewportPaintScope(const FViewportClient * const Client)
```

AST · строки 485–491

```
489 Инициализирует — : SceneScope(MakeSceneRegistration(Client))
490 Пустое тело функции.
```

<a id="sym-1352153"></a>

## UE::Private::__anonf4c2da2e0111::FSceneViewportPaintScope::MakeSceneRegistration

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 494 · function

```
FSceneRegistrationScope UE::Private::__anonf4c2da2e0111::FSceneViewportPaintScope::MakeSceneRegistration(const FViewportClient * const Client)
```

AST · строки 494–498

```
496 Объявляет — const UWorld* const World = Client ? Client->GetWorld() : nullptr;
497 Возвращает FSlateApplication::Get().GetRenderer()->RegisterCurrentScene(World ? World->Scene : nullptr)
```

<a id="sym-1352154"></a>

## FSceneViewport::Paint

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 505 · function

```
TUniquePtr<UE::Slate::FPaintScope> FSceneViewport::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,const int32 LayerId,const FWidgetStyle & InWidgetStyle,const bool bParentEnabled)
```

AST с фрагментами · строки 505–588

```
507 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* const ClientPtr = ViewportClient;
509 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Switch to the viewport clients world before resizing FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
513 Объявляет — TUniquePtr PaintScope = MakeUnique<UE::Private::FSceneViewportPaintScope>(ClientPtr);
516 Если (!bForceViewportSize)
521   Объявляет — FVector2D TopLeft = AllottedGeometry.GetAbsolutePosition();
522   Объявляет — FVector2D BottomRight = TopLeft + AllottedGeometry.GetDrawSize();
523   Объявляет — FIntPoint DrawSize = FIntPoint(FMath::RoundToInt(BottomRight.X) - FMath::RoundToInt(TopLeft.X), FMath::RoundToInt(BottomRight.Y) - FMath::RoundToInt(TopLeft.Y));
524   Объявляет — bool bIsHDREnabled = IsHDREnabled();
526   Объявляет — SWindow* PaintWindow = OutDrawElements.GetPaintWindow();
527   Объявляет — bool bHDRStale = (bIsHDREnabled != bHDRViewport);
528   Если (PaintWindow)
530     Объявляет — FHDRMetaData OutHDRMetaData;
531     Вызывает ComputeSceneViewportHDRMetaData( OutHDRMetaData, PaintWindow->GetPositionInScreen(), PaintWindow->GetPositionInScreen() + PaintWindow->GetSizeInScreen(), PaintWindow->GetNativeWindow()->GetOSWindowHandle(), IsStereoRenderingAllowed())
538     Записывает в bHDRStale значение DisplayOutputFormat != OutHDRMetaData.DisplayOutputFormat
539     Обновляет bHDRStale операцией |= с DisplayColorGamut != OutHDRMetaData.DisplayColorGamut
540     Обновляет bHDRStale операцией |= с MinimumLuminanceInNits != OutHDRMetaData.MinimumLuminanceInNits
541     Обновляет bHDRStale операцией |= с MaximumLuminanceInNits != OutHDRMetaData.MaximumLuminanceInNits
542     Обновляет bHDRStale операцией |= с MaximumFullFrameLuminanceInNits != OutHDRMetaData.MaximumFullFrameLuminanceInNits
543     Обновляет bHDRStale операцией |= с HDRPaperWhiteInNits != OutHDRMetaData.HDRPaperWhiteInNits
544     Обновляет bHDRStale операцией |= с LimitingColorSpace != OutHDRMetaData.LimitingColorSpace
545     Обновляет bHDRStale операцией |= с bHDRViewport != OutHDRMetaData.bHDRSupported
548   Если (GetSizeXY() != DrawSize || bHDRStale)
550     Если (TSharedPtr<SWindow> Window = FindWindow())
555       Вызывает ensure(PaintWindow == Window.Get())
558       Объявляет — const bool bResizeTargetValid = Window->IsViewportSizeDrivenByWindow() || (GIsEditor && IsStereoRenderingAllowed());
561       Если (bResizeTargetValid)
563         Если (ViewportWidget.Pin()->ShouldRenderDirectly())
565           Записывает в InitialPositionX значение FMath::Max(0.0f, AllottedGeometry.AbsolutePosition.X)
566           Записывает в InitialPositionY значение FMath::Max(0.0f, AllottedGeometry.AbsolutePosition.Y)
569         Вызывает ResizeViewport(FMath::Max(0, DrawSize.X), FMath::Max(0, DrawSize.Y), Window->GetWindowMode())
576   Иначе
576     Если (GIsEditor && IsStereoRenderingAllowed())
578       Если (TSharedPtr<SWindow> Window = FindWindow())
580         Вызывает ensure(PaintWindow == Window.Get())
582         Вызывает FSlateApplication::Get().GetRenderer()->UpdateFullscreenState(Window.ToSharedRef())
587 Возвращает PaintScope
```

<a id="sym-1352155"></a>

## FSceneViewport::IsForegroundWindow

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 590 · function

```
bool FSceneViewport::IsForegroundWindow() const
```

AST · строки 590–602

```
592 Объявляет — bool bIsForeground = false;
593 Если ( ViewportWidget.IsValid() )
595   Если (TSharedPtr<SWindow> Window = FindWindow())
597     Записывает в bIsForeground значение Window->GetNativeWindow()->IsForegroundWindow()
601 Возвращает bIsForeground
```

<a id="sym-1352156"></a>

## FSceneViewport::OnCursorQuery

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 604 · function

```
FCursorReply FSceneViewport::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

AST с фрагментами · строки 604–641

```
606 Если (bCursorHiddenDueToCapture)
608   Возвращает FCursorReply::Cursor(EMouseCursor::None)
611 Объявляет — EMouseCursor::Type MouseCursorToUse = EMouseCursor::Default;
615 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
617 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue)
620 Объявляет — const int32 MouseX = GetMouseX();
621 Объявляет — const int32 MouseY = GetMouseY();
622 Записывает в MouseCursorToUse значение ClientPtr->GetCursor(this, MouseX, MouseY)
626 Если (IsRunningGame() && GEngine && GEngine->GameViewport && MouseCursorToUse != EMouseCursor::None)
628   Объявляет — TSharedPtr<SWindow> Window = GEngine->GameViewport->GetWindow();
629   Если (Window.IsValid())
631     Объявляет — FCursorReply Reply = Window->OnCursorQuery(MyGeometry, CursorEvent);
632     Если (Reply.IsEventHandled())
634       Возвращает Reply
640 Возвращает FCursorReply::Cursor(MouseCursorToUse)
```

<a id="sym-1352157"></a>

## FSceneViewport::OnMapCursor

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 643 · function

```
TOptional<TSharedRef<SWidget>> FSceneViewport::OnMapCursor(const FCursorReply & CursorReply)
```

AST с фрагментами · строки 643–653

```
645 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
647 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue)
650 Возвращает ClientPtr->MapCursor(this, CursorReply)
652 Возвращает ISlateViewport::OnMapCursor(CursorReply)
```

<a id="sym-1352158"></a>

## FSceneViewport::OnMouseButtonDown

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 655 · function

```
FReply FSceneViewport::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST с фрагментами · строки 655–729

```
659 Записывает в CurrentReplyState значение FReply::Handled().PreventThrottling()
661 Вызывает KeyStateMap.Add(InMouseEvent.GetEffectingButton(), true)
662 Вызывает UpdateModifierKeys(InMouseEvent)
664 Вызывает UpdateCachedGeometry(InGeometry)
665 Вызывает UpdateCachedCursorPos(InGeometry, InMouseEvent)
667 Объявляет — const uint32 DownButtonsCount = InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) + InMouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton) + InMouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
672 Если (DownButtonsCount == 1)
674   Записывает в CachedUnboundedCursorPos значение CachedCursorPos
678 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
680 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
682 Если (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue)
686   Если (!HasFocus())
688     Объявляет — FModifierKeysState KeysState = FSlateApplication::Get().GetModifierKeys();
689     Вызывает ApplyModifierKeys(KeysState, InMouseEvent.GetEventTimestamp())
692   Объявляет — const bool bTemporaryCapture = ClientPtr->GetMouseCaptureMode() == EMouseCaptureMode::CaptureDuringMouseDown || (ClientPtr->GetMouseCaptureMode() == EMouseCaptureMode::CaptureDuringRightMouseDown && InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton);
697   Объявляет — const bool bProcessInputPrimary = !IsCurrentlyGameViewport() || HasMouseCapture() || ClientPtr->GetMouseCaptureMode() == EMouseCaptureMode::CapturePermanently_IncludingInitialMouseDown;
700   Объявляет — const bool bAnyMenuWasVisible = FSlateApplication::Get().AnyMenusVisible();
703   Если (bTemporaryCapture || bProcessInputPrimary)
705     Если (!ClientPtr->InputKey(FInputKeyEventArgs(this, InMouseEvent.GetInputDeviceId(), InMouseEvent.GetEffectingButton(), IE_Pressed, 1.0f, InMouseEvent.IsTouchEvent(), InMouseEvent.GetEventTimestamp())))
707       Записывает в CurrentReplyState значение FReply::Unhandled()
712   Объявляет — const bool bNewMenuWasOpened = !bAnyMenuWasVisible && FSlateApplication::Get().AnyMenusVisible();
714   Объявляет — const bool bPermanentCapture = ClientPtr->GetMouseCaptureMode() == EMouseCaptureMode::CapturePermanently || ClientPtr->GetMouseCaptureMode() == EMouseCaptureMode::CapturePermanently_IncludingInitialMouseDown;
718   Если (FSlateApplication::Get().IsActive() && !ClientPtr->IgnoreInput() && !bNewMenuWasOpened && // We should not focus the viewport if a menu was opened as it would close the menu (bPermanentCapture || bTemporaryCapture))
722     Записывает в CurrentReplyState значение AcquireFocusAndCapture(FIntPoint(InMouseEvent.GetScreenSpacePosition().X, InMouseEvent.GetScreenSpacePosition().Y), EFocusCause::Mouse)
727 Вызывает CurrentReplyState.PreventThrottling()
728 Возвращает CurrentReplyState
```

<a id="sym-1352159"></a>

## FSceneViewport::AcquireFocusAndCapture

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 731 · function

```
FReply FSceneViewport::AcquireFocusAndCapture(FIntPoint MousePosition,EFocusCause FocusCause)
```

AST · строки 731–791

```
733 Записывает в bShouldCaptureMouseOnActivate значение false
735 Объявляет — FReply ReplyState = FReply::Handled().PreventThrottling();
737 Объявляет — TSharedRef<SViewport> ViewportWidgetRef = ViewportWidget.Pin().ToSharedRef();
740 Вызывает ReplyState.SetUserFocus(ViewportWidgetRef, FocusCause)
742 Объявляет — FViewportClient& ViewportClientRef = GetClientChecked();
743 Объявляет — UWorld* World = ViewportClientRef.GetWorld();
744 Если (World && World->IsGameWorld() && World->GetGameInstance() && (World->GetGameInstance()->GetFirstLocalPlayerController() || World->IsPlayInEditor()))
746   Вызывает ReplyState.CaptureMouse(ViewportWidgetRef)
748   Если (ViewportClientRef.LockDuringCapture())
750     Вызывает ReplyState.LockMouseToWidget(ViewportWidgetRef)
753   Объявляет — APlayerController* PC = World->GetGameInstance()->GetFirstLocalPlayerController();
754   Объявляет — const bool bShouldShowMouseCursor = PC && PC->ShouldShowMouseCursor();
756   Если (ViewportClientRef.HideCursorDuringCapture() && bShouldShowMouseCursor)
758     Записывает в bCursorHiddenDueToCapture значение true
759     Записывает в MousePosBeforeHiddenDueToCapture значение MousePosition
763     Объявляет — TSharedPtr<SWindow> Window = FindWindow();
764     Если (FSlateApplication::Get().GetTransformFullscreenMouseInput() && !GIsEditor && Window.IsValid() && Window->GetWindowMode() == EWindowMode::Fullscreen)
766       Объявляет — const FDisplayMetrics& CachedDisplayMetrics = FSlateApplication::Get().GetCachedDisplayMetricsByRef();
767       Объявляет — const FVector2f DisplaySize = CachedDisplayMetrics.MonitorInfo.IsEmpty() ? FVector2f((float)CachedDisplayMetrics.PrimaryDisplayWidth, (float)CachedDisplayMetrics.PrimaryDisplayHeight) : Window->GetFullScreenInfo().GetSize();
770       Объявляет — const FVector2f CorrectionScale = DisplaySize / Window->GetSizeInScreen();
771       Объявляет — const FVector2f PositionInScreen = Window->GetPositionInScreen();
772       Объявляет — FVector2f AdjustedMousePosition = FVector2f(MousePosition);
773       Обновляет AdjustedMousePosition операцией -= с PositionInScreen
774       Обновляет AdjustedMousePosition операцией *= с CorrectionScale
775       Обновляет AdjustedMousePosition операцией += с PositionInScreen
776       Записывает в MousePosBeforeHiddenDueToCapture значение AdjustedMousePosition.IntPoint()
780   Если ( bCursorHiddenDueToCapture || !bShouldShowMouseCursor )
782     Вызывает ReplyState.UseHighPrecisionMouseMovement(ViewportWidgetRef)
785 Иначе
787   Вызывает ReplyState.UseHighPrecisionMouseMovement(ViewportWidgetRef)
790 Возвращает ReplyState
```

<a id="sym-1352160"></a>

## FSceneViewport::IsCurrentlyGameViewport

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 793 · function

```
bool FSceneViewport::IsCurrentlyGameViewport()
```

AST · строки 793–797

```
796 Возвращает (FApp::IsGame() && !GIsEditor && GetClient() == GEngine->GameViewport) || IsPlayInEditorViewport()
```

<a id="sym-1352161"></a>

## FSceneViewport::OnMouseButtonUp

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 799 · function

```
FReply FSceneViewport::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST с фрагментами · строки 799–872

```
802 Записывает в CurrentReplyState значение FReply::Handled()
804 Вызывает KeyStateMap.Add( InMouseEvent.GetEffectingButton(), false )
805 Вызывает UpdateModifierKeys( InMouseEvent )
807 Вызывает UpdateCachedGeometry(InGeometry)
808 Вызывает UpdateCachedCursorPos( InGeometry, InMouseEvent )
812 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
814 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
816 Объявляет — bool bCursorVisible = true;
817 Объявляет — bool bReleaseMouseCapture = true;
819 Если (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue )
821   Если (!ClientPtr->InputKey(FInputKeyEventArgs(this, InMouseEvent.GetInputDeviceId(), InMouseEvent.GetEffectingButton(), IE_Released, 1.0f, InMouseEvent.IsTouchEvent(), InMouseEvent.GetEventTimestamp())))
823     Записывает в CurrentReplyState значение FReply::Unhandled()
826   Записывает в bCursorVisible значение ClientPtr->GetCursor(this, GetMouseX(), GetMouseY()) != EMouseCursor::None
828   Если (bCursorVisible)
830     Записывает в bReleaseMouseCapture значение true
831     Вызывает UE_LOGF(LogViewport, Verbose, "Releasing Mouse Capture; Cursor is visible")
833   Иначе
833     Если (ClientPtr->GetMouseCaptureMode() == EMouseCaptureMode::CaptureDuringMouseDown)
835       Записывает в bReleaseMouseCapture значение true
836       Вызывает UE_LOGF(LogViewport, Verbose, "Releasing Mouse Capture; EMouseCaptureMode::CaptureDuringMouseDown - Mouse Button Released")
838     Иначе
838       Если (ClientPtr->GetMouseCaptureMode() == EMouseCaptureMode::CaptureDuringRightMouseDown && InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
840         Записывает в bReleaseMouseCapture значение true
841         Вызывает UE_LOGF(LogViewport, Verbose, "Releasing Mouse Capture; EMouseCaptureMode::CaptureDuringRightMouseDown - Right Mouse Button Released")
843       Иначе
845         Записывает в bReleaseMouseCapture значение false
849 Если ( !IsCurrentlyGameViewport() || bReleaseMouseCapture )
853   Если ( !InMouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && !InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && !InMouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton) )
855     Если ( bCursorHiddenDueToCapture )
857       Записывает в bCursorHiddenDueToCapture значение false
858       Вызывает CurrentReplyState.SetMousePos(MousePosBeforeHiddenDueToCapture)
859       Записывает в MousePosBeforeHiddenDueToCapture значение FIntPoint(-1, -1)
862     Вызывает CurrentReplyState.ReleaseMouseCapture()
864     Если (bCursorVisible && !ClientPtr->ShouldAlwaysLockMouse())
866       Вызывает CurrentReplyState.ReleaseMouseLock()
871 Возвращает CurrentReplyState
```

<a id="sym-1352162"></a>

## FSceneViewport::OnMouseEnter

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 874 · function

```
void FSceneViewport::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 874–878

```
876 Вызывает UpdateCachedCursorPos( MyGeometry, MouseEvent )
877 Вызывает GetClientChecked().MouseEnter(this, GetMouseX(), GetMouseY())
```

<a id="sym-1352163"></a>

## FSceneViewport::OnMouseLeave

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 880 · function

```
void FSceneViewport::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST с фрагментами · строки 880–893

```
882 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352164"></a>

## FSceneViewport::OnMouseMove

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 895 · function

```
FReply FSceneViewport::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST с фрагментами · строки 895–944

```
898 Записывает в CurrentReplyState значение FReply::Handled()
900 Вызывает UpdateCachedGeometry(InGeometry)
902 Объявляет — constexpr bool bIsMoveEvent = true;
903 Вызывает UpdateCachedCursorPos(InGeometry, InMouseEvent, bIsMoveEvent)
905 Объявляет — const bool bViewportHasCapture = ViewportWidget.IsValid() && ViewportWidget.Pin()->HasMouseCapture();
906 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
908 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue)
912 Объявляет — FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
914 Если ( bViewportHasCapture )
916   Вызывает ClientPtr->CapturedMouseMove(this, GetMouseX(), GetMouseY())
918 Иначе
920   Вызывает ClientPtr->MouseMove(this, GetMouseX(), GetMouseY())
923 Если ( bViewportHasCapture )
927   Объявляет — const FVector2D CursorDelta = InMouseEvent.GetCursorDelta();
928   Обновляет MouseDelta.X операцией += с CursorDelta.X
929   Операция — ++NumMouseSamplesX
931   Обновляет MouseDelta.Y операцией -= с CursorDelta.Y
932   Операция — ++NumMouseSamplesY
935 Если ( bCursorHiddenDueToCapture )
938   Объявляет — FVector2D RevertedCursorPos( MousePosBeforeHiddenDueToCapture.X, MousePosBeforeHiddenDueToCapture.Y );
939   Вызывает FSlateApplication::Get().SetCursorPos(RevertedCursorPos)
943 Возвращает CurrentReplyState
```

<a id="sym-1352165"></a>

## FSceneViewport::OnMouseWheel

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 946 · function

```
FReply FSceneViewport::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST с фрагментами · строки 946–971

```
949 Записывает в CurrentReplyState значение FReply::Handled()
951 Вызывает UpdateCachedGeometry(InGeometry)
952 Вызывает UpdateCachedCursorPos( InGeometry, InMouseEvent )
954 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
956 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue )
960 Объявляет — FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
963 Объявляет — FKey const ViewportClientKey = InMouseEvent.GetWheelDelta() < 0 ? EKeys::MouseScrollDown : EKeys::MouseScrollUp;
966 Вызывает ClientPtr->InputKey(FInputKeyEventArgs(this, InMouseEvent.GetInputDeviceId(), ViewportClientKey, IE_Pressed, 1.0f, InMouseEvent.IsTouchEvent(), InMouseEvent.GetEventTimestamp()))
967 Вызывает ClientPtr->InputKey(FInputKeyEventArgs(this, InMouseEvent.GetInputDeviceId(), ViewportClientKey, IE_Released, 1.0f, InMouseEvent.IsTouchEvent(), InMouseEvent.GetEventTimestamp()))
968 Вызывает ClientPtr->InputAxis(FInputKeyEventArgs(this, InMouseEvent.GetInputDeviceId(), EKeys::MouseWheelAxis, InMouseEvent.GetWheelDelta(), FApp::GetDeltaTime(), 1, InMouseEvent.GetEventTimestamp()))
970 Возвращает CurrentReplyState
```

<a id="sym-1352166"></a>

## FSceneViewport::OnMouseButtonDoubleClick

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 973 · function

```
FReply FSceneViewport::OnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST с фрагментами · строки 973–1002

```
976 Записывает в CurrentReplyState значение FReply::Handled()
983 Вызывает KeyStateMap.Add( InMouseEvent.GetEffectingButton(), true )
985 Вызывает UpdateCachedGeometry(InGeometry)
986 Вызывает UpdateCachedCursorPos(InGeometry, InMouseEvent)
988 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
990 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue)
994 Объявляет — FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
996 Если (!ClientPtr->InputKey(FInputKeyEventArgs(this, InMouseEvent.GetInputDeviceId(), InMouseEvent.GetEffectingButton(), IE_DoubleClick, 1.0f, InMouseEvent.IsTouchEvent(), InMouseEvent.GetEventTimestamp())))
998   Записывает в CurrentReplyState значение FReply::Unhandled()
1001 Возвращает CurrentReplyState
```

<a id="sym-1352167"></a>

## FSceneViewport::OnTouchStarted

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1004 · function

```
FReply FSceneViewport::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

AST с фрагментами · строки 1004–1039

```
1007 Записывает в CurrentReplyState значение FReply::Handled().PreventThrottling()
1008 Операция — ++NumTouches
1010 Вызывает UpdateCachedGeometry(MyGeometry)
1011 Вызывает UpdateCachedCursorPos(MyGeometry, TouchEvent)
1013 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1038 Возвращает CurrentReplyState
```

<a id="sym-1352168"></a>

## FSceneViewport::OnTouchMoved

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1041 · function

```
FReply FSceneViewport::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

AST с фрагментами · строки 1041–1067

```
1044 Записывает в CurrentReplyState значение FReply::Handled()
1046 Вызывает UpdateCachedGeometry(MyGeometry)
1048 Объявляет — constexpr bool bIsMoveEvent = true;
1049 Вызывает UpdateCachedCursorPos(MyGeometry, TouchEvent, bIsMoveEvent)
1050 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1066 Возвращает CurrentReplyState
```

<a id="sym-1352169"></a>

## FSceneViewport::OnTouchEnded

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1069 · function

```
FReply FSceneViewport::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

AST с фрагментами · строки 1069–1111

```
1072 Записывает в CurrentReplyState значение FReply::Handled()
1074 Объявляет — FIntPoint CurCursorPos;
1076 Вызывает UpdateCachedGeometry(MyGeometry)
1077 Если (--NumTouches > 0)
1079   Вызывает UpdateCachedCursorPos(MyGeometry, TouchEvent)
1080   Записывает в CurCursorPos значение CachedCursorPos
1082 Иначе
1084   Вызывает UpdateCachedCursorPos(MyGeometry, TouchEvent)
1085   Записывает в CurCursorPos значение CachedCursorPos
1086   Записывает в CachedCursorPos значение FIntPoint(-1, -1)
1089 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1110 Возвращает CurrentReplyState
```

<a id="sym-1352170"></a>

## FSceneViewport::OnTouchForceChanged

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1113 · function

```
FReply FSceneViewport::OnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

AST с фрагментами · строки 1113–1140

```
1116 Записывает в CurrentReplyState значение FReply::Handled()
1118 Вызывает UpdateCachedCursorPos(MyGeometry, TouchEvent)
1119 Вызывает UpdateCachedGeometry(MyGeometry)
1121 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1139 Возвращает CurrentReplyState
```

<a id="sym-1352171"></a>

## FSceneViewport::OnTouchFirstMove

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1142 · function

```
FReply FSceneViewport::OnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

AST с фрагментами · строки 1142–1169

```
1145 Записывает в CurrentReplyState значение FReply::Handled()
1147 Вызывает UpdateCachedCursorPos(MyGeometry, TouchEvent)
1148 Вызывает UpdateCachedGeometry(MyGeometry)
1150 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1168 Возвращает CurrentReplyState
```

<a id="sym-1352172"></a>

## FSceneViewport::OnTouchGesture

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1171 · function

```
FReply FSceneViewport::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

AST с фрагментами · строки 1171–1198

```
1174 Записывает в CurrentReplyState значение FReply::Handled()
1176 Вызывает UpdateCachedGeometry(MyGeometry)
1177 Вызывает UpdateCachedCursorPos( MyGeometry, GestureEvent )
1179 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1197 Возвращает CurrentReplyState
```

<a id="sym-1352173"></a>

## FSceneViewport::OnMotionDetected

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1200 · function

```
FReply FSceneViewport::OnMotionDetected(const FGeometry & MyGeometry,const FMotionEvent & MotionEvent)
```

AST с фрагментами · строки 1200–1219

```
1203 Записывает в CurrentReplyState значение FReply::Handled()
1205 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1218 Возвращает CurrentReplyState
```

<a id="sym-1352174"></a>

## FSceneViewport::OnQueryPopupMethod

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1221 · function

```
FPopupMethodReply FSceneViewport::OnQueryPopupMethod() const
```

AST с фрагментами · строки 1221–1233

```
1223 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1229 Операция — else { return FPopupMethodReply::Unhandled(); }
```

<a id="sym-1352175"></a>

## FSceneViewport::HandleNavigation

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1235 · function

```
bool FSceneViewport::HandleNavigation(const uint32 InUserIndex,TSharedPtr<SWidget> InDestination)
```

AST с фрагментами · строки 1235–1244

```
1237 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1243 Возвращает false
```

<a id="sym-1352176"></a>

## FSceneViewport::OnQueryShowFocus

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1246 · function

```
TOptional<bool> FSceneViewport::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

AST с фрагментами · строки 1246–1259

```
1248 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1258 Возвращает TOptional<bool>()
```

<a id="sym-1352177"></a>

## FSceneViewport::OnFinishedPointerInput

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1261 · function

```
void FSceneViewport::OnFinishedPointerInput()
```

Передаёт управление ProcessAccumulatedPointerInput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1261–1264

```
1263 Вызывает ProcessAccumulatedPointerInput()
```

<a id="sym-1352178"></a>

## FSceneViewport::OnKeyDown

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1266 · function

```
FReply FSceneViewport::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST с фрагментами · строки 1266–1297

```
1269 Записывает в CurrentReplyState значение FReply::Handled()
1271 Объявляет — FKey Key = InKeyEvent.GetKey();
1272 Если (Key.IsValid())
1274   Вызывает KeyStateMap.Add(Key, true)
1277   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
1279   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue)
1283   Объявляет — FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
1285   Если (!ClientPtr->InputKey(FInputKeyEventArgs( this, InKeyEvent.GetInputDeviceId(), Key, InKeyEvent.IsRepeat() ? IE_Repeat : IE_Pressed, 1.0f, false, InKeyEvent.GetEventTimestamp())))
1288     Записывает в CurrentReplyState значение FReply::Unhandled()
1292 Иначе
1294   Записывает в CurrentReplyState значение FReply::Unhandled()
1296 Возвращает CurrentReplyState
```

<a id="sym-1352179"></a>

## FSceneViewport::OnKeyUp

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1299 · function

```
FReply FSceneViewport::OnKeyUp(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST с фрагментами · строки 1299–1330

```
1302 Записывает в CurrentReplyState значение FReply::Handled()
1304 Объявляет — FKey Key = InKeyEvent.GetKey();
1305 Если (Key.IsValid())
1307   Вызывает KeyStateMap.Add(Key, false)
1309   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
1311   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue)
1315   Объявляет — FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
1317   Если (!ClientPtr->InputKey(FInputKeyEventArgs( this, InKeyEvent.GetInputDeviceId(), Key, IE_Released, 1.0f, false, InKeyEvent.GetEventTimestamp())))
1320     Записывает в CurrentReplyState значение FReply::Unhandled()
1324 Иначе
1326   Записывает в CurrentReplyState значение FReply::Unhandled()
1329 Возвращает CurrentReplyState
```

<a id="sym-1352180"></a>

## FSceneViewport::OnAnalogValueChanged

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1332 · function

```
FReply FSceneViewport::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

AST с фрагментами · строки 1332–1369

```
1335 Записывает в CurrentReplyState значение FReply::Handled()
1337 Объявляет — FKey Key = InAnalogInputEvent.GetKey();
1338 Если (Key.IsValid())
1340   Вызывает KeyStateMap.Add(Key, true)
1341   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1363 Иначе
1365   Записывает в CurrentReplyState значение FReply::Unhandled()
1368 Возвращает CurrentReplyState
```

<a id="sym-1352181"></a>

## FSceneViewport::OnKeyChar

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1371 · function

```
FReply FSceneViewport::OnKeyChar(const FGeometry & InGeometry,const FCharacterEvent & InCharacterEvent)
```

AST с фрагментами · строки 1371–1390

```
1374 Записывает в CurrentReplyState значение FReply::Handled()
1376 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
1378 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ClientPtr && GetSizeXY() != FIntPoint::ZeroValue)
1382 Объявляет — FScopedConditionalWorldSwitcher WorldSwitcher(ClientPtr);
1384 Если (!ClientPtr->InputChar(this, InCharacterEvent.GetUserIndex(), InCharacterEvent.GetCharacter()))
1386   Записывает в CurrentReplyState значение FReply::Unhandled()
1389 Возвращает CurrentReplyState
```

<a id="sym-1352182"></a>

## FSceneViewport::OnFocusReceived

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1392 · function

```
FReply FSceneViewport::OnFocusReceived(const FFocusEvent & InFocusEvent)
```

AST с фрагментами · строки 1392–1442

```
1394 Записывает в CurrentReplyState значение FReply::Handled()
1396 Если ( InFocusEvent.GetUser() == FSlateApplication::Get().GetUserIndexForKeyboard() )
1398   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
1400   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1408   Объявляет — const FModifierKeysState KeysState = FSlateApplication::Get().GetModifierKeys();
1409   Вызывает KeyStateMap.Add(EKeys::LeftAlt, KeysState.IsLeftAltDown())
1410   Вызывает KeyStateMap.Add(EKeys::RightAlt, KeysState.IsRightAltDown())
1411   Вызывает KeyStateMap.Add(EKeys::LeftControl, KeysState.IsLeftControlDown())
1412   Вызывает KeyStateMap.Add(EKeys::RightControl, KeysState.IsRightControlDown())
1413   Вызывает KeyStateMap.Add(EKeys::LeftShift, KeysState.IsLeftShiftDown())
1414   Вызывает KeyStateMap.Add(EKeys::RightShift, KeysState.IsRightShiftDown())
1415   Вызывает KeyStateMap.Add(EKeys::LeftCommand, KeysState.IsLeftCommandDown())
1416   Вызывает KeyStateMap.Add(EKeys::RightCommand, KeysState.IsRightCommandDown())
1419   Если ( IsCurrentlyGameViewport() )
1421     Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
1423     Объявляет — const bool bPermanentCapture = (!GIsEditor || InFocusEvent.GetCause() == EFocusCause::Mouse) && ClientPtr != nullptr && (ClientPtr->GetMouseCaptureMode() == EMouseCaptureMode::CapturePermanently || ClientPtr->GetMouseCaptureMode() == EMouseCaptureMode::CapturePermanently_IncludingInitialMouseDown);
1429     Если (SlateApp.IsActive() && bPermanentCapture && !ClientPtr->IgnoreInput())
1431       Объявляет — TSharedRef<SViewport> ViewportWidgetRef = ViewportWidget.Pin().ToSharedRef();
1433       Объявляет — FWidgetPath PathToWidget;
1434       Вызывает SlateApp.GeneratePathToWidgetUnchecked(ViewportWidgetRef, PathToWidget)
1436       Возвращает AcquireFocusAndCapture(GetSizeXY() / 2, EFocusCause::Mouse)
1441 Возвращает CurrentReplyState
```

<a id="sym-1352183"></a>

## FSceneViewport::OnFocusLost

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1444 · function

```
void FSceneViewport::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST с фрагментами · строки 1444–1463

```
1447 Если ( InFocusEvent.GetUser() != FSlateApplication::Get().GetUserIndexForKeyboard() )
1449   Завершает вызов без значения
1452 Вызывает CachedUnboundedCursorPos.Reset()
1453 Записывает в bShouldCaptureMouseOnActivate значение false
1454 Записывает в bCursorHiddenDueToCapture значение false
1455 Вызывает KeyStateMap.Empty()
1456 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352184"></a>

## FSceneViewport::OnViewportClosed

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1465 · function

```
void FSceneViewport::OnViewportClosed()
```

AST с фрагментами · строки 1465–1474

```
1467 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352185"></a>

## FSceneViewport::OnRequestWindowClose

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1476 · function

```
FReply FSceneViewport::OnRequestWindowClose()
```

AST с фрагментами · строки 1476–1482

```
1478 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* ClientPtr = ViewportClient;
1480 Фрагмент с неоднозначным синтаксисом — PRAGMA_ENABLE_DEPRECATION_WARNINGS return ClientPtr &&
1481 Операция — !ClientPtr->WindowCloseRequested() ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1352186"></a>

## FSceneViewport::GetWidget

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1484 · function

```
TWeakPtr<SWidget> FSceneViewport::GetWidget()
```

Возвращает результат GetViewportWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1484–1487

```
1486 Возвращает GetViewportWidget()
```

<a id="sym-1352187"></a>

## FSceneViewport::OnViewportActivated

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1489 · function

```
FReply FSceneViewport::OnViewportActivated(const FWindowActivateEvent & InActivateEvent)
```

AST с фрагментами · строки 1489–1516

```
1491 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1515 Возвращает FReply::Unhandled()
```

<a id="sym-1352188"></a>

## FSceneViewport::GetDisplayColorGamut

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1518 · function

```
EDisplayColorGamut FSceneViewport::GetDisplayColorGamut() const
```

AST · строки 1518–1521

```
1520 Возвращает DisplayColorGamut
```

<a id="sym-1352189"></a>

## FSceneViewport::GetDisplayOutputFormat

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1523 · function

```
EDisplayOutputFormat FSceneViewport::GetDisplayOutputFormat() const
```

AST · строки 1523–1526

```
1525 Возвращает DisplayOutputFormat
```

<a id="sym-1352190"></a>

## FSceneViewport::GetSceneHDREnabled

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1528 · function

```
bool FSceneViewport::GetSceneHDREnabled() const
```

AST · строки 1528–1531

```
1530 Возвращает bHDRViewport
```

<a id="sym-1352191"></a>

## FSceneViewport::GetMinimumLuminanceInNits

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1533 · function

```
float FSceneViewport::GetMinimumLuminanceInNits() const
```

AST · строки 1533–1536

```
1535 Возвращает MinimumLuminanceInNits
```

<a id="sym-1352192"></a>

## FSceneViewport::GetMaximumLuminanceInNits

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1538 · function

```
float FSceneViewport::GetMaximumLuminanceInNits() const
```

AST · строки 1538–1541

```
1540 Возвращает MaximumLuminanceInNits
```

<a id="sym-1352193"></a>

## FSceneViewport::GetMaximumFullFrameLuminanceInNits

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1543 · function

```
float FSceneViewport::GetMaximumFullFrameLuminanceInNits() const
```

AST · строки 1543–1546

```
1545 Возвращает MaximumFullFrameLuminanceInNits
```

<a id="sym-1352194"></a>

## FSceneViewport::GetHDRPaperWhiteInNits

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1548 · function

```
float FSceneViewport::GetHDRPaperWhiteInNits() const
```

AST · строки 1548–1551

```
1550 Возвращает HDRPaperWhiteInNits
```

<a id="sym-1352195"></a>

## FSceneViewport::GetLimitingColorSpace

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1553 · function

```
const UE::Color::FColorSpace & FSceneViewport::GetLimitingColorSpace() const
```

Границы Ctags · строки 1553–1556

```
1555 Возвращает LimitingColorSpace
```

<a id="sym-1352196"></a>

## FSceneViewport::GetViewportDynamicRange

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1558 · function

```
ESlateViewportDynamicRange FSceneViewport::GetViewportDynamicRange() const
```

Выбирает возвращаемое выражение по условию bHDRViewport. При истинном условии вычисляется ESlateViewportDynamicRange::HDR, при ложном — ESlateViewportDynamicRange::SDR.

AST · строки 1558–1561

```
1560 Возвращает bHDRViewport ? ESlateViewportDynamicRange::HDR : ESlateViewportDynamicRange::SDR
```

<a id="sym-1352197"></a>

## FSceneViewport::OnViewportDeactivated

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1563 · function

```
void FSceneViewport::OnViewportDeactivated(const FWindowActivateEvent & InActivateEvent)
```

AST с фрагментами · строки 1563–1586

```
1576 Записывает в bShouldCaptureMouseOnActivate значение !GIsEditor && (bShouldCaptureMouseOnActivate || HasMouseCapture())
1578 Вызывает KeyStateMap.Empty()
1579 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352198"></a>

## FSceneViewport::IsCameraCut

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1589 · function

```
bool FSceneViewport::IsCameraCut() const
```

AST · строки 1589–1592

```
1591 Возвращает bCameraCut
```

<a id="sym-1352199"></a>

## FSceneViewport::GetViewportRenderTargetTexture

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1595 · function

```
FSlateShaderResource * FSceneViewport::GetViewportRenderTargetTexture() const
```

AST · строки 1595–1602

```
1597 Если (IsInRenderingThread())
1599   Возвращает RenderThreadSlateTexture
1601 Возвращает NumBufferedFrames ? BufferedFrames[BufferIndex_GT].SlateHandle : nullptr
```

<a id="sym-1352200"></a>

## FSceneViewport::IsStereoscopic3D

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1604 · function

```
bool FSceneViewport::IsStereoscopic3D() const
```

Возвращает результат GEngine->IsStereoscopic3D с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1604–1607

```
1606 Возвращает GEngine->IsStereoscopic3D(this)
```

<a id="sym-1352201"></a>

## FSceneViewport::SetDebugCanvas

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1609 · function

```
void FSceneViewport::SetDebugCanvas(TSharedPtr<SDebugCanvas> InDebugCanvas)
```

Выполняет присваивание DebugCanvas из InDebugCanvas. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1609–1612

```
1611 Записывает в DebugCanvas значение InDebugCanvas
```

<a id="sym-1352202"></a>

## FSceneViewport::PaintDebugCanvas

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1614 · function

```
void FSceneViewport::PaintDebugCanvas(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 1614–1631

```
1616 Если (DebugCanvasDrawer->GetGameThreadDebugCanvas() && DebugCanvasDrawer->GetGameThreadDebugCanvas()->HasBatchesToRender())
1619   Объявляет — float CanvasMinX = FMath::Max(0.0f, AllottedGeometry.AbsolutePosition.X);
1620   Объявляет — float CanvasMinY = FMath::Max(0.0f, AllottedGeometry.AbsolutePosition.Y);
1621   Объявляет — FIntRect CanvasRect( FMath::RoundToInt(CanvasMinX), FMath::RoundToInt(CanvasMinY), FMath::RoundToInt(CanvasMinX + AllottedGeometry.GetLocalSize().X * AllottedGeometry.Scale), FMath::RoundToInt(CanvasMinY + AllottedGeometry.GetLocalSize().Y * AllottedGeometry.Scale));
1627   Вызывает DebugCanvasDrawer->BeginRenderingCanvas(CanvasRect)
1629   Вызывает FSlateDrawElement::MakeCustom(OutDrawElements, LayerId, DebugCanvasDrawer)
```

<a id="sym-1352203"></a>

## EnsureValidFullscreenResolution

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1633 · function

```
void EnsureValidFullscreenResolution(const FMonitorInfo & Monitor,uint32 & NewWindowSizeX,uint32 & NewWindowSizeY)
```

AST · строки 1633–1655

```
1635 Объявляет — FScreenResolutionArray ResArray;
1636 Вызывает RHIGetAvailableResolutionsForDisplay(ResArray, true, Monitor.NativeHandle)
1637 Если (ResArray.IsEmpty())
1639   Вызывает ResArray.Emplace(Monitor.DisplayRect.Right - Monitor.DisplayRect.Left, Monitor.DisplayRect.Bottom - Monitor.DisplayRect.Top)
1641 Объявляет — bool bFound = false;
1642 Перебор — for (FScreenResolutionRHI ScreenResolution : ResArray)
1644   Записывает в bFound значение ScreenResolution.Width == NewWindowSizeX && ScreenResolution.Height == NewWindowSizeY
1645   Если (bFound)
1647     Выходит из ближайшего цикла или switch — break;
1650 Если (!bFound && !ResArray.IsEmpty())
1652   Записывает в NewWindowSizeX значение ResArray[0].Width
1653   Записывает в NewWindowSizeY значение ResArray[0].Height
```

<a id="sym-1352204"></a>

## FSceneViewport::ResizeFrame

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1657 · function

```
void FSceneViewport::ResizeFrame(uint32 NewWindowSizeX,uint32 NewWindowSizeY,EWindowMode::Type NewWindowMode)
```

AST · строки 1657–1872

```
1660 Если ( FApp::IsGame() && FApp::CanEverRender() && NewWindowSizeX > 0 && NewWindowSizeY > 0 )
1662   Если (TSharedPtr<SWindow> WindowToResize = FindWindow())
1664     Записывает в NewWindowMode значение GetWindowModeType(NewWindowMode)
1666     Объявляет — const FVector2D OldWindowPos = WindowToResize->GetPositionInScreen();
1667     Объявляет — const FVector2D OldWindowSize = WindowToResize->GetClientSizeInScreen();
1668     Объявляет — const EWindowMode::Type OldWindowMode = WindowToResize->GetWindowMode();
1671     Объявляет — static bool bAllowRecursion = true;
1672     Если (FPlatformProperties::SupportsWindowedMode() && (NewWindowMode == EWindowMode::Fullscreen) && bAllowRecursion)
1674       Объявляет — int32 NewLeft = 0;
1675       Объявляет — int32 NewTop = 0;
1676       Объявляет — const FDisplayMetrics& DisplayMetrics = FSlateApplication::Get().GetCachedDisplayMetricsByRef();
1677       Если (DisplayMetrics.MonitorInfo.IsValidIndex(MonitorIndexForResize))
1679         Объявляет — const FMonitorInfo& Monitor = DisplayMetrics.MonitorInfo[MonitorIndexForResize];
1680         Объявляет — const FPlatformRect& DisplayRect = DisplayMetrics.MonitorInfo[MonitorIndexForResize].DisplayRect;
1681         Записывает в NewLeft значение DisplayRect.Left
1682         Записывает в NewTop значение DisplayRect.Top
1683         Вызывает EnsureValidFullscreenResolution(Monitor, NewWindowSizeX, NewWindowSizeY)
1685       Иначе
1687         Перебор — for (const FMonitorInfo& Monitor : DisplayMetrics.MonitorInfo)
1689           Если (Monitor.bIsPrimary)
1691             Вызывает EnsureValidFullscreenResolution(Monitor, NewWindowSizeX, NewWindowSizeY)
1692             Выходит из ближайшего цикла или switch — break;
1697       Объявляет — const FSlateRect& OldFullScreenInfo = WindowToResize->GetFullScreenInfo();
1698       Если ((OldFullScreenInfo.Left != NewLeft) || (OldFullScreenInfo.Top != NewTop))
1700         Записывает в bAllowRecursion значение false
1702         Вызывает ResizeFrame(NewWindowSizeX, NewWindowSizeY, EWindowMode::WindowedFullscreen)
1703         Вызывает ResizeFrame(NewWindowSizeX, NewWindowSizeY, EWindowMode::Fullscreen)
1704         Записывает в bAllowRecursion значение true
1705         Завершает вызов без значения
1710     Если (NewWindowMode != OldWindowMode)
1712       Вызывает WindowToResize->SetWindowMode(NewWindowMode)
1713       Записывает в WindowMode значение NewWindowMode
1716     Объявляет — TOptional<FVector2D> NewWindowPos;
1717     Объявляет — FVector2D NewWindowSize(NewWindowSizeX, NewWindowSizeY);
1720     Если (!FSlateApplication::Get().IsRenderingOffScreen())
1722       Объявляет — const FDisplayMetrics& DisplayMetrics = FSlateApplication::Get().GetCachedDisplayMetricsByRef();
1723       Объявляет — const bool bValidMonitorIndex = DisplayMetrics.MonitorInfo.IsValidIndex(MonitorIndexForResize);
1724       Объявляет — FSlateRect BestWorkArea;
1725       Если (bValidMonitorIndex)
1727         Объявляет — const FPlatformRect& WorkArea = DisplayMetrics.MonitorInfo[MonitorIndexForResize].WorkArea;
1728         Записывает в BestWorkArea значение FSlateRect(WorkArea.Left, WorkArea.Top, WorkArea.Right, WorkArea.Bottom)
1730       Иначе
1732         Записывает в BestWorkArea значение FSlateApplication::Get().GetWorkArea(FSlateRect::FromPointAndExtent(OldWindowPos, OldWindowSize))
1740       Если (NewWindowMode == EWindowMode::Windowed)
1742         Объявляет — bool bKeepOldWindowPos = (OldWindowMode == EWindowMode::Windowed) && (NewWindowSize == OldWindowSize);
1743         Если (bKeepOldWindowPos && bValidMonitorIndex)
1745           Объявляет — const FPlatformRect& DisplayRect = DisplayMetrics.MonitorInfo[MonitorIndexForResize].DisplayRect;
1746           Объявляет — const FSlateRect FullScreenInfo = WindowToResize->GetFullScreenInfo();
1747           Записывает в bKeepOldWindowPos значение (DisplayRect.Left == FullScreenInfo.Left) && (DisplayRect.Top == FullScreenInfo.Top)
1750         Если (bKeepOldWindowPos)
1752           Вызывает NewWindowPos.Reset()
1754         Иначе
1756           Объявляет — const FVector2D BestWorkAreaTopLeft = BestWorkArea.GetTopLeft();
1757           Объявляет — const FVector2D BestWorkAreaSize = BestWorkArea.GetSize();
1759           Объявляет — FVector2D CenteredWindowPos = BestWorkAreaTopLeft;
1761           Если (NewWindowSize.X < BestWorkAreaSize.X)
1763             Обновляет CenteredWindowPos.X операцией += с (BestWorkAreaSize.X - NewWindowSize.X) * 0.5f
1766           Если (NewWindowSize.Y < BestWorkAreaSize.Y)
1768             Обновляет CenteredWindowPos.Y операцией += с (BestWorkAreaSize.Y - NewWindowSize.Y) * 0.5f
1771           Записывает в NewWindowPos значение CenteredWindowPos
1774       Иначе
1774         Если (!DisplayMetrics.MonitorInfo.IsEmpty())
1776           Объявляет — FPlatformRect DisplayRect;
1777           Если (bValidMonitorIndex)
1779             Записывает в DisplayRect значение DisplayMetrics.MonitorInfo[MonitorIndexForResize].DisplayRect
1781           Иначе
1783             Объявляет — const FSlateRect& FullScreenInfo = WindowToResize->GetFullScreenInfo();
1784             Записывает в DisplayRect значение FPlatformRect(FullScreenInfo.Left, FullScreenInfo.Top, FullScreenInfo.Right, FullScreenInfo.Bottom)
1787           Записывает в NewWindowPos значение FVector2D(DisplayRect.Left, DisplayRect.Top)
1789           Если (NewWindowMode == EWindowMode::WindowedFullscreen)
1791             Записывает в NewWindowSize.X значение DisplayRect.Right - DisplayRect.Left
1792             Записывает в NewWindowSize.Y значение DisplayRect.Bottom - DisplayRect.Top
1795         Иначе
1797           Записывает в NewWindowPos значение FVector2D(0.0f, 0.0f)
1799           Если (NewWindowMode == EWindowMode::WindowedFullscreen)
1801             Записывает в NewWindowSize.X значение DisplayMetrics.PrimaryDisplayWidth
1802             Записывает в NewWindowSize.Y значение DisplayMetrics.PrimaryDisplayHeight
1806       Ветка препроцессора — #if !PLATFORM_MAC
1807         Объявляет — IHeadMountedDisplay::MonitorInfo MonitorInfo;
1808         Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice() && GEngine->XRSystem->GetHMDDevice()->GetHMDMonitorInfo(MonitorInfo))
1811           Если (MonitorInfo.DesktopX > 0 || MonitorInfo.DesktopY > 0 || (MonitorInfo.bShouldTestResolution && (MonitorInfo.ResolutionX > 0 || MonitorInfo.ResolutionY > 0)))
1813             Записывает в NewWindowSize.X значение MonitorInfo.ResolutionX
1814             Записывает в NewWindowSize.Y значение MonitorInfo.ResolutionY
1815             Записывает в NewWindowPos значение FVector2D(MonitorInfo.DesktopX, MonitorInfo.DesktopY)
1820     Иначе
1822       Записывает в NewWindowPos значение FVector2D(0.0f, 0.0f)
1826     Объявляет — const bool bSizeChanged = NewWindowSize != OldWindowSize;
1827     Объявляет — const bool bPositionChanged = NewWindowPos.IsSet() && NewWindowPos != OldWindowPos;
1828     Объявляет — const bool bModeChanged = NewWindowMode != OldWindowMode;
1829     Если (bSizeChanged || bPositionChanged || bModeChanged)
1831       Если (CurrentReplyState.ShouldReleaseMouseLock())
1833         Вызывает LockMouseToViewport(false)
1836       Если (bModeChanged || (bSizeChanged && bPositionChanged))
1838         Вызывает WindowToResize->ReshapeWindow(NewWindowPos.GetValue(), NewWindowSize)
1840       Иначе
1840         Если (bSizeChanged)
1842           Вызывает WindowToResize->Resize(NewWindowSize)
1844         Иначе
1846           Вызывает WindowToResize->MoveWindowTo(NewWindowPos.GetValue())
1851     Объявляет — FVector2D ViewportSize = WindowToResize->GetWindowSizeFromClientSize(FVector2D(SizeX, SizeY));
1852     Объявляет — FVector2D NewViewportSize = WindowToResize->GetViewportSize();
1855     Объявляет — FVector2D BackBufferSize = WindowToResize->IsMirrorWindow() ? OldWindowSize : ViewportSize;
1856     Объявляет — FVector2D NewBackbufferSize = WindowToResize->IsMirrorWindow() ? NewWindowSize : NewViewportSize;
1858     Если (NewViewportSize != ViewportSize || NewWindowMode != OldWindowMode)
1860       Вызывает FSlateApplicationBase::Get().GetRenderer()->UpdateFullscreenState(WindowToResize.ToSharedRef(), NewBackbufferSize.X, NewBackbufferSize.Y)
1861       Вызывает ResizeViewport(NewViewportSize.X, NewViewportSize.Y, NewWindowMode)
1864     Если (NewBackbufferSize != BackBufferSize)
1866       Вызывает FSlateApplicationBase::Get().GetRenderer()->UpdateFullscreenState(WindowToResize.ToSharedRef(), NewBackbufferSize.X, NewBackbufferSize.Y)
1869     Вызывает UCanvas::UpdateAllCanvasSafeZoneData()
```

<a id="sym-1352205"></a>

## FSceneViewport::HasFixedSize

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1874 · function

```
bool FSceneViewport::HasFixedSize() const
```

AST · строки 1874–1877

```
1876 Возвращает bForceViewportSize
```

<a id="sym-1352206"></a>

## FSceneViewport::SetFixedViewportSize

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1879 · function

```
void FSceneViewport::SetFixedViewportSize(uint32 NewViewportSizeX,uint32 NewViewportSizeY)
```

AST · строки 1879–1900

```
1881 Если (ViewportWidget.IsValid())
1883   Если (NewViewportSizeX > 0 && NewViewportSizeY > 0)
1885     Записывает в bForceViewportSize значение true
1886     Если (TSharedPtr<SWindow> Window = FindWindow())
1888       Вызывает ResizeViewport(NewViewportSizeX, NewViewportSizeY, Window->GetWindowMode())
1891   Иначе
1893     Записывает в bForceViewportSize значение false
1894     Если (TSharedPtr<SWindow> Window = FindWindow())
1896       Вызывает Window->Invalidate(EInvalidateWidget::PaintAndVolatility)
```

<a id="sym-1352207"></a>

## FSceneViewport::SetViewportSize

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1902 · function

```
void FSceneViewport::SetViewportSize(uint32 NewViewportSizeX,uint32 NewViewportSizeY)
```

AST · строки 1902–1911

```
1904 Если (TSharedPtr<SWindow> Window = FindWindow())
1906   Вызывает Window->SetIndependentViewportSize(FVector2D(NewViewportSizeX, NewViewportSizeY))
1907   Объявляет — const FVector2D vp = Window->IsMirrorWindow() ? Window->GetSizeInScreen() : Window->GetViewportSize();
1908   Вызывает FSlateApplicationBase::Get().GetRenderer()->UpdateFullscreenState(Window.ToSharedRef(), vp.X, vp.Y)
1909   Вызывает ResizeViewport(NewViewportSizeX, NewViewportSizeY, Window->GetWindowMode())
```

<a id="sym-1352208"></a>

## FSceneViewport::FindWindow

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1913 · function

```
TSharedPtr<SWindow> FSceneViewport::FindWindow() const
```

AST · строки 1913–1935

```
1915 Объявляет — TSharedPtr<SWindow> Window;
1916 Если (ViewportWidget.IsValid())
1918   Объявляет — TSharedPtr<SViewport> PinnedViewportWidget = ViewportWidget.Pin();
1919   Записывает в Window значение FSlateApplication::Get().FindWidgetWindow(PinnedViewportWidget.ToSharedRef())
1922 Если (!Window.IsValid())
1925   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
1927     Если (this == GameEngine->SceneViewport.Get())
1929       Записывает в Window значение GameEngine->GameViewportWindow.Pin()
1934 Возвращает Window
```

<a id="sym-1352209"></a>

## FSceneViewport::IsStereoRenderingAllowed

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1937 · function

```
bool FSceneViewport::IsStereoRenderingAllowed() const
```

AST · строки 1937–1944

```
1939 Если (ViewportWidget.IsValid())
1941   Возвращает ViewportWidget.Pin()->IsStereoRenderingAllowed()
1943 Возвращает false
```

<a id="sym-1352210"></a>

## FSceneViewport::ResizeViewport

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 1946 · function

```
void FSceneViewport::ResizeViewport(uint32 NewSizeX,uint32 NewSizeY,EWindowMode::Type NewWindowMode)
```

AST с фрагментами · строки 1946–2006

```
1949 Если ( NewSizeX > 0 && NewSizeY > 0)
1951   Объявляет — uint32 MaxSize = GetMax2DTextureDimension();
1953   Если (NewSizeX > MaxSize || NewSizeY > MaxSize)
1955     Объявляет — float Ratio = (float)NewSizeX / (float)NewSizeY;
1956     Если (NewSizeX > NewSizeY)
1958       Записывает в NewSizeX значение MaxSize
1959       Записывает в NewSizeY значение NewSizeX / Ratio
1961     Иначе
1963       Записывает в NewSizeY значение MaxSize
1964       Записывает в NewSizeX значение NewSizeY * Ratio
1968   Объявляет — const TCHAR* WindowModeName;
1969   Выбор ветви — switch (NewWindowMode)
1971     Ветка EWindowMode::Fullscreen
1971       Записывает в WindowModeName значение TEXT("Fullscreen")
1971       Выходит из ближайшего цикла или switch — break;
1972     Ветка EWindowMode::WindowedFullscreen
1972       Записывает в WindowModeName значение TEXT("WindowedFullscreen")
1972       Выходит из ближайшего цикла или switch — break;
1973     Ветка EWindowMode::Windowed
1973       Записывает в WindowModeName значение TEXT("Windowed")
1973       Выходит из ближайшего цикла или switch — break;
1974     Ветка default
1974       Записывает в WindowModeName значение TEXT("INVALID")
1974       Выходит из ближайшего цикла или switch — break;
1977   Вызывает UE_LOGF(LogViewport, Verbose, "Scene viewport resized to %dx%d, mode %ls.", NewSizeX, NewSizeY, WindowModeName)
1979   Записывает в bIsResizing значение true
1981   Вызывает UpdateViewportRHI(false, NewSizeX, NewSizeY, NewWindowMode, PF_Unknown)
1982   Вызывает FCoreDelegates::OnSafeFrameChangedEvent.Broadcast()
1984   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1999   Если (FApp::IsGame() && OnSceneViewportResizeDel.IsBound())
2001     Вызывает OnSceneViewportResizeDel.Execute(FVector2D(NewSizeX, NewSizeY))
2004   Записывает в bIsResizing значение false
```

<a id="sym-1352211"></a>

## FSceneViewport::InvalidateDisplay

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2008 · function

```
void FSceneViewport::InvalidateDisplay()
```

AST с фрагментами · строки 2008–2017

```
2011 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352212"></a>

## FSceneViewport::DeferInvalidateHitProxy

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2019 · function

```
void FSceneViewport::DeferInvalidateHitProxy()
```

AST с фрагментами · строки 2019–2027

```
2021 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352213"></a>

## FSceneViewport::GetDebugCanvas

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2029 · function

```
FCanvas * FSceneViewport::GetDebugCanvas()
```

Возвращает результат DebugCanvasDrawer->GetGameThreadDebugCanvas без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2029–2032

```
2031 Возвращает DebugCanvasDrawer->GetGameThreadDebugCanvas()
```

<a id="sym-1352214"></a>

## FSceneViewport::GetDisplayGamma

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2034 · function

```
float FSceneViewport::GetDisplayGamma() const
```

AST · строки 2034–2041

```
2036 Если (ViewportGammaOverride.IsSet())
2038   Возвращает ViewportGammaOverride.GetValue()
2040 Возвращает FViewport::GetDisplayGamma()
```

<a id="sym-1352215"></a>

## FSceneViewport::GetCurrentMonitorIndex

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2043 · function

```
int32 FSceneViewport::GetCurrentMonitorIndex() const
```

AST · строки 2043–2068

```
2045 Объявляет — int32 MonitorIndex = -1;
2047 Объявляет — const FDisplayMetrics& DisplayMetrics = FSlateApplication::Get().GetCachedDisplayMetricsByRef();
2048 Объявляет — const int32 Num = DisplayMetrics.MonitorInfo.Num();
2049 Объявляет — TSharedPtr<SWidget> PinnedViewport = ViewportWidget.Pin();
2050 Если (PinnedViewport.IsValid())
2052   Если (TSharedPtr<SWindow> Window = FindWindow())
2054     Объявляет — const FSlateRect FullScreenInfo = Window->GetFullScreenInfo();
2055     Цикл — for (int32 Index = 0; Index < Num; ++Index)
2057       Объявляет — const FPlatformRect& DisplayRect = DisplayMetrics.MonitorInfo[Index].DisplayRect;
2058       Если ((DisplayRect.Left == FullScreenInfo.Left) && (DisplayRect.Top == FullScreenInfo.Top))
2060         Записывает в MonitorIndex значение Index
2061         Выходит из ближайшего цикла или switch — break;
2067 Возвращает MonitorIndex
```

<a id="sym-1352216"></a>

## FSceneViewport::IsExclusiveFullscreenSupported

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2070 · function

```
bool FSceneViewport::IsExclusiveFullscreenSupported() const
```

AST · строки 2070–2080

```
2072 Объявляет — bool bSupported = true;
2074 Если (TSharedPtr<SWindow> Window = FindWindow())
2076   Записывает в bSupported значение Window->GetNativeWindow()->IsFullscreenSupported()
2079 Возвращает bSupported
```

<a id="sym-1352217"></a>

## FSceneViewport::SetViewportClient

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2082 · function

```
void FSceneViewport::SetViewportClient(const TStrongPtrVariant<FViewportClient> & InViewportClient)
```

AST · строки 2082–2094

```
2084 Вызывает FViewport::SetViewportClient(InViewportClient)
2086 Если (FViewportClient* const ClientPtr = InViewportClient.Get())
2088   Записывает в bShouldCaptureMouseOnActivate значение ClientPtr->CaptureMouseOnLaunch()
2090 Иначе
2092   Записывает в bShouldCaptureMouseOnActivate значение true
```

<a id="sym-1352218"></a>

## FSceneViewport::GetRenderTargetTexture

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2096 · function

```
const FTextureRHIRef & FSceneViewport::GetRenderTargetTexture() const
```

Границы Ctags · строки 2096–2103

```
2098 Если (IsInRenderingThread())
2100   Возвращает RenderTargetTextureRenderThreadRHI
2102 Возвращает RenderTargetTextureRHI
```

<a id="sym-1352219"></a>

## FSceneViewport::SetRenderTargetTextureRenderThread

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2105 · function

```
void FSceneViewport::SetRenderTargetTextureRenderThread(FRHITexture * InRenderTargetTexture)
```

AST · строки 2105–2117

```
2107 Вызывает check(IsInRenderingThread())
2108 Записывает в RenderTargetTextureRenderThreadRHI значение InRenderTargetTexture
2109 Если (InRenderTargetTexture)
2111   Вызывает RenderThreadSlateTexture->SetRHIRef(InRenderTargetTexture, InRenderTargetTexture->GetSizeX(), InRenderTargetTexture->GetSizeY())
2113 Иначе
2115   Вызывает RenderThreadSlateTexture->SetRHIRef(nullptr, 0, 0)
```

<a id="sym-1352220"></a>

## FSceneViewport::SetInitialSize

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2119 · function

```
void FSceneViewport::SetInitialSize(FIntPoint InitialSizeXY)
```

AST · строки 2119–2126

```
2122 Если (GetSizeXY() == FIntPoint::ZeroValue)
2124   Вызывает UpdateViewportRHI(false, InitialSizeXY.X, InitialSizeXY.Y, EWindowMode::Windowed, PF_Unknown)
```

<a id="sym-1352221"></a>

## FSceneViewport::UpdateViewportRHI

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2128 · function

```
void FSceneViewport::UpdateViewportRHI(bool bDestroyed,uint32 NewSizeX,uint32 NewSizeY,EWindowMode::Type NewWindowMode,EPixelFormat PreferredPixelFormat)
```

AST · строки 2128–2227

```
2130 Вызывает check(IsInGameThread())
2133 Если (DebugCanvasDrawer)
2135   Вызывает DebugCanvasDrawer->ReleaseInternalTexture()
2137 Вызывает BeginReleaseResource(this)
2138 Вызывает FlushRenderingCommands()
2142 Записывает в SizeX значение NewSizeX
2143 Записывает в SizeY значение NewSizeY
2144 Записывает в WindowMode значение NewWindowMode
2146 Если (!bDestroyed)
2148   Объявляет — TSharedPtr<SWidget> PinnedViewport = ViewportWidget.Pin();
2149   Объявляет — void* OSWindow = nullptr;
2150   Объявляет — FVector2D WindowTopLeft = FVector2D(0.0f, 0.0f);
2151   Объявляет — FVector2D WindowBottomRight = FVector2D(0.0f, 0.0f);
2153   Если (PinnedViewport.IsValid())
2155     Если (TSharedPtr<SWindow> Window = FindWindow())
2157       Записывает в OSWindow значение Window->GetNativeWindow()->GetOSWindowHandle()
2158       Записывает в WindowTopLeft значение Window->GetPositionInScreen()
2159       Записывает в WindowBottomRight значение Window->GetPositionInScreen() + Window->GetSizeInScreen()
2163   Объявляет — FHDRMetaData OutHDRMetaData;
2164   Вызывает ComputeSceneViewportHDRMetaData(OutHDRMetaData, WindowTopLeft, WindowBottomRight, OSWindow, IsStereoRenderingAllowed())
2165   Записывает в DisplayOutputFormat значение OutHDRMetaData.DisplayOutputFormat
2166   Записывает в DisplayColorGamut значение OutHDRMetaData.DisplayColorGamut
2167   Записывает в MinimumLuminanceInNits значение OutHDRMetaData.MinimumLuminanceInNits
2168   Записывает в MaximumLuminanceInNits значение OutHDRMetaData.MaximumLuminanceInNits
2169   Записывает в MaximumFullFrameLuminanceInNits значение OutHDRMetaData.MaximumFullFrameLuminanceInNits
2170   Записывает в HDRPaperWhiteInNits значение OutHDRMetaData.HDRPaperWhiteInNits
2171   Записывает в LimitingColorSpace значение OutHDRMetaData.LimitingColorSpace
2172   Записывает в bHDRViewport значение OutHDRMetaData.bHDRSupported
2174   Вызывает BeginInitResource(this)
2176   Объявляет — FRenderCommandFence InitResourceFence;
2177   Вызывает InitResourceFence.BeginFence()
2178   Вызывает InitResourceFence.Wait()
2180   Объявляет — FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer();
2182   Если (PinnedViewport.IsValid())
2184     Если (UseSeparateRenderTarget())
2186       Объявляет — uint32 TexSizeX = SizeX, TexSizeY = SizeY;
2187       Если (IStereoRenderTargetManager* const StereoRenderTargetManager = RetrieveStereoRenderTargetManager(IsStereoRenderingAllowed()))
2189         Вызывает StereoRenderTargetManager->CalculateRenderTargetSize(*this, TexSizeX, TexSizeY)
2191       Записывает в RTTSize значение FIntPoint(TexSizeX, TexSizeY)
2195   Если (!UseSeparateRenderTarget())
2197     Объявляет — TSharedPtr<SWindow> Window = FindWindow();
2198     Вызывает Renderer->UpdateFullscreenState(Window.ToSharedRef(), NewSizeX, NewSizeY)
2201   Вызывает ViewportResizedEvent.Broadcast(this, 0)
2203 Иначе
2205   Объявляет — TArray<FSlateRenderTargetRHI*> SlateHandlesToDelete;
2207   Вызывает SlateHandlesToDelete.Emplace(RenderThreadSlateTexture)
2208   Записывает в RenderThreadSlateTexture значение nullptr
2210   Перебор — for (FFrameData& FrameData : BufferedFrames)
2212     Вызывает SlateHandlesToDelete.Emplace(FrameData.SlateHandle)
2213     Записывает в FrameData.SlateHandle значение nullptr
2217   Вызывает ENQUEUE_RENDER_COMMAND(DeleteSlateRenderTarget)( [SlateHandlesToDelete = MoveTemp(SlateHandlesToDelete)](FRHICommandListImmediate& RHICmdList) { for (FSlateRenderTargetRHI* SlateHandle : SlateHandlesToDelete) { delete SlateHandle; } })
```

<a id="sym-1352222"></a>

## FSceneViewport::UpdateViewportRHI::__anonf4c2da2e0202

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2219 · function

```
FSceneViewport::UpdateViewportRHI::__anonf4c2da2e0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2219–2224

```
2218 Захват лямбды — [SlateHandlesToDelete = MoveTemp(SlateHandlesToDelete)]
2220 Перебор — for (FSlateRenderTargetRHI* SlateHandle : SlateHandlesToDelete)
2222   Операция — delete SlateHandle
```

<a id="sym-1352223"></a>

## FSceneViewport::EnqueueBeginRenderFrame

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2229 · function

```
void FSceneViewport::EnqueueBeginRenderFrame(const bool bShouldPresent)
```

AST · строки 2229–2302

```
2231 Вызывает check(IsInGameThread())
2232 Вызывает checkf(SizeX > 0 && SizeY > 0, TEXT("FSceneViewport::EnqueueBeginRenderFrame called before calling FSceneViewport::ResizeViewport, this is unsafe and will cause crashes."))
2234 Объявляет — const bool bStereoRenderingAvailable = GEngine->StereoRenderingDevice.IsValid() && IsStereoRenderingAllowed();
2235 Объявляет — const bool bStereoRenderingEnabled = bStereoRenderingAvailable && GEngine->StereoRenderingDevice->IsStereoEnabled();
2237 Объявляет — IStereoRenderTargetManager* StereoRenderTargetManager = bStereoRenderingAvailable ? GEngine->StereoRenderingDevice->GetRenderTargetManager() : nullptr;
2239 Записывает в BufferIndex_GT значение NextBufferIndex_GT
2240 Записывает в NextBufferIndex_GT значение NumBufferedFrames ? (BufferIndex_GT + 1) % NumBufferedFrames : 0
2243 Если (bStereoRenderingAvailable)
2245   Объявляет — bool bHMDWantsSeparateRenderTarget = StereoRenderTargetManager ? StereoRenderTargetManager->ShouldUseSeparateRenderTarget() : false;
2246   Если (bHMDWantsSeparateRenderTarget != bForceSeparateRenderTarget || (bHMDWantsSeparateRenderTarget && StereoRenderTargetManager->NeedReAllocateViewportRenderTarget(*this)))
2250     Записывает в bForceSeparateRenderTarget значение bHMDWantsSeparateRenderTarget
2251     Вызывает UpdateViewportRHI(false, SizeX, SizeY, WindowMode, PF_Unknown)
2254   Если (bHMDWantsSeparateRenderTarget)
2257     Объявляет — int32 TextureIndex = StereoRenderTargetManager->AcquireColorTexture();
2258     Записывает в BufferIndex_GT значение TextureIndex < 0 ? BufferIndex_GT : TextureIndex
2260     Вызывает StereoRenderTargetManager->AcquireDepthTexture()
2264 Объявляет — ISlateViewportProvider* ViewportProvider = nullptr;
2265 Если (NumBufferedFrames && BufferedFrames[BufferIndex_GT].RenderTarget)
2267   Записывает в RenderTargetTextureRHI значение BufferedFrames[BufferIndex_GT].RenderTarget
2269 Иначе
2271   Объявляет — TSharedPtr<SWindow> Window = FindWindow();
2272   Записывает в ViewportProvider значение FSlateApplication::Get().GetRenderer()->GetViewportProvider(*Window)
2275 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2280 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Set the render target visible to the render thread. Must come before any render thread frame handling. ENQUEUE_RENDER_COMMAND(SetRenderThreadViewportTarget)([ NewRenderTargetTexture = RenderTargetTextureRHI , NewTargetIndex = BufferIndex_GT , bShouldPresent , ViewportProvider , this ](FRHICommandListImmediate& RHICmdList) { BufferIndex_RT = NewTargetIndex; FRHITexture* Target = NewRenderTargetTexture; if (ViewportProvider) { Target = ViewportProvider->GetBackBufferResource(); } check(Target); SetRenderTargetTextureRenderThread(Target); });
```

<a id="sym-1352224"></a>

## FSceneViewport::EnqueueBeginRenderFrame::__anonf4c2da2e0302

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2290 · function

```
FSceneViewport::EnqueueBeginRenderFrame::__anonf4c2da2e0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2290–2301

```
2283 Захват лямбды — [ NewRenderTargetTexture = RenderTargetTextureRHI , NewTargetIndex = BufferIndex_GT , bShouldPresent , ViewportProvider , this ]
2291 Записывает в BufferIndex_RT значение NewTargetIndex
2292 Объявляет — FRHITexture* Target = NewRenderTargetTexture;
2294 Если (ViewportProvider)
2296   Записывает в Target значение ViewportProvider->GetBackBufferResource()
2299 Вызывает check(Target)
2300 Вызывает SetRenderTargetTextureRenderThread(Target)
```

<a id="sym-1352225"></a>

## FSceneViewport::EnqueueEndRenderFrame

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2304 · function

```
void FSceneViewport::EnqueueEndRenderFrame(const bool bLockToVsync,const bool bShouldPresent)
```

AST · строки 2304–2332

```
2306 Объявляет — bool bPresent = (PresentAndStopMovieDelay <= 0) ? bShouldPresent : false;
2310 Вызывает ENQUEUE_RENDER_COMMAND(EndDrawingCommand, LoopTick)([this, bLockToVsync, bPresent](FRHICommandListImmediate& RHICmdList) { if (UseSeparateRenderTarget()) { if (BufferedFrames[BufferIndex_RT].SlateHandle) { RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRenderThreadRHI, ERHIAccess::Unknown, ERHIAccess::SRVMask)); } } else { // Note: this releases our reference but does not release the resource as it is owned by slate (this is intended) RenderTargetTextureRenderThreadRHI.SafeRelease(); RenderThreadSlateTexture->SetRHIRef(nullptr, 0, 0); } })
2328 Если (DebugCanvasDrawer->GetGameThreadDebugCanvas() && DebugCanvasDrawer->GetGameThreadDebugCanvas()->HasBatchesToRender() && DebugCanvas.IsValid())
2330   Вызывает DebugCanvas.Pin()->Invalidate(EInvalidateWidget::Paint)
```

<a id="sym-1352226"></a>

## FSceneViewport::EnqueueEndRenderFrame::__anonf4c2da2e0402

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2311 · function

```
FSceneViewport::EnqueueEndRenderFrame::__anonf4c2da2e0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2311–2325

```
2310 Захват лямбды — [this, bLockToVsync, bPresent]
2312 Если (UseSeparateRenderTarget())
2314   Если (BufferedFrames[BufferIndex_RT].SlateHandle)
2316     Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRenderThreadRHI, ERHIAccess::Unknown, ERHIAccess::SRVMask))
2319 Иначе
2322   Вызывает RenderTargetTextureRenderThreadRHI.SafeRelease()
2323   Вызывает RenderThreadSlateTexture->SetRHIRef(nullptr, 0, 0)
```

<a id="sym-1352227"></a>

## FSceneViewport::Tick

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2334 · function

```
void FSceneViewport::Tick(const FGeometry & AllottedGeometry,double InCurrentTime,float DeltaTime)
```

AST · строки 2334–2338

```
2336 Вызывает UpdateCachedGeometry(AllottedGeometry)
2337 Вызывает ProcessInput( DeltaTime )
```

<a id="sym-1352228"></a>

## FSceneViewport::OnPlayWorldViewportSwapped

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2340 · function

```
void FSceneViewport::OnPlayWorldViewportSwapped(const FSceneViewport & OtherViewport)
```

AST с фрагментами · строки 2340–2359

```
2343 Если ( GetSizeXY() != OtherViewport.GetSizeXY() )
2346   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FScopedConditionalWorldSwitcher WorldSwitcher(ViewportClient);
2348   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UpdateViewportRHI( false, OtherViewport.GetSizeXY().X, OtherViewport.GetSizeXY().Y, EWindowMode::Windowed, PF_Unknown );
2354   Вызывает Invalidate()
2358 Вызывает SwapStatCommands(OtherViewport)
```

<a id="sym-1352229"></a>

## FSceneViewport::SwapStatCommands

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2362 · function

```
void FSceneViewport::SwapStatCommands(const FSceneViewport & OtherViewport)
```

AST с фрагментами · строки 2362–2378

```
2364 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportClient* const ClientA = ViewportClient;
2366 Объявляет — FViewportClient* const ClientB = OtherViewport.ViewportClient;
2367 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS check(ClientA && ClientB);
2370 Объявляет — const TArray<FString>* StatsA = ClientA->GetEnabledStats();
2371 Объявляет — const TArray<FString>* StatsB = ClientB->GetEnabledStats();
2372 Если (StatsA && StatsB)
2374   Объявляет — const TArray<FString> StatsCopy = *StatsA;
2375   Вызывает ClientA->SetEnabledStats(*StatsB)
2376   Вызывает ClientB->SetEnabledStats(StatsCopy)
```

<a id="sym-1352230"></a>

## FSceneViewport::InitRHI

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2380 · function

```
void FSceneViewport::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 2380–2505

```
2382 Если (bRequiresHitProxyStorage)
2385   Вызывает HitProxyMap.Init(RHICmdList, SizeX,SizeY)
2387 Записывает в RTTSize значение FIntPoint(0, 0)
2389 Объявляет — uint32 TexSizeX = SizeX, TexSizeY = SizeY;
2391 Объявляет — static const auto CVarDefaultBackBufferPixelFormat = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultBackBufferPixelFormat"));
2392 Записывает в SceneTargetFormat значение EDefaultBackBufferPixelFormat::Convert2PixelFormat(EDefaultBackBufferPixelFormat::FromInt(CVarDefaultBackBufferPixelFormat->GetValueOnRenderThread()))
2394 Если (bHDRViewport)
2396   Записывает в SceneTargetFormat значение GRHIHDRDisplayOutputFormat
2399 Если (UseSeparateRenderTarget())
2401   Объявляет — int32 NewNumBufferedFrames = 1;
2402   Объявляет — TArray<FTextureRHIRef> ExternalRenderTargets;
2403   Объявляет — TArray<FTextureRHIRef> ExternalResourceTextures;
2406   Объявляет — bool bExternallyAllocatedRenderTargets = false;
2407   Если (IStereoRenderTargetManager* StereoRenderTargetManager = RetrieveStereoRenderTargetManager(IsStereoRenderingAllowed()))
2409     Вызывает StereoRenderTargetManager->CalculateRenderTargetSize(*this, TexSizeX, TexSizeY)
2410     Записывает в bExternallyAllocatedRenderTargets значение StereoRenderTargetManager->AllocateRenderTargetTextures(RHICmdList, TexSizeX, TexSizeY, SceneTargetFormat, 1, TexCreate_None, TexCreate_RenderTargetable, ExternalRenderTargets, ExternalResourceTextures)
2411     Если (bExternallyAllocatedRenderTargets)
2413       Вызывает check(ExternalRenderTargets.Num() == ExternalResourceTextures.Num())
2414       Вызывает check(ExternalRenderTargets.Num() > 0)
2415       Записывает в NewNumBufferedFrames значение ExternalRenderTargets.Num()
2420   Перебор — for (FFrameData& FrameData : BufferedFrames)
2422     Если (!FrameData.SlateHandle)
2424       Записывает в FrameData.SlateHandle значение new FSlateRenderTargetRHI(nullptr, 0, 0)
2426     Записывает в FrameData.RenderTarget значение nullptr
2427     Записывает в FrameData.ResourceTexture значение nullptr
2430   Если (BufferedFrames.Num() < NewNumBufferedFrames)
2433     Цикл — for (int32 Index = BufferedFrames.Num(); Index < NewNumBufferedFrames; Index++)
2435       Вызывает BufferedFrames.Emplace(new FSlateRenderTargetRHI(nullptr, 0, 0))
2438   Иначе
2438     Если (BufferedFrames.Num() > NewNumBufferedFrames)
2440       Вызывает BufferedFrames.SetNum(NewNumBufferedFrames)
2443   Цикл — for (int32 Index = 0; Index < NewNumBufferedFrames; Index++)
2445     Объявляет — FTextureRHIRef RenderTarget;
2446     Объявляет — FTextureRHIRef ResourceTexture;
2448     Если (bExternallyAllocatedRenderTargets)
2450       Записывает в RenderTarget значение MoveTemp(ExternalRenderTargets[Index])
2451       Записывает в ResourceTexture значение MoveTemp(ExternalResourceTextures[Index])
2453     Иначе
2455       Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("BufferedRT")) .SetExtent(TexSizeX, TexSizeY) .SetFormat(SceneTargetFormat) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask);
2462       Записывает в RenderTarget значение ResourceTexture = RHICmdList.CreateTexture(Desc)
2465     Записывает в BufferedFrames[Index].RenderTarget значение RenderTarget
2466     Записывает в BufferedFrames[Index].ResourceTexture значение ResourceTexture
2468     Если (BufferedFrames[Index].SlateHandle)
2470       Вызывает BufferedFrames[Index].SlateHandle->SetRHIRef(ResourceTexture, TexSizeX, TexSizeY)
2475   Цикл — for (int32 Index = NewNumBufferedFrames; Index < BufferedFrames.Num(); Index++)
2477     Если (BufferedFrames[Index].SlateHandle)
2479       Вызывает BufferedFrames[Index].SlateHandle->SetRHIRef(nullptr, 0, 0)
2481     Записывает в BufferedFrames[Index].RenderTarget значение nullptr
2482     Записывает в BufferedFrames[Index].ResourceTexture значение nullptr
2485   Записывает в BufferIndex_GT значение 0
2486   Записывает в BufferIndex_RT значение 0
2487   Записывает в NextBufferIndex_GT значение (BufferIndex_GT + 1) % NewNumBufferedFrames
2488   Записывает в NumBufferedFrames значение NewNumBufferedFrames
2490   Записывает в RenderTargetTextureRHI значение BufferedFrames[BufferIndex_GT].ResourceTexture
2492 Иначе
2494   Если (BufferedFrames.Num() == 0)
2496     Вызывает BufferedFrames.Emplace()
2499   Записывает в RenderTargetTextureRHI значение nullptr
2500   Записывает в BufferIndex_GT значение 0
2501   Записывает в BufferIndex_RT значение 0
2502   Записывает в NextBufferIndex_GT значение 0
2503   Записывает в NumBufferedFrames значение 0
```

<a id="sym-1352231"></a>

## FSceneViewport::ReleaseRHI

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2507 · function

```
void FSceneViewport::ReleaseRHI()
```

AST · строки 2507–2522

```
2509 Вызывает FViewport::ReleaseRHI()
2511 Перебор — for (FFrameData& FrameData : BufferedFrames)
2513   Если (FrameData.SlateHandle)
2515     Вызывает FrameData.SlateHandle->ReleaseRHI()
2518 Если (RenderThreadSlateTexture)
2520   Вызывает RenderThreadSlateTexture->ReleaseRHI()
```

<a id="sym-1352232"></a>

## FSceneViewport::SetPreCaptureMousePosFromSlateCursor

Source/Runtime/Engine/Private/Slate/SceneViewport.cpp, строка 2524 · function

```
void FSceneViewport::SetPreCaptureMousePosFromSlateCursor()
```

AST · строки 2524–2527

```
2526 Записывает в PreCaptureCursorPos значение FSlateApplication::Get().GetCursorPos().IntPoint()
```

<a id="sym-1352233"></a>

## USlateBrushAsset::USlateBrushAsset

Source/Runtime/Engine/Private/Slate/SlateBrushAsset.cpp, строка 7 · function

```
USlateBrushAsset::USlateBrushAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1352234"></a>

## USlateBrushAsset::PostLoad

Source/Runtime/Engine/Private/Slate/SlateBrushAsset.cpp, строка 14 · function

```
void USlateBrushAsset::PostLoad()
```

AST · строки 14–22

```
16 Вызывает Super::PostLoad()
18 Если ( Brush.Tint_DEPRECATED != FLinearColor::White )
20   Записывает в Brush.TintColor значение FSlateColor( Brush.Tint_DEPRECATED )
```

<a id="sym-1352235"></a>

## FSlateGameResources::New

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 17 · function

```
TSharedRef<FSlateGameResources> FSlateGameResources::New(const FName & InStyleSetName,const FString & ScopeToDirectory,const FString & InBasePath)
```

AST · строки 17–22

```
19 Объявляет — const TSharedRef<FSlateGameResources> NewStyle = MakeShareable(new FSlateGameResources(InStyleSetName));
20 Вызывает NewStyle->Initialize( ScopeToDirectory, InBasePath )
21 Возвращает NewStyle
```

<a id="sym-1352236"></a>

## FSlateGameResources::FSlateGameResources

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 24 · function

```
FSlateGameResources::FSlateGameResources(const FName & InStyleSetName)
```

AST · строки 24–30

```
25 Инициализирует — : FSlateStyleSet( InStyleSetName ) , UIResources() , BasePath() , HasBeenInitialized( false )
29 Пустое тело функции.
```

<a id="sym-1352237"></a>

## FSlateGameResources::~FSlateGameResources

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 32 · function

```
FSlateGameResources::~FSlateGameResources()
```

AST · строки 32–44

```
34 Если ( GIsEditor && FModuleManager::Get().IsModuleLoaded( TEXT("AssetRegistry") ) )
36   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>( TEXT("AssetRegistry") );
37   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule.TryGet();
38   Если (AssetRegistry)
40     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
41     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
```

<a id="sym-1352238"></a>

## FSlateGameResources::SetContentRoot

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 46 · function

```
void FSlateGameResources::SetContentRoot(const FString & InContentRootDir)
```

AST · строки 46–50

```
48 Вызывает checkf( ContentRootDir.IsEmpty(), TEXT("You can't change the root directory after setting it") )
49 Записывает в ContentRootDir значение InContentRootDir
```

<a id="sym-1352239"></a>

## FSlateGameResources::GetBrush

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 52 · function

```
const FSlateBrush * FSlateGameResources::GetBrush(const FName PropertyName,const ANSICHAR * Specifier,const ISlateStyle * RequestingStyle) const
```

AST · строки 52–64

```
54 Вызывает ensureMsgf(Specifier == NULL, TEXT("Attempting to look up resource (%s, %s). \n Specifiers not supported by Slate Resource Sets loaded from content browser."), *PropertyName.ToString(), ANSI_TO_TCHAR(Specifier))
55 Объявляет — FName CleanName = GetCleanName(PropertyName);
56 Объявляет — auto* Resource = UIResources.Find(CleanName);
57 Если (Resource)
59   Объявляет — const USlateBrushAsset* BrushAsset = Cast<USlateBrushAsset>(*Resource);
60   Вызывает ensureMsgf(BrushAsset, TEXT("Could not find resource '%s'"), *CleanName.ToString())
61   Возвращает BrushAsset ? &BrushAsset->Brush : GetDefaultBrush()
63 Возвращает FSlateStyleSet::GetBrush(PropertyName, Specifier, RequestingStyle)
```

<a id="sym-1352240"></a>

## FSlateGameResources::GetOptionalBrush

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 66 · function

```
const FSlateBrush * FSlateGameResources::GetOptionalBrush(const FName PropertyName,const ANSICHAR * Specifier,const FSlateBrush * const InDefaultBrush) const
```

AST · строки 66–78

```
68 Вызывает ensureMsgf(Specifier == NULL, TEXT("Attempting to look up resource (%s, %s). \n Specifiers not supported by Slate Resource Sets loaded from content browser."), *PropertyName.ToString(), ANSI_TO_TCHAR(Specifier))
69 Объявляет — FName CleanName = GetCleanName(PropertyName);
70 Объявляет — auto* Resource = UIResources.Find(CleanName);
71 Если (Resource)
73   Объявляет — const USlateBrushAsset* BrushAsset = Cast<USlateBrushAsset>(*Resource);
74   Вызывает ensureMsgf(BrushAsset, TEXT("Could not find resource '%s'"), *CleanName.ToString())
75   Возвращает BrushAsset ? &BrushAsset->Brush : InDefaultBrush
77 Возвращает FSlateStyleSet::GetOptionalBrush(PropertyName, Specifier, InDefaultBrush)
```

<a id="sym-1352241"></a>

## FSlateGameResources::GetCurveFloat

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 80 · function

```
UCurveFloat * FSlateGameResources::GetCurveFloat(const FName AssetName) const
```

AST · строки 80–87

```
82 Объявляет — FName CleanName = GetCleanName(AssetName);
83 Объявляет — auto* Resource = UIResources.Find(CleanName);
84 Объявляет — UCurveFloat* Curve = Resource ? Cast<UCurveFloat>(*Resource) : NULL;
85 Вызывает ensureMsgf(Curve, TEXT("Could not find resource '%s'"), *CleanName.ToString())
86 Возвращает Curve
```

<a id="sym-1352242"></a>

## FSlateGameResources::GetCurveVector

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 89 · function

```
UCurveVector * FSlateGameResources::GetCurveVector(const FName AssetName) const
```

AST · строки 89–96

```
91 Объявляет — FName CleanName = GetCleanName(AssetName);
92 Объявляет — auto* Resource = UIResources.Find(CleanName);
93 Объявляет — UCurveVector* Curve = Resource ? Cast<UCurveVector>(*Resource) : NULL;
94 Вызывает ensureMsgf(Curve, TEXT("Could not find resource '%s'"), *CleanName.ToString())
95 Возвращает Curve
```

<a id="sym-1352243"></a>

## FSlateGameResources::GetCurveLinearColor

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 98 · function

```
UCurveLinearColor * FSlateGameResources::GetCurveLinearColor(const FName AssetName) const
```

AST · строки 98–105

```
100 Объявляет — FName CleanName = GetCleanName(AssetName);
101 Объявляет — auto* Resource = UIResources.Find(CleanName);
102 Объявляет — UCurveLinearColor* Curve = Resource ? Cast<UCurveLinearColor>(*Resource) : NULL;
103 Вызывает ensureMsgf(Curve, TEXT("Could not find resource '%s'"), *CleanName.ToString())
104 Возвращает Curve
```

<a id="sym-1352244"></a>

## FSlateGameResources::GetResources

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 107 · function

```
void FSlateGameResources::GetResources(TArray<const FSlateBrush * > & OutResources) const
```

AST · строки 107–128

```
109 Вызывает FSlateStyleSet::GetResources( OutResources )
111 Цикл — for( auto PairIter = UIResources.CreateConstIterator(); PairIter; ++PairIter )
113   Объявляет — const USlateWidgetStyleAsset* Style = Cast<USlateWidgetStyleAsset>(PairIter->Value);
114   Объявляет — const USlateBrushAsset* SlateBrushAsset = Cast<USlateBrushAsset>(PairIter->Value);
115   Если ( Style && Style->CustomStyle )
117     Объявляет — const FSlateWidgetStyle* Definition = Style->CustomStyle->GetStyle();
118     Если ( Definition != NULL )
120       Вызывает Definition->GetResources( OutResources )
123   Иначе
123     Если ( SlateBrushAsset )
125       Вызывает OutResources.AddUnique(&SlateBrushAsset->Brush)
```

<a id="sym-1352245"></a>

## FSlateGameResources::GetWidgetStyleInternal

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 130 · function

```
const FSlateWidgetStyle * FSlateGameResources::GetWidgetStyleInternal(const FName DesiredTypeName,const FName StyleName,const FSlateWidgetStyle * DefaultStyle,bool bWarnIfNotFound) const
```

AST · строки 130–151

```
132 Объявляет — auto* UIResourcePtr = UIResources.Find( StyleName );
133 Объявляет — USlateWidgetStyleAsset* StyleAsset = UIResourcePtr ? Cast<USlateWidgetStyleAsset>(*UIResourcePtr) : NULL;
135 Если ( StyleAsset == NULL )
137   Возвращает FSlateStyleSet::GetWidgetStyleInternal( DesiredTypeName, StyleName, DefaultStyle, bWarnIfNotFound)
140 Объявляет — const FSlateWidgetStyle* Style = StyleAsset->GetStyleChecked( DesiredTypeName );
142 Если ( Style == NULL && GIsEditor)
144   Объявляет — TSharedRef< FTokenizedMessage > Message = FTokenizedMessage::Create( EMessageSeverity::Error, FText::Format( NSLOCTEXT("SlateStyleSet", "WrongWidgetStyleType", "The Slate Widget Style '{0}' is not of the desired type. Desired: '{1}', Actual: '{2}'"), FText::FromName( StyleName ), FText::FromName( DesiredTypeName ), FText::FromName( StyleAsset->CustomStyle->GetStyle()->GetTypeName() ) ) );
145   Вызывает Message->AddToken( FAssetNameToken::Create( StyleAsset->GetPathName(), FText::FromString( StyleAsset->GetName() ) ) )
147   Вызывает Log(Message)
150 Возвращает Style
```

<a id="sym-1352246"></a>

## FSlateGameResources::Log

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 153 · function

```
void FSlateGameResources::Log(ISlateStyle::EStyleMessageSeverity Severity,const FText & Message) const
```

AST · строки 153–177

```
155 Если (GIsEditor)
157   Объявляет — const EMessageSeverity::Type EngineMessageSeverity = [Severity]() { switch (Severity) { default: case ISlateStyle::EStyleMessageSeverity::Error: return EMessageSeverity::Error; case ISlateStyle::EStyleMessageSeverity::PerformanceWarning: return EMessageSeverity::PerformanceWarning; case ISlateStyle::EStyleMessageSeverity::Warning: return EMessageSeverity::Warning; case ISlateStyle::EStyleMessageSeverity::Info: return EMessageSeverity::Info; } }();
169   Объявляет — FMessageLog SlateStyleLog("SlateStyleLog");
170   Вызывает SlateStyleLog.AddMessage(FTokenizedMessage::Create(EngineMessageSeverity, Message))
172   Если (EngineMessageSeverity <= EMessageSeverity::Warning)
174     Вызывает SlateStyleLog.Open()
```

<a id="sym-1352247"></a>

## FSlateGameResources::Log::__anon55e8dcee0102

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 158 · function

```
FSlateGameResources::Log::__anon55e8dcee0102()
```

Лямбда AST · строки 158–167

```
157 Захват лямбды — [Severity]
159 Выбор ветви — switch (Severity)
161   Ветка default
162   Ветка ISlateStyle::EStyleMessageSeverity::Error
162     Возвращает EMessageSeverity::Error
163   Ветка ISlateStyle::EStyleMessageSeverity::PerformanceWarning
163     Возвращает EMessageSeverity::PerformanceWarning
164   Ветка ISlateStyle::EStyleMessageSeverity::Warning
164     Возвращает EMessageSeverity::Warning
165   Ветка ISlateStyle::EStyleMessageSeverity::Info
165     Возвращает EMessageSeverity::Info
```

<a id="sym-1352248"></a>

## FSlateGameResources::Log

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 179 · function

```
void FSlateGameResources::Log(const TSharedRef<class FTokenizedMessage> & Message) const
```

AST · строки 179–191

```
181 Если (GIsEditor)
183   Объявляет — FMessageLog SlateStyleLog("SlateStyleLog");
184   Вызывает SlateStyleLog.AddMessage(Message)
186   Если (Message->GetSeverity() <= EMessageSeverity::Warning)
188     Вызывает SlateStyleLog.Open()
```

<a id="sym-1352249"></a>

## FSlateGameResources::Initialize

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 193 · function

```
void FSlateGameResources::Initialize(const FString & ScopeToDirectory,const FString & InBasePath)
```

AST · строки 193–218

```
195 Вызывает UIResources.Empty()
196 Вызывает SetContentRoot( ScopeToDirectory )
197 Записывает в BasePath значение InBasePath
199 Объявляет — TArray<UObject*> LoadedObjects;
200 Если (EngineUtils::FindOrLoadAssetsByPath(ContentRootDir, LoadedObjects, EngineUtils::ATL_Regular))
202   Цикл — for( auto ObjectIter = LoadedObjects.CreateConstIterator(); ObjectIter; ++ObjectIter )
204     Вызывает AddAssetToCache( *ObjectIter, true )
208 Если ( !HasBeenInitialized && GIsEditor )
210   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>( TEXT("AssetRegistry") );
211   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
213   Вызывает AssetRegistry.OnAssetAdded().AddRaw( this, &FSlateGameResources::AddAsset )
214   Вызывает AssetRegistry.OnAssetRemoved().AddRaw( this, &FSlateGameResources::RemoveAsset )
217 Записывает в HasBeenInitialized значение true
```

<a id="sym-1352250"></a>

## FSlateGameResources::AddAsset

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 220 · function

```
void FSlateGameResources::AddAsset(const FAssetData & InAddedAssetData)
```

AST · строки 220–226

```
222 Если ( ShouldCache( InAddedAssetData ) )
224   Вызывает AddAssetToCache( InAddedAssetData.GetAsset(), false )
```

<a id="sym-1352251"></a>

## FSlateGameResources::RemoveAsset

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 228 · function

```
void FSlateGameResources::RemoveAsset(const FAssetData & InRemovedAssetData)
```

Передаёт управление RemoveAssetFromCache с аргументами  InRemovedAssetData . Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает RemoveAssetFromCache( InRemovedAssetData )
```

<a id="sym-1352252"></a>

## FSlateGameResources::ShouldCache

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 233 · function

```
bool FSlateGameResources::ShouldCache(const FAssetData & InAssetData)
```

AST · строки 233–237

```
235 Возвращает InAssetData.PackageName.ToString().StartsWith( ContentRootDir, ESearchCase::CaseSensitive ) && InAssetData.AssetClassPath == USlateWidgetStyleAsset::StaticClass()->GetClassPathName()
```

<a id="sym-1352253"></a>

## FSlateGameResources::AddAssetToCache

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 239 · function

```
void FSlateGameResources::AddAssetToCache(UObject * InStyleObject,bool bEnsureUniqueness)
```

AST · строки 239–266

```
241 Объявляет — const USlateWidgetStyleAsset* StyleObject = Cast<USlateWidgetStyleAsset>(InStyleObject);
242 Объявляет — const USlateBrushAsset* SlateBrushAsset = Cast<USlateBrushAsset>(InStyleObject);
243 Объявляет — const UCurveBase* CurveAsset = Cast<UCurveBase>(InStyleObject);
244 Объявляет — const bool bSupportedAssetType = StyleObject != NULL || SlateBrushAsset != NULL || CurveAsset != NULL;
245 Если ( bSupportedAssetType )
247   Объявляет — const FName StyleName = GenerateMapName( InStyleObject );
248   Объявляет — TObjectPtr<UObject>* ExistingAsset = NULL;
249   Если ( bEnsureUniqueness )
251     Записывает в ExistingAsset значение UIResources.Find( StyleName )
254   Если ( ExistingAsset != NULL )
256     Вызывает Log(EStyleMessageSeverity::Error, FText::Format( NSLOCTEXT("SlateWidgetStyleSet", "LoadingError", "Encountered multiple Slate Widget Styles with the same name. Name: '{0}', First Asset: '{1}',  Second Asset: '{2}'."), FText::FromName( StyleName ), FText::FromString( InStyleObject->GetPathName() ), FText::FromString( InStyleObject->GetPathName() ) ) )
261   Иначе
263     Вызывает UIResources.Add( StyleName, InStyleObject )
```

<a id="sym-1352254"></a>

## FSlateGameResources::RemoveAssetFromCache

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 268 · function

```
void FSlateGameResources::RemoveAssetFromCache(const FAssetData & AssetData)
```

AST · строки 268–274

```
270 Если ( ShouldCache( AssetData ) )
272   Вызывает UIResources.Remove( GenerateMapName( AssetData ) )
```

<a id="sym-1352255"></a>

## FSlateGameResources::GenerateMapName

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 276 · function

```
FName FSlateGameResources::GenerateMapName(const FAssetData & AssetData)
```

AST · строки 276–292

```
278 Объявляет — const FString PackagePath = AssetData.PackagePath.ToString();
279 Объявляет — FString MapName = PackagePath.Right( PackagePath.Len() - BasePath.Len() );
281 Если ( MapName.IsEmpty() )
283   Записывает в MapName значение AssetData.AssetName.ToString()
285 Иначе
287   Обновляет MapName операцией += с TEXT("/")
288   Обновляет MapName операцией += с AssetData.AssetName.ToString()
291 Возвращает FName( *MapName )
```

<a id="sym-1352256"></a>

## FSlateGameResources::GenerateMapName

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 294 · function

```
FName FSlateGameResources::GenerateMapName(UObject * StyleObject)
```

AST · строки 294–297

```
296 Возвращает GenerateMapName( FAssetData( StyleObject ) )
```

<a id="sym-1352257"></a>

## FSlateGameResources::GetCleanName

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 299 · function

```
FName FSlateGameResources::GetCleanName(const FName & AssetName) const
```

AST · строки 299–308

```
301 Объявляет — static const FString SplitOn = "'";
302 Объявляет — FString RetValue = AssetName.ToString();
303 Если (!FPaths::GetBaseFilename(RetValue, false).Split(SplitOn, NULL, &RetValue))
305   Возвращает AssetName
307 Возвращает FName(*RetValue)
```

<a id="sym-1352258"></a>

## FSlateGameResources::AddReferencedObjects

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 310 · function

```
void FSlateGameResources::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами  UIResources . Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает Collector.AddReferencedObjects( UIResources )
```

<a id="sym-1352259"></a>

## FSlateGameResources::GetReferencerName

Source/Runtime/Engine/Private/Slate/SlateGameResources.cpp, строка 315 · function

```
FString FSlateGameResources::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSlateGameResources". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает TEXT("FSlateGameResources")
```

<a id="sym-1352260"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Slate/SlateSoundDevice.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSlateSoundDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1352261"></a>

## FSlateSoundDevice::PlaySound

Source/Runtime/Engine/Private/Slate/SlateSoundDevice.cpp, строка 11 · function

```
void FSlateSoundDevice::PlaySound(const FSlateSound & Sound,int32 UserIndex) const
```

AST · строки 11–43

```
13 Если ( GEngine && Sound.GetResourceObject() != nullptr )
15   Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetActiveAudioDevice();
16   Если (AudioDevice)
18     Объявляет — UObject* const Object = Sound.GetResourceObject();
19     Объявляет — USoundBase* const SoundResource = Cast<USoundBase>(Object);
20     Если (SoundResource)
22       Объявляет — FActiveSound NewActiveSound;
23       Вызывает NewActiveSound.SetSound(SoundResource)
24       Записывает в NewActiveSound.bIsUISound значение true
25       Записывает в NewActiveSound.UserIndex значение UserIndex
26       Записывает в NewActiveSound.Priority значение SoundResource->Priority
28       Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
29         Объявляет — const FString* EventLogID = &Audio::Trace::EventLog::ID::PlayRequestSlateSound;
30         Ветка препроцессора — #else
31           Объявляет — const FString* EventLogID = nullptr;
34       Вызывает AudioDevice->AddNewActiveSound(NewActiveSound, nullptr, EventLogID)
36     Иначе
36       Если (Object)
39         Вызывает UE_LOGF(LogSlateSoundDevice, Error, "A sound contains a non-sound resource '%ls'", *Object->GetName())
```

<a id="sym-1352262"></a>

## FSlateSoundDevice::GetSoundDuration

Source/Runtime/Engine/Private/Slate/SlateSoundDevice.cpp, строка 45 · function

```
float FSlateSoundDevice::GetSoundDuration(const FSlateSound & Sound) const
```

AST · строки 45–49

```
47 Объявляет — USoundBase* const SoundResource = Cast<USoundBase>(Sound.GetResourceObject());
48 Возвращает (SoundResource) ? SoundResource->Duration : 0.0f
```

<a id="sym-1352263"></a>

## FSlateSoundDevice::~FSlateSoundDevice

Source/Runtime/Engine/Private/Slate/SlateSoundDevice.h, строка 12 · prototype

```
FSlateSoundDevice::~FSlateSoundDevice()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1352264"></a>

## FSlateSoundDevice::PlaySound

Source/Runtime/Engine/Private/Slate/SlateSoundDevice.h, строка 15 · prototype

```
void FSlateSoundDevice::PlaySound(const FSlateSound & Sound,int32 UserIndex=0) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352261)

<a id="sym-1352265"></a>

## FSlateSoundDevice::GetSoundDuration

Source/Runtime/Engine/Private/Slate/SlateSoundDevice.h, строка 16 · prototype

```
float FSlateSoundDevice::GetSoundDuration(const FSlateSound & Sound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352262)

<a id="sym-1352266"></a>

## USlateTextureAtlasInterface::USlateTextureAtlasInterface

Source/Runtime/Engine/Private/Slate/SlateTextureAtlasInterface.cpp, строка 7 · function

```
USlateTextureAtlasInterface::USlateTextureAtlasInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1352267"></a>

## FSlateTexture2DRHIRef::FSlateTexture2DRHIRef

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 10 · function

```
FSlateTexture2DRHIRef::FSlateTexture2DRHIRef(FTextureRHIRef InRef,uint32 InWidth,uint32 InHeight)
```

AST · строки 10–19

```
11 Инициализирует — : TSlateTexture( InRef ) , Width( InWidth ) , Height( InHeight ) , TexCreateFlags( TexCreate_None ) , PixelFormat( PF_Unknown ) , bCreateEmptyTexture( false )
17 Пустое тело функции.
```

<a id="sym-1352268"></a>

## FSlateTexture2DRHIRef::FSlateTexture2DRHIRef

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 21 · function

```
FSlateTexture2DRHIRef::FSlateTexture2DRHIRef(uint32 InWidth,uint32 InHeight,EPixelFormat InPixelFormat,TSharedPtr<FSlateTextureData,ESPMode::ThreadSafe> InTextureData,ETextureCreateFlags InTexCreateFlags,bool bInCreateEmptyTexture)
```

AST · строки 21–30

```
22 Инициализирует — : Width( InWidth ) , Height( InHeight ) , TexCreateFlags( InTexCreateFlags ) , TextureData( InTextureData ) , PixelFormat( InPixelFormat ) , bCreateEmptyTexture( bInCreateEmptyTexture )
28 Пустое тело функции.
```

<a id="sym-1352269"></a>

## FSlateTexture2DRHIRef::~FSlateTexture2DRHIRef

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 32 · function

```
FSlateTexture2DRHIRef::~FSlateTexture2DRHIRef()
```

AST · строки 32–35

```
33 Пустое тело функции.
```

<a id="sym-1352270"></a>

## FSlateTexture2DRHIRef::Cleanup

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 37 · function

```
void FSlateTexture2DRHIRef::Cleanup()
```

AST · строки 37–41

```
39 Вызывает BeginReleaseResource(this)
40 Вызывает BeginCleanup(this)
```

<a id="sym-1352271"></a>

## FSlateTexture2DRHIRef::InitRHI

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 45 · function

```
void FSlateTexture2DRHIRef::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 45–112

```
47 Вызывает SCOPED_LOADTIMER(FSlateTexture2DRHIRef_InitDynamicRHI)
49 Вызывает check( IsInRenderingThread() )
51 Если ( Width > 0 && Height > 0 )
53   Объявляет — const bool bValid = TextureData.IsValid();
54   Объявляет — const bool bHasUploadData = TextureData.IsValid() && TextureData->GetRawBytes().Num() > 0;
56   Если (bValid || bHasUploadData || bCreateEmptyTexture)
58     Вызывает check(!IsValidRef(ShaderResource))
60     Объявляет — FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(TEXT("FSlateTexture2DRHIRef"), Width, Height, PixelFormat) .SetFlags(TexCreateFlags) .SetClassName(NAME_FSlateTexture2DRHIRef);
65     Если (bHasUploadData)
67       Вызывает CreateDesc.SetInitActionInitializer()
70     Объявляет — FRHITextureInitializer Initializer = RHICmdList.CreateTextureInitializer(CreateDesc);
72     Если (bHasUploadData)
74       Вызывает check(Width == TextureData->GetWidth())
75       Вызывает check(Height == TextureData->GetHeight())
77       Объявляет — const FRHITextureSubresourceInitializer Subresource = Initializer.GetTexture2DSubresource(0);
79       Объявляет — const uint8* SourceTextureData = TextureData->GetRawBytes().GetData();
81       Объявляет — const uint32 BlocksX = GPixelFormats[PixelFormat].GetBlockCountForWidth(Width);
82       Объявляет — const uint32 BlocksY = GPixelFormats[PixelFormat].GetBlockCountForHeight(Height);
83       Объявляет — const uint32 SourceDataStride = BlocksX * GPixelFormats[PixelFormat].BlockBytes;
85       Вызывает checkf((uint32)TextureData->GetRawBytes().Num() >= SourceDataStride * BlocksY, TEXT("Not enough bytes in source TextureData to complete copy operation"))
87       Если (Subresource.Stride == SourceDataStride)
89         Вызывает FMemory::Memcpy(Subresource.Data, SourceTextureData, Subresource.Stride * BlocksY)
91       Иначе
93         Объявляет — uint8* WritePointer = reinterpret_cast<uint8*>(Subresource.Data);
95         Вызывает checkf(SourceDataStride < Subresource.Stride, TEXT("Texture stride of %llu is smaller than source data stride of %u, PixelFormat=%s (%d)"), Subresource.Stride, SourceDataStride, GPixelFormats[PixelFormat].Name, (int32)PixelFormat)
96         Цикл — for (uint32 i = 0; i < BlocksY; i++)
98           Вызывает FMemory::Memcpy(WritePointer, SourceTextureData, SourceDataStride)
99           Обновляет WritePointer операцией += с Subresource.Stride
100           Обновляет SourceTextureData операцией += с SourceDataStride
103       Вызывает TextureData->Empty()
106     Записывает в ShaderResource значение Initializer.Finalize()
107     Вызывает check(IsValidRef(ShaderResource))
109     Вызывает INC_MEMORY_STAT_BY(STAT_SlateTextureGPUMemory, Width * Height * GPixelFormats[PixelFormat].BlockBytes)
```

<a id="sym-1352272"></a>

## FSlateTexture2DRHIRef::ReleaseRHI

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 114 · function

```
void FSlateTexture2DRHIRef::ReleaseRHI()
```

AST · строки 114–125

```
116 Вызывает check( IsInRenderingThread() )
118 Если ( IsValidRef(ShaderResource) )
120   Вызывает DEC_MEMORY_STAT_BY(STAT_SlateTextureGPUMemory, Width*Height*GPixelFormats[PixelFormat].BlockBytes)
123 Вызывает ShaderResource.SafeRelease()
```

<a id="sym-1352273"></a>

## FSlateTexture2DRHIRef::Resize

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 127 · function

```
void FSlateTexture2DRHIRef::Resize(uint32 InWidth,uint32 InHeight)
```

AST · строки 127–132

```
129 Записывает в Width значение InWidth
130 Записывает в Height значение InHeight
131 Вызывает UpdateRHI(FRHICommandListImmediate::Get())
```

<a id="sym-1352274"></a>

## FSlateTexture2DRHIRef::SetRHIRef

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 134 · function

```
void FSlateTexture2DRHIRef::SetRHIRef(FTextureRHIRef InRHIRef,uint32 InWidth,uint32 InHeight)
```

AST · строки 134–140

```
136 Вызывает check( IsInRenderingThread() )
137 Записывает в ShaderResource значение InRHIRef
138 Записывает в Width значение InWidth
139 Записывает в Height значение InHeight
```

<a id="sym-1352275"></a>

## FSlateTexture2DRHIRef::SetTextureData

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 142 · function

```
void FSlateTexture2DRHIRef::SetTextureData(FSlateTextureDataPtr NewTextureData)
```

AST · строки 142–153

```
144 Вызывает check( IsInRenderingThread() )
146 Записывает в Width значение NewTextureData->GetWidth()
147 Записывает в Height значение NewTextureData->GetHeight()
148 Записывает в TextureData значение NewTextureData
152 Вызывает check( NewTextureData->GetBytesPerPixel() == GPixelFormats[PixelFormat].BlockBytes )
```

<a id="sym-1352276"></a>

## FSlateTexture2DRHIRef::SetTextureData

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 155 · function

```
void FSlateTexture2DRHIRef::SetTextureData(FSlateTextureDataPtr NewTextureData,EPixelFormat InPixelFormat,ETextureCreateFlags InTexCreateFlags)
```

AST · строки 155–163

```
157 Вызывает check( IsInRenderingThread() )
159 Записывает в PixelFormat значение InPixelFormat
160 Записывает в TexCreateFlags значение InTexCreateFlags
162 Вызывает SetTextureData( NewTextureData )
```

<a id="sym-1352277"></a>

## FSlateTexture2DRHIRef::ClearTextureData

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 166 · function

```
void FSlateTexture2DRHIRef::ClearTextureData()
```

AST · строки 166–170

```
168 Вызывает check( IsInRenderingThread() )
169 Вызывает TextureData.Reset()
```

<a id="sym-1352278"></a>

## FSlateTexture2DRHIRef::ResizeTexture

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 172 · function

```
void FSlateTexture2DRHIRef::ResizeTexture(uint32 InWidth,uint32 InHeight)
```

AST · строки 172–191

```
174 Если (GetWidth() != InWidth || GetHeight() != InHeight)
176   Если (IsInRenderingThread())
178     Вызывает Resize(InWidth, InHeight)
180   Иначе
182     Объявляет — FIntPoint Dimensions(InWidth, InHeight);
183     Объявляет — FSlateTexture2DRHIRef* TextureRHIRef = this;
184     Вызывает ENQUEUE_RENDER_COMMAND(ResizeSlateTexture)( [TextureRHIRef, Dimensions](FRHICommandListImmediate& RHICmdList) { TextureRHIRef->Resize(Dimensions.X, Dimensions.Y); })
```

<a id="sym-1352279"></a>

## FSlateTexture2DRHIRef::ResizeTexture::__anon16d16a7d0102

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 186 · function

```
FSlateTexture2DRHIRef::ResizeTexture::__anon16d16a7d0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [TextureRHIRef, Dimensions]
187 Вызывает TextureRHIRef->Resize(Dimensions.X, Dimensions.Y)
```

<a id="sym-1352280"></a>

## FSlateTexture2DRHIRef::SetTextureData

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 193 · function

```
void FSlateTexture2DRHIRef::SetTextureData(FRHICommandListImmediate & RHICmdList,const TArray<uint8> & Bytes)
```

AST · строки 193–219

```
195 Объявляет — uint32 DstStride = 0;
196 Объявляет — uint8* DstData = (uint8*)RHICmdList.LockTexture2D(GetTypedResource(), 0, RLM_WriteOnly, DstStride, false);
198 Объявляет — const uint32 NumBlocksX = (Width + GPixelFormats[PixelFormat].BlockSizeX - 1) / GPixelFormats[PixelFormat].BlockSizeX;
199 Объявляет — const uint32 NumBlocksY = (Height + GPixelFormats[PixelFormat].BlockSizeY - 1) / GPixelFormats[PixelFormat].BlockSizeY;
200 Объявляет — const uint32 SrcStride = NumBlocksX * GPixelFormats[PixelFormat].BlockBytes;
201 Вызывает ensure(SrcStride * NumBlocksY == Bytes.Num())
203 Если (SrcStride == DstStride)
205   Вызывает FMemory::Memcpy(DstData, Bytes.GetData(), Bytes.Num())
207 Иначе
209   Объявляет — const uint8* SrcData = Bytes.GetData();
210   Цикл — for (uint32 Row = 0; Row < NumBlocksY; ++Row)
212     Вызывает FMemory::Memcpy(DstData, SrcData, SrcStride)
213     Обновляет DstData операцией += с DstStride
214     Обновляет SrcData операцией += с SrcStride
218 Вызывает RHICmdList.UnlockTexture2D(GetTypedResource(), 0, false)
```

<a id="sym-1352281"></a>

## FSlateTexture2DRHIRef::UpdateTexture

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 221 · function

```
void FSlateTexture2DRHIRef::UpdateTexture(const TArray<uint8> & Bytes)
```

AST · строки 221–236

```
223 Если (IsInRenderingThread())
225   Вызывает SetTextureData(FRHICommandListImmediate::Get(), Bytes)
227 Иначе
229   Объявляет — FSlateTexture2DRHIRef* TextureRHIRef = this;
230   Вызывает ENQUEUE_RENDER_COMMAND(UpdateSlateTexture)( [TextureRHIRef, Bytes](FRHICommandListImmediate& RHICmdList) { TextureRHIRef->SetTextureData(RHICmdList, Bytes); })
```

<a id="sym-1352282"></a>

## FSlateTexture2DRHIRef::UpdateTexture::__anon16d16a7d0202

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 232 · function

```
FSlateTexture2DRHIRef::UpdateTexture::__anon16d16a7d0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [TextureRHIRef, Bytes]
233 Вызывает TextureRHIRef->SetTextureData(RHICmdList, Bytes)
```

<a id="sym-1352283"></a>

## FSlateTexture2DRHIRef::UpdateTextureThreadSafe

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 238 · function

```
void FSlateTexture2DRHIRef::UpdateTextureThreadSafe(const TArray<uint8> & Bytes)
```

AST · строки 238–256

```
240 Если (IsInGameThread())
243   Объявляет — uint32 BytesPerPixel = GPixelFormats[PixelFormat].BlockBytes;
244   Вызывает check( Width*Height*BytesPerPixel == Bytes.Num() )
245   Объявляет — FSlateTextureData* BulkData = new FSlateTextureData( Width,Height,BytesPerPixel, Bytes );
248   Объявляет — FSlateTexture2DRHIRef* ThisTexture = this;
249   Вызывает ENQUEUE_RENDER_COMMAND(FSlateTexture2DRHIRef_UpdateTextureThreadSafe)( [ThisTexture, BulkData](FRHICommandListImmediate& RHICmdList) { ThisTexture->UpdateTexture( BulkData->GetRawBytes() ); delete BulkData; })
```

<a id="sym-1352284"></a>

## FSlateTexture2DRHIRef::UpdateTextureThreadSafe::__anon16d16a7d0302

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 251 · function

```
FSlateTexture2DRHIRef::UpdateTextureThreadSafe::__anon16d16a7d0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 251–254

```
250 Захват лямбды — [ThisTexture, BulkData]
252 Вызывает ThisTexture->UpdateTexture( BulkData->GetRawBytes() )
253 Операция — delete BulkData
```

<a id="sym-1352285"></a>

## FSlateTexture2DRHIRef::UpdateTextureThreadSafeRaw

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 258 · function

```
void FSlateTexture2DRHIRef::UpdateTextureThreadSafeRaw(uint32 InWidth,uint32 InHeight,const void * Buffer,const FIntRect & Dirty)
```

AST · строки 258–266

```
260 Если (IsInGameThread())
263   Объявляет — FSlateTextureData* BulkData = new FSlateTextureData( (uint8*)Buffer, InWidth, InHeight, 4 );
264   Вызывает UpdateTextureThreadSafeWithTextureData(BulkData)
```

<a id="sym-1352286"></a>

## FSlateTexture2DRHIRef::UpdateTextureThreadSafeWithTextureData

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 268 · function

```
void FSlateTexture2DRHIRef::UpdateTextureThreadSafeWithTextureData(FSlateTextureData * BulkData)
```

AST · строки 268–290

```
270 Вызывает check(IsInGameThread())
277 Вызывает check( BulkData->GetBytesPerPixel() == GPixelFormats[PixelFormat].BlockBytes )
279 Объявляет — FSlateTexture2DRHIRef* ThisTexture = this;
280 Вызывает ENQUEUE_RENDER_COMMAND(FSlateTexture2DRHIRef_UpdateTextureThreadSafeWithTextureData)( [ThisTexture, BulkData](FRHICommandListImmediate& RHICmdList) { if (ThisTexture->GetWidth() != BulkData->GetWidth() || ThisTexture->GetHeight() != BulkData->GetHeight()) { ThisTexture->Resize(BulkData->GetWidth(), BulkData->GetHeight()); } ThisTexture->UpdateTexture(BulkData->GetRawBytes()); delete BulkData; })
```

<a id="sym-1352287"></a>

## FSlateTexture2DRHIRef::UpdateTextureThreadSafeWithTextureData::__anon16d16a7d0402

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 282 · function

```
FSlateTexture2DRHIRef::UpdateTextureThreadSafeWithTextureData::__anon16d16a7d0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 282–289

```
281 Захват лямбды — [ThisTexture, BulkData]
283 Если (ThisTexture->GetWidth() != BulkData->GetWidth() || ThisTexture->GetHeight() != BulkData->GetHeight())
285   Вызывает ThisTexture->Resize(BulkData->GetWidth(), BulkData->GetHeight())
287 Вызывает ThisTexture->UpdateTexture(BulkData->GetRawBytes())
288 Операция — delete BulkData
```

<a id="sym-1352288"></a>

## FSlateRenderTargetRHI::SetRHIRef

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 292 · function

```
void FSlateRenderTargetRHI::SetRHIRef(FTextureRHIRef InRenderTargetTexture,uint32 InWidth,uint32 InHeight)
```

AST · строки 292–298

```
294 Вызывает check( IsInRenderingThread() )
295 Записывает в ShaderResource значение InRenderTargetTexture
296 Записывает в Width значение InWidth
297 Записывает в Height значение InHeight
```

<a id="sym-1352289"></a>

## FSlateTextureRenderTarget2DResource::FSlateTextureRenderTarget2DResource

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 304 · function

```
FSlateTextureRenderTarget2DResource::FSlateTextureRenderTarget2DResource(const FLinearColor & InClearColor,int32 InTargetSizeX,int32 InTargetSizeY,uint8 InFormat,ESamplerFilter InFilter,TextureAddress InAddressX,TextureAddress InAddressY,float InTargetGamma)
```

AST · строки 304–314

```
305 Инициализирует — : ClearColor(InClearColor) , TargetSizeX(InTargetSizeX) , TargetSizeY(InTargetSizeY) , Format(InFormat) , Filter(InFilter) , AddressX(InAddressX) , AddressY(InAddressY) , TargetGamma(InTargetGamma)
313 Пустое тело функции.
```

<a id="sym-1352290"></a>

## FSlateTextureRenderTarget2DResource::SetSize

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 316 · function

```
void FSlateTextureRenderTarget2DResource::SetSize(int32 InSizeX,int32 InSizeY)
```

AST · строки 316–325

```
318 Если (InSizeX != TargetSizeX || InSizeY != TargetSizeY)
320   Записывает в TargetSizeX значение InSizeX
321   Записывает в TargetSizeY значение InSizeY
323   Вызывает UpdateRHI(FRHICommandListImmediate::Get())
```

<a id="sym-1352291"></a>

## FSlateTextureRenderTarget2DResource::ClampSize

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 327 · function

```
void FSlateTextureRenderTarget2DResource::ClampSize(int32 MaxSizeX,int32 MaxSizeY)
```

AST · строки 327–339

```
330 Объявляет — int32 NewSizeX = FMath::Min<int32>(TargetSizeX,MaxSizeX);
331 Объявляет — int32 NewSizeY = FMath::Min<int32>(TargetSizeY,MaxSizeY);
332 Если (NewSizeX != TargetSizeX || NewSizeY != TargetSizeY)
334   Записывает в TargetSizeX значение NewSizeX
335   Записывает в TargetSizeY значение NewSizeY
337   Вызывает UpdateRHI(FRHICommandListImmediate::Get())
```

<a id="sym-1352292"></a>

## FSlateTextureRenderTarget2DResource::InitRHI

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 341 · function

```
void FSlateTextureRenderTarget2DResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 341–373

```
343 Вызывает SCOPED_LOADTIMER(FSlateTextureRenderTarget2DResource_InitDynamicRHI)
345 Вызывает check(IsInRenderingThread())
347 Если ( TargetSizeX > 0 && TargetSizeY > 0 )
349   Объявляет — const static FLazyName ClassName(TEXT("FSlateTextureRenderTarget2DResource"));
352   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FSlateTextureRenderTarget2DResource")) .SetExtent(TargetSizeX, TargetSizeY) .SetFormat((EPixelFormat)Format) .SetClearValue(FClearValueBinding(ClearColor)) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask) .SetClassName(ClassName);
361   Записывает в RenderTargetTextureRHI значение TextureRHI = RHICmdList.CreateTexture(Desc)
365 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer ( Filter, AddressX == TA_Wrap ? AM_Wrap : (AddressX == TA_Clamp ? AM_Clamp : AM_Mirror), AddressY == TA_Wrap ? AM_Wrap : (AddressY == TA_Clamp ? AM_Clamp : AM_Mirror), AM_Wrap );
372 Записывает в SamplerStateRHI значение GetOrCreateSamplerState( SamplerStateInitializer )
```

<a id="sym-1352293"></a>

## FSlateTextureRenderTarget2DResource::ReleaseRHI

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 375 · function

```
void FSlateTextureRenderTarget2DResource::ReleaseRHI()
```

AST · строки 375–386

```
377 Вызывает check(IsInRenderingThread())
380 Вызывает FTexture::ReleaseRHI()
382 Вызывает RenderTargetTextureRHI.SafeRelease()
385 Вызывает RemoveFromDeferredUpdateList()
```

<a id="sym-1352294"></a>

## FSlateTextureRenderTarget2DResource::UpdateDeferredResource

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 388 · function

```
void FSlateTextureRenderTarget2DResource::UpdateDeferredResource(FRHICommandListImmediate & RHICmdList,bool bClearRenderTarget)
```

AST · строки 388–399

```
390 Вызывает check(IsInRenderingThread())
393 Если (bClearRenderTarget)
395   Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV))
396   Вызывает ClearRenderTarget(RHICmdList, RenderTargetTextureRHI)
397   Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVGraphics))
```

<a id="sym-1352295"></a>

## FSlateTextureRenderTarget2DResource::GetSizeX

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 401 · function

```
uint32 FSlateTextureRenderTarget2DResource::GetSizeX() const
```

AST · строки 401–404

```
403 Возвращает TargetSizeX
```

<a id="sym-1352296"></a>

## FSlateTextureRenderTarget2DResource::GetSizeY

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 406 · function

```
uint32 FSlateTextureRenderTarget2DResource::GetSizeY() const
```

AST · строки 406–409

```
408 Возвращает TargetSizeY
```

<a id="sym-1352297"></a>

## FSlateTextureRenderTarget2DResource::GetSizeXY

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 411 · function

```
FIntPoint FSlateTextureRenderTarget2DResource::GetSizeXY() const
```

Возвращает результат FIntPoint с аргументами TargetSizeX, TargetSizeY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает FIntPoint(TargetSizeX, TargetSizeY)
```

<a id="sym-1352298"></a>

## FSlateTextureRenderTarget2DResource::GetDisplayGamma

Source/Runtime/Engine/Private/Slate/SlateTextures.cpp, строка 416 · function

```
float FSlateTextureRenderTarget2DResource::GetDisplayGamma() const
```

AST · строки 416–430

```
421 Если (TargetGamma > UE_KINDA_SMALL_NUMBER * 10.0f)
423   Возвращает TargetGamma
425 Если (Format == PF_FloatRGB || Format == PF_FloatRGBA )
427   Возвращает 1.0f
429 Возвращает FTextureRenderTargetResource::GetDisplayGamma()
```

<a id="sym-1352299"></a>

## FSoundAttenuationSettings::FSoundAttenuationSettings

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 15 · function

```
FSoundAttenuationSettings::FSoundAttenuationSettings()
```

AST · строки 15–91

```
16 Инициализирует — : bAttenuate(true) , bSpatialize(true) , bAttenuateWithLPF(false) , bEnableListenerFocus(false) , bEnableFocusInterpolation(false) , bEnableOcclusion(false) , bUseComplexCollisionForOcclusion(false) , bEnableReverbSend(true) , bEnablePriorityAttenuation(false) , bApplyNormalizationToStereoSounds(false) , bEnableLogFrequencyScaling(false) , bEnableSubmixSends(false) , bEnableSourceDataOverride(false) , bEnableSendToAudioLink(true) , SpatializationAlgorithm(ESoundSpatializationAlgorithm::SPATIALIZATION_Default) , AudioLinkSettingsOverride(nullptr) , BinauralRadius(0.0f) , AbsorptionMethod(EAirAbsorptionMethod::Linear) , OcclusionTraceChannel(ECC_Visibility) , ReverbSendMethod(EReverbSendMethod::Linear) , PriorityAttenuationMethod(EPriorityAttenuationMethod::Linear) #if WITH_EDITORONLY_DATA , DistanceType_DEPRECATED(SOUNDDISTANCE_Normal) , OmniRadius_DEPRECATED(0.0f) #endif , NonSpatializedRadiusStart(0.0f) , NonSpatializedRadiusEnd(0.0f) , NonSpatializedRadiusMode(ENonSpatializedRadiusSpeakerMapMode::OmniDirectional) , StereoSpread(200.0f) #if WITH_EDITORONLY_DATA , SpatializationPluginSettings_DEPRECATED(nullptr) , RadiusMin_DEPRECATED(400.f) , RadiusMax_DEPRECATED(4000.f) #endif , LPFRadiusMin(3000.f) , LPFRadiusMax(6000.f) , LPFFrequencyAtMin(20000.f) , LPFFrequencyAtMax(20000.f) , HPFFrequencyAtMin(0.0f) , HPFFrequencyAtMax(0.0f) , FocusAzimuth(30.0f) , NonFocusAzimuth(60.0f) , FocusDistanceScale(1.0f) , NonFocusDistanceScale(1.0f) , FocusPriorityScale(1.0f) , NonFocusPriorityScale(1.0f) , FocusVolumeAttenuation(1.0f) , NonFocusVolumeAttenuation(1.0f) , FocusAttackInterpSpeed(1.0f) , FocusReleaseInterpSpeed(1.0f) , OcclusionLowPassFilterFrequency(20000.f) , OcclusionVolumeAttenuation(1.0f) , OcclusionInterpolationTime(0.1f) #if WITH_EDITORONLY_DATA , OcclusionPluginSettings_DEPRECATED(nullptr) , ReverbPluginSettings_DEPRECATED(nullptr) #endif , ReverbWetLevelMin(0.3f) , ReverbWetLevelMax(0.95f) , ReverbDistanceMin(UE_REAL_TO_FLOAT(AttenuationShapeExtents.X)) , ReverbDistanceMax(UE_REAL_TO_FLOAT(AttenuationShapeExtents.X) + FalloffDistance) , ManualReverbSendLevel(0.0f) , PriorityAttenuationMin(1.0f) , PriorityAttenuationMax(1.0f) , PriorityAttenuationDistanceMin(UE_REAL_TO_FLOAT(AttenuationShapeExtents.X)) , PriorityAttenuationDistanceMax(UE_REAL_TO_FLOAT(AttenuationShapeExtents.X) + FalloffDistance) , ManualPriorityAttenuation(1.0f)
84 Ветка препроцессора — #if WITH_EDITOR
85   Если (const USoundAttenuationEditorSettings* SoundAttenuationEditorSettings = GetDefault<USoundAttenuationEditorSettings>())
87     Записывает в bEnableReverbSend значение SoundAttenuationEditorSettings->bEnableReverbSend
88     Записывает в bEnableSendToAudioLink значение SoundAttenuationEditorSettings->bEnableSendToAudioLink
```

<a id="sym-1352300"></a>

## FSoundAttenuationSettings::~FSoundAttenuationSettings

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 93 · prototype

```
FSoundAttenuationSettings::~FSoundAttenuationSettings()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1352301"></a>

## FSoundAttenuationSettings::FSoundAttenuationSettings

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 95 · prototype

```
FSoundAttenuationSettings::FSoundAttenuationSettings(const FSoundAttenuationSettings &)
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1352302"></a>

## FSoundAttenuationSettings::PostSerialize

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 98 · function

```
void FSoundAttenuationSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 98–153

```
100 Если (Ar.UEVer() < VER_UE4_ATTENUATION_SHAPES)
102   Записывает в FalloffDistance значение RadiusMax_DEPRECATED - RadiusMin_DEPRECATED
103   Объявляет — const float MaxDistance = FAudioDevice::GetMaxWorldDistance();
104   Выбор ветви — switch(DistanceType_DEPRECATED)
106     Ветка SOUNDDISTANCE_Normal
107       Записывает в AttenuationShape значение EAttenuationShape::Sphere
108       Записывает в AttenuationShapeExtents значение FVector(RadiusMin_DEPRECATED, 0.f, 0.f)
109       Выходит из ближайшего цикла или switch — break;
111     Ветка SOUNDDISTANCE_InfiniteXYPlane
112       Записывает в AttenuationShape значение EAttenuationShape::Box
113       Записывает в AttenuationShapeExtents значение FVector(MaxDistance, MaxDistance, RadiusMin_DEPRECATED)
114       Выходит из ближайшего цикла или switch — break;
116     Ветка SOUNDDISTANCE_InfiniteXZPlane
117       Записывает в AttenuationShape значение EAttenuationShape::Box
118       Записывает в AttenuationShapeExtents значение FVector(MaxDistance, RadiusMin_DEPRECATED, MaxDistance)
119       Выходит из ближайшего цикла или switch — break;
121     Ветка SOUNDDISTANCE_InfiniteYZPlane
122       Записывает в AttenuationShape значение EAttenuationShape::Box
123       Записывает в AttenuationShapeExtents значение FVector(RadiusMin_DEPRECATED, MaxDistance, MaxDistance)
124       Выходит из ближайшего цикла или switch — break;
128 Если (Ar.IsLoading() && Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::AllowMultipleAudioPluginSettings)
130   Если (SpatializationPluginSettings_DEPRECATED)
132     Вызывает PluginSettings.SpatializationPluginSettingsArray.Add(SpatializationPluginSettings_DEPRECATED)
135   Если (OcclusionPluginSettings_DEPRECATED)
137     Вызывает PluginSettings.OcclusionPluginSettingsArray.Add(OcclusionPluginSettings_DEPRECATED)
140   Если (ReverbPluginSettings_DEPRECATED)
142     Вызывает PluginSettings.ReverbPluginSettingsArray.Add(ReverbPluginSettings_DEPRECATED)
146 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AudioAttenuationNonSpatializedRadiusBlend)
148   Если (OmniRadius_DEPRECATED)
150     Записывает в NonSpatializedRadiusStart значение OmniRadius_DEPRECATED
```

<a id="sym-1352303"></a>

## FSoundAttenuationSettings::GetFocusPriorityScale

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 156 · function

```
float FSoundAttenuationSettings::GetFocusPriorityScale(const struct FGlobalFocusSettings & FocusSettings,float FocusFactor) const
```

AST · строки 156–162

```
158 Объявляет — float Focus = FocusSettings.FocusPriorityScale * FocusPriorityScale;
159 Объявляет — float NonFocus = FocusSettings.NonFocusPriorityScale * NonFocusPriorityScale;
160 Объявляет — float Result = FMath::Lerp(Focus, NonFocus, FocusFactor);
161 Возвращает FMath::Max(0.0f, Result)
```

<a id="sym-1352304"></a>

## FSoundAttenuationSettings::GetFocusAttenuation

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 164 · function

```
float FSoundAttenuationSettings::GetFocusAttenuation(const struct FGlobalFocusSettings & FocusSettings,float FocusFactor) const
```

AST · строки 164–170

```
166 Объявляет — float Focus = FocusSettings.FocusVolumeScale * FocusVolumeAttenuation;
167 Объявляет — float NonFocus = FocusSettings.NonFocusVolumeScale * NonFocusVolumeAttenuation;
168 Объявляет — float Result = FMath::Lerp(Focus, NonFocus, FocusFactor);
169 Возвращает FMath::Max(0.0f, Result)
```

<a id="sym-1352305"></a>

## FSoundAttenuationSettings::GetFocusDistanceScale

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 172 · function

```
float FSoundAttenuationSettings::GetFocusDistanceScale(const struct FGlobalFocusSettings & FocusSettings,float FocusFactor) const
```

AST · строки 172–178

```
174 Объявляет — float Focus = FocusSettings.FocusDistanceScale * FocusDistanceScale;
175 Объявляет — float NonFocus = FocusSettings.NonFocusDistanceScale * NonFocusDistanceScale;
176 Объявляет — float Result = FMath::Lerp(Focus, NonFocus, FocusFactor);
177 Возвращает FMath::Max(0.0f, Result)
```

<a id="sym-1352306"></a>

## FSoundAttenuationSettings::operator ==

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 180 · function

```
bool FSoundAttenuationSettings::operator ==(const FSoundAttenuationSettings & Other) const
```

AST · строки 180–228

```
182 Возвращает ( bAttenuate == Other.bAttenuate && bSpatialize == Other.bSpatialize && dBAttenuationAtMax == Other.dBAttenuationAtMax && FalloffMode == Other.FalloffMode && NonSpatializedRadiusStart == Other.NonSpatializedRadiusStart && NonSpatializedRadiusEnd == Other.NonSpatializedRadiusEnd && NonSpatializedRadiusMode == Other.NonSpatializedRadiusMode && bApplyNormalizationToStereoSounds == Other.bApplyNormalizationToStereoSounds && StereoSpread == Other.StereoSpread && DistanceAlgorithm == Other.DistanceAlgorithm && AttenuationShape == Other.AttenuationShape && bAttenuateWithLPF == Other.bAttenuateWithLPF && LPFRadiusMin == Other.LPFRadiusMin && LPFRadiusMax == Other.LPFRadiusMax && FalloffDistance == Other.FalloffDistance && AttenuationShapeExtents == Other.AttenuationShapeExtents && SpatializationAlgorithm == Other.SpatializationAlgorithm && PluginSettings.SpatializationPluginSettingsArray == Other.PluginSettings.SpatializationPluginSettingsArray && LPFFrequencyAtMax == Other.LPFFrequencyAtMax && LPFFrequencyAtMin == Other.LPFFrequencyAtMin && HPFFrequencyAtMax == Other.HPFFrequencyAtMax && HPFFrequencyAtMin == Other.HPFFrequencyAtMin && bEnableLogFrequencyScaling == Other.bEnableLogFrequencyScaling && bEnableSubmixSends == Other.bEnableSubmixSends && bEnableListenerFocus == Other.bEnableListenerFocus && bEnableSendToAudioLink == Other.bEnableSendToAudioLink && FocusAzimuth == Other.FocusAzimuth && NonFocusAzimuth == Other.NonFocusAzimuth && FocusDistanceScale == Other.FocusDistanceScale && FocusPriorityScale == Other.FocusPriorityScale && NonFocusPriorityScale == Other.NonFocusPriorityScale && FocusVolumeAttenuation == Other.FocusVolumeAttenuation && NonFocusVolumeAttenuation == Other.NonFocusVolumeAttenuation && OcclusionTraceChannel == Other.OcclusionTraceChannel && OcclusionLowPassFilterFrequency == Other.OcclusionLowPassFilterFrequency && OcclusionVolumeAttenuation == Other.OcclusionVolumeAttenuation && OcclusionInterpolationTime == Other.OcclusionInterpolationTime && PluginSettings.OcclusionPluginSettingsArray == Other.PluginSettings.OcclusionPluginSettingsArray && bEnableReverbSend == Other.bEnableReverbSend && PluginSettings.ReverbPluginSettingsArray == Other.PluginSettings.ReverbPluginSettingsArray && PluginSettings.SourceDataOverridePluginSettingsArray == Other.PluginSettings.SourceDataOverridePluginSettingsArray && AudioLinkSettingsOverride == Other.AudioLinkSettingsOverride && ReverbWetLevelMin == Other.ReverbWetLevelMin && ReverbWetLevelMax == Other.ReverbWetLevelMax && ReverbDistanceMin == Other.ReverbDistanceMin && ReverbDistanceMax == Other.ReverbDistanceMax)
```

<a id="sym-1352307"></a>

## FSoundAttenuationSettings::CollectAttenuationShapesForVisualization

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 230 · function

```
void FSoundAttenuationSettings::CollectAttenuationShapesForVisualization(TMultiMap<EAttenuationShape::Type,AttenuationShapeDetails> & ShapeDetailsMap) const
```

AST · строки 230–236

```
232 Если (bAttenuate)
234   Вызывает FBaseAttenuationSettings::CollectAttenuationShapesForVisualization(ShapeDetailsMap)
```

<a id="sym-1352308"></a>

## FSoundAttenuationSettings::AddStructReferencedObjects

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 237 · function

```
void FSoundAttenuationSettings::AddStructReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddStableReference с аргументами &AudioLinkSettingsOverride. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает Collector.AddStableReference(&AudioLinkSettingsOverride)
```

<a id="sym-1352309"></a>

## FSoundAttenuationPluginSettings::AddStructReferencedObjects

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 242 · function

```
void FSoundAttenuationPluginSettings::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 242–248

```
244 Вызывает Collector.AddStableReferenceArray(&SpatializationPluginSettingsArray)
245 Вызывает Collector.AddStableReferenceArray(&OcclusionPluginSettingsArray)
246 Вызывает Collector.AddStableReferenceArray(&ReverbPluginSettingsArray)
247 Вызывает Collector.AddStableReferenceArray(&SourceDataOverridePluginSettingsArray)
```

<a id="sym-1352310"></a>

## USoundAttenuation::USoundAttenuation

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 250 · function

```
USoundAttenuation::USoundAttenuation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 250–253

```
251 Инициализирует — : Super(ObjectInitializer)
252 Пустое тело функции.
```

<a id="sym-1352311"></a>

## FAttenuationSubmixSendSettings::FAttenuationSubmixSendSettings

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 255 · function

```
FAttenuationSubmixSendSettings::FAttenuationSubmixSendSettings()
```

AST · строки 255–264

```
258 Записывает в MinSendLevel значение 0.0f
259 Записывает в MaxSendLevel значение 1.0f
260 Записывает в MinSendDistance значение 400.0f
261 Записывает в MaxSendDistance значение 6000.0f
262 Записывает в SendLevel значение 0.2f
263 Записывает в SendLevelControlMethod значение ESendLevelControlMethod::Linear
```

<a id="sym-1352312"></a>

## Audio::AttenuationInterface::GetInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 279 · function

```
Audio::FParameterInterfacePtr Audio::AttenuationInterface::GetInterface()
```

AST · строки 279–308

```
281 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(AttenuationInterface::Name, { 1, 0 }) { Inputs = { { FText(), NSLOCTEXT("AudioGeneratorInterface_Attenuation", "DistanceDescription", "Distance between listener and sound locations in Unreal Units."), FName(), { Inputs::Distance, 0.0f } } }; #if WITH_EDITOR Description = LOCTEXT("UE.Attenuation.Description", "Provides the distance between listener and sound locations in Unreal Units."); #endif } }
301 Объявляет — static FParameterInterfacePtr InterfacePtr;
302 Если (!InterfacePtr.IsValid())
304   Записывает в InterfacePtr значение MakeShared<FInterface>()
307 Возвращает InterfacePtr
```

<a id="sym-1352313"></a>

## Audio::AttenuationInterface::GetInterface::FInterface::FInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 283 · function

```
Audio::AttenuationInterface::GetInterface::FInterface::FInterface()
```

AST · строки 283–298

```
284 Инициализирует — : FParameterInterface(AttenuationInterface::Name, { 1, 0 })
286 Записывает в Inputs значение { { FText(), NSLOCTEXT("AudioGeneratorInterface_Attenuation", "DistanceDescription", "Distance between listener and sound locations in Unreal Units."), FName(), { Inputs::Distance, 0.0f } } }
295 Ветка препроцессора — #if WITH_EDITOR
296   Записывает в Description значение LOCTEXT("UE.Attenuation.Description", "Provides the distance between listener and sound locations in Unreal Units.")
```

<a id="sym-1352314"></a>

## Audio::SpatializationInterface::GetInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 323 · function

```
Audio::FParameterInterfacePtr Audio::SpatializationInterface::GetInterface()
```

AST · строки 323–360

```
325 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(SpatializationInterface::Name, { 1, 0 }) { Inputs = { { FText(), NSLOCTEXT("Spatialization", "AzimuthDescription", "[-180, 180] Horizontal angle between listener forward and sound location in degrees."), FName(), { Inputs::Azimuth, 0.0f } }, { FText(), NSLOCTEXT("Spatialization", "ElevationDescription", "[-90, 90] Vertical angle between listener forward and sound location in degrees."), FName(), { Inputs::Elevation, 0.0f } } }; #if WITH_EDITOR Description = LOCTEXT("UE.Spatialization.Description", "From the perspective of the listener, the horizontal angle (azimuth) and vertical angle (elevation) to the sound.\n" "Useful for focus-based mixing, like that of the Focus feature of Attenuation Settings."); #endif } }
353 Объявляет — static FParameterInterfacePtr InterfacePtr;
354 Если (!InterfacePtr.IsValid())
356   Записывает в InterfacePtr значение MakeShared<FInterface>()
359 Возвращает InterfacePtr
```

<a id="sym-1352315"></a>

## Audio::SpatializationInterface::GetInterface::FInterface::FInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 327 · function

```
Audio::SpatializationInterface::GetInterface::FInterface::FInterface()
```

AST · строки 327–350

```
328 Инициализирует — : FParameterInterface(SpatializationInterface::Name, { 1, 0 })
330 Записывает в Inputs значение { { FText(), NSLOCTEXT("Spatialization", "AzimuthDescription", "[-180, 180] Horizontal angle between listener forward and sound location in degrees."), FName(), { Inputs::Azimuth, 0.0f } }, { FText(), NSLOCTEXT("Spatialization", "ElevationDescription", "[-90, 90] Vertical angle between listener forward and sound location in degrees."), FName(), { Inputs::Elevation, 0.0f } } }
345 Ветка препроцессора — #if WITH_EDITOR
346   Записывает в Description значение LOCTEXT("UE.Spatialization.Description", "From the perspective of the listener, the horizontal angle (azimuth) and vertical angle (elevation) to the sound.\n" "Useful for focus-based mixing, like that of the Focus feature of Attenuation Settings.")
```

<a id="sym-1352316"></a>

## Audio::SourceOrientationInterface::GetInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 375 · function

```
Audio::FParameterInterfacePtr Audio::SourceOrientationInterface::GetInterface()
```

AST · строки 375–412

```
377 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(SourceOrientationInterface::Name, { 1, 0 }) { Inputs = { { FText(), NSLOCTEXT("SourceOrientation", "AzimuthDescription", "[-180, 180] Horizontal angle between sound forward and listener location in degrees."), FName(), { Inputs::Azimuth, 0.0f } }, { FText(), NSLOCTEXT("SourceOrientation", "ElevationDescription", "[-90, 90] Vertical angle between sound forward and listener location in degrees."), FName(), { Inputs::Elevation, 0.0f } } }; #if WITH_EDITOR Description = LOCTEXT("UE.Source.Orientation.Description", "From the perspective of the sound, provides the horizontal angle (azimuth) and vertical angle (elevation) to the listener.\n" "Useful for directional sources like a megaphone or speaker, where the sound is louder pointed at you and quieter pointed away."); #endif } }
405 Объявляет — static FParameterInterfacePtr InterfacePtr;
406 Если (!InterfacePtr.IsValid())
408   Записывает в InterfacePtr значение MakeShared<FInterface>()
411 Возвращает InterfacePtr
```

<a id="sym-1352317"></a>

## Audio::SourceOrientationInterface::GetInterface::FInterface::FInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 379 · function

```
Audio::SourceOrientationInterface::GetInterface::FInterface::FInterface()
```

AST · строки 379–402

```
380 Инициализирует — : FParameterInterface(SourceOrientationInterface::Name, { 1, 0 })
382 Записывает в Inputs значение { { FText(), NSLOCTEXT("SourceOrientation", "AzimuthDescription", "[-180, 180] Horizontal angle between sound forward and listener location in degrees."), FName(), { Inputs::Azimuth, 0.0f } }, { FText(), NSLOCTEXT("SourceOrientation", "ElevationDescription", "[-90, 90] Vertical angle between sound forward and listener location in degrees."), FName(), { Inputs::Elevation, 0.0f } } }
397 Ветка препроцессора — #if WITH_EDITOR
398   Записывает в Description значение LOCTEXT("UE.Source.Orientation.Description", "From the perspective of the sound, provides the horizontal angle (azimuth) and vertical angle (elevation) to the listener.\n" "Useful for directional sources like a megaphone or speaker, where the sound is louder pointed at you and quieter pointed away.")
```

<a id="sym-1352318"></a>

## Audio::ListenerOrientationInterface::GetInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 427 · function

```
Audio::FParameterInterfacePtr Audio::ListenerOrientationInterface::GetInterface()
```

AST · строки 427–464

```
429 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(ListenerOrientationInterface::Name, { 1, 0 }) { Inputs = { { FText(), NSLOCTEXT("ListenerOrientation", "AzimuthDescription", "[-180, 180] Horizontal viewing angle of the current listener in world, in degrees."), FName(), { Inputs::Azimuth, 0.0f } }, { FText(), NSLOCTEXT("ListenerOrientation", "ElevationDescription", "[-90, 90] Vertical viewing angle of the current listener in world, in degrees."), FName(), { Inputs::Elevation, 0.0f } } }; #if WITH_EDITOR Description = LOCTEXT("UE.Listener.Orientation.Description", "Relative to the world, provides the listener orientation, as horizontal angle (azimuth) and vertical angle (elevation).\n" "Useful for world-locked quad beds for example."); #endif } }
457 Объявляет — static FParameterInterfacePtr InterfacePtr;
458 Если (!InterfacePtr.IsValid())
460   Записывает в InterfacePtr значение MakeShared<FInterface>()
463 Возвращает InterfacePtr
```

<a id="sym-1352319"></a>

## Audio::ListenerOrientationInterface::GetInterface::FInterface::FInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 431 · function

```
Audio::ListenerOrientationInterface::GetInterface::FInterface::FInterface()
```

AST · строки 431–454

```
432 Инициализирует — : FParameterInterface(ListenerOrientationInterface::Name, { 1, 0 })
434 Записывает в Inputs значение { { FText(), NSLOCTEXT("ListenerOrientation", "AzimuthDescription", "[-180, 180] Horizontal viewing angle of the current listener in world, in degrees."), FName(), { Inputs::Azimuth, 0.0f } }, { FText(), NSLOCTEXT("ListenerOrientation", "ElevationDescription", "[-90, 90] Vertical viewing angle of the current listener in world, in degrees."), FName(), { Inputs::Elevation, 0.0f } } }
449 Ветка препроцессора — #if WITH_EDITOR
450   Записывает в Description значение LOCTEXT("UE.Listener.Orientation.Description", "Relative to the world, provides the listener orientation, as horizontal angle (azimuth) and vertical angle (elevation).\n" "Useful for world-locked quad beds for example.")
```

<a id="sym-1352320"></a>

## Audio::SourceLocationInterface::GetInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 480 · function

```
Audio::FParameterInterfacePtr Audio::SourceLocationInterface::GetInterface()
```

AST · строки 480–522

```
482 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(SourceLocationInterface::Name, { 1, 0 }) { Inputs = { { FText(), NSLOCTEXT("SourceLocation", "XDescription", "X-axis of Source's World Location."), FName(), { Inputs::X, 0.0f } }, { FText(), NSLOCTEXT("SourceLocation", "YDescription", "Y-axis of Source's World Location."), FName(), { Inputs::Y, 0.0f } }, { FText(), NSLOCTEXT("SourceLocation", "ZDescription", "Z-axis of Source's World Location."), FName(), { Inputs::Z, 0.0f } } }; #if WITH_EDITOR Description = LOCTEXT("UE.Source.Location.Description", "Provides information on the world location of the Source."); #endif } }
515 Объявляет — static FParameterInterfacePtr InterfacePtr;
516 Если (!InterfacePtr.IsValid())
518   Записывает в InterfacePtr значение MakeShared<FInterface>()
521 Возвращает InterfacePtr
```

<a id="sym-1352321"></a>

## Audio::SourceLocationInterface::GetInterface::FInterface::FInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 484 · function

```
Audio::SourceLocationInterface::GetInterface::FInterface::FInterface()
```

AST · строки 484–512

```
485 Инициализирует — : FParameterInterface(SourceLocationInterface::Name, { 1, 0 })
487 Записывает в Inputs значение { { FText(), NSLOCTEXT("SourceLocation", "XDescription", "X-axis of Source's World Location."), FName(), { Inputs::X, 0.0f } }, { FText(), NSLOCTEXT("SourceLocation", "YDescription", "Y-axis of Source's World Location."), FName(), { Inputs::Y, 0.0f } }, { FText(), NSLOCTEXT("SourceLocation", "ZDescription", "Z-axis of Source's World Location."), FName(), { Inputs::Z, 0.0f } } }
508 Ветка препроцессора — #if WITH_EDITOR
509   Записывает в Description значение LOCTEXT("UE.Source.Location.Description", "Provides information on the world location of the Source.")
```

<a id="sym-1352322"></a>

## Audio::ListenerLocationInterface::GetInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 538 · function

```
Audio::FParameterInterfacePtr Audio::ListenerLocationInterface::GetInterface()
```

AST · строки 538–580

```
540 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(ListenerLocationInterface::Name, { 1, 0 }) { Inputs = { { FText(), NSLOCTEXT("ListenerLocation", "XDescription", "X-axis of Listener's World Location."), FName(), { Inputs::X, 0.0f } }, { FText(), NSLOCTEXT("ListenerLocation", "YDescription", "Y-axis of Listener's World Location."), FName(), { Inputs::Y, 0.0f } }, { FText(), NSLOCTEXT("ListenerLocation", "ZDescription", "Z-axis of Listener's World Location."), FName(), { Inputs::Z, 0.0f } } }; #if WITH_EDITOR Description = LOCTEXT("UE.Listener.Location.Description", "Provides information on the world location of the Listener."); #endif } }
573 Объявляет — static FParameterInterfacePtr InterfacePtr;
574 Если (!InterfacePtr.IsValid())
576   Записывает в InterfacePtr значение MakeShared<FInterface>()
579 Возвращает InterfacePtr
```

<a id="sym-1352323"></a>

## Audio::ListenerLocationInterface::GetInterface::FInterface::FInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 542 · function

```
Audio::ListenerLocationInterface::GetInterface::FInterface::FInterface()
```

AST · строки 542–570

```
543 Инициализирует — : FParameterInterface(ListenerLocationInterface::Name, { 1, 0 })
545 Записывает в Inputs значение { { FText(), NSLOCTEXT("ListenerLocation", "XDescription", "X-axis of Listener's World Location."), FName(), { Inputs::X, 0.0f } }, { FText(), NSLOCTEXT("ListenerLocation", "YDescription", "Y-axis of Listener's World Location."), FName(), { Inputs::Y, 0.0f } }, { FText(), NSLOCTEXT("ListenerLocation", "ZDescription", "Z-axis of Listener's World Location."), FName(), { Inputs::Z, 0.0f } } }
566 Ветка препроцессора — #if WITH_EDITOR
567   Записывает в Description значение LOCTEXT("UE.Listener.Location.Description", "Provides information on the world location of the Listener.")
```

<a id="sym-1352324"></a>

## Audio::SourceOcclusionInterface::GetInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 594 · function

```
Audio::FParameterInterfacePtr Audio::SourceOcclusionInterface::GetInterface()
```

AST · строки 594–624

```
596 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(SourceOcclusionInterface::Name, { 1, 0 }) { Inputs = { { FText(), NSLOCTEXT("IsOccluded", "IsOccludedDescription", "Whether or not this sound is occluded (configure via AttenuationSettings)."), FName(), { Inputs::IsOccluded, false } } }; #if WITH_EDITOR Description = LOCTEXT("UE.Source.Occlusion.Description", "Provides information around Occlusion as configured by this source's Attenuation Settings."); #endif } }
617 Объявляет — static FParameterInterfacePtr InterfacePtr;
618 Если (!InterfacePtr.IsValid())
620   Записывает в InterfacePtr значение MakeShared<FInterface>()
623 Возвращает InterfacePtr
```

<a id="sym-1352325"></a>

## Audio::SourceOcclusionInterface::GetInterface::FInterface::FInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 598 · function

```
Audio::SourceOcclusionInterface::GetInterface::FInterface::FInterface()
```

AST · строки 598–614

```
599 Инициализирует — : FParameterInterface(SourceOcclusionInterface::Name, { 1, 0 })
601 Записывает в Inputs значение { { FText(), NSLOCTEXT("IsOccluded", "IsOccludedDescription", "Whether or not this sound is occluded (configure via AttenuationSettings)."), FName(), { Inputs::IsOccluded, false } } }
610 Ветка препроцессора — #if WITH_EDITOR
611   Записывает в Description значение LOCTEXT("UE.Source.Occlusion.Description", "Provides information around Occlusion as configured by this source's Attenuation Settings.")
```

<a id="sym-1352326"></a>

## Audio::WorldTimeInterface::GetInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 640 · function

```
Audio::FParameterInterfacePtr Audio::WorldTimeInterface::GetInterface()
```

AST · строки 640–682

```
642 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(WorldTimeInterface::Name, { 1, 0 }) { Inputs = { { FText(), NSLOCTEXT("WorldTime", "WorldTimeWhenPlayedDescription", "[0, X] World time (in seconds) the moment this sound was played."), FName(), { Inputs::WorldTimeWhenPlayed, 0.0f } }, { FText(), NSLOCTEXT("WorldTime", "CurrentWorldTimeDescription", "[0, X] The current value of GameTimeSeconds from the World this sound belongs to."), FName(), { Inputs::CurrentWorldTime, 0.0f } }, { FText(), NSLOCTEXT("WorldTime", "ElapsedWorldTimeDescription", "[0, X] How long (in seconds) this asset has been playing for."), FName(), { Inputs::ElapsedWorldTime, 0.0f } } }; #if WITH_EDITOR Description = LOCTEXT("UE.World.Time.Description", "Provides information related to the game various time measurements, like how long since this asset was last played or the elapsed time of the World this sound belongs to."); #endif } }
675 Объявляет — static FParameterInterfacePtr InterfacePtr;
676 Если (!InterfacePtr.IsValid())
678   Записывает в InterfacePtr значение MakeShared<FInterface>()
681 Возвращает InterfacePtr
```

<a id="sym-1352327"></a>

## Audio::WorldTimeInterface::GetInterface::FInterface::FInterface

Source/Runtime/Engine/Private/SoundAttenuation.cpp, строка 644 · function

```
Audio::WorldTimeInterface::GetInterface::FInterface::FInterface()
```

AST · строки 644–672

```
645 Инициализирует — : FParameterInterface(WorldTimeInterface::Name, { 1, 0 })
647 Записывает в Inputs значение { { FText(), NSLOCTEXT("WorldTime", "WorldTimeWhenPlayedDescription", "[0, X] World time (in seconds) the moment this sound was played."), FName(), { Inputs::WorldTimeWhenPlayed, 0.0f } }, { FText(), NSLOCTEXT("WorldTime", "CurrentWorldTimeDescription", "[0, X] The current value of GameTimeSeconds from the World this sound belongs to."), FName(), { Inputs::CurrentWorldTime, 0.0f } }, { FText(), NSLOCTEXT("WorldTime", "ElapsedWorldTimeDescription", "[0, X] How long (in seconds) this asset has been playing for."), FName(), { Inputs::ElapsedWorldTime, 0.0f } } }
668 Ветка препроцессора — #if WITH_EDITOR
669   Записывает в Description значение LOCTEXT("UE.World.Time.Description", "Provides information related to the game various time measurements, like how long since this asset was last played or the elapsed time of the World this sound belongs to.")
```

<a id="sym-1352328"></a>

## USoundBase::USoundBase

Source/Runtime/Engine/Private/SoundBase.cpp, строка 13 · function

```
USoundBase::USoundBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–27

```
14 Инициализирует — : Super(ObjectInitializer) , VirtualizationMode(EVirtualizationMode::Restart) , Duration(-1.0f) , Priority(1.0f)
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в MaxConcurrentPlayCount_DEPRECATED значение 16
24 Записывает в bEnableBusSends значение true
25 Записывает в bEnableBaseSubmix значение true
26 Записывает в bEnableSubmixSends значение true
```

<a id="sym-1352329"></a>

## USoundBase::IsPlayable

Source/Runtime/Engine/Private/SoundBase.cpp, строка 29 · function

```
bool USoundBase::IsPlayable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-1352330"></a>

## USoundBase::SupportsSubtitles

Source/Runtime/Engine/Private/SoundBase.cpp, строка 34 · function

```
bool USoundBase::SupportsSubtitles() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-1352331"></a>

## USoundBase::HasAttenuationNode

Source/Runtime/Engine/Private/SoundBase.cpp, строка 39 · function

```
bool USoundBase::HasAttenuationNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–42

```
41 Возвращает false
```

<a id="sym-1352332"></a>

## USoundBase::GetAttenuationSettingsToApply

Source/Runtime/Engine/Private/SoundBase.cpp, строка 44 · function

```
const FSoundAttenuationSettings * USoundBase::GetAttenuationSettingsToApply() const
```

AST · строки 44–51

```
46 Если (AttenuationSettings)
48   Возвращает &AttenuationSettings->Attenuation
50 Возвращает nullptr
```

<a id="sym-1352333"></a>

## USoundBase::GetMaxDistance

Source/Runtime/Engine/Private/SoundBase.cpp, строка 53 · function

```
float USoundBase::GetMaxDistance() const
```

AST · строки 53–65

```
55 Если (AttenuationSettings)
57   Объявляет — FSoundAttenuationSettings& Settings = AttenuationSettings->Attenuation;
58   Если (Settings.bAttenuate)
60     Возвращает Settings.GetMaxDimension()
64 Возвращает FAudioDevice::GetMaxWorldDistance()
```

<a id="sym-1352334"></a>

## USoundBase::GetDuration

Source/Runtime/Engine/Private/SoundBase.cpp, строка 67 · function

```
float USoundBase::GetDuration() const
```

AST · строки 67–70

```
69 Возвращает Duration
```

<a id="sym-1352335"></a>

## USoundBase::HasDelayNode

Source/Runtime/Engine/Private/SoundBase.cpp, строка 72 · function

```
bool USoundBase::HasDelayNode() const
```

AST · строки 72–75

```
74 Возвращает bHasDelayNode
```

<a id="sym-1352336"></a>

## USoundBase::HasConcatenatorNode

Source/Runtime/Engine/Private/SoundBase.cpp, строка 77 · function

```
bool USoundBase::HasConcatenatorNode() const
```

AST · строки 77–80

```
79 Возвращает bHasConcatenatorNode
```

<a id="sym-1352337"></a>

## USoundBase::IsPlayWhenSilent

Source/Runtime/Engine/Private/SoundBase.cpp, строка 82 · function

```
bool USoundBase::IsPlayWhenSilent() const
```

Результат определяет оператор == для левого операнда VirtualizationMode и правого операнда EVirtualizationMode::PlayWhenSilent.

AST · строки 82–85

```
84 Возвращает VirtualizationMode == EVirtualizationMode::PlayWhenSilent
```

<a id="sym-1352338"></a>

## USoundBase::GetVolumeMultiplier

Source/Runtime/Engine/Private/SoundBase.cpp, строка 87 · function

```
float USoundBase::GetVolumeMultiplier()
```

AST · строки 87–90

```
89 Возвращает 1.f
```

<a id="sym-1352339"></a>

## USoundBase::GetPitchMultiplier

Source/Runtime/Engine/Private/SoundBase.cpp, строка 92 · function

```
float USoundBase::GetPitchMultiplier()
```

AST · строки 92–95

```
94 Возвращает 1.f
```

<a id="sym-1352340"></a>

## USoundBase::IsOneShot

Source/Runtime/Engine/Private/SoundBase.cpp, строка 97 · function

```
bool USoundBase::IsOneShot() const
```

AST · строки 97–100

```
99 Возвращает !IsLooping()
```

<a id="sym-1352341"></a>

## USoundBase::IsLooping

Source/Runtime/Engine/Private/SoundBase.cpp, строка 102 · function

```
bool USoundBase::IsLooping() const
```

AST · строки 102–105

```
104 Возвращает (GetDuration() >= INDEFINITELY_LOOPING_DURATION)
```

<a id="sym-1352342"></a>

## USoundBase::ShouldApplyInteriorVolumes

Source/Runtime/Engine/Private/SoundBase.cpp, строка 107 · function

```
bool USoundBase::ShouldApplyInteriorVolumes()
```

AST · строки 107–111

```
109 Объявляет — USoundClass* SoundClass = GetSoundClass();
110 Возвращает SoundClass && SoundClass->Properties.bApplyAmbientVolumes
```

<a id="sym-1352343"></a>

## USoundBase::GetSoundClass

Source/Runtime/Engine/Private/SoundBase.cpp, строка 113 · function

```
USoundClass * USoundBase::GetSoundClass() const
```

AST · строки 113–130

```
115 Если (SoundClassObject)
117   Возвращает SoundClassObject
120 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
121 Если (ensure(AudioSettings))
123   Если (USoundClass* DefaultSoundClass = AudioSettings->GetDefaultSoundClass())
125     Возвращает DefaultSoundClass
129 Возвращает nullptr
```

<a id="sym-1352344"></a>

## USoundBase::GetSoundSubmix

Source/Runtime/Engine/Private/SoundBase.cpp, строка 132 · function

```
USoundSubmixBase * USoundBase::GetSoundSubmix() const
```

AST · строки 132–135

```
134 Возвращает SoundSubmixObject
```

<a id="sym-1352345"></a>

## USoundBase::GetSoundSubmixSends

Source/Runtime/Engine/Private/SoundBase.cpp, строка 137 · function

```
void USoundBase::GetSoundSubmixSends(TArray<FSoundSubmixSendInfo> & OutSends) const
```

Выполняет присваивание OutSends из SoundSubmixSends. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в OutSends значение SoundSubmixSends
```

<a id="sym-1352346"></a>

## USoundBase::GetSoundSourceBusSends

Source/Runtime/Engine/Private/SoundBase.cpp, строка 142 · function

```
void USoundBase::GetSoundSourceBusSends(EBusSendType BusSendType,TArray<FSoundSourceBusSendInfo> & OutSends) const
```

AST · строки 142–156

```
144 Если (BusSendType == EBusSendType::PreEffect)
146   Записывает в OutSends значение PreEffectBusSends
148 Иначе
148   Если (BusSendType == EBusSendType::PostAttenuation)
150     Записывает в OutSends значение PostAttenuationBusSends
152   Иначе
154     Записывает в OutSends значение BusSends
```

<a id="sym-1352347"></a>

## USoundBase::GetConcurrencyHandles

Source/Runtime/Engine/Private/SoundBase.cpp, строка 158 · function

```
void USoundBase::GetConcurrencyHandles(TArray<FConcurrencyHandle> & OutConcurrencyHandles) const
```

AST · строки 158–184

```
160 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
162 Вызывает OutConcurrencyHandles.Reset()
163 Если (bOverrideConcurrency)
165   Вызывает OutConcurrencyHandles.Add(ConcurrencyOverrides)
167 Иначе
167   Если (!ConcurrencySet.IsEmpty())
169     Перебор — for (const USoundConcurrency* Concurrency : ConcurrencySet)
171       Если (Concurrency)
173         Вызывает OutConcurrencyHandles.Emplace(*Concurrency)
177   Иначе
177     Если (ensure(AudioSettings))
179       Если (const USoundConcurrency* DefaultConcurrency = AudioSettings->GetDefaultSoundConcurrency())
181         Вызывает OutConcurrencyHandles.Emplace(*DefaultConcurrency)
```

<a id="sym-1352348"></a>

## USoundBase::GetPriority

Source/Runtime/Engine/Private/SoundBase.cpp, строка 186 · function

```
float USoundBase::GetPriority() const
```

Возвращает результат FMath::Clamp с аргументами Priority, MIN_SOUND_PRIORITY, MAX_SOUND_PRIORITY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает FMath::Clamp(Priority, MIN_SOUND_PRIORITY, MAX_SOUND_PRIORITY)
```

<a id="sym-1352349"></a>

## USoundBase::GetSoundWavesWithCookedAnalysisData

Source/Runtime/Engine/Private/SoundBase.cpp, строка 191 · function

```
bool USoundBase::GetSoundWavesWithCookedAnalysisData(TArray<USoundWave * > & OutSoundWaves)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 191–194

```
193 Возвращает false
```

<a id="sym-1352350"></a>

## USoundBase::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundBase.cpp, строка 197 · function

```
void USoundBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 197–212

```
199 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
201 Объявляет — const FName AudioPropertiesSheetFName = GET_MEMBER_NAME_CHECKED(USoundBase, AudioPropertiesSheet);
203 Если (FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
205   Объявляет — const FName& Name = PropertyThatChanged->GetFName();
206   Если (Name == AudioPropertiesSheetFName)
208     Вызывает BindToPropertySheetChanges()
209     Вызывает InjectPropertySheet()
```

<a id="sym-1352351"></a>

## USoundBase::PreEditChange

Source/Runtime/Engine/Private/SoundBase.cpp, строка 214 · function

```
void USoundBase::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 214–227

```
216 Вызывает Super::PreEditChange(PropertyAboutToChange)
218 Если (!PropertyAboutToChange)
220   Завершает вызов без значения
223 Если (PropertyAboutToChange->GetName() == GET_MEMBER_NAME_CHECKED(USoundBase, AudioPropertiesSheet) && AudioPropertiesSheet)
225   Вызывает UnbindFromPropertySheetChanges()
```

<a id="sym-1352352"></a>

## USoundBase::PostLoad

Source/Runtime/Engine/Private/SoundBase.cpp, строка 233 · function

```
void USoundBase::PostLoad()
```

AST · строки 233–261

```
235 Вызывает Super::PostLoad()
237 Если (bOutputToBusOnly_DEPRECATED)
239   Записывает в bEnableBusSends значение true
240   Записывает в bEnableBaseSubmix значение !bOutputToBusOnly_DEPRECATED
241   Записывает в bEnableSubmixSends значение !bOutputToBusOnly_DEPRECATED
242   Записывает в bOutputToBusOnly_DEPRECATED значение false
245 Объявляет — const FPackageFileVersion LinkerUEVersion = GetLinkerUEVersion();
247 Если (LinkerUEVersion < VER_UE4_SOUND_CONCURRENCY_PACKAGE)
249   Записывает в bOverrideConcurrency значение true
250   Записывает в ConcurrencyOverrides.bLimitToOwner значение false
251   Вызывает ConcurrencyOverrides.SetMaxCount(FMath::Max(MaxConcurrentPlayCount_DEPRECATED, 1))
252   Записывает в ConcurrencyOverrides.ResolutionRule значение MaxConcurrentResolutionRule_DEPRECATED
255 Если (AudioPropertiesSheet)
257   Вызывает AudioPropertiesSheet->ConditionalPostLoad()
258   Вызывает BindToPropertySheetChanges()
259   Вызывает InjectPropertySheet()
```

<a id="sym-1352353"></a>

## USoundBase::CanBeClusterRoot

Source/Runtime/Engine/Private/SoundBase.cpp, строка 264 · function

```
bool USoundBase::CanBeClusterRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 264–267

```
266 Возвращает false
```

<a id="sym-1352354"></a>

## USoundBase::CanBeInCluster

Source/Runtime/Engine/Private/SoundBase.cpp, строка 269 · function

```
bool USoundBase::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 269–272

```
271 Возвращает true
```

<a id="sym-1352355"></a>

## USoundBase::PreSave

Source/Runtime/Engine/Private/SoundBase.cpp, строка 274 · function

```
void USoundBase::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 274–281

```
276 Ветка препроцессора — #if WITH_EDITORONLY_DATA
277   Вызывает InjectPropertySheet()
280 Вызывает Super::PreSave(SaveContext)
```

<a id="sym-1352356"></a>

## USoundBase::Serialize

Source/Runtime/Engine/Private/SoundBase.cpp, строка 283 · function

```
void USoundBase::Serialize(FArchive & Ar)
```

AST · строки 283–297

```
285 Вызывает Super::Serialize(Ar)
287 Ветка препроцессора — #if WITH_EDITORONLY_DATA
288   Если (Ar.IsLoading() || Ar.IsSaving())
290     Если (SoundConcurrencySettings_DEPRECATED != nullptr)
292       Вызывает ConcurrencySet.Add(SoundConcurrencySettings_DEPRECATED)
293       Записывает в SoundConcurrencySettings_DEPRECATED значение nullptr
```

<a id="sym-1352357"></a>

## USoundBase::AddAssetUserData

Source/Runtime/Engine/Private/SoundBase.cpp, строка 299 · function

```
void USoundBase::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 299–310

```
301 Если (InUserData != nullptr)
303   Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass(InUserData->GetClass());
304   Если (ExistingData != nullptr)
306     Вызывает AssetUserData.Remove(ExistingData)
308   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-1352358"></a>

## USoundBase::GetAssetUserDataOfClass

Source/Runtime/Engine/Private/SoundBase.cpp, строка 312 · function

```
UAssetUserData * USoundBase::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 312–323

```
314 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
316   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
317   Если (Datum != nullptr && Datum->IsA(InUserDataClass))
319     Возвращает Datum
322 Возвращает nullptr
```

<a id="sym-1352359"></a>

## USoundBase::RemoveUserDataOfClass

Source/Runtime/Engine/Private/SoundBase.cpp, строка 325 · function

```
void USoundBase::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 325–336

```
327 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
329   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
330   Если (Datum != nullptr && Datum->IsA(InUserDataClass))
332     Вызывает AssetUserData.RemoveAt(DataIdx)
333     Завершает вызов без значения
```

<a id="sym-1352360"></a>

## USoundBase::GetAssetUserDataArray

Source/Runtime/Engine/Private/SoundBase.cpp, строка 338 · function

```
const TArray<UAssetUserData * > * USoundBase::GetAssetUserDataArray() const
```

AST · строки 338–341

```
340 Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-1352361"></a>

## USoundBase::CreateParameterTransmitter

Source/Runtime/Engine/Private/SoundBase.cpp, строка 343 · function

```
TSharedPtr<Audio::IParameterTransmitter> USoundBase::CreateParameterTransmitter(Audio::FParameterTransmitterInitParams && InParams) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 343–346

```
345 Возвращает nullptr
```

<a id="sym-1352362"></a>

## USoundBase::InitParameters

Source/Runtime/Engine/Private/SoundBase.cpp, строка 348 · function

```
void USoundBase::InitParameters(TArray<FAudioParameter> & ParametersToInit,FName InFeatureName)
```

AST · строки 348–357

```
350 Цикл — for (int32 i = ParametersToInit.Num() - 1; i >= 0; --i)
352   Если (!IsParameterValid(ParametersToInit[i]))
354     Вызывает ParametersToInit.RemoveAtSwap(i, EAllowShrinking::No)
```

<a id="sym-1352363"></a>

## USoundBase::IsParameterValid

Source/Runtime/Engine/Private/SoundBase.cpp, строка 359 · function

```
bool USoundBase::IsParameterValid(const FAudioParameter & InParameter) const
```

AST · строки 359–367

```
361 Если (InParameter.ParamName.IsNone())
363   Возвращает false
366 Возвращает !(InParameter.ParamType == EAudioParameterType::None || InParameter.ParamType == EAudioParameterType::NoneArray)
```

<a id="sym-1352364"></a>

## USoundBase::SetTimecodeOffset

Source/Runtime/Engine/Private/SoundBase.cpp, строка 371 · function

```
void USoundBase::SetTimecodeOffset(const FSoundTimecodeOffset & InTimecodeOffset)
```

Выполняет присваивание TimecodeOffset из InTimecodeOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 371–374

```
373 Записывает в TimecodeOffset значение InTimecodeOffset
```

<a id="sym-1352365"></a>

## USoundBase::GetTimecodeOffset

Source/Runtime/Engine/Private/SoundBase.cpp, строка 376 · function

```
TOptional<FSoundTimecodeOffset> USoundBase::GetTimecodeOffset() const
```

AST · строки 376–384

```
378 Объявляет — static const FSoundTimecodeOffset Defaults;
379 Если (TimecodeOffset == Defaults)
381   Возвращает {}
383 Возвращает TimecodeOffset
```

<a id="sym-1352366"></a>

## USoundBase::AllowPropertyParsing

Source/Runtime/Engine/Private/SoundBase.cpp, строка 386 · function

```
void USoundBase::AllowPropertyParsing(const FProperty & TargetProperty)
```

AST · строки 386–389

```
388 Вызывает LocalAudioProperties.RemoveSwap(TargetProperty.GetFName())
```

<a id="sym-1352367"></a>

## USoundBase::IgnorePropertyParsing

Source/Runtime/Engine/Private/SoundBase.cpp, строка 391 · function

```
void USoundBase::IgnorePropertyParsing(const FProperty & PropertyToIgnore)
```

AST · строки 391–394

```
393 Вызывает LocalAudioProperties.AddUnique(PropertyToIgnore.GetFName())
```

<a id="sym-1352368"></a>

## USoundBase::ShouldParseProperty

Source/Runtime/Engine/Private/SoundBase.cpp, строка 396 · function

```
bool USoundBase::ShouldParseProperty(const FProperty & TargetProperty) const
```

AST · строки 396–399

```
398 Возвращает !LocalAudioProperties.Contains(TargetProperty.GetFName())
```

<a id="sym-1352369"></a>

## USoundBase::InjectPropertySheet

Source/Runtime/Engine/Private/SoundBase.cpp, строка 401 · function

```
void USoundBase::InjectPropertySheet()
```

AST · строки 401–407

```
403 Если (AudioPropertiesSheet)
405   Вызывает AudioPropertiesSheet->CopyToObjectProperties(this)
```

<a id="sym-1352370"></a>

## USoundBase::BindToPropertySheetChanges

Source/Runtime/Engine/Private/SoundBase.cpp, строка 409 · function

```
void USoundBase::BindToPropertySheetChanges()
```

AST · строки 409–415

```
411 Если (AudioPropertiesSheet)
413   Вызывает AudioPropertiesSheet->BindPropertiesCopyToSheetChanges(this)
```

<a id="sym-1352371"></a>

## USoundBase::UnbindFromPropertySheetChanges

Source/Runtime/Engine/Private/SoundBase.cpp, строка 417 · function

```
void USoundBase::UnbindFromPropertySheetChanges()
```

AST · строки 417–423

```
419 Если (AudioPropertiesSheet)
421   Вызывает AudioPropertiesSheet->UnbindCopyFromPropertySheetChanges(this)
```

<a id="sym-1352372"></a>

## USoundBase::ComputeMaxDistance

Source/Runtime/Engine/Private/SoundBase.cpp, строка 427 · function

```
float USoundBase::ComputeMaxDistance() const
```

AST · строки 427–444

```
429 Если (const FSoundAttenuationSettings* Settings = GetAttenuationSettingsToApply())
431   Если (!Settings->bAttenuate)
433     Возвращает FAudioDevice::GetMaxWorldDistance()
436   Объявляет — const float MaxDimension = Settings->GetMaxDimension();
437   Если (MaxDimension > UE_KINDA_SMALL_NUMBER)
439     Возвращает MaxDimension
443 Возвращает GetMaxDistance()
```

<a id="sym-1352373"></a>

## FSoundClassProperties::FSoundClassProperties

Source/Runtime/Engine/Private/SoundClass.cpp, строка 18 · function

```
FSoundClassProperties::FSoundClassProperties()
```

AST · строки 18–39

```
19 Инициализирует — : Volume(1.0f) , Pitch(1.0f) , LowPassFilterFrequency(MAX_FILTER_FREQUENCY) , AttenuationDistanceScale(1.0f) , LFEBleed(0.0f) , VoiceCenterChannelVolume(0.0f) , RadioFilterVolume(0.0f) , RadioFilterVolumeThreshold(0.0f) , bApplyEffects(false) , bAlwaysPlay(false) , bIsUISound(false) , bIsMusic(false) , bCenterChannelOnly(false) , bApplyAmbientVolumes(false) , bReverb(true) , Default2DReverbSendAmount(0.0f) , OutputTarget(EAudioOutputTarget::Speaker) , LoadingBehavior(ESoundWaveLoadingBehavior::Inherited) , DefaultSubmix(nullptr)
38 Пустое тело функции.
```

<a id="sym-1352374"></a>

## USoundClass::USoundClass

Source/Runtime/Engine/Private/SoundClass.cpp, строка 49 · function

```
USoundClass::USoundClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 49–55

```
50 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , SoundClassGraph(nullptr)
54 Пустое тело функции.
```

<a id="sym-1352375"></a>

## USoundClass::PostLoad

Source/Runtime/Engine/Private/SoundClass.cpp, строка 57 · function

```
void USoundClass::PostLoad()
```

AST · строки 57–89

```
59 Вызывает Super::PostLoad()
61 Ветка препроцессора — #if WITH_EDITORONLY_DATA
62   Цикл — for (int32 ChildIndex = ChildClasses.Num()-1; ChildIndex >= 0; ChildIndex--)
64     Если (ChildClasses[ChildIndex] != NULL && ChildClasses[ChildIndex]->GetLinkerUEVersion() < VER_UE4_SOUND_CLASS_GRAPH_EDITOR)
67       Если (ChildClasses[ChildIndex]->ParentClass == nullptr)
69         Записывает в ChildClasses[ChildIndex]->ParentClass значение this
72       Иначе
72         Если (ChildClasses[ChildIndex]->ParentClass != this)
74           Вызывает UE_LOGF(LogAudio, Warning, "SoundClass '%ls' - '%ls' removed from children as '%ls' is its parent.", *GetName(), *ChildClasses[ChildIndex]->GetName(), *ChildClasses[ChildIndex]->ParentClass->GetName())
75           Вызывает ChildClasses.RemoveAt(ChildIndex)
82 Объявляет — FAudioDeviceManager* AudioDeviceManager = (GEngine ? GEngine->GetAudioDeviceManager() : nullptr);
85 Если (AudioDeviceManager)
87   Вызывает AudioDeviceManager->RegisterSoundClass(this)
```

<a id="sym-1352376"></a>

## USoundClass::PreEditChange

Source/Runtime/Engine/Private/SoundClass.cpp, строка 96 · function

```
void USoundClass::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 96–111

```
98 Объявляет — static const FName NAME_ChildClasses = GET_MEMBER_NAME_CHECKED(USoundClass, ChildClasses);
99 Объявляет — static const FName NAME_Properties = GET_MEMBER_NAME_CHECKED(FSoundClassProperties, LoadingBehavior);
101 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == NAME_ChildClasses)
104   Записывает в BackupChildClasses значение ChildClasses
106 Иначе
106   Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == NAME_Properties)
109     Записывает в BackupLoadingBehavior значение Properties.LoadingBehavior
```

<a id="sym-1352377"></a>

## USoundClass::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundClass.cpp, строка 113 · function

```
void USoundClass::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 113–246

```
115 Если (PropertyChangedEvent.Property != NULL)
117   Объявляет — static const FName NAME_ChildClasses = GET_MEMBER_NAME_CHECKED(USoundClass, ChildClasses);
118   Объявляет — static const FName NAME_ParentClass = GET_MEMBER_NAME_CHECKED(USoundClass, ParentClass);
119   Объявляет — static const FName NAME_Properties = GET_MEMBER_NAME_CHECKED(FSoundClassProperties, LoadingBehavior);
120   Объявляет — static const FName NAME_AttenuationDistanceScale = GET_MEMBER_NAME_CHECKED(FSoundClassProperties, AttenuationDistanceScale);
122   Если (PropertyChangedEvent.GetPropertyName() == NAME_ChildClasses)
125     Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildClasses.Num(); ChildIndex++)
127       Если (ChildClasses[ChildIndex] != NULL && !BackupChildClasses.Contains(ChildClasses[ChildIndex]))
129         Если (ChildClasses[ChildIndex]->RecurseCheckChild(this))
132           Объявляет — FNotificationInfo Info( NSLOCTEXT("Engine", "UnableToChangeSoundClassChildDueToInfiniteLoopNotification", "Could not change SoundClass child as it would create a loop"));
133           Записывает в Info.ExpireDuration значение 5.0f
134           Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error"))
135           Вызывает FSlateNotificationManager::Get().AddNotification(Info)
137           Записывает в ChildClasses значение BackupChildClasses
139         Иначе
142           Вызывает ChildClasses[ChildIndex]->SetParentClass(this)
144         Выходит из ближайшего цикла или switch — break;
149     Цикл — for (int32 ChildIndex = 0; ChildIndex < BackupChildClasses.Num(); ChildIndex++)
151       Если (BackupChildClasses[ChildIndex] != NULL && !ChildClasses.Contains(BackupChildClasses[ChildIndex]))
153         Вызывает BackupChildClasses[ChildIndex]->Modify()
154         Записывает в BackupChildClasses[ChildIndex]->ParentClass значение NULL
158     Вызывает RefreshAllGraphs(false)
160   Иначе
160     Если (PropertyChangedEvent.GetPropertyName() == NAME_ParentClass)
163       Если (ParentClass)
165         Объявляет — bool bIsChildClass = false;
166         Цикл — for (int32 i = 0; i < ParentClass->ChildClasses.Num(); ++i)
168           Объявляет — USoundClass* ChildClass = ParentClass->ChildClasses[i];
169           Если (ChildClass && ChildClass == this)
171             Записывает в bIsChildClass значение true
172             Выходит из ближайшего цикла или switch — break;
176         Если (!bIsChildClass)
178           Вызывает ParentClass->Modify()
179           Вызывает ParentClass->ChildClasses.Add(this)
183       Вызывает Modify()
184       Вызывает RefreshAllGraphs(false)
186     Иначе
186       Если (PropertyChangedEvent.GetPropertyName() == NAME_Properties)
189         Если (Properties.LoadingBehavior == ESoundWaveLoadingBehavior::ForceInline)
191           Объявляет — FNotificationInfo Info(NSLOCTEXT("Engine", "ForceInlineUnavailableOnSoundClass", "Using Force Inline on soundclasses is currently not supported. Set each Sound Wave to Force Inline individually instead."));
192           Записывает в Info.ExpireDuration значение 5.0f
193           Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error"))
194           Вызывает FSlateNotificationManager::Get().AddNotification(Info)
196           Записывает в Properties.LoadingBehavior значение BackupLoadingBehavior
199       Иначе
199         Если (PropertyChangedEvent.GetPropertyName() == NAME_AttenuationDistanceScale)
201           Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
203             Вызывает AudioDeviceManager->IterateOverAllDevices([this](Audio::FDeviceId DeviceId, FAudioDevice* InDevice) { InDevice->SetSoundClassDistanceScale(this, Properties.AttenuationDistanceScale, 0.2f); })
211 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive && PropertyChangedEvent.MemberProperty)
213   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(USoundClass,PassiveSoundMixModifiers))
215     Объявляет — TArray<USoundClass*> ProblemClasses;
216     Цикл — for (int32 Index = 0; Index < PassiveSoundMixModifiers.Num(); Index++)
218       Объявляет — const FPassiveSoundMixModifier& CurrentSoundMix = PassiveSoundMixModifiers[Index];
221       Если (CurrentSoundMix.SoundMix && CurrentSoundMix.SoundMix->CausesPassiveDependencyLoop(ProblemClasses) && ProblemClasses.Contains(this))
224         Объявляет — FFormatNamedArguments Arguments;
225         Вызывает Arguments.Add(TEXT("SoundClass"), FText::FromString(GetName()))
226         Вызывает Arguments.Add(TEXT("SoundMix"), FText::FromString(CurrentSoundMix.SoundMix->GetName()))
227         Объявляет — FNotificationInfo Info(FText::Format(NSLOCTEXT("Engine", "PassiveSoundMixLoop", "Passive dependency created by Sound Class'{SoundClass}' and Sound Mix'{SoundMix}' - results may be undesirable"), Arguments));
228         Записывает в Info.ExpireDuration значение 10.0f
229         Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
230         Вызывает FSlateNotificationManager::Get().AddNotification(Info)
237 Объявляет — FAudioDeviceManager* AudioDeviceManager = (GEngine ? GEngine->GetAudioDeviceManager() : nullptr);
240 Если (AudioDeviceManager)
242   Вызывает AudioDeviceManager->RegisterSoundClass(this)
245 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1352378"></a>

## USoundClass::PostEditChangeProperty::__anon0c854a970102

Source/Runtime/Engine/Private/SoundClass.cpp, строка 204 · function

```
USoundClass::PostEditChangeProperty::__anon0c854a970102(Audio::FDeviceId DeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this]
205 Вызывает InDevice->SetSoundClassDistanceScale(this, Properties.AttenuationDistanceScale, 0.2f)
```

<a id="sym-1352379"></a>

## USoundClass::Interpolate

Source/Runtime/Engine/Private/SoundClass.cpp, строка 249 · function

```
void USoundClass::Interpolate(float InterpValue,FSoundClassProperties & Current,const FSoundClassProperties & Start,const FSoundClassProperties & End)
```

AST · строки 249–269

```
251 Если ( InterpValue >= 1.0f )
253   Записывает в Current значение End
255 Иначе
255   Если ( InterpValue <= 0.0f )
257     Записывает в Current значение Start
259   Иначе
261     Объявляет — const float InvInterpValue = 1.0f - InterpValue;
263     Записывает в Current.Volume значение ( Start.Volume * InvInterpValue ) + ( End.Volume * InterpValue )
264     Записывает в Current.Pitch значение ( Start.Pitch * InvInterpValue ) + ( End.Pitch * InterpValue )
265     Записывает в Current.VoiceCenterChannelVolume значение ( Start.VoiceCenterChannelVolume * InvInterpValue ) + ( End.VoiceCenterChannelVolume * InterpValue )
266     Записывает в Current.RadioFilterVolume значение ( Start.RadioFilterVolume * InvInterpValue ) + ( End.RadioFilterVolume * InterpValue )
267     Записывает в Current.RadioFilterVolumeThreshold значение ( Start.RadioFilterVolumeThreshold * InvInterpValue ) + ( End.RadioFilterVolumeThreshold * InterpValue )
```

<a id="sym-1352380"></a>

## USoundClass::Serialize

Source/Runtime/Engine/Private/SoundClass.cpp, строка 271 · function

```
void USoundClass::Serialize(FArchive & Ar)
```

AST · строки 271–288

```
273 Вызывает Super::Serialize( Ar )
275 Если (Ar.UEVer() < VER_UE4_SOUND_CLASS_GRAPH_EDITOR)
278   Объявляет — TMap<USoundClass*, FSoundClassEditorData> EditorData_DEPRECATED;
279   Операция — Ar << EditorData_DEPRECATED
282 Ветка препроцессора — #if WITH_EDITORONLY_DATA
283   Если (Ar.IsLoading())
285     Вызывает Properties.ModulationSettings.VersionModulators()
```

<a id="sym-1352381"></a>

## USoundClass::BeginDestroy

Source/Runtime/Engine/Private/SoundClass.cpp, строка 290 · function

```
void USoundClass::BeginDestroy()
```

AST · строки 290–298

```
292 Вызывает Super::BeginDestroy()
294 Если (!GExitPurge && GEngine && GEngine->GetAudioDeviceManager())
296   Вызывает GEngine->GetAudioDeviceManager()->UnregisterSoundClass(this)
```

<a id="sym-1352382"></a>

## USoundClass::GetDesc

Source/Runtime/Engine/Private/SoundClass.cpp, строка 300 · function

```
FString USoundClass::GetDesc(void)
```

AST · строки 300–303

```
302 Возвращает ( FString::Printf( TEXT( "Children: %d" ), ChildClasses.Num() ) )
```

<a id="sym-1352383"></a>

## USoundClass::AddAssetUserData

Source/Runtime/Engine/Private/SoundClass.cpp, строка 305 · function

```
void USoundClass::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 305–316

```
307 Если (InUserData != nullptr)
309   Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass(InUserData->GetClass());
310   Если (ExistingData != nullptr)
312     Вызывает AssetUserData.Remove(ExistingData)
314   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-1352384"></a>

## USoundClass::GetAssetUserDataOfClass

Source/Runtime/Engine/Private/SoundClass.cpp, строка 318 · function

```
UAssetUserData * USoundClass::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 318–329

```
320 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
322   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
323   Если (Datum != nullptr && Datum->IsA(InUserDataClass))
325     Возвращает Datum
328 Возвращает nullptr
```

<a id="sym-1352385"></a>

## USoundClass::RemoveUserDataOfClass

Source/Runtime/Engine/Private/SoundClass.cpp, строка 331 · function

```
void USoundClass::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 331–342

```
333 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
335   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
336   Если (Datum != nullptr && Datum->IsA(InUserDataClass))
338     Вызывает AssetUserData.RemoveAt(DataIdx)
339     Завершает вызов без значения
```

<a id="sym-1352386"></a>

## USoundClass::GetAssetUserDataArray

Source/Runtime/Engine/Private/SoundClass.cpp, строка 344 · function

```
const TArray<UAssetUserData * > * USoundClass::GetAssetUserDataArray() const
```

AST · строки 344–347

```
346 Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-1352387"></a>

## USoundClass::RecurseCheckChild

Source/Runtime/Engine/Private/SoundClass.cpp, строка 350 · function

```
bool USoundClass::RecurseCheckChild(USoundClass * ChildSoundClass)
```

AST · строки 350–369

```
352 Цикл — for( int32 Index = 0; Index < ChildClasses.Num(); Index++ )
354   Если (ChildClasses[Index])
356     Если ( ChildClasses[ Index ] == ChildSoundClass )
358       Возвращает ( true )
361     Если ( ChildClasses[ Index ]->RecurseCheckChild( ChildSoundClass ) )
363       Возвращает ( true )
368 Возвращает ( false )
```

<a id="sym-1352388"></a>

## USoundClass::SetParentClass

Source/Runtime/Engine/Private/SoundClass.cpp, строка 371 · function

```
void USoundClass::SetParentClass(USoundClass * InParentClass)
```

AST · строки 371–384

```
373 Если (ParentClass != InParentClass)
375   Если (ParentClass != NULL)
377     Вызывает ParentClass->Modify()
378     Вызывает ParentClass->ChildClasses.Remove(this)
381   Вызывает Modify()
382   Записывает в ParentClass значение InParentClass
```

<a id="sym-1352389"></a>

## USoundClass::AddReferencedObjects

Source/Runtime/Engine/Private/SoundClass.cpp, строка 386 · function

```
void USoundClass::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 386–393

```
388 Объявляет — USoundClass* This = CastChecked<USoundClass>(InThis);
390 Вызывает Collector.AddReferencedObject(This->SoundClassGraph, This)
392 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1352390"></a>

## USoundClass::RefreshAllGraphs

Source/Runtime/Engine/Private/SoundClass.cpp, строка 395 · function

```
void USoundClass::RefreshAllGraphs(bool bIgnoreThis)
```

AST · строки 395–412

```
397 Если (SoundClassAudioEditor.IsValid())
400   Цикл — for (TObjectIterator<USoundClass> It; It; ++It)
402     Объявляет — USoundClass* SoundClass = *It;
403     Если (!bIgnoreThis || SoundClass != this)
405       Если (SoundClass->SoundClassGraph)
407         Вызывает SoundClassAudioEditor->RefreshGraphLinks(SoundClass->SoundClassGraph)
```

<a id="sym-1352391"></a>

## USoundClass::SetSoundClassAudioEditor

Source/Runtime/Engine/Private/SoundClass.cpp, строка 414 · function

```
void USoundClass::SetSoundClassAudioEditor(TSharedPtr<ISoundClassAudioEditor> InSoundClassAudioEditor)
```

AST · строки 414–418

```
416 Вызывает check(!SoundClassAudioEditor.IsValid())
417 Записывает в SoundClassAudioEditor значение InSoundClassAudioEditor
```

<a id="sym-1352392"></a>

## USoundClass::GetSoundClassAudioEditor

Source/Runtime/Engine/Private/SoundClass.cpp, строка 420 · function

```
TSharedPtr<ISoundClassAudioEditor> USoundClass::GetSoundClassAudioEditor()
```

AST · строки 420–423

```
422 Возвращает SoundClassAudioEditor
```

<a id="sym-1352393"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioConcurrency)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1352394"></a>

## SoundConcurrencyPrivate::SetSoundDataTarget

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 33 · function

```
void SoundConcurrencyPrivate::SetSoundDataTarget(const FActiveSound & ActiveSound,FConcurrencySoundData & SoundData,float InTargetVolume,float InLerpTime)
```

AST · строки 33–54

```
35 Ветка препроцессора — #if UE_BUILD_SHIPPING
36   Вызывает SoundData.SetTarget(InTargetVolume, InLerpTime)
37   Ветка препроцессора — #else
38     Объявляет — const float LastTargetVolume = SoundData.GetTargetVolume();
40     Вызывает SoundData.SetTarget(InTargetVolume, InLerpTime)
41     Если (!FMath::IsNearlyEqual(LastTargetVolume, InTargetVolume))
43       Если (const USoundBase* Sound = ActiveSound.GetSound())
45         Вызывает UE_LOGF(LogAudioConcurrency, Verbose, "Sound '%ls' concurrency generation '%i' target volume update: %.3f to %.3f.", *Sound->GetName(), SoundData.Generation, LastTargetVolume, InTargetVolume)
```

<a id="sym-1352395"></a>

## USoundConcurrency::USoundConcurrency

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 58 · function

```
USoundConcurrency::USoundConcurrency(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–61

```
59 Инициализирует — : Super(ObjectInitializer)
60 Пустое тело функции.
```

<a id="sym-1352396"></a>

## USoundConcurrency::SetMaxCount

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 63 · function

```
bool USoundConcurrency::SetMaxCount(int32 InMaxCount)
```

Возвращает результат Concurrency.SetMaxCount с аргументами InMaxCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Concurrency.SetMaxCount(InMaxCount)
```

<a id="sym-1352397"></a>

## FSoundConcurrencySettings::FSoundConcurrencySettings

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 68 · function

```
FSoundConcurrencySettings::FSoundConcurrencySettings()
```

AST · строки 68–72

```
69 Инициализирует — : MaxCount(SoundConcurrencyPrivate::DefaultMaxCount) , PlatformMaxCount(SoundConcurrencyPrivate::DefaultMaxCount)
71 Пустое тело функции.
```

<a id="sym-1352398"></a>

## FSoundConcurrencySettings::GetMaxCount

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 74 · function

```
int32 FSoundConcurrencySettings::GetMaxCount() const
```

AST · строки 74–92

```
76 Если (bEnableMaxCountPlatformScaling)
78   Если (const int32 Count = PlatformMaxCount.GetValue(); Count > 0)
80     Возвращает Count
83 Иначе
85   Если (MaxCount > 0)
87     Возвращает MaxCount
91 Возвращает SoundConcurrencyPrivate::DefaultMaxCount
```

<a id="sym-1352399"></a>

## FSoundConcurrencySettings::SetMaxCount

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 94 · function

```
bool FSoundConcurrencySettings::SetMaxCount(int32 InMaxCount)
```

AST · строки 94–103

```
96 Если (InMaxCount <= 0 || bEnableMaxCountPlatformScaling)
98   Возвращает false
101 Записывает в MaxCount значение InMaxCount
102 Возвращает true
```

<a id="sym-1352400"></a>

## FSoundConcurrencySettings::SetEnableMaxCountPlatformScaling

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 106 · function

```
void FSoundConcurrencySettings::SetEnableMaxCountPlatformScaling(bool bEnabled)
```

AST · строки 106–109

```
108 Записывает в bEnableMaxCountPlatformScaling значение bEnabled ? 1 : 0
```

<a id="sym-1352401"></a>

## FSoundConcurrencySettings::IsMaxCountPlatformScalingEnabled

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 111 · function

```
bool FSoundConcurrencySettings::IsMaxCountPlatformScalingEnabled() const
```

Результат определяет оператор > для левого операнда bEnableMaxCountPlatformScaling и правого операнда 0.

AST · строки 111–114

```
113 Возвращает bEnableMaxCountPlatformScaling > 0
```

<a id="sym-1352402"></a>

## FSoundConcurrencySettings::SetPlatformMaxCount

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 116 · function

```
bool FSoundConcurrencySettings::SetPlatformMaxCount(FPerPlatformInt InMaxCount)
```

AST · строки 116–132

```
118 Объявляет — bool bIsMaxCountValid = InMaxCount.Default > 0;
120 Ветка препроцессора — #if WITH_EDITORONLY_DATA
121   Объявляет — auto IsValidMaxCount = [](const TPair<FName, int32>& Pair) { return Pair.Value > 0; };
122   Обновляет bIsMaxCountValid операцией &= с Algo::AllOf(InMaxCount.PerPlatform, IsValidMaxCount)
125 Если (bIsMaxCountValid)
127   Записывает в PlatformMaxCount значение MoveTemp(InMaxCount)
128   Возвращает true
131 Возвращает false
```

<a id="sym-1352403"></a>

## FSoundConcurrencySettings::SetPlatformMaxCount::__anon236e220c0102

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 121 · function

```
FSoundConcurrencySettings::SetPlatformMaxCount::__anon236e220c0102(const TPair<FName, int32>& Pair)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — []
121 Возвращает Pair.Value > 0
```

<a id="sym-1352404"></a>

## FSoundConcurrencySettings::GetVolumeScale

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 135 · function

```
float FSoundConcurrencySettings::GetVolumeScale() const
```

Возвращает результат FMath::Clamp с аргументами VolumeScale, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FMath::Clamp(VolumeScale, 0.0f, 1.0f)
```

<a id="sym-1352405"></a>

## FSoundConcurrencySettings::IsEvictionSupported

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 140 · function

```
bool FSoundConcurrencySettings::IsEvictionSupported() const
```

AST · строки 140–162

```
142 Выбор ветви — switch (ResolutionRule)
144   Ветка EMaxConcurrentResolutionRule::StopLowestPriority
145   Ветка EMaxConcurrentResolutionRule::StopLowestPriorityThenPreventNew
146   Ветка EMaxConcurrentResolutionRule::StopQuietest
148     Возвращает false
151   Ветка EMaxConcurrentResolutionRule::PreventNew
152   Ветка EMaxConcurrentResolutionRule::StopOldest
153   Ветка EMaxConcurrentResolutionRule::StopFarthestThenPreventNew
154   Ветка EMaxConcurrentResolutionRule::StopFarthestThenOldest
155   Ветка default
157     Операция — static_assert(static_cast<int32>(EMaxConcurrentResolutionRule::Count) == 7, "Possible Missing EMaxConcurrentResolutionRule switch case coverage");
159     Возвращает true
```

<a id="sym-1352406"></a>

## FConcurrencyHandle::FConcurrencyHandle

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 164 · function

```
FConcurrencyHandle::FConcurrencyHandle(const FSoundConcurrencySettings & InSettings)
```

AST · строки 164–169

```
165 Инициализирует — : Settings(InSettings) , ObjectID(0) , bIsOverride(true)
168 Пустое тело функции.
```

<a id="sym-1352407"></a>

## FConcurrencyHandle::FConcurrencyHandle

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 171 · function

```
FConcurrencyHandle::FConcurrencyHandle(const USoundConcurrency & Concurrency)
```

AST · строки 171–176

```
172 Инициализирует — : Settings(Concurrency.Concurrency) , ObjectID(Concurrency.GetUniqueID()) , bIsOverride(false)
175 Пустое тело функции.
```

<a id="sym-1352408"></a>

## FConcurrencyHandle::GetMode

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 178 · function

```
EConcurrencyMode FConcurrencyHandle::GetMode(const FActiveSound & ActiveSound) const
```

AST · строки 178–188

```
180 Если (Settings.bLimitToOwner && ActiveSound.GetOwnerID() != 0)
182   Возвращает bIsOverride && ActiveSound.GetSound() != nullptr ? EConcurrencyMode::OwnerPerSound : EConcurrencyMode::Owner
187 Возвращает ObjectID == 0 ? EConcurrencyMode::Sound : EConcurrencyMode::Group
```

<a id="sym-1352409"></a>

## FConcurrencySoundData::Update

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 190 · function

```
void FConcurrencySoundData::Update(float InElapsed)
```

AST · строки 190–193

```
192 Обновляет Elapsed операцией += с InElapsed
```

<a id="sym-1352410"></a>

## FConcurrencySoundData::GetLerpTime

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 195 · function

```
float FConcurrencySoundData::GetLerpTime() const
```

AST · строки 195–198

```
197 Возвращает LerpTime
```

<a id="sym-1352411"></a>

## FConcurrencySoundData::GetVolume

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 200 · function

```
float FConcurrencySoundData::GetVolume(bool bInDecibels) const
```

AST · строки 200–216

```
202 Объявляет — const float Alpha = FMath::Clamp(Elapsed / FMath::Max(LerpTime, UE_SMALL_NUMBER), 0.0f, 1.0f);
203 Объявляет — const float VolumeDb = FMath::Lerp(DbStartVolume, DbTargetVolume, Alpha);
205 Если (bInDecibels)
207   Возвращает VolumeDb
210 Объявляет — float VolumeLin = Audio::ConvertToLinear(VolumeDb);
211 Если (VolumeLin < ConcurrencyMinVolumeScaleCVar || FMath::IsNearlyEqual(VolumeLin, ConcurrencyMinVolumeScaleCVar))
213   Возвращает 0.0f
215 Возвращает VolumeLin
```

<a id="sym-1352412"></a>

## FConcurrencySoundData::GetTargetVolume

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 218 · function

```
float FConcurrencySoundData::GetTargetVolume(bool bInDecibels) const
```

AST · строки 218–232

```
220 Если (bInDecibels)
222   Возвращает DbTargetVolume
225 Объявляет — const float VolumeLin = Audio::ConvertToLinear(DbTargetVolume);
226 Если (VolumeLin < ConcurrencyMinVolumeScaleCVar || FMath::IsNearlyEqual(VolumeLin, ConcurrencyMinVolumeScaleCVar))
228   Возвращает 0.0f
231 Возвращает VolumeLin
```

<a id="sym-1352413"></a>

## FConcurrencySoundData::SetTarget

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 234 · function

```
void FConcurrencySoundData::SetTarget(float InTargetVolume,float InLerpTime)
```

AST · строки 234–240

```
236 Записывает в DbStartVolume значение GetVolume(true /* bInDecibels */)
237 Записывает в DbTargetVolume значение Audio::ConvertToDecibels(InTargetVolume, ConcurrencyMinVolumeScaleCVar)
238 Записывает в LerpTime значение FMath::Max(InLerpTime, 0.0f)
239 Записывает в Elapsed значение 0.0f
```

<a id="sym-1352414"></a>

## FConcurrencyGroup::FConcurrencyGroup

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 242 · function

```
FConcurrencyGroup::FConcurrencyGroup(FConcurrencyGroupID InGroupID,const FConcurrencyHandle & ConcurrencyHandle)
```

AST · строки 242–248

```
243 Инициализирует — : GroupID(InGroupID) , ObjectID(ConcurrencyHandle.ObjectID) , Settings(ConcurrencyHandle.Settings) , LastTimePlayed(FPlatformTime::ToSeconds64(FPlatformTime::Cycles64()))
247 Пустое тело функции.
```

<a id="sym-1352415"></a>

## FConcurrencyGroup::GenerateNewID

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 250 · function

```
FConcurrencyGroupID FConcurrencyGroup::GenerateNewID()
```

AST · строки 250–254

```
252 Объявляет — static FConcurrencyGroupID ConcurrencyGroupIDs = 0;
253 Возвращает ++ConcurrencyGroupIDs
```

<a id="sym-1352416"></a>

## FConcurrencyGroup::GetActiveSounds

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 256 · function

```
const TArray<FActiveSound * > & FConcurrencyGroup::GetActiveSounds() const
```

Границы Ctags · строки 256–259

```
258 Возвращает ActiveSounds
```

<a id="sym-1352417"></a>

## FConcurrencyGroup::GetGroupID

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 261 · function

```
FConcurrencyGroupID FConcurrencyGroup::GetGroupID() const
```

AST · строки 261–264

```
263 Возвращает GroupID
```

<a id="sym-1352418"></a>

## FConcurrencyGroup::GetNextGeneration

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 266 · function

```
const int32 FConcurrencyGroup::GetNextGeneration() const
```

Возвращает результат ActiveSounds.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает ActiveSounds.Num()
```

<a id="sym-1352419"></a>

## FConcurrencyGroup::GetSettings

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 271 · function

```
const FSoundConcurrencySettings & FConcurrencyGroup::GetSettings() const
```

Границы Ctags · строки 271–274

```
273 Возвращает Settings
```

<a id="sym-1352420"></a>

## FConcurrencyGroup::GetObjectID

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 276 · function

```
FConcurrencyObjectID FConcurrencyGroup::GetObjectID() const
```

AST · строки 276–279

```
278 Возвращает ObjectID
```

<a id="sym-1352421"></a>

## FConcurrencyGroup::IsEmpty

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 281 · function

```
bool FConcurrencyGroup::IsEmpty() const
```

Возвращает результат ActiveSounds.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает ActiveSounds.IsEmpty()
```

<a id="sym-1352422"></a>

## FConcurrencyGroup::IsFull

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 286 · function

```
bool FConcurrencyGroup::IsFull() const
```

AST · строки 286–289

```
288 Возвращает Settings.GetMaxCount() <= ActiveSounds.Num()
```

<a id="sym-1352423"></a>

## FConcurrencyGroup::AddActiveSound

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 291 · function

```
void FConcurrencyGroup::AddActiveSound(FActiveSound & ActiveSound)
```

AST · строки 291–313

```
293 Вызывает check(GroupID != 0)
295 Если (ActiveSound.ConcurrencyGroupData.Contains(GroupID))
297   Вызывает UE_LOGF(LogAudioConcurrency, Fatal, "Attempting to add active sound '%ls' to concurrency group multiple times.", *ActiveSound.GetOwnerName())
298   Завершает вызов без значения
301 Объявляет — FConcurrencySoundData SoundData;
303 Если (Settings.VolumeScaleMode == EConcurrencyVolumeScaleMode::Default)
305   Записывает в SoundData.Generation значение ActiveSounds.Num()
306   Вызывает SoundConcurrencyPrivate::SetSoundDataTarget(ActiveSound, SoundData, 1.0f, 0.0f)
309 Вызывает ActiveSounds.Add(&ActiveSound)
310 Вызывает ActiveSound.ConcurrencyGroupData.Add(GroupID, MoveTemp(SoundData))
312 Вызывает UpdateGeneration(&ActiveSound)
```

<a id="sym-1352424"></a>

## FConcurrencyGroup::RemoveActiveSound

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 315 · function

```
void FConcurrencyGroup::RemoveActiveSound(FActiveSound & ActiveSound)
```

AST · строки 315–346

```
318 Объявляет — const int32 NumRemoved = ActiveSounds.RemoveSwap(&ActiveSound);
319 Если (NumRemoved == 0)
321   Завершает вызов без значения
323 Вызывает check(NumRemoved == 1)
325 Объявляет — FConcurrencySoundData& SoundData = ActiveSound.ConcurrencyGroupData.FindChecked(GroupID);
328 Перебор — for (FActiveSound* OtherSound : ActiveSounds)
330   Вызывает check(OtherSound)
331   Объявляет — FConcurrencySoundData& OtherSoundData = OtherSound->ConcurrencyGroupData.FindChecked(GroupID);
332   Если (OtherSoundData.Generation > SoundData.Generation)
334     Вызывает check(OtherSoundData.Generation > 0)
335     Вызывает check(OtherSoundData.Generation <= ActiveSounds.Num())
336     Операция — OtherSoundData.Generation--
339   Если (Settings.bVolumeScaleCanRelease && Settings.VolumeScaleMode == EConcurrencyVolumeScaleMode::Default)
341     Объявляет — const float GenerationDelta = static_cast<float>(ActiveSounds.Num() - OtherSoundData.Generation) - 1.0f;
342     Объявляет — const float NewTargetVolume = FMath::Clamp(FMath::Pow(Settings.GetVolumeScale(), GenerationDelta), 0.0f, 1.0f);
343     Вызывает SoundConcurrencyPrivate::SetSoundDataTarget(*OtherSound, OtherSoundData, NewTargetVolume, Settings.VolumeScaleReleaseTime)
```

<a id="sym-1352425"></a>

## FConcurrencyGroup::UpdateGeneration

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 348 · function

```
void FConcurrencyGroup::UpdateGeneration(FActiveSound * NewActiveSound)
```

AST с фрагментами · строки 348–426

```
351 Если (Settings.VolumeScaleMode == EConcurrencyVolumeScaleMode::Default)
353   Завершает вызов без значения
356 Операция — struct FCompareActiveSounds { EConcurrencyVolumeScaleMode ScaleMode; FCompareActiveSounds(EConcurrencyVolumeScaleMode InScaleMode) : ScaleMode(InScaleMode) { } FORCEINLINE bool operator()(const FActiveSound& A, const FActiveSound& B) const { switch(ScaleMode) { case EConcurrencyVolumeScaleMode::Distance: { float DistSqA = 0.0f; float DistSqB = 0.0f; A.AudioDevice->GetDistanceSquaredToNearestListener(A.LastLocation, DistSqA); B.AudioDevice->GetDistanceSquaredToNearestListener(B.LastLocation, DistSqB); // If sounds share the same distance, newer sounds will be sorted first to avoid volume ping-ponging if (FMath::IsNearlyEqual(DistSqA, DistSqB, UE_KINDA_SMALL_NUMBER)) { return A.GetPlayOrder() < B.GetPlayOrder(); } return DistSqA > DistSqB; } case EConcurrencyVolumeScaleMode::Priority: { // Ensures sounds set to always play are sorted above those that aren't, but are sorted appropriately between one another const float APriority = A.GetConcurrencyPriority(); const float BPriority = B.GetConcurrencyPriority(); // If sounds share the same priority, newer sounds will be sorted last to avoid volume ping-ponging if (FMath::IsNearlyEqual(APriority, BPriority, UE_KINDA_SMALL_NUMBER)) { return A.GetPlayOrder() < B.GetPlayOrder(); } return APriority < BPriority; } } return true; } }
405 Вызывает ActiveSounds.Sort(FCompareActiveSounds(Settings.VolumeScaleMode))
407 Цикл — for (int32 i = 0; i < ActiveSounds.Num(); ++i)
409   Объявляет — FActiveSound* ActiveSound = ActiveSounds[i];
411   Если (FConcurrencySoundData* SoundData = ActiveSound->ConcurrencyGroupData.Find(GetGroupID()))
413     Записывает в SoundData->Generation значение i
414     Объявляет — const float GenerationDelta = static_cast<float>(ActiveSounds.Num() - SoundData->Generation) - 1.0f;
415     Объявляет — const float NewTargetVolume = FMath::Clamp(FMath::Pow(Settings.GetVolumeScale(), GenerationDelta), 0.0f, 1.0f);
418     Объявляет — const float AttackTime = NewActiveSound == ActiveSound ? 0.0f : Settings.VolumeScaleAttackTime;
420     Если (!FMath::IsNearlyEqual(AttackTime, SoundData->GetLerpTime()) || !FMath::IsNearlyEqual(SoundData->GetTargetVolume(), NewTargetVolume, ConcurrencyMinVolumeScaleCVar))
422       Вызывает SoundConcurrencyPrivate::SetSoundDataTarget(*ActiveSound, *SoundData, NewTargetVolume, AttackTime)
```

<a id="sym-1352426"></a>

## FConcurrencyGroup::UpdateGeneration::FCompareActiveSounds::FCompareActiveSounds

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 360 · function

```
FConcurrencyGroup::UpdateGeneration::FCompareActiveSounds::FCompareActiveSounds(EConcurrencyVolumeScaleMode InScaleMode)
```

AST · строки 360–363

```
361 Инициализирует — : ScaleMode(InScaleMode)
362 Пустое тело функции.
```

<a id="sym-1352427"></a>

## FConcurrencyGroup::UpdateGeneration::FCompareActiveSounds::operator ()

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 365 · function

```
bool FConcurrencyGroup::UpdateGeneration::FCompareActiveSounds::operator ()(const FActiveSound & A,const FActiveSound & B) const
```

AST · строки 365–402

```
367 Выбор ветви — switch(ScaleMode)
369   Ветка EConcurrencyVolumeScaleMode::Distance
371     Объявляет — float DistSqA = 0.0f;
372     Объявляет — float DistSqB = 0.0f;
373     Вызывает A.AudioDevice->GetDistanceSquaredToNearestListener(A.LastLocation, DistSqA)
374     Вызывает B.AudioDevice->GetDistanceSquaredToNearestListener(B.LastLocation, DistSqB)
377     Если (FMath::IsNearlyEqual(DistSqA, DistSqB, UE_KINDA_SMALL_NUMBER))
379       Возвращает A.GetPlayOrder() < B.GetPlayOrder()
382     Возвращает DistSqA > DistSqB
385   Ветка EConcurrencyVolumeScaleMode::Priority
388     Объявляет — const float APriority = A.GetConcurrencyPriority();
389     Объявляет — const float BPriority = B.GetConcurrencyPriority();
392     Если (FMath::IsNearlyEqual(APriority, BPriority, UE_KINDA_SMALL_NUMBER))
394       Возвращает A.GetPlayOrder() < B.GetPlayOrder()
397     Возвращает APriority < BPriority
401 Возвращает true
```

<a id="sym-1352428"></a>

## FConcurrencyGroup::CullSoundsDueToMaxConcurrency

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 428 · function

```
void FConcurrencyGroup::CullSoundsDueToMaxConcurrency()
```

AST с фрагментами · строки 428–509

```
432 Если (ActiveSounds.Num() <= Settings.GetMaxCount())
434   Завершает вызов без значения
439 Операция — struct FCompareActiveSounds { EMaxConcurrentResolutionRule::Type ResolutionRule; FCompareActiveSounds(EMaxConcurrentResolutionRule::Type InResolutionRule) : ResolutionRule(InResolutionRule) { } FORCEINLINE bool operator()(const FActiveSound& A, const FActiveSound& B) const { switch (ResolutionRule) { case EMaxConcurrentResolutionRule::StopQuietest: { // If sounds share the same volume, newer sounds will be sorted first to avoid loop realization ping-ponging if (FMath::IsNearlyEqual(A.VolumeConcurrency, B.VolumeConcurrency, UE_KINDA_SMALL_NUMBER)) { return A.GetPlayOrder() > B.GetPlayOrder(); } return A.VolumeConcurrency < B.VolumeConcurrency; } case EMaxConcurrentResolutionRule::StopLowestPriority: case EMaxConcurrentResolutionRule::StopLowestPriorityThenPreventNew: { // Ensures sounds set to always play are sorted above those that aren't, but are sorted appropriately between one another const float APriority = A.GetConcurrencyPriority(); const float BPriority = B.GetConcurrencyPriority(); if (!FMath::IsNearlyEqual(APriority, BPriority, UE_KINDA_SMALL_NUMBER)) { return APriority < BPriority; } // Newer sounds pushed forward in sort to make them more likely to be culled if PreventNew return ResolutionRule == EMaxConcurrentResolutionRule::StopLowestPriorityThenPreventNew ? A.GetPlayOrder() > B.GetPlayOrder() : A.GetPlayOrder() < B.GetPlayOrder(); } default: case EMaxConcurrentResolutionRule::PreventNew: case EMaxConcurrentResolutionRule::StopOldest: case EMaxConcurrentResolutionRule::StopFarthestThenPreventNew: case EMaxConcurrentResolutionRule::StopFarthestThenOldest: { static_assert(static_cast<int32>(EMaxConcurrentResolutionRule::Count) == 7, "Possible Missing EMaxConcurrentResolutionRule switch case coverage"); return true; } } } }
494 Вызывает ActiveSounds.Sort(FCompareActiveSounds(Settings.ResolutionRule))
498 Объявляет — const int32 NumSoundsToStop = ActiveSounds.Num() - Settings.GetMaxCount();
500 Вызывает check(NumSoundsToStop > 0)
501 Цикл — for (int32 i = 0; i < ActiveSounds.Num(); ++i)
503   Объявляет — FActiveSound* ActiveSound = ActiveSounds[i];
504   Вызывает check(ActiveSound)
506   Объявляет — const bool bShouldStop = i < NumSoundsToStop;
507   Записывает в ActiveSound->bShouldStopDueToMaxConcurrency значение bShouldStop
```

<a id="sym-1352429"></a>

## FConcurrencyGroup::CullSoundsDueToMaxConcurrency::FCompareActiveSounds::FCompareActiveSounds

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 443 · function

```
FConcurrencyGroup::CullSoundsDueToMaxConcurrency::FCompareActiveSounds::FCompareActiveSounds(EMaxConcurrentResolutionRule::Type InResolutionRule)
```

AST · строки 443–446

```
444 Инициализирует — : ResolutionRule(InResolutionRule)
445 Пустое тело функции.
```

<a id="sym-1352430"></a>

## FConcurrencyGroup::CullSoundsDueToMaxConcurrency::FCompareActiveSounds::operator ()

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 448 · function

```
bool FConcurrencyGroup::CullSoundsDueToMaxConcurrency::FCompareActiveSounds::operator ()(const FActiveSound & A,const FActiveSound & B) const
```

AST · строки 448–491

```
450 Выбор ветви — switch (ResolutionRule)
452   Ветка EMaxConcurrentResolutionRule::StopQuietest
455     Если (FMath::IsNearlyEqual(A.VolumeConcurrency, B.VolumeConcurrency, UE_KINDA_SMALL_NUMBER))
457       Возвращает A.GetPlayOrder() > B.GetPlayOrder()
459     Возвращает A.VolumeConcurrency < B.VolumeConcurrency
462   Ветка EMaxConcurrentResolutionRule::StopLowestPriority
463   Ветка EMaxConcurrentResolutionRule::StopLowestPriorityThenPreventNew
466     Объявляет — const float APriority = A.GetConcurrencyPriority();
467     Объявляет — const float BPriority = B.GetConcurrencyPriority();
469     Если (!FMath::IsNearlyEqual(APriority, BPriority, UE_KINDA_SMALL_NUMBER))
471       Возвращает APriority < BPriority
475     Возвращает ResolutionRule == EMaxConcurrentResolutionRule::StopLowestPriorityThenPreventNew ? A.GetPlayOrder() > B.GetPlayOrder() : A.GetPlayOrder() < B.GetPlayOrder()
480   Ветка default
481   Ветка EMaxConcurrentResolutionRule::PreventNew
482   Ветка EMaxConcurrentResolutionRule::StopOldest
483   Ветка EMaxConcurrentResolutionRule::StopFarthestThenPreventNew
484   Ветка EMaxConcurrentResolutionRule::StopFarthestThenOldest
486     Операция — static_assert(static_cast<int32>(EMaxConcurrentResolutionRule::Count) == 7, "Possible Missing EMaxConcurrentResolutionRule switch case coverage");
488     Возвращает true
```

<a id="sym-1352431"></a>

## FConcurrencyGroup::CanPlaySoundNow

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 511 · function

```
bool FConcurrencyGroup::CanPlaySoundNow(float InCurrentTime) const
```

AST · строки 511–523

```
513 Если (Settings.RetriggerTime > 0.0f)
515   Объявляет — const float DeltaTime = InCurrentTime - LastTimePlayed;
516   Если (DeltaTime < Settings.RetriggerTime)
518     Вызывает UE_LOGF(LogAudioConcurrency, VeryVerbose, "Rejected Sound for Group ID (%d) with DeltaTime: %.2f", GroupID, DeltaTime)
519     Возвращает false
522 Возвращает true
```

<a id="sym-1352432"></a>

## FSoundConcurrencyManager::FSoundConcurrencyManager

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 525 · function

```
FSoundConcurrencyManager::FSoundConcurrencyManager(class FAudioDevice * InAudioDevice)
```

AST · строки 525–528

```
526 Инициализирует — : AudioDevice(InAudioDevice)
527 Пустое тело функции.
```

<a id="sym-1352433"></a>

## FSoundConcurrencyManager::~FSoundConcurrencyManager

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 530 · function

```
FSoundConcurrencyManager::~FSoundConcurrencyManager()
```

AST · строки 530–532

```
531 Пустое тело функции.
```

<a id="sym-1352434"></a>

## FSoundConcurrencyManager::CreateNewGroupsFromHandles

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 534 · function

```
void FSoundConcurrencyManager::CreateNewGroupsFromHandles(const FActiveSound & NewActiveSound,const TArray<FConcurrencyHandle> & ConcurrencyHandles,TArray<FConcurrencyGroup * > & OutGroupsToApply)
```

AST · строки 534–615

```
540 Перебор — for (const FConcurrencyHandle& ConcurrencyHandle : ConcurrencyHandles)
542   Выбор ветви — switch (ConcurrencyHandle.GetMode(NewActiveSound))
544     Ветка EConcurrencyMode::Group
546       Если (!ConcurrencyMap.Contains(ConcurrencyHandle.ObjectID))
548         Объявляет — FConcurrencyGroup& ConcurrencyGroup = CreateNewConcurrencyGroup(ConcurrencyHandle);
549         Вызывает ConcurrencyMap.Add(ConcurrencyHandle.ObjectID, ConcurrencyGroup.GetGroupID())
550         Вызывает OutGroupsToApply.Add(&ConcurrencyGroup)
553       Выходит из ближайшего цикла или switch — break;
555     Ветка EConcurrencyMode::Owner
557       Объявляет — const FSoundOwnerObjectID OwnerObjectID = NewActiveSound.GetOwnerID();
558       Если (FOwnerConcurrencyMapEntry* ConcurrencyEntry = OwnerConcurrencyMap.Find(OwnerObjectID))
560         Если (!ConcurrencyEntry->ConcurrencyObjectToConcurrencyGroup.Contains(ConcurrencyHandle.ObjectID))
562           Объявляет — FConcurrencyGroup& ConcurrencyGroup = CreateNewConcurrencyGroup(ConcurrencyHandle);
563           Вызывает ConcurrencyEntry->ConcurrencyObjectToConcurrencyGroup.Add(ConcurrencyHandle.ObjectID, ConcurrencyGroup.GetGroupID())
564           Вызывает OutGroupsToApply.Add(&ConcurrencyGroup)
567       Иначе
569         Объявляет — FConcurrencyGroup& ConcurrencyGroup = CreateNewConcurrencyGroup(ConcurrencyHandle);
570         Вызывает OwnerConcurrencyMap.Emplace(OwnerObjectID, FOwnerConcurrencyMapEntry(ConcurrencyHandle.ObjectID, ConcurrencyGroup.GetGroupID()))
571         Вызывает OutGroupsToApply.Add(&ConcurrencyGroup)
574       Выходит из ближайшего цикла или switch — break;
576     Ветка EConcurrencyMode::OwnerPerSound
578       Объявляет — USoundBase* Sound = NewActiveSound.GetSound();
579       Вызывает check(Sound)
581       Объявляет — const FSoundObjectID SoundObjectID = static_cast<FSoundObjectID>(Sound->GetUniqueID());
582       Объявляет — const FSoundOwnerObjectID OwnerObjectID = NewActiveSound.GetOwnerID();
584       Если (FSoundInstanceEntry* InstanceEntry = OwnerPerSoundConcurrencyMap.Find(OwnerObjectID))
586         Если (!InstanceEntry->SoundInstanceToConcurrencyGroup.Contains(SoundObjectID))
588           Объявляет — FConcurrencyGroup& ConcurrencyGroup = CreateNewConcurrencyGroup(ConcurrencyHandle);
589           Вызывает InstanceEntry->SoundInstanceToConcurrencyGroup.Add(SoundObjectID, ConcurrencyGroup.GetGroupID())
590           Вызывает OutGroupsToApply.Add(&ConcurrencyGroup)
593       Иначе
595         Объявляет — FConcurrencyGroup& ConcurrencyGroup = CreateNewConcurrencyGroup(ConcurrencyHandle);
596         Вызывает OwnerPerSoundConcurrencyMap.Emplace(OwnerObjectID, FSoundInstanceEntry(SoundObjectID, ConcurrencyGroup.GetGroupID()))
597         Вызывает OutGroupsToApply.Add(&ConcurrencyGroup)
600       Выходит из ближайшего цикла или switch — break;
602     Ветка EConcurrencyMode::Sound
604       Объявляет — const FSoundObjectID SoundObjectID = NewActiveSound.GetSound()->GetUniqueID();
605       Если (!SoundObjectToConcurrencyGroup.Contains(SoundObjectID))
607         Объявляет — FConcurrencyGroup& ConcurrencyGroup = CreateNewConcurrencyGroup(ConcurrencyHandle);
608         Вызывает SoundObjectToConcurrencyGroup.Add(SoundObjectID, ConcurrencyGroup.GetGroupID())
609         Вызывает OutGroupsToApply.Add(&ConcurrencyGroup)
612       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1352435"></a>

## FSoundConcurrencyManager::CreateNewActiveSound

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 617 · function

```
FActiveSound * FSoundConcurrencyManager::CreateNewActiveSound(const FActiveSound & NewActiveSound,bool bIsRetriggering)
```

AST · строки 617–643

```
619 Вызывает check(NewActiveSound.GetSound())
620 Вызывает check(IsInAudioThread())
623 Объявляет — TArray<FConcurrencyHandle> ConcurrencyHandles;
624 Вызывает NewActiveSound.GetConcurrencyHandles(ConcurrencyHandles)
627 Если (!ConcurrencyHandles.Num())
629   Объявляет — FActiveSound* ActiveSound = new FActiveSound(NewActiveSound);
630   Записывает в ActiveSound->PlaybackTimeNonVirtualized значение 0.0f
631   Вызывает ActiveSound->SetAudioDevice(AudioDevice)
632   Возвращает ActiveSound
635 Ветка препроцессора — #if !UE_BUILD_SHIPPING
636   Перебор — for (const FConcurrencyHandle& ConcurrencyHandle : ConcurrencyHandles)
638     Вызывает check(ConcurrencyHandle.Settings.GetMaxCount() > 0)
642 Возвращает EvaluateConcurrency(NewActiveSound, ConcurrencyHandles, bIsRetriggering)
```

<a id="sym-1352436"></a>

## FSoundConcurrencyManager::CreateNewConcurrencyGroup

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 645 · function

```
FConcurrencyGroup & FSoundConcurrencyManager::CreateNewConcurrencyGroup(const FConcurrencyHandle & ConcurrencyHandle)
```

Границы Ctags · строки 645–652

```
648 Объявляет — FConcurrencyGroupID GroupID = FConcurrencyGroup::GenerateNewID();
649 Вызывает ConcurrencyGroups.Emplace(GroupID, new FConcurrencyGroup(GroupID, ConcurrencyHandle))
651 Возвращает *ConcurrencyGroups.FindRef(GroupID)
```

<a id="sym-1352437"></a>

## FSoundConcurrencyManager::CanPlaySound

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 654 · function

```
FConcurrencyGroup * FSoundConcurrencyManager::CanPlaySound(const FActiveSound & NewActiveSound,const FConcurrencyGroupID GroupID,TArray<FActiveSound * > & OutSoundsToEvict,bool bIsRetriggering)
```

AST · строки 654–697

```
656 Вызывает check(GroupID != 0)
657 Объявляет — FConcurrencyGroup* ConcurrencyGroup = ConcurrencyGroups.FindRef(GroupID);
658 Если (!ConcurrencyGroup)
660   Вызывает UE_LOGF(LogAudioConcurrency, Warning, "Attempting to add active sound '%ls' (owner '%ls') to invalid concurrency group.", NewActiveSound.GetSound() ? *NewActiveSound.GetSound()->GetFullName() : TEXT("Unset"), *NewActiveSound.GetOwnerName())
663   Возвращает nullptr
667 Объявляет — const float CurrentTime = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64());
668 Если (!ConcurrencyGroup->CanPlaySoundNow(CurrentTime))
670   Возвращает nullptr
674 Вызывает ConcurrencyGroup->SetLastTimePlayed(CurrentTime)
678 Если ( !ConcurrencyGroup->GetSettings().IsEvictionSupported() )
680   Возвращает ConcurrencyGroup
683 Если (ConcurrencyGroup->IsFull())
686   Если (FActiveSound* SoundToEvict = GetEvictableSound(NewActiveSound, *ConcurrencyGroup, bIsRetriggering))
688     Вызывает OutSoundsToEvict.AddUnique(SoundToEvict)
690   Иначе
692     Возвращает nullptr
696 Возвращает ConcurrencyGroup
```

<a id="sym-1352438"></a>

## FSoundConcurrencyManager::GetEvictableSound

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 699 · function

```
FActiveSound * FSoundConcurrencyManager::GetEvictableSound(const FActiveSound & NewActiveSound,const FConcurrencyGroup & ConcurrencyGroup,bool bIsRetriggering)
```

AST · строки 699–741

```
701 Вызывает check(ConcurrencyGroup.IsFull())
703 Объявляет — const EMaxConcurrentResolutionRule::Type Rule = ConcurrencyGroup.GetSettings().ResolutionRule;
704 Выбор ветви — switch (Rule)
706   Ветка EMaxConcurrentResolutionRule::PreventNew
708     Возвращает nullptr
711   Ветка EMaxConcurrentResolutionRule::StopOldest
713     Возвращает GetEvictableSoundStopOldest(NewActiveSound, ConcurrencyGroup, bIsRetriggering)
717   Ветка EMaxConcurrentResolutionRule::StopFarthestThenPreventNew
718   Ветка EMaxConcurrentResolutionRule::StopFarthestThenOldest
720     Возвращает GetEvictableSoundStopFarthest(NewActiveSound, ConcurrencyGroup, bIsRetriggering)
725   Ветка EMaxConcurrentResolutionRule::StopLowestPriority
726   Ветка EMaxConcurrentResolutionRule::StopLowestPriorityThenPreventNew
727   Ветка EMaxConcurrentResolutionRule::StopQuietest
729     Возвращает nullptr
732   Ветка default
734     Операция — static_assert(static_cast<int32>(EMaxConcurrentResolutionRule::Count) == 7, "Possible Missing EMaxConcurrentResolutionRule switch case coverage");
737     Выходит из ближайшего цикла или switch — break;
740 Возвращает nullptr
```

<a id="sym-1352439"></a>

## FSoundConcurrencyManager::GetEvictableSoundStopOldest

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 743 · function

```
FActiveSound * FSoundConcurrencyManager::GetEvictableSoundStopOldest(const FActiveSound & NewActiveSound,const FConcurrencyGroup & ConcurrencyGroup,bool bIsRetriggering) const
```

AST · строки 743–762

```
745 Объявляет — FActiveSound* EvictableSound = nullptr;
746 Объявляет — const TArray<FActiveSound*>& ActiveSounds = ConcurrencyGroup.GetActiveSounds();
747 Перебор — for (FActiveSound* ActiveSound : ActiveSounds)
749   Если (EvictableSound == nullptr || ActiveSound->PlaybackTime > EvictableSound->PlaybackTime)
751     Записывает в EvictableSound значение ActiveSound
756 Если (bIsRetriggering && EvictableSound && NewActiveSound.PlaybackTime > EvictableSound->PlaybackTime)
758   Возвращает nullptr
761 Возвращает EvictableSound
```

<a id="sym-1352440"></a>

## FSoundConcurrencyManager::GetEvictableSoundStopFarthest

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 764 · function

```
FActiveSound * FSoundConcurrencyManager::GetEvictableSoundStopFarthest(const FActiveSound & NewActiveSound,const FConcurrencyGroup & ConcurrencyGroup,bool bIsRetriggering) const
```

AST · строки 764–816

```
766 Объявляет — const EMaxConcurrentResolutionRule::Type Rule = ConcurrencyGroup.GetSettings().ResolutionRule;
769 Объявляет — float MinDistanceSquared = FMath::Max(ConcurrencyMinDistanceDeltaCVar, 0.0f);
770 Обновляет MinDistanceSquared операцией *= с MinDistanceSquared
772 Вызывает check(AudioDevice)
773 Объявляет — float DistanceToStopSoundSq = 0.0f;
774 Объявляет — const bool bAllowAttenuationOverrides = true;
775 Объявляет — int32 ClosestListenerIndex = AudioDevice->FindClosestListenerIndex(NewActiveSound.Transform.GetTranslation(), DistanceToStopSoundSq, bAllowAttenuationOverrides);
777 Объявляет — FActiveSound* EvictableSound = nullptr;
778 Объявляет — const TArray<FActiveSound*>& ActiveSounds = ConcurrencyGroup.GetActiveSounds();
779 Перебор — for (FActiveSound* ActiveSound : ActiveSounds)
781   Вызывает check(ActiveSound)
783   Объявляет — float DistanceToActiveSoundSq;
784   Записывает в ClosestListenerIndex значение AudioDevice->FindClosestListenerIndex(ActiveSound->Transform.GetTranslation(), DistanceToActiveSoundSq, bAllowAttenuationOverrides)
788   Если (DistanceToActiveSoundSq > (DistanceToStopSoundSq + MinDistanceSquared))
790     Записывает в DistanceToStopSoundSq значение DistanceToActiveSoundSq
791     Записывает в EvictableSound значение ActiveSound
792     Переходит к следующей итерации — continue;
796   Если (Rule == EMaxConcurrentResolutionRule::StopFarthestThenOldest)
798     Объявляет — const bool bIsSameDistance = FMath::Abs(DistanceToActiveSoundSq - DistanceToStopSoundSq) <= MinDistanceSquared;
799     Если (bIsSameDistance)
801       Объявляет — const bool bIsOlderThanChosen = EvictableSound == nullptr || ActiveSound->PlaybackTime > EvictableSound->PlaybackTime;
802       Если (bIsOlderThanChosen)
805         Если (!bIsRetriggering || ActiveSound->PlaybackTime > NewActiveSound.PlaybackTime)
807           Записывает в DistanceToStopSoundSq значение DistanceToActiveSoundSq
808           Записывает в EvictableSound значение ActiveSound
815 Возвращает EvictableSound
```

<a id="sym-1352441"></a>

## FSoundConcurrencyManager::EvaluateConcurrency

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 818 · function

```
FActiveSound * FSoundConcurrencyManager::EvaluateConcurrency(const FActiveSound & NewActiveSound,TArray<FConcurrencyHandle> & ConcurrencyHandles,bool bIsRetriggering)
```

AST · строки 818–899

```
820 Вызывает check(NewActiveSound.GetSound())
822 Объявляет — TArray<FActiveSound*> SoundsToEvict;
823 Объявляет — TArray<FConcurrencyGroup*> GroupsToApply;
825 Перебор — for (const FConcurrencyHandle& ConcurrencyHandle : ConcurrencyHandles)
827   Выбор ветви — switch (ConcurrencyHandle.GetMode(NewActiveSound))
829     Ветка EConcurrencyMode::Group
831       Если (FConcurrencyGroupID* ConcurrencyGroupID = ConcurrencyMap.Find(ConcurrencyHandle.ObjectID))
833         Объявляет — FConcurrencyGroup* ConcurrencyGroup = CanPlaySound(NewActiveSound, *ConcurrencyGroupID, SoundsToEvict, bIsRetriggering);
834         Если (!ConcurrencyGroup)
836           Возвращает nullptr
838         Вызывает GroupsToApply.Add(ConcurrencyGroup)
841       Выходит из ближайшего цикла или switch — break;
843     Ветка EConcurrencyMode::Owner
845       Если (FOwnerConcurrencyMapEntry* ConcurrencyEntry = OwnerConcurrencyMap.Find(NewActiveSound.GetOwnerID()))
847         Если (FConcurrencyGroupID* ConcurrencyGroupID = ConcurrencyEntry->ConcurrencyObjectToConcurrencyGroup.Find(ConcurrencyHandle.ObjectID))
849           Объявляет — FConcurrencyGroup* ConcurrencyGroup = CanPlaySound(NewActiveSound, *ConcurrencyGroupID, SoundsToEvict, bIsRetriggering);
850           Если (!ConcurrencyGroup)
852             Возвращает nullptr
854           Вызывает GroupsToApply.Add(ConcurrencyGroup)
858       Выходит из ближайшего цикла или switch — break;
860     Ветка EConcurrencyMode::OwnerPerSound
862       Объявляет — const uint32 OwnerObjectID = NewActiveSound.GetOwnerID();
863       Если (FSoundInstanceEntry* InstanceEntry = OwnerPerSoundConcurrencyMap.Find(OwnerObjectID))
865         Объявляет — USoundBase* Sound = NewActiveSound.GetSound();
866         Вызывает check(Sound)
867         Если (FConcurrencyGroupID* ConcurrencyGroupID = InstanceEntry->SoundInstanceToConcurrencyGroup.Find(Sound->GetUniqueID()))
869           Объявляет — FConcurrencyGroup* ConcurrencyGroup = CanPlaySound(NewActiveSound, *ConcurrencyGroupID, SoundsToEvict, bIsRetriggering);
870           Если (!ConcurrencyGroup)
872             Возвращает nullptr
874           Вызывает GroupsToApply.Add(ConcurrencyGroup)
878       Выходит из ближайшего цикла или switch — break;
880     Ветка EConcurrencyMode::Sound
882       Объявляет — const FSoundObjectID SoundObjectID = NewActiveSound.GetSound()->GetUniqueID();
883       Если (FConcurrencyGroupID* ConcurrencyGroupID = SoundObjectToConcurrencyGroup.Find(SoundObjectID))
885         Объявляет — FConcurrencyGroup* ConcurrencyGroup = CanPlaySound(NewActiveSound, *ConcurrencyGroupID, SoundsToEvict, bIsRetriggering);
886         Если (!ConcurrencyGroup)
888           Возвращает nullptr
890         Вызывает GroupsToApply.Add(ConcurrencyGroup)
893       Выходит из ближайшего цикла или switch — break;
897 Вызывает CreateNewGroupsFromHandles(NewActiveSound, ConcurrencyHandles, GroupsToApply)
898 Возвращает CreateAndEvictActiveSounds(NewActiveSound, GroupsToApply, SoundsToEvict)
```

<a id="sym-1352442"></a>

## FSoundConcurrencyManager::CreateAndEvictActiveSounds

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 901 · function

```
FActiveSound * FSoundConcurrencyManager::CreateAndEvictActiveSounds(const FActiveSound & NewActiveSound,const TArray<FConcurrencyGroup * > & GroupsToApply,const TArray<FActiveSound * > & SoundsToEvict)
```

AST · строки 901–989

```
904 Объявляет — FActiveSound* ActiveSound = new FActiveSound(NewActiveSound);
905 Вызывает ActiveSound->SetAudioDevice(AudioDevice)
906 Вызывает check(AudioDevice == ActiveSound->AudioDevice)
908 Объявляет — bool bTrackConcurrencyVolume = false;
909 Перебор — for (FConcurrencyGroup* ConcurrencyGroup : GroupsToApply)
911   Вызывает check(ConcurrencyGroup)
913   Объявляет — const FSoundConcurrencySettings& Settings = ConcurrencyGroup->GetSettings();
914   Если (Settings.VolumeScaleMode == EConcurrencyVolumeScaleMode::Default)
916     Объявляет — const float Volume = Settings.GetVolumeScale();
917     Если (!FMath::IsNearlyEqual(Volume, 1.0f))
919       Вызывает check(Volume >= 0.0f)
920       Объявляет — const int32 NextGeneration = ConcurrencyGroup->GetNextGeneration();
924       Объявляет — const TArray<FActiveSound*>& ActiveSounds = ConcurrencyGroup->GetActiveSounds();
925       Перебор — for (FActiveSound* OtherSound : ActiveSounds)
927         Вызывает check(OtherSound)
929         Объявляет — FConcurrencySoundData& OtherSoundData = OtherSound->ConcurrencyGroupData.FindChecked(ConcurrencyGroup->GetGroupID());
930         Объявляет — const float ActiveSoundGeneration = static_cast<float>(OtherSoundData.Generation);
931         Объявляет — const float GenerationDelta = NextGeneration - ActiveSoundGeneration;
932         Объявляет — const float NewTargetVolume = FMath::Pow(Volume, GenerationDelta);
935         Если (Settings.bVolumeScaleCanRelease && OtherSoundData.GetTargetVolume() < NewTargetVolume)
937           Переходит к следующей итерации — continue;
940         Вызывает SoundConcurrencyPrivate::SetSoundDataTarget(*OtherSound, OtherSoundData, NewTargetVolume, Settings.VolumeScaleAttackTime)
946   Если (ConcurrencyGroup->GetSettings().ResolutionRule == EMaxConcurrentResolutionRule::StopQuietest)
948     Записывает в bTrackConcurrencyVolume значение true
952   Вызывает ConcurrencyGroup->AddActiveSound(*ActiveSound)
955 Если (!bTrackConcurrencyVolume)
957   Записывает в ActiveSound->VolumeConcurrency значение -1.0f
961 Перебор — for (FActiveSound* SoundToEvict : SoundsToEvict)
963   Вызывает check(SoundToEvict)
964   Вызывает check(AudioDevice == SoundToEvict->AudioDevice)
968   Вызывает RemoveActiveSound(*SoundToEvict)
970   Если (SoundToEvict->FadeOut == FActiveSound::EFadeOut::Concurrency)
972     Переходит к следующей итерации — continue;
975   Если (AudioDevice->IsPendingStop(SoundToEvict))
977     Переходит к следующей итерации — continue;
980   Если (SoundToEvict->GetSound())
982     Вызывает UE_LOGF(LogAudioConcurrency, VeryVerbose, "Evicting Sound %ls due to concurrency", *(SoundToEvict->GetSound()->GetName()))
985   Вызывает StopDueToVoiceStealing(*SoundToEvict)
988 Возвращает ActiveSound
```

<a id="sym-1352443"></a>

## FSoundConcurrencyManager::RemoveActiveSound

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 991 · function

```
void FSoundConcurrencyManager::RemoveActiveSound(FActiveSound & ActiveSound)
```

AST · строки 991–1064

```
993 Вызывает check(IsInAudioThread())
996 Перебор — for (const TPair<FConcurrencyGroupID, FConcurrencySoundData>& SoundDataPair : ActiveSound.ConcurrencyGroupData)
998   Объявляет — const FConcurrencyGroupID ConcurrencyGroupID = SoundDataPair.Key;
999   Объявляет — FConcurrencyGroup* ConcurrencyGroup = ConcurrencyGroups.FindRef(ConcurrencyGroupID);
1000   Если (!ConcurrencyGroup)
1002     Вызывает UE_LOGF(LogAudioConcurrency, Error, "Attempting to remove stopped sound '%ls' from inactive concurrency group.", ActiveSound.GetSound() ? *ActiveSound.GetSound()->GetName(): TEXT("Unset"))
1004     Переходит к следующей итерации — continue;
1007   Вызывает check(!ConcurrencyGroup->IsEmpty())
1008   Вызывает ConcurrencyGroup->RemoveActiveSound(ActiveSound)
1012   Если (ConcurrencyGroup->IsEmpty() && ConcurrencyGroup->GetSettings().RetriggerTime <= 0.0f)
1016     Объявляет — const FConcurrencyObjectID ConcurrencyObjectID = ConcurrencyGroup->GetObjectID();
1019     Вызывает ConcurrencyGroups.Remove(ConcurrencyGroupID)
1022     Вызывает ConcurrencyMap.Remove(ConcurrencyObjectID)
1025     Если (USoundBase* Sound = ActiveSound.GetSound())
1027       Объявляет — const FSoundOwnerObjectID ObjectID = Sound->GetUniqueID();
1028       Вызывает SoundObjectToConcurrencyGroup.Remove(ObjectID)
1032     Объявляет — const uint32 OwnerID = ActiveSound.GetOwnerID();
1033     Если (FOwnerConcurrencyMapEntry* OwnerEntry = OwnerConcurrencyMap.Find(OwnerID))
1035       Если (OwnerEntry->ConcurrencyObjectToConcurrencyGroup.Remove(ConcurrencyObjectID))
1037         Если (OwnerEntry->ConcurrencyObjectToConcurrencyGroup.Num() == 0)
1039           Вызывает OwnerConcurrencyMap.Remove(OwnerID)
1045     Если (FSoundInstanceEntry* InstanceEntry = OwnerPerSoundConcurrencyMap.Find(OwnerID))
1047       Если (USoundBase* Sound = ActiveSound.GetSound())
1049         Если (InstanceEntry->SoundInstanceToConcurrencyGroup.Remove(Sound->GetUniqueID()))
1051           Если (InstanceEntry->SoundInstanceToConcurrencyGroup.Num() == 0)
1053             Вызывает OwnerPerSoundConcurrencyMap.Remove(OwnerID)
1059     Операция — delete ConcurrencyGroup
1063 Вызывает ActiveSound.ConcurrencyGroupData.Reset()
```

<a id="sym-1352444"></a>

## FSoundConcurrencyManager::StopDueToVoiceStealing

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 1066 · function

```
void FSoundConcurrencyManager::StopDueToVoiceStealing(FActiveSound & ActiveSound)
```

AST · строки 1066–1104

```
1068 Вызывает check(ActiveSound.AudioDevice)
1070 Объявляет — float FadeOutDuration = 0.0f;
1071 Объявляет — bool bRequiresConcurrencyFade = ActiveSound.GetConcurrencyFadeDuration(FadeOutDuration);
1072 Если (bRequiresConcurrencyFade)
1074   Вызывает ActiveSound.AudioDevice->UnlinkActiveSoundFromComponent(ActiveSound)
1076 Иначе
1078   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1079     Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(ActiveSound, Audio::Trace::EventLog::ID::StopRequestConcurrency)
1082   Вызывает ActiveSound.AudioDevice->AddSoundToStop(&ActiveSound)
1085 Объявляет — const bool bDoRangeCheck = false;
1086 Объявляет — FAudioVirtualLoop VirtualLoop;
1087 Если (FAudioVirtualLoop::Virtualize(ActiveSound, bDoRangeCheck, VirtualLoop))
1089   Вызывает ActiveSound.ClearAudioComponent()
1090   Если (USoundBase* Sound = ActiveSound.GetSound())
1092     Вызывает UE_LOGF(LogAudioConcurrency, Verbose, "Playing ActiveSound %ls Virtualizing: Sound's voice stollen due to concurrency group maximum met.", *Sound->GetName())
1094   Вызывает ActiveSound.AudioDevice->AddVirtualLoop(VirtualLoop)
1098 Если (bRequiresConcurrencyFade)
1100   Записывает в ActiveSound.FadeOut значение FActiveSound::EFadeOut::Concurrency
1101   Вызывает ActiveSound.ComponentVolumeFader.StartFade(0.0f, FadeOutDuration, Audio::EFaderCurve::Logarithmic)
1102   Вызывает ActiveSound.ComponentVolumeFader.SetActiveDuration(FadeOutDuration)
```

<a id="sym-1352445"></a>

## FSoundConcurrencyManager::UpdateVolumeScaleGenerations

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 1106 · function

```
void FSoundConcurrencyManager::UpdateVolumeScaleGenerations()
```

AST · строки 1106–1114

```
1108 Вызывает check(IsInAudioThread())
1110 Перебор — for (auto& ConcurrencyGroupEntry : ConcurrencyGroups)
1112   Вызывает ConcurrencyGroupEntry.Value->UpdateGeneration()
```

<a id="sym-1352446"></a>

## FSoundConcurrencyManager::UpdateSoundsToCull

Source/Runtime/Engine/Private/SoundConcurrency.cpp, строка 1116 · function

```
void FSoundConcurrencyManager::UpdateSoundsToCull()
```

AST · строки 1116–1124

```
1118 Вызывает check(IsInAudioThread())
1120 Перебор — for (auto& ConcurrenyGroupEntry : ConcurrencyGroups)
1122   Вызывает ConcurrenyGroupEntry.Value->CullSoundsDueToMaxConcurrency()
```

<a id="sym-1352447"></a>

## USoundCue::USoundCue

Source/Runtime/Engine/Private/SoundCue.cpp, строка 36 · function

```
USoundCue::USoundCue(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–44

```
37 Инициализирует — : Super(ObjectInitializer)
39 Записывает в VolumeMultiplier значение 0.75f
40 Записывает в PitchMultiplier значение 1.0f
41 Записывает в SubtitlePriority значение DEFAULT_SUBTITLE_PRIORITY
42 Записывает в CookedQualityIndex значение INDEX_NONE
43 Записывает в bIsRetainingAudio значение false
```

<a id="sym-1352448"></a>

## USoundCue::PostInitProperties

Source/Runtime/Engine/Private/SoundCue.cpp, строка 47 · function

```
void USoundCue::PostInitProperties()
```

AST · строки 47–56

```
49 Вызывает Super::PostInitProperties()
50 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
52   Вызывает CreateGraph()
55 Вызывает CacheAggregateValues()
```

<a id="sym-1352449"></a>

## USoundCue::AddReferencedObjects

Source/Runtime/Engine/Private/SoundCue.cpp, строка 58 · function

```
void USoundCue::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 58–65

```
60 Объявляет — USoundCue* This = CastChecked<USoundCue>(InThis);
62 Вызывает Collector.AddReferencedObject(This->SoundCueGraph, This)
64 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1352450"></a>

## USoundCue::CacheAggregateValues

Source/Runtime/Engine/Private/SoundCue.cpp, строка 68 · function

```
void USoundCue::CacheAggregateValues()
```

AST · строки 68–92

```
70 Если (FirstNode)
72   Вызывает FirstNode->ConditionalPostLoad()
74   Если (GIsEditor)
76     Объявляет — const float NewDuration = FirstNode->GetDuration();
77     Ветка препроцессора — #if WITH_EDITOR
78       Если (!FMath::IsNearlyEqual(NewDuration, Duration) && FMath::IsNearlyZero(Duration))
80         Вызывает UE_LOGF(LogAudio, Display, "Cached duration for Sound Cue %ls was zero and has changed. Consider manually Re-saving the asset", *GetFullName())
83     Записывает в Duration значение NewDuration
86   Записывает в MaxDistance значение ComputeMaxDistance()
87   Записывает в bHasDelayNode значение FirstNode->HasDelayNode()
88   Записывает в bHasConcatenatorNode значение FirstNode->HasConcatenatorNode()
89   Записывает в bHasPlayWhenSilent значение FirstNode->IsPlayWhenSilent()
90   Записывает в bHasAttenuationNode значение FirstNode->HasAttenuationNode()
```

<a id="sym-1352451"></a>

## USoundCue::PrimeSoundCue

Source/Runtime/Engine/Private/SoundCue.cpp, строка 94 · function

```
void USoundCue::PrimeSoundCue()
```

AST · строки 94–100

```
96 Если (FirstNode != nullptr)
98   Вызывает FirstNode->PrimeChildWavePlayers(true)
```

<a id="sym-1352452"></a>

## USoundCue::RetainSoundCue

Source/Runtime/Engine/Private/SoundCue.cpp, строка 102 · function

```
void USoundCue::RetainSoundCue()
```

AST · строки 102–109

```
104 Если (FirstNode)
106   Вызывает FirstNode->RetainChildWavePlayers(true)
108 Записывает в bIsRetainingAudio значение true
```

<a id="sym-1352453"></a>

## USoundCue::ReleaseRetainedAudio

Source/Runtime/Engine/Private/SoundCue.cpp, строка 111 · function

```
void USoundCue::ReleaseRetainedAudio()
```

AST · строки 111–119

```
113 Если (FirstNode)
115   Вызывает FirstNode->ReleaseRetainerOnChildWavePlayers(true)
118 Записывает в bIsRetainingAudio значение false
```

<a id="sym-1352454"></a>

## USoundCue::CacheLoadingBehavior

Source/Runtime/Engine/Private/SoundCue.cpp, строка 121 · function

```
void USoundCue::CacheLoadingBehavior(ESoundWaveLoadingBehavior InBehavior)
```

AST · строки 121–127

```
123 Если (FirstNode)
125   Вызывает FirstNode->OverrideLoadingBehaviorOnChildWaves(true, InBehavior)
```

<a id="sym-1352455"></a>

## USoundCue::Serialize

Source/Runtime/Engine/Private/SoundCue.cpp, строка 129 · function

```
void USoundCue::Serialize(FStructuredArchive::FRecord Record)
```

AST с фрагментами · строки 129–174

```
131 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
134 Если (UnderlyingArchive.IsSaving() || UnderlyingArchive.IsCooking())
136   Записывает в Duration значение (FirstNode ? FirstNode->GetDuration() : 0.f)
137   Вызывает CacheAggregateValues()
140 Ветка препроцессора — #if WITH_EDITOR
142   Если (UnderlyingArchive.IsCooking() && UnderlyingArchive.IsSaving() && UnderlyingArchive.CookingTarget())
144     Если (const FPlatformAudioCookOverrides* Overrides = FPlatformCompressionUtilities::GetCookOverrides(*UnderlyingArchive.CookingTarget()->IniPlatformName()))
146       Объявляет — FScopeLock Lock(&EditorOnlyCs);
147       Записывает в CookedQualityIndex значение Overrides->SoundCueCookQualityIndex
148       Вызывает Super::Serialize(Record)
149       Записывает в CookedQualityIndex значение INDEX_NONE
152   Фрагмент с неоднозначным синтаксисом — else
155 Вызывает Super::Serialize(Record)
158 Если (UnderlyingArchive.UEVer() >= VER_UE4_COOKED_ASSETS_IN_EDITOR_SUPPORT)
160   Объявляет — FStripDataFlags StripFlags(Record.EnterField(TEXT("SoundCueStripFlags")));
161   Ветка препроцессора — #if WITH_EDITORONLY_DATA
162     Если (!StripFlags.IsEditorDataStripped())
164       Операция — Record << SA_VALUE(TEXT("SoundCueGraph"), SoundCueGraph)
168 Ветка препроцессора — #if WITH_EDITOR
169   Операция — else { Record << SA_VALUE(TEXT("SoundCueGraph"), SoundCueGraph); }
```

<a id="sym-1352456"></a>

## USoundCue::PostLoad

Source/Runtime/Engine/Private/SoundCue.cpp, строка 176 · function

```
void USoundCue::PostLoad()
```

AST с фрагментами · строки 176–253

```
178 Вызывает Super::PostLoad()
181 Ветка препроцессора — #if WITH_EDITOR
182   Если (GIsEditor && !GetOutermost()->HasAnyPackageFlags(PKG_FilterEditorOnly))
185     Если (ensure(SoundCueGraph))
187       Вызывает USoundCue::GetSoundCueAudioEditor()->RemoveNullNodes(this)
191     Перебор — for (USoundNode* SoundNode : AllNodes)
193       Если (USoundNodeAssetReferencer* AssetReferencerNode = Cast<USoundNodeAssetReferencer>(SoundNode))
195         Вызывает AssetReferencerNode->LoadAsset()
199   Фрагмент с неоднозначным синтаксисом — else
203 Вызывает UE_CLOGF(USoundCue::GetCachedQualityLevel() != CookedQualityIndex && CookedQualityIndex != INDEX_NONE, LogAudio, Verbose, "'%ls' is igoring Quality Setting '%ls'(%d) as it was cooked with '%ls'(%d)", *GetFullNameSafe(this), *GetDefault<UAudioSettings>()->FindQualityNameByIndex(USoundCue::GetCachedQualityLevel()), USoundCue::GetCachedQualityLevel(), *GetDefault<UAudioSettings>()->FindQualityNameByIndex(CookedQualityIndex), CookedQualityIndex )
212 Если (GEngine && *GEngine->GameUserSettingsClass)
214   Вызывает EvaluateNodes(false)
216 Иначе
218   Записывает в OnPostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddUObject(this, &USoundCue::OnPostEngineInit)
221 Вызывает CacheAggregateValues()
223 Объявляет — ESoundWaveLoadingBehavior SoundClassLoadingBehavior = ESoundWaveLoadingBehavior::Inherited;
225 Объявляет — USoundClass* CurrentSoundClass = GetSoundClass();
228 Цикл с условием — while (SoundClassLoadingBehavior == ESoundWaveLoadingBehavior::Inherited && CurrentSoundClass != nullptr)
230   Записывает в SoundClassLoadingBehavior значение CurrentSoundClass->Properties.LoadingBehavior
231   Записывает в CurrentSoundClass значение CurrentSoundClass->ParentClass
236 Если (!GIsEditor && SoundClassLoadingBehavior == ESoundWaveLoadingBehavior::RetainOnLoad)
238   Вызывает RetainSoundCue()
240 Иначе
240   Если (bPrimeOnLoad || (SoundClassLoadingBehavior == ESoundWaveLoadingBehavior::PrimeOnLoad) || (GIsEditor && (SoundClassLoadingBehavior == ESoundWaveLoadingBehavior::RetainOnLoad)) )
246     Вызывает PrimeSoundCue()
248   Иначе
248     Если (SoundClassLoadingBehavior == ESoundWaveLoadingBehavior::LoadOnDemand)
251       Вызывает CacheLoadingBehavior(SoundClassLoadingBehavior)
```

<a id="sym-1352457"></a>

## USoundCue::CanBeClusterRoot

Source/Runtime/Engine/Private/SoundCue.cpp, строка 255 · function

```
bool USoundCue::CanBeClusterRoot() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 255–258

```
257 Возвращает true
```

<a id="sym-1352458"></a>

## USoundCue::CanBeInCluster

Source/Runtime/Engine/Private/SoundCue.cpp, строка 260 · function

```
bool USoundCue::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 260–263

```
262 Возвращает true
```

<a id="sym-1352459"></a>

## USoundCue::OnPostEngineInit

Source/Runtime/Engine/Private/SoundCue.cpp, строка 265 · function

```
void USoundCue::OnPostEngineInit()
```

AST · строки 265–271

```
267 Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(OnPostEngineInitHandle)
268 Вызывает OnPostEngineInitHandle.Reset()
270 Вызывает EvaluateNodes(true)
```

<a id="sym-1352460"></a>

## USoundCue::EvaluateNodes

Source/Runtime/Engine/Private/SoundCue.cpp, строка 273 · function

```
void USoundCue::EvaluateNodes(bool bAddToRoot)
```

AST · строки 273–348

```
275 Вызывает CacheQualityLevel()
278 Объявляет — TFunction<void(USoundNode*)> EvaluateNodes_Internal = [&](USoundNode* SoundNode) { if (SoundNode == nullptr) { return; } if (USoundNodeAssetReferencer* AssetReferencerNode = Cast<USoundNodeAssetReferencer>(SoundNode)) { AssetReferencerNode->ConditionalPostLoad(); AssetReferencerNode->LoadAsset(bAddToRoot); } else if (USoundNodeQualityLevel* QualityLevelNode = Cast<USoundNodeQualityLevel>(SoundNode)) { if (QualityLevelNode->ChildNodes.IsValidIndex(CachedQualityLevel)) { EvaluateNodes_Internal(QualityLevelNode->ChildNodes[CachedQualityLevel]); } } else { for (USoundNode* ChildNode : SoundNode->ChildNodes) { EvaluateNodes_Internal(ChildNode); } } };
306 Объявляет — TFunction<void(USoundNode*)> LoadProceduralAssets = [&](USoundNode* SoundNode) { if (SoundNode == nullptr) { return; } if (USoundNodeAssetReferencer* AssetReferencerNode = Cast<USoundNodeAssetReferencer>(SoundNode)) { if (AssetReferencerNode->ContainsProceduralSoundReference()) { AssetReferencerNode->ConditionalPostLoad(); AssetReferencerNode->LoadAsset(bAddToRoot); } } else if (USoundNodeQualityLevel* QualityLevelNode = Cast<USoundNodeQualityLevel>(SoundNode)) { QualityLevelNode->LoadChildWavePlayers(bAddToRoot, /*bRecurse=*/true); } else { for (USoundNode* ChildNode : SoundNode->ChildNodes) { LoadProceduralAssets(ChildNode); } } };
335 Вызывает UE_CLOGF(CookedQualityIndex == INDEX_NONE, LogAudio, Verbose, "'%ls', DOING EvaluateNodes as we are *NOT* cooked", *GetName())
336 Вызывает UE_CLOGF(CookedQualityIndex != INDEX_NONE, LogAudio, Verbose, "'%ls', SKIPPING EvaluateNodes as we *ARE* cooked", *GetName())
338 Если (CookedQualityIndex == INDEX_NONE)
340   Вызывает EvaluateNodes_Internal(FirstNode)
342 Иначе
346   Вызывает LoadProceduralAssets(FirstNode)
```

<a id="sym-1352461"></a>

## USoundCue::EvaluateNodes::__anon1ce59ffe0102

Source/Runtime/Engine/Private/SoundCue.cpp, строка 279 · function

```
USoundCue::EvaluateNodes::__anon1ce59ffe0102(USoundNode* SoundNode)
```

Лямбда AST · строки 279–304

```
278 Захват лямбды — [&]
280 Если (SoundNode == nullptr)
282   Завершает вызов без значения
285 Если (USoundNodeAssetReferencer* AssetReferencerNode = Cast<USoundNodeAssetReferencer>(SoundNode))
287   Вызывает AssetReferencerNode->ConditionalPostLoad()
288   Вызывает AssetReferencerNode->LoadAsset(bAddToRoot)
290 Иначе
290   Если (USoundNodeQualityLevel* QualityLevelNode = Cast<USoundNodeQualityLevel>(SoundNode))
292     Если (QualityLevelNode->ChildNodes.IsValidIndex(CachedQualityLevel))
294       Вызывает EvaluateNodes_Internal(QualityLevelNode->ChildNodes[CachedQualityLevel])
297   Иначе
299     Перебор — for (USoundNode* ChildNode : SoundNode->ChildNodes)
301       Вызывает EvaluateNodes_Internal(ChildNode)
```

<a id="sym-1352462"></a>

## USoundCue::EvaluateNodes::__anon1ce59ffe0202

Source/Runtime/Engine/Private/SoundCue.cpp, строка 307 · function

```
USoundCue::EvaluateNodes::__anon1ce59ffe0202(USoundNode* SoundNode)
```

Лямбда AST · строки 307–332

```
306 Захват лямбды — [&]
308 Если (SoundNode == nullptr)
310   Завершает вызов без значения
313 Если (USoundNodeAssetReferencer* AssetReferencerNode = Cast<USoundNodeAssetReferencer>(SoundNode))
315   Если (AssetReferencerNode->ContainsProceduralSoundReference())
317     Вызывает AssetReferencerNode->ConditionalPostLoad()
318     Вызывает AssetReferencerNode->LoadAsset(bAddToRoot)
321 Иначе
321   Если (USoundNodeQualityLevel* QualityLevelNode = Cast<USoundNodeQualityLevel>(SoundNode))
323     Вызывает QualityLevelNode->LoadChildWavePlayers(bAddToRoot, /*bRecurse=*/true)
325   Иначе
327     Перебор — for (USoundNode* ChildNode : SoundNode->ChildNodes)
329       Вызывает LoadProceduralAssets(ChildNode)
```

<a id="sym-1352463"></a>

## USoundCue::CacheQualityLevel

Source/Runtime/Engine/Private/SoundCue.cpp, строка 350 · function

```
void USoundCue::CacheQualityLevel()
```

AST · строки 350–361

```
352 Если (CachedQualityLevel == -1)
355   Записывает в CachedQualityLevel значение FPlatformCompressionUtilities::GetQualityIndexOverrideForCurrentPlatform()
356   Если (CachedQualityLevel < 0)
358     Записывает в CachedQualityLevel значение GEngine->GetGameUserSettings()->GetAudioQualityLevel()
```

<a id="sym-1352464"></a>

## USoundCue::ComputeMaxDistance

Source/Runtime/Engine/Private/SoundCue.cpp, строка 363 · function

```
float USoundCue::ComputeMaxDistance() const
```

AST · строки 363–388

```
365 Объявляет — float OutMaxDistance = 0.0f;
366 Если (const FSoundAttenuationSettings* Settings = GetAttenuationSettingsToApply())
368   Если (!Settings->bAttenuate)
370     Возвращает FAudioDevice::GetMaxWorldDistance()
373   Записывает в OutMaxDistance значение FMath::Max(OutMaxDistance, Settings->GetMaxDimension())
376 Если (FirstNode)
378   Записывает в OutMaxDistance значение FMath::Max(OutMaxDistance, FirstNode->GetMaxDistance())
381 Если (OutMaxDistance > UE_KINDA_SMALL_NUMBER)
383   Возвращает OutMaxDistance
387 Возвращает USoundBase::GetMaxDistance()
```

<a id="sym-1352465"></a>

## USoundCue::RecursivelySetExcludeBranchCulling

Source/Runtime/Engine/Private/SoundCue.cpp, строка 393 · function

```
void USoundCue::RecursivelySetExcludeBranchCulling(USoundNode * CurrentNode)
```

AST · строки 393–408

```
395 Если (CurrentNode)
397   Объявляет — USoundNodeRandom* RandomNode = Cast<USoundNodeRandom>(CurrentNode);
398   Если (RandomNode)
400     Записывает в RandomNode->bSoundCueExcludedFromBranchCulling значение bExcludeFromRandomNodeBranchCulling
401     Вызывает RandomNode->MarkPackageDirty()
403   Перебор — for (USoundNode* ChildNode : CurrentNode->ChildNodes)
405     Вызывает RecursivelySetExcludeBranchCulling(ChildNode)
```

<a id="sym-1352466"></a>

## USoundCue::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundCue.cpp, строка 410 · function

```
void USoundCue::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 410–444

```
412 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
414 Если (PropertyChangedEvent.Property)
416   Цикл — for (TObjectIterator<UAudioComponent> It; It; ++It)
418     Если (It->Sound == this && It->IsActive())
421       Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_STRING_CHECKED(USoundCue, AttenuationOverrides))
423         Вызывает It->SetAttenuationOverrides(AttenuationOverrides)
425       Иначе
425         Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_STRING_CHECKED(USoundCue, bOverrideAttenuation))
427           Вызывает It->SetAttenuationOverrides(AttenuationOverrides)
428           Вызывает It->SetOverrideAttenuation(bOverrideAttenuation)
430         Иначе
432           Вызывает It->Stop()
433           Вызывает It->Play()
440   Вызывает RecursivelySetExcludeBranchCulling(FirstNode)
443 Вызывает CacheAggregateValues()
```

<a id="sym-1352467"></a>

## USoundCue::RecursiveFindAttenuation

Source/Runtime/Engine/Private/SoundCue.cpp, строка 447 · function

```
void USoundCue::RecursiveFindAttenuation(USoundNode * Node,TArray<USoundNodeAttenuation * > & OutNodes)
```

AST · строки 447–450

```
449 Вызывает RecursiveFindNode<USoundNodeAttenuation>( Node, OutNodes )
```

<a id="sym-1352468"></a>

## USoundCue::RecursiveFindAttenuation

Source/Runtime/Engine/Private/SoundCue.cpp, строка 452 · function

```
void USoundCue::RecursiveFindAttenuation(const USoundNode * Node,TArray<const USoundNodeAttenuation * > & OutNodes) const
```

AST · строки 452–455

```
454 Вызывает RecursiveFindNode<USoundNodeAttenuation>(Node, OutNodes)
```

<a id="sym-1352469"></a>

## USoundCue::RecursiveFindAllNodes

Source/Runtime/Engine/Private/SoundCue.cpp, строка 457 · function

```
void USoundCue::RecursiveFindAllNodes(USoundNode * Node,TArray<class USoundNode * > & OutNodes)
```

AST · строки 457–470

```
459 Если ( Node )
461   Вызывает OutNodes.AddUnique( Node )
464   Объявляет — const int32 MaxChildNodes = Node->GetMaxChildNodes();
465   Цикл — for( int32 ChildIndex = 0 ; ChildIndex < Node->ChildNodes.Num() && ChildIndex < MaxChildNodes ; ++ChildIndex )
467     Вызывает RecursiveFindAllNodes( Node->ChildNodes[ ChildIndex ], OutNodes )
```

<a id="sym-1352470"></a>

## USoundCue::RecursiveFindPathToNode

Source/Runtime/Engine/Private/SoundCue.cpp, строка 472 · function

```
bool USoundCue::RecursiveFindPathToNode(USoundNode * CurrentNode,const UPTRINT CurrentHash,const UPTRINT NodeHashToFind,TArray<USoundNode * > & OutPath) const
```

AST · строки 472–494

```
474 Вызывает OutPath.Push(CurrentNode)
475 Если (CurrentHash == NodeHashToFind)
477   Возвращает true
480 Цикл — for (int32 ChildIndex = 0; ChildIndex < CurrentNode->ChildNodes.Num(); ++ChildIndex)
482   Объявляет — USoundNode* ChildNode = CurrentNode->ChildNodes[ChildIndex];
483   Если (ChildNode)
485     Если (RecursiveFindPathToNode(ChildNode, USoundNode::GetNodeWaveInstanceHash(CurrentHash, ChildNode, ChildIndex), NodeHashToFind, OutPath))
487       Возвращает true
492 Вызывает OutPath.Pop()
493 Возвращает false
```

<a id="sym-1352471"></a>

## USoundCue::FindPathToNode

Source/Runtime/Engine/Private/SoundCue.cpp, строка 496 · function

```
bool USoundCue::FindPathToNode(const UPTRINT NodeHashToFind,TArray<USoundNode * > & OutPath) const
```

AST · строки 496–499

```
498 Возвращает RecursiveFindPathToNode(FirstNode, (UPTRINT)FirstNode, NodeHashToFind, OutPath)
```

<a id="sym-1352472"></a>

## USoundCue::StaticAudioQualityChanged

Source/Runtime/Engine/Private/SoundCue.cpp, строка 501 · function

```
void USoundCue::StaticAudioQualityChanged(int32 NewQualityLevel)
```

AST · строки 501–523

```
503 Если (CachedQualityLevel != NewQualityLevel)
505   Объявляет — FAudioCommandFence AudioFence;
506   Вызывает AudioFence.BeginFence()
507   Вызывает AudioFence.Wait()
509   Записывает в CachedQualityLevel значение NewQualityLevel
511   Если (GEngine)
513     Цикл — for (TObjectIterator<USoundCue> SoundCueIt; SoundCueIt; ++SoundCueIt)
515       Вызывает SoundCueIt->AudioQualityChanged()
518   Иначе
```

<a id="sym-1352473"></a>

## USoundCue::AudioQualityChanged

Source/Runtime/Engine/Private/SoundCue.cpp, строка 525 · function

```
void USoundCue::AudioQualityChanged()
```

AST · строки 525–549

```
528 Объявляет — TArray<USoundNode*> NodesToClearReferences;
529 Вызывает NodesToClearReferences.Push(FirstNode)
531 Цикл с условием — while (NodesToClearReferences.Num() > 0)
533   Если (USoundNode* SoundNode = NodesToClearReferences.Pop(EAllowShrinking::No))
535     Если (USoundNodeAssetReferencer* AssetReferencerNode = Cast<USoundNodeAssetReferencer>(SoundNode))
537       Вызывает AssetReferencerNode->ClearAssetReferences()
539     Иначе
541       Вызывает NodesToClearReferences.Append(SoundNode->ChildNodes)
548 Вызывает EvaluateNodes(false)
```

<a id="sym-1352474"></a>

## USoundCue::BeginDestroy

Source/Runtime/Engine/Private/SoundCue.cpp, строка 551 · function

```
void USoundCue::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 551–554

```
553 Вызывает Super::BeginDestroy()
```

<a id="sym-1352475"></a>

## USoundCue::GetDesc

Source/Runtime/Engine/Private/SoundCue.cpp, строка 556 · function

```
FString USoundCue::GetDesc()
```

AST · строки 556–577

```
558 Объявляет — FString Description;
561 Объявляет — const float CueDuration = GetDuration();
562 Если ( CueDuration < INDEFINITELY_LOOPING_DURATION )
564   Записывает в Description значение FString::Printf( TEXT( "%3.2fs" ), CueDuration )
566 Иначе
568   Записывает в Description значение TEXT( "Forever" )
572 Обновляет Description операцией += с TEXT( " [" )
573 Обновляет Description операцией += с *GetSoundClass()->GetName()
574 Обновляет Description операцией += с TEXT( "]" )
576 Возвращает Description
```

<a id="sym-1352476"></a>

## USoundCue::GetResourceSizeForFormat

Source/Runtime/Engine/Private/SoundCue.cpp, строка 579 · function

```
int32 USoundCue::GetResourceSizeForFormat(FName Format)
```

AST · строки 579–595

```
581 Объявляет — TArray<USoundNodeWavePlayer*> WavePlayers;
582 Вызывает RecursiveFindNode<USoundNodeWavePlayer>(FirstNode, WavePlayers)
584 Объявляет — int32 ResourceSize = 0;
585 Цикл — for (int32 WaveIndex = 0; WaveIndex < WavePlayers.Num(); ++WaveIndex)
587   Объявляет — USoundWave* SoundWave = WavePlayers[WaveIndex]->GetSoundWave();
588   Если (SoundWave)
590     Обновляет ResourceSize операцией += с SoundWave->GetResourceSizeForFormat(Format)
594 Возвращает ResourceSize
```

<a id="sym-1352477"></a>

## USoundCue::GetMaxDistance

Source/Runtime/Engine/Private/SoundCue.cpp, строка 597 · function

```
float USoundCue::GetMaxDistance() const
```

AST · строки 597–603

```
602 Возвращает GIsEditor ? ComputeMaxDistance() : MaxDistance
```

<a id="sym-1352478"></a>

## USoundCue::GetDuration

Source/Runtime/Engine/Private/SoundCue.cpp, строка 605 · function

```
float USoundCue::GetDuration() const
```

AST · строки 605–617

```
608 Если (GIsEditor || (Duration < UE_SMALL_NUMBER) || HasDelayNode())
612   Объявляет — USoundCue* ThisSoundCue = const_cast<USoundCue*>(this);
613   Вызывает ThisSoundCue->CacheAggregateValues()
616 Возвращает Duration
```

<a id="sym-1352479"></a>

## USoundCue::ShouldApplyInteriorVolumes

Source/Runtime/Engine/Private/SoundCue.cpp, строка 620 · function

```
bool USoundCue::ShouldApplyInteriorVolumes()
```

AST · строки 620–651

```
623 Если (GIsEditor || !bShouldApplyInteriorVolumesCached)
626   Записывает в bShouldApplyInteriorVolumesCached значение true
628   Записывает в bShouldApplyInteriorVolumes значение Super::ShouldApplyInteriorVolumes()
631   Если (!bShouldApplyInteriorVolumes)
633     Объявляет — TArray<UObject*> Children;
634     Вызывает GetObjectsWithOuter(this, Children)
636     Перебор — for (UObject* Child : Children)
638       Если (USoundNodeSoundClass* SoundClassNode = Cast<USoundNodeSoundClass>(Child))
640         Если (SoundClassNode->SoundClassOverride && SoundClassNode->SoundClassOverride->Properties.bApplyAmbientVolumes)
642           Записывает в bShouldApplyInteriorVolumes значение true
643           Выходит из ближайшего цикла или switch — break;
650 Возвращает bShouldApplyInteriorVolumes
```

<a id="sym-1352480"></a>

## USoundCue::IsPlayable

Source/Runtime/Engine/Private/SoundCue.cpp, строка 653 · function

```
bool USoundCue::IsPlayable() const
```

Результат определяет оператор != для левого операнда FirstNode и правого операнда nullptr.

AST · строки 653–656

```
655 Возвращает FirstNode != nullptr
```

<a id="sym-1352481"></a>

## USoundCue::IsPlayWhenSilent

Source/Runtime/Engine/Private/SoundCue.cpp, строка 658 · function

```
bool USoundCue::IsPlayWhenSilent() const
```

AST · строки 658–666

```
660 Если (VirtualizationMode == EVirtualizationMode::PlayWhenSilent)
662   Возвращает true
665 Возвращает bHasPlayWhenSilent
```

<a id="sym-1352482"></a>

## USoundCue::Parse

Source/Runtime/Engine/Private/SoundCue.cpp, строка 668 · function

```
void USoundCue::Parse(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST с фрагментами · строки 668–733

```
670 Объявляет — using namespace Audio;
672 Если (FirstNode)
674   Вызывает FirstNode->ParseNodes(AudioDevice, (UPTRINT)FirstNode, ActiveSound, ParseParams, WaveInstances)
677 Если (FSoundCueParameterTransmitter* Transmitter = static_cast<FSoundCueParameterTransmitter*>(ActiveSound.GetTransmitter()))
679   Объявляет — TArray<FAudioParameter> ParameterUpdates = Transmitter->ReleaseAccumulatedParameterUpdates();
680   Если (ParameterUpdates.IsEmpty())
682     Завершает вызов без значения
685   Если (WaveInstances.IsEmpty())
687     Завершает вызов без значения
690   Объявляет — auto UpdateChildParameters = [](IParameterTransmitter& InChildTransmitter, USoundBase* InSound, TArray<FAudioParameter> InParameters) { if (InSound) { InSound->InitParameters(InParameters); } if (!InParameters.IsEmpty()) { InChildTransmitter.SetParameters(MoveTemp(InParameters)); } };
703   Объявляет — const FWaveInstance* LastInstance = WaveInstances.Last();
704   Перебор — for (const FWaveInstance* Instance : WaveInstances)
706     Если (!Instance)
708       Переходит к следующей итерации — continue;
711     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352483"></a>

## USoundCue::Parse::__anon1ce59ffe0302

Source/Runtime/Engine/Private/SoundCue.cpp, строка 691 · function

```
USoundCue::Parse::__anon1ce59ffe0302(IParameterTransmitter& InChildTransmitter, USoundBase* InSound, TArray<FAudioParameter> InParameters)
```

Лямбда AST · строки 691–701

```
690 Захват лямбды — []
692 Если (InSound)
694   Вызывает InSound->InitParameters(InParameters)
697 Если (!InParameters.IsEmpty())
699   Вызывает InChildTransmitter.SetParameters(MoveTemp(InParameters))
```

<a id="sym-1352484"></a>

## USoundCue::GetVolumeMultiplier

Source/Runtime/Engine/Private/SoundCue.cpp, строка 735 · function

```
float USoundCue::GetVolumeMultiplier()
```

AST · строки 735–738

```
737 Возвращает VolumeMultiplier
```

<a id="sym-1352485"></a>

## USoundCue::GetPitchMultiplier

Source/Runtime/Engine/Private/SoundCue.cpp, строка 740 · function

```
float USoundCue::GetPitchMultiplier()
```

AST · строки 740–743

```
742 Возвращает PitchMultiplier
```

<a id="sym-1352486"></a>

## USoundCue::GetAttenuationSettingsToApply

Source/Runtime/Engine/Private/SoundCue.cpp, строка 745 · function

```
const FSoundAttenuationSettings * USoundCue::GetAttenuationSettingsToApply() const
```

AST · строки 745–752

```
747 Если (bOverrideAttenuation)
749   Возвращает &AttenuationOverrides
751 Возвращает Super::GetAttenuationSettingsToApply()
```

<a id="sym-1352487"></a>

## USoundCue::EvaluateMaxAttenuation

Source/Runtime/Engine/Private/SoundCue.cpp, строка 754 · function

```
float USoundCue::EvaluateMaxAttenuation(const FTransform & Origin,FVector Location,float DistanceScale) const
```

AST · строки 754–794

```
756 Если (!bHasAttenuationNode)
758   Если (const FSoundAttenuationSettings* Att = GetAttenuationSettingsToApply())
760     Возвращает Att->Evaluate(Origin, Location, DistanceScale)
762   Иначе
764     Возвращает 1.0f
769 Объявляет — TArray<const USoundNodeAttenuation*> Nodes;
770 Вызывает RecursiveFindAttenuation(FirstNode, Nodes)
772 Объявляет — float MaxEval = 0.0f;
773 Перебор — for (const USoundNodeAttenuation* Node : Nodes)
775   Если (Node == nullptr)
777     Переходит к следующей итерации — continue;
780   Если (Node->bOverrideAttenuation)
782     Записывает в MaxEval значение FMath::Max(MaxEval, Node->AttenuationOverrides.Evaluate(Origin, Location, DistanceScale))
784   Иначе
784     Если (Node->AttenuationSettings)
786       Записывает в MaxEval значение FMath::Max(MaxEval, Node->AttenuationSettings->Attenuation.Evaluate(Origin, Location, DistanceScale))
788     Иначе
790       Записывает в MaxEval значение 1.0f
793 Возвращает MaxEval
```

<a id="sym-1352488"></a>

## USoundCue::GetSubtitlePriority

Source/Runtime/Engine/Private/SoundCue.cpp, строка 796 · function

```
float USoundCue::GetSubtitlePriority() const
```

AST · строки 796–799

```
798 Возвращает SubtitlePriority
```

<a id="sym-1352489"></a>

## USoundCue::GetSoundWavesWithCookedAnalysisData

Source/Runtime/Engine/Private/SoundCue.cpp, строка 801 · function

```
bool USoundCue::GetSoundWavesWithCookedAnalysisData(TArray<USoundWave * > & OutSoundWaves)
```

AST · строки 801–817

```
804 Объявляет — TArray<USoundNodeWavePlayer*> WavePlayers;
805 Вызывает RecursiveFindNode<USoundNodeWavePlayer>(FirstNode, WavePlayers)
807 Объявляет — bool bHasAnalysisData = false;
808 Перебор — for (USoundNodeWavePlayer* Player : WavePlayers)
810   Объявляет — USoundWave* SoundWave = Player->GetSoundWave();
811   Если (SoundWave && SoundWave->GetSoundWavesWithCookedAnalysisData(OutSoundWaves))
813     Записывает в bHasAnalysisData значение true
816 Возвращает bHasAnalysisData
```

<a id="sym-1352490"></a>

## USoundCue::HasCookedFFTData

Source/Runtime/Engine/Private/SoundCue.cpp, строка 819 · function

```
bool USoundCue::HasCookedFFTData() const
```

AST · строки 819–834

```
822 Объявляет — TArray<const USoundNodeWavePlayer*> WavePlayers;
823 Вызывает RecursiveFindNode<USoundNodeWavePlayer>(FirstNode, WavePlayers)
825 Перебор — for (const USoundNodeWavePlayer* Player : WavePlayers)
827   Объявляет — const USoundWave* SoundWave = Player->GetSoundWave();
828   Если (SoundWave && SoundWave->HasCookedFFTData())
830     Возвращает true
833 Возвращает false
```

<a id="sym-1352491"></a>

## USoundCue::HasCookedAmplitudeEnvelopeData

Source/Runtime/Engine/Private/SoundCue.cpp, строка 836 · function

```
bool USoundCue::HasCookedAmplitudeEnvelopeData() const
```

AST · строки 836–851

```
839 Объявляет — TArray<const USoundNodeWavePlayer*> WavePlayers;
840 Вызывает RecursiveFindNode<USoundNodeWavePlayer>(FirstNode, WavePlayers)
842 Перебор — for (const USoundNodeWavePlayer* Player : WavePlayers)
844   Объявляет — const USoundWave* SoundWave = Player->GetSoundWave();
845   Если (SoundWave && SoundWave->HasCookedAmplitudeEnvelopeData())
847     Возвращает true
850 Возвращает false
```

<a id="sym-1352492"></a>

## USoundCue::CreateParameterTransmitter

Source/Runtime/Engine/Private/SoundCue.cpp, строка 853 · function

```
TSharedPtr<Audio::IParameterTransmitter> USoundCue::CreateParameterTransmitter(Audio::FParameterTransmitterInitParams && InParams) const
```

AST · строки 853–856

```
855 Возвращает MakeShared<FSoundCueParameterTransmitter>(MoveTemp(InParams))
```

<a id="sym-1352493"></a>

## USoundCue::GetGraph

Source/Runtime/Engine/Private/SoundCue.cpp, строка 859 · function

```
UEdGraph * USoundCue::GetGraph()
```

AST · строки 859–862

```
861 Возвращает SoundCueGraph
```

<a id="sym-1352494"></a>

## USoundCue::CreateGraph

Source/Runtime/Engine/Private/SoundCue.cpp, строка 864 · function

```
void USoundCue::CreateGraph()
```

AST · строки 864–875

```
866 Если (SoundCueGraph == nullptr)
868   Записывает в SoundCueGraph значение USoundCue::GetSoundCueAudioEditor()->CreateNewSoundCueGraph(this)
869   Записывает в SoundCueGraph->bAllowDeletion значение false
872   Объявляет — const UEdGraphSchema* Schema = SoundCueGraph->GetSchema();
873   Вызывает Schema->CreateDefaultNodesForGraph(*SoundCueGraph)
```

<a id="sym-1352495"></a>

## USoundCue::ClearGraph

Source/Runtime/Engine/Private/SoundCue.cpp, строка 877 · function

```
void USoundCue::ClearGraph()
```

AST · строки 877–886

```
879 Если (SoundCueGraph)
881   Вызывает SoundCueGraph->Nodes.Empty()
883   Объявляет — const UEdGraphSchema* Schema = SoundCueGraph->GetSchema();
884   Вызывает Schema->CreateDefaultNodesForGraph(*SoundCueGraph)
```

<a id="sym-1352496"></a>

## USoundCue::SetupSoundNode

Source/Runtime/Engine/Private/SoundCue.cpp, строка 888 · function

```
void USoundCue::SetupSoundNode(USoundNode * InSoundNode,bool bSelectNewNode)
```

AST · строки 888–894

```
891 Вызывает check(InSoundNode->GraphNode == NULL)
893 Вызывает USoundCue::GetSoundCueAudioEditor()->SetupSoundNode(SoundCueGraph, InSoundNode, bSelectNewNode)
```

<a id="sym-1352497"></a>

## USoundCue::LinkGraphNodesFromSoundNodes

Source/Runtime/Engine/Private/SoundCue.cpp, строка 896 · function

```
void USoundCue::LinkGraphNodesFromSoundNodes()
```

AST · строки 896–900

```
898 Вызывает USoundCue::GetSoundCueAudioEditor()->LinkGraphNodesFromSoundNodes(this)
899 Вызывает CacheAggregateValues()
```

<a id="sym-1352498"></a>

## USoundCue::CompileSoundNodesFromGraphNodes

Source/Runtime/Engine/Private/SoundCue.cpp, строка 902 · function

```
void USoundCue::CompileSoundNodesFromGraphNodes()
```

AST · строки 902–905

```
904 Вызывает USoundCue::GetSoundCueAudioEditor()->CompileSoundNodesFromGraphNodes(this)
```

<a id="sym-1352499"></a>

## USoundCue::SetSoundCueAudioEditor

Source/Runtime/Engine/Private/SoundCue.cpp, строка 907 · function

```
void USoundCue::SetSoundCueAudioEditor(TSharedPtr<ISoundCueAudioEditor> InSoundCueAudioEditor)
```

AST · строки 907–911

```
909 Вызывает check(!SoundCueAudioEditor.IsValid())
910 Записывает в SoundCueAudioEditor значение InSoundCueAudioEditor
```

<a id="sym-1352500"></a>

## USoundCue::ResetGraph

Source/Runtime/Engine/Private/SoundCue.cpp, строка 913 · function

```
void USoundCue::ResetGraph()
```

AST · строки 913–922

```
915 Перебор — for (const USoundNode* Node : AllNodes)
917   Вызывает SoundCueGraph->RemoveNode(Node->GraphNode)
920 Вызывает AllNodes.Reset()
921 Записывает в FirstNode значение nullptr
```

<a id="sym-1352501"></a>

## USoundCue::GetSoundCueAudioEditor

Source/Runtime/Engine/Private/SoundCue.cpp, строка 925 · function

```
TSharedPtr<ISoundCueAudioEditor> USoundCue::GetSoundCueAudioEditor()
```

AST · строки 925–928

```
927 Возвращает SoundCueAudioEditor
```

<a id="sym-1352502"></a>

## FSoundCueParameterTransmitter::FSoundCueParameterTransmitter

Source/Runtime/Engine/Private/SoundCue.cpp, строка 932 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSoundCueParameterTransmitter::FSoundCueParameterTransmitter(Audio::FParameterTransmitterInitParams && InParams)
```

AST · строки 932–935

```
933 Инициализирует — : Audio::FParameterTransmitterBase(MoveTemp(InParams.DefaultParams))
934 Пустое тело функции.
```

<a id="sym-1352503"></a>

## FSoundCueParameterTransmitter::~FSoundCueParameterTransmitter

Source/Runtime/Engine/Private/SoundCue.cpp, строка 939 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FSoundCueParameterTransmitter::~FSoundCueParameterTransmitter()
```

AST · строки 939–941

```
940 Пустое тело функции.
```

<a id="sym-1352504"></a>

## FSoundCueParameterTransmitter::GetReferencedObjects

Source/Runtime/Engine/Private/SoundCue.cpp, строка 944 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<const TObjectPtr<UObject> * > FSoundCueParameterTransmitter::GetReferencedObjects() const
```

AST · строки 944–954

```
946 Объявляет — static bool bHasLoggedError = false;
947 Если (!bHasLoggedError)
949   Вызывает UE_LOGF(LogAudio, Error, "Do not call FSoundCueParameterTransmitter::GetReferencedObjects() as it is not thread safe.")
950   Записывает в bHasLoggedError значение true
953 Возвращает {}
```

<a id="sym-1352505"></a>

## FSoundCueParameterTransmitter::AddReferencedObjects

Source/Runtime/Engine/Private/SoundCue.cpp, строка 956 · function

```
void FSoundCueParameterTransmitter::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 956–962

```
958 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations because ParamsToSet is being moved to private AddReferencedObjectsFromParameters(InCollector, ParamsToSet);
960 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Super::AddReferencedObjects(InCollector);
```

<a id="sym-1352506"></a>

## FSoundCueParameterTransmitter::SetParameters

Source/Runtime/Engine/Private/SoundCue.cpp, строка 964 · function

```
bool FSoundCueParameterTransmitter::SetParameters(TArray<FAudioParameter> && InParameters)
```

AST с фрагментами · строки 964–1003

```
966 Объявляет — auto RemoveTriggerParameters = [&]() { for (int32 ParamIndex = InParameters.Num() - 1; ParamIndex >= 0; --ParamIndex) { // Triggers are transient and are not applied for virtualized sounds. // If a cached value is desired, use SetBoolParameter // (see comment for IAudioParameterControllerInterface::SetTriggerParameter) FAudioParameter& Param = InParameters[ParamIndex]; if (Param.ParamType == EAudioParameterType::Trigger) { InParameters.RemoveAtSwap(ParamIndex, 1, EAllowShrinking::No); } } };
981 Если (IsVirtualized())
983   Вызывает RemoveTriggerParameters()
985   Объявляет — TArray<FAudioParameter> TempParams = InParameters;
986   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations because ParamsToSet is being moved to private FAudioParameter::Merge(MoveTemp(TempParams), ParamsToSet);
988   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Super::SetParameters(MoveTemp(InParameters));
992 Иначе
994   Объявляет — TArray<FAudioParameter> TempParams = InParameters;
995   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations because ParamsToSet is being moved to private FAudioParameter::Merge(MoveTemp(TempParams), ParamsToSet);
997   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS RemoveTriggerParameters();
1001   Возвращает Super::SetParameters(MoveTemp(InParameters))
```

<a id="sym-1352507"></a>

## FSoundCueParameterTransmitter::SetParameters::__anon1ce59ffe0402

Source/Runtime/Engine/Private/SoundCue.cpp, строка 967 · function

```
FSoundCueParameterTransmitter::SetParameters::__anon1ce59ffe0402()
```

Лямбда AST · строки 967–979

```
966 Захват лямбды — [&]
968 Цикл — for (int32 ParamIndex = InParameters.Num() - 1; ParamIndex >= 0; --ParamIndex)
973   Объявляет — FAudioParameter& Param = InParameters[ParamIndex];
974   Если (Param.ParamType == EAudioParameterType::Trigger)
976     Вызывает InParameters.RemoveAtSwap(ParamIndex, 1, EAllowShrinking::No)
```

<a id="sym-1352508"></a>

## FSoundCueParameterTransmitter::CreateChildTransmitter

Source/Runtime/Engine/Private/SoundCue.cpp, строка 1005 · function

```
void FSoundCueParameterTransmitter::CreateChildTransmitter(UPTRINT InWaveInstanceHash,USoundBase & InSound,Audio::FParameterTransmitterInitParams InTransmitterInitParams)
```

AST с фрагментами · строки 1005–1024

```
1007 Вызывает check(IsInAudioThread())
1010 Объявляет — TArray<FAudioParameter> CurrentAudioParameters;
1011 Вызывает CopyParameters(CurrentAudioParameters)
1012 Вызывает FAudioParameter::Merge(MoveTemp(CurrentAudioParameters), InTransmitterInitParams.DefaultParams)
1014 Вызывает InSound.InitParameters(InTransmitterInitParams.DefaultParams)
1016 Объявляет — TSharedPtr<Audio::IParameterTransmitter> ChildTransmitter = InSound.CreateParameterTransmitter(MoveTemp(InTransmitterInitParams));
1018 Если (ChildTransmitter.IsValid())
1020   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations because transmitters is being moved to private Transmitters.Add(InWaveInstanceHash, ChildTransmitter.ToSharedRef());
1022   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352509"></a>

## FSoundCueParameterTransmitter::RemoveChildTransmitter

Source/Runtime/Engine/Private/SoundCue.cpp, строка 1026 · function

```
void FSoundCueParameterTransmitter::RemoveChildTransmitter(UPTRINT InWaveInstanceHash)
```

AST с фрагментами · строки 1026–1032

```
1028 Вызывает check(IsInAudioThread())
1029 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations because transmitters is being moved to private Transmitters.Remove(InWaveInstanceHash);
1031 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352510"></a>

## FSoundCueParameterTransmitter::ReleaseAccumulatedParameterUpdates

Source/Runtime/Engine/Private/SoundCue.cpp, строка 1034 · function

```
TArray<FAudioParameter> FSoundCueParameterTransmitter::ReleaseAccumulatedParameterUpdates()
```

AST с фрагментами · строки 1034–1041

```
1036 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations because ParamsToSet is being moved to private TArray<FAudioParameter> AccumulatedParameters(MoveTemp(ParamsToSet));
1038 Вызывает ParamsToSet.Reset()
1039 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return MoveTemp(AccumulatedParameters);
```

<a id="sym-1352511"></a>

## FSoundEffectBase::FSoundEffectBase

Source/Runtime/Engine/Private/SoundEffectBase.cpp, строка 8 · function

```
FSoundEffectBase::FSoundEffectBase()
```

AST · строки 8–12

```
9 Инициализирует — : bChanged(true) , bIsRunning(false) , bIsActive(false)
12 Пустое тело функции.
```

<a id="sym-1352512"></a>

## FSoundEffectBase::IsActive

Source/Runtime/Engine/Private/SoundEffectBase.cpp, строка 14 · function

```
bool FSoundEffectBase::IsActive() const
```

AST · строки 14–17

```
16 Возвращает bIsActive
```

<a id="sym-1352513"></a>

## FSoundEffectBase::SetEnabled

Source/Runtime/Engine/Private/SoundEffectBase.cpp, строка 19 · function

```
void FSoundEffectBase::SetEnabled(const bool bInIsEnabled)
```

Выполняет присваивание bIsActive из bInIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в bIsActive значение bInIsEnabled
```

<a id="sym-1352514"></a>

## FSoundEffectBase::GetPreset

Source/Runtime/Engine/Private/SoundEffectBase.cpp, строка 24 · function

```
USoundEffectPreset * FSoundEffectBase::GetPreset()
```

AST · строки 24–32

```
26 Если (Preset.IsValid())
28   Возвращает Preset.Get()
31 Возвращает nullptr
```

<a id="sym-1352515"></a>

## FSoundEffectBase::GetPresetPtr

Source/Runtime/Engine/Private/SoundEffectBase.cpp, строка 34 · function

```
TWeakObjectPtr<USoundEffectPreset> & FSoundEffectBase::GetPresetPtr()
```

Границы Ctags · строки 34–37

```
36 Возвращает Preset
```

<a id="sym-1352516"></a>

## FSoundEffectBase::ClearPreset

Source/Runtime/Engine/Private/SoundEffectBase.cpp, строка 39 · function

```
void FSoundEffectBase::ClearPreset()
```

Передаёт управление Preset.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Preset.Reset()
```

<a id="sym-1352517"></a>

## FSoundEffectBase::Update

Source/Runtime/Engine/Private/SoundEffectBase.cpp, строка 44 · function

```
bool FSoundEffectBase::Update()
```

AST · строки 44–57

```
46 Вызывает PumpPendingMessages()
48 Если (bChanged && Preset.IsValid())
50   Вызывает OnPresetChanged()
51   Записывает в bChanged значение false
53   Возвращает true
56 Возвращает false
```

<a id="sym-1352518"></a>

## FSoundEffectBase::IsPreset

Source/Runtime/Engine/Private/SoundEffectBase.cpp, строка 59 · function

```
bool FSoundEffectBase::IsPreset(USoundEffectPreset * InPreset) const
```

Результат определяет оператор == для левого операнда Preset и правого операнда InPreset.

AST · строки 59–62

```
61 Возвращает Preset == InPreset
```

<a id="sym-1352519"></a>

## FSoundEffectBase::EffectCommand

Source/Runtime/Engine/Private/SoundEffectBase.cpp, строка 64 · function

```
void FSoundEffectBase::EffectCommand(TUniqueFunction<void ()> Command)
```

AST · строки 64–67

```
66 Вызывает CommandQueue.Enqueue(MoveTemp(Command))
```

<a id="sym-1352520"></a>

## FSoundEffectBase::PumpPendingMessages

Source/Runtime/Engine/Private/SoundEffectBase.cpp, строка 69 · function

```
void FSoundEffectBase::PumpPendingMessages()
```

AST · строки 69–77

```
72 Объявляет — TUniqueFunction<void()> Command;
73 Цикл с условием — while (CommandQueue.Dequeue(Command))
75   Вызывает Command()
```

<a id="sym-1352521"></a>

## USoundEffectPreset::USoundEffectPreset

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 13 · function

```
USoundEffectPreset::USoundEffectPreset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer) , bInitialized(false)
16 Пустое тело функции.
```

<a id="sym-1352522"></a>

## USoundEffectPreset::Update

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 19 · function

```
void USoundEffectPreset::Update()
```

AST · строки 19–34

```
21 Объявляет — FScopeLock ScopeLock(&InstancesMutationCriticalSection);
22 Цикл — for (int32 i = Instances.Num() - 1; i >= 0; --i)
24   Объявляет — TSoundEffectPtr EffectSharedPtr = Instances[i].Pin();
25   Если (!EffectSharedPtr.IsValid() || EffectSharedPtr->GetPreset() == nullptr)
27     Вызывает Instances.RemoveAtSwap(i, 1)
29   Иначе
31     Вызывает RegisterInstance(*this, EffectSharedPtr)
```

<a id="sym-1352523"></a>

## USoundEffectPreset::AddEffectInstance

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 36 · function

```
void USoundEffectPreset::AddEffectInstance(TSoundEffectPtr & InEffectPtr)
```

AST · строки 36–49

```
38 Если (!bInitialized)
40   Записывает в bInitialized значение true
41   Вызывает Init()
44   Вызывает OnInit()
47 Объявляет — FScopeLock ScopeLock(&InstancesMutationCriticalSection);
48 Вызывает Instances.AddUnique(TSoundEffectWeakPtr(InEffectPtr))
```

<a id="sym-1352524"></a>

## USoundEffectPreset::AddReferencedEffects

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 51 · function

```
void USoundEffectPreset::AddReferencedEffects(FReferenceCollector & InCollector)
```

AST · строки 51–61

```
53 Объявляет — FReferenceCollector* Collector = &InCollector;
54 Вызывает IterateEffects<FSoundEffectBase>([Collector](FSoundEffectBase& Instance) { if (auto& EffectPreset = Instance.GetPresetPtr(); EffectPreset.Get()) { Collector->AddReferencedObject(EffectPreset); } })
```

<a id="sym-1352525"></a>

## USoundEffectPreset::AddReferencedEffects::__anon02def9c10102

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 55 · function

```
USoundEffectPreset::AddReferencedEffects::__anon02def9c10102(FSoundEffectBase& Instance)
```

Лямбда AST · строки 55–60

```
54 Захват лямбды — [Collector]
56 Если (auto& EffectPreset = Instance.GetPresetPtr(); EffectPreset.Get())
58   Вызывает Collector->AddReferencedObject(EffectPreset)
```

<a id="sym-1352526"></a>

## USoundEffectPreset::BeginDestroy

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 63 · function

```
void USoundEffectPreset::BeginDestroy()
```

AST · строки 63–73

```
65 Объявляет — FScopeLock ScopeLock(&InstancesMutationCriticalSection);
66 Вызывает IterateEffects<FSoundEffectBase>([](FSoundEffectBase& Instance) { Instance.ClearPreset(); })
70 Вызывает Instances.Reset()
72 Вызывает Super::BeginDestroy()
```

<a id="sym-1352527"></a>

## USoundEffectPreset::BeginDestroy::__anon02def9c10202

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 67 · function

```
USoundEffectPreset::BeginDestroy::__anon02def9c10202(FSoundEffectBase& Instance)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — []
68 Вызывает Instance.ClearPreset()
```

<a id="sym-1352528"></a>

## USoundEffectPreset::RemoveEffectInstance

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 75 · function

```
void USoundEffectPreset::RemoveEffectInstance(TSoundEffectPtr & InEffectPtr)
```

AST · строки 75–79

```
77 Объявляет — FScopeLock ScopeLock(&InstancesMutationCriticalSection);
78 Вызывает Instances.RemoveSwap(TSoundEffectWeakPtr(InEffectPtr))
```

<a id="sym-1352529"></a>

## USoundEffectPreset::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 82 · function

```
void USoundEffectPreset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 82–88

```
85 Вызывает Init()
86 Вызывает OnInit()
87 Вызывает Update()
```

<a id="sym-1352530"></a>

## USoundEffectSourcePresetChain::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 90 · function

```
void USoundEffectSourcePresetChain::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 90–99

```
92 Если (GEngine)
94   Если (FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager())
96     Вызывает AudioDeviceManager->UpdateSourceEffectChain(GetUniqueID(), Chain, bPlayEffectChainTails)
```

<a id="sym-1352531"></a>

## USoundEffectSourcePresetChain::AddReferencedEffects

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 102 · function

```
void USoundEffectSourcePresetChain::AddReferencedEffects(FReferenceCollector & Collector)
```

AST · строки 102–111

```
104 Перебор — for (FSourceEffectChainEntry& SourceEffect : Chain)
106   Если (SourceEffect.Preset)
108     Вызывает SourceEffect.Preset->AddReferencedEffects(Collector)
```

<a id="sym-1352532"></a>

## USoundEffectSourcePresetChain::GetSupportedChannelCount

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 113 · function

```
int32 USoundEffectSourcePresetChain::GetSupportedChannelCount() const
```

AST · строки 113–130

```
118 Объявляет — constexpr int32 InvalidChannelCount = AUDIO_MIXER_MAX_OUTPUT_CHANNELS + 1;
119 Объявляет — int32 EffectChainSupportedChannels = InvalidChannelCount;
121 Перебор — for (const FSourceEffectChainEntry& SourceEffectChainEntry : Chain)
123   Если (SourceEffectChainEntry.Preset)
125     Записывает в EffectChainSupportedChannels значение FMath::Min(SourceEffectChainEntry.Preset->GetMaxSupportedChannels(), EffectChainSupportedChannels)
129 Возвращает (EffectChainSupportedChannels < InvalidChannelCount) ? EffectChainSupportedChannels : USoundEffectSourcePreset::DefaultSupportedChannels
```

<a id="sym-1352533"></a>

## USoundEffectSourcePresetChain::SupportsChannelCount

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 132 · function

```
bool USoundEffectSourcePresetChain::SupportsChannelCount(const int32 InNumChannels) const
```

AST · строки 132–135

```
134 Возвращает InNumChannels <= GetSupportedChannelCount()
```

<a id="sym-1352534"></a>

## USoundEffectPreset::UnregisterInstance

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 137 · function

```
void USoundEffectPreset::UnregisterInstance(TSoundEffectPtr InEffectPtr)
```

AST · строки 137–151

```
139 Если (ensure(IsInAudioThread() || IsInGameThread()))
141   Если (InEffectPtr.IsValid())
143     Если (USoundEffectPreset* Preset = InEffectPtr->GetPreset())
145       Вызывает Preset->RemoveEffectInstance(InEffectPtr)
148     Вызывает InEffectPtr->ClearPreset()
```

<a id="sym-1352535"></a>

## USoundEffectPreset::RegisterInstance

Source/Runtime/Engine/Private/SoundEffectPreset.cpp, строка 153 · function

```
void USoundEffectPreset::RegisterInstance(USoundEffectPreset & InPreset,TSoundEffectPtr InEffectPtr)
```

AST · строки 153–175

```
155 Вызывает ensure(IsInAudioThread() || IsInGameThread())
156 Если (!InEffectPtr.IsValid())
158   Завершает вызов без значения
161 Если (InEffectPtr->Preset.Get() != &InPreset)
163   Вызывает UnregisterInstance(InEffectPtr)
165   Записывает в InEffectPtr->Preset значение &InPreset
166   Если (InEffectPtr->Preset.IsValid())
168     Вызывает InPreset.AddEffectInstance(InEffectPtr)
174 Записывает в InEffectPtr->bChanged значение true
```

<a id="sym-1352536"></a>

## USoundEffectSubmixPreset::USoundEffectSubmixPreset

Source/Runtime/Engine/Private/SoundEffectSubmix.cpp, строка 7 · function

```
USoundEffectSubmixPreset::USoundEffectSubmixPreset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1352537"></a>

## FSoundEffectSubmix::ProcessAudio

Source/Runtime/Engine/Private/SoundEffectSubmix.cpp, строка 12 · function

```
bool FSoundEffectSubmix::ProcessAudio(FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 12–27

```
14 Записывает в bIsRunning значение true
15 Записывает в InData.PresetData значение nullptr
17 Вызывает Update()
20 Если (bIsActive && Preset.IsValid())
22   Вызывает OnProcessAudio(InData, OutData)
23   Возвращает true
26 Возвращает false
```

<a id="sym-1352538"></a>

## ISoundGenerator::ISoundGenerator

Source/Runtime/Engine/Private/SoundGenerator.cpp, строка 7 · function

```
ISoundGenerator::ISoundGenerator()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1352539"></a>

## ISoundGenerator::~ISoundGenerator

Source/Runtime/Engine/Private/SoundGenerator.cpp, строка 11 · function

```
ISoundGenerator::~ISoundGenerator()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1352540"></a>

## ISoundGenerator::GetNextBuffer

Source/Runtime/Engine/Private/SoundGenerator.cpp, строка 15 · function

```
int32 ISoundGenerator::GetNextBuffer(float * OutAudio,const int32 NumSamples,bool bRequireNumberSamples)
```

AST · строки 15–40

```
17 Вызывает LLM_SCOPE(ELLMTag::AudioSynthesis)
19 Вызывает PumpPendingMessages()
21 Объявляет — int32 NumSamplesToGenerate = NumSamples;
22 Если (!bRequireNumberSamples)
25   Записывает в NumSamplesToGenerate значение FMath::Min(NumSamples, GetDesiredNumSamplesToRenderPerCallback())
28 Объявляет — int32 NumSamplesWritten = OnGenerateAudio(OutAudio, NumSamplesToGenerate);
31 Если (bRequireNumberSamples && NumSamplesWritten != NumSamplesToGenerate)
33   Вызывает check(NumSamplesWritten >= 0 && NumSamplesWritten < NumSamplesToGenerate)
34   Объявляет — const int32 Remainder = NumSamplesToGenerate - NumSamplesWritten;
35   Вызывает FMemory::Memzero(OutAudio + NumSamplesWritten, Remainder * sizeof(float))
36   Записывает в NumSamplesWritten значение NumSamplesToGenerate
39 Возвращает NumSamplesWritten
```

<a id="sym-1352541"></a>

## ISoundGenerator::SynthCommand

Source/Runtime/Engine/Private/SoundGenerator.cpp, строка 42 · function

```
void ISoundGenerator::SynthCommand(TFunction<void ()> Command)
```

AST · строки 42–50

```
44 Вызывает LLM_SCOPE(ELLMTag::AudioSynthesis)
46 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this, Command = MoveTemp(Command))
49 Операция — ;
```

<a id="sym-1352542"></a>

## ISoundGenerator::PumpPendingMessages

Source/Runtime/Engine/Private/SoundGenerator.cpp, строка 52 · function

```
void ISoundGenerator::PumpPendingMessages()
```

AST · строки 52–59

```
54 Объявляет — TUniqueFunction<void()> Command;
55 Цикл с условием — while (CommandQueue.Dequeue(Command))
57   Вызывает Command()
```

<a id="sym-1352543"></a>

## USoundGroups::USoundGroups

Source/Runtime/Engine/Private/SoundGroups.cpp, строка 8 · function

```
USoundGroups::USoundGroups(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1352544"></a>

## USoundGroups::Initialize

Source/Runtime/Engine/Private/SoundGroups.cpp, строка 13 · function

```
void USoundGroups::Initialize() const
```

AST · строки 13–47

```
15 Цикл — for (int32 ProfileIndex = 0; ProfileIndex < SoundGroupProfiles.Num(); ++ProfileIndex)
17   Вызывает SoundGroupMap.Add(SoundGroupProfiles[ProfileIndex].SoundGroup, SoundGroupProfiles[ProfileIndex])
20 Если (!SoundGroupMap.Find(SOUNDGROUP_Default))
22   Вызывает UE_LOGF(LogAudio, Warning, "Missing default SoundGroup profile. Creating default with no decompression.")
24   Вызывает SoundGroupMap.Add(SOUNDGROUP_Default, FSoundGroup())
27 Ветка препроцессора — #if WITH_EDITOR
28   Объявляет — UEnum* SoundGroupEnum = FindObjectChecked<UEnum>(NULL, TEXT("/Script/Engine.ESoundGroup"));
30   Перебор — for (const auto& It : SoundGroupMap)
32     Если (It.Value.DisplayName.Len() > 0)
34       Вызывает SoundGroupEnum->SetMetaData(TEXT("DisplayName"), *It.Value.DisplayName, It.Key)
35       Вызывает SoundGroupEnum->RemoveMetaData(TEXT("Hidden"), It.Key)
37     Иначе
39       Если (SoundGroupEnum->HasMetaData(TEXT("Hidden"), It.Key))
41         Вызывает UE_LOGF(LogAudio, Warning, "Custom Game SoundGroup profile for %ls defined but no display name supplied.", *SoundGroupEnum->GetDisplayNameTextByValue(It.Key).ToString())
43       Вызывает SoundGroupEnum->RemoveMetaData(TEXT("Hidden"), It.Key)
```

<a id="sym-1352545"></a>

## USoundGroups::GetSoundGroup

Source/Runtime/Engine/Private/SoundGroups.cpp, строка 49 · function

```
const FSoundGroup & USoundGroups::GetSoundGroup(const ESoundGroup SoundGroup) const
```

Границы Ctags · строки 49–67

```
52 Если (SoundGroupMap.Num() == 0)
54   Вызывает Initialize()
57 Объявляет — const FSoundGroup* SG = SoundGroupMap.Find(SoundGroup);
58 Если (SG == NULL)
60   Объявляет — UEnum* SoundGroupEnum = FindObjectChecked<UEnum>(NULL, TEXT("/Script/Engine.ESoundGroup"));
62   Вызывает UE_LOGF(LogAudio, Warning, "Requested SoundGroup %ls does not have defined profile.  Using SOUNDGROUP_Default.", *SoundGroupEnum->GetDisplayNameTextByValue(SoundGroup).ToString())
63   Возвращает SoundGroupMap.FindChecked(SOUNDGROUP_Default)
66 Возвращает *SG
```

<a id="sym-1352546"></a>

## USoundMix::USoundMix

Source/Runtime/Engine/Private/SoundMix.cpp, строка 21 · function

```
USoundMix::USoundMix(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–33

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в bApplyEQ значение false
25 Записывает в InitialDelay значение 0.0f
26 Записывает в Duration значение -1.0f
27 Записывает в FadeInTime значение 0.2f
28 Записывает в FadeOutTime значение 0.2f
30 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Записывает в bChanged значение false
```

<a id="sym-1352547"></a>

## USoundMix::BeginDestroy

Source/Runtime/Engine/Private/SoundMix.cpp, строка 35 · function

```
void USoundMix::BeginDestroy()
```

AST · строки 35–47

```
37 Если (!GExitPurge && GEngine)
39   Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
40   Если (AudioDeviceManager)
42     Вызывает AudioDeviceManager->RemoveSoundMix(this)
46 Вызывает Super::BeginDestroy()
```

<a id="sym-1352548"></a>

## USoundMix::GetDesc

Source/Runtime/Engine/Private/SoundMix.cpp, строка 49 · function

```
FString USoundMix::GetDesc(void)
```

AST · строки 49–52

```
51 Возвращает ( FString::Printf( TEXT( "Adjusters: %d" ), SoundClassEffects.Num() ) )
```

<a id="sym-1352549"></a>

## USoundMix::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundMix.cpp, строка 55 · function

```
void USoundMix::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 55–81

```
57 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive && PropertyChangedEvent.MemberProperty)
59   Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(USoundMix,SoundClassEffects))
61     Объявляет — TArray<USoundClass*> ProblemClasses;
62     Если (CausesPassiveDependencyLoop(ProblemClasses))
64       Цикл — for (int32 Index = 0; Index < ProblemClasses.Num(); Index++)
66         Объявляет — FFormatNamedArguments Arguments;
67         Вызывает Arguments.Add(TEXT("SoundClass"), FText::FromString(ProblemClasses[Index]->GetName()))
68         Вызывает Arguments.Add(TEXT("SoundMix"), FText::FromString(GetName()))
69         Объявляет — FNotificationInfo Info(FText::Format(NSLOCTEXT("Engine", "PassiveSoundMixLoop", "Passive dependency created by Sound Class'{SoundClass}' and Sound Mix'{SoundMix}' - results may be undesirable"), Arguments));
70         Записывает в Info.ExpireDuration значение 10.0f
71         Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
72         Вызывает FSlateNotificationManager::Get().AddNotification(Info)
78 Ветка препроцессора — #if WITH_EDITORONLY_DATA
79   Записывает в bChanged значение true
```

<a id="sym-1352550"></a>

## USoundMix::CausesPassiveDependencyLoop

Source/Runtime/Engine/Private/SoundMix.cpp, строка 83 · function

```
bool USoundMix::CausesPassiveDependencyLoop(TArray<USoundClass * > & ProblemClasses) const
```

AST · строки 83–100

```
85 Вызывает ProblemClasses.Empty()
87 Цикл — for (int32 Index = 0; Index < SoundClassEffects.Num(); Index++)
89   Объявляет — const FSoundClassAdjuster& CurrentAdjuster = SoundClassEffects[Index];
93   Если (CurrentAdjuster.SoundClassObject && CurrentAdjuster.VolumeAdjuster < 1.0f)
95     Возвращает CheckForDependencyLoop(CurrentAdjuster.SoundClassObject, ProblemClasses, CurrentAdjuster.bApplyToChildren)
99 Возвращает false
```

<a id="sym-1352551"></a>

## USoundMix::CheckForDependencyLoop

Source/Runtime/Engine/Private/SoundMix.cpp, строка 102 · function

```
bool USoundMix::CheckForDependencyLoop(USoundClass * SoundClass,TArray<USoundClass * > & ProblemClasses,bool CheckChildren) const
```

AST · строки 102–131

```
104 Вызывает check(SoundClass)
105 Объявляет — bool bFoundProblemClass = false;
108 Цикл — for (int32 Index = 0; Index < SoundClass->PassiveSoundMixModifiers.Num(); Index++)
110   Объявляет — const FPassiveSoundMixModifier& CurrentSoundMix = SoundClass->PassiveSoundMixModifiers[Index];
113   Если (CurrentSoundMix.SoundMix == this && CurrentSoundMix.MinVolumeThreshold > 0.f && CurrentSoundMix.MaxVolumeThreshold < 10.f)
115     Вызывает ProblemClasses.AddUnique(SoundClass)
116     Записывает в bFoundProblemClass значение true
120 Если (CheckChildren)
122   Цикл — for (int32 Index = 0; Index < SoundClass->ChildClasses.Num(); Index++)
124     Если (SoundClass->ChildClasses[Index] && CheckForDependencyLoop(SoundClass->ChildClasses[Index], ProblemClasses, CheckChildren))
126       Записывает в bFoundProblemClass значение true
130 Возвращает bFoundProblemClass
```

<a id="sym-1352552"></a>

## FSoundModulationDefaultSettings::FSoundModulationDefaultSettings

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 13 · function

```
FSoundModulationDefaultSettings::FSoundModulationDefaultSettings()
```

AST · строки 13–19

```
15 Записывает в VolumeModulationDestination.Value значение 0.0f
16 Записывает в PitchModulationDestination.Value значение 0.0f
17 Записывает в HighpassModulationDestination.Value значение MIN_FILTER_FREQUENCY
18 Записывает в LowpassModulationDestination.Value значение MAX_FILTER_FREQUENCY
```

<a id="sym-1352553"></a>

## FSoundModulationDefaultSettings::VersionModulators

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 22 · function

```
void FSoundModulationDefaultSettings::VersionModulators()
```

AST с фрагментами · строки 22–30

```
24 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS VolumeModulationDestination.VersionModulators();
26 Вызывает PitchModulationDestination.VersionModulators()
27 Вызывает HighpassModulationDestination.VersionModulators()
28 Вызывает LowpassModulationDestination.VersionModulators()
29 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352554"></a>

## FSoundModulationDestinationSettings::VersionModulators

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 32 · function

```
void FSoundModulationDestinationSettings::VersionModulators()
```

AST с фрагментами · строки 32–41

```
34 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
40 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352555"></a>

## SoundModulationDestinationPrivate::IsPluginEnabled

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 46 · function

```
bool SoundModulationDestinationPrivate::IsPluginEnabled()
```

AST · строки 46–50

```
48 Объявляет — static bool bEnabled = AudioPluginUtilities::GetDesiredModulationPlugin() != nullptr;
49 Возвращает bEnabled
```

<a id="sym-1352556"></a>

## FSoundModulationDefaultRoutingSettings::FSoundModulationDefaultRoutingSettings

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 54 · function

```
FSoundModulationDefaultRoutingSettings::FSoundModulationDefaultRoutingSettings()
```

AST · строки 54–57

```
55 Инициализирует — : FSoundModulationDefaultSettings()
56 Пустое тело функции.
```

<a id="sym-1352557"></a>

## FSoundModulationDefaultSettings::GetSettingsForDestination

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 59 · function

```
FSoundModulationDestinationSettings FSoundModulationDefaultSettings::GetSettingsForDestination(EModulationDestination Destination) const
```

AST · строки 59–76

```
61 Выбор ветви — switch (Destination)
63   Ветка EModulationDestination::Volume
64     Возвращает VolumeModulationDestination
65   Ветка EModulationDestination::Pitch
66     Возвращает PitchModulationDestination
67   Ветка EModulationDestination::Lowpass
68     Возвращает LowpassModulationDestination
69   Ветка EModulationDestination::Highpass
70     Возвращает HighpassModulationDestination
71   Ветка default
72     Выходит из ближайшего цикла или switch — break;
75 Возвращает FSoundModulationDestinationSettings()
```

<a id="sym-1352558"></a>

## FSoundModulationDefaultRoutingSettings::GetRoutingForDestination

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 78 · function

```
EModulationRouting FSoundModulationDefaultRoutingSettings::GetRoutingForDestination(EModulationDestination Destination) const
```

AST · строки 78–94

```
80 Выбор ветви — switch (Destination)
82   Ветка EModulationDestination::Volume
83     Возвращает VolumeRouting
84   Ветка EModulationDestination::Pitch
85     Возвращает PitchRouting
86   Ветка EModulationDestination::Lowpass
87     Возвращает LowpassRouting
88   Ветка EModulationDestination::Highpass
89     Возвращает HighpassRouting
90   Ветка default
91     Выходит из ближайшего цикла или switch — break;
93 Возвращает EModulationRouting::Disable
```

<a id="sym-1352559"></a>

## Audio::FModulationDestination::FModulationDestination

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 99 · function

```
Audio::FModulationDestination::FModulationDestination(const FModulationDestination & InModulationDestination)
```

AST · строки 99–103

```
101 Объявляет — FScopeLock OtherLock(&InModulationDestination.DestinationData->HandleCritSection);
102 Записывает в *DestinationData значение *InModulationDestination.DestinationData
```

<a id="sym-1352560"></a>

## Audio::FModulationDestination::FModulationDestination

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 105 · function

```
Audio::FModulationDestination::FModulationDestination(FModulationDestination && InModulationDestination)
```

AST · строки 105–109

```
107 Объявляет — FScopeLock OtherLock(&InModulationDestination.DestinationData->HandleCritSection);
108 Записывает в *DestinationData значение MoveTemp(*InModulationDestination.DestinationData)
```

<a id="sym-1352561"></a>

## Audio::FModulationDestination::operator =

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 111 · function

```
FModulationDestination & Audio::FModulationDestination::operator =(const FModulationDestination & InModulationDestination)
```

Границы Ctags · строки 111–115

```
113 Записывает в *DestinationData значение *(InModulationDestination.DestinationData)
114 Возвращает *this
```

<a id="sym-1352562"></a>

## Audio::FModulationDestination::operator =

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 117 · function

```
FModulationDestination & Audio::FModulationDestination::operator =(FModulationDestination && InModulationDestination)
```

Границы Ctags · строки 117–121

```
119 Записывает в *DestinationData значение MoveTemp(*InModulationDestination.DestinationData)
120 Возвращает *this
```

<a id="sym-1352563"></a>

## Audio::FModulationDestination::FModulationDestinationData::ResetHandles

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 123 · function

```
void Audio::FModulationDestination::FModulationDestinationData::ResetHandles()
```

Границы Ctags · строки 123–130

```
125 Объявляет — Audio::FModulationParameter ParameterCopy = Parameter;
127 Объявляет — FScopeLock Lock(&HandleCritSection);
128 Вызывает Handles.Reset()
129 Вызывает Handles.Add(FModulatorHandle { MoveTemp(ParameterCopy) })
```

<a id="sym-1352564"></a>

## Audio::FModulationDestination::Init

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 132 · function

```
void Audio::FModulationDestination::Init(FDeviceId InDeviceId,bool bInIsBuffered,bool bInValueNormalized)
```

AST · строки 132–135

```
134 Вызывает Init(InDeviceId, FName(), bInIsBuffered, bInValueNormalized)
```

<a id="sym-1352565"></a>

## Audio::FModulationDestination::Init

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 137 · function

```
void Audio::FModulationDestination::Init(FDeviceId InDeviceId,FName InParameterName,bool bInIsBuffered,bool bInValueNormalized)
```

AST · строки 137–155

```
139 Записывает в DestinationData->DeviceId значение InDeviceId
140 Записывает в DestinationData->bIsBuffered значение bInIsBuffered
141 Записывает в DestinationData->bValueNormalized значение bInValueNormalized
143 Вызывает DestinationData->OutputBuffer.Reset()
144 Если (const FModulationParameter* Param = GetModulationParameterPtr(InParameterName))
146   Записывает в DestinationData->Parameter значение *Param
148 Иначе
150   Вызывает UE_CLOGF(SoundModulationDestinationPrivate::IsPluginEnabled(),LogAudio, Warning, "Modulation Parameter %ls not found while Initializing Modulation Destination. Using default parameter instead.", *InParameterName.ToString())
151   Записывает в DestinationData->Parameter значение Audio::GetDefaultModulationParameter()
154 Вызывает DestinationData->ResetHandles()
```

<a id="sym-1352566"></a>

## Audio::FModulationDestination::IsActive

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 157 · function

```
bool Audio::FModulationDestination::IsActive() const
```

AST · строки 157–161

```
159 Объявляет — FScopeLock Lock(&DestinationData->HandleCritSection);
160 Возвращает Algo::AnyOf(DestinationData->Handles, [](const FModulatorHandle& Handle) { return Handle.IsValid(); })
```

<a id="sym-1352567"></a>

## Audio::FModulationDestination::IsActive::__anona3a0c25f0102

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 160 · function

```
Audio::FModulationDestination::IsActive::__anona3a0c25f0102(const FModulatorHandle& Handle)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Возвращает Handle.IsValid()
```

<a id="sym-1352568"></a>

## Audio::FModulationDestination::ProcessControl

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 163 · function

```
bool Audio::FModulationDestination::ProcessControl(float InValueUnitBase,int32 InNumSamples)
```

AST · строки 163–253

```
165 Объявляет — FModulationParameter& Parameter = DestinationData->Parameter;
166 Объявляет — float& ValueTarget = DestinationData->ValueTarget;
167 Объявляет — FAlignedFloatBuffer& OutputBuffer = DestinationData->OutputBuffer;
169 Записывает в DestinationData->bHasProcessed значение true
170 Объявляет — float LastTarget = ValueTarget;
173 Объявляет — float NewTargetNormalized = Parameter.DefaultValue;
174 Если (Parameter.bRequiresConversion)
176   Вызывает Parameter.NormalizedFunction(NewTargetNormalized)
179 Объявляет — FScopeLock Lock(&DestinationData->HandleCritSection);
181 Перебор — for (const FModulatorHandle& Handle : DestinationData->Handles)
183   Если (Handle.IsValid())
185     Объявляет — float NewHandleValue = 1.0f;
186     Вызывает Handle.GetValue(NewHandleValue)
187     Вызывает Parameter.MixFunction(NewTargetNormalized, NewHandleValue)
193 Объявляет — float InValueBaseNormalized = InValueUnitBase;
194 Если (Parameter.bRequiresConversion)
196   Вызывает Parameter.NormalizedFunction(InValueBaseNormalized)
200 Вызывает Parameter.MixFunction(NewTargetNormalized, InValueBaseNormalized)
201 Записывает в ValueTarget значение NewTargetNormalized
204 Если (Parameter.bRequiresConversion && !DestinationData->bValueNormalized)
206   Вызывает Parameter.UnitFunction(ValueTarget)
209 Если (DestinationData->bIsBuffered)
211   Если (OutputBuffer.Num() != InNumSamples)
213     Вызывает OutputBuffer.Reset()
214     Вызывает OutputBuffer.AddZeroed(InNumSamples)
219 Если (!OutputBuffer.IsEmpty())
221   Если (OutputBuffer.Num() % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER == 0)
223     Если (FMath::IsNearlyEqual(LastTarget, ValueTarget))
225       Вызывает ArraySetToConstantInplace(OutputBuffer, ValueTarget)
227     Иначе
229       Вызывает ArraySetToConstantInplace(OutputBuffer, 1.0f)
230       Вызывает ArrayFade(OutputBuffer, LastTarget, ValueTarget)
233   Иначе
235     Если (FMath::IsNearlyEqual(LastTarget, ValueTarget))
237       Вызывает OutputBuffer.Init(ValueTarget, InNumSamples)
239     Иначе
241       Объявляет — float SampleValue = LastTarget;
242       Объявляет — const float DeltaValue = (ValueTarget - LastTarget) / OutputBuffer.Num();
243       Цикл — for (int32 i = 0; i < OutputBuffer.Num(); ++i)
245         Записывает в OutputBuffer[i] значение SampleValue
246         Обновляет SampleValue операцией += с DeltaValue
252 Возвращает !FMath::IsNearlyEqual(LastTarget, ValueTarget)
```

<a id="sym-1352569"></a>

## Audio::FModulationDestination::UpdateModulator

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 255 · function

```
void Audio::FModulationDestination::UpdateModulator(const USoundModulatorBase * InModulator)
```

Передаёт управление SetModulators с аргументами { InModulator }. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает SetModulators({ InModulator })
```

<a id="sym-1352570"></a>

## Audio::FModulationDestination::UpdateModulators

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 260 · function

```
void Audio::FModulationDestination::UpdateModulators(const TSet<TObjectPtr<USoundModulatorBase>> & InModulators)
```

Передаёт управление SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает SetModulators(InModulators)
```

<a id="sym-1352571"></a>

## Audio::FModulationDestination::UpdateModulators

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 265 · function

```
void Audio::FModulationDestination::UpdateModulators(const TSet<USoundModulatorBase * > & InModulators)
```

Передаёт управление SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает SetModulators(InModulators)
```

<a id="sym-1352572"></a>

## Audio::FModulationDestination::UpdateModulators

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 270 · function

```
void Audio::FModulationDestination::UpdateModulators(const TSet<const USoundModulatorBase * > & InModulators)
```

Передаёт управление SetModulators с аргументами InModulators. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает SetModulators(InModulators)
```

<a id="sym-1352573"></a>

## Audio::FModulationDestination::SetModulators

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 275 · function

```
void Audio::FModulationDestination::SetModulators(const TSet<TObjectPtr<USoundModulatorBase>> & InModulators)
```

AST · строки 275–286

```
277 Объявляет — TArray<TUniquePtr<Audio::IModulatorSettings>> ProxySettings;
278 Вызывает Algo::TransformIf( InModulators, ProxySettings, [](const USoundModulatorBase* Mod) { return Mod != nullptr; }, [](const USoundModulatorBase* Mod) { return Mod->CreateProxySettings(); } )
285 Вызывает UpdateModulatorsInternal(MoveTemp(ProxySettings))
```

<a id="sym-1352574"></a>

## Audio::FModulationDestination::SetModulators::__anona3a0c25f0202

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 281 · function

```
Audio::FModulationDestination::SetModulators::__anona3a0c25f0202(const USoundModulatorBase* Mod)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — []
281 Возвращает Mod != nullptr
```

<a id="sym-1352575"></a>

## Audio::FModulationDestination::SetModulators::__anona3a0c25f0302

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 282 · function

```
Audio::FModulationDestination::SetModulators::__anona3a0c25f0302(const USoundModulatorBase* Mod)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — []
282 Возвращает Mod->CreateProxySettings()
```

<a id="sym-1352576"></a>

## Audio::FModulationDestination::SetModulators

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 288 · function

```
void Audio::FModulationDestination::SetModulators(const TSet<USoundModulatorBase * > & InModulators)
```

AST · строки 288–299

```
290 Объявляет — TArray<TUniquePtr<Audio::IModulatorSettings>> ProxySettings;
291 Вызывает Algo::TransformIf( InModulators, ProxySettings, [](const USoundModulatorBase* Mod) { return Mod != nullptr; }, [](const USoundModulatorBase* Mod) { return Mod->CreateProxySettings(); } )
298 Вызывает UpdateModulatorsInternal(MoveTemp(ProxySettings))
```

<a id="sym-1352577"></a>

## Audio::FModulationDestination::SetModulators::__anona3a0c25f0402

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 294 · function

```
Audio::FModulationDestination::SetModulators::__anona3a0c25f0402(const USoundModulatorBase* Mod)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — []
294 Возвращает Mod != nullptr
```

<a id="sym-1352578"></a>

## Audio::FModulationDestination::SetModulators::__anona3a0c25f0502

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 295 · function

```
Audio::FModulationDestination::SetModulators::__anona3a0c25f0502(const USoundModulatorBase* Mod)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Возвращает Mod->CreateProxySettings()
```

<a id="sym-1352579"></a>

## Audio::FModulationDestination::SetModulators

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 301 · function

```
void Audio::FModulationDestination::SetModulators(const TSet<const USoundModulatorBase * > & InModulators)
```

AST · строки 301–312

```
303 Объявляет — TArray<TUniquePtr<Audio::IModulatorSettings>> ProxySettings;
304 Вызывает Algo::TransformIf( InModulators, ProxySettings, [](const USoundModulatorBase* Mod) { return Mod != nullptr; }, [](const USoundModulatorBase* Mod) { return Mod->CreateProxySettings(); } )
311 Вызывает UpdateModulatorsInternal(MoveTemp(ProxySettings))
```

<a id="sym-1352580"></a>

## Audio::FModulationDestination::SetModulators::__anona3a0c25f0602

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 307 · function

```
Audio::FModulationDestination::SetModulators::__anona3a0c25f0602(const USoundModulatorBase* Mod)
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — []
307 Возвращает Mod != nullptr
```

<a id="sym-1352581"></a>

## Audio::FModulationDestination::SetModulators::__anona3a0c25f0702

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 308 · function

```
Audio::FModulationDestination::SetModulators::__anona3a0c25f0702(const USoundModulatorBase* Mod)
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — []
308 Возвращает Mod->CreateProxySettings()
```

<a id="sym-1352582"></a>

## Audio::FModulationDestination::ClearModulators

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 314 · function

```
void Audio::FModulationDestination::ClearModulators()
```

Передаёт управление DestinationData->ResetHandles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает DestinationData->ResetHandles()
```

<a id="sym-1352583"></a>

## Audio::FModulationDestination::FModulationDestinationData::SetHandles

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 319 · function

```
void Audio::FModulationDestination::FModulationDestinationData::SetHandles(TSet<FModulatorHandle> && NewHandles)
```

Границы Ctags · строки 319–323

```
321 Объявляет — FScopeLock Lock(&HandleCritSection);
322 Записывает в Handles значение MoveTemp(NewHandles)
```

<a id="sym-1352584"></a>

## Audio::FModulationDestination::FModulationDestinationData::operator =

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 325 · function

```
FModulationDestination::FModulationDestinationData & Audio::FModulationDestination::FModulationDestinationData::operator =(const FModulationDestinationData & InDestinationInfo)
```

Границы Ctags · строки 325–347

```
327 Записывает в DeviceId значение InDestinationInfo.DeviceId
328 Записывает в ValueTarget значение InDestinationInfo.ValueTarget
329 Записывает в bIsBuffered значение InDestinationInfo.bIsBuffered
330 Записывает в bValueNormalized значение InDestinationInfo.bValueNormalized
331 Записывает в OutputBuffer значение InDestinationInfo.OutputBuffer
333 Объявляет — TSet<FModulatorHandle> NewHandles;
335 Объявляет — FScopeLock OtherLock(&(InDestinationInfo.HandleCritSection));
336 Записывает в NewHandles значение InDestinationInfo.Handles
340 Объявляет — FScopeLock Lock(&HandleCritSection);
341 Записывает в Handles значение MoveTemp(NewHandles)
344 Записывает в Parameter значение InDestinationInfo.Parameter
346 Возвращает *this
```

<a id="sym-1352585"></a>

## Audio::FModulationDestination::FModulationDestinationData::operator =

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 349 · function

```
FModulationDestination::FModulationDestinationData & Audio::FModulationDestination::FModulationDestinationData::operator =(FModulationDestinationData && InDestinationInfo)
```

Границы Ctags · строки 349–371

```
351 Записывает в DeviceId значение MoveTemp(InDestinationInfo.DeviceId)
352 Записывает в ValueTarget значение MoveTemp(InDestinationInfo.ValueTarget)
353 Записывает в bIsBuffered значение MoveTemp(InDestinationInfo.bIsBuffered)
354 Записывает в bValueNormalized значение MoveTemp(InDestinationInfo.bValueNormalized)
355 Записывает в bHasProcessed значение MoveTemp(InDestinationInfo.bHasProcessed)
356 Записывает в OutputBuffer значение MoveTemp(InDestinationInfo.OutputBuffer)
358 Объявляет — TSet<FModulatorHandle> NewHandles;
360 Объявляет — FScopeLock OtherLock(&InDestinationInfo.HandleCritSection);
361 Записывает в NewHandles значение MoveTemp(InDestinationInfo.Handles)
364 Объявляет — FScopeLock Lock(&HandleCritSection);
365 Записывает в Handles значение MoveTemp(NewHandles)
368 Записывает в Parameter значение MoveTemp(InDestinationInfo.Parameter)
370 Возвращает *this
```

<a id="sym-1352586"></a>

## Audio::FModulationDestination::FModulationDestinationData::GetDeviceId

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 373 · function

```
const FDeviceId & Audio::FModulationDestination::FModulationDestinationData::GetDeviceId() const
```

Границы Ctags · строки 373–376

```
375 Возвращает DeviceId
```

<a id="sym-1352587"></a>

## Audio::FModulationDestination::FModulationDestinationData::GetParameter

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 378 · function

```
const FModulationParameter & Audio::FModulationDestination::FModulationDestinationData::GetParameter() const
```

Границы Ctags · строки 378–381

```
380 Возвращает Parameter
```

<a id="sym-1352588"></a>

## Audio::FModulationDestination::UpdateModulatorsInternal

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 383 · function

```
void Audio::FModulationDestination::UpdateModulatorsInternal(TArray<TUniquePtr<Audio::IModulatorSettings>> && ProxySettings)
```

AST · строки 383–423

```
385 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
386 Если (!AudioDeviceManager)
388   Завершает вызов без значения
391 Объявляет — const FDeviceId DeviceId = DestinationData->GetDeviceId();
392 Объявляет — FAudioDevice* AudioDevice = AudioDeviceManager->GetAudioDeviceRaw(DeviceId);
393 Если (!AudioDevice || !AudioDevice->IsModulationPluginEnabled() || !AudioDevice->ModulationInterface.IsValid())
395   Завершает вызов без значения
398 Вызывает FAudioThread::RunCommandOnAudioThread( [ DestinationDataPtr = TWeakPtr<FModulationDestinationData>(DestinationData), ModInterfacePtr = TWeakPtr<IAudioModulationManager>(AudioDevice->ModulationInterface), ModSettings = MoveTemp(ProxySettings) ]() mutable { TSharedPtr<FModulationDestinationData> DestDataPtr = DestinationDataPtr.Pin(); if (DestDataPtr.IsValid()) { TAudioModulationPtr ModPtr = ModInterfacePtr.Pin(); if (ModPtr.IsValid()) { TSet<FModulatorHandle> NewHandles; for (TUniquePtr<Audio::IModulatorSettings>& ModSetting : ModSettings) { Audio::FModulationParameter HandleParam = DestDataPtr->GetParameter(); NewHandles.Add(FModulatorHandle { *ModPtr.Get(), *ModSetting.Get(), MoveTemp(HandleParam) }); } DestDataPtr->SetHandles(MoveTemp(NewHandles)); return; } DestDataPtr->ResetHandles(); } })
```

<a id="sym-1352589"></a>

## Audio::FModulationDestination::UpdateModulatorsInternal::__anona3a0c25f0802

Source/Runtime/Engine/Private/SoundModulationDestination.cpp, строка 404 · function

```
Audio::FModulationDestination::UpdateModulatorsInternal::__anona3a0c25f0802()
```

Лямбда AST · строки 404–422

```
399 Захват лямбды — [ DestinationDataPtr = TWeakPtr<FModulationDestinationData>(DestinationData), ModInterfacePtr = TWeakPtr<IAudioModulationManager>(AudioDevice->ModulationInterface), ModSettings = MoveTemp(ProxySettings) ]
405 Объявляет — TSharedPtr<FModulationDestinationData> DestDataPtr = DestinationDataPtr.Pin();
406 Если (DestDataPtr.IsValid())
408   Объявляет — TAudioModulationPtr ModPtr = ModInterfacePtr.Pin();
409   Если (ModPtr.IsValid())
411     Объявляет — TSet<FModulatorHandle> NewHandles;
412     Перебор — for (TUniquePtr<Audio::IModulatorSettings>& ModSetting : ModSettings)
414       Объявляет — Audio::FModulationParameter HandleParam = DestDataPtr->GetParameter();
415       Вызывает NewHandles.Add(FModulatorHandle { *ModPtr.Get(), *ModSetting.Get(), MoveTemp(HandleParam) })
417     Вызывает DestDataPtr->SetHandles(MoveTemp(NewHandles))
418     Завершает вызов без значения
420   Вызывает DestDataPtr->ResetHandles()
```

<a id="sym-1352590"></a>

## USoundNode::USoundNode

Source/Runtime/Engine/Private/SoundNode.cpp, строка 32 · function

```
USoundNode::USoundNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–37

```
33 Инициализирует — : Super(ObjectInitializer)
35 Вызывает RandomStream.Initialize(FApp::bUseFixedSeed ? GetFName() : NAME_None)
36 Записывает в bIsRetainingAudio значение false
```

<a id="sym-1352591"></a>

## USoundNode::Serialize

Source/Runtime/Engine/Private/SoundNode.cpp, строка 40 · function

```
void USoundNode::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 40–60

```
42 Вызывает Super::Serialize(Ar)
44 Если (Ar.UEVer() >= VER_UE4_COOKED_ASSETS_IN_EDITOR_SUPPORT)
46   Объявляет — FStripDataFlags StripFlags(Ar);
47   Ветка препроцессора — #if WITH_EDITORONLY_DATA
48     Если (!StripFlags.IsEditorDataStripped())
50       Операция — Ar << GraphNode
54 Ветка препроцессора — #if WITH_EDITOR
55   Операция — else { Ar << GraphNode; }
```

<a id="sym-1352592"></a>

## USoundNode::CanBeClusterRoot

Source/Runtime/Engine/Private/SoundNode.cpp, строка 62 · function

```
bool USoundNode::CanBeClusterRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-1352593"></a>

## USoundNode::CanBeInCluster

Source/Runtime/Engine/Private/SoundNode.cpp, строка 67 · function

```
bool USoundNode::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-1352594"></a>

## USoundNode::AddReferencedObjects

Source/Runtime/Engine/Private/SoundNode.cpp, строка 73 · function

```
void USoundNode::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 73–79

```
75 Объявляет — USoundNode* This = CastChecked<USoundNode>(InThis);
76 Вызывает Collector.AddReferencedObject(This->GraphNode, This)
78 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1352595"></a>

## USoundNode::GetGraphNode

Source/Runtime/Engine/Private/SoundNode.cpp, строка 83 · function

```
UEdGraphNode * USoundNode::GetGraphNode() const
```

AST · строки 83–86

```
85 Возвращает GraphNode
```

<a id="sym-1352596"></a>

## USoundNode::GetNodeWaveInstanceHash

Source/Runtime/Engine/Private/SoundNode.cpp, строка 89 · function

```
UPTRINT USoundNode::GetNodeWaveInstanceHash(const UPTRINT ParentWaveInstanceHash,const USoundNode * ChildNode,const uint32 ChildIndex)
```

AST · строки 89–94

```
91 Вызывает checkf(ChildIndex < MAX_ALLOWED_CHILD_NODES, TEXT("Too many children (%d) in SoundCue '%s'"), ChildIndex, *CastChecked<USoundCue>(ChildNode->GetOuter())->GetFullName())
93 Возвращает GetNodeWaveInstanceHash(ParentWaveInstanceHash, reinterpret_cast<const UPTRINT>(ChildNode), ChildIndex)
```

<a id="sym-1352597"></a>

## USoundNode::GetNodeWaveInstanceHash

Source/Runtime/Engine/Private/SoundNode.cpp, строка 96 · function

```
UPTRINT USoundNode::GetNodeWaveInstanceHash(const UPTRINT ParentWaveInstanceHash,const UPTRINT ChildNodeHash,const uint32 ChildIndex)
```

AST · строки 96–107

```
98 Операция — #define USE_NEW_SOUNDCUE_NODE_HASH 1
99 Ветка препроцессора — #if USE_NEW_SOUNDCUE_NODE_HASH
100   Объявляет — const uint32 ChildHash = PointerHash(reinterpret_cast<const void*>(ChildNodeHash), GetTypeHash(ChildIndex));
101   Объявляет — const uint32 Hash = PointerHash(reinterpret_cast<const void*>(ParentWaveInstanceHash), ChildHash);
103   Возвращает static_cast<UPTRINT>(Hash)
104   Ветка препроцессора — #else
105     Возвращает ((ParentWaveInstanceHash << ChildIndex) ^ ChildNodeHash)
```

<a id="sym-1352598"></a>

## USoundNode::PrimeChildWavePlayers

Source/Runtime/Engine/Private/SoundNode.cpp, строка 109 · function

```
void USoundNode::PrimeChildWavePlayers(bool bRecurse)
```

AST · строки 109–149

```
117 Если (!BypassRetainInSoundNodesCVar && ManuallyPrimeChildNodesCVar && IsAsyncLoadingMultithreaded())
120   Объявляет — IAudioStreamingManager &Mgr = IStreamingManager::Get().GetAudioStreamingManager();
121   Перебор — for (USoundNode* ChildNode : ChildNodes)
123     Если (ChildNode)
125       Вызывает ChildNode->ConditionalPostLoad()
126       Если (bRecurse)
128         Вызывает ChildNode->PrimeChildWavePlayers(true)
131       Если (USoundNodeWavePlayer* WavePlayer = Cast<USoundNodeWavePlayer>(ChildNode))
133         Если (USoundWave* SoundWave = WavePlayer->GetSoundWave())
135           Объявляет — TSharedRef<const FSoundWaveProxy> SoundWaveProxy = SoundWave->GetSoundWaveProxy();
136           Если (SoundWave->IsStreaming() && SoundWave->GetNumChunks() > 1)
138             Вызывает Mgr.RequestChunk(SoundWaveProxy->GetSoundWaveDataRef(), 1, [](EAudioChunkLoadResult) {})
145 Иначе
147   Вызывает OverrideLoadingBehaviorOnChildWaves(bRecurse, ESoundWaveLoadingBehavior::PrimeOnLoad)
```

<a id="sym-1352599"></a>

## USoundNode::PrimeChildWavePlayers::__anon14012d070102

Source/Runtime/Engine/Private/SoundNode.cpp, строка 138 · function

```
USoundNode::PrimeChildWavePlayers::__anon14012d070102(EAudioChunkLoadResult)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — []
138 Пустое тело функции.
```

<a id="sym-1352600"></a>

## USoundNode::RetainChildWavePlayers

Source/Runtime/Engine/Private/SoundNode.cpp, строка 151 · function

```
void USoundNode::RetainChildWavePlayers(bool bRecurse)
```

Передаёт управление OverrideLoadingBehaviorOnChildWaves с аргументами bRecurse, ESoundWaveLoadingBehavior::RetainOnLoad. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает OverrideLoadingBehaviorOnChildWaves(bRecurse, ESoundWaveLoadingBehavior::RetainOnLoad)
```

<a id="sym-1352601"></a>

## USoundNode::OverrideLoadingBehaviorOnChildWaves

Source/Runtime/Engine/Private/SoundNode.cpp, строка 156 · function

```
void USoundNode::OverrideLoadingBehaviorOnChildWaves(const bool bRecurse,const ESoundWaveLoadingBehavior InLoadingBehavior)
```

AST · строки 156–187

```
158 Если (!BypassRetainInSoundNodesCVar)
161   Перебор — for (USoundNode* ChildNode : ChildNodes)
163     Если (ChildNode)
165       Вызывает ChildNode->ConditionalPostLoad()
166       Если (bRecurse)
168         Вызывает ChildNode->OverrideLoadingBehaviorOnChildWaves(true, InLoadingBehavior)
171       Если (USoundNodeWavePlayer* WavePlayer = Cast<USoundNodeWavePlayer>(ChildNode))
173         Объявляет — USoundWave* SoundWave = WavePlayer->GetSoundWave();
174         Если (SoundWave)
176           Вызывает SoundWave->OverrideLoadingBehavior(InLoadingBehavior)
183 Если (!GIsEditor && InLoadingBehavior == ESoundWaveLoadingBehavior::RetainOnLoad)
185   Записывает в bIsRetainingAudio значение true
```

<a id="sym-1352602"></a>

## USoundNode::ReleaseRetainerOnChildWavePlayers

Source/Runtime/Engine/Private/SoundNode.cpp, строка 189 · function

```
void USoundNode::ReleaseRetainerOnChildWavePlayers(bool bRecurse)
```

AST · строки 189–218

```
191 Если (bIsRetainingAudio)
194   Перебор — for (USoundNode* ChildNode : ChildNodes)
196     Если (ChildNode)
198       Вызывает ChildNode->ConditionalPostLoad()
199       Если (bRecurse)
201         Вызывает ChildNode->ReleaseRetainerOnChildWavePlayers(true)
204       Объявляет — USoundNodeWavePlayer* WavePlayer = Cast<USoundNodeWavePlayer>(ChildNode);
205       Если (WavePlayer != nullptr)
207         Объявляет — USoundWave* SoundWave = WavePlayer->GetSoundWave();
208         Если (SoundWave)
210           Вызывает SoundWave->ReleaseCompressedAudio()
217 Записывает в bIsRetainingAudio значение false
```

<a id="sym-1352603"></a>

## USoundNode::RemoveSoundWaveOnChildWavePlayers

Source/Runtime/Engine/Private/SoundNode.cpp, строка 220 · function

```
void USoundNode::RemoveSoundWaveOnChildWavePlayers()
```

AST · строки 220–241

```
223 Перебор — for (USoundNode* ChildNode : ChildNodes)
225   Если (ChildNode)
227     Вызывает ChildNode->ConditionalPostLoad()
228     Вызывает ChildNode->RemoveSoundWaveOnChildWavePlayers()
230     Объявляет — USoundNodeWavePlayer* WavePlayer = Cast<USoundNodeWavePlayer>(ChildNode);
231     Если (WavePlayer != nullptr)
233       Объявляет — USoundWave* SoundWave = WavePlayer->GetSoundWave();
234       Если (SoundWave && !WavePlayer->IsCurrentlyAsyncLoadingAsset())
236         Вызывает WavePlayer->ClearAssetReferences()
```

<a id="sym-1352604"></a>

## USoundNode::LoadChildWavePlayerAssets

Source/Runtime/Engine/Private/SoundNode.cpp, строка 243 · function

```
void USoundNode::LoadChildWavePlayerAssets(bool bAddToRoot,bool bRecurse)
```

AST · строки 243–266

```
246 Перебор — for (USoundNode* ChildNode : ChildNodes)
248   Если (ChildNode)
250     Если (bRecurse)
252       Вызывает ChildNode->LoadChildWavePlayerAssets(bAddToRoot, bRecurse)
255     Если (USoundNodeWavePlayer* WavePlayer = Cast<USoundNodeWavePlayer>(ChildNode))
257       Вызывает WavePlayer->LoadAsset(bAddToRoot)
259     Иначе
259       Если (USoundNodeQualityLevel* QualityNode = Cast<USoundNodeQualityLevel>(ChildNode))
262         Вызывает QualityNode->LoadChildWavePlayers(bAddToRoot, bRecurse)
```

<a id="sym-1352605"></a>

## USoundNode::BeginDestroy

Source/Runtime/Engine/Private/SoundNode.cpp, строка 268 · function

```
void USoundNode::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает Super::BeginDestroy()
```

<a id="sym-1352606"></a>

## USoundNode::ParseNodes

Source/Runtime/Engine/Private/SoundNode.cpp, строка 273 · function

```
void USoundNode::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 273–282

```
275 Цикл — for( int32 i = 0; i < ChildNodes.Num() && i < GetMaxChildNodes(); ++i )
277   Если ( ChildNodes[ i ] )
279     Вызывает ChildNodes[ i ]->ParseNodes( AudioDevice, GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[i], i), ActiveSound, ParseParams, WaveInstances )
```

<a id="sym-1352607"></a>

## USoundNode::GetAllNodes

Source/Runtime/Engine/Private/SoundNode.cpp, строка 284 · function

```
void USoundNode::GetAllNodes(TArray<USoundNode * > & SoundNodes)
```

AST · строки 284–294

```
286 Вызывает SoundNodes.Add( this )
287 Цикл — for( int32 i = 0; i < ChildNodes.Num(); ++i )
289   Если ( ChildNodes[ i ] )
291     Вызывает ChildNodes[ i ]->GetAllNodes( SoundNodes )
```

<a id="sym-1352608"></a>

## USoundNode::CreateStartingConnectors

Source/Runtime/Engine/Private/SoundNode.cpp, строка 296 · function

```
void USoundNode::CreateStartingConnectors()
```

AST · строки 296–304

```
298 Объявляет — int32 ConnectorsToMake = FMath::Max(1, GetMinChildNodes());
299 Цикл с условием — while (ConnectorsToMake > 0)
301   Вызывает InsertChildNode( ChildNodes.Num() )
302   Операция — --ConnectorsToMake
```

<a id="sym-1352609"></a>

## USoundNode::InsertChildNode

Source/Runtime/Engine/Private/SoundNode.cpp, строка 306 · function

```
void USoundNode::InsertChildNode(int32 Index)
```

AST · строки 306–317

```
308 Вызывает check( Index >= 0 && Index <= ChildNodes.Num() )
309 Объявляет — int32 MaxChildNodes = GetMaxChildNodes();
310 Если (MaxChildNodes > ChildNodes.Num())
312   Вызывает ChildNodes.InsertZeroed( Index )
313   Ветка препроцессора — #if WITH_EDITOR
314     Вызывает USoundCue::GetSoundCueAudioEditor()->CreateInputPin(GetGraphNode())
```

<a id="sym-1352610"></a>

## USoundNode::RemoveChildNode

Source/Runtime/Engine/Private/SoundNode.cpp, строка 319 · function

```
void USoundNode::RemoveChildNode(int32 Index)
```

AST · строки 319–327

```
321 Вызывает check( Index >= 0 && Index < ChildNodes.Num() )
322 Объявляет — int32 MinChildNodes = GetMinChildNodes();
323 Если (ChildNodes.Num() > MinChildNodes )
325   Вызывает ChildNodes.RemoveAt( Index )
```

<a id="sym-1352611"></a>

## USoundNode::SetChildNodes

Source/Runtime/Engine/Private/SoundNode.cpp, строка 330 · function

```
void USoundNode::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

AST · строки 330–338

```
332 Объявляет — int32 MaxChildNodes = GetMaxChildNodes();
333 Объявляет — int32 MinChildNodes = GetMinChildNodes();
334 Если (MaxChildNodes >= InChildNodes.Num() && InChildNodes.Num() >= MinChildNodes)
336   Записывает в ChildNodes значение InChildNodes
```

<a id="sym-1352612"></a>

## USoundNode::GetDuration

Source/Runtime/Engine/Private/SoundNode.cpp, строка 341 · function

```
float USoundNode::GetDuration()
```

AST · строки 341–354

```
344 Объявляет — float MaxDuration = 0.0f;
345 Перебор — for (USoundNode* ChildNode : ChildNodes)
347   Если (ChildNode)
349     Вызывает ChildNode->ConditionalPostLoad()
350     Записывает в MaxDuration значение FMath::Max(ChildNode->GetDuration(), MaxDuration)
353 Возвращает MaxDuration
```

<a id="sym-1352613"></a>

## USoundNode::GetMaxDistance

Source/Runtime/Engine/Private/SoundNode.cpp, строка 356 · function

```
float USoundNode::GetMaxDistance() const
```

AST · строки 356–368

```
358 Объявляет — float MaxDistance = 0.0f;
359 Перебор — for (USoundNode* ChildNode : ChildNodes)
361   Если (ChildNode)
363     Вызывает ChildNode->ConditionalPostLoad()
364     Записывает в MaxDistance значение FMath::Max(ChildNode->GetMaxDistance(), MaxDistance)
367 Возвращает MaxDistance
```

<a id="sym-1352614"></a>

## USoundNode::HasDelayNode

Source/Runtime/Engine/Private/SoundNode.cpp, строка 370 · function

```
bool USoundNode::HasDelayNode() const
```

AST · строки 370–384

```
372 Перебор — for (USoundNode* ChildNode : ChildNodes)
374   Если (ChildNode)
376     Вызывает ChildNode->ConditionalPostLoad()
377     Если (ChildNode->HasDelayNode())
379       Возвращает true
383 Возвращает false
```

<a id="sym-1352615"></a>

## USoundNode::HasConcatenatorNode

Source/Runtime/Engine/Private/SoundNode.cpp, строка 386 · function

```
bool USoundNode::HasConcatenatorNode() const
```

AST · строки 386–400

```
388 Перебор — for (USoundNode* ChildNode : ChildNodes)
390   Если (ChildNode)
392     Вызывает ChildNode->ConditionalPostLoad()
393     Если (ChildNode->HasConcatenatorNode())
395       Возвращает true
399 Возвращает false
```

<a id="sym-1352616"></a>

## USoundNode::HasAttenuationNode

Source/Runtime/Engine/Private/SoundNode.cpp, строка 402 · function

```
bool USoundNode::HasAttenuationNode() const
```

AST · строки 402–416

```
404 Перебор — for (USoundNode* ChildNode : ChildNodes)
406   Если (ChildNode)
408     Вызывает ChildNode->ConditionalPostLoad()
409     Если (ChildNode->HasAttenuationNode())
411       Возвращает true
415 Возвращает false
```

<a id="sym-1352617"></a>

## USoundNode::IsPlayWhenSilent

Source/Runtime/Engine/Private/SoundNode.cpp, строка 418 · function

```
bool USoundNode::IsPlayWhenSilent() const
```

AST · строки 418–432

```
420 Перебор — for (USoundNode* ChildNode : ChildNodes)
422   Если (ChildNode)
424     Вызывает ChildNode->ConditionalPostLoad()
425     Если (ChildNode->IsPlayWhenSilent())
427       Возвращает true
431 Возвращает false
```

<a id="sym-1352618"></a>

## USoundNode::GetNumSounds

Source/Runtime/Engine/Private/SoundNode.cpp, строка 434 · function

```
int32 USoundNode::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

AST · строки 434–449

```
438 Объявляет — int32 NumSounds = 0;
439 Цикл — for (int32 i = 0; i < ChildNodes.Num(); ++i)
441   Если (ChildNodes[i])
443     Объявляет — const UPTRINT ChildNodeWaveInstanceHash = GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[i], i);
444     Обновляет NumSounds операцией += с ChildNodes[i]->GetNumSounds(ChildNodeWaveInstanceHash, ActiveSound)
448 Возвращает NumSounds
```

<a id="sym-1352619"></a>

## USoundNode::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundNode.cpp, строка 452 · function

```
void USoundNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 452–457

```
454 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
456 Вызывает MarkPackageDirty()
```

<a id="sym-1352620"></a>

## USoundNode::PostLoad

Source/Runtime/Engine/Private/SoundNode.cpp, строка 459 · function

```
void USoundNode::PostLoad()
```

AST · строки 459–464

```
461 Вызывает Super::PostLoad()
463 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1352621"></a>

## USoundNode::PlaceNode

Source/Runtime/Engine/Private/SoundNode.cpp, строка 468 · function

```
void USoundNode::PlaceNode(int32 NodeColumn,int32 NodeRow,int32 RowCount)
```

AST · строки 468–472

```
470 Записывает в GraphNode->NodePosX значение (-150 * NodeColumn) - 100
471 Записывает в GraphNode->NodePosY значение (100 * NodeRow) - (50 * RowCount)
```

<a id="sym-1352622"></a>

## USoundNodeAssetReferencer::ShouldHardReferenceAsset

Source/Runtime/Engine/Private/SoundNodeAssetReferencer.cpp, строка 13 · function

```
bool USoundNodeAssetReferencer::ShouldHardReferenceAsset(const ITargetPlatform * TargetPlatform) const
```

AST с фрагментами · строки 13–82

```
15 Ветка препроцессора — #if MAKE_SOUNDWAVES_HARD_REFERENCES
16   Возвращает true
17   Ветка препроцессора — #else
18     Если (TargetPlatform)
20       Если (const FPlatformAudioCookOverrides* CookOverrides = FPlatformCompressionUtilities::GetCookOverrides(*TargetPlatform->IniPlatformName()))
23         Если (CookOverrides->SoundCueCookQualityIndex != INDEX_NONE)
25           Вызывает UE_LOGF(LogAudio, Verbose, "HARD reffing '%ls:%ls', as we are cooking using quality '%ls'", *GetNameSafe(GetOuter()), *GetName(), *GetDefault<UAudioSettings>()->FindQualityNameByIndex(CookOverrides->SoundCueCookQualityIndex) )
30           Возвращает true
35     Объявляет — bool bShouldHardReference = true;
36     Если (USoundCue* Cue = Cast<USoundCue>(GetOuter()))
38       Объявляет — TArray<USoundNodeQualityLevel*> QualityNodes;
39       Объявляет — TArray<USoundNodeAssetReferencer*> WavePlayers;
40       Вызывает Cue->RecursiveFindNode(Cue->FirstNode, QualityNodes)
42       Перебор — for (USoundNodeQualityLevel* QualityNode : QualityNodes)
44         Вызывает WavePlayers.Reset()
45         Вызывает Cue->RecursiveFindNode(QualityNode, WavePlayers)
46         Если (WavePlayers.Contains(this))
48           Записывает в bShouldHardReference значение false
49           Выходит из ближайшего цикла или switch — break;
53       Ветка препроцессора — #if ASYNC_LOAD_RANDOMIZED_SOUNDS
54         Если (bShouldHardReference)
57           Объявляет — TArray<USoundNodeRandom*> RandomNodes;
58           Вызывает Cue->RecursiveFindNode(Cue->FirstNode, RandomNodes)
60           Перебор — for (USoundNodeRandom* RandomNode : RandomNodes)
62             Вызывает WavePlayers.Reset()
63             Вызывает Cue->RecursiveFindNode(RandomNode, WavePlayers)
64             Если (WavePlayers.Contains(this))
66               Записывает в bShouldHardReference значение false
67               Выходит из ближайшего цикла или switch — break;
74     Вызывает UE_LOGF(LogAudio, Verbose, "%ls reffing '%ls:%ls'.", bShouldHardReference ? TEXT("HARD") : TEXT("SOFT"), *GetNameSafe(GetOuter()), *GetName() )
80     Возвращает bShouldHardReference
```

<a id="sym-1352623"></a>

## USoundNodeAssetReferencer::PostEditImport

Source/Runtime/Engine/Private/SoundNodeAssetReferencer.cpp, строка 85 · function

```
void USoundNodeAssetReferencer::PostEditImport()
```

AST · строки 85–90

```
87 Вызывает Super::PostEditImport()
89 Вызывает LoadAsset()
```

<a id="sym-1352624"></a>

## USoundNodeAttenuation::USoundNodeAttenuation

Source/Runtime/Engine/Private/SoundNodeAttenuation.cpp, строка 13 · function

```
USoundNodeAttenuation::USoundNodeAttenuation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1352625"></a>

## USoundNodeAttenuation::GetMaxDistance

Source/Runtime/Engine/Private/SoundNodeAttenuation.cpp, строка 18 · function

```
float USoundNodeAttenuation::GetMaxDistance() const
```

AST · строки 18–36

```
20 Объявляет — float MaxDistance = FAudioDevice::GetMaxWorldDistance();
21 Объявляет — const FSoundAttenuationSettings* Settings = GetAttenuationSettingsToApply();
22 Если (Settings)
24   Записывает в MaxDistance значение Settings->GetMaxDimension()
27 Перебор — for (USoundNode* ChildNode : ChildNodes)
29   Если (ChildNode)
31     Вызывает ChildNode->ConditionalPostLoad()
32     Записывает в MaxDistance значение FMath::Max(ChildNode->GetMaxDistance(), MaxDistance)
35 Возвращает MaxDistance
```

<a id="sym-1352626"></a>

## USoundNodeAttenuation::GetAttenuationSettingsToApply

Source/Runtime/Engine/Private/SoundNodeAttenuation.cpp, строка 38 · function

```
const FSoundAttenuationSettings * USoundNodeAttenuation::GetAttenuationSettingsToApply() const
```

AST · строки 38–52

```
40 Объявляет — const FSoundAttenuationSettings* Settings = nullptr;
42 Если (bOverrideAttenuation)
44   Записывает в Settings значение &AttenuationOverrides
46 Иначе
46   Если (AttenuationSettings)
48     Записывает в Settings значение &AttenuationSettings->Attenuation
51 Возвращает Settings
```

<a id="sym-1352627"></a>

## USoundNodeAttenuation::ParseNodes

Source/Runtime/Engine/Private/SoundNodeAttenuation.cpp, строка 54 · function

```
void USoundNodeAttenuation::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 54–72

```
56 Объявляет — FSoundParseParameters UpdatedParseParams = ParseParams;
58 Объявляет — const FSoundAttenuationSettings* Settings = (ActiveSound.bAllowSpatialization ? GetAttenuationSettingsToApply() : nullptr);
59 Если (Settings)
62   Вызывает check(AudioDevice)
63   Объявляет — const int32 ClosestListenerIndex = AudioDevice->FindClosestListenerIndex(UpdatedParseParams.Transform);
64   Вызывает ActiveSound.ParseAttenuation(UpdatedParseParams, ClosestListenerIndex, *Settings)
66 Иначе
68   Записывает в UpdatedParseParams.bUseSpatialization значение false
71 Вызывает Super::ParseNodes(AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParseParams, WaveInstances)
```

<a id="sym-1352628"></a>

## USoundNodeBranch::USoundNodeBranch

Source/Runtime/Engine/Private/SoundNodeBranch.cpp, строка 15 · function

```
USoundNodeBranch::USoundNodeBranch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1352629"></a>

## USoundNodeBranch::ParseNodes

Source/Runtime/Engine/Private/SoundNodeBranch.cpp, строка 20 · function

```
void USoundNodeBranch::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 20–35

```
22 Объявляет — BranchPurpose BranchToUse = BranchPurpose::ParameterUnset;
24 Объявляет — FAudioParameter ParamValue;
25 Если (ActiveSound.GetTransmitter()->GetParameter(BoolParameterName, ParamValue))
27   Записывает в BranchToUse значение (ParamValue.BoolParam ? BranchPurpose::ParameterTrue : BranchPurpose::ParameterFalse)
30 Объявляет — const int32 ChildNodeIndex = (int32)BranchToUse;
31 Если (ChildNodeIndex < ChildNodes.Num() && ChildNodes[ChildNodeIndex])
33   Вызывает ChildNodes[ChildNodeIndex]->ParseNodes(AudioDevice, GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[ChildNodeIndex], ChildNodeIndex), ActiveSound, ParseParams, WaveInstances)
```

<a id="sym-1352630"></a>

## USoundNodeBranch::GetInputPinName

Source/Runtime/Engine/Private/SoundNodeBranch.cpp, строка 38 · function

```
FText USoundNodeBranch::GetInputPinName(int32 PinIndex) const
```

AST · строки 38–54

```
40 Объявляет — const BranchPurpose Branch = (BranchPurpose)PinIndex;
41 Выбор ветви — switch (Branch)
43   Ветка BranchPurpose::ParameterTrue
44     Возвращает LOCTEXT("True", "True")
46   Ветка BranchPurpose::ParameterFalse
47     Возвращает LOCTEXT("False", "False")
49   Ветка BranchPurpose::ParameterUnset
50     Возвращает LOCTEXT("ParamUnset", "Parameter Unset")
53 Возвращает Super::GetInputPinName(PinIndex)
```

<a id="sym-1352631"></a>

## USoundNodeBranch::GetTitle

Source/Runtime/Engine/Private/SoundNodeBranch.cpp, строка 56 · function

```
FText USoundNodeBranch::GetTitle() const
```

AST · строки 56–63

```
58 Объявляет — FFormatNamedArguments Arguments;
59 Вызывает Arguments.Add(TEXT("Description"), Super::GetTitle())
60 Вызывает Arguments.Add(TEXT("ParameterName"), FText::FromName(BoolParameterName))
62 Возвращает FText::Format(LOCTEXT("Title", "{Description} ({ParameterName})"), Arguments)
```

<a id="sym-1352632"></a>

## USoundNodeConcatenator::USoundNodeConcatenator

Source/Runtime/Engine/Private/SoundNodeConcatenator.cpp, строка 26 · function

```
USoundNodeConcatenator::USoundNodeConcatenator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–29

```
27 Инициализирует — : Super(ObjectInitializer)
28 Пустое тело функции.
```

<a id="sym-1352633"></a>

## USoundNodeConcatenator::NotifyWaveInstanceFinished

Source/Runtime/Engine/Private/SoundNodeConcatenator.cpp, строка 31 · function

```
bool USoundNodeConcatenator::NotifyWaveInstanceFinished(FWaveInstance * WaveInstance)
```

AST · строки 31–65

```
33 Объявляет — FActiveSound& ActiveSound = *WaveInstance->ActiveSound;
34 Объявляет — const UPTRINT NodeWaveInstanceHash = WaveInstance->NotifyBufferFinishedHooks.GetHashForNode(this);
35 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(FSoundNodeConcatenatorPayload))
36 Вызывает DECLARE_SOUNDNODE_ELEMENT(FSoundNodeConcatenatorPayload, ConcatenatorPayload)
37 Вызывает check( *RequiresInitialization == 0 )
42 Операция — ConcatenatorPayload.CurrentChildNodeSoundIndex++
43 Если (ConcatenatorPayload.NodeIndex < ChildNodes.Num())
45   Если (ConcatenatorPayload.CurrentChildNodeSoundIndex == ConcatenatorPayload.CurrentChildNodeNumSound)
48     Цикл — for (++ConcatenatorPayload.NodeIndex; ConcatenatorPayload.NodeIndex < ChildNodes.Num(); ++ConcatenatorPayload.NodeIndex)
50       Если (ChildNodes[ConcatenatorPayload.NodeIndex])
52         Выходит из ближайшего цикла или switch — break;
56     Записывает в ConcatenatorPayload.CurrentChildNodeSoundIndex значение 0
59     Записывает в WaveInstance->bIsStarted значение false
60     Записывает в WaveInstance->bIsFinished значение false
64 Возвращает (ConcatenatorPayload.NodeIndex < ChildNodes.Num())
```

<a id="sym-1352634"></a>

## USoundNodeConcatenator::GetDuration

Source/Runtime/Engine/Private/SoundNodeConcatenator.cpp, строка 68 · function

```
float USoundNodeConcatenator::GetDuration()
```

AST · строки 68–81

```
71 Объявляет — float Duration = 0.0f;
72 Цикл — for (int32 ChildNodeIndex = 0; ChildNodeIndex < ChildNodes.Num(); ChildNodeIndex++)
74   Объявляет — USoundNode* ChildNode = ChildNodes[ChildNodeIndex];
75   Если (ChildNode)
77     Обновляет Duration операцией += с ChildNode->GetDuration()
80 Возвращает Duration
```

<a id="sym-1352635"></a>

## USoundNodeConcatenator::GetNumSounds

Source/Runtime/Engine/Private/SoundNodeConcatenator.cpp, строка 83 · function

```
int32 USoundNodeConcatenator::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

AST · строки 83–87

```
86 Возвращает 1
```

<a id="sym-1352636"></a>

## USoundNodeConcatenator::CreateStartingConnectors

Source/Runtime/Engine/Private/SoundNodeConcatenator.cpp, строка 89 · function

```
void USoundNodeConcatenator::CreateStartingConnectors()
```

AST · строки 89–94

```
92 Вызывает InsertChildNode( ChildNodes.Num() )
93 Вызывает InsertChildNode( ChildNodes.Num() )
```

<a id="sym-1352637"></a>

## USoundNodeConcatenator::InsertChildNode

Source/Runtime/Engine/Private/SoundNodeConcatenator.cpp, строка 97 · function

```
void USoundNodeConcatenator::InsertChildNode(int32 Index)
```

AST · строки 97–102

```
99 Вызывает Super::InsertChildNode( Index )
100 Вызывает InputVolume.InsertUninitialized( Index )
101 Записывает в InputVolume[ Index ] значение 1.0f
```

<a id="sym-1352638"></a>

## USoundNodeConcatenator::RemoveChildNode

Source/Runtime/Engine/Private/SoundNodeConcatenator.cpp, строка 105 · function

```
void USoundNodeConcatenator::RemoveChildNode(int32 Index)
```

AST · строки 105–109

```
107 Вызывает Super::RemoveChildNode( Index )
108 Вызывает InputVolume.RemoveAt( Index )
```

<a id="sym-1352639"></a>

## USoundNodeConcatenator::ParseNodes

Source/Runtime/Engine/Private/SoundNodeConcatenator.cpp, строка 111 · function

```
void USoundNodeConcatenator::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 111–170

```
114 Объявляет — FSoundNodeConcatenatorPayload LocalPayload;
117 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(FSoundNodeConcatenatorPayload))
118 Вызывает DECLARE_SOUNDNODE_ELEMENT(FSoundNodeConcatenatorPayload, ConcatenatorPayload)
121 Если (*RequiresInitialization)
123   Записывает в ConcatenatorPayload.NodeIndex значение 0
124   Записывает в ConcatenatorPayload.CurrentChildNodeSoundIndex значение 0
125   Записывает в ConcatenatorPayload.CurrentChildNodeNumSound значение 0
126   Записывает в *RequiresInitialization значение false
129 Записывает в ConcatenatorPayload.CurrentChildNodeNumSound значение 0
131 Записывает в LocalPayload значение ConcatenatorPayload
135 Цикл с условием — while (LocalPayload.NodeIndex < ChildNodes.Num())
137   Объявляет — USoundNode* ChildNode = ChildNodes[LocalPayload.NodeIndex];
138   Если (ChildNode)
141     Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
142     Вызывает UpdatedParams.NotifyBufferFinishedHooks.AddNotify(this, NodeWaveInstanceHash)
143     Обновляет UpdatedParams.VolumeMultiplier операцией *= с InputVolume[LocalPayload.NodeIndex]
145     Объявляет — const int32 NumWaveInstancesBeforeParse = WaveInstances.Num();
147     Объявляет — const UPTRINT ChildNodeWaveInstanceHash = GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNode, LocalPayload.NodeIndex);
148     Вызывает ChildNode->ParseNodes(AudioDevice, ChildNodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances)
151     Если (WaveInstances.Num() > NumWaveInstancesBeforeParse)
153       Объявляет — const int32 NumChildSounds = ChildNode->GetNumSounds(ChildNodeWaveInstanceHash, ActiveSound);
156       Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(FSoundNodeConcatenatorPayload))
157       Вызывает DECLARE_SOUNDNODE_ELEMENT(FSoundNodeConcatenatorPayload, ConcatenatorPayload)
159       Записывает в ConcatenatorPayload значение LocalPayload
160       Записывает в ConcatenatorPayload.CurrentChildNodeNumSound значение NumChildSounds
162       Выходит из ближайшего цикла или switch — break;
167   Записывает в LocalPayload.CurrentChildNodeSoundIndex значение 0
168   Операция — ++LocalPayload.NodeIndex
```

<a id="sym-1352640"></a>

## USoundNodeConcatenator::SetChildNodes

Source/Runtime/Engine/Private/SoundNodeConcatenator.cpp, строка 173 · function

```
void USoundNodeConcatenator::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

AST · строки 173–191

```
175 Вызывает Super::SetChildNodes(InChildNodes)
177 Если (InputVolume.Num() < ChildNodes.Num())
179   Цикл с условием — while (InputVolume.Num() < ChildNodes.Num())
181     Объявляет — int32 NewIndex = InputVolume.Num();
182     Вызывает InputVolume.InsertUninitialized(NewIndex)
183     Записывает в InputVolume[ NewIndex ] значение 1.0f
186 Иначе
186   Если (InputVolume.Num() > ChildNodes.Num())
188     Объявляет — const int32 NumToRemove = InputVolume.Num() - ChildNodes.Num();
189     Вызывает InputVolume.RemoveAt(InputVolume.Num() - NumToRemove, NumToRemove)
```

<a id="sym-1352641"></a>

## USoundNodeDelay::USoundNodeDelay

Source/Runtime/Engine/Private/SoundNodeDelay.cpp, строка 25 · function

```
USoundNodeDelay::USoundNodeDelay(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–31

```
26 Инициализирует — : Super(ObjectInitializer)
28 Записывает в DelayMin значение 0.0f
29 Записывает в DelayMax значение 0.0f
```

<a id="sym-1352642"></a>

## USoundNodeDelay::ParseNodes

Source/Runtime/Engine/Private/SoundNodeDelay.cpp, строка 33 · function

```
void USoundNodeDelay::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 33–82

```
35 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD( sizeof(FSoundNodeDelayPayload) )
36 Вызывает DECLARE_SOUNDNODE_ELEMENT(FSoundNodeDelayPayload, SoundNodeDelayPayload )
39 Если ( *RequiresInitialization )
41   Записывает в *RequiresInitialization значение false
43   Объявляет — const float ActualDelay = FMath::Max(0.f, DelayMax + ( ( DelayMin - DelayMax ) * RandomStream.FRand() ));
45   Если (PrimeDelayedSoundNodesCVar != 0)
47     Вызывает PrimeChildWavePlayers(true)
50   Если (ActualDelay > 0.0f && ParseParams.StartTime >= ActualDelay)
52     Записывает в SoundNodeDelayPayload.StartTimeModifier значение ActualDelay
53     Записывает в SoundNodeDelayPayload.EndOfDelay значение -1.f
55     Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
56     Обновляет UpdatedParams.StartTime операцией -= с SoundNodeDelayPayload.StartTimeModifier
58     Вызывает Super::ParseNodes( AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances )
59     Завершает вызов без значения
61   Иначе
63     Записывает в SoundNodeDelayPayload.StartTimeModifier значение 0.0f
64     Записывает в SoundNodeDelayPayload.EndOfDelay значение ActiveSound.PlaybackTime + ActualDelay - ParseParams.StartTime
69 Если (SoundNodeDelayPayload.EndOfDelay > ActiveSound.PlaybackTime )
72   Записывает в ActiveSound.bFinished значение false
75 Иначе
77   Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
78   Обновляет UpdatedParams.StartTime операцией -= с SoundNodeDelayPayload.StartTimeModifier
80   Вызывает Super::ParseNodes( AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances )
```

<a id="sym-1352643"></a>

## USoundNodeDelay::GetDuration

Source/Runtime/Engine/Private/SoundNodeDelay.cpp, строка 84 · function

```
float USoundNodeDelay::GetDuration()
```

AST · строки 84–95

```
87 Объявляет — float ChildDuration = 0.0f;
88 Если (ChildNodes[0])
90   Записывает в ChildDuration значение ChildNodes[0]->GetDuration()
94 Возвращает ChildDuration + DelayMax
```

<a id="sym-1352644"></a>

## USoundNodeDialoguePlayer::USoundNodeDialoguePlayer

Source/Runtime/Engine/Private/SoundNodeDialoguePlayer.cpp, строка 14 · function

```
USoundNodeDialoguePlayer::USoundNodeDialoguePlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-1352645"></a>

## USoundNodeDialoguePlayer::ParseNodes

Source/Runtime/Engine/Private/SoundNodeDialoguePlayer.cpp, строка 19 · function

```
void USoundNodeDialoguePlayer::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 19–45

```
21 Объявляет — USoundBase* SoundBase = GetDialogueWave() ? GetDialogueWave()->GetWaveFromContext(DialogueWaveParameter.Context) : NULL;
22 Если (SoundBase)
24   Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(uint8))
25   Если (*RequiresInitialization)
27     Записывает в *RequiresInitialization значение 0
28     Если (const UDialogueSoundWaveProxy* Proxy = Cast<UDialogueSoundWaveProxy>(SoundBase))
30       Вызывает OnDialogueSoundWaveProxyParsed.Broadcast(ActiveSound, Proxy)
34   Если (bLooping)
36     Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
37     Записывает в UpdatedParams.bLooping значение true
38     Вызывает SoundBase->Parse(AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances)
40   Иначе
42     Вызывает SoundBase->Parse(AudioDevice, NodeWaveInstanceHash, ActiveSound, ParseParams, WaveInstances)
```

<a id="sym-1352646"></a>

## USoundNodeDialoguePlayer::GetDuration

Source/Runtime/Engine/Private/SoundNodeDialoguePlayer.cpp, строка 47 · function

```
float USoundNodeDialoguePlayer::GetDuration()
```

AST · строки 47–63

```
49 Объявляет — USoundBase* SoundBase = GetDialogueWave() ? GetDialogueWave()->GetWaveFromContext(DialogueWaveParameter.Context) : NULL;
50 Объявляет — float Duration = 0.f;
51 Если (SoundBase)
53   Если (bLooping)
55     Записывает в Duration значение INDEFINITELY_LOOPING_DURATION
57   Иначе
59     Записывает в Duration значение SoundBase->GetDuration()
62 Возвращает Duration
```

<a id="sym-1352647"></a>

## USoundNodeDialoguePlayer::GetMaxChildNodes

Source/Runtime/Engine/Private/SoundNodeDialoguePlayer.cpp, строка 66 · function

```
int32 USoundNodeDialoguePlayer::GetMaxChildNodes() const
```

AST · строки 66–69

```
68 Возвращает 0
```

<a id="sym-1352648"></a>

## USoundNodeDialoguePlayer::GetTitle

Source/Runtime/Engine/Private/SoundNodeDialoguePlayer.cpp, строка 72 · function

```
FText USoundNodeDialoguePlayer::GetTitle() const
```

AST · строки 72–99

```
74 Объявляет — FText DialogueWaveName;
75 Если (GetDialogueWave())
77   Записывает в DialogueWaveName значение FText::FromString(GetDialogueWave()->GetFName().ToString())
79 Иначе
81   Записывает в DialogueWaveName значение LOCTEXT("NoDialogueWave", "NONE")
84 Объявляет — FText Title;
86 Объявляет — FFormatNamedArguments Arguments;
87 Вызывает Arguments.Add(TEXT("Description"), Super::GetTitle())
88 Вызывает Arguments.Add(TEXT("DialogueWaveName"), DialogueWaveName)
89 Если (bLooping)
91   Записывает в Title значение FText::Format(LOCTEXT("LoopingDialogueWaveDescription", "Looping {Description} : {DialogueWaveName}"), Arguments)
93 Иначе
95   Записывает в Title значение FText::Format(LOCTEXT("NonLoopingDialogueWaveDescription", "{Description} : {DialogueWaveName}"), Arguments)
98 Возвращает Title
```

<a id="sym-1352649"></a>

## USoundNodeDialoguePlayer::SetDialogueWave

Source/Runtime/Engine/Private/SoundNodeDialoguePlayer.cpp, строка 102 · function

```
void USoundNodeDialoguePlayer::SetDialogueWave(UDialogueWave * Value)
```

Выполняет присваивание DialogueWaveParameter.DialogueWave из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в DialogueWaveParameter.DialogueWave значение Value
```

<a id="sym-1352650"></a>

## USoundNodeDialoguePlayer::GetContextualDialogueSoundWaveProxy

Source/Runtime/Engine/Private/SoundNodeDialoguePlayer.cpp, строка 107 · function

```
const UDialogueSoundWaveProxy * USoundNodeDialoguePlayer::GetContextualDialogueSoundWaveProxy() const
```

AST · строки 107–122

```
109 Объявляет — const UDialogueWave* DialogueWave = GetDialogueWave();
111 Если (IsValid(DialogueWave))
113   Объявляет — const USoundBase* SoundBase = DialogueWave ? DialogueWave->GetWaveFromContext(DialogueWaveParameter.Context) : NULL;
114   Если (IsValid(SoundBase))
116     Объявляет — const UDialogueSoundWaveProxy* Proxy = Cast<UDialogueSoundWaveProxy>(SoundBase);
117     Вызывает check(IsValid(Proxy))
118     Возвращает Proxy
121 Возвращает nullptr
```

<a id="sym-1352651"></a>

## USoundNodeDialoguePlayer::GetDialogueWave

Source/Runtime/Engine/Private/SoundNodeDialoguePlayer.cpp, строка 124 · function

```
UDialogueWave * USoundNodeDialoguePlayer::GetDialogueWave() const
```

AST · строки 124–127

```
126 Возвращает DialogueWaveParameter.DialogueWave
```

<a id="sym-1352652"></a>

## USoundNodeDistanceCrossFade::USoundNodeDistanceCrossFade

Source/Runtime/Engine/Private/SoundNodeDistanceCrossFade.cpp, строка 12 · function

```
USoundNodeDistanceCrossFade::USoundNodeDistanceCrossFade(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1352653"></a>

## USoundNodeDistanceCrossFade::GetMaxDistance

Source/Runtime/Engine/Private/SoundNodeDistanceCrossFade.cpp, строка 17 · function

```
float USoundNodeDistanceCrossFade::GetMaxDistance() const
```

AST · строки 17–46

```
19 Объявляет — float MaxDistance = 0.0f;
21 Цикл — for (int32 CrossFadeIndex = 0; CrossFadeIndex < CrossFadeInput.Num(); CrossFadeIndex++)
23   Объявляет — float FadeInDistanceMax = CrossFadeInput[CrossFadeIndex].FadeInDistanceEnd;
24   Объявляет — float FadeOutDistanceMax = CrossFadeInput[CrossFadeIndex].FadeOutDistanceEnd;
26   Если (FadeInDistanceMax > MaxDistance)
28     Записывает в MaxDistance значение FadeInDistanceMax
31   Если (FadeOutDistanceMax > MaxDistance)
33     Записывает в MaxDistance значение FadeOutDistanceMax
37 Перебор — for (USoundNode* ChildNode : ChildNodes)
39   Если (ChildNode)
41     Вызывает ChildNode->ConditionalPostLoad()
42     Записывает в MaxDistance значение FMath::Max(ChildNode->GetMaxDistance(), MaxDistance)
45 Возвращает MaxDistance
```

<a id="sym-1352654"></a>

## USoundNodeDistanceCrossFade::ParseNodes

Source/Runtime/Engine/Private/SoundNodeDistanceCrossFade.cpp, строка 49 · function

```
void USoundNodeDistanceCrossFade::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 49–128

```
51 Объявляет — int32 NumSoundsActive = 0;
53 Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
54 Цикл — for( int32 ChildNodeIndex = 0; ChildNodeIndex < ChildNodes.Num(); ChildNodeIndex++ )
56   Если ( ChildNodes[ ChildNodeIndex ] != NULL )
59     Объявляет — const float FadeInDistanceMin = CrossFadeInput[ ChildNodeIndex ].FadeInDistanceStart;
60     Объявляет — const float FadeInDistanceMax = CrossFadeInput[ ChildNodeIndex ].FadeInDistanceEnd;
62     Объявляет — const float FadeOutDistanceMin = CrossFadeInput[ ChildNodeIndex ].FadeOutDistanceStart;
63     Объявляет — const float FadeOutDistanceMax = CrossFadeInput[ ChildNodeIndex ].FadeOutDistanceEnd;
66     Объявляет — const float Distance = GetCurrentDistance(AudioDevice, ActiveSound, ParseParams);
69     Объявляет — float VolumeToSet = 1.0f;
73     Если ( !AllowCrossfading(ActiveSound) )
75       Записывает в VolumeToSet значение CrossFadeInput[ ChildNodeIndex ].Volume
77     Иначе
77       Если ( ( Distance >= FadeInDistanceMin ) && ( Distance <= FadeInDistanceMax ) )
79         Записывает в VolumeToSet значение (FadeInDistanceMax > 0.f ? CrossFadeInput[ ChildNodeIndex ].Volume * ( 0.0f + ( Distance - FadeInDistanceMin ) / ( FadeInDistanceMax - FadeInDistanceMin ) ) : CrossFadeInput[ ChildNodeIndex ].Volume)
83       Иначе
83         Если ( ( Distance >= FadeOutDistanceMin ) && ( Distance <= FadeOutDistanceMax ) )
85           Записывает в VolumeToSet значение (FadeOutDistanceMax > 0.f ? CrossFadeInput[ ChildNodeIndex ].Volume * ( 1.0f - ( Distance - FadeOutDistanceMin ) / ( FadeOutDistanceMax - FadeOutDistanceMin ) ) : 0.f)
90         Иначе
90           Если ( ( Distance >= FadeInDistanceMax ) && ( Distance <= FadeOutDistanceMin ) )
92             Записывает в VolumeToSet значение CrossFadeInput[ ChildNodeIndex ].Volume
96           Иначе
99             Записывает в VolumeToSet значение 0.f
102     Если (VolumeToSet > 0.0f)
104       Операция — ++NumSoundsActive
107     Записывает в UpdatedParams.Volume значение ParseParams.Volume * VolumeToSet
109     Объявляет — const bool bWasFinished = ActiveSound.bFinished;
110     Объявляет — const int32 WaveInstanceCount = WaveInstances.Num();
113     Вызывает ChildNodes[ ChildNodeIndex ]->ParseNodes( AudioDevice, GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[ChildNodeIndex], ChildNodeIndex), ActiveSound, UpdatedParams, WaveInstances )
116     Если (bWasFinished && VolumeToSet <= 0.f && WaveInstanceCount == WaveInstances.Num() && !ActiveSound.GetSound()->IsLooping())
118       Записывает в ActiveSound.bFinished значение true
124 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(int32))
125 Вызывает DECLARE_SOUNDNODE_ELEMENT(int32, NumSoundsUsedInCrossFade)
127 Записывает в NumSoundsUsedInCrossFade значение NumSoundsActive
```

<a id="sym-1352655"></a>

## USoundNodeDistanceCrossFade::GetNumSounds

Source/Runtime/Engine/Private/SoundNodeDistanceCrossFade.cpp, строка 130 · function

```
int32 USoundNodeDistanceCrossFade::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

AST · строки 130–136

```
132 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(int32))
133 Вызывает DECLARE_SOUNDNODE_ELEMENT(int32, NumSoundsUsedInCrossFade)
135 Возвращает NumSoundsUsedInCrossFade
```

<a id="sym-1352656"></a>

## USoundNodeDistanceCrossFade::CreateStartingConnectors

Source/Runtime/Engine/Private/SoundNodeDistanceCrossFade.cpp, строка 139 · function

```
void USoundNodeDistanceCrossFade::CreateStartingConnectors()
```

AST · строки 139–144

```
142 Вызывает InsertChildNode( ChildNodes.Num() )
143 Вызывает InsertChildNode( ChildNodes.Num() )
```

<a id="sym-1352657"></a>

## USoundNodeDistanceCrossFade::InsertChildNode

Source/Runtime/Engine/Private/SoundNodeDistanceCrossFade.cpp, строка 147 · function

```
void USoundNodeDistanceCrossFade::InsertChildNode(int32 Index)
```

AST · строки 147–156

```
149 Вызывает Super::InsertChildNode( Index )
151 Если (Index >= CrossFadeInput.Num())
153   Вызывает CrossFadeInput.InsertZeroed(Index)
154   Записывает в CrossFadeInput[Index].Volume значение 1.0f
```

<a id="sym-1352658"></a>

## USoundNodeDistanceCrossFade::RemoveChildNode

Source/Runtime/Engine/Private/SoundNodeDistanceCrossFade.cpp, строка 159 · function

```
void USoundNodeDistanceCrossFade::RemoveChildNode(int32 Index)
```

AST · строки 159–163

```
161 Вызывает Super::RemoveChildNode( Index )
162 Вызывает CrossFadeInput.RemoveAt( Index )
```

<a id="sym-1352659"></a>

## USoundNodeDistanceCrossFade::SetChildNodes

Source/Runtime/Engine/Private/SoundNodeDistanceCrossFade.cpp, строка 166 · function

```
void USoundNodeDistanceCrossFade::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

AST · строки 166–185

```
168 Вызывает Super::SetChildNodes(InChildNodes)
170 Если (CrossFadeInput.Num() < ChildNodes.Num())
172   Объявляет — const int32 OldSize = CrossFadeInput.Num();
173   Объявляет — const int32 NumToAdd = ChildNodes.Num() - OldSize;
174   Вызывает CrossFadeInput.AddZeroed(NumToAdd)
175   Цикл — for (int32 NewIndex = OldSize; NewIndex < CrossFadeInput.Num(); ++NewIndex)
177     Записывает в CrossFadeInput[NewIndex].Volume значение 1.0f
180 Иначе
180   Если (CrossFadeInput.Num() > ChildNodes.Num())
182     Объявляет — const int32 NumToRemove = CrossFadeInput.Num() - ChildNodes.Num();
183     Вызывает CrossFadeInput.RemoveAt(CrossFadeInput.Num() - NumToRemove, NumToRemove)
```

<a id="sym-1352660"></a>

## USoundNodeDistanceCrossFade::GetCurrentDistance

Source/Runtime/Engine/Private/SoundNodeDistanceCrossFade.cpp, строка 188 · function

```
float USoundNodeDistanceCrossFade::GetCurrentDistance(FAudioDevice * AudioDevice,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams) const
```

AST · строки 188–200

```
190 Если (!ActiveSound.bLocationDefined)
192   Возвращает 0.f
195 Вызывает check(AudioDevice)
196 Объявляет — FVector ListenerPosition;
197 Объявляет — const bool bAllowOverride = true;
198 Вызывает AudioDevice->GetListenerPosition(ActiveSound.GetClosestListenerIndex(), ListenerPosition, bAllowOverride)
199 Возвращает FVector::Dist(ParseParams.Transform.GetTranslation(), ListenerPosition)
```

<a id="sym-1352661"></a>

## USoundNodeDistanceCrossFade::AllowCrossfading

Source/Runtime/Engine/Private/SoundNodeDistanceCrossFade.cpp, строка 202 · function

```
bool USoundNodeDistanceCrossFade::AllowCrossfading(FActiveSound & ActiveSound) const
```

AST · строки 202–206

```
205 Возвращает ActiveSound.bLocationDefined
```

<a id="sym-1352662"></a>

## USoundNodeDoppler::USoundNodeDoppler

Source/Runtime/Engine/Private/SoundNodeDoppler.cpp, строка 13 · function

```
USoundNodeDoppler::USoundNodeDoppler(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в DopplerIntensity значение 1.0f
17 Записывает в bUseSmoothing значение false
18 Записывает в SmoothingInterpSpeed значение 5.0f
```

<a id="sym-1352663"></a>

## USoundNodeDoppler::ParseNodes

Source/Runtime/Engine/Private/SoundNodeDoppler.cpp, строка 21 · function

```
void USoundNodeDoppler::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST с фрагментами · строки 21–55

```
23 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(float))
24 Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT(float, CurrentPitchScale)
24 Операция — ;
26 Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
28 Вызывает check(AudioDevice)
29 Объявляет — const TArray<FListener>& Listeners = AudioDevice->GetListeners();
31 Объявляет — int32 ListenerIndex = ActiveSound.GetClosestListenerIndex();
32 Если (ListenerIndex >= Listeners.Num())
34   Записывает в ListenerIndex значение 0
37 Объявляет — const FListener& Listener = Listeners[ListenerIndex];
40 Если (*RequiresInitialization)
42   Записывает в *RequiresInitialization значение 0
45   Записывает в CurrentPitchScale значение GetDopplerPitchMultiplier(CurrentPitchScale, false, Listener, ParseParams.Transform.GetTranslation(), ParseParams.Velocity, AudioDevice->GetDeviceDeltaTime())
46   Обновляет UpdatedParams.Pitch операцией *= с CurrentPitchScale
48 Иначе
51   Обновляет UpdatedParams.Pitch операцией *= с GetDopplerPitchMultiplier(CurrentPitchScale, bUseSmoothing, Listener, ParseParams.Transform.GetTranslation(), ParseParams.Velocity, AudioDevice->GetDeviceDeltaTime())
54 Вызывает Super::ParseNodes(AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances)
```

<a id="sym-1352664"></a>

## USoundNodeDoppler::GetDopplerPitchMultiplier

Source/Runtime/Engine/Private/SoundNodeDoppler.cpp, строка 57 · function

```
float USoundNodeDoppler::GetDopplerPitchMultiplier(float & CurrentPitchScale,bool bSmooth,FListener const & InListener,const FVector Location,const FVector Velocity,float DeltaTime)
```

AST · строки 57–86

```
59 Объявляет — static const float SpeedOfSoundInAirAtSeaLevel = 33000.f;
61 Объявляет — FVector const SourceToListenerNorm = (InListener.Transform.GetTranslation() - Location).GetSafeNormal();
64 Объявляет — float const SourceVelMagTorwardListener = Velocity | SourceToListenerNorm;
65 Объявляет — float const ListenerVelMagAwayFromSource = InListener.Velocity | SourceToListenerNorm;
68 Объявляет — float const InvDopplerPitchScale = 1.f - ( (SourceVelMagTorwardListener - ListenerVelMagAwayFromSource) / SpeedOfSoundInAirAtSeaLevel );
69 Объявляет — float const PitchScale = 1.f / InvDopplerPitchScale;
72 Объявляет — float const FinalPitchScale = ((PitchScale - 1.f) * DopplerIntensity) + 1.f;
76 Если (bSmooth)
78   Записывает в CurrentPitchScale значение UKismetMathLibrary::FInterpTo(CurrentPitchScale, FinalPitchScale, DeltaTime, SmoothingInterpSpeed)
80   Возвращает CurrentPitchScale
82 Иначе
84   Возвращает FinalPitchScale
```

<a id="sym-1352665"></a>

## USoundNodeEnveloper::USoundNodeEnveloper

Source/Runtime/Engine/Private/SoundNodeEnveloper.cpp, строка 14 · function

```
USoundNodeEnveloper::USoundNodeEnveloper(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в PitchMin значение 1.0f
18 Записывает в PitchMax значение 1.0f
19 Записывает в VolumeMin значение 1.0f
20 Записывает в VolumeMax значение 1.0f
```

<a id="sym-1352666"></a>

## USoundNodeEnveloper::PostInitProperties

Source/Runtime/Engine/Private/SoundNodeEnveloper.cpp, строка 23 · function

```
void USoundNodeEnveloper::PostInitProperties()
```

AST · строки 23–31

```
25 Вызывает Super::PostInitProperties()
26 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
28   Вызывает VolumeCurve.EditorCurveData.AddKey(0.0f, 1.0f)
29   Вызывает PitchCurve.EditorCurveData.AddKey(0.0f, 1.0f)
```

<a id="sym-1352667"></a>

## USoundNodeEnveloper::Serialize

Source/Runtime/Engine/Private/SoundNodeEnveloper.cpp, строка 33 · function

```
void USoundNodeEnveloper::Serialize(FArchive & Ar)
```

AST · строки 33–60

```
35 Вызывает Super::Serialize(Ar)
36 Если (Ar.IsLoading())
38   Если (Ar.UEVer() < VER_UE4_SOUND_NODE_ENVELOPER_CURVE_CHANGE)
40     Если (VolumeInterpCurve_DEPRECATED)
42       Вызывает VolumeCurve.EditorCurveData.Reset()
43       Цикл — for (int32 Index = 0; Index < VolumeInterpCurve_DEPRECATED->ConstantCurve.Points.Num(); ++Index)
45         Объявляет — FInterpCurvePoint<float>& Point = VolumeInterpCurve_DEPRECATED->ConstantCurve.Points[Index];
46         Вызывает VolumeCurve.EditorCurveData.AddKey(Point.InVal, Point.OutVal)
49     Если (PitchInterpCurve_DEPRECATED)
51       Вызывает PitchCurve.EditorCurveData.Reset()
52       Цикл — for (int32 Index = 0; Index < PitchInterpCurve_DEPRECATED->ConstantCurve.Points.Num(); ++Index)
54         Объявляет — FInterpCurvePoint<float>& Point = PitchInterpCurve_DEPRECATED->ConstantCurve.Points[Index];
55         Вызывает PitchCurve.EditorCurveData.AddKey(Point.InVal, Point.OutVal)
```

<a id="sym-1352668"></a>

## USoundNodeEnveloper::ParseNodes

Source/Runtime/Engine/Private/SoundNodeEnveloper.cpp, строка 62 · function

```
void USoundNodeEnveloper::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST с фрагментами · строки 62–113

```
64 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD( sizeof( float ) + sizeof(float) + sizeof(float) + sizeof(int32) )
65 Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT( float, StartTime )
65 Операция — ;
66 Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT( float, UsedVolumeModulation )
66 Операция — ;
67 Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT( float, UsedPitchModulation )
67 Операция — ;
68 Вызывает DECLARE_SOUNDNODE_ELEMENT( int32, LastLoopCount )
70 Если ( *RequiresInitialization )
72   Записывает в StartTime значение ActiveSound.PlaybackTimeNonVirtualized - ParseParams.StartTime
73   Записывает в UsedVolumeModulation значение VolumeMax + ( ( VolumeMin - VolumeMax ) * RandomStream.FRand() )
74   Записывает в UsedPitchModulation значение PitchMax + ( ( PitchMin - PitchMax ) * RandomStream.FRand() )
75   Записывает в LastLoopCount значение -1
77   Записывает в *RequiresInitialization значение false
80 Объявляет — float PlayTime = ActiveSound.PlaybackTimeNonVirtualized - StartTime;
82 Если (bLoop && PlayTime > LoopEnd)
84   Если ( PlayTime > GetDuration() )
86     Завершает вызов без значения
89   Объявляет — float LoopDuration = LoopEnd - LoopStart;
90   Объявляет — int32 CurrentLoopCount = (int32)(PlayTime - LoopStart) / FMath::Max(UE_SMALL_NUMBER, LoopDuration);
91   Обновляет PlayTime операцией -= с CurrentLoopCount * LoopDuration
93   Если ( CurrentLoopCount == LoopCount && !bLoopIndefinitely && LoopCount != 0 )
95     Обновляет PlayTime операцией += с LoopDuration
97   Иначе
97     Если ( CurrentLoopCount != LastLoopCount )
100       Записывает в UsedVolumeModulation значение VolumeMax + ( ( VolumeMin - VolumeMax ) * RandomStream.FRand() )
101       Записывает в UsedPitchModulation значение PitchMax + ( ( PitchMin - PitchMax ) * RandomStream.FRand() )
102       Записывает в LastLoopCount значение CurrentLoopCount
106 Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
108 Обновляет UpdatedParams.Volume операцией *= с VolumeCurve.GetRichCurve()->Eval(PlayTime) * UsedVolumeModulation
110 Обновляет UpdatedParams.Pitch операцией *= с PitchCurve.GetRichCurve()->Eval(PlayTime) * UsedPitchModulation
112 Вызывает Super::ParseNodes(AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances)
```

<a id="sym-1352669"></a>

## USoundNodeEnveloper::GetDuration

Source/Runtime/Engine/Private/SoundNodeEnveloper.cpp, строка 115 · function

```
float USoundNodeEnveloper::GetDuration()
```

AST · строки 115–134

```
117 Объявляет — float ChildDuration = (ChildNodes.Num() > 0 && ChildNodes[0] != NULL) ? ChildNodes[0]->GetDuration() : 0;
119 Если (bLoop)
121   Если (bLoopIndefinitely)
123     Возвращает INDEFINITELY_LOOPING_DURATION
125   Иначе
127     Возвращает LoopStart + LoopCount*(LoopEnd-LoopStart) + DurationAfterLoop
130 Иначе
132   Возвращает ChildDuration
```

<a id="sym-1352670"></a>

## USoundNodeEnveloper::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundNodeEnveloper.cpp, строка 137 · function

```
void USoundNodeEnveloper::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 137–154

```
140 Если ( LoopCount < 0 )
142   Записывает в LoopCount значение 0
145 Если ( LoopEnd < LoopStart )
147   Записывает в LoopEnd значение LoopStart
150 Если ( DurationAfterLoop < 0 )
152   Записывает в DurationAfterLoop значение 0
```

<a id="sym-1352671"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/SoundNodeGroupControl.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSoundNodeGroupControl,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1352672"></a>

## USoundNodeGroupControl::USoundNodeGroupControl

Source/Runtime/Engine/Private/SoundNodeGroupControl.cpp, строка 16 · function

```
USoundNodeGroupControl::USoundNodeGroupControl(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-1352673"></a>

## USoundNodeGroupControl::FixGroupSizesArray

Source/Runtime/Engine/Private/SoundNodeGroupControl.cpp, строка 21 · function

```
void USoundNodeGroupControl::FixGroupSizesArray()
```

AST · строки 21–35

```
23 Объявляет — const int32 CorrectGroupSizesCount = FMath::Max(ChildNodes.Num() - 1, 0);
26 Если ( GroupSizes.Num() < CorrectGroupSizesCount )
28   Вызывает GroupSizes.AddZeroed( CorrectGroupSizesCount - GroupSizes.Num() )
30 Иначе
30   Если ( GroupSizes.Num() > CorrectGroupSizesCount )
32     Объявляет — const int32 NumToRemove = GroupSizes.Num() - CorrectGroupSizesCount;
33     Вызывает GroupSizes.RemoveAt( GroupSizes.Num() - NumToRemove, NumToRemove )
```

<a id="sym-1352674"></a>

## USoundNodeGroupControl::NotifyWaveInstanceFinished

Source/Runtime/Engine/Private/SoundNodeGroupControl.cpp, строка 37 · function

```
bool USoundNodeGroupControl::NotifyWaveInstanceFinished(FWaveInstance * WaveInstance)
```

AST · строки 37–85

```
39 Объявляет — FActiveSound& ActiveSound = *WaveInstance->ActiveSound;
40 Объявляет — const UPTRINT NodeWaveInstanceHash = WaveInstance->NotifyBufferFinishedHooks.GetHashForNode(this);
41 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD( sizeof( int32 ) )
42 Вызывает DECLARE_SOUNDNODE_ELEMENT( int32, NodeIndex )
43 Вызывает check( *RequiresInitialization == 0 )
45 Объявляет — TArray<TMap<FActiveSound*, int32> >* Slots = GroupControlSlotUsageMap.Find(this);
46 Если (Slots == NULL)
48   Возвращает false
51 Объявляет — TMap<FActiveSound*, int32>& ActiveSounds = (*Slots)[NodeIndex];
52 Объявляет — int32* ActiveSoundWaveInstanceCount = ActiveSounds.Find(WaveInstance->ActiveSound);
54 Если (ActiveSoundWaveInstanceCount == NULL)
56   Возвращает false
59 Если (*ActiveSoundWaveInstanceCount > 1)
61   Операция — --(*ActiveSoundWaveInstanceCount)
63 Иначе
63   Если (ActiveSounds.Num() > 1)
65     Вызывает ActiveSounds.Remove(WaveInstance->ActiveSound)
67   Иначе
69     Объявляет — int32 ActiveSoundCount = 0;
70     Цикл — for (int32 SlotIndex = 0; SlotIndex < (*Slots).Num(); ++SlotIndex)
72       Обновляет ActiveSoundCount операцией += с (*Slots)[SlotIndex].Num()
74     Если (ActiveSoundCount == 1)
76       Вызывает GroupControlSlotUsageMap.Remove(this)
78     Иначе
80       Вызывает ActiveSounds.Remove(WaveInstance->ActiveSound)
84 Возвращает false
```

<a id="sym-1352675"></a>

## USoundNodeGroupControl::ParseNodes

Source/Runtime/Engine/Private/SoundNodeGroupControl.cpp, строка 87 · function

```
void USoundNodeGroupControl::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 87–162

```
89 Объявляет — bool bInitializing = false;
90 Объявляет — const int32 WaveInstanceCount = WaveInstances.Num();
91 Объявляет — TArray<TMap<FActiveSound*, int32> >* Slots = NULL;
92 Объявляет — int32 NodeIndexCopy = 0;
95 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD( sizeof( int32 ) )
96 Вызывает DECLARE_SOUNDNODE_ELEMENT( int32, NodeIndex )
98 Записывает в bInitializing значение (*RequiresInitialization != 0)
100 Если ( bInitializing )
102   Записывает в NodeIndex значение 0
103   Записывает в Slots значение GroupControlSlotUsageMap.Find(this)
105   Если (Slots)
107     Цикл — for(; NodeIndex < GroupSizes.Num(); ++NodeIndex)
109       Если ((*Slots)[NodeIndex].Num() < GroupSizes[NodeIndex])
111         Выходит из ближайшего цикла или switch — break;
116   Записывает в *RequiresInitialization значение false
118 Записывает в NodeIndexCopy значение NodeIndex
121 Если ( NodeIndex < ChildNodes.Num() && ChildNodes[ NodeIndex ] )
123   Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
124   Вызывает UpdatedParams.NotifyBufferFinishedHooks.AddNotify(this, NodeWaveInstanceHash)
125   Вызывает ChildNodes[ NodeIndex ]->ParseNodes( AudioDevice, GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[NodeIndex], NodeIndex), ActiveSound, UpdatedParams, WaveInstances )
129 Объявляет — const int32 WavesAdded = WaveInstances.Num() - WaveInstanceCount;
133 Если (bInitializing)
137   Вызывает RETRIEVE_SOUNDNODE_PAYLOAD( sizeof( int32 ) )
139   Если (WavesAdded == 0)
141     Записывает в *RequiresInitialization значение true
143   Иначе
145     Если (Slots == NULL)
147       Записывает в Slots значение &GroupControlSlotUsageMap.Add(this)
148       Вызывает Slots->SetNum(GroupSizes.Num() + 1)
150     Вызывает (*Slots)[NodeIndexCopy].Add(&ActiveSound, WavesAdded)
153 Иначе
153   Если (WavesAdded > 0)
155     Если (Slots == NULL)
157       Записывает в Slots значение &GroupControlSlotUsageMap.Add(this)
158       Вызывает Slots->SetNum(GroupSizes.Num() + 1)
160     Записывает в (*Slots)[NodeIndexCopy].FindOrAdd(&ActiveSound) значение WavesAdded
```

<a id="sym-1352676"></a>

## USoundNodeGroupControl::CreateStartingConnectors

Source/Runtime/Engine/Private/SoundNodeGroupControl.cpp, строка 164 · function

```
void USoundNodeGroupControl::CreateStartingConnectors()
```

AST · строки 164–168

```
166 Вызывает InsertChildNode( ChildNodes.Num() )
167 Вызывает InsertChildNode( ChildNodes.Num() )
```

<a id="sym-1352677"></a>

## USoundNodeGroupControl::InsertChildNode

Source/Runtime/Engine/Private/SoundNodeGroupControl.cpp, строка 170 · function

```
void USoundNodeGroupControl::InsertChildNode(int32 Index)
```

AST · строки 170–186

```
172 Вызывает FixGroupSizesArray()
174 Вызывает check( Index >= 0 && Index <= GroupSizes.Num() + 1 )
176 Если (Index >= GroupSizes.Num())
178   Вызывает GroupSizes.Add(1)
180 Иначе
182   Вызывает GroupSizes.Insert(1, Index)
185 Вызывает Super::InsertChildNode(Index)
```

<a id="sym-1352678"></a>

## USoundNodeGroupControl::RemoveChildNode

Source/Runtime/Engine/Private/SoundNodeGroupControl.cpp, строка 188 · function

```
void USoundNodeGroupControl::RemoveChildNode(int32 Index)
```

AST · строки 188–207

```
190 Вызывает FixGroupSizesArray()
192 Вызывает check( Index >= 0 && Index <= GroupSizes.Num() )
194 Если (GroupSizes.Num() > 0)
196   Если (Index == GroupSizes.Num())
198     Вызывает GroupSizes.RemoveAt(Index - 1)
200   Иначе
202     Вызывает GroupSizes.RemoveAt(Index)
206 Вызывает Super::RemoveChildNode(Index)
```

<a id="sym-1352679"></a>

## USoundNodeGroupControl::SetChildNodes

Source/Runtime/Engine/Private/SoundNodeGroupControl.cpp, строка 210 · function

```
void USoundNodeGroupControl::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

AST · строки 210–228

```
212 Вызывает Super::SetChildNodes(InChildNodes)
214 Объявляет — const int32 CorrectGroupSizesCount = FMath::Max(ChildNodes.Num() - 1, 0);
216 Если (GroupSizes.Num() < CorrectGroupSizesCount)
218   Цикл с условием — while (GroupSizes.Num() < CorrectGroupSizesCount)
220     Вызывает GroupSizes.Add(1)
223 Иначе
223   Если (GroupSizes.Num() > CorrectGroupSizesCount)
225     Объявляет — const int32 NumToRemove = GroupSizes.Num() - CorrectGroupSizesCount;
226     Вызывает GroupSizes.RemoveAt(GroupSizes.Num() - NumToRemove, NumToRemove)
```

<a id="sym-1352680"></a>

## USoundNodeLooping::USoundNodeLooping

Source/Runtime/Engine/Private/SoundNodeLooping.cpp, строка 13 · function

```
USoundNodeLooping::USoundNodeLooping(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer) , LoopCount(1) , bLoopIndefinitely(true)
17 Пустое тело функции.
```

<a id="sym-1352681"></a>

## USoundNodeLooping::ParseNodes

Source/Runtime/Engine/Private/SoundNodeLooping.cpp, строка 20 · function

```
void USoundNodeLooping::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 20–66

```
23 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(int32))
24 Вызывает DECLARE_SOUNDNODE_ELEMENT(int32, CurrentLoopCount)
26 Если (*RequiresInitialization)
28   Записывает в CurrentLoopCount значение 0
30   Записывает в *RequiresInitialization значение false
34 Ветка препроцессора — #if !(NO_LOGGING || UE_BUILD_SHIPPING || UE_BUILD_TEST)
35   Если (bLoopIndefinitely && !ActiveSound.bWarnedAboutOrphanedLooping && ActiveSound.GetAudioComponentID() == 0 && ActiveSound.FadeOut == FActiveSound::EFadeOut::None)
37     Вызывает UE_LOGF(LogAudio, Warning, "Detected orphaned looping sound '%ls'.", *ActiveSound.GetSound()->GetName())
38     Записывает в ActiveSound.bWarnedAboutOrphanedLooping значение true
43 Если (!bLoopIndefinitely && ActiveSound.bHasVirtualized)
45   Завершает вызов без значения
48 Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
49 Вызывает UpdatedParams.NotifyBufferFinishedHooks.AddNotify(this, NodeWaveInstanceHash)
50 Записывает в UpdatedParams.bEnableRetrigger значение true
51 Вызывает Super::ParseNodes( AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances )
53 Если (ActiveSound.bFinished)
55   Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(int32))
56   Вызывает DECLARE_SOUNDNODE_ELEMENT(int32, CurrentLoopCount)
58   Если (bLoopIndefinitely || CurrentLoopCount < LoopCount)
62     Вызывает ResetChildren(NodeWaveInstanceHash, ActiveSound, CurrentLoopCount)
63     Записывает в ActiveSound.bFinished значение false
```

<a id="sym-1352682"></a>

## USoundNodeLooping::NotifyWaveInstanceFinished

Source/Runtime/Engine/Private/SoundNodeLooping.cpp, строка 68 · function

```
bool USoundNodeLooping::NotifyWaveInstanceFinished(FWaveInstance * InWaveInstance)
```

AST · строки 68–91

```
70 Объявляет — FActiveSound& ActiveSound = *InWaveInstance->ActiveSound;
71 Объявляет — const UPTRINT NodeWaveInstanceHash = InWaveInstance->NotifyBufferFinishedHooks.GetHashForNode(this);
72 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(int32))
73 Вызывает DECLARE_SOUNDNODE_ELEMENT(int32, CurrentLoopCount)
75 Объявляет — const bool bRequiresInitialization = (*RequiresInitialization) != 0;
77 Если (!bRequiresInitialization)
79   Если (bLoopIndefinitely || ++CurrentLoopCount < LoopCount)
81     Вызывает ResetChildren(NodeWaveInstanceHash, ActiveSound, CurrentLoopCount)
84     Записывает в InWaveInstance->bIsStarted значение false
85     Записывает в InWaveInstance->bIsFinished значение false
86     Возвращает true
90 Возвращает false
```

<a id="sym-1352683"></a>

## USoundNodeLooping::ResetChildren

Source/Runtime/Engine/Private/SoundNodeLooping.cpp, строка 94 · function

```
void USoundNodeLooping::ResetChildren(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,int32 & CurrentLoopCount)
```

AST · строки 94–155

```
96 Операция — struct FNodeHashPairs { USoundNode* Node; UPTRINT NodeWaveInstanceHash; FNodeHashPairs(USoundNode* InNode, const UPTRINT InHash) : Node(InNode) , NodeWaveInstanceHash(InHash) { } }
108 Объявляет — TArray<FNodeHashPairs> NodesToReset;
110 Цикл — for (int32 ChildNodeIndex = 0; ChildNodeIndex < ChildNodes.Num(); ++ChildNodeIndex)
112   Объявляет — USoundNode* ChildNode = ChildNodes[ChildNodeIndex];
113   Если (ChildNode)
115     Вызывает NodesToReset.Add(FNodeHashPairs(ChildNode, GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNode, ChildNodeIndex)))
119 Цикл — for (int32 ResetNodeIndex = 0; ResetNodeIndex < NodesToReset.Num(); ++ResetNodeIndex)
122   Объявляет — const UPTRINT ResetNodeWaveInstanceHash = NodesToReset[ResetNodeIndex].NodeWaveInstanceHash;
123   Объявляет — USoundNode* ResetNode = NodesToReset[ResetNodeIndex].Node;
126   Объявляет — uint32* Offset = ActiveSound.SoundNodeOffsetMap.Find(ResetNodeWaveInstanceHash);
127   Если (Offset)
129     Объявляет — bool* bRequiresInitialization = (bool*)&ActiveSound.SoundNodeData[*Offset];
130     Записывает в *bRequiresInitialization значение true
133   Если (ResetNode->ChildNodes.Num())
135     Цикл — for (int32 ResetChildIndex = 0; ResetChildIndex < ResetNode->ChildNodes.Num(); ++ResetChildIndex)
137       Объявляет — USoundNode* ResetChildNode = ResetNode->ChildNodes[ResetChildIndex];
138       Если (ResetChildNode)
140         Вызывает NodesToReset.Add(FNodeHashPairs(ResetChildNode, GetNodeWaveInstanceHash(ResetNodeWaveInstanceHash, ResetChildNode, ResetChildIndex)))
144   Иначе
144     Если (ResetNode->IsA<USoundNodeWavePlayer>())
146       Объявляет — FWaveInstance* WaveInstance = ActiveSound.FindWaveInstance(ResetNodeWaveInstanceHash);
147       Если (WaveInstance)
149         Записывает в WaveInstance->bAlreadyNotifiedHook значение true
150         Записывает в WaveInstance->bIsStarted значение false
151         Записывает в WaveInstance->bIsFinished значение false
```

<a id="sym-1352684"></a>

## USoundNodeLooping::ResetChildren::FNodeHashPairs::FNodeHashPairs

Source/Runtime/Engine/Private/SoundNodeLooping.cpp, строка 101 · function

```
USoundNodeLooping::ResetChildren::FNodeHashPairs::FNodeHashPairs(USoundNode * InNode,const UPTRINT InHash)
```

AST · строки 101–105

```
102 Инициализирует — : Node(InNode) , NodeWaveInstanceHash(InHash)
104 Пустое тело функции.
```

<a id="sym-1352685"></a>

## USoundNodeLooping::GetDuration

Source/Runtime/Engine/Private/SoundNodeLooping.cpp, строка 157 · function

```
float USoundNodeLooping::GetDuration()
```

AST · строки 157–183

```
160 Объявляет — float Duration = 0.0f;
163 Если (ChildNodes.Num() > 0)
166   Если (bLoopIndefinitely)
168     Записывает в Duration значение INDEFINITELY_LOOPING_DURATION
170   Иначе
173     Вызывает check(ChildNodes.Num() == 1)
174     Если (USoundNode* Child = ChildNodes[0])
177       Записывает в Duration значение LoopCount * Child->GetDuration()
182 Возвращает Duration
```

<a id="sym-1352686"></a>

## USoundNodeLooping::GetNumSounds

Source/Runtime/Engine/Private/SoundNodeLooping.cpp, строка 185 · function

```
int32 USoundNodeLooping::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

AST · строки 185–195

```
188 Если (bLoopIndefinitely)
190   Возвращает (int32)INDEFINITELY_LOOPING_DURATION
194 Возвращает 1
```

<a id="sym-1352687"></a>

## USoundNodeMature::USoundNodeMature

Source/Runtime/Engine/Private/SoundNodeMature.cpp, строка 14 · function

```
USoundNodeMature::USoundNodeMature(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-1352688"></a>

## USoundNodeMature::GetMaxChildNodes

Source/Runtime/Engine/Private/SoundNodeMature.cpp, строка 19 · function

```
int32 USoundNodeMature::GetMaxChildNodes() const
```

AST · строки 19–22

```
21 Возвращает MAX_ALLOWED_CHILD_NODES
```

<a id="sym-1352689"></a>

## GetMaturityTypeForChild

Source/Runtime/Engine/Private/SoundNodeMature.cpp, строка 40 · function

```
EMaturityChildType GetMaturityTypeForChild(USoundNode * Node)
```

AST · строки 40–71

```
42 Объявляет — EMaturityChildType Type = ChildType_None;
44 Если ( Node )
47   Объявляет — USoundNodeWavePlayer* WavePlayer = Cast<USoundNodeWavePlayer>( Node );
48   Если ( WavePlayer && WavePlayer->GetSoundWave() )
50     Если ( WavePlayer->GetSoundWave()->bMature )
52       Записывает в Type значение ChildType_Mature
54     Иначе
56       Записывает в Type значение ChildType_NonMature
60   Иначе
63     Цикл — for( int32 ChildIndex = 0; Type == ChildType_None && ChildIndex < Node->ChildNodes.Num() ; ++ChildIndex )
65       Записывает в Type значение GetMaturityTypeForChild(Node->ChildNodes[ChildIndex])
70 Возвращает Type
```

<a id="sym-1352690"></a>

## USoundNodeMature::ParseNodes

Source/Runtime/Engine/Private/SoundNodeMature.cpp, строка 73 · function

```
void USoundNodeMature::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 73–144

```
75 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD( sizeof( int32 ) )
76 Вызывает DECLARE_SOUNDNODE_ELEMENT( int32, NodeIndex )
79 Если ( *RequiresInitialization )
81   Записывает в *RequiresInitialization значение 0
84   Объявляет — TArray<int32> MatureChildNodes;
85   Вызывает MatureChildNodes.Empty( ChildNodes.Num() )
87   Объявляет — TArray<int32> NonMatureChildNodes;
88   Вызывает NonMatureChildNodes.Empty( ChildNodes.Num() )
90   Цикл — for( int32 i = 0; i < ChildNodes.Num() ; ++i )
92     Если ( ChildNodes[ i ] )
94       Объявляет — EMaturityChildType Type = GetMaturityTypeForChild( ChildNodes[ i ] );
96       Если ( ChildType_Mature == Type )
98         Вызывает MatureChildNodes.Add( i )
100       Иначе
100         Если ( ChildType_NonMature == Type )
102           Вызывает NonMatureChildNodes.Add( i )
104         Иначе
106           Вызывает UE_LOGF(LogAudio, Warning, "SoundNodeMature(%ls) has a child which is not eventually linked to a sound node wave", *GetPathName() )
112   Записывает в NodeIndex значение -1
113   Если ( GEngine->bAllowMatureLanguage )
116     Если ( MatureChildNodes.Num() > 0 )
118       Записывает в NodeIndex значение MatureChildNodes[ 0 ]
120     Иначе
120       Если ( NonMatureChildNodes.Num() > 0 )
122         Записывает в NodeIndex значение NonMatureChildNodes[ 0 ]
125   Иначе
128     Если ( NonMatureChildNodes.Num() > 0 )
130       Записывает в NodeIndex значение NonMatureChildNodes[ 0 ]
132     Иначе
134       Вызывает UE_LOGF(LogAudio, Warning, "SoundNodeMature(%ls): GEngine->bAllowMatureLanguage is false, no non-mature child sound exists", *GetPathName() )
140 Если ( NodeIndex >= 0 && NodeIndex < ChildNodes.Num() && ChildNodes[ NodeIndex ] )
142   Вызывает ChildNodes[ NodeIndex ]->ParseNodes( AudioDevice, GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[NodeIndex], NodeIndex), ActiveSound, ParseParams, WaveInstances )
```

<a id="sym-1352691"></a>

## USoundNodeMature::CreateStartingConnectors

Source/Runtime/Engine/Private/SoundNodeMature.cpp, строка 146 · function

```
void USoundNodeMature::CreateStartingConnectors()
```

AST · строки 146–150

```
148 Вызывает InsertChildNode( ChildNodes.Num() )
149 Вызывает InsertChildNode( ChildNodes.Num() )
```

<a id="sym-1352692"></a>

## USoundNodeMature::PostLoad

Source/Runtime/Engine/Private/SoundNodeMature.cpp, строка 152 · function

```
void USoundNodeMature::PostLoad()
```

AST · строки 152–169

```
154 Вызывает Super::PostLoad()
156 Если ( !GIsEditor && GEngine && !IsRooted() && ChildNodes.Num() >= 2 )
159   Вызывает GetOuter()->ConditionalPostLoad()
160   Цикл — for( int32 i = ChildNodes.Num() - 1; i >= 0 ; --i )
162     Объявляет — USoundNodeWavePlayer *WavePlayer = Cast<USoundNodeWavePlayer>(ChildNodes[i]);
163     Если (WavePlayer && WavePlayer->GetSoundWave() && WavePlayer->GetSoundWave()->bMature != GEngine->bAllowMatureLanguage)
165       Вызывает ChildNodes.RemoveAt(i)
```

<a id="sym-1352693"></a>

## USoundNodeMixer::USoundNodeMixer

Source/Runtime/Engine/Private/SoundNodeMixer.cpp, строка 12 · function

```
USoundNodeMixer::USoundNodeMixer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1352694"></a>

## USoundNodeMixer::ParseNodes

Source/Runtime/Engine/Private/SoundNodeMixer.cpp, строка 17 · function

```
void USoundNodeMixer::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 17–29

```
19 Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
20 Цикл — for( int32 ChildNodeIndex = 0; ChildNodeIndex < ChildNodes.Num(); ++ChildNodeIndex )
22   Если ( ChildNodes[ ChildNodeIndex ] )
24     Записывает в UpdatedParams.Volume значение ParseParams.Volume * InputVolume[ ChildNodeIndex ]
26     Вызывает ChildNodes[ ChildNodeIndex ]->ParseNodes( AudioDevice, GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[ChildNodeIndex], ChildNodeIndex), ActiveSound, UpdatedParams, WaveInstances )
```

<a id="sym-1352695"></a>

## USoundNodeMixer::CreateStartingConnectors

Source/Runtime/Engine/Private/SoundNodeMixer.cpp, строка 31 · function

```
void USoundNodeMixer::CreateStartingConnectors()
```

AST · строки 31–36

```
34 Вызывает InsertChildNode( ChildNodes.Num() )
35 Вызывает InsertChildNode( ChildNodes.Num() )
```

<a id="sym-1352696"></a>

## USoundNodeMixer::InsertChildNode

Source/Runtime/Engine/Private/SoundNodeMixer.cpp, строка 38 · function

```
void USoundNodeMixer::InsertChildNode(int32 Index)
```

AST · строки 38–43

```
40 Вызывает Super::InsertChildNode( Index )
41 Вызывает InputVolume.InsertUninitialized( Index )
42 Записывает в InputVolume[ Index ] значение 1.0f
```

<a id="sym-1352697"></a>

## USoundNodeMixer::RemoveChildNode

Source/Runtime/Engine/Private/SoundNodeMixer.cpp, строка 45 · function

```
void USoundNodeMixer::RemoveChildNode(int32 Index)
```

AST · строки 45–49

```
47 Вызывает Super::RemoveChildNode( Index )
48 Вызывает InputVolume.RemoveAt( Index )
```

<a id="sym-1352698"></a>

## USoundNodeMixer::SetChildNodes

Source/Runtime/Engine/Private/SoundNodeMixer.cpp, строка 52 · function

```
void USoundNodeMixer::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

AST · строки 52–70

```
54 Вызывает Super::SetChildNodes(InChildNodes)
56 Если (InputVolume.Num() < ChildNodes.Num())
58   Цикл с условием — while (InputVolume.Num() < ChildNodes.Num())
60     Объявляет — int32 NewIndex = InputVolume.Num();
61     Вызывает InputVolume.InsertUninitialized( NewIndex )
62     Записывает в InputVolume[ NewIndex ] значение 1.0f
65 Иначе
65   Если (InputVolume.Num() > ChildNodes.Num())
67     Объявляет — const int32 NumToRemove = InputVolume.Num() - ChildNodes.Num();
68     Вызывает InputVolume.RemoveAt(InputVolume.Num() - NumToRemove, NumToRemove)
```

<a id="sym-1352699"></a>

## USoundNodeModulator::USoundNodeModulator

Source/Runtime/Engine/Private/SoundNodeModulator.cpp, строка 12 · function

```
USoundNodeModulator::USoundNodeModulator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в PitchMin значение 0.95f
16 Записывает в PitchMax значение 1.05f
17 Записывает в VolumeMin значение 0.95f
18 Записывает в VolumeMax значение 1.05f
```

<a id="sym-1352700"></a>

## USoundNodeModulator::ParseNodes

Source/Runtime/Engine/Private/SoundNodeModulator.cpp, строка 21 · function

```
void USoundNodeModulator::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST с фрагментами · строки 21–40

```
23 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD( sizeof( float ) + sizeof( float ) )
24 Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT( float, UsedVolumeModulation )
24 Операция — ;
25 Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT( float, UsedPitchModulation )
25 Операция — ;
27 Если ( *RequiresInitialization )
29   Записывает в UsedVolumeModulation значение VolumeMax + ( ( VolumeMin - VolumeMax ) * RandomStream.FRand() )
30   Записывает в UsedPitchModulation значение PitchMax + ( ( PitchMin - PitchMax ) * RandomStream.FRand() )
32   Записывает в *RequiresInitialization значение 0
35 Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
36 Обновляет UpdatedParams.Volume операцией *= с UsedVolumeModulation
37 Обновляет UpdatedParams.Pitch операцией *= с UsedPitchModulation
39 Вызывает Super::ParseNodes( AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances )
```

<a id="sym-1352701"></a>

## FModulatorContinuousParams::GetValue

Source/Runtime/Engine/Private/SoundNodeModulatorContinuous.cpp, строка 10 · function

```
float FModulatorContinuousParams::GetValue(const FActiveSound & ActiveSound) const
```

AST · строки 10–40

```
12 Объявляет — FAudioParameter Param;
13 Если (!ActiveSound.GetTransmitter()->GetParameter(ParameterName, Param))
15   Записывает в Param.FloatParam значение Default
18 Если (ParamMode == MPM_Direct)
20   Возвращает Param.FloatParam
22 Иначе
22   Если (ParamMode == MPM_Abs)
24     Записывает в Param.FloatParam значение FMath::Abs(Param.FloatParam)
27 Объявляет — float Gradient;
28 Если (MaxInput <= MinInput)
30   Записывает в Gradient значение 0.f
32 Иначе
34   Записывает в Gradient значение (MaxOutput - MinOutput)/(MaxInput - MinInput)
37 Объявляет — const float ClampedParam = FMath::Clamp(Param.FloatParam, MinInput, MaxInput);
39 Возвращает MinOutput + ((ClampedParam - MinInput) * Gradient)
```

<a id="sym-1352702"></a>

## USoundNodeModulatorContinuous::USoundNodeModulatorContinuous

Source/Runtime/Engine/Private/SoundNodeModulatorContinuous.cpp, строка 45 · function

```
USoundNodeModulatorContinuous::USoundNodeModulatorContinuous(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–48

```
46 Инициализирует — : Super(ObjectInitializer)
47 Пустое тело функции.
```

<a id="sym-1352703"></a>

## USoundNodeModulatorContinuous::ParseNodes

Source/Runtime/Engine/Private/SoundNodeModulatorContinuous.cpp, строка 50 · function

```
void USoundNodeModulatorContinuous::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 50–57

```
52 Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
53 Обновляет UpdatedParams.Volume операцией *= с VolumeModulationParams.GetValue( ActiveSound )
53 Операция — ;
54 Обновляет UpdatedParams.Pitch операцией *= с PitchModulationParams.GetValue( ActiveSound )
56 Вызывает Super::ParseNodes( AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances )
```

<a id="sym-1352704"></a>

## USoundNodeOscillator::USoundNodeOscillator

Source/Runtime/Engine/Private/SoundNodeOscillator.cpp, строка 12 · function

```
USoundNodeOscillator::USoundNodeOscillator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–25

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в AmplitudeMin значение 0
16 Записывает в AmplitudeMax значение 0
17 Записывает в FrequencyMin значение 0
18 Записывает в FrequencyMax значение 0
19 Записывает в OffsetMin значение 0
20 Записывает в OffsetMax значение 0
21 Записывает в CenterMin значение 0
22 Записывает в CenterMax значение 0
23 Записывает в bModulateVolume значение false
24 Записывает в bModulatePitch значение false
```

<a id="sym-1352705"></a>

## USoundNodeOscillator::ParseNodes

Source/Runtime/Engine/Private/SoundNodeOscillator.cpp, строка 27 · function

```
void USoundNodeOscillator::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST с фрагментами · строки 27–59

```
29 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD( sizeof( float ) + sizeof( float ) + sizeof( float ) + sizeof( float ) )
30 Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT( float, UsedAmplitude )
30 Операция — ;
31 Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT( float, UsedFrequency )
31 Операция — ;
32 Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT( float, UsedOffset )
32 Операция — ;
33 Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT( float, UsedCenter )
33 Операция — ;
35 Если ( *RequiresInitialization )
37   Записывает в UsedAmplitude значение AmplitudeMax + ( ( AmplitudeMin - AmplitudeMax ) * RandomStream.FRand() )
38   Записывает в UsedFrequency значение FrequencyMax + ( ( FrequencyMin - FrequencyMax ) * RandomStream.FRand() )
39   Записывает в UsedOffset значение OffsetMax + ( ( OffsetMin - OffsetMax ) * RandomStream.FRand() )
40   Записывает в UsedCenter значение CenterMax + ( ( CenterMin - CenterMax ) * RandomStream.FRand() )
42   Записывает в *RequiresInitialization значение 0
45 Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
47 Объявляет — const float ModulationFactor = UsedCenter + UsedAmplitude * FMath::Sin( UsedOffset + UsedFrequency * ActiveSound.PlaybackTime * UE_PI );
48 Если ( bModulateVolume )
50   Обновляет UpdatedParams.Volume операцией *= с ModulationFactor
53 Если ( bModulatePitch )
55   Обновляет UpdatedParams.Pitch операцией *= с ModulationFactor
58 Вызывает Super::ParseNodes( AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances )
```

<a id="sym-1352706"></a>

## USoundNodeParamCrossFade::USoundNodeParamCrossFade

Source/Runtime/Engine/Private/SoundNodeParamCrossFade.cpp, строка 13 · function

```
USoundNodeParamCrossFade::USoundNodeParamCrossFade(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1352707"></a>

## USoundNodeParamCrossFade::GetCurrentDistance

Source/Runtime/Engine/Private/SoundNodeParamCrossFade.cpp, строка 17 · function

```
float USoundNodeParamCrossFade::GetCurrentDistance(FAudioDevice * AudioDevice,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams) const
```

AST · строки 17–22

```
19 Объявляет — FAudioParameter ParamValue;
20 Вызывает ActiveSound.GetTransmitter()->GetParameter(ParamName, ParamValue)
21 Возвращает ParamValue.FloatParam
```

<a id="sym-1352708"></a>

## USoundNodeParamCrossFade::AllowCrossfading

Source/Runtime/Engine/Private/SoundNodeParamCrossFade.cpp, строка 24 · function

```
bool USoundNodeParamCrossFade::AllowCrossfading(FActiveSound & ActiveSound) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–28

```
27 Возвращает true
```

<a id="sym-1352709"></a>

## USoundNodeParamCrossFade::GetMaxDistance

Source/Runtime/Engine/Private/SoundNodeParamCrossFade.cpp, строка 30 · function

```
float USoundNodeParamCrossFade::GetMaxDistance() const
```

AST · строки 30–42

```
32 Объявляет — float MaxDistance = 0.0f;
33 Перебор — for (USoundNode* ChildNode : ChildNodes)
35   Если (ChildNode)
37     Вызывает ChildNode->ConditionalPostLoad()
38     Записывает в MaxDistance значение FMath::Max(ChildNode->GetMaxDistance(), MaxDistance)
41 Возвращает MaxDistance
```

<a id="sym-1352710"></a>

## USoundNodeQualityLevel::ReconcileNode

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 22 · function

```
void USoundNodeQualityLevel::ReconcileNode(bool bReconstructNode)
```

AST · строки 22–39

```
24 Цикл с условием — while (ChildNodes.Num() > GetMinChildNodes())
26   Вызывает RemoveChildNode(ChildNodes.Num()-1)
28 Цикл с условием — while (ChildNodes.Num() < GetMinChildNodes())
30   Вызывает InsertChildNode(ChildNodes.Num())
32 Ветка препроцессора — #if WITH_EDITORONLY_DATA
33   Если (GIsEditor && bReconstructNode && GraphNode)
35     Вызывает GraphNode->ReconstructNode()
36     Вызывает GraphNode->GetGraph()->NotifyGraphChanged()
```

<a id="sym-1352711"></a>

## USoundNodeQualityLevel::GetInputPinName

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 41 · function

```
FText USoundNodeQualityLevel::GetInputPinName(int32 PinIndex) const
```

AST · строки 41–44

```
43 Возвращает GetDefault<UAudioSettings>()->GetQualityLevelSettings(PinIndex).DisplayName
```

<a id="sym-1352712"></a>

## USoundNodeQualityLevel::PostLoad

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 47 · function

```
void USoundNodeQualityLevel::PostLoad()
```

AST · строки 47–63

```
49 Вызывает Super::PostLoad()
50 Ветка препроцессора — #if WITH_EDITOR
51   Вызывает ReconcileNode(false)
54 Вызывает UE_CLOGF(Cast<USoundCue>(GetOuter()) && Cast<USoundCue>(GetOuter())->GetCookedQualityIndex() != CookedQualityLevelIndex && CookedQualityLevelIndex != INDEX_NONE, LogAudio, Warning, "'%ls' has been cooked with multiple quality levels. '%ls'(%d) vs '%ls'(%d)", *GetFullNameSafe(this), *GetDefault<UAudioSettings>()->FindQualityNameByIndex(USoundCue::GetCachedQualityLevel()), USoundCue::GetCachedQualityLevel(), *GetDefault<UAudioSettings>()->FindQualityNameByIndex(CookedQualityLevelIndex), CookedQualityLevelIndex )
```

<a id="sym-1352713"></a>

## USoundNodeQualityLevel::PrimeChildWavePlayers

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 65 · function

```
void USoundNodeQualityLevel::PrimeChildWavePlayers(bool bRecurse)
```

AST · строки 65–68

```
67 Вызывает ForCurrentQualityLevel([bRecurse](USoundNode* Node){ Node->PrimeChildWavePlayers(bRecurse); })
```

<a id="sym-1352714"></a>

## USoundNodeQualityLevel::PrimeChildWavePlayers::__anon123b2aa80102

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 67 · function

```
USoundNodeQualityLevel::PrimeChildWavePlayers::__anon123b2aa80102(USoundNode* Node)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [bRecurse]
67 Вызывает Node->PrimeChildWavePlayers(bRecurse)
```

<a id="sym-1352715"></a>

## USoundNodeQualityLevel::RetainChildWavePlayers

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 70 · function

```
void USoundNodeQualityLevel::RetainChildWavePlayers(bool bRecurse)
```

AST · строки 70–73

```
72 Вызывает ForCurrentQualityLevel([bRecurse](USoundNode* Node) { Node->RetainChildWavePlayers(bRecurse); })
```

<a id="sym-1352716"></a>

## USoundNodeQualityLevel::RetainChildWavePlayers::__anon123b2aa80202

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 72 · function

```
USoundNodeQualityLevel::RetainChildWavePlayers::__anon123b2aa80202(USoundNode* Node)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [bRecurse]
72 Вызывает Node->RetainChildWavePlayers(bRecurse)
```

<a id="sym-1352717"></a>

## USoundNodeQualityLevel::ReleaseRetainerOnChildWavePlayers

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 75 · function

```
void USoundNodeQualityLevel::ReleaseRetainerOnChildWavePlayers(bool bRecurse)
```

AST · строки 75–78

```
77 Вызывает ForCurrentQualityLevel([bRecurse](USoundNode* Node) { Node->ReleaseRetainerOnChildWavePlayers(bRecurse); })
```

<a id="sym-1352718"></a>

## USoundNodeQualityLevel::ReleaseRetainerOnChildWavePlayers::__anon123b2aa80302

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 77 · function

```
USoundNodeQualityLevel::ReleaseRetainerOnChildWavePlayers::__anon123b2aa80302(USoundNode* Node)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [bRecurse]
77 Вызывает Node->ReleaseRetainerOnChildWavePlayers(bRecurse)
```

<a id="sym-1352719"></a>

## USoundNodeQualityLevel::LoadChildWavePlayers

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 80 · function

```
void USoundNodeQualityLevel::LoadChildWavePlayers(bool bAddToRoot,bool bRecurse)
```

AST · строки 80–98

```
82 Вызывает ForCurrentQualityLevel([bAddToRoot, bRecurse](USoundNode* Node) { if (Node) { // If this node is a wave player node, load it, otherwise load children // (a wave player node cannot have children) if (USoundNodeWavePlayer* WavePlayerNode = Cast<USoundNodeWavePlayer>(Node)) { WavePlayerNode->LoadAsset(bAddToRoot); } else { Node->LoadChildWavePlayerAssets(bAddToRoot, bRecurse); } } })
```

<a id="sym-1352720"></a>

## USoundNodeQualityLevel::LoadChildWavePlayers::__anon123b2aa80402

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 83 · function

```
USoundNodeQualityLevel::LoadChildWavePlayers::__anon123b2aa80402(USoundNode* Node)
```

Лямбда AST · строки 83–97

```
82 Захват лямбды — [bAddToRoot, bRecurse]
84 Если (Node)
88   Если (USoundNodeWavePlayer* WavePlayerNode = Cast<USoundNodeWavePlayer>(Node))
90     Вызывает WavePlayerNode->LoadAsset(bAddToRoot)
92   Иначе
94     Вызывает Node->LoadChildWavePlayerAssets(bAddToRoot, bRecurse)
```

<a id="sym-1352721"></a>

## USoundNodeQualityLevel::GetMaxChildNodes

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 100 · function

```
int32 USoundNodeQualityLevel::GetMaxChildNodes() const
```

AST · строки 100–103

```
102 Возвращает GetDefault<UAudioSettings>()->QualityLevels.Num()
```

<a id="sym-1352722"></a>

## USoundNodeQualityLevel::GetMinChildNodes

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 105 · function

```
int32 USoundNodeQualityLevel::GetMinChildNodes() const
```

AST · строки 105–108

```
107 Возвращает GetDefault<UAudioSettings>()->QualityLevels.Num()
```

<a id="sym-1352723"></a>

## USoundNodeQualityLevel::ParseNodes

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 110 · function

```
void USoundNodeQualityLevel::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 110–152

```
112 Ветка препроцессора — #if WITH_EDITOR
113   Объявляет — int32 QualityLevel = 0;
115   Если (GIsEditor)
117     Вызывает RETRIEVE_SOUNDNODE_PAYLOAD( sizeof( int32 ) )
118     Вызывает DECLARE_SOUNDNODE_ELEMENT( int32, CachedQualityLevel )
120     Если (*RequiresInitialization)
122       Объявляет — const bool bIsPIESound = ((GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != nullptr) && ActiveSound.GetWorldID() > 0);
123       Если (bIsPIESound)
125         Записывает в CachedQualityLevel значение GetDefault<ULevelEditorPlaySettings>()->PlayInEditorSoundQualityLevel
129     Записывает в QualityLevel значение CachedQualityLevel
131   Иначе
133     Записывает в QualityLevel значение USoundCue::GetCachedQualityLevel()
135   Ветка препроцессора — #else
137     Объявляет — int32 QualityLevel = USoundCue::GetCachedQualityLevel();
140     Если (CookedQualityLevelIndex >= 0 && ChildNodes.Num() == 1)
143       Записывает в QualityLevel значение 0
147 Если (ChildNodes.IsValidIndex(QualityLevel) && ChildNodes[QualityLevel])
149   Вызывает ChildNodes[QualityLevel]->ParseNodes( AudioDevice, GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[QualityLevel], QualityLevel), ActiveSound, ParseParams, WaveInstances )
```

<a id="sym-1352724"></a>

## USoundNodeQualityLevel::Serialize

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 154 · function

```
void USoundNodeQualityLevel::Serialize(FArchive & Ar)
```

AST · строки 154–209

```
156 Ветка препроцессора — #if WITH_EDITOR
158   Если (Ar.IsCooking() && Ar.IsSaving() && Ar.CookingTarget() )
160     Если (const FPlatformAudioCookOverrides* CookOverrides = FPlatformCompressionUtilities::GetCookOverrides(*Ar.CookingTarget()->IniPlatformName()))
163       Объявляет — FScopeLock Lock(&EditorOnlyCs);
165       Если (CookOverrides->SoundCueCookQualityIndex != INDEX_NONE )
168         Записывает в CookedQualityLevelIndex значение CookOverrides->SoundCueCookQualityIndex
171         Объявляет — TArray<TObjectPtr<class USoundNode>> ChildNodesBackup;
172         Записывает в ChildNodesBackup значение MoveTemp(ChildNodes)
173         Вызывает check(ChildNodes.Num() == 0)
176         Если (ChildNodesBackup.IsValidIndex(CookedQualityLevelIndex))
178           Вызывает ChildNodes.Add(ChildNodesBackup[CookedQualityLevelIndex])
181         Объявляет — int32 BranchesPruned = ChildNodesBackup.Num() - ChildNodes.Num();
182         Вызывает UE_CLOGF( BranchesPruned > 0, LogAudio, Display, "Pruning '%ls' of '%d' quality branches, as it's cooked at '%ls' quality.", *GetFullNameSafe(this), BranchesPruned, *GetDefault<UAudioSettings>()->FindQualityNameByIndex(CookedQualityLevelIndex) )
193         Вызывает Super::Serialize(Ar)
196         Записывает в ChildNodes значение MoveTemp(ChildNodesBackup)
197         Записывает в CookedQualityLevelIndex значение INDEX_NONE
200         Завершает вызов без значения
208 Вызывает Super::Serialize(Ar)
```

<a id="sym-1352725"></a>

## USoundNodeQualityLevel::ForCurrentQualityLevel

Source/Runtime/Engine/Private/SoundNodeQualityLevel.cpp, строка 211 · function

```
void USoundNodeQualityLevel::ForCurrentQualityLevel(TFunction<void (USoundNode *)> && Lambda)
```

AST · строки 211–235

```
215 Объявляет — int32 QualityLevel = USoundCue::GetCachedQualityLevel();
217 Ветка препроцессора — #if WITH_EDITOR
218   Если (GIsEditor && QualityLevel < 0)
220     Записывает в QualityLevel значение GetDefault<ULevelEditorPlaySettings>()->PlayInEditorSoundQualityLevel
225 Если (CookedQualityLevelIndex >= 0 && ChildNodes.Num() == 1)
228   Записывает в QualityLevel значение 0
231 Если (ChildNodes.IsValidIndex(QualityLevel) && ChildNodes[QualityLevel])
233   Вызывает Lambda(ChildNodes[QualityLevel])
```

<a id="sym-1352726"></a>

## USoundNodeRandom::USoundNodeRandom

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 32 · function

```
USoundNodeRandom::USoundNodeRandom(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–37

```
33 Инициализирует — : Super(ObjectInitializer)
35 Записывает в bRandomizeWithoutReplacement значение true
36 Записывает в NumRandomUsed значение 0
```

<a id="sym-1352727"></a>

## USoundNodeRandom::FixWeightsArray

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 39 · function

```
void USoundNodeRandom::FixWeightsArray()
```

AST · строки 39–51

```
42 Если ( Weights.Num() < ChildNodes.Num() )
44   Вызывает Weights.AddZeroed( ChildNodes.Num() - Weights.Num() )
46 Иначе
46   Если ( Weights.Num() > ChildNodes.Num() )
48     Объявляет — const int32 NumToRemove = Weights.Num() - ChildNodes.Num();
49     Вызывает Weights.RemoveAt( Weights.Num() - NumToRemove, NumToRemove )
```

<a id="sym-1352728"></a>

## USoundNodeRandom::FixHasBeenUsedArray

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 53 · function

```
void USoundNodeRandom::FixHasBeenUsedArray()
```

AST · строки 53–65

```
56 Если ( HasBeenUsed.Num() < ChildNodes.Num() )
58   Вызывает HasBeenUsed.AddZeroed( ChildNodes.Num() - HasBeenUsed.Num() )
60 Иначе
60   Если ( HasBeenUsed.Num() > ChildNodes.Num() )
62     Объявляет — const int32 NumToRemove = HasBeenUsed.Num() - ChildNodes.Num();
63     Вызывает HasBeenUsed.RemoveAt( HasBeenUsed.Num() - NumToRemove, NumToRemove )
```

<a id="sym-1352729"></a>

## USoundNodeRandom::PostLoad

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 67 · function

```
void USoundNodeRandom::PostLoad()
```

AST с фрагментами · строки 67–96

```
69 Вызывает Super::PostLoad()
72 Если (!bShouldExcludeFromBranchCulling && !bSoundCueExcludedFromBranchCulling)
74   Объявляет — int32 AmountOfBranchesToPreselect = DetermineAmountOfBranchesToPreselect();
77   Если (!GIsEditor && AmountOfBranchesToPreselect > 0)
80     Объявляет — int32 LastIndex = ChildNodes.Num() - 1;
81     Цикл с условием — while (ChildNodes.Num() > AmountOfBranchesToPreselect)
83       Вызывает RemoveChildNode(LastIndex--)
86   Ветка препроцессора — #if WITH_EDITOR
87     Объявляет — else if (GEditor != nullptr && (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != NULL))
89     Вызывает UpdatePIEHiddenNodes()
94 Вызывает FixWeightsArray()
95 Вызывает FixHasBeenUsedArray()
```

<a id="sym-1352730"></a>

## USoundNodeRandom::PostEditImport

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 98 · function

```
void USoundNodeRandom::PostEditImport()
```

AST · строки 98–104

```
100 Вызывает Super::PostEditImport()
102 Вызывает FixWeightsArray()
103 Вызывает FixHasBeenUsedArray()
```

<a id="sym-1352731"></a>

## USoundNodeRandom::ChooseNodeIndex

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 106 · function

```
int32 USoundNodeRandom::ChooseNodeIndex(FActiveSound & ActiveSound)
```

AST с фрагментами · строки 106–163

```
108 Объявляет — int32 NodeIndex = 0;
109 Объявляет — float WeightSum = 0.0f;
111 Ветка препроцессора — #if WITH_EDITOR
112   Объявляет — bool bIsPIESound = (GEditor != nullptr) && ((GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != nullptr) && ActiveSound.GetWorldID() > 0);
114   Если (bIsPIESound)
117     Цикл с условием — while (PIEHiddenNodes.Contains(NodeIndex))
119       Операция — NodeIndex++
126 Цикл — for (int32 i = 0; i < Weights.Num(); ++i)
128   Ветка препроцессора — #if WITH_EDITOR
129     Если (!bIsPIESound || !PIEHiddenNodes.Contains(i))
129       Операция — 
132   Если (!bRandomizeWithoutReplacement || !HasBeenUsed[i])
134     Обновляет WeightSum операцией += с Weights[i]
139 Объявляет — float Choice = FMath::FRand() * WeightSum;
140 Записывает в WeightSum значение 0.0f
141 Цикл — for (int32 i = 0; i < ChildNodes.Num() && i < Weights.Num(); ++i)
143   Ветка препроцессора — #if WITH_EDITOR
144     Если (!bIsPIESound || !PIEHiddenNodes.Contains(i))
144       Операция — 
147   Если (bRandomizeWithoutReplacement && HasBeenUsed[i])
149     Переходит к следующей итерации — continue;
151   Обновляет WeightSum операцией += с Weights[i]
152   Если (Choice < WeightSum)
154     Записывает в NodeIndex значение i
155     Записывает в HasBeenUsed[i] значение true
156     Операция — NumRandomUsed++
157     Выходит из ближайшего цикла или switch — break;
162 Возвращает NodeIndex
```

<a id="sym-1352732"></a>

## USoundNodeRandom::DetermineAmountOfBranchesToPreselect

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 165 · function

```
int32 USoundNodeRandom::DetermineAmountOfBranchesToPreselect()
```

AST · строки 165–199

```
167 Объявляет — int32 AmountOfBranchesToPreselect = 0;
168 Объявляет — int32 OverrideForAmountOfBranchesToPreselect = 0;
171 Если (MaxRandomBranchesCVar > 0)
174   Записывает в OverrideForAmountOfBranchesToPreselect значение MaxRandomBranchesCVar
176 Иначе
179   Записывает в OverrideForAmountOfBranchesToPreselect значение FPlatformCompressionUtilities::GetMaxPreloadedBranchesForCurrentPlatform()
182 Если (PreselectAtLevelLoad > 0 && OverrideForAmountOfBranchesToPreselect > 0)
186   Записывает в AmountOfBranchesToPreselect значение FMath::Min(PreselectAtLevelLoad, OverrideForAmountOfBranchesToPreselect)
188 Иначе
188   Если (PreselectAtLevelLoad > 0)
190     Записывает в AmountOfBranchesToPreselect значение PreselectAtLevelLoad
192   Иначе
195     Записывает в AmountOfBranchesToPreselect значение OverrideForAmountOfBranchesToPreselect
198 Возвращает AmountOfBranchesToPreselect
```

<a id="sym-1352733"></a>

## USoundNodeRandom::ParseNodes

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 201 · function

```
void USoundNodeRandom::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST с фрагментами · строки 201–250

```
203 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(int32))
204 Вызывает DECLARE_SOUNDNODE_ELEMENT(int32, NodeIndex)
207 Если (*RequiresInitialization)
209   Если (PrimeRandomSoundNodesCVar != 0)
211     Вызывает PrimeChildWavePlayers(true)
214   Записывает в NodeIndex значение ChooseNodeIndex(ActiveSound)
215   Записывает в *RequiresInitialization значение 0
218 Ветка препроцессора — #if WITH_EDITOR
219   Объявляет — bool bIsPIESound = (GEditor != nullptr) && ((GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != nullptr) && ActiveSound.GetWorldID() > 0);
223 Если (bRandomizeWithoutReplacement && (HasBeenUsed.Num() > 0) && (NumRandomUsed >= HasBeenUsed.Num() #if WITH_EDITOR || (bIsPIESound && NumRandomUsed >= (HasBeenUsed.Num() - PIEHiddenNodes.Num())) #endif //WITH_EDITOR ))
230   Цикл — for (int32 i = 0; i < HasBeenUsed.Num(); ++i)
232     Если (HasBeenUsed.Num() > NodeIndex)
234       Записывает в HasBeenUsed[i] значение false
239   Если (HasBeenUsed.IsValidIndex(NodeIndex))
241     Записывает в HasBeenUsed[NodeIndex] значение true
243   Записывает в NumRandomUsed значение 1
246 Если (NodeIndex < ChildNodes.Num() && ChildNodes[NodeIndex])
248   Вызывает ChildNodes[NodeIndex]->ParseNodes(AudioDevice, GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[NodeIndex], NodeIndex), ActiveSound, ParseParams, WaveInstances)
```

<a id="sym-1352734"></a>

## USoundNodeRandom::GetNumSounds

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 252 · function

```
int32 USoundNodeRandom::GetNumSounds(const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound) const
```

AST · строки 252–273

```
254 Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(int32))
255 Вызывает DECLARE_SOUNDNODE_ELEMENT(int32, NodeIndex)
258 Если (*RequiresInitialization)
261   Записывает в NodeIndex значение const_cast<USoundNodeRandom*>(this)->ChooseNodeIndex(ActiveSound)
262   Записывает в *RequiresInitialization значение 0
265 Вызывает check(!*RequiresInitialization)
267 Если (NodeIndex < ChildNodes.Num() && ChildNodes[NodeIndex])
269   Объявляет — const UPTRINT ChildNodeWaveInstanceHash = GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[NodeIndex], NodeIndex);
270   Возвращает ChildNodes[NodeIndex]->GetNumSounds(ChildNodeWaveInstanceHash, ActiveSound)
272 Возвращает 0
```

<a id="sym-1352735"></a>

## USoundNodeRandom::CreateStartingConnectors

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 275 · function

```
void USoundNodeRandom::CreateStartingConnectors()
```

AST · строки 275–280

```
278 Вызывает InsertChildNode( ChildNodes.Num() )
279 Вызывает InsertChildNode( ChildNodes.Num() )
```

<a id="sym-1352736"></a>

## USoundNodeRandom::InsertChildNode

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 282 · function

```
void USoundNodeRandom::InsertChildNode(int32 Index)
```

AST · строки 282–297

```
284 Вызывает FixWeightsArray()
285 Вызывает FixHasBeenUsedArray()
287 Вызывает check( Index >= 0 && Index <= Weights.Num() )
288 Вызывает check( ChildNodes.Num() == Weights.Num() )
290 Вызывает Weights.InsertUninitialized( Index )
291 Записывает в Weights[Index] значение 1.0f
293 Вызывает HasBeenUsed.InsertUninitialized( Index )
294 Записывает в HasBeenUsed[ Index ] значение false
296 Вызывает Super::InsertChildNode( Index )
```

<a id="sym-1352737"></a>

## USoundNodeRandom::RemoveChildNode

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 299 · function

```
void USoundNodeRandom::RemoveChildNode(int32 Index)
```

AST · строки 299–311

```
301 Вызывает FixWeightsArray()
302 Вызывает FixHasBeenUsedArray()
304 Вызывает check( Index >= 0 && Index < Weights.Num() )
305 Вызывает check( ChildNodes.Num() == Weights.Num() )
307 Вызывает Weights.RemoveAt( Index )
308 Вызывает HasBeenUsed.RemoveAt( Index )
310 Вызывает Super::RemoveChildNode( Index )
```

<a id="sym-1352738"></a>

## USoundNodeRandom::SetChildNodes

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 314 · function

```
void USoundNodeRandom::SetChildNodes(TArray<USoundNode * > & InChildNodes)
```

AST · строки 314–348

```
316 Вызывает Super::SetChildNodes(InChildNodes)
318 Если (Weights.Num() < ChildNodes.Num())
320   Цикл с условием — while (Weights.Num() < ChildNodes.Num())
322     Объявляет — int32 NewIndex = Weights.Num();
323     Вызывает Weights.InsertUninitialized(NewIndex)
324     Записывает в Weights[ NewIndex ] значение 1.0f
327 Иначе
327   Если (Weights.Num() > ChildNodes.Num())
329     Объявляет — const int32 NumToRemove = Weights.Num() - ChildNodes.Num();
330     Вызывает Weights.RemoveAt(Weights.Num() - NumToRemove, NumToRemove)
333 Если (HasBeenUsed.Num() < ChildNodes.Num())
335   Цикл с условием — while (HasBeenUsed.Num() < ChildNodes.Num())
337     Объявляет — int32 NewIndex = HasBeenUsed.Num();
338     Вызывает HasBeenUsed.InsertUninitialized(NewIndex)
339     Записывает в HasBeenUsed[ NewIndex ] значение false
342 Иначе
342   Если (HasBeenUsed.Num() > ChildNodes.Num())
344     Объявляет — const int32 NumToRemove = HasBeenUsed.Num() - ChildNodes.Num();
345     Вызывает HasBeenUsed.RemoveAt(HasBeenUsed.Num() - NumToRemove, NumToRemove)
```

<a id="sym-1352739"></a>

## USoundNodeRandom::OnBeginPIE

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 350 · function

```
void USoundNodeRandom::OnBeginPIE(const bool bIsSimulating)
```

Передаёт управление UpdatePIEHiddenNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает UpdatePIEHiddenNodes()
```

<a id="sym-1352740"></a>

## USoundNodeRandom::UpdatePIEHiddenNodes

Source/Runtime/Engine/Private/SoundNodeRandom.cpp, строка 357 · function

```
void USoundNodeRandom::UpdatePIEHiddenNodes()
```

AST · строки 357–381

```
360 Объявляет — int32 NodesToHide = ChildNodes.Num() - PreselectAtLevelLoad;
361 Если (PreselectAtLevelLoad > 0 && NodesToHide > 0)
364   Вызывает PIEHiddenNodes.Empty()
365   Цикл с условием — while (PIEHiddenNodes.Num() < NodesToHide)
367     Вызывает PIEHiddenNodes.AddUnique(FMath::Rand() % ChildNodes.Num())
370   Цикл — for( int32 i = 0; i < HasBeenUsed.Num(); ++i )
372     Записывает в HasBeenUsed[ i ] значение false
374   Записывает в NumRandomUsed значение 0
377 Иначе
377   Если ((PreselectAtLevelLoad <= 0 || NodesToHide <= 0))
379     Вызывает PIEHiddenNodes.Empty()
```

<a id="sym-1352741"></a>

## USoundNodeSoundClass::USoundNodeSoundClass

Source/Runtime/Engine/Private/SoundNodeSoundClass.cpp, строка 15 · function

```
USoundNodeSoundClass::USoundNodeSoundClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer) , bRetainingAudioDueToSoundClass(false)
18 Пустое тело функции.
```

<a id="sym-1352742"></a>

## USoundNodeSoundClass::ParseNodes

Source/Runtime/Engine/Private/SoundNodeSoundClass.cpp, строка 21 · function

```
void USoundNodeSoundClass::ParseNodes(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 21–30

```
23 Объявляет — FSoundParseParameters UpdatedParseParams = ParseParams;
24 Если (SoundClassOverride)
26   Записывает в UpdatedParseParams.SoundClass значение SoundClassOverride
29 Вызывает Super::ParseNodes( AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParseParams, WaveInstances )
```

<a id="sym-1352743"></a>

## USoundNodeSoundClass::PostLoad

Source/Runtime/Engine/Private/SoundNodeSoundClass.cpp, строка 32 · function

```
void USoundNodeSoundClass::PostLoad()
```

AST · строки 32–56

```
34 Вызывает Super::PostLoad()
36 Объявляет — ESoundWaveLoadingBehavior SoundClassLoadingBehavior = ESoundWaveLoadingBehavior::Inherited;
38 Объявляет — USoundClass* CurrentSoundClass = SoundClassOverride;
41 Цикл с условием — while (SoundClassLoadingBehavior == ESoundWaveLoadingBehavior::Inherited && CurrentSoundClass != nullptr)
43   Записывает в SoundClassLoadingBehavior значение CurrentSoundClass->Properties.LoadingBehavior
44   Записывает в CurrentSoundClass значение CurrentSoundClass->ParentClass
47 Если (!GIsEditor && SoundClassLoadingBehavior == ESoundWaveLoadingBehavior::RetainOnLoad)
49   Вызывает RetainChildWavePlayers(true)
50   Записывает в bRetainingAudioDueToSoundClass значение true
52 Иначе
52   Если (SoundClassLoadingBehavior == ESoundWaveLoadingBehavior::PrimeOnLoad)
54     Вызывает PrimeChildWavePlayers(true)
```

<a id="sym-1352744"></a>

## USoundNodeSoundClass::BeginDestroy

Source/Runtime/Engine/Private/SoundNodeSoundClass.cpp, строка 58 · function

```
void USoundNodeSoundClass::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Super::BeginDestroy()
```

<a id="sym-1352745"></a>

## USoundNodeSwitch::USoundNodeSwitch

Source/Runtime/Engine/Private/SoundNodeSwitch.cpp, строка 13 · function

```
USoundNodeSwitch::USoundNodeSwitch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1352746"></a>

## USoundNodeSwitch::ParseNodes

Source/Runtime/Engine/Private/SoundNodeSwitch.cpp, строка 18 · function

```
void USoundNodeSwitch::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 18–35

```
20 Объявляет — FAudioParameter Param;
21 Если (ActiveSound.GetTransmitter()->GetParameter(IntParameterName, Param))
23   Обновляет Param.IntParam операцией += с 1
26 Если (Param.IntParam < 0 || Param.IntParam >= ChildNodes.Num())
28   Записывает в Param.IntParam значение 0
31 Если (Param.IntParam < ChildNodes.Num() && ChildNodes[Param.IntParam])
33   Вызывает ChildNodes[Param.IntParam]->ParseNodes(AudioDevice, GetNodeWaveInstanceHash(NodeWaveInstanceHash, ChildNodes[Param.IntParam], Param.IntParam), ActiveSound, ParseParams, WaveInstances)
```

<a id="sym-1352747"></a>

## USoundNodeSwitch::CreateStartingConnectors

Source/Runtime/Engine/Private/SoundNodeSwitch.cpp, строка 37 · function

```
void USoundNodeSwitch::CreateStartingConnectors()
```

AST · строки 37–43

```
39 Вызывает InsertChildNode(ChildNodes.Num())
40 Вызывает InsertChildNode(ChildNodes.Num())
41 Вызывает InsertChildNode(ChildNodes.Num())
42 Вызывает InsertChildNode(ChildNodes.Num())
```

<a id="sym-1352748"></a>

## USoundNodeSwitch::RenamePins

Source/Runtime/Engine/Private/SoundNodeSwitch.cpp, строка 46 · function

```
void USoundNodeSwitch::RenamePins()
```

AST · строки 46–51

```
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Вызывает USoundCue::GetSoundCueAudioEditor()->RenameNodePins(this)
```

<a id="sym-1352749"></a>

## USoundNodeSwitch::GetInputPinName

Source/Runtime/Engine/Private/SoundNodeSwitch.cpp, строка 53 · function

```
FText USoundNodeSwitch::GetInputPinName(int32 PinIndex) const
```

AST · строки 53–63

```
55 Если (PinIndex == 0)
57   Возвращает LOCTEXT("ParamUnset", "Parameter Unset")
59 Иначе
61   Возвращает FText::FromString(FString::Printf(TEXT("%d"), PinIndex - 1))
```

<a id="sym-1352750"></a>

## USoundNodeSwitch::GetTitle

Source/Runtime/Engine/Private/SoundNodeSwitch.cpp, строка 65 · function

```
FText USoundNodeSwitch::GetTitle() const
```

AST · строки 65–72

```
67 Объявляет — FFormatNamedArguments Arguments;
68 Вызывает Arguments.Add(TEXT("Description"), Super::GetTitle())
69 Вызывает Arguments.Add(TEXT("ParameterName"), FText::FromName(IntParameterName))
71 Возвращает FText::Format(LOCTEXT("Title", "{Description} ({ParameterName})"), Arguments)
```

<a id="sym-1352751"></a>

## USoundNodeWaveParam::USoundNodeWaveParam

Source/Runtime/Engine/Private/SoundNodeWaveParam.cpp, строка 16 · function

```
USoundNodeWaveParam::USoundNodeWaveParam(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-1352752"></a>

## USoundNodeWaveParam::GetDuration

Source/Runtime/Engine/Private/SoundNodeWaveParam.cpp, строка 21 · function

```
float USoundNodeWaveParam::GetDuration()
```

AST · строки 21–25

```
24 Возвращает INDEFINITELY_LOOPING_DURATION
```

<a id="sym-1352753"></a>

## USoundNodeWaveParam::ParseNodes

Source/Runtime/Engine/Private/SoundNodeWaveParam.cpp, строка 27 · function

```
void USoundNodeWaveParam::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST с фрагментами · строки 27–64

```
29 Объявляет — FAudioParameter ParamValue;
30 Вызывает ActiveSound.GetTransmitter()->GetParameter(WaveParameterName, ParamValue)
32 Если (USoundWave* NewWave = Cast<USoundWave>(ParamValue.ObjectParam))
34   Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(USoundWave*))
35   Фрагмент с неоднозначным синтаксисом — DECLARE_SOUNDNODE_ELEMENT(USoundWave*, PrevWave)
35   Операция — ;
37   Объявляет — const UPTRINT WaveHash = GetNodeWaveInstanceHash(NodeWaveInstanceHash, (UPTRINT)NewWave, 0);
39   Если (PrevWave != NewWave)
41     Если (FSoundCueParameterTransmitter* SoundCueTransmitter = static_cast<FSoundCueParameterTransmitter*>(ActiveSound.GetTransmitter()))
44       Вызывает SoundCueTransmitter->RemoveChildTransmitter(GetNodeWaveInstanceHash(NodeWaveInstanceHash, (UPTRINT)PrevWave, 0))
46       Объявляет — Audio::FParameterTransmitterInitParams Params;
47       Записывает в Params.InstanceID значение Audio::GetTransmitterID(ActiveSound.GetAudioComponentID(), WaveHash, ActiveSound.GetPlayOrder())
48       Записывает в Params.SampleRate значение AudioDevice->GetSampleRate()
49       Записывает в Params.AudioDeviceID значение AudioDevice->DeviceID
51       Вызывает SoundCueTransmitter->CreateChildTransmitter(WaveHash, *NewWave, MoveTemp(Params))
54     Записывает в PrevWave значение NewWave
57   Вызывает NewWave->Parse(AudioDevice, WaveHash, ActiveSound, ParseParams, WaveInstances)
59 Иначе
62   Вызывает Super::ParseNodes(AudioDevice, NodeWaveInstanceHash, ActiveSound, ParseParams, WaveInstances)
```

<a id="sym-1352754"></a>

## USoundNodeWavePlayer::Serialize

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 15 · function

```
void USoundNodeWavePlayer::Serialize(FArchive & Ar)
```

AST · строки 15–33

```
17 Вызывает Super::Serialize(Ar)
19 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
21 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::HardSoundReferences)
23   Если (Ar.IsLoading())
25     Операция — Ar << SoundWave
27   Иначе
27     Если (Ar.IsSaving())
29       Объявляет — USoundWave* HardReference = (ShouldHardReferenceAsset(Ar.CookingTarget()) ? ToRawPtr(SoundWave) : nullptr);
30       Операция — Ar << HardReference
```

<a id="sym-1352755"></a>

## USoundNodeWavePlayer::ContainsProceduralSoundReference

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 35 · function

```
bool USoundNodeWavePlayer::ContainsProceduralSoundReference() const
```

AST · строки 35–42

```
37 Если (SoundWave)
39   Возвращает SoundWave->IsA<USoundWaveProcedural>()
41 Возвращает false
```

<a id="sym-1352756"></a>

## USoundNodeWavePlayer::LoadAsset

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 44 · function

```
void USoundNodeWavePlayer::LoadAsset(bool bAddToRoot)
```

AST · строки 44–109

```
46 Если (IsAsyncLoadingMultithreaded())
48   Записывает в SoundWave значение SoundWaveAssetPtr.Get()
49   Если (SoundWave && SoundWave->HasAnyFlags(RF_NeedLoad))
54     Записывает в SoundWave значение nullptr
56   Если (SoundWave == nullptr)
58     Объявляет — const FString LongPackageName = SoundWaveAssetPtr.GetLongPackageName();
59     Если (!LongPackageName.IsEmpty())
61       Вызывает UE_LOGF(LogAudio, VeryVerbose, " '%ls:%ls', Async loading...", *GetNameSafe(GetOuter()), *GetName())
62       Записывает в bAsyncLoading значение true
63       Вызывает LoadPackageAsync(LongPackageName, FLoadPackageAsyncDelegate::CreateUObject(this, &USoundNodeWavePlayer::OnSoundWaveLoaded, bAddToRoot))
66   Иначе
66     Если (bAddToRoot)
68       Вызывает SoundWave->AddToRoot()
70   Если (SoundWave)
72     Вызывает SoundWave->AddToCluster(this, true)
77     Если (!IsRunningCookCommandlet())
79       Вызывает SoundWave->InitResources()
83 Иначе
85   Вызывает UE_LOGF(LogAudio, VeryVerbose, "'%ls:%ls', DOING SYNCRONOUS loading... %ls", *GetNameSafe(GetOuter()), *GetName(), SoundWaveAssetPtr.IsPending() ? TEXT("pending.") : TEXT("not-pending.") )
91   Записывает в SoundWave значение SoundWaveAssetPtr.LoadSynchronous()
92   Если (SoundWave)
94     Если (bAddToRoot)
96       Вызывает SoundWave->AddToRoot()
98     Вызывает SoundWave->AddToCluster(this)
103     Если (!IsRunningCookCommandlet())
105       Вызывает SoundWave->InitResources()
```

<a id="sym-1352757"></a>

## USoundNodeWavePlayer::ClearAssetReferences

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 111 · function

```
void USoundNodeWavePlayer::ClearAssetReferences()
```

Выполняет присваивание SoundWave из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в SoundWave значение nullptr
```

<a id="sym-1352758"></a>

## USoundNodeWavePlayer::OnSoundWaveLoaded

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 116 · function

```
void USoundNodeWavePlayer::OnSoundWaveLoaded(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result,bool bAddToRoot)
```

AST · строки 116–131

```
118 Если (Result == EAsyncLoadingResult::Succeeded)
120   Записывает в SoundWave значение SoundWaveAssetPtr.Get()
121   Если (SoundWave)
123     Если (bAddToRoot)
125       Вызывает SoundWave->AddToRoot()
127     Вызывает SoundWave->AddToCluster(this)
130 Записывает в bAsyncLoading значение false
```

<a id="sym-1352759"></a>

## USoundNodeWavePlayer::SetSoundWave

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 133 · function

```
void USoundNodeWavePlayer::SetSoundWave(USoundWave * InSoundWave)
```

AST · строки 133–137

```
135 Записывает в SoundWave значение InSoundWave
136 Записывает в SoundWaveAssetPtr значение InSoundWave
```

<a id="sym-1352760"></a>

## USoundNodeWavePlayer::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 140 · function

```
void USoundNodeWavePlayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление LoadAsset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–148

```
147 Вызывает LoadAsset()
```

<a id="sym-1352761"></a>

## USoundNodeWavePlayer::ParseNodes

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 151 · function

```
void USoundNodeWavePlayer::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 151–242

```
153 Если (bAsyncLoading)
155   Вызывает UE_LOGF(LogAudio, Verbose, "Asynchronous load of %ls not complete in USoundNodeWavePlayer::ParseNodes, will attempt to play later.", *GetFullNameSafe(this))
157   Записывает в ActiveSound.bFinished значение false
158   Завершает вызов без значения
161 Если (SoundWave)
163   Вызывает RETRIEVE_SOUNDNODE_PAYLOAD(sizeof(int32))
164   Вызывает DECLARE_SOUNDNODE_ELEMENT(int32, bPlayFailed)
166   Если (*RequiresInitialization)
168     Записывает в bPlayFailed значение 0
170     Если (FSoundCueParameterTransmitter* SoundCueTransmitter = static_cast<FSoundCueParameterTransmitter*>(ActiveSound.GetTransmitter()))
172       Объявляет — Audio::FParameterTransmitterInitParams Params;
173       Записывает в Params.InstanceID значение Audio::GetTransmitterID(ActiveSound.GetAudioComponentID(), NodeWaveInstanceHash, ActiveSound.GetPlayOrder())
174       Записывает в Params.SampleRate значение AudioDevice->GetSampleRate()
175       Записывает в Params.AudioDeviceID значение AudioDevice->DeviceID
177       Вызывает SoundCueTransmitter->CreateChildTransmitter(NodeWaveInstanceHash, *SoundWave, MoveTemp(Params))
180     Записывает в *RequiresInitialization значение 0
185   Объявляет — const bool bWaveIsLooping = SoundWave->bLooping;
186   Записывает в SoundWave->bLooping значение false
188   Если (bLooping || (SoundWave->bProcedural && !SoundWave->IsOneShot()))
190     Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
191     Записывает в UpdatedParams.bLooping значение true
192     Вызывает SoundWave->Parse(AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances)
194   Иначе
194     Если (ParseParams.bEnableRetrigger)
197       Вызывает SoundWave->Parse(AudioDevice, NodeWaveInstanceHash, ActiveSound, ParseParams, WaveInstances)
199     Иначе
202       Если (!ActiveSound.bHasVirtualized)
206         Если (bPlayFailed == 0)
208           Объявляет — const int32 InitActiveSoundWaveInstanceNum = ActiveSound.GetWaveInstances().Num();
209           Объявляет — const int32 InitWaveInstancesNum = WaveInstances.Num();
211           Вызывает SoundWave->Parse(AudioDevice, NodeWaveInstanceHash, ActiveSound, ParseParams, WaveInstances)
213           Объявляет — const bool bFailed = ActiveSound.GetWaveInstances().Num() == InitActiveSoundWaveInstanceNum && WaveInstances.Num() == InitWaveInstancesNum;
214           Если (bFailed)
216             Записывает в bPlayFailed значение 1
222   Записывает в SoundWave->bLooping значение bWaveIsLooping
224 Иначе
224   Если (!SoundWaveAssetPtr.IsNull() && !bAsyncLoadRequestPending)
226     Вызывает UE_LOGF(LogAudio, Warning, "Asynchronous load of %ls required in USoundNodeWavePlayer::ParseNodes when we attempted to play, likely because the quality node was changed.", *GetFullNameSafe(this))
229     Записывает в bAsyncLoadRequestPending значение true
231     Объявляет — TWeakObjectPtr<USoundNodeWavePlayer> WeakThis = MakeWeakObjectPtr(this);
234     Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis]() { if (WeakThis.IsValid()) { WeakThis->LoadAsset(); WeakThis->bAsyncLoadRequestPending = false; } })
```

<a id="sym-1352762"></a>

## USoundNodeWavePlayer::ParseNodes::__anon46b235a70102

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 234 · function

```
USoundNodeWavePlayer::ParseNodes::__anon46b235a70102()
```

Лямбда AST · строки 234–240

```
234 Захват лямбды — [WeakThis]
235 Если (WeakThis.IsValid())
237   Вызывает WeakThis->LoadAsset()
238   Записывает в WeakThis->bAsyncLoadRequestPending значение false
```

<a id="sym-1352763"></a>

## USoundNodeWavePlayer::GetDuration

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 244 · function

```
float USoundNodeWavePlayer::GetDuration()
```

AST · строки 244–259

```
246 Объявляет — float Duration = 0.f;
247 Если (SoundWave)
249   Если (bLooping)
251     Записывает в Duration значение INDEFINITELY_LOOPING_DURATION
253   Иначе
255     Записывает в Duration значение SoundWave->Duration
258 Возвращает Duration
```

<a id="sym-1352764"></a>

## USoundNodeWavePlayer::IsPlayWhenSilent

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 261 · function

```
bool USoundNodeWavePlayer::IsPlayWhenSilent() const
```

AST · строки 261–268

```
263 Если (SoundWave)
265   Возвращает SoundWave->VirtualizationMode == EVirtualizationMode::PlayWhenSilent
267 Возвращает false
```

<a id="sym-1352765"></a>

## USoundNodeWavePlayer::GetTitle

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 271 · function

```
FText USoundNodeWavePlayer::GetTitle() const
```

AST · строки 271–302

```
273 Объявляет — FText SoundWaveName;
274 Если (SoundWave)
276   Записывает в SoundWaveName значение FText::FromString(SoundWave->GetFName().ToString())
278 Иначе
278   Если (SoundWaveAssetPtr.IsValid())
280     Записывает в SoundWaveName значение FText::FromString(SoundWaveAssetPtr.GetAssetName())
282   Иначе
284     Записывает в SoundWaveName значение LOCTEXT("NoSoundWave", "NONE")
287 Объявляет — FText Title;
289 Объявляет — FFormatNamedArguments Arguments;
290 Вызывает Arguments.Add(TEXT("Description"), Super::GetTitle())
291 Вызывает Arguments.Add(TEXT("SoundWaveName"), SoundWaveName)
292 Если (bLooping)
294   Записывает в Title значение FText::Format(LOCTEXT("LoopingSoundWaveDescription", "Looping {Description} : {SoundWaveName}"), Arguments)
296 Иначе
298   Записывает в Title значение FText::Format(LOCTEXT("NonLoopingSoundWaveDescription", "{Description} : {SoundWaveName}"), Arguments)
301 Возвращает Title
```

<a id="sym-1352766"></a>

## USoundNodeWavePlayer::GetMaxChildNodes

Source/Runtime/Engine/Private/SoundNodeWavePlayer.cpp, строка 306 · function

```
int32 USoundNodeWavePlayer::GetMaxChildNodes() const
```

AST · строки 306–309

```
308 Возвращает 0
```

<a id="sym-1352767"></a>

## FSoundSourceBusSendInfo::PostSerialize

Source/Runtime/Engine/Private/SoundSourceBus.cpp, строка 8 · function

```
void FSoundSourceBusSendInfo::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 8–32

```
10 Ветка препроцессора — #if WITH_EDITORONLY_DATA
11   Если (Ar.IsLoading())
13     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (LPFCutoffFrequency_DEPRECATED.IsSet() && !bEnableLPFCutoff)
17     Записывает в bEnableLPFCutoff значение 1
18     Записывает в LPFCutoff значение LPFCutoffFrequency_DEPRECATED.GetValue()
20     Вызывает LPFCutoffFrequency_DEPRECATED.Reset()
22     Если (HPFCutoffFrequency_DEPRECATED.IsSet() && !bEnableHPFCutoff)
24       Записывает в bEnableHPFCutoff значение 1
25       Записывает в HPFCutoff значение HPFCutoffFrequency_DEPRECATED.GetValue()
27     Вызывает HPFCutoffFrequency_DEPRECATED.Reset()
29     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352768"></a>

## USoundSourceBus::USoundSourceBus

Source/Runtime/Engine/Private/SoundSourceBus.cpp, строка 34 · function

```
USoundSourceBus::USoundSourceBus(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–41

```
35 Инициализирует — : Super(ObjectInitializer)
38 Записывает в bIsSourceBus значение true
40 Вызывает Init()
```

<a id="sym-1352769"></a>

## USoundSourceBus::PostLoad

Source/Runtime/Engine/Private/SoundSourceBus.cpp, строка 43 · function

```
void USoundSourceBus::PostLoad()
```

AST · строки 43–48

```
45 Вызывает Super::PostLoad()
47 Вызывает Init()
```

<a id="sym-1352770"></a>

## USoundSourceBus::Init

Source/Runtime/Engine/Private/SoundSourceBus.cpp, строка 50 · function

```
void USoundSourceBus::Init()
```

AST · строки 50–69

```
53 Записывает в Duration значение GetDuration()
56 Записывает в bLooping значение (SourceBusDuration == 0.0f)
59 Выбор ветви — switch (SourceBusChannels)
61   Ветка ESourceBusChannels::Mono
62     Записывает в NumChannels значение 1
63     Выходит из ближайшего цикла или switch — break;
65   Ветка ESourceBusChannels::Stereo
66     Записывает в NumChannels значение 2
67     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1352771"></a>

## USoundSourceBus::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundSourceBus.cpp, строка 72 · function

```
void USoundSourceBus::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 72–76

```
74 Вызывает Init()
75 Записывает в MaxDistance значение ComputeMaxDistance()
```

<a id="sym-1352772"></a>

## USoundSourceBus::Serialize

Source/Runtime/Engine/Private/SoundSourceBus.cpp, строка 79 · function

```
void USoundSourceBus::Serialize(FArchive & InArchive)
```

AST · строки 79–91

```
81 Вызывает Super::Serialize(InArchive)
83 Ветка препроцессора — #if WITH_EDITORONLY_DATA
84   Если (InArchive.IsLoading())
87     Записывает в ModulationSettings.PitchRouting значение EModulationRouting::Disable
88     Вызывает ModulationSettings.PitchModulationDestination.Modulators.Empty()
```

<a id="sym-1352773"></a>

## USoundSourceBus::IsPlayable

Source/Runtime/Engine/Private/SoundSourceBus.cpp, строка 93 · function

```
bool USoundSourceBus::IsPlayable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–96

```
95 Возвращает true
```

<a id="sym-1352774"></a>

## USoundSourceBus::GetDuration

Source/Runtime/Engine/Private/SoundSourceBus.cpp, строка 98 · function

```
float USoundSourceBus::GetDuration() const
```

AST · строки 98–101

```
100 Возвращает (SourceBusDuration > 0.0f) ? SourceBusDuration : INDEFINITELY_LOOPING_DURATION
```

<a id="sym-1352775"></a>

## USoundSubmixWithParentBase::USoundSubmixWithParentBase

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 40 · function

```
USoundSubmixWithParentBase::USoundSubmixWithParentBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–44

```
41 Инициализирует — : Super(ObjectInitializer) , ParentSubmix(nullptr) , bIsDynamic(0)
44 Пустое тело функции.
```

<a id="sym-1352776"></a>

## USoundSubmixBase::USoundSubmixBase

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 46 · function

```
USoundSubmixBase::USoundSubmixBase(const FObjectInitializer & ObjectInitializer)
```

Границы Ctags · строки 46–50

```
50 Пустое тело функции.
```

<a id="sym-1352777"></a>

## USoundSubmix::USoundSubmix

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 52 · function

```
USoundSubmix::USoundSubmix(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–67

```
53 Инициализирует — : Super(ObjectInitializer) , bMuteWhenBackgrounded(0) , AmbisonicsPluginSettings(nullptr) , EnvelopeFollowerAttackTime(10) , EnvelopeFollowerReleaseTime(500)
59 Объявляет — using namespace SoundSubmixPrivate;
60 Записывает в OutputVolumeModulation.Value значение Default_OutputVolumeModulation
61 Записывает в WetLevelModulation.Value значение Default_WetLevelModulation
62 Записывает в DryLevelModulation.Value значение Default_DryLevelModulation
64 Ветка препроцессора — #if WITH_EDITORONLY_DATA
65   Вызывает InitDeprecatedDefaults()
```

<a id="sym-1352778"></a>

## USoundSubmix::Serialize

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 69 · function

```
void USoundSubmix::Serialize(FArchive & Ar)
```

AST · строки 69–73

```
71 Вызывает Super::Serialize(Ar)
72 Вызывает Ar.UsingCustomVersion(FSoundSubmixCustomVersion::GUID)
```

<a id="sym-1352779"></a>

## USoundSubmix::PostLoad

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 75 · function

```
void USoundSubmix::PostLoad()
```

AST · строки 75–86

```
77 Вызывает Super::PostLoad()
79 Ветка препроцессора — #if WITH_EDITORONLY_DATA
81   Объявляет — const int32 Version = GetLinkerCustomVersion(FSoundSubmixCustomVersion::GUID);
82   Вызывает HandleVersionMigration(Version)
```

<a id="sym-1352780"></a>

## UEndpointSubmix::UEndpointSubmix

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 88 · function

```
UEndpointSubmix::UEndpointSubmix(const FObjectInitializer & ObjectInitializer)
```

AST · строки 88–93

```
89 Инициализирует — : Super(ObjectInitializer) , EndpointType(IAudioEndpointFactory::GetTypeNameForDefaultEndpoint())
91 Пустое тело функции.
```

<a id="sym-1352781"></a>

## USoundfieldSubmix::USoundfieldSubmix

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 95 · function

```
USoundfieldSubmix::USoundfieldSubmix(const FObjectInitializer & ObjectInitializer)
```

AST · строки 95–98

```
96 Инициализирует — : Super(ObjectInitializer) , SoundfieldEncodingFormat(ISoundfieldFactory::GetFormatNameForInheritedEncoding())
98 Пустое тело функции.
```

<a id="sym-1352782"></a>

## USoundfieldEndpointSubmix::USoundfieldEndpointSubmix

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 100 · function

```
USoundfieldEndpointSubmix::USoundfieldEndpointSubmix(const FObjectInitializer & ObjectInitializer)
```

AST · строки 100–103

```
101 Инициализирует — : Super(ObjectInitializer) , SoundfieldEndpointType(ISoundfieldEndpointFactory::DefaultSoundfieldEndpointName())
103 Пустое тело функции.
```

<a id="sym-1352783"></a>

## USoundSubmix::StartRecordingOutput

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 105 · function

```
void USoundSubmix::StartRecordingOutput(const UObject * WorldContextObject,float ExpectedDuration)
```

AST · строки 105–111

```
107 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
109   Вызывает StartRecordingOutput(AudioDevice, ExpectedDuration)
```

<a id="sym-1352784"></a>

## USoundSubmix::StartRecordingOutput

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 113 · function

```
void USoundSubmix::StartRecordingOutput(FAudioDevice * InDevice,float ExpectedDuration)
```

AST · строки 113–119

```
115 Если (InDevice)
117   Вызывает InDevice->StartRecording(this, ExpectedDuration)
```

<a id="sym-1352785"></a>

## USoundSubmix::StopRecordingOutput

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 121 · function

```
void USoundSubmix::StopRecordingOutput(const UObject * WorldContextObject,EAudioRecordingExportType ExportType,const FString & Name,FString Path,USoundWave * ExistingSoundWaveToOverwrite)
```

AST · строки 121–127

```
123 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
125   Вызывает StopRecordingOutput(AudioDevice, ExportType, Name, Path, ExistingSoundWaveToOverwrite)
```

<a id="sym-1352786"></a>

## USoundSubmix::StopRecordingOutput

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 129 · function

```
void USoundSubmix::StopRecordingOutput(FAudioDevice * InDevice,EAudioRecordingExportType ExportType,const FString & Name,FString Path,USoundWave * ExistingSoundWaveToOverwrite)
```

AST · строки 129–193

```
131 Если (InDevice)
133   Объявляет — float SampleRate;
134   Объявляет — float ChannelCount;
136   Объявляет — Audio::AlignedFloatBuffer& RecordedBuffer = InDevice->StopRecording(this, ChannelCount, SampleRate);
139   Если (RecordedBuffer.Num() == 0)
141     Завершает вызов без значения
145   Вызывает RecordingData.Reset(new Audio::FAudioRecordingData())
147   Записывает в RecordingData->InputBuffer значение Audio::TSampleBuffer<int16>(RecordedBuffer, ChannelCount, SampleRate)
149   Выбор ветви — switch (ExportType)
151     Ветка EAudioRecordingExportType::SoundWave
154       Если (GIsEditor)
156         Вызывает RecordingData->Writer.BeginWriteToSoundWave(Name, RecordingData->InputBuffer, Path, [this](const USoundWave* Result) { if (OnSubmixRecordedFileDone.IsBound()) { OnSubmixRecordedFileDone.Broadcast(Result); } })
164       Иначе
166         Вызывает RecordingData->Writer.BeginGeneratingSoundWaveFromBuffer(RecordingData->InputBuffer, nullptr, [this](const USoundWave* Result) { if (OnSubmixRecordedFileDone.IsBound()) { OnSubmixRecordedFileDone.Broadcast(Result); } })
175       Выходит из ближайшего цикла или switch — break;
177     Ветка EAudioRecordingExportType::WavFile
179       Вызывает RecordingData->Writer.BeginWriteToWavFile(RecordingData->InputBuffer, Name, Path, [this]() { if (OnSubmixRecordedFileDone.IsBound()) { OnSubmixRecordedFileDone.Broadcast(nullptr); } })
187       Выходит из ближайшего цикла или switch — break;
189     Ветка default
190       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1352787"></a>

## USoundSubmix::StopRecordingOutput::__anon026648f90102

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 157 · function

```
USoundSubmix::StopRecordingOutput::__anon026648f90102(const USoundWave* Result)
```

Лямбда AST · строки 157–162

```
156 Захват лямбды — [this]
158 Если (OnSubmixRecordedFileDone.IsBound())
160   Вызывает OnSubmixRecordedFileDone.Broadcast(Result)
```

<a id="sym-1352788"></a>

## USoundSubmix::StopRecordingOutput::__anon026648f90202

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 167 · function

```
USoundSubmix::StopRecordingOutput::__anon026648f90202(const USoundWave* Result)
```

Лямбда AST · строки 167–172

```
166 Захват лямбды — [this]
168 Если (OnSubmixRecordedFileDone.IsBound())
170   Вызывает OnSubmixRecordedFileDone.Broadcast(Result)
```

<a id="sym-1352789"></a>

## USoundSubmix::StopRecordingOutput::__anon026648f90302

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 180 · function

```
USoundSubmix::StopRecordingOutput::__anon026648f90302()
```

Лямбда AST · строки 180–185

```
179 Захват лямбды — [this]
181 Если (OnSubmixRecordedFileDone.IsBound())
183   Вызывает OnSubmixRecordedFileDone.Broadcast(nullptr)
```

<a id="sym-1352790"></a>

## USoundSubmix::StartEnvelopeFollowing

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 195 · function

```
void USoundSubmix::StartEnvelopeFollowing(const UObject * WorldContextObject)
```

AST · строки 195–201

```
197 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
199   Вызывает StartEnvelopeFollowing(AudioDevice)
```

<a id="sym-1352791"></a>

## USoundSubmix::StartEnvelopeFollowing

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 203 · function

```
void USoundSubmix::StartEnvelopeFollowing(FAudioDevice * InAudioDevice)
```

AST · строки 203–209

```
205 Если (InAudioDevice)
207   Вызывает InAudioDevice->StartEnvelopeFollowing(this)
```

<a id="sym-1352792"></a>

## USoundSubmix::StopEnvelopeFollowing

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 211 · function

```
void USoundSubmix::StopEnvelopeFollowing(const UObject * WorldContextObject)
```

AST · строки 211–217

```
213 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
215   Вызывает StopEnvelopeFollowing(AudioDevice)
```

<a id="sym-1352793"></a>

## USoundSubmix::StopEnvelopeFollowing

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 219 · function

```
void USoundSubmix::StopEnvelopeFollowing(FAudioDevice * InAudioDevice)
```

AST · строки 219–225

```
221 Если (InAudioDevice)
223   Вызывает InAudioDevice->StopEnvelopeFollowing(this)
```

<a id="sym-1352794"></a>

## USoundSubmix::AddEnvelopeFollowerDelegate

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 227 · function

```
void USoundSubmix::AddEnvelopeFollowerDelegate(const UObject * WorldContextObject,const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

AST · строки 227–233

```
229 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
231   Вызывает AudioDevice->AddEnvelopeFollowerDelegate(this, OnSubmixEnvelopeBP)
```

<a id="sym-1352795"></a>

## USoundSubmix::RemoveEnvelopeFollowerDelegate

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 235 · function

```
void USoundSubmix::RemoveEnvelopeFollowerDelegate(const UObject * WorldContextObject,const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

AST · строки 235–241

```
237 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
239   Вызывает AudioDevice->RemoveEnvelopeFollowerDelegate(this, OnSubmixEnvelopeBP)
```

<a id="sym-1352796"></a>

## USoundSubmix::AddSpectralAnalysisDelegate

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 243 · function

```
void USoundSubmix::AddSpectralAnalysisDelegate(const UObject * WorldContextObject,const TArray<FSoundSubmixSpectralAnalysisBandSettings> & InBandSettings,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP,float UpdateRate,float DecibelNoiseFloor,bool bDoNormalize,bool bDoAutoRange,float AutoRangeAttackTime,float AutoRangeReleaseTime)
```

AST · строки 243–250

```
245 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
247   Объявляет — FSoundSpectrumAnalyzerDelegateSettings DelegateSettings = USoundSubmix::GetSpectrumAnalysisDelegateSettings(InBandSettings, UpdateRate, DecibelNoiseFloor, bDoNormalize, bDoAutoRange, AutoRangeAttackTime, AutoRangeReleaseTime);
248   Вызывает AudioDevice->AddSpectralAnalysisDelegate(this, DelegateSettings, OnSubmixSpectralAnalysisBP)
```

<a id="sym-1352797"></a>

## USoundSubmix::RemoveSpectralAnalysisDelegate

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 252 · function

```
void USoundSubmix::RemoveSpectralAnalysisDelegate(const UObject * WorldContextObject,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

AST · строки 252–258

```
254 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
256   Вызывает AudioDevice->RemoveSpectralAnalysisDelegate(this, OnSubmixSpectralAnalysisBP)
```

<a id="sym-1352798"></a>

## USoundSubmix::StartSpectralAnalysis

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 260 · function

```
void USoundSubmix::StartSpectralAnalysis(const UObject * WorldContextObject,EFFTSize FFTSize,EFFTPeakInterpolationMethod InterpolationMethod,EFFTWindowType WindowType,float HopSize,EAudioSpectrumType SpectrumType)
```

AST · строки 260–266

```
262 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
264   Вызывает StartSpectralAnalysis(AudioDevice, FFTSize, InterpolationMethod, WindowType, HopSize, SpectrumType)
```

<a id="sym-1352799"></a>

## USoundSubmix::StartSpectralAnalysis

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 268 · function

```
void USoundSubmix::StartSpectralAnalysis(FAudioDevice * InAudioDevice,EFFTSize FFTSize,EFFTPeakInterpolationMethod InterpolationMethod,EFFTWindowType WindowType,float HopSize,EAudioSpectrumType SpectrumType)
```

AST · строки 268–275

```
270 Если (InAudioDevice)
272   Объявляет — FSoundSpectrumAnalyzerSettings Settings = USoundSubmix::GetSpectrumAnalyzerSettings(FFTSize, InterpolationMethod, WindowType, HopSize, SpectrumType);
273   Вызывает InAudioDevice->StartSpectrumAnalysis(this, Settings)
```

<a id="sym-1352800"></a>

## USoundSubmix::StopSpectralAnalysis

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 277 · function

```
void USoundSubmix::StopSpectralAnalysis(const UObject * WorldContextObject)
```

AST · строки 277–283

```
279 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
281   Вызывает AudioDevice->StopSpectrumAnalysis(this)
```

<a id="sym-1352801"></a>

## USoundSubmix::StopSpectralAnalysis

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 285 · function

```
void USoundSubmix::StopSpectralAnalysis(FAudioDevice * InAudioDevice)
```

AST · строки 285–291

```
287 Если (InAudioDevice)
289   Вызывает InAudioDevice->StopSpectrumAnalysis(this)
```

<a id="sym-1352802"></a>

## USoundSubmix::SetSubmixOutputVolume

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 293 · function

```
void USoundSubmix::SetSubmixOutputVolume(const UObject * WorldContextObject,float InOutputVolume)
```

AST · строки 293–299

```
295 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
297   Вызывает AudioDevice->SetSubmixOutputVolume(this, InOutputVolume)
```

<a id="sym-1352803"></a>

## USoundSubmix::SetSubmixWetLevel

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 301 · function

```
void USoundSubmix::SetSubmixWetLevel(const UObject * WorldContextObject,float InWetLevel)
```

AST · строки 301–307

```
303 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
305   Вызывает AudioDevice->SetSubmixWetLevel(this, InWetLevel)
```

<a id="sym-1352804"></a>

## USoundSubmix::SetSubmixDryLevel

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 309 · function

```
void USoundSubmix::SetSubmixDryLevel(const UObject * WorldContextObject,float InDryLevel)
```

AST · строки 309–315

```
311 Если (FAudioDevice* AudioDevice = GetAudioDeviceFrom(WorldContextObject))
313   Вызывает AudioDevice->SetSubmixDryLevel(this, InDryLevel)
```

<a id="sym-1352805"></a>

## USoundSubmix::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 318 · function

```
void USoundSubmix::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 318–373

```
320 Если (PropertyChangedEvent.Property != nullptr)
323   Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
325     Объявляет — FName MemberName = PropertyChangedEvent.MemberProperty->GetFName();
327     Если (MemberName == GET_MEMBER_NAME_CHECKED(USoundSubmix, bAutoDisable))
329       Объявляет — const bool NewAutoDisable = bAutoDisable;
330       Объявляет — USoundSubmix* SoundSubmix = this;
331       Вызывает AudioDeviceManager->IterateOverAllDevices([SoundSubmix, NewAutoDisable](Audio::FDeviceId Id, FAudioDevice* Device) { Device->SetSubmixAutoDisable(SoundSubmix, NewAutoDisable); })
337     Если (MemberName == GET_MEMBER_NAME_CHECKED(USoundSubmix, AutoDisableTime))
339       Объявляет — const float NewAutoDisableTime = AutoDisableTime;
340       Объявляет — USoundSubmix* SoundSubmix = this;
341       Вызывает AudioDeviceManager->IterateOverAllDevices([SoundSubmix, NewAutoDisableTime](Audio::FDeviceId Id, FAudioDevice* Device) { Device->SetSubmixAutoDisableTime(SoundSubmix, NewAutoDisableTime); })
347     Если (MemberName == GET_MEMBER_NAME_CHECKED(USoundSubmix, OutputVolumeModulation) || MemberName == GET_MEMBER_NAME_CHECKED(USoundSubmix, WetLevelModulation) || MemberName == GET_MEMBER_NAME_CHECKED(USoundSubmix, DryLevelModulation))
351       Объявляет — USoundSubmix* SoundSubmix = this;
353       Вызывает PushModulationChanges()
355       Объявляет — float NewVolumeModBase = OutputVolumeModulation.Value;
356       Объявляет — float NewWetModBase = WetLevelModulation.Value;
357       Объявляет — float NewDryModBase = DryLevelModulation.Value;
359       Вызывает AudioDeviceManager->IterateOverAllDevices([SoundSubmix, NewVolumeModBase, NewWetModBase, NewDryModBase](Audio::FDeviceId Id, FAudioDevice* Device) { Device->SetSubmixModulationBaseLevels(SoundSubmix, NewVolumeModBase, NewWetModBase, NewDryModBase); })
365     Если (MemberName == GET_MEMBER_NAME_CHECKED(USoundSubmix, SubmixEffectChain))
367       Вызывает AudioDeviceManager->RegisterSoundSubmix(this)
372 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1352806"></a>

## USoundSubmix::PostEditChangeProperty::__anon026648f90402

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 332 · function

```
USoundSubmix::PostEditChangeProperty::__anon026648f90402(Audio::FDeviceId Id, FAudioDevice* Device)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [SoundSubmix, NewAutoDisable]
333 Вызывает Device->SetSubmixAutoDisable(SoundSubmix, NewAutoDisable)
```

<a id="sym-1352807"></a>

## USoundSubmix::PostEditChangeProperty::__anon026648f90502

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 342 · function

```
USoundSubmix::PostEditChangeProperty::__anon026648f90502(Audio::FDeviceId Id, FAudioDevice* Device)
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — [SoundSubmix, NewAutoDisableTime]
343 Вызывает Device->SetSubmixAutoDisableTime(SoundSubmix, NewAutoDisableTime)
```

<a id="sym-1352808"></a>

## USoundSubmix::PostEditChangeProperty::__anon026648f90602

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 360 · function

```
USoundSubmix::PostEditChangeProperty::__anon026648f90602(Audio::FDeviceId Id, FAudioDevice* Device)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [SoundSubmix, NewVolumeModBase, NewWetModBase, NewDryModBase]
361 Вызывает Device->SetSubmixModulationBaseLevels(SoundSubmix, NewVolumeModBase, NewWetModBase, NewDryModBase)
```

<a id="sym-1352809"></a>

## USoundSubmix::SetOutputVolumeModulation

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 376 · function

```
void USoundSubmix::SetOutputVolumeModulation(const FSoundModulationDestinationSettings & InVolMod)
```

AST · строки 376–380

```
378 Записывает в OutputVolumeModulation значение InVolMod
379 Вызывает PushModulationChanges()
```

<a id="sym-1352810"></a>

## USoundSubmix::SetWetVolumeModulation

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 382 · function

```
void USoundSubmix::SetWetVolumeModulation(const FSoundModulationDestinationSettings & InVolMod)
```

AST · строки 382–386

```
384 Записывает в WetLevelModulation значение InVolMod
385 Вызывает PushModulationChanges()
```

<a id="sym-1352811"></a>

## USoundSubmix::SetDryVolumeModulation

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 388 · function

```
void USoundSubmix::SetDryVolumeModulation(const FSoundModulationDestinationSettings & InVolMod)
```

AST · строки 388–392

```
390 Записывает в DryLevelModulation значение InVolMod
391 Вызывает PushModulationChanges()
```

<a id="sym-1352812"></a>

## USoundSubmix::PushModulationChanges

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 394 · function

```
void USoundSubmix::PushModulationChanges()
```

AST · строки 394–410

```
396 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
399   Объявляет — TSet<TObjectPtr<USoundModulatorBase>> NewVolumeMod = OutputVolumeModulation.Modulators;
400   Объявляет — TSet<TObjectPtr<USoundModulatorBase>> NewWetLevelMod = WetLevelModulation.Modulators;
401   Объявляет — TSet<TObjectPtr<USoundModulatorBase>> NewDryLevelMod = DryLevelModulation.Modulators;
402   Вызывает AudioDeviceManager->IterateOverAllDevices([SoundSubmix = this, VolMod = MoveTemp(NewVolumeMod), WetMod = MoveTemp(NewWetLevelMod), DryMod = MoveTemp(NewDryLevelMod)](Audio::FDeviceId Id, FAudioDevice* Device) mutable { if (Device) { Device->UpdateSubmixModulationSettings(SoundSubmix, VolMod, WetMod, DryMod); } })
```

<a id="sym-1352813"></a>

## USoundSubmix::PushModulationChanges::__anon026648f90702

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 403 · function

```
USoundSubmix::PushModulationChanges::__anon026648f90702(Audio::FDeviceId Id, FAudioDevice* Device)
```

Лямбда AST · строки 403–408

```
402 Захват лямбды — [SoundSubmix = this, VolMod = MoveTemp(NewVolumeMod), WetMod = MoveTemp(NewWetLevelMod), DryMod = MoveTemp(NewDryLevelMod)]
404 Если (Device)
406   Вызывает Device->UpdateSubmixModulationSettings(SoundSubmix, VolMod, WetMod, DryMod)
```

<a id="sym-1352814"></a>

## USoundSubmix::GetAudioDeviceFrom

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 412 · function

```
FAudioDevice * USoundSubmix::GetAudioDeviceFrom(const UObject * WorldContextObject)
```

AST · строки 412–423

```
414 Если (GEngine)
416   Если (UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
418     Возвращает ThisWorld->GetAudioDeviceRaw()
422 Возвращает nullptr
```

<a id="sym-1352815"></a>

## USoundSubmixBase::IncrementLoadRefCount

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 425 · function

```
void USoundSubmixBase::IncrementLoadRefCount()
```

AST · строки 425–432

```
427 Объявляет — const int32 OldRefCount = RefCount.fetch_add(1, std::memory_order_relaxed);
428 Если (OldRefCount == 0)
430   Вызывает AddToRoot()
```

<a id="sym-1352816"></a>

## USoundSubmixBase::DecrementLoadRefCount

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 434 · function

```
void USoundSubmixBase::DecrementLoadRefCount()
```

AST · строки 434–441

```
436 Объявляет — const int32 OldRefCount = RefCount.fetch_sub(1, std::memory_order_relaxed);
437 Если (OldRefCount == 1 && IsRooted())
439   Вызывает RemoveFromRoot()
```

<a id="sym-1352817"></a>

## USoundSubmixBase::GetDesc

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 443 · function

```
FString USoundSubmixBase::GetDesc()
```

Возвращает результат FString с аргументами "Sound Submix". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает FString("Sound Submix")
```

<a id="sym-1352818"></a>

## USoundSubmixBase::BeginDestroy

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 448 · function

```
void USoundSubmixBase::BeginDestroy()
```

AST · строки 448–462

```
451 Объявляет — FAudioDeviceManager* AudioDeviceManager = (GEngine ? GEngine->GetAudioDeviceManager() : nullptr);
454 Если (AudioDeviceManager)
456   Вызывает AudioDeviceManager->UnregisterSoundSubmix(this)
461 Вызывает Super::BeginDestroy()
```

<a id="sym-1352819"></a>

## USoundSubmixBase::PostLoad

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 464 · function

```
void USoundSubmixBase::PostLoad()
```

AST · строки 464–512

```
466 Вызывает Super::PostLoad()
468 Если (ClearBrokenSubmixAssetsCVar)
470   Цикл — for (int32 ChildIndex = ChildSubmixes.Num() - 1; ChildIndex >= 0; ChildIndex--)
472     Объявляет — USoundSubmixBase* ChildSubmix = ChildSubmixes[ChildIndex];
474     Если (!ChildSubmix)
476       Переходит к следующей итерации — continue;
479     Если (USoundSubmixWithParentBase* CastedChildSubmix = Cast<USoundSubmixWithParentBase>(ChildSubmix))
481       Если (!ensure(CastedChildSubmix->ParentSubmix == this))
483         Вызывает UE_LOGF(LogAudio, Warning, "Submix had a child submix that didn't explicitly mark this submix as a parent!")
484         Вызывает ChildSubmixes.RemoveAtSwap(ChildIndex)
487     Иначе
489       Вызывает ensureMsgf(false, TEXT("Submix had a child submix that doesn't have an output!"))
490       Вызывает ChildSubmixes.RemoveAtSwap(ChildIndex)
496 Объявляет — FAudioDeviceManager* AudioDeviceManager = (GEngine ? GEngine->GetAudioDeviceManager() : nullptr);
499 Объявляет — const FString PathName = GetPathName();
503 Объявляет — const bool bIsTemp = PathName.StartsWith(TEXT("/Temp/"));
506 Объявляет — const bool bIsDynamicSubmix = IsDynamic(true /* bIncludeAncestors */);
508 Если (AudioDeviceManager && !bIsTemp && !bIsDynamicSubmix)
510   Вызывает AudioDeviceManager->RegisterSoundSubmix(this)
```

<a id="sym-1352820"></a>

## USoundSubmixWithParentBase::GetParent

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 514 · function

```
TObjectPtr<USoundSubmixBase> USoundSubmixWithParentBase::GetParent(Audio::FDeviceId InDeviceId) const
```

AST · строки 514–522

```
517 Если (const TObjectPtr<USoundSubmixBase>* pFound = DynamicParentSubmix.Find(InDeviceId))
519   Возвращает *pFound
521 Возвращает ParentSubmix
```

<a id="sym-1352821"></a>

## USoundSubmixWithParentBase::DynamicConnect

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 524 · function

```
bool USoundSubmixWithParentBase::DynamicConnect(const UObject * WorldContextObject,USoundSubmixBase * InParent)
```

AST · строки 524–540

```
526 Если (!WorldContextObject)
528   Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicConnect): World Context is null for [%ls]", *GetName())
529   Возвращает false
532 Объявляет — const UWorld* World = WorldContextObject->GetWorld();
533 Если (!World)
535   Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicConnect): World is null for [%ls]", *GetName())
536   Возвращает false
539 Возвращает DynamicConnect(World->GetAudioDevice(), InParent)
```

<a id="sym-1352822"></a>

## USoundSubmixWithParentBase::DynamicConnect

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 542 · function

```
bool USoundSubmixWithParentBase::DynamicConnect(FAudioDeviceHandle Handle,USoundSubmixBase * InParent)
```

AST · строки 542–621

```
544 Если (!IsDynamic(false /* bIncludeAncestors */))
546   Объявляет — const USoundSubmixBase* DynamicAncestor = FindDynamicAncestor();
547   Вызывает UE_CLOGF(DynamicAncestor, LogAudio, Warning, "Submix (DynamicConnect): Dynamic Flag not set for [%ls], you need its ancestor [%ls]. Call FindDynamicAncestor on this submix to find it. Ignoring...", *GetName(), *DynamicAncestor->GetName())
548   Вызывает UE_CLOGF(!DynamicAncestor, LogAudio, Warning, "Submix (DynamicConnect): Dynamic Flag not set for [%ls] or any of its parents, ignoring... ", *GetName())
549   Возвращает false
551 Если (!Handle.IsValid())
553   Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicConnect): No valid audio device in this world for [%ls]", *GetName())
554   Возвращает false
558 Если (Cast<USoundfieldSubmix>(this) || Cast<USoundfieldSubmix>(InParent))
560   Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicConnect): Soundfield submixes do not support dynamic connections. Submix=%ls, Parent=%ls ", *GetName(), *GetNameSafe(InParent))
561   Возвращает false
564 Если (InParent && !SubmixUtils::AreSubmixFormatsCompatible(this, InParent))
566   Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicConnect): Submix connot be connected are they are incompatible [%ls] and [%ls]", *GetName(), *GetNameSafe(InParent))
567   Возвращает false
571 Если (InParent && SubmixUtils::FindInGraph(InParent, this, true, Handle))
573   Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicConnect): Submix [%ls] is already part of the graph", *GetName())
574   Возвращает false
577 Объявляет — const Audio::DeviceID Id = Handle.GetDeviceID();
579 Объявляет — TObjectPtr<USoundSubmixBase>& CurrentParent = DynamicParentSubmix.FindOrAdd(Id);
581 Если (CurrentParent != InParent)
584   Если (CurrentParent)
586     Вызывает CurrentParent->DynamicChildSubmixes.FindOrAdd(Id).ChildSubmixes.Remove(this)
587     Вызывает UE_LOGF(LogAudio, Verbose, "Submix (DynamicConnect): Reparenting [%ls] and removing from it's parent [%ls]", *GetName(), *CurrentParent->GetName())
590   Записывает в CurrentParent значение InParent
591   Если (CurrentParent)
593     Вызывает CurrentParent->DynamicChildSubmixes.FindOrAdd(Id).ChildSubmixes.AddUnique(this)
594     Вызывает UE_LOGF(LogAudio, Verbose, "Submix (DynamicConnect): Reparenting [%ls] and adding to it's new parent [%ls]", *GetName(), *CurrentParent->GetName())
597     Вызывает Handle->SetSubmixAutoDisable(Cast<USoundSubmix>(CurrentParent.Get()), false)
601   Вызывает SubmixUtils::ForEachStaticChildRecursive( this, [&Handle, Id](USoundSubmixBase* Iter)-> void { UE_LOGF(LogAudio, Verbose, "Submix (DynamicConnect): Registering [%ls] with AudioDevice [%u]", *Iter->GetName(), Id); Handle->RegisterSoundSubmix(Iter, /* bInit*/ true); })
610   Вызывает Handle->SetSubmixAutoDisable(Cast<USoundSubmix>(this), CurrentParent == nullptr)
614   Возвращает CurrentParent != nullptr
617 Вызывает UE_CLOGF(InParent, LogAudio, Warning, "Submix (DynamicConnect): Submix [%ls] was already connected to [%ls]", *GetName(), *GetNameSafe(CurrentParent))
618 Вызывает UE_CLOGF(InParent == nullptr, LogAudio, Warning, "Submix (DynamicConnect): Connecting a [%ls] to a null parent, but our parent is already null", *GetName())
619 Возвращает false
```

<a id="sym-1352823"></a>

## USoundSubmixWithParentBase::DynamicConnect::__anon026648f90802

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 604 · function

```
void USoundSubmixWithParentBase::DynamicConnect::__anon026648f90802(USoundSubmixBase* Iter)
```

Лямбда AST · строки 604–607

```
603 Захват лямбды — [&Handle, Id]
605 Вызывает UE_LOGF(LogAudio, Verbose, "Submix (DynamicConnect): Registering [%ls] with AudioDevice [%u]", *Iter->GetName(), Id)
606 Вызывает Handle->RegisterSoundSubmix(Iter, /* bInit*/ true)
```

<a id="sym-1352824"></a>

## USoundSubmixWithParentBase::DynamicDisconnect

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 623 · function

```
bool USoundSubmixWithParentBase::DynamicDisconnect(const UObject * WorldContextObject)
```

AST · строки 623–639

```
625 Если (!WorldContextObject)
627   Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicDisconnect): World Context is null for [%ls]", *GetName())
628   Возвращает false
631 Объявляет — const UWorld* World = WorldContextObject->GetWorld();
632 Если (!World)
634   Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicDisconnect): World is null for [%ls]", *GetName())
635   Возвращает false
638 Возвращает DynamicDisconnect(World->GetAudioDevice())
```

<a id="sym-1352825"></a>

## USoundSubmixWithParentBase::DynamicDisconnect

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 641 · function

```
bool USoundSubmixWithParentBase::DynamicDisconnect(FAudioDeviceHandle Handle)
```

AST · строки 641–686

```
643 Если (!Handle.IsValid())
645   Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicDisconnect): No valid audio device in this world for [%ls]", *GetName())
646   Возвращает false
649 Если (!IsDynamic(false /* bIncludeAncestors */))
651   Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicDisconnect): Dynamic Flag not set for [%ls] ignoring.", *GetName())
652   Возвращает false
655 Объявляет — const Audio::DeviceID Id = Handle.GetDeviceID();
657 Объявляет — TObjectPtr<USoundSubmixBase>& CurrentParent = DynamicParentSubmix.FindOrAdd(Id);
659 Если (CurrentParent)
661   Вызывает UE_LOGF(LogAudio, Verbose, "Submix (DynamicDisconnect): Removing [%ls] from it's parent [%ls]", *GetName(), *CurrentParent->GetName())
663   Вызывает CurrentParent->DynamicChildSubmixes.FindOrAdd(Id).ChildSubmixes.Remove(this)
664   Записывает в CurrentParent значение nullptr
666   Вызывает SubmixUtils::ForEachStaticChildRecursive( this, [&Handle](USoundSubmixBase* Iter)-> void { Handle->UnregisterSoundSubmix(Iter, /* bReparentChildren*/ false); })
674   Если (ParentSubmix)
676     Вызывает Handle->RegisterSoundSubmix(this, false)
679   Вызывает UE_LOGF(LogAudio, Verbose, "Submix (DynamicDisconnect): Unregistering [%ls] with AudioDevice [%u]", *GetName(), Id)
681   Возвращает true
684 Вызывает UE_LOGF(LogAudio, Warning, "Submix (DynamicDisconnect): Submix was not connected to any dynamic parent [%ls]", *GetName())
685 Возвращает false
```

<a id="sym-1352826"></a>

## USoundSubmixWithParentBase::DynamicDisconnect::__anon026648f90902

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 669 · function

```
void USoundSubmixWithParentBase::DynamicDisconnect::__anon026648f90902(USoundSubmixBase* Iter)
```

Лямбда AST · строки 669–671

```
668 Захват лямбды — [&Handle]
670 Вызывает Handle->UnregisterSoundSubmix(Iter, /* bReparentChildren*/ false)
```

<a id="sym-1352827"></a>

## USoundSubmixWithParentBase::IsDynamic

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 688 · function

```
bool USoundSubmixWithParentBase::IsDynamic(const bool bIncludeAncestors) const
```

AST · строки 688–699

```
691 Если (!bIncludeAncestors)
693   Возвращает bIsDynamic
697 Объявляет — const USoundSubmixBase* Found = FindDynamicAncestor();
698 Возвращает Found != nullptr
```

<a id="sym-1352828"></a>

## USoundSubmixWithParentBase::FindDynamicAncestor

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 701 · function

```
USoundSubmixBase * USoundSubmixWithParentBase::FindDynamicAncestor()
```

AST · строки 701–705

```
703 Объявляет — const USoundSubmixBase* Found = const_cast<const USoundSubmixWithParentBase*>(this)->FindDynamicAncestor();
704 Возвращает const_cast<USoundSubmixBase*>(Found)
```

<a id="sym-1352829"></a>

## USoundSubmixWithParentBase::FindDynamicAncestor

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 707 · function

```
const USoundSubmixBase * USoundSubmixWithParentBase::FindDynamicAncestor() const
```

AST · строки 707–726

```
710 Цикл — for (const USoundSubmixWithParentBase* Current = this; Current; /* Incremented below */)
712   Если (Current->bIsDynamic)
714     Возвращает Current
716   Если (const USoundSubmixWithParentBase* Parent = Cast<USoundSubmixWithParentBase>(Current->ParentSubmix))
718     Записывает в Current значение Parent
720   Иначе
722     Выходит из ближайшего цикла или switch — break;
725 Возвращает nullptr
```

<a id="sym-1352830"></a>

## USoundSubmixBase::PostDuplicate

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 730 · function

```
void USoundSubmixBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 730–736

```
732 Если (DuplicateMode == EDuplicateMode::Normal)
734   Вызывает ChildSubmixes.Reset()
```

<a id="sym-1352831"></a>

## USoundSubmixBase::PreEditChange

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 738 · function

```
void USoundSubmixBase::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 738–745

```
740 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(USoundSubmixBase, ChildSubmixes))
743   Записывает в BackupChildSubmixes значение ChildSubmixes
```

<a id="sym-1352832"></a>

## USoundSubmixBase::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 747 · function

```
void USoundSubmixBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 747–813

```
749 Если (!GEngine)
751   Завершает вызов без значения
754 Если (PropertyChangedEvent.Property != nullptr)
756   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(USoundSubmixBase, ChildSubmixes))
759     Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildSubmixes.Num(); ChildIndex++)
761       Если (ChildSubmixes[ChildIndex] != nullptr && !BackupChildSubmixes.Contains(ChildSubmixes[ChildIndex]))
763         Если (SubmixUtils::FindInGraph(this, ChildSubmixes[ChildIndex], false))
766           Объявляет — FNotificationInfo Info(NSLOCTEXT("Engine", "UnableToChangeSoundSubmixChildDueToInfiniteLoopNotification", "Could not change SoundSubmix child as it would create a loop"));
767           Записывает в Info.ExpireDuration значение 5.0f
768           Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error"))
769           Вызывает FSlateNotificationManager::Get().AddNotification(Info)
772           Записывает в ChildSubmixes значение BackupChildSubmixes
774         Иначе
774           Если (USoundSubmixWithParentBase* SubmixWithParent = CastChecked<USoundSubmixWithParentBase>(ChildSubmixes[ChildIndex]))
777             Вызывает SubmixWithParent->SetParentSubmix(this)
780         Вызывает ChildSubmixes[ChildIndex]->PostEditChangeProperty(PropertyChangedEvent)
782         Выходит из ближайшего цикла или switch — break;
787     Цикл — for (int32 ChildIndex = 0; ChildIndex < BackupChildSubmixes.Num(); ChildIndex++)
789       Если (BackupChildSubmixes[ChildIndex] != nullptr && !ChildSubmixes.Contains(BackupChildSubmixes[ChildIndex]))
791         Вызывает BackupChildSubmixes[ChildIndex]->Modify()
792         Если (USoundSubmixWithParentBase* SubmixWithParent = Cast<USoundSubmixWithParentBase>(BackupChildSubmixes[ChildIndex]))
794           Записывает в SubmixWithParent->ParentSubmix значение nullptr
798         Если (FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager())
800           Если (!IsDynamic(true /* bIncludeAncestors */ ))
802             Вызывает AudioDeviceManager->RegisterSoundSubmix(this)
810 Вызывает BackupChildSubmixes.Reset()
812 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1352833"></a>

## USoundSubmixWithParentBase::SetParentSubmix

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 819 · function

```
void USoundSubmixWithParentBase::SetParentSubmix(USoundSubmixBase * InParentSubmix,bool bModifyAssets)
```

AST · строки 819–842

```
821 Если (ParentSubmix != InParentSubmix)
823   Если (ParentSubmix)
825     Если (bModifyAssets)
827       Вызывает ParentSubmix->Modify()
829     Вызывает ParentSubmix->ChildSubmixes.Remove(this)
832   Если (bModifyAssets)
834     Вызывает Modify()
836   Записывает в ParentSubmix значение InParentSubmix
837   Если (ParentSubmix)
839     Вызывает ParentSubmix->ChildSubmixes.AddUnique(this)
```

<a id="sym-1352834"></a>

## USoundSubmixWithParentBase::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 846 · function

```
void USoundSubmixWithParentBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 846–891

```
848 Если (!GEngine)
850   Завершает вызов без значения
853 Если (PropertyChangedEvent.Property != nullptr)
855   Объявляет — FName ChangedPropName = PropertyChangedEvent.Property->GetFName();
857   Если (ChangedPropName == GET_MEMBER_NAME_CHECKED(USoundSubmixWithParentBase, ParentSubmix))
860     Если (ParentSubmix)
862       Объявляет — bool bIsChildSubmix = false;
863       Цикл — for (int32 i = 0; i < ParentSubmix->ChildSubmixes.Num(); ++i)
865         Объявляет — USoundSubmixBase* ChildSubmix = ParentSubmix->ChildSubmixes[i];
866         Если (ChildSubmix && ChildSubmix == this)
868           Записывает в bIsChildSubmix значение true
869           Выходит из ближайшего цикла или switch — break;
873       Если (!bIsChildSubmix)
875         Вызывает ParentSubmix->Modify()
876         Вызывает ParentSubmix->ChildSubmixes.AddUnique(this)
880     Вызывает Modify()
883     Если (FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager())
885       Вызывает AudioDeviceManager->RegisterSoundSubmix(this)
890 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1352835"></a>

## USoundSubmixWithParentBase::PostDuplicate

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 893 · function

```
void USoundSubmixWithParentBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 893–901

```
895 Если (DuplicateMode == EDuplicateMode::Normal)
897   Вызывает SetParentSubmix(nullptr)
900 Вызывает Super::PostDuplicate(DuplicateMode)
```

<a id="sym-1352836"></a>

## USoundSubmixBase::AddReferencedObjects

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 903 · function

```
void USoundSubmixBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 903–915

```
905 Объявляет — USoundSubmixBase* This = CastChecked<USoundSubmixBase>(InThis);
907 Вызывает Collector.AddReferencedObject(This->SoundSubmixGraph, This)
909 Перебор — for (auto& Backup : This->BackupChildSubmixes)
911   Вызывает Collector.AddReferencedObject(Backup)
914 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1352837"></a>

## USoundfieldSubmix::GetSoundfieldFactoryForSubmix

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 918 · function

```
ISoundfieldFactory * USoundfieldSubmix::GetSoundfieldFactoryForSubmix() const
```

AST · строки 918–927

```
923 Объявляет — FName SoundfieldFormat = GetSubmixFormat();
924 Вызывает check(SoundfieldFormat != ISoundfieldFactory::GetFormatNameForInheritedEncoding())
926 Возвращает ISoundfieldFactory::Get(SoundfieldFormat)
```

<a id="sym-1352838"></a>

## USoundfieldSubmix::GetSoundfieldEncodingSettings

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 929 · function

```
const USoundfieldEncodingSettingsBase * USoundfieldSubmix::GetSoundfieldEncodingSettings() const
```

Возвращает результат GetEncodingSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–932

```
931 Возвращает GetEncodingSettings()
```

<a id="sym-1352839"></a>

## USoundfieldSubmix::GetSoundfieldProcessors

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 934 · function

```
TArray<USoundfieldEffectBase * > USoundfieldSubmix::GetSoundfieldProcessors() const
```

AST · строки 934–937

```
936 Возвращает SoundfieldEffectChain
```

<a id="sym-1352840"></a>

## USoundfieldSubmix::GetSubmixFormat

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 939 · function

```
FName USoundfieldSubmix::GetSubmixFormat() const
```

AST · строки 939–965

```
941 Объявляет — USoundfieldSubmix* ParentSoundfieldSubmix = Cast<USoundfieldSubmix>(ParentSubmix);
943 Если (!ParentSoundfieldSubmix || SoundfieldEncodingFormat != ISoundfieldFactory::GetFormatNameForInheritedEncoding())
945   Если (SoundfieldEncodingFormat == ISoundfieldFactory::GetFormatNameForInheritedEncoding())
947     Возвращает ISoundfieldFactory::GetFormatNameForNoEncoding()
949   Иначе
951     Возвращает SoundfieldEncodingFormat
955 Иначе
955   Если (ParentSoundfieldSubmix)
959     Возвращает ParentSoundfieldSubmix->GetSubmixFormat()
961   Иначе
963     Возвращает ISoundfieldFactory::GetFormatNameForNoEncoding()
```

<a id="sym-1352841"></a>

## USoundfieldSubmix::GetEncodingSettings

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 967 · function

```
const USoundfieldEncodingSettingsBase * USoundfieldSubmix::GetEncodingSettings() const
```

AST · строки 967–993

```
969 Объявляет — FName SubmixFormatName = GetSubmixFormat();
971 Объявляет — USoundfieldSubmix* ParentSoundfieldSubmix = Cast<USoundfieldSubmix>(ParentSubmix);
973 Если (EncodingSettings)
975   Возвращает EncodingSettings
977 Иначе
977   Если (ParentSoundfieldSubmix && SoundfieldEncodingFormat == ISoundfieldFactory::GetFormatNameForInheritedEncoding())
981     Возвращает ParentSoundfieldSubmix->GetEncodingSettings()
983   Иначе
983     Если (ISoundfieldFactory* Factory = ISoundfieldFactory::Get(SubmixFormatName))
986       Возвращает Factory->GetDefaultEncodingSettings()
988     Иначе
991       Возвращает nullptr
```

<a id="sym-1352842"></a>

## USoundfieldSubmix::SanitizeLinks

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 995 · function

```
void USoundfieldSubmix::SanitizeLinks()
```

AST · строки 995–1026

```
997 Объявляет — bool bShouldRefreshGraph = false;
1000 Цикл — for (int32 Index = ChildSubmixes.Num() - 1; Index >= 0; Index--)
1002   Если (!SubmixUtils::AreSubmixFormatsCompatible(ChildSubmixes[Index], this))
1004     Записывает в CastChecked<USoundSubmixWithParentBase>(ChildSubmixes[Index])->ParentSubmix значение nullptr
1005     Вызывает ChildSubmixes[Index]->Modify()
1006     Вызывает ChildSubmixes.RemoveAtSwap(Index)
1007     Записывает в bShouldRefreshGraph значение true
1012 Если (ParentSubmix && !SubmixUtils::AreSubmixFormatsCompatible(this, ParentSubmix))
1014   Вызывает ParentSubmix->ChildSubmixes.RemoveSwap(this)
1015   Вызывает ParentSubmix->Modify()
1016   Записывает в ParentSubmix значение nullptr
1017   Записывает в bShouldRefreshGraph значение true
1020 Если (bShouldRefreshGraph)
1022   Ветка препроцессора — #if WITH_EDITOR
1023     Вызывает SubmixUtils::RefreshEditorForSubmix(this)
```

<a id="sym-1352843"></a>

## USoundfieldSubmix::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1030 · function

```
void USoundfieldSubmix::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1030–1055

```
1033 Объявляет — bool bShouldSanitizeLinks = false;
1035 Если (PropertyChangedEvent.Property != nullptr)
1037   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(USoundfieldSubmix, SoundfieldEncodingFormat))
1039     Записывает в bShouldSanitizeLinks значение true
1041     Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
1042     Если (AudioDeviceManager)
1044       Вызывает AudioDeviceManager->InitSoundSubmixes()
1049 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1051 Если (bShouldSanitizeLinks)
1053   Вызывает SanitizeLinks()
```

<a id="sym-1352844"></a>

## UEndpointSubmix::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1056 · function

```
void UEndpointSubmix::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1056–1075

```
1058 Если (PropertyChangedEvent.Property != nullptr)
1060   Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
1061   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UEndpointSubmix, EndpointType) || PropertyName == GET_MEMBER_NAME_CHECKED(UEndpointSubmix, EndpointSettings) || PropertyName == GET_MEMBER_NAME_CHECKED(UEndpointSubmix, EndpointSettingsClass) )
1067     Если (FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager())
1069       Вызывает AudioDeviceManager->UnregisterSoundSubmix(this)
1070       Вызывает AudioDeviceManager->RegisterSoundSubmix(this)
1074 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1352845"></a>

## UEndpointSubmix::PostLoad

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1079 · function

```
void UEndpointSubmix::PostLoad()
```

AST · строки 1079–1093

```
1082 Объявляет — TArray<FName> EndpointTypeNames = IAudioEndpointFactory::GetAvailableEndpointTypes();
1083 Если (!EndpointTypeNames.Contains(EndpointType))
1085   Объявляет — const FName DefaultEndpoint = IAudioEndpointFactory::GetTypeNameForDefaultEndpoint();
1086   Вызывает UE_LOGF(LogAudio, Warning, "UEndpointSubmix [%ls] has endpoint type [%ls] which is not currently currently enabled. Changing to [%ls]", *GetName(), *EndpointType.ToString(), *DefaultEndpoint.ToString())
1088   Записывает в EndpointType значение DefaultEndpoint
1092 Вызывает Super::PostLoad()
```

<a id="sym-1352846"></a>

## USoundfieldSubmix::PostLoad

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1095 · function

```
void USoundfieldSubmix::PostLoad()
```

AST · строки 1095–1111

```
1100 Объявляет — TArray<FName> FactoryNames = ISoundfieldFactory::GetAvailableSoundfieldFormats();
1101 Если (!FactoryNames.Contains(SoundfieldEncodingFormat))
1103   Объявляет — const FName NoEncoding = ISoundfieldFactory::GetFormatNameForNoEncoding();
1104   Вызывает UE_LOGF(LogAudio, Warning, "SoundfieldSubmix [%ls] has Encoding format [%ls] which is not currently currently enabled. Changing to [%ls]", *GetName(), *SoundfieldEncodingFormat.ToString(), *NoEncoding.ToString())
1106   Записывает в SoundfieldEncodingFormat значение NoEncoding
1107   Вызывает SanitizeLinks()
1110 Вызывает Super::PostLoad()
```

<a id="sym-1352847"></a>

## UEndpointSubmix::GetAudioEndpointForSubmix

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1114 · function

```
IAudioEndpointFactory * UEndpointSubmix::GetAudioEndpointForSubmix() const
```

Возвращает результат IAudioEndpointFactory::Get с аргументами EndpointType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1114–1117

```
1116 Возвращает IAudioEndpointFactory::Get(EndpointType)
```

<a id="sym-1352848"></a>

## UEndpointSubmix::GetEndpointSettings

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1119 · function

```
const UAudioEndpointSettingsBase * UEndpointSubmix::GetEndpointSettings() const
```

AST · строки 1119–1122

```
1121 Возвращает EndpointSettings
```

<a id="sym-1352849"></a>

## USoundfieldEndpointSubmix::GetSoundfieldEndpointForSubmix

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1124 · function

```
ISoundfieldEndpointFactory * USoundfieldEndpointSubmix::GetSoundfieldEndpointForSubmix() const
```

Возвращает результат ISoundfieldEndpointFactory::Get с аргументами SoundfieldEndpointType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1124–1127

```
1126 Возвращает ISoundfieldEndpointFactory::Get(SoundfieldEndpointType)
```

<a id="sym-1352850"></a>

## USoundfieldEndpointSubmix::GetEndpointSettings

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1129 · function

```
const USoundfieldEndpointSettingsBase * USoundfieldEndpointSubmix::GetEndpointSettings() const
```

AST · строки 1129–1132

```
1131 Возвращает EndpointSettings
```

<a id="sym-1352851"></a>

## USoundfieldEndpointSubmix::GetEncodingSettings

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1134 · function

```
const USoundfieldEncodingSettingsBase * USoundfieldEndpointSubmix::GetEncodingSettings() const
```

AST · строки 1134–1137

```
1136 Возвращает EncodingSettings
```

<a id="sym-1352852"></a>

## USoundfieldEndpointSubmix::GetSoundfieldProcessors

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1139 · function

```
TArray<USoundfieldEffectBase * > USoundfieldEndpointSubmix::GetSoundfieldProcessors() const
```

AST · строки 1139–1142

```
1141 Возвращает SoundfieldEffectChain
```

<a id="sym-1352853"></a>

## USoundSubmix::GetSpectrumAnalyzerSettings

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1145 · function

```
FSoundSpectrumAnalyzerSettings USoundSubmix::GetSpectrumAnalyzerSettings(EFFTSize FFTSize,EFFTPeakInterpolationMethod InterpolationMethod,EFFTWindowType WindowType,float HopSize,EAudioSpectrumType SpectrumType)
```

AST · строки 1145–1159

```
1147 Объявляет — FSoundSpectrumAnalyzerSettings OutSettings;
1149 Записывает в OutSettings.FFTSize значение FFTSize
1150 Записывает в OutSettings.WindowType значение WindowType
1151 Записывает в OutSettings.InterpolationMethod значение InterpolationMethod
1152 Записывает в OutSettings.SpectrumType значение SpectrumType
1154 Объявляет — const float MinHopSize = 0.001f;
1155 Объявляет — const float MaxHopSize = 10.0f;
1156 Записывает в OutSettings.HopSize значение FMath::Clamp(HopSize, MinHopSize, MaxHopSize)
1158 Возвращает OutSettings
```

<a id="sym-1352854"></a>

## USoundSubmix::GetSpectrumAnalysisDelegateSettings

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1161 · function

```
FSoundSpectrumAnalyzerDelegateSettings USoundSubmix::GetSpectrumAnalysisDelegateSettings(const TArray<FSoundSubmixSpectralAnalysisBandSettings> & InBandSettings,float UpdateRate,float DecibelNoiseFloor,bool bDoNormalize,bool bDoAutoRange,float AutoRangeAttackTime,float AutoRangeReleaseTime)
```

AST · строки 1161–1174

```
1163 Объявляет — FSoundSpectrumAnalyzerDelegateSettings DelegateSettings;
1165 Записывает в DelegateSettings.BandSettings значение InBandSettings
1166 Записывает в DelegateSettings.UpdateRate значение UpdateRate
1167 Записывает в DelegateSettings.DecibelNoiseFloor значение DecibelNoiseFloor
1168 Записывает в DelegateSettings.bDoNormalize значение bDoNormalize
1169 Записывает в DelegateSettings.bDoAutoRange значение bDoAutoRange
1170 Записывает в DelegateSettings.AutoRangeAttackTime значение AutoRangeAttackTime
1171 Записывает в DelegateSettings.AutoRangeReleaseTime значение AutoRangeReleaseTime
1173 Возвращает DelegateSettings
```

<a id="sym-1352855"></a>

## USoundfieldEndpointSubmix::SanitizeLinks

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1176 · function

```
void USoundfieldEndpointSubmix::SanitizeLinks()
```

AST · строки 1176–1199

```
1178 Объявляет — bool bShouldRefreshEditor = false;
1181 Цикл — for (int32 Index = ChildSubmixes.Num() - 1; Index >= 0; Index--)
1183   Если (!SubmixUtils::AreSubmixFormatsCompatible(ChildSubmixes[Index], this))
1185     Записывает в CastChecked<USoundSubmixWithParentBase>(ChildSubmixes[Index])->ParentSubmix значение nullptr
1186     Вызывает ChildSubmixes[Index]->Modify()
1187     Вызывает ChildSubmixes.RemoveAtSwap(Index)
1189     Записывает в bShouldRefreshEditor значение true
1193 Если (bShouldRefreshEditor)
1195   Ветка препроцессора — #if WITH_EDITOR
1196     Вызывает SubmixUtils::RefreshEditorForSubmix(this)
```

<a id="sym-1352856"></a>

## USoundfieldEndpointSubmix::PostLoad

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1202 · function

```
void USoundfieldEndpointSubmix::PostLoad()
```

AST · строки 1202–1216

```
1205 Объявляет — TArray<FName> SoundfieldEndpointTypeNames = ISoundfieldEndpointFactory::GetAllSoundfieldEndpointTypes();
1206 Если (!SoundfieldEndpointTypeNames.Contains(SoundfieldEndpointType))
1208   Объявляет — const FName DefaultEndpoint = ISoundfieldEndpointFactory::DefaultSoundfieldEndpointName();
1209   Вызывает UE_LOGF(LogAudio, Warning, "USoundfieldEndpointSubmix [%ls] has endpoint type [%ls] which is not currently currently enabled. Changing to [%ls]", *GetName(), *SoundfieldEndpointType.ToString(), *DefaultEndpoint.ToString())
1211   Записывает в SoundfieldEndpointType значение DefaultEndpoint
1212   Вызывает SanitizeLinks()
1215 Вызывает Super::PostLoad()
```

<a id="sym-1352857"></a>

## USoundfieldEndpointSubmix::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1221 · function

```
void USoundfieldEndpointSubmix::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1221–1242

```
1223 Если (PropertyChangedEvent.Property != nullptr)
1225   Объявляет — static const FName NAME_SoundfieldFormat("SoundfieldEndpointType");
1227   Если (PropertyChangedEvent.Property->GetFName() == NAME_SoundfieldFormat)
1230     Если (FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager())
1232       Вызывает AudioDeviceManager->UnregisterSoundSubmix(this)
1233       Вызывает AudioDeviceManager->RegisterSoundSubmix(this)
1237     Вызывает SanitizeLinks()
1241 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1352858"></a>

## SubmixUtils::AreSubmixFormatsCompatible

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1246 · function

```
bool SubmixUtils::AreSubmixFormatsCompatible(const USoundSubmixBase * ChildSubmix,const USoundSubmixBase * ParentSubmix)
```

AST · строки 1246–1324

```
1248 Если (!ChildSubmix || !ParentSubmix)
1250   Возвращает false
1253 Объявляет — const USoundfieldSubmix* ChildSoundfieldSubmix = Cast<const USoundfieldSubmix>(ChildSubmix);
1257 Объявляет — const USoundfieldSubmix* ParentSoundfieldSubmix = Cast<const USoundfieldSubmix>(ParentSubmix);
1259 Если (ChildSoundfieldSubmix && ParentSoundfieldSubmix)
1261   Объявляет — ISoundfieldFactory* ChildSoundfieldFactory = ChildSoundfieldSubmix->GetSoundfieldFactoryForSubmix();
1262   Объявляет — ISoundfieldFactory* ParentSoundfieldFactory = ParentSoundfieldSubmix->GetSoundfieldFactoryForSubmix();
1264   Если (ChildSoundfieldFactory && ParentSoundfieldFactory)
1266     Объявляет — bool bCanTranscode = false;
1269     Если (const USoundfieldEncodingSettingsBase* ParentEncodingSettings = ParentSoundfieldSubmix->GetSoundfieldEncodingSettings())
1271       Обновляет bCanTranscode операцией |= с ChildSoundfieldFactory->CanTranscodeToSoundfieldFormat(ParentSoundfieldFactory->GetSoundfieldFormatName(), *ParentEncodingSettings->GetProxy())
1274     Если (const USoundfieldEncodingSettingsBase* ChildEncodingSettings = ChildSoundfieldSubmix->GetSoundfieldEncodingSettings())
1276       Обновляет bCanTranscode операцией |= с ParentSoundfieldFactory->CanTranscodeFromSoundfieldFormat(ChildSoundfieldFactory->GetSoundfieldFormatName(), *ChildEncodingSettings->GetProxy())
1279     Возвращает bCanTranscode
1281   Иначе
1283     Возвращает true
1290 Объявляет — const USoundfieldEndpointSubmix* ParentSoundfieldEndpointSubmix = Cast<const USoundfieldEndpointSubmix>(ParentSubmix);
1292 Если (ChildSoundfieldSubmix && ParentSoundfieldEndpointSubmix)
1294   Объявляет — ISoundfieldFactory* ChildSoundfieldFactory = ChildSoundfieldSubmix->GetSoundfieldFactoryForSubmix();
1295   Объявляет — ISoundfieldFactory* ParentSoundfieldFactory = ParentSoundfieldEndpointSubmix->GetSoundfieldEndpointForSubmix();
1297   Если (ChildSoundfieldFactory && ParentSoundfieldFactory)
1299     Объявляет — bool bCanTranscode = false;
1302     Если (const USoundfieldEncodingSettingsBase* ParentEndpointSettings = ParentSoundfieldEndpointSubmix->GetEncodingSettings())
1304       Обновляет bCanTranscode операцией |= с ChildSoundfieldFactory->CanTranscodeToSoundfieldFormat(ParentSoundfieldFactory->GetSoundfieldFormatName(), *ParentEndpointSettings->GetProxy())
1308     Если (const USoundfieldEncodingSettingsBase* ChildEncodingSettings = ChildSoundfieldSubmix->GetSoundfieldEncodingSettings())
1310       Обновляет bCanTranscode операцией |= с ParentSoundfieldFactory->CanTranscodeFromSoundfieldFormat(ChildSoundfieldFactory->GetSoundfieldFormatName(), *ChildEncodingSettings->GetProxy())
1313     Возвращает bCanTranscode
1315   Иначе
1317     Возвращает true
1323 Возвращает true
```

<a id="sym-1352859"></a>

## SubmixUtils::FindInGraph

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1326 · function

```
bool SubmixUtils::FindInGraph(const USoundSubmixBase * InEntryPoint,const USoundSubmixBase * InToMatch,const bool bStartFromRoot,FAudioDeviceHandle InDevice)
```

AST · строки 1326–1364

```
1332 Объявляет — TSet<const USoundSubmixBase*> Visited;
1333 Объявляет — TArray<const USoundSubmixBase*> Stack;
1336 Объявляет — const USoundSubmixBase* StartingPoint = InEntryPoint;
1337 Если (bStartFromRoot)
1339   Записывает в StartingPoint значение FindRoot(InEntryPoint, InDevice)
1342 Вызывает Stack.Push(StartingPoint)
1343 Цикл с условием — while (Stack.Num() > 0)
1345   Если (const USoundSubmixBase* Vertex = Stack.Pop())
1347     Если (Vertex == InToMatch)
1349       Возвращает true
1351     Иначе
1351       Если (!Visited.Contains(Vertex))
1354         Вызывает Stack.Append(Vertex->ChildSubmixes)
1355         Если (const FDynamicChildSubmix* Dynamics = Vertex->DynamicChildSubmixes.Find(InDevice.GetDeviceID()))
1357           Вызывает Stack.Append(Dynamics->ChildSubmixes)
1362 Возвращает false
```

<a id="sym-1352860"></a>

## SubmixUtils::ForEachStaticChildRecursive

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1366 · function

```
void SubmixUtils::ForEachStaticChildRecursive(USoundSubmixBase * StartingPoint,const TFunction<void (USoundSubmixBase *)> & Op)
```

AST · строки 1366–1373

```
1368 Вызывает Op(StartingPoint)
1369 Перебор — for (TObjectPtr<USoundSubmixBase> i : StartingPoint->ChildSubmixes)
1371   Вызывает ForEachStaticChildRecursive(i,Op)
```

<a id="sym-1352861"></a>

## SubmixUtils::FindRoot

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1375 · function

```
const USoundSubmixBase * SubmixUtils::FindRoot(const USoundSubmixBase * InStartingPoint,FAudioDeviceHandle InDevice)
```

AST · строки 1375–1395

```
1377 Объявляет — const USoundSubmixBase* HighestPoint = InStartingPoint;
1378 Цикл с условием — while (HighestPoint)
1380   Объявляет — const USoundSubmixWithParentBase* WithParent = Cast<const USoundSubmixWithParentBase>(HighestPoint);
1381   Если (!WithParent)
1383     Выходит из ближайшего цикла или switch — break;
1386   Объявляет — const USoundSubmixBase* Parent = WithParent->GetParent(InDevice.GetDeviceID());
1387   Если (!Parent)
1389     Выходит из ближайшего цикла или switch — break;
1392   Записывает в HighestPoint значение Parent
1394 Возвращает HighestPoint
```

<a id="sym-1352862"></a>

## SubmixUtils::RefreshEditorForSubmix

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1399 · function

```
void SubmixUtils::RefreshEditorForSubmix(const USoundSubmixBase * InSubmix)
```

AST · строки 1399–1424

```
1401 Если (!GEditor || !InSubmix)
1403   Завершает вызов без значения
1406 Объявляет — TWeakObjectPtr<USoundSubmixBase> WeakSubmix = TWeakObjectPtr<USoundSubmixBase>(const_cast<USoundSubmixBase*>(InSubmix));
1410 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakSubmix] { if (WeakSubmix.IsValid()) { UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>(); TArray<IAssetEditorInstance*> SubmixEditors = EditorSubsystem->FindEditorsForAsset(WeakSubmix.Get()); for (IAssetEditorInstance* Editor : SubmixEditors) { Editor->CloseWindow(EAssetEditorCloseReason::EditorRefreshRequested); } EditorSubsystem->OpenEditorForAsset(WeakSubmix.Get()); } })
```

<a id="sym-1352863"></a>

## SubmixUtils::RefreshEditorForSubmix::__anon026648f90a02

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1411 · function

```
SubmixUtils::RefreshEditorForSubmix::__anon026648f90a02
```

Лямбда AST · строки 1411–1423

```
1410 Захват лямбды — [WeakSubmix]
1412 Если (WeakSubmix.IsValid())
1414   Объявляет — UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1415   Объявляет — TArray<IAssetEditorInstance*> SubmixEditors = EditorSubsystem->FindEditorsForAsset(WeakSubmix.Get());
1416   Перебор — for (IAssetEditorInstance* Editor : SubmixEditors)
1418     Вызывает Editor->CloseWindow(EAssetEditorCloseReason::EditorRefreshRequested)
1421   Вызывает EditorSubsystem->OpenEditorForAsset(WeakSubmix.Get())
```

<a id="sym-1352864"></a>

## USoundSubmix::InitDeprecatedDefaults

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1441 · function

```
void USoundSubmix::InitDeprecatedDefaults()
```

AST · строки 1441–1449

```
1443 Объявляет — using namespace SoundSubmixMigration;
1446 Записывает в OutputVolume_DEPRECATED значение OldDefault_OutputVolume
1447 Записывает в DryLevel_DEPRECATED значение OldDefault_DryLevel
1448 Записывает в WetLevel_DEPRECATED значение OldDefault_WetLevel
```

<a id="sym-1352865"></a>

## USoundSubmix::HandleVersionMigration

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1451 · function

```
void USoundSubmix::HandleVersionMigration(const int32 Version)
```

AST с фрагментами · строки 1451–1512

```
1453 Если (Version < FSoundSubmixCustomVersion::MigrateModulatedSendProperties)
1455   Объявляет — using namespace SoundSubmixPrivate;
1456   Объявляет — using namespace SoundSubmixMigration;
1458   Объявляет — auto ConvertToModulatedDb = [this](const float InValue, const float InDefault, const float InDefaultModulationValue, FSoundModulationDestinationSettings& OutModulator, const TCHAR* InParamName) { // IF after load this old property has non-default value. // AND the newer form is still at a default value. // THEN we can safely convert the value over. if (!FMath::IsNearlyEqual(InValue, InDefault) && FMath::IsNearlyEqual(OutModulator.Value, InDefaultModulationValue)) { // use -96dB as a noise floor when fixing up linear volume settings static constexpr float LinearNeg96dB = 0.0000158489319f; if (InValue <= LinearNeg96dB) { OutModulator.Value = -96.f; } else { OutModulator.Value = Audio::ConvertToDecibels(InValue); } UE_LOGF(LogAudio, Display, "SoundSubmix::HandleVersionMigration, ConvertToModulatedDb, Asset = %ls, %ls = %2.2f dB from %2.2f", *GetName(), InParamName, OutModulator.Value, InValue); } };
1484   Вызывает ConvertToModulatedDb(OutputVolume_DEPRECATED, OldDefault_OutputVolume, Default_OutputVolumeModulation, OutputVolumeModulation, TEXT("OutputVoluime"))
1485   Вызывает ConvertToModulatedDb(WetLevel_DEPRECATED, OldDefault_WetLevel, Default_WetLevelModulation, WetLevelModulation, TEXT("WetLevel"))
1486   Вызывает ConvertToModulatedDb(DryLevel_DEPRECATED, OldDefault_DryLevel, Default_DryLevelModulation, DryLevelModulation, TEXT("DryLevel"))
1490 Если (Version < FSoundSubmixCustomVersion::ConvertLinearModulatorsToDb)
1492   Объявляет — auto ConvertToDb = [this](FSoundModulationDestinationSettings& OutValue, const TCHAR* InName) { // Assume anything > 0.f is in a linear scale and convert, otherwise ignore it. if (OutValue.Value > 0.0f) { const float dbValue = Audio::ConvertToDecibels(OutValue.Value); UE_LOGF(LogAudio, Display, "SoundSubmix::HandleVersionMigration, ConvertToDb, Asset = %ls, %ls = %2.2f dB from %2.2f", *GetName(), InName, dbValue, OutValue.Value) OutValue.Value = dbValue; } };
1504   Вызывает ConvertToDb(OutputVolumeModulation, TEXT("OutputVolume"))
1505   Вызывает ConvertToDb(WetLevelModulation, TEXT("WetLevel"))
1506   Вызывает ConvertToDb(DryLevelModulation, TEXT("DryLevel"))
1508   Вызывает OutputVolumeModulation.VersionModulators()
1509   Вызывает WetLevelModulation.VersionModulators()
1510   Вызывает DryLevelModulation.VersionModulators()
```

<a id="sym-1352866"></a>

## USoundSubmix::HandleVersionMigration::__anon026648f90b02

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1459 · function

```
USoundSubmix::HandleVersionMigration::__anon026648f90b02(const float InValue, const float InDefault, const float InDefaultModulationValue, FSoundModulationDestinationSettings& OutModulator, const TCHAR* InParamName)
```

Лямбда AST · строки 1459–1481

```
1458 Захват лямбды — [this]
1464 Если (!FMath::IsNearlyEqual(InValue, InDefault) && FMath::IsNearlyEqual(OutModulator.Value, InDefaultModulationValue))
1468   Объявляет — static constexpr float LinearNeg96dB = 0.0000158489319f;
1470   Если (InValue <= LinearNeg96dB)
1472     Записывает в OutModulator.Value значение -96.f
1474   Иначе
1476     Записывает в OutModulator.Value значение Audio::ConvertToDecibels(InValue)
1479   Вызывает UE_LOGF(LogAudio, Display, "SoundSubmix::HandleVersionMigration, ConvertToModulatedDb, Asset = %ls, %ls = %2.2f dB from %2.2f", *GetName(), InParamName, OutModulator.Value, InValue)
```

<a id="sym-1352867"></a>

## USoundSubmix::HandleVersionMigration::__anon026648f90c02

Source/Runtime/Engine/Private/SoundSubmix.cpp, строка 1493 · function

```
USoundSubmix::HandleVersionMigration::__anon026648f90c02(FSoundModulationDestinationSettings& OutValue, const TCHAR* InName)
```

Лямбда AST с фрагментами · строки 1493–1501

```
1492 Захват лямбды — [this]
1495 Если (OutValue.Value > 0.0f)
1497   Объявляет — const float dbValue = Audio::ConvertToDecibels(OutValue.Value);
1498   Записывает в UE_LOGF(LogAudio, Display, "SoundSubmix::HandleVersionMigration, ConvertToDb, Asset = %ls, %ls = %2.2f dB from %2.2f", *GetName(), InName, dbValue, OutValue.Value) OutValue.Value значение dbValue
```

<a id="sym-1352868"></a>

## FSoundSubmixCustomVersion::FSoundSubmixCustomVersion

Source/Runtime/Engine/Private/SoundSubmixCustomVersion.h, строка 32 · function

```
FSoundSubmixCustomVersion::FSoundSubmixCustomVersion()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1352869"></a>

## FSoundSubmixSendInfoBase::FSoundSubmixSendInfoBase

Source/Runtime/Engine/Private/SoundSubmixSend.cpp, строка 6 · function

```
FSoundSubmixSendInfoBase::FSoundSubmixSendInfoBase()
```

AST · строки 6–20

```
7 Инициализирует — : SendLevelControlMethod(ESendLevelControlMethod::Manual) , SoundSubmix(nullptr) , SendLevel(1.0f) , DisableManualSendClamp(false) , MinSendLevel(0.0f) , MaxSendLevel(1.0f) , MinSendDistance(100.0f) , MaxSendDistance(1000.0f) , bEnableLPFCutoff(0) , LPFCutoff(20000.0f) , bEnableHPFCutoff(0) , HPFCutoff(20.0f)
19 Пустое тело функции.
```

<a id="sym-1352870"></a>

## FSoundSubmixSendInfoBase::PostSerialize

Source/Runtime/Engine/Private/SoundSubmixSend.cpp, строка 22 · function

```
void FSoundSubmixSendInfoBase::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 22–46

```
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Если (Ar.IsLoading())
27     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (LPFCutoffFrequency_DEPRECATED.IsSet() && !bEnableLPFCutoff)
31     Записывает в bEnableLPFCutoff значение 1
32     Записывает в LPFCutoff значение LPFCutoffFrequency_DEPRECATED.GetValue()
34     Вызывает LPFCutoffFrequency_DEPRECATED.Reset()
36     Если (HPFCutoffFrequency_DEPRECATED.IsSet() && !bEnableHPFCutoff)
38       Записывает в bEnableHPFCutoff значение 1
39       Записывает в HPFCutoff значение HPFCutoffFrequency_DEPRECATED.GetValue()
41     Вызывает HPFCutoffFrequency_DEPRECATED.Reset()
43     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352871"></a>

## FSoundWaveCuePoint::StaticStruct

Source/Runtime/Engine/Private/SoundWave.cpp, строка 134 · prototype

```
FSoundWaveCuePoint::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1352872"></a>

## SoundWave_Private::GetDefaultLoadingBehaviorCVarName

Source/Runtime/Engine/Private/SoundWave.cpp, строка 141 · function

```
const TCHAR * SoundWave_Private::GetDefaultLoadingBehaviorCVarName()
```

AST · строки 141–144

```
143 Возвращает SoundWaveDefaultLoadingBehaviorCVarName
```

<a id="sym-1352873"></a>

## SoundWave_Private::GetDefaultLoadingBehaviorCVar

Source/Runtime/Engine/Private/SoundWave.cpp, строка 146 · function

```
ESoundWaveLoadingBehavior SoundWave_Private::GetDefaultLoadingBehaviorCVar()
```

AST · строки 146–163

```
149 Вызывает ensureMsgf(SoundWaveDefaultLoadingBehaviorCVar >= static_cast<int32>(ESoundWaveLoadingBehavior::RetainOnLoad) && SoundWaveDefaultLoadingBehaviorCVar <= static_cast<int32>(ESoundWaveLoadingBehavior::LoadOnDemand), TEXT("Invalid default loading behavior CVar value=%d:%s. Use value 1 (retain on load), 2 (prime on load) or 3 (load on demand)."), SoundWaveDefaultLoadingBehaviorCVar, EnumToString(static_cast<ESoundWaveLoadingBehavior>(SoundWaveDefaultLoadingBehaviorCVar)))
155 Объявляет — const ESoundWaveLoadingBehavior DefaultLoadingBehavior = static_cast<ESoundWaveLoadingBehavior>( FMath::Clamp<int32>( SoundWaveDefaultLoadingBehaviorCVar, static_cast<int32>(ESoundWaveLoadingBehavior::RetainOnLoad), static_cast<int32>(ESoundWaveLoadingBehavior::LoadOnDemand) ));
162 Возвращает DefaultLoadingBehavior
```

<a id="sym-1352874"></a>

## DumpBakedAnalysisData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 168 · function

```
void DumpBakedAnalysisData(const TArray<FString> & Args)
```

AST · строки 168–191

```
170 Если (IsInGameThread())
172   Если (Args.Num() == 1)
174     Объявляет — const FString& SoundWaveToDump = Args[0];
175     Цикл — for (TObjectIterator<USoundWave> It; It; ++It)
177       Если (It->IsTemplate(RF_ClassDefaultObject))
179         Переходит к следующей итерации — continue;
182       Если (SoundWaveToDump.Equals(It->GetName()))
184         Ветка препроцессора — #if WITH_EDITOR
185           Вызывает It->LogBakedData()
```

<a id="sym-1352875"></a>

## SoundWaveCookStats::__anon569f31b40102

Source/Runtime/Engine/Private/SoundWave.cpp, строка 205 · function

```
SoundWaveCookStats::__anon569f31b40102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — []
206 Вызывает UsageStats.LogStats(AddStat, TEXT("SoundWave.Usage"), TEXT(""))
```

<a id="sym-1352876"></a>

## FSoundWaveData::FSoundWaveData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 211 · function

```
FSoundWaveData::FSoundWaveData(const USoundWave & InWave)
```

AST · строки 211–225

```
212 Инициализирует — : bIsLooping(0) , bIsTemplate(0) , bIsStreaming(0) , bIsSeekable(0) , bShouldUseStreamCaching(0) , bLoadingBehaviorOverridden(0) , bHasError(0) , bHasSubtitleAssetUserData(0) #if WITH_EDITOR , bLoadedFromCookedData(0)
224 Вызывает InitializeDataFromSoundWave(InWave)
```

<a id="sym-1352877"></a>

## FSoundWaveData::~FSoundWaveData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 227 · function

```
FSoundWaveData::~FSoundWaveData()
```

AST · строки 227–231

```
229 Вызывает ZerothChunkData.Empty()
230 Вызывает ResourceData.Empty()
```

<a id="sym-1352878"></a>

## FSoundWaveData::CacheRuntimeFormatDependentState

Source/Runtime/Engine/Private/SoundWave.cpp, строка 233 · function

```
void FSoundWaveData::CacheRuntimeFormatDependentState(const FName InFormatName)
```

AST · строки 233–251

```
236 Если (!InFormatName.IsNone())
239   Записывает в RuntimeFormat значение InFormatName
244   Объявляет — const IAudioInfoFactory* Factory = IAudioInfoFactoryRegistry::Get().Find(InFormatName);
245   Вызывает ensureMsgf(Factory || IsRunningCommandlet() || IsRunningDedicatedServer() || !FApp::CanEverRenderAudio(), TEXT("Decoder for AudioFormat '%s' not found"), *InFormatName.ToString())
246   Если (Factory)
248     Записывает в bIsSeekable значение Factory->IsSeekingSupported(bIsStreaming)
```

<a id="sym-1352879"></a>

## FSoundWaveData::InitializeDataFromSoundWave

Source/Runtime/Engine/Private/SoundWave.cpp, строка 253 · function

```
void FSoundWaveData::InitializeDataFromSoundWave(const USoundWave & InWave)
```

AST · строки 253–296

```
255 Вызывает LLM_SCOPE(ELLMTag::AudioSoundWaves)
257 Записывает в NameCached значение InWave.GetFName()
260 Если (UPackage* Package = InWave.GetPackage())
262   Записывает в PackageNameCached значение Package->GetFName()
265 Записывает в SoundWaveKeyCached значение FObjectKey(&InWave)
266 Записывает в SampleRate значение InWave.GetSampleRateForCurrentPlatform()
267 Записывает в Duration значение InWave.Duration
268 Записывает в NumChannels значение InWave.NumChannels
270 Записывает в NumFrames значение (int32)(Duration * (float)SampleRate)
271 Записывает в WaveGuid значение InWave.CompressedDataGuid
274 Записывает в bIsStreaming значение InWave.IsStreaming()
275 Записывает в bIsLooping значение InWave.IsLooping()
276 Записывает в bIsTemplate значение InWave.IsTemplate()
277 Записывает в bIsSeekable значение false
278 Записывает в SoundAssetCompressionType значение InWave.GetSoundAssetCompressionType()
279 Записывает в bShouldUseStreamCaching значение InWave.ShouldUseStreamCaching()
280 Записывает в bHasSubtitleAssetUserData значение const_cast<USoundWave&>(InWave).HasAssetUserDataOfClass(USubtitleAssetUserData::StaticClass())
283 Объявляет — const FName FoundFormat = FindRuntimeFormat(InWave);
284 Вызывает CacheRuntimeFormatDependentState(FoundFormat)
286 Ветка препроцессора — #if WITH_EDITOR
287   Записывает в bLoadedFromCookedData значение InWave.IsLoadedFromCookedData()
288   Записывает в CurrentChunkRevision значение InWave.CurrentChunkRevision
294   Вызывает SetAllCuePoints(InWave.GetCuePointsScaledForSampleRate(SampleRate))
```

<a id="sym-1352880"></a>

## FSoundWaveData::OverrideRuntimeFormat

Source/Runtime/Engine/Private/SoundWave.cpp, строка 298 · function

```
void FSoundWaveData::OverrideRuntimeFormat(const FName & InRuntimeFormat)
```

Передаёт управление CacheRuntimeFormatDependentState с аргументами InRuntimeFormat. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает CacheRuntimeFormatDependentState(InRuntimeFormat)
```

<a id="sym-1352881"></a>

## GetBaseFormatFromSuffixedFormat

Source/Runtime/Engine/Private/SoundWave.cpp, строка 303 · function

```
FName GetBaseFormatFromSuffixedFormat(const FName & InFormat)
```

AST · строки 303–323

```
311 Объявляет — TStringBuilder<FName::StringBufferSize> Name;
312 Операция — Name << InFormat
314 Объявляет — const TCHAR* DelimAt = FCString::Strchr(Name.ToString(), TEXT('_'));
315 Если (DelimAt)
317   Объявляет — TStringView BaseFormat(Name.ToString(), DelimAt - Name.ToString());
320   Возвращает FName(BaseFormat)
322 Возвращает InFormat
```

<a id="sym-1352882"></a>

## FSoundWaveData::FindRuntimeFormat

Source/Runtime/Engine/Private/SoundWave.cpp, строка 325 · function

```
FName FSoundWaveData::FindRuntimeFormat(const USoundWave & InWave) const
```

AST · строки 325–367

```
327 Ветка препроцессора — #if WITH_EDITOR
329   Если (!InWave.IsLoadedFromCookedData())
331     Если (ITargetPlatformManagerModule* TPM = GetTargetPlatformManager())
333       Если (ITargetPlatform* RunningTarget = TPM->GetRunningTargetPlatform())
335         Возвращает RunningTarget->GetWaveFormat(&InWave)
342 Если (InWave.IsTemplate() || !FApp::CanEverRenderAudio())
344   Возвращает {}
348 Если (LoadingBehavior == ESoundWaveLoadingBehavior::ForceInline)
350   Объявляет — TArray<FName> ContainedFormats;
351   Вызывает CompressedFormatData.GetContainedFormats(ContainedFormats)
354   Если (ensureMsgf(ContainedFormats.Num() == 1, TEXT("ContainedFormats::Num()=%d"), ContainedFormats.Num()))
356     Возвращает GetBaseFormatFromSuffixedFormat(ContainedFormats[0])
360   Возвращает {}
363 Иначе
365   Возвращает RunningPlatformData.GetAudioFormat()
```

<a id="sym-1352883"></a>

## FSoundWaveData::GetNumChunks

Source/Runtime/Engine/Private/SoundWave.cpp, строка 369 · function

```
uint32 FSoundWaveData::GetNumChunks() const
```

AST · строки 369–376

```
372 Вызывает ensureMsgf(LoadingBehavior != ESoundWaveLoadingBehavior::ForceInline, TEXT("Calling GetNumChunks without RunningPlatformData is not allowed! SoundWave: %s - %s") , *GetFName().ToString(), EnumToString(LoadingBehavior))
375 Возвращает RunningPlatformData.GetNumChunks()
```

<a id="sym-1352884"></a>

## FSoundWaveData::DiscardZerothChunkData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 378 · function

```
void FSoundWaveData::DiscardZerothChunkData()
```

AST · строки 378–386

```
380 Ветка препроцессора — #if WITH_EDITORONLY_DATA
382   Вызывает RunningPlatformData.FinishCache()
385 Вызывает ZerothChunkData.Empty()
```

<a id="sym-1352885"></a>

## FSoundWaveData::SetAllCuePoints

Source/Runtime/Engine/Private/SoundWave.cpp, строка 388 · function

```
void FSoundWaveData::SetAllCuePoints(const TArray<FSoundWaveCuePoint> & InCuePoints)
```

AST · строки 388–404

```
390 Вызывает CuePoints.Reset()
391 Вызывает LoopRegions.Reset()
393 Перебор — for (const FSoundWaveCuePoint& CuePoint : InCuePoints)
395   Если (!CuePoint.IsLoopRegion())
397     Вызывает CuePoints.Add(CuePoint)
399   Иначе
401     Вызывает LoopRegions.Add(CuePoint)
```

<a id="sym-1352886"></a>

## FSoundWaveData::GetSizeOfChunk

Source/Runtime/Engine/Private/SoundWave.cpp, строка 406 · function

```
uint32 FSoundWaveData::GetSizeOfChunk(uint32 ChunkIndex) const
```

AST · строки 406–418

```
408 Вызывает check(ChunkIndex < GetNumChunks())
411 Вызывает ensureMsgf(RunningPlatformData.GetNumChunks() , TEXT("Calling GetNumChunks() without RunningPlatformData is not allowed! SoundWave: %s - %s") , *GetFName().ToString() , EnumToString(LoadingBehavior))
416 Вызывает check((ChunkIndex < (uint32)GetNumChunks()))
417 Возвращает RunningPlatformData.GetChunks()[ChunkIndex].AudioDataSize
```

<a id="sym-1352887"></a>

## FSoundWaveData::ReleaseCompressedAudio

Source/Runtime/Engine/Private/SoundWave.cpp, строка 421 · function

```
void FSoundWaveData::ReleaseCompressedAudio() const
```

AST · строки 421–426

```
423 Вызывает LLM_SCOPE(ELLMTag::AudioSoundWaves)
425 Записывает в FirstChunk значение FAudioChunkHandle()
```

<a id="sym-1352888"></a>

## FSoundWaveData::GetCuePointsAndLoopRegions

Source/Runtime/Engine/Private/SoundWave.cpp, строка 428 · function

```
const TArray<FSoundWaveCuePoint> FSoundWaveData::GetCuePointsAndLoopRegions() const
```

AST · строки 428–441

```
430 Объявляет — TArray<FSoundWaveCuePoint> CuePointsAndLoopRegions;
431 Вызывает CuePointsAndLoopRegions.Reserve(GetLoopRegions().Num() + GetCuePoints().Num())
437 Вызывает CuePointsAndLoopRegions.Append(GetLoopRegions())
438 Вызывает CuePointsAndLoopRegions.Append(GetCuePoints())
440 Возвращает CuePointsAndLoopRegions
```

<a id="sym-1352889"></a>

## FSoundWaveData::GetZerothChunk

Source/Runtime/Engine/Private/SoundWave.cpp, строка 443 · function

```
TArrayView<const uint8> FSoundWaveData::GetZerothChunk(bool bForImmediatePlayback) const
```

AST · строки 443–470

```
445 Если (GIsEditor)
447   Вызывает LoadZerothChunk()
450 Если (IsZerothChunkDataLoaded())
452   Если (ShouldUseStreamCaching())
454     Если (GetNumChunks() > 1)
457       Вызывает IStreamingManager::Get().GetAudioStreamingManager().RequestChunk(this->AsShared(), 1, [](EAudioChunkLoadResult InResult) {}, ENamedThreads::AnyThread, bForImmediatePlayback)
460     Возвращает GetZerothChunkDataView()
462   Иначе
464     Объявляет — FAudioChunkHandle ChunkHandle = IStreamingManager::Get().GetAudioStreamingManager().GetLoadedChunk(this->AsShared(), 0);
465     Возвращает TArrayView<const uint8>(ChunkHandle.GetData(), ChunkHandle.Num())
469 Возвращает {}
```

<a id="sym-1352890"></a>

## FSoundWaveData::GetZerothChunk::__anon569f31b40202

Source/Runtime/Engine/Private/SoundWave.cpp, строка 457 · function

```
FSoundWaveData::GetZerothChunk::__anon569f31b40202(EAudioChunkLoadResult InResult)
```

Лямбда AST · строки 457–457

```
457 Захват лямбды — []
457 Пустое тело функции.
```

<a id="sym-1352891"></a>

## FSoundWaveData::HasCompressedData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 472 · function

```
bool FSoundWaveData::HasCompressedData(FName Format,ITargetPlatform * TargetPlatform) const
```

AST · строки 472–520

```
474 Если (IsTemplate() || IsRunningDedicatedServer())
476   Возвращает false
479 Объявляет — const FPlatformAudioCookOverrides* CompressionOverrides = nullptr;
481 Если (GIsEditor)
483   Если (TargetPlatform)
485     Записывает в CompressionOverrides значение FPlatformCompressionUtilities::GetCookOverrides(*TargetPlatform->IniPlatformName())
488 Иначе
491   Записывает в CompressionOverrides значение FPlatformCompressionUtilities::GetCookOverrides()
494 Если (CompressionOverrides)
496   Ветка препроцессора — #if WITH_EDITOR
497     Объявляет — FName PlatformSpecificFormat;
498     Объявляет — FString HashedString = *Format.ToString();
499     Вызывает FPlatformAudioCookOverrides::GetHashSuffix(CompressionOverrides, HashedString)
500     Записывает в PlatformSpecificFormat значение *HashedString
501     Ветка препроцессора — #else
503       Объявляет — static FName PlatformSpecificFormat;
504       Объявляет — static FName CachedFormat;
505       Если (!Format.IsEqual(CachedFormat))
507         Объявляет — FString HashedString = *Format.ToString();
508         Вызывает FPlatformAudioCookOverrides::GetHashSuffix(CompressionOverrides, HashedString)
509         Записывает в PlatformSpecificFormat значение *HashedString
511         Записывает в CachedFormat значение Format
514   Возвращает CompressedFormatData.Contains(PlatformSpecificFormat)
516 Иначе
518   Возвращает CompressedFormatData.Contains(Format)
```

<a id="sym-1352892"></a>

## FSoundWaveData::SetError

Source/Runtime/Engine/Private/SoundWave.cpp, строка 522 · function

```
void FSoundWaveData::SetError(const TCHAR * InErrorMsg)
```

AST · строки 522–529

```
524 Вызывает UE_CLOGF(!bHasError, LogAudio, Warning, "Flagging SoundWave '%ls' to have errors, preventing playback. ErrorMsg='%ls'", *GetPackageName().ToString(), InErrorMsg ? InErrorMsg : TEXT("") )
528 Записывает в bHasError значение true
```

<a id="sym-1352893"></a>

## FSoundWaveData::HasError

Source/Runtime/Engine/Private/SoundWave.cpp, строка 531 · function

```
bool FSoundWaveData::HasError() const
```

AST · строки 531–534

```
533 Возвращает bHasError
```

<a id="sym-1352894"></a>

## FSoundWaveData::ResetError

Source/Runtime/Engine/Private/SoundWave.cpp, строка 536 · function

```
bool FSoundWaveData::ResetError()
```

AST · строки 536–541

```
538 Объявляет — bool bHadError = bHasError;
539 Записывает в bHasError значение false
540 Возвращает bHadError
```

<a id="sym-1352895"></a>

## FSoundWaveData::GetCompressedData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 543 · function

```
FByteBulkData * FSoundWaveData::GetCompressedData(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides) const
```

AST · строки 543–563

```
545 Если (IsTemplate() || IsRunningDedicatedServer())
547   Возвращает nullptr
550 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSoundWaveProxy::GetCompressedData)
551 Объявляет — FName PlatformSpecificFormat = USoundWave::GetPlatformSpecificFormat(Format, CompressionOverrides);
553 Объявляет — bool bContainedValidData = CompressedFormatData.Contains(PlatformSpecificFormat);
554 Если (!bContainedValidData)
557   Возвращает nullptr
560 Объявляет — FByteBulkData* Result = &CompressedFormatData.GetFormat(PlatformSpecificFormat);
561 Вызывает check(Result)
562 Возвращает Result->GetBulkDataSize() > 0 ? Result : NULL
```

<a id="sym-1352896"></a>

## FSoundWaveData::GetChunkData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 565 · function

```
bool FSoundWaveData::GetChunkData(int32 ChunkIndex,uint8 ** OutChunkData,bool bMakeSureChunkIsLoaded) const
```

AST · строки 565–591

```
567 Вызывает LLM_SCOPE(ELLMTag::AudioSoundWaves)
568 Если (GetChunkFromDDC(ChunkIndex, OutChunkData, bMakeSureChunkIsLoaded) == 0)
570   Ветка препроцессора — #if WITH_EDITORONLY_DATA
572     Вызывает UE_LOGF(LogAudio, Display, "GetChunkData failed, rebuilding %ls", *GetPackageName().ToString())
575     Если (GetChunkFromDDC(ChunkIndex, OutChunkData, bMakeSureChunkIsLoaded) == 0)
577       Вызывает UE_LOGF(LogAudio, Warning, "Failed to build sound %ls.", *GetPackageName().ToString())
579     Иначе
582       Возвращает true
584     Ветка препроцессора — #else
586       Вызывает UE_LOGF(LogAudio, Warning, "GetChunkData failed while streaming. Ensure the following package is cooked: %ls", *GetPackageName().ToString())
588   Возвращает false
590 Возвращает true
```

<a id="sym-1352897"></a>

## FSoundWaveData::IsZerothChunkDataLoaded

Source/Runtime/Engine/Private/SoundWave.cpp, строка 593 · function

```
bool FSoundWaveData::IsZerothChunkDataLoaded() const
```

AST · строки 593–596

```
595 Возвращает GetZerothChunkData().GetView().Num() > 0
```

<a id="sym-1352898"></a>

## FSoundWaveData::GetZerothChunkData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 598 · function

```
FBulkDataBuffer<uint8> & FSoundWaveData::GetZerothChunkData() const
```

Границы Ctags · строки 598–608

```
601 Объявляет — FSoundWaveData* MutableThis = const_cast<FSoundWaveData*>(this);
603 Ветка препроцессора — #if WITH_EDITOR
604   Вызывает MutableThis->LoadZerothChunk()
607 Возвращает MutableThis->ZerothChunkData
```

<a id="sym-1352899"></a>

## FSoundWaveData::GetZerothChunkDataView

Source/Runtime/Engine/Private/SoundWave.cpp, строка 610 · function

```
const TArrayView<uint8> FSoundWaveData::GetZerothChunkDataView() const
```

AST · строки 610–615

```
612 Объявляет — FBulkDataBuffer<uint8>::ViewType View = GetZerothChunkData().GetView();
613 Вызывает check(View.Num() <= MAX_int32)
614 Возвращает TArrayView<uint8>(View.GetData(), static_cast<int32>(View.Num()))
```

<a id="sym-1352900"></a>

## FSoundWaveData::HasChunkSeekTable

Source/Runtime/Engine/Private/SoundWave.cpp, строка 617 · function

```
bool FSoundWaveData::HasChunkSeekTable(int32 InChunkIndex) const
```

AST · строки 617–625

```
619 Объявляет — const TIndirectArray<FStreamedAudioChunk>& Chunks = RunningPlatformData.GetChunks();
620 Если (Chunks.IsValidIndex(InChunkIndex))
622   Возвращает Chunks[InChunkIndex].SeekOffsetInAudioFrames != INDEX_NONE
624 Возвращает false
```

<a id="sym-1352901"></a>

## FSoundWaveData::FindChunkIndexForSeeking

Source/Runtime/Engine/Private/SoundWave.cpp, строка 627 · function

```
int32 FSoundWaveData::FindChunkIndexForSeeking(uint32 InTimeInAudioFrames) const
```

AST · строки 627–652

```
629 Объявляет — const TIndirectArray<FStreamedAudioChunk>& Chunks = RunningPlatformData.GetChunks();
630 Объявляет — int32 NumChunks = Chunks.Num();
633 Объявляет — int32 InRangeChunk = INDEX_NONE;
634 Цикл — for (int32 i=0; i < NumChunks; ++i)
637   Если (Chunks[i].SeekOffsetInAudioFrames == INDEX_NONE)
639     Переходит к следующей итерации — continue;
643   Если (Chunks[i].SeekOffsetInAudioFrames > InTimeInAudioFrames)
645     Возвращает InRangeChunk
649   Записывает в InRangeChunk значение i
651 Возвращает InRangeChunk
```

<a id="sym-1352902"></a>

## FSoundWaveData::LoadZerothChunk

Source/Runtime/Engine/Private/SoundWave.cpp, строка 654 · function

```
bool FSoundWaveData::LoadZerothChunk() const
```

AST · строки 654–727

```
656 Ветка препроцессора — #if WITH_EDITOR
657   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSoundWaveData::LoadZerothChunk)
659   Вызывает LLM_SCOPE(ELLMTag::AudioSoundWaves)
661   Если (!ShouldUseStreamCaching())
663     Возвращает false
667   Объявляет — FScopeLock ZerothChunkDataScopeLock(&LoadZerothChunkDataCriticalSection);
669   Если (ZerothChunkData.GetView().Num() == 0)
671     Если (!bLoadedFromCookedData)
676       Объявляет — uint8* TempChunkBuffer = nullptr;
677       Объявляет — int32 ChunkSizeInBytes = 0;
681       Если (RunningPlatformData.GetNumChunks() > 0)
683         Записывает в ChunkSizeInBytes значение GetChunkFromDDC(0, &TempChunkBuffer, true)
687       Если (ChunkSizeInBytes != 0)
689         Вызывает ZerothChunkData.Reset(TempChunkBuffer, ChunkSizeInBytes)
691       Иначе
693         Вызывает ZerothChunkData.Empty()
694         Вызывает UE_LOGF(LogAudio, Warning, "FSoundWaveData::LoadZerothChunk: Unsuccessful load of zeroth chunk from DDC. Asset requires manual re-cook.\n\tAsset: '%ls'\n\tDerivedDataKey: '%ls'", *GetFName().ToString(), *RunningPlatformData.DerivedDataKey)
697         Возвращает false
700     Иначе
703       Если (ensureMsgf(GetNumChunks() > 0, TEXT("SoundWave '%s' is cooked but contains no chunks."), *GetFName().ToString()))
705         Объявляет — FStreamedAudioChunk& ZerothChunk = GetChunk(0);
708         Вызывает UE_CLOGF(ZerothChunk.BulkData.GetBulkDataSize() != ZerothChunk.DataSize, LogAudio, Warning , "SoundWave '%ls' bulk data serialized out had a mismatched size with the DataSize field." "\nBulk Data Reported Size: %d" "\nBulk Data Actual Size: %lld" , *GetFName().ToString(), ZerothChunk.DataSize, ZerothChunk.BulkData.GetBulkDataSize())
714         Записывает в ZerothChunkData значение ZerothChunk.BulkData.GetCopyAsBuffer(ZerothChunk.AudioDataSize, true)
716       Иначе
719         Возвращает false
726 Возвращает true
```

<a id="sym-1352903"></a>

## FSoundWaveData::GetCurrentChunkRevision

Source/Runtime/Engine/Private/SoundWave.cpp, строка 730 · function

```
int32 FSoundWaveData::GetCurrentChunkRevision() const
```

AST · строки 730–733

```
732 Возвращает CurrentChunkRevision
```

<a id="sym-1352904"></a>

## FSoundWaveData::GetChunk

Source/Runtime/Engine/Private/SoundWave.cpp, строка 736 · function

```
FStreamedAudioChunk & FSoundWaveData::GetChunk(uint32 ChunkIndex) const
```

Границы Ctags · строки 736–746

```
739 Вызывает ensureMsgf(RunningPlatformData.GetNumChunks() , TEXT("Calling GetNumChunks() without RunningPlatformData is not allowed! SoundWave: %s - %s") , *GetFName().ToString() , EnumToString(LoadingBehavior))
744 Вызывает check((ChunkIndex < (uint32)GetNumChunks()))
745 Возвращает RunningPlatformData.GetChunks()[ChunkIndex]
```

<a id="sym-1352905"></a>

## FSoundWaveData::GetChunkFromDDC

Source/Runtime/Engine/Private/SoundWave.cpp, строка 748 · function

```
int32 FSoundWaveData::GetChunkFromDDC(int32 ChunkIndex,uint8 ** OutChunkData,bool bMakeSureChunkIsLoaded) const
```

AST · строки 748–758

```
750 Вызывает LLM_SCOPE(ELLMTag::AudioSoundWaves)
752 Вызывает ensureMsgf(RunningPlatformData.GetNumChunks() , TEXT("Calling GetNumChunks on a FSoundWaveProxy without RunningPlatformData is not allowed! SoundWave: %s - %s") , *GetFName().ToString() , EnumToString(LoadingBehavior))
757 Возвращает RunningPlatformData.GetChunkFromDDC(ChunkIndex, OutChunkData, bMakeSureChunkIsLoaded)
```

<a id="sym-1352906"></a>

## FSoundWaveData::GetDerivedDataKey

Source/Runtime/Engine/Private/SoundWave.cpp, строка 761 · function

```
FString FSoundWaveData::GetDerivedDataKey() const
```

AST · строки 761–772

```
763 Вызывает check(RunningPlatformData.GetNumChunks())
766 Вызывает ensureMsgf(RunningPlatformData.GetNumChunks() , TEXT("Calling GetNumChunks on a FSoundWaveProxy without RunningPlatformData is not allowed! SoundWave: %s - %s") , *GetFName().ToString() , EnumToString(LoadingBehavior))
771 Возвращает RunningPlatformData.DerivedDataKey
```

<a id="sym-1352907"></a>

## USoundWave::IsCompiling

Source/Runtime/Engine/Private/SoundWave.cpp, строка 779 · function

```
bool USoundWave::IsCompiling() const
```

AST · строки 779–782

```
781 Возвращает GetWorkingSoundWaveData()->RunningPlatformData.IsCompiling()
```

<a id="sym-1352908"></a>

## USoundWave::IsAsyncWorkComplete

Source/Runtime/Engine/Private/SoundWave.cpp, строка 785 · function

```
bool USoundWave::IsAsyncWorkComplete() const
```

AST · строки 785–788

```
787 Возвращает GetWorkingSoundWaveData()->RunningPlatformData.IsAsyncWorkComplete()
```

<a id="sym-1352909"></a>

## USoundWave::PostImport

Source/Runtime/Engine/Private/SoundWave.cpp, строка 790 · function

```
void USoundWave::PostImport()
```

AST · строки 790–793

```
792 Вызывает GetWorkingSoundWaveData()->InitializeDataFromSoundWave(*this)
```

<a id="sym-1352910"></a>

## USoundWave::RescheduleAsyncTask

Source/Runtime/Engine/Private/SoundWave.cpp, строка 795 · function

```
bool USoundWave::RescheduleAsyncTask(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

AST · строки 795–798

```
797 Возвращает GetWorkingSoundWaveData()->RunningPlatformData.RescheduleAsyncTask(InThreadPool, InPriority)
```

<a id="sym-1352911"></a>

## USoundWave::WaitAsyncTaskWithTimeout

Source/Runtime/Engine/Private/SoundWave.cpp, строка 800 · function

```
bool USoundWave::WaitAsyncTaskWithTimeout(float InTimeoutInSeconds)
```

AST · строки 800–803

```
802 Возвращает GetWorkingSoundWaveData()->RunningPlatformData.WaitAsyncTaskWithTimeout(InTimeoutInSeconds)
```

<a id="sym-1352912"></a>

## USoundWave::GetResourceSize

Source/Runtime/Engine/Private/SoundWave.cpp, строка 807 · function

```
int32 USoundWave::GetResourceSize() const
```

AST · строки 807–810

```
809 Возвращает GetWorkingSoundWaveData()->ResourceSize
```

<a id="sym-1352913"></a>

## USoundWave::GetResourceData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 812 · function

```
const uint8 * USoundWave::GetResourceData() const
```

AST · строки 812–815

```
814 Возвращает GetWorkingSoundWaveData()->GetResourceData()
```

<a id="sym-1352914"></a>

## USoundWave::SetCloudStreamingEnabled

Source/Runtime/Engine/Private/SoundWave.cpp, строка 818 · function

```
void USoundWave::SetCloudStreamingEnabled(bool bEnable)
```

Выполняет присваивание bEnableCloudStreaming из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 818–821

```
820 Записывает в bEnableCloudStreaming значение bEnable
```

<a id="sym-1352915"></a>

## USoundWave::IsCloudStreamingEnabled

Source/Runtime/Engine/Private/SoundWave.cpp, строка 823 · function

```
bool USoundWave::IsCloudStreamingEnabled() const
```

AST · строки 823–826

```
825 Возвращает !!bEnableCloudStreaming
```

<a id="sym-1352916"></a>

## USoundWave::TriggerRecookForCloudStreaming

Source/Runtime/Engine/Private/SoundWave.cpp, строка 828 · function

```
void USoundWave::TriggerRecookForCloudStreaming()
```

AST · строки 828–835

```
830 Если (IsCloudStreamingEnabled())
832   Вызывает InvalidateCompressedData()
833   Вызывает MarkPackageDirty()
```

<a id="sym-1352917"></a>

## USoundWave::GetRunningPlatform

Source/Runtime/Engine/Private/SoundWave.cpp, строка 838 · function

```
ITargetPlatform * USoundWave::GetRunningPlatform()
```

AST · строки 838–849

```
840 Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
841 Если (TPM)
843   Возвращает TPM->GetRunningTargetPlatform()
845 Иначе
847   Возвращает nullptr
```

<a id="sym-1352918"></a>

## USoundWave::GetDefaultLoadingBehaviorCVarName

Source/Runtime/Engine/Private/SoundWave.cpp, строка 851 · function

```
const TCHAR * USoundWave::GetDefaultLoadingBehaviorCVarName()
```

Возвращает результат SoundWave_Private::GetDefaultLoadingBehaviorCVarName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–854

```
853 Возвращает SoundWave_Private::GetDefaultLoadingBehaviorCVarName()
```

<a id="sym-1352919"></a>

## USoundWave::GetDefaultLoadingBehavior

Source/Runtime/Engine/Private/SoundWave.cpp, строка 856 · function

```
ESoundWaveLoadingBehavior USoundWave::GetDefaultLoadingBehavior()
```

Возвращает результат SoundWave_Private::GetDefaultLoadingBehaviorCVar без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–859

```
858 Возвращает SoundWave_Private::GetDefaultLoadingBehaviorCVar()
```

<a id="sym-1352920"></a>

## FStreamedAudioChunk::Serialize

Source/Runtime/Engine/Private/SoundWave.cpp, строка 865 · function

```
void FStreamedAudioChunk::Serialize(FArchive & Ar,UObject * Owner,int32 ChunkIndex)
```

AST · строки 865–945

```
867 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT("FStreamedAudioChunk::Serialize"), STAT_StreamedAudioChunk_Serialize, STATGROUP_LoadTime )
869 Операция — enum { IsCooked = 1 << 0, HasSeekOffset = 1 << 1, IsInlined = 1 << 2, }
877 Объявляет — uint32 Flags = 0;
878 Если (Ar.IsSaving())
880   Ветка препроцессора — #if WITH_EDITORONLY_DATA
882     Объявляет — const bool bShouldInline = ChunkIndex == 0 || bInlineChunk;
883     Обновляет Flags операцией |= с bShouldInline ? IsInlined : 0
885   Обновляет Flags операцией |= с Ar.IsCooking() ? IsCooked : 0
886   Обновляет Flags операцией |= с SeekOffsetInAudioFrames != INDEX_NONE ? HasSeekOffset : 0
889 Операция — Ar << Flags
891 Если (Ar.IsSaving())
893   Если (Flags & IsInlined)
895     Вызывает BulkData.SetBulkDataFlags(BULKDATA_ForceInlinePayload)
897   Иначе
899     Вызывает BulkData.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
904 Вызывает BulkData.Serialize(Ar, Owner, ChunkIndex, false)
905 Операция — Ar << DataSize
906 Операция — Ar << AudioDataSize
908 Если (Ar.IsLoading() )
912   Если (!ensure(DataSize > 0))
914     Записывает в DataSize значение 0
916   Если (!ensure(AudioDataSize > 0))
918     Записывает в AudioDataSize значение 0
920   Если (!ensure(AudioDataSize <= DataSize))
922     Записывает в AudioDataSize значение DataSize
928 Если (Flags & HasSeekOffset)
930   Операция — Ar << SeekOffsetInAudioFrames
933 Ветка препроцессора — #if WITH_EDITORONLY_DATA
934   Если (!(Flags & IsCooked))
936     Операция — Ar << DerivedDataKey
939   Если (Ar.IsLoading())
941     Записывает в bLoadedFromCookedPackage значение !!(Flags & IsCooked)
942     Записывает в bInlineChunk значение !!(Flags & IsInlined)
```

<a id="sym-1352921"></a>

## FStreamedAudioChunk::GetCopy

Source/Runtime/Engine/Private/SoundWave.cpp, строка 947 · function

```
bool FStreamedAudioChunk::GetCopy(void ** OutChunkData)
```

AST · строки 947–978

```
949 Если (AudioDataSize <= 0 || DataSize <= 0)
951   Возвращает false
954 Если (!CachedDataPtr)
956   Если (AudioDataSize != DataSize)
958     Объявляет — TArray<uint8> TempChunkBuffer;
959     Вызывает TempChunkBuffer.AddUninitialized(DataSize)
960     Объявляет — void* DataDestPtr = TempChunkBuffer.GetData();
961     Вызывает BulkData.GetCopy(&DataDestPtr, true)
963     Вызывает FMemory::Memcpy(*OutChunkData, TempChunkBuffer.GetData(), AudioDataSize)
965   Иначе
967     Вызывает BulkData.GetCopy((void**)&CachedDataPtr, true)
971 Если (CachedDataPtr)
973   Вызывает FMemory::Memcpy(*OutChunkData, CachedDataPtr, DataSize)
974   Возвращает true
977 Возвращает false
```

<a id="sym-1352922"></a>

## FStreamedAudioChunk::MoveOutAsBuffer

Source/Runtime/Engine/Private/SoundWave.cpp, строка 980 · function

```
FBulkDataBuffer<uint8> FStreamedAudioChunk::MoveOutAsBuffer()
```

AST · строки 980–991

```
982 Если (ensure(AudioDataSize > 0))
984   Если (ensure(AudioDataSize <= BulkData.GetElementCount()))
986     Объявляет — const int64 RequestedSize = FMath::Min(AudioDataSize, BulkData.GetElementCount());
987     Возвращает BulkData.GetCopyAsBuffer(RequestedSize, /* Discard Internal Copy */ true)
990 Возвращает {}
```

<a id="sym-1352923"></a>

## FStreamedAudioChunk::StoreInDerivedDataCache

Source/Runtime/Engine/Private/SoundWave.cpp, строка 994 · function

```
uint32 FStreamedAudioChunk::StoreInDerivedDataCache(const FString & InDerivedDataKey,const FStringView & SoundWaveName)
```

AST · строки 994–1015

```
996 Объявляет — int32 BulkDataSizeInBytes = BulkData.GetBulkDataSize();
997 Вызывает check(BulkDataSizeInBytes > 0)
999 Объявляет — TArray<uint8> DerivedData;
1000 Объявляет — FMemoryWriter Ar(DerivedData, /*bIsPersistent=*/ true);
1001 Операция — Ar << BulkDataSizeInBytes
1002 Операция — Ar << AudioDataSize
1005 Объявляет — void* BulkChunkData = BulkData.Lock(LOCK_READ_ONLY);
1006 Вызывает Ar.Serialize(BulkChunkData, BulkDataSizeInBytes)
1007 Вызывает BulkData.Unlock()
1010 Объявляет — const uint32 Result = DerivedData.Num();
1011 Вызывает GetDerivedDataCacheRef().Put(*InDerivedDataKey, DerivedData, SoundWaveName)
1012 Записывает в DerivedDataKey значение InDerivedDataKey
1013 Вызывает BulkData.RemoveBulkData()
1014 Возвращает Result
```

<a id="sym-1352924"></a>

## USoundWave::USoundWave

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1018 · function

```
USoundWave::USoundWave(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1018–1064

```
1019 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , RawData(this)
1024 Записывает в Volume значение 1.0
1025 Записывает в Pitch значение 1.0
1026 Записывает в SubtitlePriority значение DEFAULT_SUBTITLE_PRIORITY
1027 Записывает в ResourceState значение ESoundWaveResourceState::NeedsFree
1028 Записывает в RawPCMDataSize значение 0
1029 Вызывает SetPrecacheState(ESoundWavePrecacheState::NotStarted)
1031 Вызывает FrequenciesToAnalyze.Add(100.0f)
1032 Вызывает FrequenciesToAnalyze.Add(500.0f)
1033 Вызывает FrequenciesToAnalyze.Add(1000.0f)
1034 Вызывает FrequenciesToAnalyze.Add(5000.0f)
1036 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1037   Записывает в FFTSize значение ESoundWaveFFTSize::Medium_512
1038   Записывает в FFTAnalysisFrameSize значение 1024
1039   Записывает в FFTAnalysisAttackTime значение 10
1040   Записывает в FFTAnalysisReleaseTime значение 3000
1041   Записывает в EnvelopeFollowerFrameSize значение 1024
1042   Записывает в EnvelopeFollowerAttackTime значение 10
1043   Записывает в EnvelopeFollowerReleaseTime значение 100
1044   Записывает в bEnableCloudStreaming значение false
1046   Записывает в CuePointOrigin значение ESoundWaveCuePointOrigin::MarkerTransformation
1049 Записывает в bCachedSampleRateFromPlatformSettings значение false
1050 Записывает в bSampleRateManuallyReset значение false
1051 Записывает в CachedSampleRateOverride значение 0.0f
1053 Записывает в bProcedural значение false
1054 Записывает в bRequiresStopFade значение false
1056 Записывает в SoundAssetCompressionType значение ESoundAssetCompressionType::ProjectDefined
1057 Записывает в CompressionQuality значение 80
1059 Ветка препроцессора — #if WITH_EDITOR
1060   Записывает в bLoadedFromCookedData значение false
1062   Вызывает GetWorkingSoundWaveData()->ResourceData.Empty()
```

<a id="sym-1352925"></a>

## USoundWave::GetResourceSizeEx

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1066 · function

```
void USoundWave::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 1066–1109

```
1068 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
1070 Если (!GEngine)
1072   Завершает вызов без значения
1076 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(USoundWave))
1079 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FrequenciesToAnalyze.Num() * sizeof(float))
1080 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(CookedSpectralTimeData.Num() * sizeof(FSoundWaveSpectralTimeData))
1082 Перебор — for (FSoundWaveSpectralTimeData& Entry : CookedSpectralTimeData)
1084   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Entry.Data.Num() * sizeof(FSoundWaveSpectralDataEntry))
1087 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(CookedEnvelopeTimeData.Num() * sizeof(FSoundWaveEnvelopeTimeData))
1091 Если (FApp::CanEverRenderAudio())
1093   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(GetWorkingSoundWaveData()->GetZerothChunkData().GetView().Num())
1097 Если (FAudioDevice* LocalAudioDevice = GEngine->GetMainAudioDeviceRaw())
1099   Если (DecompressionType == DTYPE_RealTime && CachedRealtimeFirstBuffer)
1101     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(MONO_PCM_BUFFER_SIZE * NumChannels)
1104   Если (!FPlatformProperties::SupportsAudioStreaming() || !IsStreaming(nullptr))
1106     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(GetCompressedDataSize(GetRuntimeFormat()))
```

<a id="sym-1352926"></a>

## USoundWave::SetTimecodeInfo

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1114 · function

```
void USoundWave::SetTimecodeInfo(const FSoundWaveTimecodeInfo & InTimecode)
```

AST · строки 1114–1123

```
1117 Записывает в TimecodeInfo значение InTimecode
1120 Объявляет — FSoundTimecodeOffset Offset;
1121 Записывает в Offset.NumOfSecondsSinceMidnight значение InTimecode.GetNumSecondsSinceMidnight()
1122 Вызывает SetTimecodeOffset(Offset)
```

<a id="sym-1352927"></a>

## USoundWave::GetTimecodeInfo

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1125 · function

```
TOptional<FSoundWaveTimecodeInfo> USoundWave::GetTimecodeInfo() const
```

AST · строки 1125–1134

```
1128 Объявляет — static const FSoundWaveTimecodeInfo Defaults;
1129 Если (Defaults == TimecodeInfo)
1131   Возвращает {}
1133 Возвращает TimecodeInfo
```

<a id="sym-1352928"></a>

## USoundWave::FixTimeCodeInfo

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1136 · function

```
bool USoundWave::FixTimeCodeInfo()
```

AST · строки 1136–1172

```
1138 Если (TimecodeInfo.OriginatorDate.IsEmpty() && TimecodeInfo.Description.IsEmpty() && TimecodeInfo.OriginatorReference.IsEmpty() && TimecodeInfo.OriginatorDescription.IsEmpty() && TimecodeInfo.OriginatorTime.IsEmpty())
1142   Возвращает false
1145 Объявляет — FSharedBuffer BulkDataBuffer;
1146 Записывает в BulkDataBuffer значение RawData.GetPayload().Get()
1148 Объявляет — FWaveModInfo WaveInfo;
1149 Если (!WaveInfo.ReadWaveInfo((const uint8*)BulkDataBuffer.GetData(), BulkDataBuffer.GetSize()))
1151   Вызывает UE_LOGF(LogAudio, Error, "Sound wave payload in asset %ls failed to parse as a wave in FixTimeCodeInfo!", *GetName())
1153   Возвращает false
1156 Если (WaveInfo.TimecodeInfo.IsValid() && (TimecodeInfo != *WaveInfo.TimecodeInfo.Get() || TimecodeInfo.OriginatorDate != WaveInfo.TimecodeInfo->OriginatorDate || TimecodeInfo.Description != WaveInfo.TimecodeInfo->Description || TimecodeInfo.OriginatorReference != WaveInfo.TimecodeInfo->OriginatorReference || TimecodeInfo.OriginatorDescription != WaveInfo.TimecodeInfo->OriginatorDescription || TimecodeInfo.OriginatorTime != WaveInfo.TimecodeInfo->OriginatorTime))
1164   Вызывает Modify()
1165   Вызывает SetTimecodeInfo(*WaveInfo.TimecodeInfo)
1166   Вызывает MarkPackageDirty()
1168   Возвращает true
1171 Возвращает false
```

<a id="sym-1352929"></a>

## USoundWave::GetResourceSizeForFormat

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1176 · function

```
int32 USoundWave::GetResourceSizeForFormat(FName Format)
```

Возвращает результат GetCompressedDataSize с аргументами Format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1176–1179

```
1178 Возвращает GetCompressedDataSize(Format)
```

<a id="sym-1352930"></a>

## USoundWave::GetExporterName

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1182 · function

```
FName USoundWave::GetExporterName()
```

AST · строки 1182–1192

```
1184 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1185   Если ( ChannelOffsets.Num() > 0 && ChannelSizes.Num() > 0 )
1187     Возвращает ( FName( "SoundSurroundExporterWAV" ) )
1191 Возвращает ( FName( "SoundExporterWAV" ) )
```

<a id="sym-1352931"></a>

## USoundWave::GetDesc

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1195 · function

```
FString USoundWave::GetDesc()
```

AST с фрагментами · строки 1195–1215

```
1197 Объявляет — FString Channels;
1199 Если ( NumChannels == 0 )
1201   Записывает в Channels значение TEXT( "Unconverted" )
1203 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1204   Объявляет — else if( ChannelSizes.Num() == 0 )
1206   Записывает в Channels значение ( NumChannels == 1 ) ? TEXT( "Mono" ) : TEXT( "Stereo" )
1209 Операция — else { Channels = FString::Printf( TEXT( "%d Channels" ), NumChannels )
```

<a id="sym-1352932"></a>

## USoundWave::GetAssetRegistryTags

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1217 · function

```
void USoundWave::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 1217–1222

```
1219 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1220 Вызывает Super::GetAssetRegistryTags(OutTags)
1221 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1352933"></a>

## USoundWave::GetAssetRegistryTags

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1224 · function

```
void USoundWave::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 1224–1234

```
1226 Вызывает Super::GetAssetRegistryTags(Context)
1228 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1229   Если (AssetImportData)
1231     Вызывает Context.AddTag( FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden) )
```

<a id="sym-1352934"></a>

## USoundWave::SetSampleRate

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1237 · function

```
void USoundWave::SetSampleRate(uint32 InSampleRate,const bool bFromDecoders)
```

AST · строки 1237–1248

```
1239 Вызывает GetWorkingSoundWaveData()->SetSampleRate(IntCastChecked<int32>(InSampleRate))
1240 Записывает в SampleRate значение InSampleRate
1242 Если (bFromDecoders)
1245   Записывает в bSampleRateManuallyReset значение true
1246   Записывает в bCachedSampleRateFromPlatformSettings значение false
```

<a id="sym-1352935"></a>

## USoundWave::SetNumFrames

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1250 · function

```
void USoundWave::SetNumFrames(uint32 InNumFrames)
```

AST · строки 1250–1253

```
1252 Вызывает GetWorkingSoundWaveData()->SetNumFrames(InNumFrames)
```

<a id="sym-1352936"></a>

## USoundWave::GetNumFrames

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1255 · function

```
uint32 USoundWave::GetNumFrames() const
```

AST · строки 1255–1258

```
1257 Возвращает GetWorkingSoundWaveData()->GetNumFrames()
```

<a id="sym-1352937"></a>

## USoundWave::Serialize

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1260 · function

```
void USoundWave::Serialize(FArchive & Ar)
```

AST · строки 1260–1529

```
1262 Вызывает LLM_SCOPE(ELLMTag::AudioSoundWaves)
1264 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT("USoundWave::Serialize"), STAT_SoundWave_Serialize, STATGROUP_LoadTime )
1266 Вызывает Super::Serialize( Ar )
1269 Операция — enum { CookedFlag = 1 << 0, HasOwnerLoadingBehaviorFlag = 1 << 1, LoadingBehaviorShift = 2, LoadingBehaviorMask = 0b00000111, }
1279 Объявляет — uint32 Flags = 0;
1280 Если (Ar.IsSaving())
1282   Если (Ar.IsCooking())
1284     Обновляет Flags операцией |= с CookedFlag
1286     Ветка препроцессора — #if WITH_EDITOR
1288       Объявляет — const ISoundWaveLoadingBehaviorUtil::FClassData OwnerBehavior = GetOwnerLoadingBehavior(Ar.CookingTarget());
1289       Если (OwnerBehavior.LoadingBehavior != ESoundWaveLoadingBehavior::Uninitialized)
1291         Вызывает UE_LOGF(LogAudio, VeryVerbose, "Saving Owners Loading Behavior: %ls, %ls", Audio::ShortEnumString(EnumToString(OwnerBehavior.LoadingBehavior)), *GetFullName())
1294         Обновляет Flags операцией |= с HasOwnerLoadingBehaviorFlag
1295         Обновляет Flags операцией |= с (uint32)OwnerBehavior.LoadingBehavior << LoadingBehaviorShift
1302 Операция — Ar << Flags
1304 Объявляет — const bool bCooked = Flags & CookedFlag;
1306 Если (FPlatformProperties::RequiresCookedData() && !bCooked && Ar.IsLoading())
1308   Вызывает UE_LOGF(LogAudio, Fatal, "This platform requires cooked packages, and audio data was not cooked into %ls.", *GetFullName())
1311 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
1312 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
1314 Если (Ar.IsLoading() && (Ar.UEVer() >= VER_UE4_SOUND_COMPRESSION_TYPE_ADDED) && (Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::RemoveSoundWaveCompressionName))
1316   Объявляет — FName DummyCompressionName;
1317   Операция — Ar << DummyCompressionName
1320 Объявляет — bool bShouldStreamSound = false;
1322 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1323   Объявляет — FByteBulkData TempOldBulkData;
1324   Объявляет — bool bBulkDataConverted = false;
1326   Если (bVirtualizeWhenSilent_DEPRECATED)
1328     Записывает в bVirtualizeWhenSilent_DEPRECATED значение 0
1329     Записывает в VirtualizationMode значение EVirtualizationMode::PlayWhenSilent
1332   Если (Ar.IsLoading())
1335     Записывает в bLoadedFromCookedData значение bCooked
1337     Вызывает ModulationSettings.VersionModulators()
1341   Если (bUseBinkAudio || bSeekableStreaming)
1344     Если (bUseBinkAudio)
1346       Записывает в SoundAssetCompressionType значение ESoundAssetCompressionType::BinkAudio
1348     Иначе
1348       Если (bSeekableStreaming)
1351         Если (CompressionQuality == 100)
1353           Записывает в SoundAssetCompressionType значение ESoundAssetCompressionType::PCM
1355         Иначе
1357           Записывает в SoundAssetCompressionType значение ESoundAssetCompressionType::ADPCM
1360     Записывает в bUseBinkAudio значение 0
1361     Записывает в bSeekableStreaming значение 0
1365 Если (Ar.IsSaving() || Ar.IsCooking())
1367   Ветка препроцессора — #if WITH_ENGINE
1370     Объявляет — const ITargetPlatform* CookingTarget = Ar.CookingTarget();
1371     Если (CookingTarget != nullptr)
1373       Записывает в bShouldStreamSound значение IsStreaming(*CookingTarget->IniPlatformName())
1377 Иначе
1379   Записывает в bShouldStreamSound значение IsStreaming(nullptr)
1382 Объявляет — bool bSupportsStreaming = false;
1383 Если (Ar.IsLoading() && FPlatformProperties::SupportsAudioStreaming() && !IsRunningDedicatedServer())
1385   Записывает в bSupportsStreaming значение true
1387 Иначе
1387   Если (Ar.IsCooking() && Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::AudioStreaming))
1389     Записывает в bSupportsStreaming значение true
1392 Вызывает SerializeCuePoints(Ar, bCooked && Ar.IsLoading())
1395 Ветка препроцессора — #if WITH_EDITOR
1396   Если (Ar.IsCooking() && Ar.IsSaving() && Ar.GetCookContext() && Ar.GetCookContext()->GetCookTagList())
1398     Объявляет — FCookTagList* CookTags = Ar.GetCookContext()->GetCookTagList();
1399     Объявляет — TArray<FName> CompressedFormats;
1400     Вызывает GetWorkingSoundWaveData()->CompressedFormatData.GetContainedFormats(CompressedFormats)
1401     Вызывает CookTags->Add(this, "FormatContainerCount", LexToString(CompressedFormats.Num()))
1402     Объявляет — TStringBuilder<256> FormatsListStr;
1403     Цикл — for (int32 FormatIndex = 0; FormatIndex < CompressedFormats.Num(); FormatIndex++)
1405       Объявляет — FName BaseFormat = GetBaseFormatFromSuffixedFormat(CompressedFormats[FormatIndex]);
1406       Операция — FormatsListStr << BaseFormat
1407       Если (FormatIndex != CompressedFormats.Num() - 1)
1409         Операция — FormatsListStr << TEXT(',')
1412     Вызывает CookTags->Add(this, "FormatContainerFormats", FormatsListStr.ToString())
1416 Если (bCooked)
1418   Ветка препроцессора — #if WITH_EDITOR
1419     Если (Ar.IsLoading())
1424       Объявляет — static const bool bSoundWaveDataHasStreamingDisabled = FParse::Param(FCommandLine::Get(), TEXT("SoundWaveDataHasStreamingDisabled"));
1425       Записывает в bShouldStreamSound значение bShouldStreamSound && !bSoundWaveDataHasStreamingDisabled
1430   Если (!bShouldStreamSound || !bSupportsStreaming)
1432     Если (Ar.IsCooking())
1434       Ветка препроцессора — #if WITH_ENGINE
1435         Объявляет — TArray<FName> ActualFormatsToSave;
1436         Объявляет — const ITargetPlatform* CookingTarget = Ar.CookingTarget();
1437         Если (CookingTarget->AllowAudioVisualData())
1440           Объявляет — FName Format = CookingTarget->GetWaveFormat(this);
1441           Объявляет — const FPlatformAudioCookOverrides* CompressionOverrides = FPlatformCompressionUtilities::GetCookOverrides(*CookingTarget->IniPlatformName());
1443           Вызывает GetCompressedData(Format, CompressionOverrides)
1444           Если (CompressionOverrides)
1446             Объявляет — FString HashedString = *Format.ToString();
1447             Вызывает FPlatformAudioCookOverrides::GetHashSuffix(CompressionOverrides, HashedString)
1448             Объявляет — FName PlatformSpecificFormat = *HashedString;
1449             Вызывает ActualFormatsToSave.Add(PlatformSpecificFormat)
1451           Иначе
1453             Вызывает ActualFormatsToSave.Add(Format)
1456         Объявляет — bool bMapped = CookingTarget->SupportsFeature(ETargetPlatformFeatures::MemoryMappedFiles) && CookingTarget->SupportsFeature(ETargetPlatformFeatures::MemoryMappedAudio);
1458         Вызывает GetWorkingSoundWaveData()->CompressedFormatData.Serialize(Ar, this, &ActualFormatsToSave, true, DEFAULT_ALIGNMENT, !bMapped, // inline if not mapped bMapped)
1463     Иначе
1465       Если (FPlatformProperties::SupportsMemoryMappedFiles() && FPlatformProperties::SupportsMemoryMappedAudio())
1467         Вызывает GetWorkingSoundWaveData()->CompressedFormatData.SerializeAttemptMappedLoad(Ar, this)
1469       Иначе
1471         Вызывает GetWorkingSoundWaveData()->CompressedFormatData.Serialize(Ar, this)
1476 Иначе
1476   Если (!Ar.IsObjectReferenceCollector())
1479     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1480       Объявляет — FScopeLock ScopeLock(&RawDataCriticalSection);
1482       Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::SoundWaveVirtualizationUpdate)
1484         Вызывает TempOldBulkData.Serialize(Ar, this, INDEX_NONE, false)
1485         Записывает в bBulkDataConverted значение true
1487       Иначе
1489         Вызывает RawData.Serialize(Ar, this)
1494 Операция — Ar << CompressedDataGuid
1497 Если (Ar.IsLoading() && (Flags & CookedFlag) && (Flags & HasOwnerLoadingBehaviorFlag) && LoadingBehavior != ESoundWaveLoadingBehavior::ForceInline)
1499   Объявляет — const ESoundWaveLoadingBehavior OwnerBehavior = (ESoundWaveLoadingBehavior)((Flags >> LoadingBehaviorShift) & LoadingBehaviorMask);
1500   Записывает в LoadingBehavior значение OwnerBehavior
1503 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1505   Если (bBulkDataConverted)
1507     Объявляет — FScopeLock ScopeLock(&RawDataCriticalSection);
1508     Вызывает RawData.CreateFromBulkData(TempOldBulkData, CompressedDataGuid, this)
1512 Если (bShouldStreamSound)
1514   Если (bCooked)
1517     Если (bSupportsStreaming)
1519       Вызывает SerializeCookedPlatformData(Ar)
1524 Если (!(IsTemplate() || IsRunningDedicatedServer()) && Ar.IsLoading())
1527   Записывает в SampleRate значение GetSampleRateForCurrentPlatform()
```

<a id="sym-1352938"></a>

## USoundWave::GetSoundAssetCompressionType

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1531 · function

```
ESoundAssetCompressionType USoundWave::GetSoundAssetCompressionType() const
```

AST · строки 1531–1558

```
1534 Если (SoundAssetCompressionType == ESoundAssetCompressionType::ProjectDefined)
1536   Ветка препроцессора — #if WITH_EDITOR
1538     Объявляет — UAudioSettings* Settings = GetMutableDefault<UAudioSettings>();
1539     Возвращает Audio::ToSoundAssetCompressionType(Settings->DefaultAudioCompressionType)
1540     Ветка препроцессора — #else
1542       Объявляет — static bool bDefaultCompressionTypeCached = false;
1543       Объявляет — static ESoundAssetCompressionType DefaultAudioCompressionType = ESoundAssetCompressionType::PlatformSpecific;
1545       Если (!bDefaultCompressionTypeCached)
1547         Объявляет — const UAudioSettings* Settings = GetDefault<UAudioSettings>();
1548         Записывает в DefaultAudioCompressionType значение Audio::ToSoundAssetCompressionType(Settings->DefaultAudioCompressionType)
1549         Записывает в bDefaultCompressionTypeCached значение true
1551       Возвращает DefaultAudioCompressionType
1554 Иначе
1556   Возвращает SoundAssetCompressionType
```

<a id="sym-1352939"></a>

## USoundWave::GetSoundAssetCompressionTypeEnum

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1560 · function

```
ESoundAssetCompressionType USoundWave::GetSoundAssetCompressionTypeEnum() const
```

AST · строки 1560–1563

```
1562 Возвращает SoundAssetCompressionType
```

<a id="sym-1352940"></a>

## USoundWave::SetSoundAssetCompressionType

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1565 · function

```
void USoundWave::SetSoundAssetCompressionType(ESoundAssetCompressionType InSoundAssetCompressionType,bool bMarkDirty)
```

AST · строки 1565–1592

```
1567 Ветка препроцессора — #if WITH_EDITOR
1577   Если (bMarkDirty || SoundAssetCompressionType != ESoundAssetCompressionType::ProjectDefined)
1579     Записывает в SoundAssetCompressionType значение InSoundAssetCompressionType
1582   Объявляет — FName RuntimeFormat = GetWorkingSoundWaveData()->FindRuntimeFormat(*this);
1583   Если (RuntimeFormat.IsNone())
1585     Записывает в RuntimeFormat значение Audio::ToName(SoundAssetCompressionType)
1588   Вызывает GetWorkingSoundWaveData()->CacheRuntimeFormatDependentState(RuntimeFormat)
1590   Вызывает UpdateAsset(bMarkDirty)
```

<a id="sym-1352941"></a>

## USoundWave::GetCuePoints

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1594 · function

```
TArray<FSoundWaveCuePoint> USoundWave::GetCuePoints() const
```

AST · строки 1594–1597

```
1596 Возвращает GetWorkingSoundWaveData()->GetCuePoints()
```

<a id="sym-1352942"></a>

## USoundWave::SetAllCuePoints

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1599 · function

```
void USoundWave::SetAllCuePoints(TArray<FSoundWaveCuePoint> InCuePoints) const
```

AST · строки 1599–1602

```
1601 Вызывает GetWorkingSoundWaveData()->SetAllCuePoints(InCuePoints)
```

<a id="sym-1352943"></a>

## USoundWave::GetSoundWaveCuePoints

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1605 · function

```
TArray<FSoundWaveCuePoint> USoundWave::GetSoundWaveCuePoints() const
```

AST · строки 1605–1608

```
1607 Возвращает CuePoints
```

<a id="sym-1352944"></a>

## USoundWave::SetSoundWaveCuePoints

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1610 · function

```
void USoundWave::SetSoundWaveCuePoints(const TArray<FSoundWaveCuePoint> & InCuePoints)
```

AST · строки 1610–1614

```
1612 Записывает в CuePoints значение InCuePoints
1613 Вызывает SetAllCuePoints(InCuePoints)
```

<a id="sym-1352945"></a>

## USoundWave::GetCuePointOrigin

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1616 · function

```
const ESoundWaveCuePointOrigin USoundWave::GetCuePointOrigin() const
```

AST · строки 1616–1619

```
1618 Возвращает CuePointOrigin
```

<a id="sym-1352946"></a>

## USoundWave::SetCuePointOrigin

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1621 · function

```
void USoundWave::SetCuePointOrigin(const ESoundWaveCuePointOrigin InCuePointOrigin)
```

Выполняет присваивание CuePointOrigin из InCuePointOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1621–1624

```
1623 Записывает в CuePointOrigin значение InCuePointOrigin
```

<a id="sym-1352947"></a>

## USoundWave::SetLoudnessValues

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1626 · function

```
void USoundWave::SetLoudnessValues(const float InLUFS,const float InSamplePeakDB)
```

AST · строки 1626–1630

```
1628 Записывает в LUFS значение InLUFS
1629 Записывает в SamplePeakDB значение InSamplePeakDB
```

<a id="sym-1352948"></a>

## USoundWave::GetLoopRegions

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1633 · function

```
TArray<FSoundWaveCuePoint> USoundWave::GetLoopRegions() const
```

AST · строки 1633–1636

```
1635 Возвращает GetWorkingSoundWaveData()->GetLoopRegions()
```

<a id="sym-1352949"></a>

## USoundWave::GetRuntimeFormat

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1638 · function

```
FName USoundWave::GetRuntimeFormat() const
```

AST · строки 1638–1641

```
1640 Возвращает GetWorkingSoundWaveData()->GetRuntimeFormat()
```

<a id="sym-1352950"></a>

## USoundWave::ResetInvalidTemplateArguments

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1643 · function

```
void USoundWave::ResetInvalidTemplateArguments()
```

AST · строки 1643–1653

```
1645 Записывает в NumChannels значение 0
1647 Ветка препроцессора — #if WITH_EDITOR
1648   Записывает в TotalSamples значение 0
1649   Вызывает ChannelOffsets.Reset()
1650   Вызывает ChannelSizes.Reset()
1651   Вызывает Transformations.Empty()
```

<a id="sym-1352951"></a>

## USoundWave::GetWorkingSoundWaveData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1655 · function

```
const TSharedRef<FSoundWaveData> & USoundWave::GetWorkingSoundWaveData() const
```

Границы Ctags · строки 1655–1662

```
1657 Ветка препроцессора — #if UE_USOUNDWAVE_HOT_RELOADING_ENABLED
1658   Возвращает WorkingSoundWaveData
1659   Ветка препроцессора — #else // #if UE_USOUNDWAVE_HOT_RELOADING_ENABLED
1660     Возвращает Proxy->PublishedSoundWaveData
```

<a id="sym-1352952"></a>

## USoundWave::GetSubtitlePriority

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1664 · function

```
float USoundWave::GetSubtitlePriority() const
```

AST · строки 1664–1667

```
1666 Возвращает SubtitlePriority
```

<a id="sym-1352953"></a>

## USoundWave::SupportsSubtitles

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1669 · function

```
bool USoundWave::SupportsSubtitles() const
```

AST · строки 1669–1672

```
1671 Возвращает VirtualizationMode == EVirtualizationMode::PlayWhenSilent || (Subtitles.Num() > 0)
```

<a id="sym-1352954"></a>

## USoundWave::PostInitProperties

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1674 · function

```
void USoundWave::PostInitProperties()
```

AST · строки 1674–1692

```
1676 Вызывает Super::PostInitProperties()
1678 Если (!IsTemplate())
1681   Вызывает InvalidateCompressedData(false, false)
1684 Записывает в MaxDistance значение ComputeMaxDistance()
1686 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1687   Если (!HasAnyFlags(RF_ClassDefaultObject))
1689     Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
```

<a id="sym-1352955"></a>

## USoundWave::HasCompressedData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1694 · function

```
bool USoundWave::HasCompressedData(FName Format,ITargetPlatform * TargetPlatform) const
```

AST · строки 1694–1744

```
1696 Если (IsTemplate() || IsRunningDedicatedServer())
1698   Возвращает false
1701 Объявляет — const FPlatformAudioCookOverrides* CompressionOverrides = nullptr;
1703 Если (GIsEditor)
1705   Если (TargetPlatform)
1707     Записывает в CompressionOverrides значение FPlatformCompressionUtilities::GetCookOverrides(*TargetPlatform->IniPlatformName())
1710 Иначе
1713   Записывает в CompressionOverrides значение FPlatformCompressionUtilities::GetCookOverrides()
1717 Если (CompressionOverrides)
1719   Ветка препроцессора — #if WITH_EDITOR
1720     Объявляет — FName PlatformSpecificFormat;
1721     Объявляет — FString HashedString = *Format.ToString();
1722     Вызывает FPlatformAudioCookOverrides::GetHashSuffix(CompressionOverrides, HashedString)
1723     Записывает в PlatformSpecificFormat значение *HashedString
1724     Ветка препроцессора — #else
1726       Объявляет — static FName PlatformSpecificFormat;
1727       Объявляет — static FName CachedFormat;
1728       Если (!Format.IsEqual(CachedFormat))
1730         Объявляет — FString HashedString = *Format.ToString();
1731         Вызывает FPlatformAudioCookOverrides::GetHashSuffix(CompressionOverrides, HashedString)
1732         Записывает в PlatformSpecificFormat значение *HashedString
1734         Записывает в CachedFormat значение Format
1737   Возвращает GetWorkingSoundWaveData()->CompressedFormatData.Contains(PlatformSpecificFormat)
1739 Иначе
1741   Возвращает GetWorkingSoundWaveData()->CompressedFormatData.Contains(Format)
```

<a id="sym-1352956"></a>

## USoundWave::GetPlatformCompressionOverridesForCurrentPlatform

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1746 · function

```
const FPlatformAudioCookOverrides * USoundWave::GetPlatformCompressionOverridesForCurrentPlatform()
```

Возвращает результат FPlatformCompressionUtilities::GetCookOverrides без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1746–1749

```
1748 Возвращает FPlatformCompressionUtilities::GetCookOverrides()
```

<a id="sym-1352957"></a>

## USoundWave::GetImportedSoundWaveData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1752 · function

```
bool USoundWave::GetImportedSoundWaveData(TArray<uint8> & OutRawPCMData,uint32 & OutSampleRate,uint16 & OutNumChannels) const
```

AST · строки 1752–1768

```
1754 Объявляет — TArray<EAudioSpeakers> ChannelOrder;
1756 Объявляет — bool bResult = GetImportedSoundWaveData(OutRawPCMData, OutSampleRate, ChannelOrder);
1758 Если (bResult)
1760   Записывает в OutNumChannels значение ChannelOrder.Num()
1762 Иначе
1764   Записывает в OutNumChannels значение 0
1767 Возвращает bResult
```

<a id="sym-1352958"></a>

## USoundWave::GetImportedSoundWaveData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1770 · function

```
bool USoundWave::GetImportedSoundWaveData(TArray<uint8> & OutRawPCMData,uint32 & OutSampleRate,TArray<EAudioSpeakers> & OutChannelOrder) const
```

AST с фрагментами · строки 1770–1994

```
1772 Вызывает OutRawPCMData.Reset()
1773 Записывает в OutSampleRate значение 0
1774 Вызывает OutChannelOrder.Reset()
1776 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1777   Объявляет — FScopeLock ScopeLock(&RawDataCriticalSection);
1781 Если (RawData.HasPayloadData())
1783   Объявляет — TFuture<FSharedBuffer> BufferFuture = RawData.GetPayload();
1784   Объявляет — const uint8* Data = (const uint8*) BufferFuture.Get().GetData();
1785   Объявляет — int32 DataSize = BufferFuture.Get().GetSize();
1787   Если (NumChannels > 2)
1789     Объявляет — static const EAudioSpeakers DefaultChannelOrder[SPEAKER_Count] = { SPEAKER_FrontLeft, SPEAKER_FrontRight, SPEAKER_FrontCenter, SPEAKER_LowFrequency, SPEAKER_LeftSurround, SPEAKER_RightSurround, SPEAKER_LeftBack, SPEAKER_RightBack };
1801     Объявляет — TFunction<bool(const FWaveModInfo& WaveModInfo)> ValidateWaveModInfo = [](const FWaveModInfo& WaveModInfo) { // Check for valid channel count if (1 != *WaveModInfo.pChannels) { UE_LOGF(LogAudio, Warning, "Cannot handle audio format. Expected single channel audio but read %d channels", *WaveModInfo.pChannels); return false; } // Check for valid bit depth if (16 != *WaveModInfo.pBitsPerSample) { UE_LOGF(LogAudio, Warning, "Cannot handle audio format. Expected 16bit audio but found %d bit audio", *WaveModInfo.pBitsPerSample); return false; } return true; };
1822     Вызывает check(ChannelOffsets.Num() == ChannelSizes.Num())
1823     Вызывает check(ChannelOffsets.Num() == SPEAKER_Count)
1829     Объявляет — int32 SmallestValidChannelIndex = INDEX_NONE;
1830     Объявляет — int32 SmallestChannelSize = INT32_MAX;
1832     Цикл — for (int32 Index = 0; Index < ChannelOffsets.Num(); Index++)
1834       Если (ChannelSizes[Index] > 0 && ChannelSizes[Index] < SmallestChannelSize)
1836         Записывает в SmallestValidChannelIndex значение Index
1837         Записывает в SmallestChannelSize значение ChannelSizes[Index]
1841     Если (SmallestValidChannelIndex == INDEX_NONE)
1843       Вызывает UE_LOGF(LogAudio, Warning, "Failed to read wave data: %ls.", *GetFullName())
1845       Возвращает false
1848     Объявляет — FWaveModInfo SmallestChannelWaveInfo;
1849     Если (!SmallestChannelWaveInfo.ReadWaveHeader(Data, ChannelSizes[SmallestValidChannelIndex], ChannelOffsets[SmallestValidChannelIndex]))
1851       Вызывает UE_LOGF(LogAudio, Warning, "Failed to read wave data: %ls.", *GetFullName())
1853       Возвращает false
1856     Если (!ValidateWaveModInfo(SmallestChannelWaveInfo))
1858       Возвращает false
1861     Вызывает check(SmallestChannelWaveInfo.SampleDataSize)
1865     Объявляет — int32 NumFramesPerChannel = SmallestChannelWaveInfo.SampleDataSize / sizeof(int16);
1866     Объявляет — int32 NumSamples = NumFramesPerChannel * NumChannels;
1867     Записывает в OutSampleRate значение *SmallestChannelWaveInfo.pSamplesPerSec
1869     Если (NumSamples > 0)
1872       Объявляет — const int32 NumBytes = NumSamples * sizeof(int16);
1873       Вызывает OutRawPCMData.AddZeroed(NumBytes)
1875     Иначе
1877       Вызывает UE_LOGF(LogAudio, Warning, "Zero samples found in wave data: %ls.", *GetFullName())
1879       Возвращает false
1883     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelOffsets.Num(); ChannelIndex++)
1885       Если (ChannelSizes[ChannelIndex] <= 0)
1887         Переходит к следующей итерации — continue;
1890       Объявляет — FWaveModInfo WaveInfo;
1893       Если (!WaveInfo.ReadWaveHeader(Data, ChannelSizes[ChannelIndex], ChannelOffsets[ChannelIndex]))
1895         Вызывает UE_LOGF(LogAudio, Warning, "Failed to read wave data: %ls.", *GetFullName())
1896         Возвращает false
1899       Если (!ValidateWaveModInfo(WaveInfo))
1901         Возвращает false
1905       Вызывает OutChannelOrder.Add(DefaultChannelOrder[ChannelIndex])
1907       Вызывает check(OutSampleRate == *WaveInfo.pSamplesPerSec)
1908       Объявляет — const int32 ThisChannelNumFrames = WaveInfo.SampleDataSize / sizeof(int16);
1910       Объявляет — TArrayView<const int16> ChannelArrayView;
1912       Объявляет — TArray<int16> ChannelArrayCopy;
1914       Если (ThisChannelNumFrames == NumFramesPerChannel)
1916         Записывает в ChannelArrayView значение TArrayView<const int16>(reinterpret_cast<const int16*>(WaveInfo.SampleDataStart), NumFramesPerChannel)
1918       Иначе
1920         Вызывает UE_LOGF(LogAudio, Warning, "Audio channels contain varying number of frames (%d vs %d). Truncating frames.", NumFramesPerChannel, ThisChannelNumFrames)
1921         Вызывает check(NumFramesPerChannel < ThisChannelNumFrames)
1924         Вызывает ChannelArrayCopy.Append(reinterpret_cast<const int16*>(WaveInfo.SampleDataStart), ThisChannelNumFrames)
1926         Объявляет — constexpr EAllowShrinking AllowShrinking = EAllowShrinking::Yes;
1927         Вызывает ChannelArrayCopy.SetNum(NumFramesPerChannel, AllowShrinking)
1929         Записывает в ChannelArrayView значение TArrayView<const int16>(ChannelArrayCopy)
1933       Объявляет — TArrayView<int16> OutPCM(reinterpret_cast<int16*>(OutRawPCMData.GetData()), NumSamples);
1935       Вызывает check(OutChannelOrder.Num() >= 1)
1936       Объявляет — int32 DestSamplePos = OutChannelOrder.Num() - 1;
1937       Объявляет — int32 SourceSamplePos = 0;
1939       Цикл с условием — while (DestSamplePos < NumSamples)
1941         Записывает в OutPCM[DestSamplePos] значение ChannelArrayView[SourceSamplePos]
1943         Операция — SourceSamplePos++
1944         Обновляет DestSamplePos операцией += с NumChannels
1948   Иначе
1950     Объявляет — FWaveModInfo WaveInfo;
1953     Если (!WaveInfo.ReadWaveHeader(Data, DataSize, 0))
1955       Вызывает UE_LOGF(LogAudio, Warning, "Only mono or stereo 16 bit waves allowed: %ls.", *GetFullName())
1956       Возвращает false
1959     Вызывает check(NumChannels > 0)
1960     Объявляет — const bool InvalidDataSize = (WaveInfo.SampleDataSize % sizeof(int16) != 0);
1961     Объявляет — uint32 NumSamples = WaveInfo.SampleDataSize / sizeof(int16);
1963     Если (InvalidDataSize || NumSamples % NumChannels != 0)
1965       Вызывает UE_LOGF(LogAudio, Warning, "Invalid Sample Data Size compared to NumChannels for: %ls. Adjusting sample count", *GetFullName())
1967       Обновляет NumSamples операцией -= с NumSamples % NumChannels
1971     Объявляет — const uint32 SampleDataSize = NumSamples * sizeof(int16);
1974     Вызывает OutRawPCMData.AddUninitialized(SampleDataSize)
1975     Вызывает FMemory::Memcpy(OutRawPCMData.GetData(), WaveInfo.SampleDataStart, SampleDataSize)
1977     Записывает в OutSampleRate значение *WaveInfo.pSamplesPerSec
1979     Если (1 == *WaveInfo.pChannels)
1981       Вызывает OutChannelOrder.Add(SPEAKER_FrontLeft)
1983     Иначе
1983       Если (2 == *WaveInfo.pChannels)
1985         Вызывает OutChannelOrder.Append({SPEAKER_FrontLeft, SPEAKER_FrontRight})
1989   Возвращает true
1992 Вызывает UE_LOGF(LogAudio, Warning, "Failed to get imported raw data for sound wave '%ls'", *GetFullName())
1993 Возвращает false
```

<a id="sym-1352959"></a>

## USoundWave::GetImportedSoundWaveData::__anon569f31b40502

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1802 · function

```
USoundWave::GetImportedSoundWaveData::__anon569f31b40502(const FWaveModInfo& WaveModInfo)
```

Лямбда AST · строки 1802–1820

```
1801 Захват лямбды — []
1804 Если (1 != *WaveModInfo.pChannels)
1806   Вызывает UE_LOGF(LogAudio, Warning, "Cannot handle audio format. Expected single channel audio but read %d channels", *WaveModInfo.pChannels)
1808   Возвращает false
1812 Если (16 != *WaveModInfo.pBitsPerSample)
1814   Вызывает UE_LOGF(LogAudio, Warning, "Cannot handle audio format. Expected 16bit audio but found %d bit audio", *WaveModInfo.pBitsPerSample)
1816   Возвращает false
1819 Возвращает true
```

<a id="sym-1352960"></a>

## USoundWave::GetPlatformSpecificFormat

Source/Runtime/Engine/Private/SoundWave.cpp, строка 1997 · function

```
FName USoundWave::GetPlatformSpecificFormat(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides)
```

AST · строки 1997–2040

```
2000 Ветка препроцессора — #if WITH_EDITOR
2001   Объявляет — FName PlatformSpecificFormat;
2002   Если (CompressionOverrides)
2004     Объявляет — FString HashedString = *Format.ToString();
2005     Вызывает FPlatformAudioCookOverrides::GetHashSuffix(CompressionOverrides, HashedString)
2006     Записывает в PlatformSpecificFormat значение *HashedString
2008   Иначе
2010     Записывает в PlatformSpecificFormat значение Format
2012   Ветка препроцессора — #else
2013     Если (CompressionOverrides == nullptr)
2015       Записывает в CompressionOverrides значение GetPlatformCompressionOverridesForCurrentPlatform()
2019     Объявляет — static FName PlatformSpecificFormat;
2020     Объявляет — static FName CachedFormat;
2021     Если (!Format.IsEqual(CachedFormat))
2023       Если (CompressionOverrides)
2025         Объявляет — FString HashedString = *Format.ToString();
2026         Вызывает FPlatformAudioCookOverrides::GetHashSuffix(CompressionOverrides, HashedString)
2027         Записывает в PlatformSpecificFormat значение *HashedString
2029       Иначе
2031         Записывает в PlatformSpecificFormat значение Format
2034       Записывает в CachedFormat значение Format
2039 Возвращает PlatformSpecificFormat
```

<a id="sym-1352961"></a>

## USoundWave::BeginGetCompressedData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2042 · function

```
void USoundWave::BeginGetCompressedData(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides,const ITargetPlatform * InTargetPlatform)
```

AST с фрагментами · строки 2042–2075

```
2044 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USoundWave::BeginGetCompressedData)
2046 Ветка препроцессора — #if WITH_EDITOR
2047   Если (IsTemplate() || IsRunningDedicatedServer() || bLoadedFromCookedData)
2049     Завершает вызов без значения
2053   Вызывает InvalidateSoundWaveIfNeccessary()
2055   Объявляет — FName PlatformSpecificFormat = GetPlatformSpecificFormat(Format, CompressionOverrides);
2057   Если (!GetWorkingSoundWaveData()->CompressedFormatData.Contains(PlatformSpecificFormat) && !AsyncLoadingDataFormats.Contains(PlatformSpecificFormat))
2059     Если (GetDerivedDataCache())
2061       Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = SoundWaveCookStats::UsageStats.TimeSyncWork())
2061       Операция — ;
2062       Вызывает COOK_STAT(Timer.TrackCyclesOnly())
2063       Объявляет — FDerivedAudioDataCompressor* DeriveAudioData = new FDerivedAudioDataCompressor(this, Format, PlatformSpecificFormat, CompressionOverrides, InTargetPlatform);
2064       Объявляет — uint32 GetHandle = GetDerivedDataCacheRef().GetAsynchronous(DeriveAudioData);
2065       Вызывает AsyncLoadingDataFormats.Add(PlatformSpecificFormat, GetHandle)
2067     Иначе
2069       Вызывает UE_LOGF(LogAudio, Error, "Attempt to access the DDC when there is none available on sound '%ls', format = %ls.", *GetFullName(), *PlatformSpecificFormat.ToString())
2072   Ветка препроцессора — #else
```

<a id="sym-1352962"></a>

## USoundWave::IsCompressedDataReady

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2079 · function

```
bool USoundWave::IsCompressedDataReady(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides) const
```

AST · строки 2079–2092

```
2081 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USoundWave::IsCompressedDataReady)
2083 Объявляет — FName PlatformSpecificFormat = GetPlatformSpecificFormat(Format, CompressionOverrides);
2085 Объявляет — const uint32* AsyncHandle = AsyncLoadingDataFormats.Find(PlatformSpecificFormat);
2086 Если (AsyncHandle)
2088   Возвращает GetDerivedDataCacheRef().PollAsynchronousCompletion(*AsyncHandle)
2091 Возвращает true
```

<a id="sym-1352963"></a>

## USoundWave::IsLoadedFromCookedData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2094 · function

```
bool USoundWave::IsLoadedFromCookedData() const
```

AST · строки 2094–2097

```
2096 Возвращает bLoadedFromCookedData
```

<a id="sym-1352964"></a>

## USoundWave::GetCompressedData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2101 · function

```
FByteBulkData * USoundWave::GetCompressedData(FName Format,const FPlatformAudioCookOverrides * CompressionOverrides,const ITargetPlatform * InTargetPlatform)
```

AST с фрагментами · строки 2101–2174

```
2103 Если (IsTemplate() || IsRunningDedicatedServer())
2105   Возвращает nullptr
2108 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USoundWave::GetCompressedData)
2109 Объявляет — FName PlatformSpecificFormat = GetPlatformSpecificFormat(Format, CompressionOverrides);
2111 Объявляет — bool bContainedValidData = GetWorkingSoundWaveData()->CompressedFormatData.Contains(PlatformSpecificFormat);
2112 Объявляет — FByteBulkData* Result = &GetWorkingSoundWaveData()->CompressedFormatData.GetFormat(PlatformSpecificFormat);
2113 Если (!bContainedValidData)
2115   Если (!FPlatformProperties::RequiresCookedData() && GetDerivedDataCache())
2117     Объявляет — TArray<uint8> OutData;
2118     Объявляет — bool bDataWasBuilt = false;
2119     Объявляет — bool bGetSuccessful = false;
2121     Объявляет — uint32* AsyncHandle = nullptr;
2122     Ветка препроцессора — #if WITH_EDITOR
2123       Записывает в AsyncHandle значение AsyncLoadingDataFormats.Find(PlatformSpecificFormat)
2126     Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = AsyncHandle ? SoundWaveCookStats::UsageStats.TimeAsyncWait() : SoundWaveCookStats::UsageStats.TimeSyncWork())
2126     Операция — ;
2128     Ветка препроцессора — #if WITH_EDITOR
2129       Если (AsyncHandle)
2131         Вызывает GetDerivedDataCacheRef().WaitAsynchronousCompletion(*AsyncHandle)
2132         Записывает в bGetSuccessful значение GetDerivedDataCacheRef().GetAsynchronousResults(*AsyncHandle, OutData, &bDataWasBuilt)
2133         Вызывает AsyncLoadingDataFormats.Remove(PlatformSpecificFormat)
2135       Фрагмент с неоднозначным синтаксисом — else
2138     Объявляет — FDerivedAudioDataCompressor* DeriveAudioData = new FDerivedAudioDataCompressor(this, Format, PlatformSpecificFormat, CompressionOverrides, InTargetPlatform);
2139     Записывает в bGetSuccessful значение GetDerivedDataCacheRef().GetSynchronous(DeriveAudioData, OutData, &bDataWasBuilt)
2142     Если (bGetSuccessful)
2144       Вызывает COOK_STAT(Timer.AddHitOrMiss(bDataWasBuilt ? FCookStats::CallStats::EHitOrMiss::Miss : FCookStats::CallStats::EHitOrMiss::Hit, OutData.Num()))
2146       Объявляет — FAudioCookOutputs CookOutput;
2147       Объявляет — FMemoryReader Reader(OutData);
2148       Вызывает ensure(CookOutput.Serialize(Reader))
2150       Вызывает Result->Lock(LOCK_READ_WRITE)
2151       Вызывает FMemory::Memcpy(Result->Realloc(CookOutput.EncodedData.Num()), CookOutput.EncodedData.GetData(), CookOutput.EncodedData.Num())
2152       Вызывает Result->Unlock()
2155   Иначе
2157     Вызывает UE_LOGF(LogAudio, Error, "Attempt to access the DDC when there is none available on sound '%ls', format = %ls. Should have been cooked.", *GetFullName(), *PlatformSpecificFormat.ToString())
2160 Иначе
2165   Ветка препроцессора — #if !WITH_EDITOR
2166     Если (Result->GetBulkDataSize() == 0)
2168       Вызывает UE_LOGF(LogAudio, Warning, "Sound format container returned empty sound! sound '%ls', format = %ls.", *GetFullName(), *PlatformSpecificFormat.ToString())
2172 Вызывает check(Result)
2173 Возвращает Result->GetBulkDataSize() > 0 ? Result : NULL
```

<a id="sym-1352965"></a>

## USoundWave::InvalidateCompressedData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2176 · function

```
void USoundWave::InvalidateCompressedData(bool bFreeResources,bool bRebuildStreamingChunks)
```

AST · строки 2176–2237

```
2178 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USoundWave::InvalidateCompressedData)
2180 Записывает в CompressedDataGuid значение FGuid::NewGuid()
2183 Ветка препроцессора — #if UE_USOUNDWAVE_HOT_RELOADING_ENABLED
2184   Записывает в WorkingSoundWaveData значение MakeShared<FSoundWaveData>(*this)
2185   Вызывает Proxy->Publish(WorkingSoundWaveData)
2188 Ветка препроцессора — #if WITH_EDITOR
2192   Объявляет — const bool bIsRetained = GetWorkingSoundWaveData()->FirstChunk.IsValid();
2193   Ветка препроцессора — #else
2194     Вызывает GetWorkingSoundWaveData()->DiscardZerothChunkData()
2195     Вызывает GetWorkingSoundWaveData()->CompressedFormatData.FlushData()
2196     Вызывает RemoveAudioResource()
2199 Если (bFreeResources)
2201   Вызывает FreeResources(false)
2204 Ветка препроцессора — #if WITH_EDITOR
2205   Если (bFreeResources)
2209     Вызывает FlushAsyncLoadingDataFormats()
2212   Если (bRebuildStreamingChunks)
2214     Вызывает CachePlatformData(true /* bAsyncCache */)
2216     Объявляет — const bool bHasSampleData = !(bIsSourceBus || bProcedural);
2217     Если (bHasSampleData)
2224       Вызывает GetWorkingSoundWaveData()->InitializeDataFromSoundWave(*this)
2227     Обновляет CurrentChunkRevision операцией += с 1
2228     Записывает в GetWorkingSoundWaveData()->CurrentChunkRevision значение CurrentChunkRevision
2232   Если (bIsRetained)
2234     Вызывает RetainCompressedAudio(true)
```

<a id="sym-1352966"></a>

## USoundWave::FlushAsyncLoadingDataFormats

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2240 · function

```
void USoundWave::FlushAsyncLoadingDataFormats()
```

AST · строки 2240–2255

```
2243 Если (GetDerivedDataCache() && AsyncLoadingDataFormats.Num() > 0)
2245   Объявляет — TArray<uint8> OutData;
2246   Цикл — for (auto AsyncLoadIt = AsyncLoadingDataFormats.CreateConstIterator(); AsyncLoadIt; ++AsyncLoadIt)
2248     Объявляет — uint32 AsyncHandle = AsyncLoadIt.Value();
2249     Вызывает GetDerivedDataCacheRef().WaitAsynchronousCompletion(AsyncHandle)
2250     Вызывает GetDerivedDataCacheRef().GetAsynchronousResults(AsyncHandle, OutData)
2253   Вызывает AsyncLoadingDataFormats.Empty()
```

<a id="sym-1352967"></a>

## USoundWave::FlushAudioRenderingCommands

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2257 · function

```
void USoundWave::FlushAudioRenderingCommands() const
```

AST · строки 2257–2276

```
2259 Вызывает check(IsInAudioThread())
2262 Если (GEngine && !GExitPurge)
2264   Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
2265   Если (DeviceManager)
2267     Вызывает DeviceManager->IterateOverAllDevices([](Audio::FDeviceId InDeviceID, FAudioDevice* InDevice) { if (InDevice) { InDevice->FlushAudioRenderingCommands(false /* bPumpSynchronously */); } })
```

<a id="sym-1352968"></a>

## USoundWave::FlushAudioRenderingCommands::__anon569f31b40602

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2268 · function

```
USoundWave::FlushAudioRenderingCommands::__anon569f31b40602(Audio::FDeviceId InDeviceID, FAudioDevice* InDevice)
```

Лямбда AST · строки 2268–2273

```
2267 Захват лямбды — []
2269 Если (InDevice)
2271   Вызывает InDevice->FlushAudioRenderingCommands(false /* bPumpSynchronously */)
```

<a id="sym-1352969"></a>

## USoundWave::HasStreamingChunks

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2279 · function

```
bool USoundWave::HasStreamingChunks() const
```

AST · строки 2279–2286

```
2283 Объявляет — const bool bIsForceInline = (GetLoadingBehavior(false /* bCheckSoundClasses */) == ESoundWaveLoadingBehavior::ForceInline);
2284 Объявляет — const bool bHasChunks = (GetWorkingSoundWaveData()->RunningPlatformData.GetNumChunks() > 0);
2285 Возвращает !bIsForceInline && bHasChunks
```

<a id="sym-1352970"></a>

## USoundWave::PostLoad

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2288 · function

```
void USoundWave::PostLoad()
```

AST · строки 2288–2489

```
2290 Вызывает LLM_SCOPE(ELLMTag::AudioSoundWaves)
2292 Вызывает Super::PostLoad()
2294 Если (GetOutermost()->HasAnyPackageFlags(PKG_ReloadingForCooker))
2296   Завершает вызов без значения
2299 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2301   Если (SourceEffectChain && SourceEffectChain->Chain.Num() > 0 && NumChannels > 2)
2303     Вызывает UE_LOGF(LogAudio, Warning, "Sound Wave '%ls' has defined an effect chain but is not mono or stereo.", *GetName())
2307   Если (RawData.HasPayloadData())
2309     Если (ImportedSampleRate == 0)
2314       Объявляет — TArray<uint8> ImportedRawPCMData;
2315       Объявляет — uint32 OriginalSampleRate = 0;
2316       Объявляет — uint16 ImportedNumChannels = 0;
2317       Если (GetImportedSoundWaveData(ImportedRawPCMData, OriginalSampleRate, ImportedNumChannels))
2319         Записывает в ImportedSampleRate значение OriginalSampleRate
2324   Если (TotalSamples == 0 && ImportedSampleRate != 0)
2326     Записывает в TotalSamples значение Duration * ImportedSampleRate
2330 Записывает в MaxDistance значение ComputeMaxDistance()
2333 Если (this->IsA(USoundSourceBus::StaticClass()) || bProcedural)
2335   Завершает вызов без значения
2338 Вызывает CacheInheritedLoadingBehavior()
2340 Если (FApp::CanEverRenderAudio())
2342   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2343     Если (IsStreaming(nullptr) && FPlatformProperties::SupportsAudioStreaming())
2345       Вызывает CachePlatformData(true /* bAsyncCache */)
2350   Если (!HasAnyFlags(RF_ClassDefaultObject))
2352     Вызывает GetWorkingSoundWaveData()->InitializeDataFromSoundWave(*this)
2355   Объявляет — ESoundWaveLoadingBehavior ActualLoadingBehavior = GetLoadingBehavior();
2356   Вызывает Proxy->InitializeFromWave(*this)
2358   Ветка препроцессора — #if UE_USOUNDWAVE_HOT_RELOADING_ENABLED
2359     Вызывает Proxy->Publish(WorkingSoundWaveData)
2362   Если (ShouldUseStreamCaching())
2364     Ветка препроцессора — #if !WITH_EDITOR
2365       Объявляет — const TIndirectArray<FStreamedAudioChunk>& Chunks = GetWorkingSoundWaveData()->RunningPlatformData.GetChunks();
2368       Объявляет — const bool bIsFirstChunkInlined = Chunks.IsValidIndex(1) ? Chunks[1].BulkData.IsInlined() : false;
2369       Ветка препроцессора — #else
2370         Объявляет — static constexpr bool bIsFirstChunkInlined = false;
2374     Объявляет — const bool bAllowRetaining = !GIsEditor && !DisableRetainingCVar;
2377     Объявляет — const bool bShouldRetainInlinedFirstChunked = bIsFirstChunkInlined && !!bRetainInlinedFirstChunkCVar;
2381     Объявляет — const bool bShouldRetainFirstChunk = bAllowRetaining && (ActualLoadingBehavior == ESoundWaveLoadingBehavior::RetainOnLoad || bShouldRetainInlinedFirstChunked);
2384     Вызывает UE_CLOGF(Audio::MatchesLogFilter(*GetName()), LogAudioTiming, Verbose, "PostLoad: Wave='%ls'\tFormat='%ls'\tLooping=%ls\tChunk1(Retain=%ls,Inlined=%ls),LB=%ls", *GetFName().ToString(), *GetRuntimeFormat().ToString(), ToCStr(LexToString(bLooping)), ToCStr(LexToString(bShouldRetainFirstChunk)), ToCStr(LexToString(bIsFirstChunkInlined)), Audio::ShortEnumString(EnumToString(ActualLoadingBehavior)) )
2393     Если (bShouldRetainFirstChunk)
2395       Вызывает RetainCompressedAudio(false)
2397     Иначе
2400       Вызывает ReleaseCompressedAudio()
2402       Объявляет — bool bShouldPrime = (ActualLoadingBehavior == ESoundWaveLoadingBehavior::PrimeOnLoad);
2403       Обновляет bShouldPrime операцией |= с (GIsEditor && (ActualLoadingBehavior == ESoundWaveLoadingBehavior::RetainOnLoad))
2405       Если (bShouldPrime)
2407         Объявляет — const bool bHasMultipleChunks = GetNumChunks() > 1;
2408         Если (bHasMultipleChunks)
2410           Вызывает IStreamingManager::Get().GetAudioStreamingManager().RequestChunk(GetWorkingSoundWaveData(), 1, [](EAudioChunkLoadResult) {})
2416     Если (DisableRetainingCVar)
2418       Вызывает ReleaseCompressedAudio()
2421     Если (!GIsEditor)
2424       Записывает в bStreaming значение IsStreaming(nullptr)
2431 Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
2432 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2433   Объявляет — const bool bShouldLoadCompressedData = !(bLoadedFromCookedData && IsRunningCommandlet());
2434   Ветка препроцессора — #else
2435     Объявляет — const bool bShouldLoadCompressedData = true;
2438 Если (TPM && bShouldLoadCompressedData && !IsStreaming(nullptr))
2440   Объявляет — const TArray<ITargetPlatform*>& Platforms = TPM->GetActiveTargetPlatforms();
2442   Перебор — for (const ITargetPlatform* Platform : Platforms)
2444     Если (Platform->AllowAudioVisualData())
2446       Вызывает BeginGetCompressedData(Platform->GetWaveFormat(this), FPlatformCompressionUtilities::GetCookOverrides(*Platform->IniPlatformName()), Platform)
2454 Если (!GIsEditor && !IsTemplate(RF_ClassDefaultObject) && GEngine)
2456   Объявляет — FAudioDevice* AudioDevice = GEngine->GetMainAudioDeviceRaw();
2457   Если (AudioDevice)
2460     Вызывает AudioDevice->Precache(this, false, false, false)
2465 Если (FApp::CanEverRenderAudio() && IsStreaming(nullptr) && FPlatformProperties::SupportsAudioStreaming())
2469   Вызывает LoadZerothChunk()
2472 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2473   Если (!SourceFilePath_DEPRECATED.IsEmpty() && AssetImportData)
2475     Объявляет — FAssetImportInfo Info;
2476     Вызывает Info.Insert(FAssetImportInfo::FSourceFile(SourceFilePath_DEPRECATED))
2477     Записывает в AssetImportData->SourceData значение MoveTemp(Info)
2482 Ветка препроцессора — #if WITH_EDITOR
2483   Записывает в bNeedsThumbnailGeneration значение true
2486 Вызывает INC_FLOAT_STAT_BY(STAT_AudioBufferTime, Duration)
2487 Вызывает INC_FLOAT_STAT_BY(STAT_AudioBufferTimeChannels, NumChannels * Duration)
```

<a id="sym-1352971"></a>

## USoundWave::PostLoad::__anon569f31b40702

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2410 · function

```
USoundWave::PostLoad::__anon569f31b40702(EAudioChunkLoadResult)
```

Лямбда AST · строки 2410–2410

```
2410 Захват лямбды — []
2410 Пустое тело функции.
```

<a id="sym-1352972"></a>

## USoundWave::LoadZerothChunk

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2491 · function

```
bool USoundWave::LoadZerothChunk()
```

AST · строки 2491–2524

```
2493 Если (!ShouldUseStreamCaching())
2495   Возвращает true
2498 Ветка препроцессора — #if WITH_EDITOR
2501   Вызывает CachePlatformData(true /* bAsyncCache */)
2503   Ветка препроцессора — #else // WITH_EDITO
2505     Если (GetWorkingSoundWaveData()->ZerothChunkData.GetView().Num() > 0)
2507       Возвращает true
2510     Если (GetWorkingSoundWaveData()->RunningPlatformData.Chunks.Num() <= 0)
2512       Возвращает false
2516     Объявляет — FStreamedAudioChunk& ZerothChunk = GetWorkingSoundWaveData()->RunningPlatformData.Chunks[0];
2518     Вызывает UE_CLOGF(ZerothChunk.BulkData.GetBulkDataSize() != ZerothChunk.DataSize, LogAudio, Warning, "Bulk data serialized out had a mismatched size with the DataSize field. Soundwave: %ls Bulk Data Reported Size: %d Bulk Data Actual Size: %lld", *GetFullName(), ZerothChunk.DataSize, ZerothChunk.BulkData.GetBulkDataSize())
2520     Записывает в GetWorkingSoundWaveData()->ZerothChunkData значение ZerothChunk.BulkData.GetCopyAsBuffer(ZerothChunk.AudioDataSize, true)
2523 Возвращает true
```

<a id="sym-1352973"></a>

## USoundWave::GetNumChunks

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2526 · function

```
uint32 USoundWave::GetNumChunks() const
```

AST · строки 2526–2529

```
2528 Возвращает GetWorkingSoundWaveData()->RunningPlatformData.GetNumChunks()
```

<a id="sym-1352974"></a>

## USoundWave::GetSizeOfChunk

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2531 · function

```
uint32 USoundWave::GetSizeOfChunk(uint32 ChunkIndex) const
```

AST · строки 2531–2536

```
2533 Вызывает check(ChunkIndex < GetNumChunks())
2535 Возвращает GetWorkingSoundWaveData()->RunningPlatformData.GetChunks()[ChunkIndex].AudioDataSize
```

<a id="sym-1352975"></a>

## USoundWave::GetChunkSizeStats

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2538 · function

```
void USoundWave::GetChunkSizeStats(uint32 & OutTotalBytesOfAudioData,uint32 & OutMaxChunkBytesOfAudioData) const
```

AST · строки 2538–2549

```
2540 Записывает в OutTotalBytesOfAudioData значение 0
2541 Записывает в OutMaxChunkBytesOfAudioData значение 0
2544 Перебор — for (const FStreamedAudioChunk& Chunk : GetWorkingSoundWaveData()->RunningPlatformData.GetChunks())
2546   Обновляет OutTotalBytesOfAudioData операцией += с Chunk.AudioDataSize
2547   Записывает в OutMaxChunkBytesOfAudioData значение FMath::Max((uint32)Chunk.AudioDataSize, OutMaxChunkBytesOfAudioData)
```

<a id="sym-1352976"></a>

## USoundWave::BeginDestroy

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2551 · function

```
void USoundWave::BeginDestroy()
```

AST · строки 2551–2575

```
2553 Вызывает Super::BeginDestroy()
2556 Объявляет — UE::TUniqueLock Lock(SourcesPlayingCs);
2557 Объявляет — int32 CurrNumSourcesPlaying = SourcesPlaying.Num();
2559 Цикл — for (int32 i = CurrNumSourcesPlaying - 1; i >= 0; --i)
2561   Объявляет — ISoundWaveClient* SoundWaveClientPtr = SourcesPlaying[i];
2563   Если (SoundWaveClientPtr && SoundWaveClientPtr->OnBeginDestroy(this))
2566     Вызывает SourcesPlaying.RemoveAtSwap(i, EAllowShrinking::No)
2571 Ветка препроцессора — #if WITH_EDITOR
2573   Вызывает FlushAsyncLoadingDataFormats()
```

<a id="sym-1352977"></a>

## USoundWave::InitAudioResource

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2577 · function

```
void USoundWave::InitAudioResource(FByteBulkData & CompressedData)
```

AST · строки 2577–2638

```
2579 Вызывает LLM_SCOPE(ELLMTag::AudioSoundWaves)
2582 Если (!GetWorkingSoundWaveData()->ResourceSize)
2585   Записывает в GetWorkingSoundWaveData()->ResourceSize значение CompressedData.GetBulkDataSize()
2586   Если (GetWorkingSoundWaveData()->ResourceSize > 0)
2588     Ветка препроцессора — #if WITH_EDITOR
2589       Объявляет — uint8* TempDataPtr = nullptr;
2590       Вызывает CompressedData.GetCopy((void**)&TempDataPtr, true)
2591       Вызывает GetWorkingSoundWaveData()->ResourceData.Reset(TempDataPtr, GetWorkingSoundWaveData()->ResourceSize)
2592       Ветка препроцессора — #else
2593         Если (GetWorkingSoundWaveData()->ResourceData.GetView().GetData())
2595           Вызывает UE_LOGF(LogAudio, Display, "Soundwave '%ls' Has already had InitAudioResource() called, and taken ownership of it's compressed data." , *GetFullName())
2597           Завершает вызов без значения
2599         Иначе
2603         Объявляет — uint8* TempDataPtr = nullptr;
2604         Если (CompressedData.IsDataMemoryMapped())
2606           Вызывает CompressedData.GetCopy((void**)&TempDataPtr, false)
2608         Иначе
2610           Объявляет — FOwnedBulkDataPtr* OwnedBulkDataPtr = CompressedData.StealFileMapping();
2611           Записывает в TempDataPtr значение (uint8*)(OwnedBulkDataPtr)->GetPointer()
2613         Вызывает GetWorkingSoundWaveData()->ResourceData.Reset(TempDataPtr, GetWorkingSoundWaveData()->ResourceSize)
2614         Если (!TempDataPtr)
2616           Вызывает UE_LOGF(LogAudio, Error, "Soundwave '%ls' was not loaded when it should have been, forcing a sync load.", *GetFullName())
2618           Вызывает CompressedData.ForceBulkDataResident()
2619           Если (CompressedData.IsDataMemoryMapped())
2621             Вызывает CompressedData.GetCopy((void**)&TempDataPtr, false)
2623           Иначе
2625             Объявляет — FOwnedBulkDataPtr* OwnedBulkDataPtr = CompressedData.StealFileMapping();
2626             Записывает в TempDataPtr значение (uint8*)(OwnedBulkDataPtr)->GetPointer()
2629           Вызывает GetWorkingSoundWaveData()->ResourceData.Reset(TempDataPtr, GetWorkingSoundWaveData()->ResourceSize)
2630           Если (!TempDataPtr)
2632             Вызывает UE_LOGF(LogAudio, Fatal, "Soundwave '%ls' failed to load even after forcing a sync load.", *GetFullName())
```

<a id="sym-1352978"></a>

## USoundWave::InitAudioResource

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2640 · function

```
bool USoundWave::InitAudioResource(FName Format)
```

AST · строки 2640–2670

```
2642 Вызывает LLM_SCOPE(ELLMTag::AudioSoundWaves)
2645 Если (!GetWorkingSoundWaveData()->ResourceSize && (!FPlatformProperties::SupportsAudioStreaming() || !IsStreaming(nullptr)))
2647   Объявляет — FByteBulkData* Bulk = GetCompressedData(Format, GetPlatformCompressionOverridesForCurrentPlatform());
2648   Если (Bulk)
2650     Ветка препроцессора — #if WITH_EDITOR
2651       Записывает в GetWorkingSoundWaveData()->ResourceSize значение Bulk->GetBulkDataSize()
2652       Вызывает check(GetWorkingSoundWaveData()->ResourceSize > 0)
2654       Объявляет — uint8* TempDataPtr = nullptr;
2655       Вызывает Bulk->GetCopy((void**)&TempDataPtr, true)
2656       Вызывает GetWorkingSoundWaveData()->ResourceData.Reset(TempDataPtr, GetWorkingSoundWaveData()->ResourceSize)
2658       Ветка препроцессора — #else
2659         Вызывает InitAudioResource(*Bulk)
2660         Вызывает check(GetWorkingSoundWaveData()->ResourceSize > 0)
2663   Иначе
2665     Вызывает UE_LOGF(LogAudio, Warning, "Soundwave: %ls doesn't have compressed data! Format = %ls", *GetName(), *WriteToString<64>(Format))
2669 Возвращает GetWorkingSoundWaveData()->ResourceSize > 0
```

<a id="sym-1352979"></a>

## USoundWave::RemoveAudioResource

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2672 · function

```
void USoundWave::RemoveAudioResource()
```

AST · строки 2672–2676

```
2674 Записывает в GetWorkingSoundWaveData()->ResourceSize значение 0
2675 Вызывает GetWorkingSoundWaveData()->ResourceData.Empty()
```

<a id="sym-1352980"></a>

## USoundWave::InvalidateSoundWaveIfNeccessary

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2680 · function

```
void USoundWave::InvalidateSoundWaveIfNeccessary()
```

AST · строки 2680–2694

```
2682 Если (bProcedural)
2684   Завершает вызов без значения
2688 Объявляет — int32 SampleRateOverride = (int32)GetSampleRateForCurrentPlatform();
2689 Если (SampleRate != SampleRateOverride)
2691   Вызывает InvalidateCompressedData(true)
2692   Записывает в SampleRate значение SampleRateOverride
```

<a id="sym-1352981"></a>

## USoundWave::PreSave

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2696 · function

```
void USoundWave::PreSave(FObjectPreSaveContext InSaveContext)
```

AST · строки 2696–2704

```
2698 Если (InSaveContext.IsCooking())
2701   Вызывает GetOwnerLoadingBehavior(InSaveContext.GetTargetPlatform())
2703 Вызывает Super::PreSave(InSaveContext)
```

<a id="sym-1352982"></a>

## USoundWave::OnCookEvent

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2706 · function

```
void USoundWave::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

AST · строки 2706–2715

```
2708 Вызывает Super::OnCookEvent(CookEvent, CookContext)
2709 Если (CookEvent == UE::Cook::ECookEvent::PlatformCookDependencies && CookContext.IsCooking())
2712   Вызывает GetOwnerLoadingBehavior(CookContext.GetTargetPlatform())
2713   Вызывает UE::SoundWaveLoadingUtil::Private::RecordSoundWaveLoadingBehaviorDependenciesForCook(CookContext, this)
```

<a id="sym-1352983"></a>

## USoundWave::GetOwnerLoadingBehavior

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2717 · function

```
ISoundWaveLoadingBehaviorUtil::FClassData USoundWave::GetOwnerLoadingBehavior(const ITargetPlatform * InTargetPlatform) const
```

AST · строки 2717–2741

```
2720 Объявляет — const FName PlatformName = InTargetPlatform ? *InTargetPlatform->PlatformName() : FName();
2723 Объявляет — FScopeLock Lock(&OwnerLoadingBehaviorCacheCS);
2726 Если (const ISoundWaveLoadingBehaviorUtil::FClassData* Cached = OwnerLoadingBehaviorCache.Find(PlatformName))
2728   Возвращает *Cached
2732 Если (const ISoundWaveLoadingBehaviorUtil* Util = ISoundWaveLoadingBehaviorUtil::Get())
2734   Объявляет — const ISoundWaveLoadingBehaviorUtil::FClassData Data = Util->FindOwningLoadingBehavior(this, InTargetPlatform);
2735   Вызывает OwnerLoadingBehaviorCache.Add(PlatformName, Data)
2736   Возвращает Data
2740 Возвращает {}
```

<a id="sym-1352984"></a>

## USoundWave::GetCuePointsScaledForSampleRate

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2743 · function

```
TArray<FSoundWaveCuePoint> USoundWave::GetCuePointsScaledForSampleRate(const float InSampleRate) const
```

AST · строки 2743–2763

```
2745 Объявляет — TArray<FSoundWaveCuePoint> CuePointsScaled;
2747 Выбор ветви — switch (CuePointOrigin)
2749   Ветка ESoundWaveCuePointOrigin::WaveFile
2750     Записывает в CuePointsScaled значение CuePoints
2751     Выходит из ближайшего цикла или switch — break;
2752   Ветка ESoundWaveCuePointOrigin::MarkerTransformation
2753     Записывает в CuePointsScaled значение GetWaveformTransformationInfo().AllCuePointsRelativeToStartTime
2754     Выходит из ближайшего цикла или switch — break;
2755   Ветка default
2756     Записывает в CuePointsScaled значение CuePoints
2757     Выходит из ближайшего цикла или switch — break;
2760 Вызывает ScaleCuePointsForSampleRate(InSampleRate, CuePointsScaled)
2762 Возвращает CuePointsScaled
```

<a id="sym-1352985"></a>

## USoundWave::ScaleCuePointsForSampleRate

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2765 · function

```
void USoundWave::ScaleCuePointsForSampleRate(const float InSampleRate,TArray<FSoundWaveCuePoint> & InOutCuePoints) const
```

AST · строки 2765–2794

```
2767 Если (InOutCuePoints.IsEmpty() || InSampleRate <= 0.0f)
2769   Завершает вызов без значения
2776 Если (ImportedSampleRate <= 0)
2778   Завершает вызов без значения
2781 Объявляет — float ResampleRatio = -1.0f;
2782 Если (!FMath::IsNearlyEqual(InSampleRate, ImportedSampleRate))
2784   Записывает в ResampleRatio значение InSampleRate / (float)ImportedSampleRate
2787 Если (ResampleRatio > 0.0f)
2789   Перебор — for (FSoundWaveCuePoint& CuePoint : InOutCuePoints)
2791     Вызывает CuePoint.ScaleFrameValues(ResampleRatio)
```

<a id="sym-1352986"></a>

## USoundWave::GetSampleRateForTargetPlatform

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2797 · function

```
float USoundWave::GetSampleRateForTargetPlatform(const ITargetPlatform * TargetPlatform)
```

AST · строки 2797–2808

```
2799 Объявляет — const FPlatformAudioCookOverrides* Overrides = FPlatformCompressionUtilities::GetCookOverrides(*TargetPlatform->IniPlatformName());
2800 Если (Overrides)
2802   Возвращает GetSampleRateForCompressionOverrides(Overrides)
2804 Иначе
2806   Возвращает -1.0f
```

<a id="sym-1352987"></a>

## USoundWave::GetSizeOfFirstAudioChunkInSeconds

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2812 · function

```
float USoundWave::GetSizeOfFirstAudioChunkInSeconds(const ITargetPlatform * InPlatform) const
```

AST · строки 2812–2872

```
2814 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2816   Вызывает ensure(InPlatform)
2821   Если (GetWorkingSoundWaveData()->LoadingBehavior == ESoundWaveLoadingBehavior::Uninitialized)
2823     Вызывает CacheInheritedLoadingBehavior()
2830   Объявляет — ISoundWaveLoadingBehaviorUtil::FClassData Behavior;
2831   Если (LoadingBehavior != ESoundWaveLoadingBehavior::Inherited)
2833     Записывает в Behavior.LoadingBehavior значение LoadingBehavior
2834     Записывает в Behavior.LengthOfFirstChunkInSeconds значение SizeOfFirstAudioChunkInSeconds
2836   Иначе
2838     Записывает в Behavior значение GetOwnerLoadingBehavior(InPlatform)
2842   Если (Behavior.LoadingBehavior == ESoundWaveLoadingBehavior::Uninitialized)
2844     Записывает в Behavior.LoadingBehavior значение GetWorkingSoundWaveData()->LoadingBehavior
2845     Записывает в Behavior.LengthOfFirstChunkInSeconds значение GetWorkingSoundWaveData()->SizeOfFirstAudioChunkInSeconds
2849   Если (Behavior.LoadingBehavior == ESoundWaveLoadingBehavior::RetainOnLoad || Behavior.LoadingBehavior == ESoundWaveLoadingBehavior::PrimeOnLoad)
2853     Объявляет — const FName PlatformName = InPlatform ? InPlatform->GetPlatformInfo().IniPlatformName : FName();
2854     Объявляет — const float PlatformSize = Behavior.LengthOfFirstChunkInSeconds.GetValueForPlatform(PlatformName);
2856     Если (PlatformSize > 0)
2858       Возвращает PlatformSize
2862     Если (const FPlatformAudioCookOverrides* CompressionOverrides = FPlatformCompressionUtilities::GetCookOverrides(*PlatformName.ToString()))
2864       Возвращает CompressionOverrides->LengthOfFirstAudioChunkInSecs
2871 Возвращает 0.f
```

<a id="sym-1352988"></a>

## USoundWave::LogBakedData

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2876 · function

```
void USoundWave::LogBakedData()
```

AST · строки 2876–2952

```
2878 Объявляет — const FString AnalysisPathName = *(FPaths::ProjectLogDir() + TEXT("BakedAudioAnalysisData/"));
2879 Вызывает IFileManager::Get().MakeDirectory(*AnalysisPathName)
2881 Объявляет — FString SoundWaveName = FString::Printf(TEXT("%s.%s"), *FDateTime::Now().ToString(TEXT("%d-%H.%M.%S")), *GetName());
2883 Если (CookedEnvelopeTimeData.Num())
2885   Объявляет — FString EnvelopeFileName = FString::Printf(TEXT("%s.envelope.csv"), *SoundWaveName);
2886   Объявляет — FString FilenameFull = AnalysisPathName + EnvelopeFileName;
2888   Объявляет — FArchive* FileAr = IFileManager::Get().CreateDebugFileWriter(*FilenameFull);
2889   Объявляет — FOutputDeviceArchiveWrapper* FileArWrapper = new FOutputDeviceArchiveWrapper(FileAr);
2890   Объявляет — FOutputDevice* ReportAr = FileArWrapper;
2892   Вызывает ReportAr->Log(TEXT("TimeStamp (Sec),Amplitude"))
2894   Перебор — for (const FSoundWaveEnvelopeTimeData& EnvTimeData : CookedEnvelopeTimeData)
2896     Вызывает ReportAr->Logf(TEXT("%.4f,%.4f"), EnvTimeData.TimeSec, EnvTimeData.Amplitude)
2900   Вызывает FileArWrapper->TearDown()
2901   Операция — delete FileArWrapper
2902   Операция — delete FileAr
2905 Если (CookedSpectralTimeData.Num())
2907   Объявляет — FString AnalysisFileName = FString::Printf(TEXT("%s.spectral.csv"), *SoundWaveName);
2908   Объявляет — FString FilenameFull = AnalysisPathName + AnalysisFileName;
2910   Объявляет — FArchive* FileAr = IFileManager::Get().CreateDebugFileWriter(*FilenameFull);
2911   Объявляет — FOutputDeviceArchiveWrapper* FileArWrapper = new FOutputDeviceArchiveWrapper(FileAr);
2912   Объявляет — FOutputDevice* ReportAr = FileArWrapper;
2915   Объявляет — FString ScratchString;
2916   Вызывает ScratchString.Append(TEXT("Time Stamp (Sec),"))
2918   Цикл — for (int32 i = 0; i < FrequenciesToAnalyze.Num(); ++i)
2920     Вызывает ScratchString.Append(FString::Printf(TEXT("%.2f Hz"), FrequenciesToAnalyze[i]))
2921     Если (i != FrequenciesToAnalyze.Num() - 1)
2923       Вызывает ScratchString.Append(TEXT(","))
2927   Вызывает ReportAr->Log(ScratchString)
2929   Перебор — for (const FSoundWaveSpectralTimeData& SpectralTimeData : CookedSpectralTimeData)
2931     Вызывает ScratchString.Reset()
2932     Вызывает ScratchString.Append(FString::Printf(TEXT("%.4f,"), SpectralTimeData.TimeSec))
2934     Цикл — for (int32 i = 0; i < SpectralTimeData.Data.Num(); ++i)
2936       Вызывает ScratchString.Append(FString::Printf(TEXT("%.4f"), SpectralTimeData.Data[i].Magnitude))
2937       Если (i != SpectralTimeData.Data.Num() - 1)
2939         Вызывает ScratchString.Append(TEXT(","))
2943     Вызывает ReportAr->Log(*ScratchString)
2947   Вызывает FileArWrapper->TearDown()
2948   Операция — delete FileArWrapper
2949   Операция — delete FileAr
```

<a id="sym-1352989"></a>

## AnyFFTAnalysisPropertiesChanged

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2954 · function

```
bool AnyFFTAnalysisPropertiesChanged(const FName & PropertyName)
```

AST · строки 2954–2972

```
2957 Объявляет — static FName OverrideSoundName = GET_MEMBER_NAME_CHECKED(USoundWave, OverrideSoundToUseForAnalysis);
2958 Объявляет — static FName EnableFFTAnalysisFName = GET_MEMBER_NAME_CHECKED(USoundWave, bEnableBakedFFTAnalysis);
2959 Объявляет — static FName FFTSizeFName = GET_MEMBER_NAME_CHECKED(USoundWave, FFTSize);
2960 Объявляет — static FName FFTAnalysisFrameSizeFName = GET_MEMBER_NAME_CHECKED(USoundWave, FFTAnalysisFrameSize);
2961 Объявляет — static FName FrequenciesToAnalyzeFName = GET_MEMBER_NAME_CHECKED(USoundWave, FrequenciesToAnalyze);
2962 Объявляет — static FName FFTAnalysisAttackTimeFName = GET_MEMBER_NAME_CHECKED(USoundWave, FFTAnalysisAttackTime);
2963 Объявляет — static FName FFTAnalysisReleaseTimeFName = GET_MEMBER_NAME_CHECKED(USoundWave, FFTAnalysisReleaseTime);
2965 Возвращает PropertyName == OverrideSoundName || PropertyName == EnableFFTAnalysisFName || PropertyName == FFTSizeFName || PropertyName == FFTAnalysisFrameSizeFName || PropertyName == FrequenciesToAnalyzeFName || PropertyName == FFTAnalysisAttackTimeFName || PropertyName == FFTAnalysisReleaseTimeFName
```

<a id="sym-1352990"></a>

## AnyEnvelopeAnalysisPropertiesChanged

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2974 · function

```
bool AnyEnvelopeAnalysisPropertiesChanged(const FName & PropertyName)
```

AST · строки 2974–2989

```
2977 Объявляет — static FName OverrideSoundName = GET_MEMBER_NAME_CHECKED(USoundWave, OverrideSoundToUseForAnalysis);
2978 Объявляет — static FName EnableAmplitudeEnvelopeAnalysisFName = GET_MEMBER_NAME_CHECKED(USoundWave, bEnableAmplitudeEnvelopeAnalysis);
2979 Объявляет — static FName EnvelopeFollowerFrameSizeFName = GET_MEMBER_NAME_CHECKED(USoundWave, EnvelopeFollowerFrameSize);
2980 Объявляет — static FName EnvelopeFollowerAttackTimeFName = GET_MEMBER_NAME_CHECKED(USoundWave, EnvelopeFollowerAttackTime);
2981 Объявляет — static FName EnvelopeFollowerReleaseTimeFName = GET_MEMBER_NAME_CHECKED(USoundWave, EnvelopeFollowerReleaseTime);
2983 Возвращает PropertyName == OverrideSoundName || PropertyName == EnableAmplitudeEnvelopeAnalysisFName || PropertyName == EnvelopeFollowerFrameSizeFName || PropertyName == EnvelopeFollowerAttackTimeFName || PropertyName == EnvelopeFollowerReleaseTimeFName
```

<a id="sym-1352991"></a>

## USoundWave::BakeFFTAnalysis

Source/Runtime/Engine/Private/SoundWave.cpp, строка 2991 · function

```
void USoundWave::BakeFFTAnalysis()
```

AST с фрагментами · строки 2991–3193

```
2994 Вызывает CookedSpectralTimeData.Reset()
2997 Если (bEnableBakedFFTAnalysis)
3000   Если (!FrequenciesToAnalyze.Num())
3002     Вызывает UE_LOGF(LogAudio, Warning, "Soundwave '%ls' had baked FFT analysis enabled without specifying any frequencies to analyze.", *GetFullName())
3003     Завершает вызов без значения
3006   Если (ChannelSizes.Num() > 0)
3008     Вызывает UE_LOGF(LogAudio, Warning, "Soundwave '%ls' has multi-channel audio (channels greater than 2). Baking FFT analysis is not currently supported for this yet.", *GetFullName())
3009     Завершает вызов без значения
3013   Объявляет — TArray<uint8> RawImportedWaveData;
3014   Объявляет — uint32 RawDataSampleRate = 0;
3015   Объявляет — uint16 RawDataNumChannels = 0;
3017   Объявляет — USoundWave* SoundWaveToUseForAnalysis = this;
3018   Если (OverrideSoundToUseForAnalysis)
3020     Записывает в SoundWaveToUseForAnalysis значение OverrideSoundToUseForAnalysis
3023   Если (!SoundWaveToUseForAnalysis->GetImportedSoundWaveData(RawImportedWaveData, RawDataSampleRate, RawDataNumChannels))
3025     Завершает вызов без значения
3028   Если (RawDataSampleRate == 0 || RawDataNumChannels == 0)
3030     Вызывает UE_LOGF(LogAudio, Error, "Failed to parse the raw imported data for '%ls' for baked FFT analysis.", *GetFullName())
3031     Завершает вызов без значения
3034   Объявляет — const uint32 NumFrames = (RawImportedWaveData.Num() / sizeof(int16)) / RawDataNumChannels;
3035   Объявляет — int16* InputData = (int16*)RawImportedWaveData.GetData();
3037   Объявляет — Audio::FSpectrumAnalyzerSettings SpectrumAnalyzerSettings;
3038   Выбор ветви — switch (FFTSize)
3040     Ветка ESoundWaveFFTSize::VerySmall_64
3041       Записывает в SpectrumAnalyzerSettings.FFTSize значение Audio::FSpectrumAnalyzerSettings::EFFTSize::Min_64
3042       Выходит из ближайшего цикла или switch — break;
3044     Ветка ESoundWaveFFTSize::Small_256
3045       Записывает в SpectrumAnalyzerSettings.FFTSize значение Audio::FSpectrumAnalyzerSettings::EFFTSize::Small_256
3046       Выходит из ближайшего цикла или switch — break;
3048     Ветка default
3049     Ветка ESoundWaveFFTSize::Medium_512
3050       Записывает в SpectrumAnalyzerSettings.FFTSize значение Audio::FSpectrumAnalyzerSettings::EFFTSize::Medium_512
3051       Выходит из ближайшего цикла или switch — break;
3053     Ветка ESoundWaveFFTSize::Large_1024
3054       Записывает в SpectrumAnalyzerSettings.FFTSize значение Audio::FSpectrumAnalyzerSettings::EFFTSize::Large_1024
3055       Выходит из ближайшего цикла или switch — break;
3057     Ветка ESoundWaveFFTSize::VeryLarge_2048
3058       Записывает в SpectrumAnalyzerSettings.FFTSize значение Audio::FSpectrumAnalyzerSettings::EFFTSize::VeryLarge_2048
3059       Выходит из ближайшего цикла или switch — break;
3064   Объявляет — Audio::FInlineEnvelopeFollowerInitParams EnvelopeFollowerInitParams;
3065   Записывает в EnvelopeFollowerInitParams.SampleRate значение static_cast<float>(RawDataSampleRate) / static_cast<float>(FMath::Max(1, FFTAnalysisFrameSize))
3066   Записывает в EnvelopeFollowerInitParams.AttackTimeMsec значение static_cast<float>(FFTAnalysisAttackTime)
3067   Записывает в EnvelopeFollowerInitParams.ReleaseTimeMsec значение static_cast<float>(FFTAnalysisReleaseTime)
3069   Объявляет — TArray<Audio::FInlineEnvelopeFollower> SpectralEnvelopeFollowers;
3070   Цикл — for (int32 i = 0; i < FrequenciesToAnalyze.Num(); i++)
3072     Вызывает SpectralEnvelopeFollowers.Emplace(EnvelopeFollowerInitParams)
3076   Объявляет — Audio::FSpectrumAnalyzer SpectrumAnalyzer(SpectrumAnalyzerSettings, (float)RawDataSampleRate);
3079   Объявляет — Audio::FAlignedFloatBuffer AnalysisData;
3080   Вызывает check(FFTAnalysisFrameSize > 256)
3081   Вызывает AnalysisData.Reserve(FFTAnalysisFrameSize)
3083   Объявляет — float MaximumMagnitude = 0.0f;
3084   Цикл — for (uint32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
3087     Объявляет — float SampleValue = 0.0f;
3088     Цикл — for (uint16 ChannelIndex = 0; ChannelIndex < RawDataNumChannels; ++ChannelIndex)
3090       Обновляет SampleValue операцией += с (float)InputData[(FrameIndex * RawDataNumChannels) + ChannelIndex] / 32767.0f
3092     Обновляет SampleValue операцией /= с RawDataNumChannels
3095     Вызывает AnalysisData.Add(SampleValue)
3098     Если (AnalysisData.Num() == FFTAnalysisFrameSize)
3100       Вызывает SpectrumAnalyzer.PushAudio(AnalysisData.GetData(), AnalysisData.Num())
3103       Вызывает SpectrumAnalyzer.PerformAnalysisIfPossible(true)
3105       Объявляет — FSoundWaveSpectralTimeData NewData;
3108       Вызывает SpectrumAnalyzer.LockOutputBuffer()
3111       Цикл — for (int32 Index = 0; Index < FrequenciesToAnalyze.Num(); ++Index)
3113         Объявляет — float Frequency = FrequenciesToAnalyze[Index];
3114         Объявляет — FSoundWaveSpectralDataEntry DataEntry;
3115         Записывает в DataEntry.Magnitude значение SpectrumAnalyzer.GetMagnitudeForFrequency(Frequency)
3118         Записывает в DataEntry.Magnitude значение SpectralEnvelopeFollowers[Index].ProcessSample(DataEntry.Magnitude)
3121         Если (DataEntry.Magnitude > MaximumMagnitude)
3123           Записывает в MaximumMagnitude значение DataEntry.Magnitude
3126         Вызывает NewData.Data.Add(DataEntry)
3129       Вызывает SpectrumAnalyzer.UnlockOutputBuffer()
3132       Записывает в NewData.TimeSec значение FMath::Max((float)(FrameIndex - FFTAnalysisFrameSize + 1) / RawDataSampleRate, 0.0f)
3162       Вызывает CookedSpectralTimeData.Add(NewData)
3164       Вызывает AnalysisData.Reset()
3169   Операция — struct FSortSpectralDataByTime { FORCEINLINE bool operator()(const FSoundWaveSpectralTimeData& A, const FSoundWaveSpectralTimeData& B) const { return A.TimeSec < B.TimeSec; } }
3177   Вызывает CookedSpectralTimeData.Sort(FSortSpectralDataByTime())
3180   Если (MaximumMagnitude > 0.0f)
3183     Перебор — for (FSoundWaveSpectralTimeData& SpectralTimeData : CookedSpectralTimeData)
3185       Перебор — for (FSoundWaveSpectralDataEntry& DataEntry : SpectralTimeData.Data)
3187         Записывает в DataEntry.NormalizedMagnitude значение DataEntry.Magnitude / MaximumMagnitude
```

<a id="sym-1352992"></a>

## USoundWave::BakeFFTAnalysis::FSortSpectralDataByTime::operator ()

Source/Runtime/Engine/Private/SoundWave.cpp, строка 3171 · function

```
bool USoundWave::BakeFFTAnalysis::FSortSpectralDataByTime::operator ()(const FSoundWaveSpectralTimeData & A,const FSoundWaveSpectralTimeData & B) const
```

Результат определяет оператор < для левого операнда A.TimeSec и правого операнда B.TimeSec.

AST · строки 3171–3174

```
3173 Возвращает A.TimeSec < B.TimeSec
```

<a id="sym-1352993"></a>

## USoundWave::BakeEnvelopeAnalysis

Source/Runtime/Engine/Private/SoundWave.cpp, строка 3195 · function

```
void USoundWave::BakeEnvelopeAnalysis()
```

AST · строки 3195–3265

```
3198 Вызывает CookedEnvelopeTimeData.Reset()
3201 Если (bEnableAmplitudeEnvelopeAnalysis)
3203   Если (ChannelSizes.Num() > 0)
3205     Вызывает UE_LOGF(LogAudio, Warning, "Soundwave '%ls' has multi-channel audio (channels greater than 2). Baking envelope analysis is not currently supported for this yet.", *GetFullName())
3206     Завершает вызов без значения
3210   Объявляет — TArray<uint8> RawImportedWaveData;
3211   Объявляет — uint32 RawDataSampleRate = 0;
3212   Объявляет — uint16 RawDataNumChannels = 0;
3214   Объявляет — USoundWave* SoundWaveToUseForAnalysis = this;
3215   Если (OverrideSoundToUseForAnalysis)
3217     Записывает в SoundWaveToUseForAnalysis значение OverrideSoundToUseForAnalysis
3220   Если (!SoundWaveToUseForAnalysis->GetImportedSoundWaveData(RawImportedWaveData, RawDataSampleRate, RawDataNumChannels))
3222     Завершает вызов без значения
3225   Если (RawDataSampleRate == 0 || RawDataNumChannels == 0)
3227     Вызывает UE_LOGF(LogAudio, Error, "Failed to parse the raw imported data for '%ls' for baked FFT analysis.", *GetFullName())
3228     Завершает вызов без значения
3231   Объявляет — const uint32 NumFrames = (RawImportedWaveData.Num() / sizeof(int16)) / RawDataNumChannels;
3232   Объявляет — int16* InputData = (int16*)RawImportedWaveData.GetData();
3234   Объявляет — Audio::FInlineEnvelopeFollowerInitParams EnvelopeFollowerInitParams;
3235   Записывает в EnvelopeFollowerInitParams.SampleRate значение RawDataSampleRate
3236   Записывает в EnvelopeFollowerInitParams.AttackTimeMsec значение static_cast<float>(EnvelopeFollowerAttackTime)
3237   Записывает в EnvelopeFollowerInitParams.ReleaseTimeMsec значение static_cast<float>(EnvelopeFollowerReleaseTime)
3238   Объявляет — Audio::FInlineEnvelopeFollower EnvelopeFollower(EnvelopeFollowerInitParams);
3240   Цикл — for (uint32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
3243     Объявляет — float SampleValue = 0.0f;
3244     Цикл — for (uint16 ChannelIndex = 0; ChannelIndex < RawDataNumChannels; ++ChannelIndex)
3246       Обновляет SampleValue операцией += с (float)InputData[(FrameIndex * RawDataNumChannels) + ChannelIndex] / 32767.0f
3248     Обновляет SampleValue операцией /= с RawDataNumChannels
3250     Объявляет — float Output = EnvelopeFollower.ProcessSample(SampleValue);
3251     Записывает в Output значение FMath::Clamp(Output, 0.f, 1.f)
3256     Если (FrameIndex % EnvelopeFollowerFrameSize == 0)
3258       Объявляет — FSoundWaveEnvelopeTimeData NewData;
3259       Записывает в NewData.Amplitude значение Output
3260       Записывает в NewData.TimeSec значение (float)FrameIndex / RawDataSampleRate
3261       Вызывает CookedEnvelopeTimeData.Add(NewData)
```

<a id="sym-1352994"></a>

## USoundWave::PostEditChangeProperty

Source/Runtime/Engine/Private/SoundWave.cpp, строка 3267 · function

```
void USoundWave::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3267–3420

```
3269 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
3271 Записывает в MaxDistance значение ComputeMaxDistance()
3275 Объявляет — const bool bHasSampleData = !(bIsSourceBus || bProcedural);
3276 Если (!bHasSampleData)
3278   Завершает вызов без значения
3281 Если (PropertyChangedEvent.Property == nullptr)
3289   Если (IsAsyncWorkComplete())
3291     Вызывает UpdateAsset()
3294   Вызывает BakeFFTAnalysis()
3295   Вызывает BakeEnvelopeAnalysis()
3297   Завершает вызов без значения
3300 Объявляет — static const FName CompressionQualityFName = GET_MEMBER_NAME_CHECKED(USoundWave, CompressionQuality);
3301 Объявляет — static const FName SampleRateFName = GET_MEMBER_NAME_CHECKED(USoundWave,SampleRateQuality);
3302 Объявляет — static const FName StreamingFName = GET_MEMBER_NAME_CHECKED(USoundWave, bStreaming);
3303 Объявляет — static const FName SoundAssetCompressionTypeFName = GET_MEMBER_NAME_CHECKED(USoundWave, SoundAssetCompressionType);
3304 Объявляет — static const FName LoadingBehaviorFName = GET_MEMBER_NAME_CHECKED(USoundWave, LoadingBehavior);
3305 Объявляет — static const FName InitialChunkSizeFName = GET_MEMBER_NAME_CHECKED(USoundWave, InitialChunkSize_DEPRECATED);
3306 Объявляет — static const FName TransformationsFName = GET_MEMBER_NAME_CHECKED(USoundWave, Transformations);
3307 Объявляет — static const FName InlinedAudioInSecondsFName = GET_MEMBER_NAME_CHECKED(USoundWave, SizeOfFirstAudioChunkInSeconds);
3308 Объявляет — static const FName CloudStreamingFName = GET_MEMBER_NAME_CHECKED(USoundWave, bEnableCloudStreaming);
3309 Объявляет — static const FName CloudStreamingPlatformSettingsFName = GET_MEMBER_NAME_CHECKED(USoundWave, PlatformSettings);
3310 Объявляет — static const FName AssetUserDataFName = GET_MEMBER_NAME_CHECKED(USoundWave, AssetUserData);
3312 Если (FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
3314   Объявляет — const FName& Name = PropertyThatChanged->GetFName();
3317   Если (Name == TransformationsFName)
3319     Вызывает UpdateTransformations()
3321   Иначе
3321     Если (Name == AssetUserDataFName && !AssetUserData.IsEmpty())
3326       Объявляет — TObjectPtr<UAssetUserData>& LastModifiedUserData = AssetUserData.Last();
3327       Если (IsValid(LastModifiedUserData))
3329         Объявляет — USubtitleAssetUserData* UserDataAsSubtitle = Cast<USubtitleAssetUserData>(LastModifiedUserData.Get() );
3330         Если (IsValid(UserDataAsSubtitle) && !UserDataAsSubtitle->Subtitles.IsEmpty())
3332           Объявляет — FSubtitleAssetData& Subtitle = UserDataAsSubtitle->Subtitles.Last();
3333           Если (Subtitle.Duration == SubtitleDefaultDuration && Subtitle.Text.IsEmpty())
3337             Записывает в Subtitle.Duration значение Duration
3344   Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
3346     Ветка препроцессора — #if UE_USOUNDWAVE_HOT_RELOADING_ENABLED
3348       Записывает в WorkingSoundWaveData значение MakeShared<FSoundWaveData>()
3350     Объявляет — bool bSoundWaveDataNeedsInitialization = true;
3353     Если (Name == LoadingBehaviorFName || Name == InlinedAudioInSecondsFName)
3357       Записывает в GetWorkingSoundWaveData()->LoadingBehavior значение ESoundWaveLoadingBehavior::Uninitialized
3358       Вызывает CacheInheritedLoadingBehavior()
3362     Если (Name == LoadingBehaviorFName || Name == StreamingFName)
3364       Если ((bStreaming && LoadingBehavior == ESoundWaveLoadingBehavior::ForceInline))
3366         Записывает в bStreaming значение false
3370     Если (Name == SoundAssetCompressionTypeFName)
3372       Вызывает SetSoundAssetCompressionType(SoundAssetCompressionType)
3373       Записывает в bSoundWaveDataNeedsInitialization значение false
3376     Если (Name == TransformationsFName)
3384       Вызывает InvalidateCompressedData()
3385       Вызывает UpdatePlatformData()
3387       Вызывает ResetError()
3389       Записывает в bSoundWaveDataNeedsInitialization значение false
3391     Иначе
3391       Если (Name == CompressionQualityFName || Name == SampleRateFName || Name == StreamingFName || Name == LoadingBehaviorFName || Name == InlinedAudioInSecondsFName || Name == InitialChunkSizeFName || Name == CloudStreamingPlatformSettingsFName || Name == CloudStreamingFName)
3400         Вызывает UpdateAsset()
3401         Записывает в bSoundWaveDataNeedsInitialization значение false
3404     Если (bSoundWaveDataNeedsInitialization)
3406       Вызывает GetWorkingSoundWaveData()->InitializeDataFromSoundWave(*this)
3409     Если (AnyFFTAnalysisPropertiesChanged(Name))
3411       Вызывает BakeFFTAnalysis()
3414     Если (AnyEnvelopeAnalysisPropertiesChanged(Name))
3416       Вызывает BakeEnvelopeAnalysis()
```

<a id="sym-1352995"></a>

## USoundWave::CanEditChange

Source/Runtime/Engine/Private/SoundWave.cpp, строка 3422 · function

```
bool USoundWave::CanEditChange(const FProperty * InProperty) const
```

AST · строки 3422–3442

```
3424 Если (!Super::CanEditChange(InProperty))
3426   Возвращает false
3429 Объявляет — const FName& Name = InProperty->GetFName();
3430 Если (Name == GetCloudStreamingEnabledPropertyName())
3433   Если (IsCloudStreamingEnabled())
3435     Возвращает true
3437   Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
3438   Объявляет — TArray<Audio::ISoundWaveCloudStreamingFeature*> Features = IModularFeatures::Get().GetModularFeatureImplementations<Audio::ISoundWaveCloudStreamingFeature>(Audio::ISoundWaveCloudStreamingFeature::GetModularFeatureName());
3439   Возвращает Features.Num() > 0
3441 Возвращает true
```

<a id="sym-1352996"></a>

## USoundWave::CreateTransformations

Source/Runtime/Engine/Private/SoundWave.cpp, строка 3448 · function

```
TArray<Audio::FTransformationPtr> USoundWave::CreateTransformations() const
```

AST · строки 3448–3461

```
3450 Объявляет — TArray<Audio::FTransformationPtr> TransformationPtrs;
3452 Перебор — for(UWaveformTransformationBase* Transformation : Transformations)
3454   Если (Transformation)
3456     Вызывает TransformationPtrs.Add(Transformation->CreateTransformation())
3460 Возвращает TransformationPtrs
```

<a id="sym-1352997"></a>

## USoundWave::FreeResources

Source/Runtime/Engine/Private/SoundWave.cpp, строка 3464 · function

```
void USoundWave::FreeResources(bool bStopSoundsUsingThisResource)
```

AST · строки 3464–3513

```
3466 Вызывает check(IsInAudioThread())
3469 Вызывает DEC_FLOAT_STAT_BY(STAT_AudioBufferTime, Duration)
3470 Вызывает DEC_FLOAT_STAT_BY(STAT_AudioBufferTimeChannels, NumChannels * Duration)
3474 Если (GEngine && !GExitPurge)
3477   Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
3478   Если (bStopSoundsUsingThisResource && AudioDeviceManager)
3480     Вызывает AudioDeviceManager->StopSoundsUsingResource(this)
3481     Вызывает AudioDeviceManager->FreeResource(this)
3485 Если (CachedRealtimeFirstBuffer)
3487   Вызывает FMemory::Free(CachedRealtimeFirstBuffer)
3488   Записывает в CachedRealtimeFirstBuffer значение nullptr
3492 Если (RawPCMData)
3494   Вызывает FMemory::Free(RawPCMData)
3495   Записывает в RawPCMData значение nullptr
3499 Вызывает DEC_DWORD_STAT_BY(STAT_AudioMemorySize, TrackedMemoryUsage)
3500 Вызывает DEC_DWORD_STAT_BY(STAT_AudioMemory, TrackedMemoryUsage)
3501 Записывает в TrackedMemoryUsage значение 0
3503 Записывает в ResourceID значение 0
3504 Записывает в bDynamicResource значение false
3505 Записывает в DecompressionType значение DTYPE_Setup
3506 Вызывает SetPrecacheState(ESoundWavePrecacheState::NotStarted)
3507 Записывает в bDecompressedFromOgg значение false
3509 Если (ResourceState == ESoundWaveResourceState::Freeing)
3511   Записывает в ResourceState значение ESoundWaveResourceState::Freed
```

<a id="sym-1352998"></a>

## USoundWave::CleanupDecompressor

Source/Runtime/Engine/Private/SoundWave.cpp, строка 3515 · function

```
bool USoundWave::CleanupDecompressor(bool bForceWait)
```

AST · строки 3515–3543

```
3517 Вызывает check(IsInAudioThread())
3519 Если (!AudioDecompressor)
3521   Вызывает check(GetPrecacheState() == ESoundWavePrecacheState::Done)
3522   Возвращает true
3525 Если (AudioDecompressor->IsDone())
3527   Операция — delete AudioDecompressor
3528   Записывает в AudioDecompressor значение nullptr
3529   Вызывает SetPrecacheState(ESoundWavePrecacheState::Done)
3530   Возвращает true
3533 Если (bForceWait)
3535   Вызывает AudioDecompressor->EnsureCompletion()
3536   Операция — delete AudioDecompressor
3537   Записывает в AudioDecompressor значение nullptr
3538   Вызывает SetPrecacheState(ESoundWavePrecacheState::Done)
3539   Возвращает true
3542 Возвращает false
```

<a id="sym-1352999"></a>

## USoundWave::HandleStart

Source/Runtime/Engine/Private/SoundWave.cpp, строка 3545 · function

```
FWaveInstance & USoundWave::HandleStart(FActiveSound & ActiveSound,const UPTRINT WaveInstanceHash) const
```

Границы Ctags · строки 3545–3569

```
3548 Объявляет — FWaveInstance& WaveInstance = ActiveSound.AddWaveInstance(WaveInstanceHash);
3551 Если (ActiveSound.bHandleSubtitles && Subtitles.Num() > 0)
3553   Объявляет — FQueueSubtitleParams QueueSubtitleParams(Subtitles);
3555   Записывает в QueueSubtitleParams.AudioComponentID значение ActiveSound.GetAudioComponentID()
3556   Записывает в QueueSubtitleParams.WorldPtr значение ActiveSound.GetWeakWorld()
3557   Записывает в QueueSubtitleParams.WaveInstance значение (PTRINT)&WaveInstance
3558   Записывает в QueueSubtitleParams.SubtitlePriority значение ActiveSound.SubtitlePriority
3559   Записывает в QueueSubtitleParams.Duration значение Duration
3560   Записывает в QueueSubtitleParams.bManualWordWrap значение bManualWordWrap
3561   Записывает в QueueSubtitleParams.bSingleLine значение bSingleLine
3562   Записывает в QueueSubtitleParams.RequestedStartTime значение ActiveSound.RequestedStartTime
3565   Вызывает FSubtitleManager::QueueSubtitles(QueueSubtitleParams)
3568 Возвращает WaveInstance
```

<a id="sym-1353000"></a>

## USoundWave::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/SoundWave.cpp, строка 3571 · function

```
bool USoundWave::IsReadyForFinishDestroy()
```

AST · строки 3571–3611

```
3574 Объявляет — UE::TUniqueLock Lock(SourcesPlayingCs);
3576 Перебор — for (ISoundWaveClient* SoundWaveClientPtr : SourcesPlaying)
3579   Вызывает check(SoundWaveClientPtr)
3580   Вызывает SoundWaveClientPtr->OnIsReadyForFinishDestroy(this)
3585 Объявляет — UE::TUniqueLock Lock(SourcesPlayingCs);
3587 Перебор — for (ISoundWaveClient* SoundWaveClientPtr : SourcesPlaying)
3590   Вызывает check(SoundWaveClientPtr)
3591   Вызывает SoundWaveClientPtr->OnIsReadyForFinishDestroy(this)
3595 Вызывает check(GetPrecacheState() != ESoundWavePrecacheState::InProgress)
3598 Если (ResourceState == ESoundWaveResourceState::NeedsFree)
3600   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.FreeResources"), STAT_AudioFreeResources, STATGROUP_AudioThreadCommands)
3602   Объявляет — USoundWave* SoundWave = this;
3603   Записывает в ResourceState значение ESoundWaveResourceState::Freeing
3604   Вызывает FAudioThread::RunCommandOnAudioThread([SoundWave]() { SoundWave->FreeResources(); }, GET_STATID(STAT_AudioFreeResources))
3610 Возвращает ResourceState == ESoundWaveResourceState::Freed
```

