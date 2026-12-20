# Записи 1383001–1384000

[По модулям](README.md) · [Предыдущий том](symbols-1383.md) · [Следующий том](symbols-1385.md)

<a id="sym-1383001"></a>

## FPrimitiveUniformShaderParametersBuilder::LightingChannelMask

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 165 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::LightingChannelMask(uint32 InLightingChannelMask)
```

Границы Ctags · строки 165–169

```
167 Записывает в LightingChannels значение InLightingChannelMask
168 Возвращает *this
```

<a id="sym-1383002"></a>

## FPrimitiveUniformShaderParametersBuilder::MaxWorldPositionOffsetExtent

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 171 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::MaxWorldPositionOffsetExtent(float InMaxExtent)
```

Границы Ctags · строки 171–175

```
173 Записывает в Parameters.MaxWPOExtent значение InMaxExtent
174 Возвращает *this
```

<a id="sym-1383003"></a>

## FPrimitiveUniformShaderParametersBuilder::MinMaxMaterialDisplacement

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 177 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::MinMaxMaterialDisplacement(const FVector2f & InMinMaxDisplacement)
```

Границы Ctags · строки 177–182

```
179 Записывает в Parameters.MinMaterialDisplacement значение InMinMaxDisplacement.X
180 Записывает в Parameters.MaxMaterialDisplacement значение InMinMaxDisplacement.Y
181 Возвращает *this
```

<a id="sym-1383004"></a>

## FPrimitiveUniformShaderParametersBuilder::ObjectBounds

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 184 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::ObjectBounds(const FVector3f & InObjectBounds)
```

Границы Ctags · строки 184–190

```
186 Записывает в Parameters.ObjectBoundsX значение InObjectBounds.X
187 Записывает в Parameters.ObjectBoundsY значение InObjectBounds.Y
188 Записывает в Parameters.ObjectBoundsZ значение InObjectBounds.Z
189 Возвращает *this
```

<a id="sym-1383005"></a>

## FPrimitiveUniformShaderParametersBuilder::WorldBounds

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 192 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::WorldBounds(const FBoxSphereBounds & InWorldBounds)
```

Границы Ctags · строки 192–200

```
194 Записывает в AbsoluteObjectWorldPosition значение InWorldBounds.Origin
195 Записывает в ObjectRadius значение static_cast<float>(InWorldBounds.SphereRadius)
196 Записывает в Parameters.ObjectBoundsX значение static_cast<float>(InWorldBounds.BoxExtent.X)
197 Записывает в Parameters.ObjectBoundsY значение static_cast<float>(InWorldBounds.BoxExtent.Y)
198 Записывает в Parameters.ObjectBoundsZ значение static_cast<float>(InWorldBounds.BoxExtent.Z)
199 Возвращает *this
```

<a id="sym-1383006"></a>

## FPrimitiveUniformShaderParametersBuilder::LocalBounds

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 202 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::LocalBounds(const FBoxSphereBounds & InLocalBounds)
```

Границы Ctags · строки 202–207

```
204 Записывает в Parameters.LocalObjectBoundsMin значение FVector3f(InLocalBounds.GetBoxExtrema(0))
205 Записывает в Parameters.LocalObjectBoundsMax значение FVector3f(InLocalBounds.GetBoxExtrema(1))
206 Возвращает *this
```

<a id="sym-1383007"></a>

## FPrimitiveUniformShaderParametersBuilder::PreSkinnedLocalBounds

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 209 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::PreSkinnedLocalBounds(const FBoxSphereBounds & InPreSkinnedLocalBounds)
```

Границы Ctags · строки 209–215

```
211 Записывает в bHasPreSkinnedLocalBounds значение true
212 Записывает в Parameters.PreSkinnedLocalBoundsMin значение FVector3f(InPreSkinnedLocalBounds.GetBoxExtrema(0))
213 Записывает в Parameters.PreSkinnedLocalBoundsMax значение FVector3f(InPreSkinnedLocalBounds.GetBoxExtrema(1))
214 Возвращает *this
```

<a id="sym-1383008"></a>

## FPrimitiveUniformShaderParametersBuilder::ActorWorldPosition

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 217 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::ActorWorldPosition(const FVector & InActorWorldPosition)
```

Границы Ctags · строки 217–221

```
219 Записывает в AbsoluteActorWorldPosition значение InActorWorldPosition
220 Возвращает *this
```

<a id="sym-1383009"></a>

## FPrimitiveUniformShaderParametersBuilder::LocalToWorld

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 223 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::LocalToWorld(const FMatrix & InLocalToWorld)
```

Границы Ctags · строки 223–227

```
225 Записывает в AbsoluteLocalToWorld значение InLocalToWorld
226 Возвращает *this
```

<a id="sym-1383010"></a>

## FPrimitiveUniformShaderParametersBuilder::InstanceLocalBounds

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 229 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::InstanceLocalBounds(const FRenderBounds & InInstanceLocalBounds)
```

Границы Ctags · строки 229–235

```
231 Записывает в bHasInstanceLocalBounds значение true
232 Записывает в Parameters.InstanceLocalBoundsCenter значение InInstanceLocalBounds.GetCenter()
233 Записывает в Parameters.InstanceLocalBoundsExtent значение InInstanceLocalBounds.GetExtent()
234 Возвращает *this
```

<a id="sym-1383011"></a>

## FPrimitiveUniformShaderParametersBuilder::PreviousLocalToWorld

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 237 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::PreviousLocalToWorld(const FMatrix & InPreviousLocalToWorld)
```

Границы Ctags · строки 237–242

```
239 Записывает в bHasPreviousLocalToWorld значение true
240 Записывает в AbsolutePreviousLocalToWorld значение InPreviousLocalToWorld
241 Возвращает *this
```

<a id="sym-1383012"></a>

## FPrimitiveUniformShaderParametersBuilder::EditorColors

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 244 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::EditorColors(const FLinearColor & InWireframeColor,const FLinearColor & InPrimitiveColor)
```

Границы Ctags · строки 244–250

```
246 Объявляет — FColor WireframeColor = InWireframeColor.QuantizeRound();
247 Объявляет — FColor PrimitiveColor = InPrimitiveColor.QuantizeRound();
248 Записывает в Parameters.WireframeAndPrimitiveColor значение FVector2f(FMath::AsFloat(WireframeColor.ToPackedRGBA()), FMath::AsFloat(PrimitiveColor.ToPackedRGBA()))
249 Возвращает *this
```

<a id="sym-1383013"></a>

## FPrimitiveUniformShaderParametersBuilder::CustomPrimitiveData

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 252 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::CustomPrimitiveData(const FCustomPrimitiveData * InCustomPrimitiveData)
```

Границы Ctags · строки 252–275

```
255 Если (InCustomPrimitiveData && !InCustomPrimitiveData->Data.IsEmpty())
258   Вызывает FMemory::Memcpy( &Parameters.CustomPrimitiveData, InCustomPrimitiveData->Data.GetData(), InCustomPrimitiveData->Data.GetTypeSize() * FMath::Min(InCustomPrimitiveData->Data.Num(), FCustomPrimitiveData::NumCustomPrimitiveDataFloats) )
265   Записывает в bHasCustomData значение true
267 Иначе
270   Вызывает FMemory::Memzero(Parameters.CustomPrimitiveData)
271   Записывает в bHasCustomData значение false
274 Возвращает *this
```

<a id="sym-1383014"></a>

## FPrimitiveUniformShaderParametersBuilder::NaniteFilterFlags

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 277 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::NaniteFilterFlags(uint32 FilterFlags)
```

Границы Ctags · строки 277–281

```
279 Записывает в Parameters.PackedNaniteFlags значение FilterFlags
280 Возвращает *this
```

<a id="sym-1383015"></a>

## FPrimitiveUniformShaderParametersBuilder::CustomDepthStencil

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 283 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::CustomDepthStencil(uint8 StencilValue,EStencilMask StencilWriteMask)
```

Границы Ctags · строки 283–302

```
286 Объявляет — uint32 GPUStencilMask;
287 Выбор ветви — switch (StencilWriteMask)
289   Ветка SM_Default
290     Записывает в GPUStencilMask значение 0u
291     Выходит из ближайшего цикла или switch — break;
292   Ветка SM_255
293     Записывает в GPUStencilMask значение 0xFFu
294     Выходит из ближайшего цикла или switch — break;
295   Ветка default
296     Записывает в GPUStencilMask значение (1u << uint32(StencilWriteMask - SM_1)) & 0xFFu
297     Выходит из ближайшего цикла или switch — break;
299 Записывает в Parameters.CustomStencilValueAndMask значение (GPUStencilMask << 8u) | StencilValue
301 Возвращает *this
```

<a id="sym-1383016"></a>

## FPrimitiveUniformShaderParametersBuilder::InstanceDrawDistance

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 304 · prototype

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::InstanceDrawDistance(FVector2f DistanceMinMax)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347351)

<a id="sym-1383017"></a>

## FPrimitiveUniformShaderParametersBuilder::InstanceWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 306 · prototype

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::InstanceWorldPositionOffsetDisableDistance(float WPODisableDistance)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347352)

<a id="sym-1383018"></a>

## FPrimitiveUniformShaderParametersBuilder::PixelProgrammableDistance

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 308 · prototype

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::PixelProgrammableDistance(float PixelProgrammableDistance)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347353)

<a id="sym-1383019"></a>

## FPrimitiveUniformShaderParametersBuilder::NaniteAssemblyInfo

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 310 · prototype

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::NaniteAssemblyInfo(uint32 TransformOffset,uint32 TransformCount)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347354)

<a id="sym-1383020"></a>

## FPrimitiveUniformShaderParametersBuilder::Build

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 312 · function

```
const FPrimitiveUniformShaderParameters & FPrimitiveUniformShaderParametersBuilder::Build()
```

Границы Ctags · строки 312–448

```
314 Объявляет — const FDFVector3 AbsoluteWorldPosition(AbsoluteLocalToWorld.GetOrigin());
315 Объявляет — const FVector PositionHigh(AbsoluteWorldPosition.High);
317 Записывает в Parameters.PositionHigh значение AbsoluteWorldPosition.High
323 Объявляет — FMatrix LocalToRelativeWorld = FDFMatrix::MakeToRelativeWorldMatrixDouble(PositionHigh, AbsoluteLocalToWorld);
325 Объявляет — FMatrix RelativeWorldToLocal = LocalToRelativeWorld.Inverse();
327 Записывает в Parameters.LocalToRelativeWorld значение FMatrix44f(LocalToRelativeWorld)
328 Записывает в Parameters.RelativeWorldToLocal значение FMatrix44f(RelativeWorldToLocal)
330 Если (bHasPreviousLocalToWorld)
332   Объявляет — FMatrix PrevLocalToRelativeWorld = FDFMatrix::MakeClampedToRelativeWorldMatrixDouble(PositionHigh, AbsolutePreviousLocalToWorld);
333   Записывает в Parameters.PreviousLocalToRelativeWorld значение FMatrix44f(PrevLocalToRelativeWorld)
334   Записывает в Parameters.PreviousRelativeWorldToLocal значение FMatrix44f(PrevLocalToRelativeWorld.Inverse())
335   Записывает в Parameters.WorldToPreviousWorld значение FMatrix44f(RelativeWorldToLocal * PrevLocalToRelativeWorld)
337 Иначе
339   Записывает в Parameters.PreviousLocalToRelativeWorld значение Parameters.LocalToRelativeWorld
340   Записывает в Parameters.PreviousRelativeWorldToLocal значение Parameters.RelativeWorldToLocal
341   Записывает в Parameters.WorldToPreviousWorld значение FMatrix44f::Identity
345 Если (GPrimitiveHasTileOffsetData)
347   Объявляет — const FLargeWorldRenderPosition AbsoluteActorWorldPositionTO { AbsoluteActorWorldPosition };
348   Записывает в Parameters.ActorWorldPositionHigh значение AbsoluteActorWorldPositionTO.GetTile()
349   Записывает в Parameters.ActorWorldPositionLow значение AbsoluteActorWorldPositionTO.GetOffset()
350   Объявляет — const FLargeWorldRenderPosition ObjectWorldPositionTO { AbsoluteObjectWorldPosition };
351   Записывает в Parameters.ObjectWorldPositionHighAndRadius значение FVector4f(ObjectWorldPositionTO.GetTile(), ObjectRadius)
352   Записывает в Parameters.ObjectWorldPositionLow значение ObjectWorldPositionTO.GetOffset()
354 Иначе
356   Объявляет — const FDFVector3 AbsoluteActorWorldPositionDF { AbsoluteActorWorldPosition };
357   Записывает в Parameters.ActorWorldPositionHigh значение AbsoluteActorWorldPositionDF.High
358   Записывает в Parameters.ActorWorldPositionLow значение AbsoluteActorWorldPositionDF.Low
359   Объявляет — const FDFVector3 ObjectWorldPosition { AbsoluteObjectWorldPosition };
360   Записывает в Parameters.ObjectWorldPositionHighAndRadius значение FVector4f(ObjectWorldPosition.High, ObjectRadius)
361   Записывает в Parameters.ObjectWorldPositionLow значение ObjectWorldPosition.Low
364 Если (!bHasInstanceLocalBounds)
366   Объявляет — FRenderBounds InstanceLocalBounds(Parameters.LocalObjectBoundsMin, Parameters.LocalObjectBoundsMax);
367   Записывает в Parameters.InstanceLocalBoundsCenter значение InstanceLocalBounds.GetCenter()
368   Записывает в Parameters.InstanceLocalBoundsExtent значение InstanceLocalBounds.GetExtent()
371 Если (!bHasPreSkinnedLocalBounds)
373   Записывает в Parameters.PreSkinnedLocalBoundsMin значение Parameters.LocalObjectBoundsMin
374   Записывает в Parameters.PreSkinnedLocalBoundsMax значение Parameters.LocalObjectBoundsMax
377 Записывает в Parameters.ObjectOrientation значение Parameters.LocalToRelativeWorld.GetUnitAxis(EAxis::Z)
381 Объявляет — FVector4f WorldX = FVector4f(Parameters.LocalToRelativeWorld.M[0][0], Parameters.LocalToRelativeWorld.M[0][1], Parameters.LocalToRelativeWorld.M[0][2], 0);
382 Объявляет — FVector4f WorldY = FVector4f(Parameters.LocalToRelativeWorld.M[1][0], Parameters.LocalToRelativeWorld.M[1][1], Parameters.LocalToRelativeWorld.M[1][2], 0);
383 Объявляет — FVector4f WorldZ = FVector4f(Parameters.LocalToRelativeWorld.M[2][0], Parameters.LocalToRelativeWorld.M[2][1], Parameters.LocalToRelativeWorld.M[2][2], 0);
384 Объявляет — float ScaleX = FVector3f(WorldX).Size();
385 Объявляет — float ScaleY = FVector3f(WorldY).Size();
386 Объявляет — float ScaleZ = FVector3f(WorldZ).Size();
387 Записывает в Parameters.NonUniformScale значение FVector4f(ScaleX, ScaleY, ScaleZ, FMath::Max3(FMath::Abs(ScaleX), FMath::Abs(ScaleY), FMath::Abs(ScaleZ)))
388 Записывает в Parameters.InvNonUniformScale значение FVector3f( ScaleX > UE_KINDA_SMALL_NUMBER ? 1.0f / ScaleX : 0.0f, ScaleY > UE_KINDA_SMALL_NUMBER ? 1.0f / ScaleY : 0.0f, ScaleZ > UE_KINDA_SMALL_NUMBER ? 1.0f / ScaleZ : 0.0f)
395 Записывает в Parameters.SingleCaptureIndex значение FMath::Max(Parameters.SingleCaptureIndex, 0)
397 Записывает в Parameters.Flags значение 0
398 Обновляет Parameters.Flags операцией |= с bReceivesDecals ? PRIMITIVE_SCENE_DATA_FLAG_DECAL_RECEIVER : 0u
399 Обновляет Parameters.Flags операцией |= с bHasRayTracingRepresentation ? PRIMITIVE_SCENE_DATA_FLAG_HAS_RAY_TRACING_REPRESENTATION : 0u
400 Обновляет Parameters.Flags операцией |= с bHasCapsuleRepresentation ? PRIMITIVE_SCENE_DATA_FLAG_HAS_CAPSULE_REPRESENTATION : 0u
401 Обновляет Parameters.Flags операцией |= с bUseSingleSampleShadowFromStationaryLights ? PRIMITIVE_SCENE_DATA_FLAG_USE_SINGLE_SAMPLE_SHADOW_SL : 0u
402 Обновляет Parameters.Flags операцией |= с (bUseVolumetricLightmap && bUseSingleSampleShadowFromStationaryLights) ? PRIMITIVE_SCENE_DATA_FLAG_USE_VOLUMETRIC_LM_SHADOW_SL : 0u
403 Обновляет Parameters.Flags операцией |= с bOutputVelocity ? PRIMITIVE_SCENE_DATA_FLAG_OUTPUT_VELOCITY : 0u
404 Обновляет Parameters.Flags операцией |= с bEvaluateWorldPositionOffset ? PRIMITIVE_SCENE_DATA_FLAG_EVALUATE_WORLD_POSITION_OFFSET : 0u
405 Обновляет Parameters.Flags операцией |= с (Parameters.LocalToRelativeWorld.RotDeterminant() < 0.0f) ? PRIMITIVE_SCENE_DATA_FLAG_DETERMINANT_SIGN : 0u
406 Обновляет Parameters.Flags операцией |= с bHasCustomData ? PRIMITIVE_SCENE_DATA_FLAG_HAS_PRIMITIVE_CUSTOM_DATA : 0u
407 Обновляет Parameters.Flags операцией |= с ((LightingChannels & 0x1) != 0) ? PRIMITIVE_SCENE_DATA_FLAG_LIGHTING_CHANNEL_0 : 0u
408 Обновляет Parameters.Flags операцией |= с ((LightingChannels & 0x2) != 0) ? PRIMITIVE_SCENE_DATA_FLAG_LIGHTING_CHANNEL_1 : 0u
409 Обновляет Parameters.Flags операцией |= с ((LightingChannels & 0x4) != 0) ? PRIMITIVE_SCENE_DATA_FLAG_LIGHTING_CHANNEL_2 : 0u
410 Обновляет Parameters.Flags операцией |= с bHasInstanceLocalBounds ? PRIMITIVE_SCENE_DATA_FLAG_HAS_INSTANCE_LOCAL_BOUNDS : 0u
411 Обновляет Parameters.Flags операцией |= с bCastShadow ? PRIMITIVE_SCENE_DATA_FLAG_CAST_SHADOWS : 0u
412 Обновляет Parameters.Flags операцией |= с bCastContactShadow ? PRIMITIVE_SCENE_DATA_FLAG_HAS_CAST_CONTACT_SHADOW : 0u
413 Обновляет Parameters.Flags операцией |= с bHasInstanceDrawDistanceCull ? PRIMITIVE_SCENE_DATA_FLAG_INSTANCE_DRAW_DISTANCE_CULL : 0u
414 Обновляет Parameters.Flags операцией |= с bHasWPODisableDistance ? PRIMITIVE_SCENE_DATA_FLAG_WPO_DISABLE_DISTANCE : 0u
415 Обновляет Parameters.Flags операцией |= с bHasAlwaysEvaluateWPOMaterials ? PRIMITIVE_SCENE_DATA_FLAG_HAS_ALWAYS_EVALUATE_WPO_MATERIALS : 0u
416 Ветка препроцессора — #if SUPPORT_REVERSE_CULLING_IN_NANITE
417   Обновляет Parameters.Flags операцией |= с bReverseCulling ? PRIMITIVE_SCENE_DATA_FLAG_REVERSE_CULLING : 0u
419 Обновляет Parameters.Flags операцией |= с bHoldout ? PRIMITIVE_SCENE_DATA_FLAG_HOLDOUT : 0u
420 Обновляет Parameters.Flags операцией |= с bDisableMaterialInvalidations ? PRIMITIVE_SCENE_DATA_FLAG_DISABLE_MATERIAL_INVALIDATIONS : 0u
421 Обновляет Parameters.Flags операцией |= с bSplineMesh ? PRIMITIVE_SCENE_DATA_FLAG_SPLINE_MESH : 0u
422 Обновляет Parameters.Flags операцией |= с bSkinnedMesh ? PRIMITIVE_SCENE_DATA_FLAG_SKINNED_MESH : 0u
423 Обновляет Parameters.Flags операцией |= с bAllowInstanceCullingOcclusionQueries ? PRIMITIVE_SCENE_DATA_FLAG_INSTANCE_CULLING_OCCLUSION_QUERIES: 0u
424 Обновляет Parameters.Flags операцией |= с bHasPixelAnimation ? PRIMITIVE_SCENE_DATA_FLAG_HAS_PIXEL_ANIMATION : 0u
425 Обновляет Parameters.Flags операцией |= с bRayTracingFarField ? PRIMITIVE_SCENE_DATA_FLAG_RAYTRACING_FAR_FIELD : 0u
426 Обновляет Parameters.Flags операцией |= с bRayTracingHasGroupId ? PRIMITIVE_SCENE_DATA_FLAG_RAYTRACING_HAS_GROUPID : 0u
427 Обновляет Parameters.Flags операцией |= с bHasPerClusterDisplacementFallbackRaster ? PRIMITIVE_SCENE_DATA_FLAG_PER_CLUSTER_DISPLACEMENT_FALLBACK_RASTER : 0u
428 Обновляет Parameters.Flags операцией |= с bIsFirstPerson ? PRIMITIVE_SCENE_DATA_FLAG_IS_FIRST_PERSON : 0u
430 Обновляет Parameters.Flags операцией |= с bEnableObjectWorldPositionFix ? PRIMITIVE_SCENE_DATA_FLAG_UNUSED_2 : 0u
432 Записывает в Parameters.VisibilityFlags значение 0
433 Обновляет Parameters.VisibilityFlags операцией |= с bCastHiddenShadow ? PRIMITIVE_VISIBILITY_FLAG_CAST_HIDDEN_SHADOW : 0u
434 Обновляет Parameters.VisibilityFlags операцией |= с bVisibleInGame ? PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_GAME : 0u
435 Ветка препроцессора — #if WITH_EDITOR
436   Обновляет Parameters.VisibilityFlags операцией |= с bVisibleInEditor ? PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_EDITOR : 0u
438 Обновляет Parameters.VisibilityFlags операцией |= с bVisibleInMainPass ? PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_MAIN_PASS : 0u
439 Обновляет Parameters.VisibilityFlags операцией |= с bVisibleInReflectionCaptures ? PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_REFLECTION_CAPTURES : 0u
440 Обновляет Parameters.VisibilityFlags операцией |= с bVisibleInRealTimeSkyCaptures ? PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_REAL_TIME_SKY_CAPTURES : 0u
441 Обновляет Parameters.VisibilityFlags операцией |= с bVisibleInRayTracing ? PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_RAY_TRACING : 0u
442 Обновляет Parameters.VisibilityFlags операцией |= с bVisibleInLumenScene ? PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_LUMEN_SCENE : 0u
443 Обновляет Parameters.VisibilityFlags операцией |= с bVisibleInSceneCaptureOnly ? PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_SCENE_CAPTURE_ONLY : 0u
444 Обновляет Parameters.VisibilityFlags операцией |= с bHiddenInSceneCapture ? PRIMITIVE_VISIBILITY_FLAG_HIDDEN_IN_SCENE_CAPTURE : 0u
445 Обновляет Parameters.VisibilityFlags операцией |= с bForceHidden ? PRIMITIVE_VISIBILITY_FLAG_FORCE_HIDDEN : 0u
447 Возвращает Parameters
```

<a id="sym-1383021"></a>

## FPrimitiveViewRelevance::HasTranslucency

Source/Runtime/Engine/Public/PrimitiveViewRelevance.h, строка 59 · function

```
bool FPrimitiveViewRelevance::HasTranslucency() const
```

AST · строки 59–62

```
61 Возвращает bNormalTranslucency || bSeparateTranslucency || bTranslucencyModulate || bPostMotionBlurTranslucency
```

<a id="sym-1383022"></a>

## FPrimitiveViewRelevance::HasVelocity

Source/Runtime/Engine/Public/PrimitiveViewRelevance.h, строка 64 · function

```
bool FPrimitiveViewRelevance::HasVelocity() const
```

AST · строки 64–67

```
66 Возвращает bVelocityRelevance || bOutputsTranslucentVelocity
```

<a id="sym-1383023"></a>

## FPrimitiveViewRelevance::FPrimitiveViewRelevance

Source/Runtime/Engine/Public/PrimitiveViewRelevance.h, строка 70 · function

```
FPrimitiveViewRelevance::FPrimitiveViewRelevance()
```

AST с фрагментами · строки 70–84

```
73 Операция — uint8 * RESTRICT p = (uint8*)this
74 Цикл — for(uint32 i = 0; i < sizeof(*this); ++i)
76   Записывает в *p++ значение 0
81 Записывает в bOpaque значение true
83 Записывает в bRenderInMainPass значение true
```

<a id="sym-1383024"></a>

## FPrimitiveViewRelevance::operator |=

Source/Runtime/Engine/Public/PrimitiveViewRelevance.h, строка 87 · function

```
FPrimitiveViewRelevance & FPrimitiveViewRelevance::operator |=(const FPrimitiveViewRelevance & B)
```

Границы Ctags с фрагментами · строки 87–98

```
90 Объявляет — const uint8 * RESTRICT s = (const uint8*)&B;
91 Операция — uint8 * RESTRICT d = (uint8*)this
92 Цикл — for(uint32 i = 0; i < sizeof(*this); ++i)
94   Записывает в *d значение *d | *s
95   Операция — ++s
95   Операция — ++d
97 Возвращает *this
```

<a id="sym-1383025"></a>

## UE::ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/PrintObjectUtils.h, строка 38 · prototype

```
UE::ENUM_CLASS_FLAGS(EPrintObjectFlag)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1383026"></a>

## UE::PrintObjectsInOuter

Source/Runtime/Engine/Public/PrintObjectUtils.h, строка 46 · prototype

```
UE_INTERNAL void UE::PrintObjectsInOuter(UObject * Object,EPrintObjectFlag Flags=EPrintObjectFlag::None,FOutputDevice * OutputDevice=nullptr)
```

Комментарий исходника

```
Lists all objects under a specified parent.

@param Object The outer object to use.
@param OutputDevice The output device to print to (can be NULL).
```

<a id="sym-1383027"></a>

## UE::PrintObjectsWithName

Source/Runtime/Engine/Public/PrintObjectUtils.h, строка 55 · prototype

```
UE_INTERNAL void UE::PrintObjectsWithName(const TCHAR * ObjectName,EPrintObjectFlag Flags=EPrintObjectFlag::None,FOutputDevice * OutputDevice=nullptr)
```

Комментарий исходника

```
Lists all objects with a given name.

@param ObjectName The name to search for.
@param Flags For specifying optional behaviors.
@param OutputDevice The output device to print to (can be NULL).
```

<a id="sym-1383028"></a>

## UE::PrintStructProperties

Source/Runtime/Engine/Public/PrintObjectUtils.h, строка 65 · prototype

```
UE_INTERNAL void UE::PrintStructProperties(UStruct * Struct,void * StructData,EPrintObjectFlag Flags=EPrintObjectFlag::None,FOutputDevice * OutputDevice=nullptr)
```

Комментарий исходника

```
Lists the properties of a UStruct instance.

@param Struct The type of the UStruct instance.
@param StructData The data of the UStruct instance.
@param Flags For specifying optional behaviors.
@param OutputDevice The output device to print to (can be NULL).
```

<a id="sym-1383029"></a>

## UE::PrintObjectProperties

Source/Runtime/Engine/Public/PrintObjectUtils.h, строка 74 · prototype

```
UE_INTERNAL void UE::PrintObjectProperties(UObject * Object,EPrintObjectFlag Flags=EPrintObjectFlag::None,FOutputDevice * OutputDevice=nullptr)
```

Комментарий исходника

```
Lists the property values of an object.

@param Object The object to use.
@param Flags For specifying optional behaviors.
@param OutputDevice The output device to print to (can be NULL).
```

<a id="sym-1383030"></a>

## UE::PrintObjectOverrides

Source/Runtime/Engine/Public/PrintObjectUtils.h, строка 83 · prototype

```
UE_INTERNAL void UE::PrintObjectOverrides(UObject * Object,EPrintObjectFlag Flags=EPrintObjectFlag::None,FOutputDevice * OutputDevice=nullptr)
```

Комментарий исходника

```
Lists any overridable serialization overrides for a given object.

@param Object The object to use.
@param Flags For specifying optional behaviors.
@param OutputDevice The output device to print to (can be NULL).
```

<a id="sym-1383031"></a>

## UE::PrintObjectArchetype

Source/Runtime/Engine/Public/PrintObjectUtils.h, строка 92 · prototype

```
UE_INTERNAL void UE::PrintObjectArchetype(UObject * Object,EPrintObjectFlag Flags=EPrintObjectFlag::None,FOutputDevice * OutputDevice=nullptr)
```

Комментарий исходника

```
Outputs an object's archetype.

@param Object The object to use.
@param Flags For specifying optional behaviors.
@param OutputDevice The output device to print to (can be NULL).
```

<a id="sym-1383032"></a>

## UE::PrintObjectIDO

Source/Runtime/Engine/Public/PrintObjectUtils.h, строка 101 · prototype

```
UE_INTERNAL void UE::PrintObjectIDO(UObject * Object,EPrintObjectFlag Flags=EPrintObjectFlag::None,FOutputDevice * OutputDevice=nullptr)
```

Комментарий исходника

```
Outputs an object's IDO (Instance Data Object).

@param Object The object to use.
@param Flags For specifying optional behaviors.
@param OutputDevice The output device to print to (can be NULL).
```

<a id="sym-1383033"></a>

## UE::PrintClassDefaultObject

Source/Runtime/Engine/Public/PrintObjectUtils.h, строка 110 · prototype

```
UE_INTERNAL void UE::PrintClassDefaultObject(const UClass * Class,EPrintObjectFlag Flags=EPrintObjectFlag::None,FOutputDevice * OutputDevice=nullptr)
```

Комментарий исходника

```
Outputs a class' Class Default Object.

@param Class The class to use.
@param Flags For specifying optional behaviors.
@param OutputDevice The output device to print to (can be NULL).
```

<a id="sym-1383034"></a>

## UE::PrintStructHierarchy

Source/Runtime/Engine/Public/PrintObjectUtils.h, строка 119 · prototype

```
UE_INTERNAL void UE::PrintStructHierarchy(const UStruct * Struct,EPrintObjectFlag Flags=EPrintObjectFlag::None,FOutputDevice * OutputDevice=nullptr)
```

Комментарий исходника

```
Outputs a struct's type hierarchy.

@param Struct The struct to use.
@param Flags For specifying optional behaviors.
@param OutputDevice The output device to print to (can be NULL).
```

<a id="sym-1383035"></a>

## UHealthSnapshotBlueprintLibrary::StartPerformanceSnapshots

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 22 · prototype

```
void UHealthSnapshotBlueprintLibrary::StartPerformanceSnapshots()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347398)

Комментарий исходника

```
Begins capturing FPS charts that can be used to include performance data in a HealthSnapshot. If snapshots are already running clears all accumulated performance data
```

<a id="sym-1383036"></a>

## UHealthSnapshotBlueprintLibrary::StopPerformanceSnapshots

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 28 · prototype

```
void UHealthSnapshotBlueprintLibrary::StopPerformanceSnapshots()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347399)

Комментарий исходника

```
Stops capturing FPS charts only if StartHealthSnapshotChart has first been called. Does nothing if FPS charts are not running. HealthSnapshots captured after this is called will not include performance stats.
```

<a id="sym-1383037"></a>

## UHealthSnapshotBlueprintLibrary::LogPerformanceSnapshot

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 37 · prototype

```
void UHealthSnapshotBlueprintLibrary::LogPerformanceSnapshot(const FString SnapshotTitle,bool bResetStats=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347400)

Комментарий исходника

```
Writes a snapshot to the log. Captures memory stats by default. Also captures performance stats if called after StartHealthSnapshotChart and before SopHealthSnapshotChart.

@param	SnapshotTitle			The name to be given to the new HealthSnapshot.
```

<a id="sym-1383038"></a>

## FHealthSnapshot::FHealthSnapshot

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 62 · prototype

```
FHealthSnapshot::FHealthSnapshot(const TCHAR * Title)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347391)

Комментарий исходника

```
Create a snapshot of the current game health. Captures only memory stats.

@param: Title The name of the new snapshot.
```

<a id="sym-1383039"></a>

## FHealthSnapshot::FHealthSnapshot

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 70 · prototype

```
FHealthSnapshot::FHealthSnapshot(const TCHAR * Title,const FPerformanceTrackingChart * GameplayFPSChart)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347392)

Комментарий исходника

```
Create a snapshot of the current game health. Captures both memory and performance stats.

@param: Title The name of the new snapshot.
@param: GameplayFPSChart The chart which has been updated with performance stats to be included in the snapshot.
```

<a id="sym-1383040"></a>

## FHealthSnapshot::~FHealthSnapshot

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 72 · prototype

```
FHealthSnapshot::~FHealthSnapshot()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383041"></a>

## FHealthSnapshot::Dump

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 80 · prototype

```
void FHealthSnapshot::Dump(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347395)

Комментарий исходника

```
Dumps a text blob describing all stats captured by the snapshot to the given output device. Outputs to the LogHealthSnapshot log category.

@param: Ar The output device that will print the snapshot text blob. Use *GLog to simply write to the log.
@return: void
```

<a id="sym-1383042"></a>

## FHealthSnapshot::CaptureMemoryStats

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 85 · prototype

```
void FHealthSnapshot::CaptureMemoryStats()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347393)

Комментарий исходника

```
Snapshots current memory stats
```

<a id="sym-1383043"></a>

## FHealthSnapshot::CapturePerformanceStats

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 88 · prototype

```
void FHealthSnapshot::CapturePerformanceStats(const FPerformanceTrackingChart * GameplayFPSChart)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347394)

Комментарий исходника

```
Snapshots performance stats if the given tracking chart is filled with FPS charting data (MeasuredPerfTime > 0)
```

<a id="sym-1383044"></a>

## FHealthSnapshot::DumpStats

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 91 · prototype

```
void FHealthSnapshot::DumpStats(FOutputDevice & Ar,FName CategoryName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347396)

Комментарий исходника

```
Dump a text blob describing all stats captured by the snapshot to the given output device with the given log category.
```

<a id="sym-1383045"></a>

## FHealthSnapshot::FMemoryStat::FMemoryStat

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 99 · function

```
FHealthSnapshot::FMemoryStat::FMemoryStat()
```

AST · строки 99–103

```
100 Инициализирует — : Size(T()) , Used(T()) , Peak(T())
103 Пустое тело функции.
```

<a id="sym-1383046"></a>

## FHealthSnapshot::FThreadStat::FThreadStat

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 112 · function

```
FHealthSnapshot::FThreadStat::FThreadStat()
```

AST · строки 112–116

```
113 Инициализирует — : PercentFramesBound(0) , HitchesPerMinute(0) , AvgTime(0)
116 Пустое тело функции.
```

<a id="sym-1383047"></a>

## FHealthSnapshot::FMmaStat::FMmaStat

Source/Runtime/Engine/Public/ProfilingDebugging/HealthSnapshot.h, строка 126 · function

```
FHealthSnapshot::FMmaStat::FMmaStat()
```

AST · строки 126–130

```
127 Инициализирует — : Min() , Max() , Avg()
130 Пустое тело функции.
```

<a id="sym-1383048"></a>

## ULevelStreamingProfilingSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 37 · prototype

```
bool ULevelStreamingProfilingSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347406)

Комментарий исходника

```
WorldSubsystem interface
```

<a id="sym-1383049"></a>

## ULevelStreamingProfilingSubsystem::PostInitialize

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 38 · prototype

```
void ULevelStreamingProfilingSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347408)

<a id="sym-1383050"></a>

## ULevelStreamingProfilingSubsystem::Deinitialize

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 39 · prototype

```
void ULevelStreamingProfilingSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347409)

<a id="sym-1383051"></a>

## ULevelStreamingProfilingSubsystem::ULevelStreamingProfilingSubsystem

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 41 · prototype

```
ULevelStreamingProfilingSubsystem::ULevelStreamingProfilingSubsystem(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347402)

<a id="sym-1383052"></a>

## ULevelStreamingProfilingSubsystem::~ULevelStreamingProfilingSubsystem

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 42 · prototype

```
ULevelStreamingProfilingSubsystem::~ULevelStreamingProfilingSubsystem()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347403)

<a id="sym-1383053"></a>

## ULevelStreamingProfilingSubsystem::StartTracking

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 45 · prototype

```
void ULevelStreamingProfilingSubsystem::StartTracking()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347414)

Комментарий исходника

```
Begin recording timings for level streaming events.
```

<a id="sym-1383054"></a>

## ULevelStreamingProfilingSubsystem::StopTrackingAndReport

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 47 · prototype

```
void ULevelStreamingProfilingSubsystem::StopTrackingAndReport()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347415)

Комментарий исходника

```
Top recording timings for level streaming events and output a .tsv (tab separated values) file to the Profiling directory.
```

<a id="sym-1383055"></a>

## ULevelStreamingProfilingSubsystem::IsTracking

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 49 · function

```
bool ULevelStreamingProfilingSubsystem::IsTracking() const
```

AST · строки 49–49

```
49 Возвращает bIsTracking
```

<a id="sym-1383056"></a>

## ULevelStreamingProfilingSubsystem::PostReport

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 52 · function

```
void ULevelStreamingProfilingSubsystem::PostReport()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1383057"></a>

## ULevelStreamingProfilingSubsystem::GetLateStreamingDistanceSquared

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 56 · prototype

```
double ULevelStreamingProfilingSubsystem::GetLateStreamingDistanceSquared()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347404)

Комментарий исходника

```
Returns the squared distance (e.g. from world partition cell bounds) at which a level is considered to have streamed in too late.
```

<a id="sym-1383058"></a>

## ULevelStreamingProfilingSubsystem::RecordLevelStreamingCountsToCSV

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 59 · prototype

```
void ULevelStreamingProfilingSubsystem::RecordLevelStreamingCountsToCSV()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347422)

<a id="sym-1383059"></a>

## ULevelStreamingProfilingSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 64 · prototype

```
bool ULevelStreamingProfilingSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347405)

Комментарий исходника

```
WorldSubsystem interface
```

<a id="sym-1383060"></a>

## ULevelStreamingProfilingSubsystem::UpdateTrackingData

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 78 · function

```
void ULevelStreamingProfilingSubsystem::UpdateTrackingData(int32 TrackingIndex,FLevelStats & BaseStats,const ULevelStreaming * StreamingLevel,ELevelState PreviousState,ELevelState NewState)
```

AST · строки 78–83

```
83 Пустое тело функции.
```

<a id="sym-1383061"></a>

## ULevelStreamingProfilingSubsystem::AugmentReportHeader

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 90 · function

```
void ULevelStreamingProfilingSubsystem::AugmentReportHeader(FUtf8StringBuilderBase & Builder)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1383062"></a>

## ULevelStreamingProfilingSubsystem::AugmentReportRow

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 98 · function

```
void ULevelStreamingProfilingSubsystem::AugmentReportRow(FUtf8StringBuilderBase & Builder,int32 TrackingIndex)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1383063"></a>

## ULevelStreamingProfilingSubsystem::EnumToString

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 100 · prototype

```
const TCHAR * ULevelStreamingProfilingSubsystem::EnumToString(ULevelStreamingProfilingSubsystem::ELevelState State)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347410)

<a id="sym-1383064"></a>

## ULevelStreamingProfilingSubsystem::GetLevelStats

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 102 · prototype

```
TConstArrayView<FLevelStats> ULevelStreamingProfilingSubsystem::GetLevelStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1383065"></a>

## ULevelStreamingProfilingSubsystem::FActiveLevel::FActiveLevel

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 120 · function

```
ULevelStreamingProfilingSubsystem::FActiveLevel::FActiveLevel(int32 InStatsIndex)
```

AST · строки 120–123

```
121 Инициализирует — : StatsIndex(InStatsIndex)
122 Пустое тело функции.
```

<a id="sym-1383066"></a>

## ULevelStreamingProfilingSubsystem::FActiveLevel::~FActiveLevel

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 125 · prototype

```
ULevelStreamingProfilingSubsystem::FActiveLevel::~FActiveLevel()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383067"></a>

## ULevelStreamingProfilingSubsystem::FLevelStats::FLevelStats

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 135 · prototype

```
ULevelStreamingProfilingSubsystem::FLevelStats::FLevelStats()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383068"></a>

## ULevelStreamingProfilingSubsystem::FLevelStats::~FLevelStats

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 136 · prototype

```
ULevelStreamingProfilingSubsystem::FLevelStats::~FLevelStats()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383069"></a>

## ULevelStreamingProfilingSubsystem::OnLevelStreamingTargetStateChanged

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 167 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelStreamingTargetStateChanged(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LevelIfLoaded,ELevelStreamingState CurrentState,ELevelStreamingTargetState PrevTarget,ELevelStreamingTargetState NewTarget)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347421)

Комментарий исходника

```
Callbacks for level streaming status updates
```

<a id="sym-1383070"></a>

## ULevelStreamingProfilingSubsystem::OnLevelStreamingStateChanged

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 168 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelStreamingStateChanged(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LevelIfLoaded,ELevelStreamingState PrevState,ELevelStreamingState NewState)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347424)

<a id="sym-1383071"></a>

## ULevelStreamingProfilingSubsystem::OnLevelQueuedForLoading

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 170 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelQueuedForLoading(UWorld * World,const ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347425)

<a id="sym-1383072"></a>

## ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForLoading

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 171 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForLoading(UWorld * World,const ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347426)

<a id="sym-1383073"></a>

## ULevelStreamingProfilingSubsystem::OnLevelStartedAsyncLoading

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 172 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelStartedAsyncLoading(UWorld * World,const ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347428)

<a id="sym-1383074"></a>

## ULevelStreamingProfilingSubsystem::OnLevelFinishedAsyncLoading

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 173 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelFinishedAsyncLoading(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347429)

<a id="sym-1383075"></a>

## ULevelStreamingProfilingSubsystem::OnLevelQueuedForAddToWorld

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 174 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelQueuedForAddToWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347430)

<a id="sym-1383076"></a>

## ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForAddToWorld

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 175 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForAddToWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347431)

<a id="sym-1383077"></a>

## ULevelStreamingProfilingSubsystem::OnLevelStartedAddToWorld

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 176 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelStartedAddToWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347432)

<a id="sym-1383078"></a>

## ULevelStreamingProfilingSubsystem::OnLevelFinishedAddToWorld

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 177 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelFinishedAddToWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347433)

<a id="sym-1383079"></a>

## ULevelStreamingProfilingSubsystem::OnLevelQueuedForRemoveFromWorld

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 178 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelQueuedForRemoveFromWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347434)

<a id="sym-1383080"></a>

## ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForRemoveFromWorld

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 179 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForRemoveFromWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347435)

<a id="sym-1383081"></a>

## ULevelStreamingProfilingSubsystem::OnLevelStartedRemoveFromWorld

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 180 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelStartedRemoveFromWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347436)

<a id="sym-1383082"></a>

## ULevelStreamingProfilingSubsystem::OnLevelFinishedRemoveFromWorld

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 181 · prototype

```
void ULevelStreamingProfilingSubsystem::OnLevelFinishedRemoveFromWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347437)

<a id="sym-1383083"></a>

## ULevelStreamingProfilingSubsystem::OnStreamingLevelRemoved

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 182 · prototype

```
void ULevelStreamingProfilingSubsystem::OnStreamingLevelRemoved(UWorld * World,const ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347427)

<a id="sym-1383084"></a>

## ULevelStreamingProfilingSubsystem::MakeActiveLevel

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 184 · prototype

```
TUniquePtr<FActiveLevel> ULevelStreamingProfilingSubsystem::MakeActiveLevel(const ULevelStreaming * StreamingLevel,ELevelState InitialState,ULevel * LoadedLevel=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1383085"></a>

## ULevelStreamingProfilingSubsystem::UpdateLevelState

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 185 · prototype

```
void ULevelStreamingProfilingSubsystem::UpdateLevelState(FActiveLevel & Level,const ULevelStreaming * StreamingLevel,ELevelState NewState,double Time)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 192](symbols-1348.md#sym-1347412) · [строка 567](symbols-1348.md#sym-1347428) · [строка 593](symbols-1348.md#sym-1347429) · [строка 661](symbols-1348.md#sym-1347430)

<a id="sym-1383086"></a>

## ULevelStreamingProfilingSubsystem::FWorldLevelStreamingStats::Remove

Source/Runtime/Engine/Public/ProfilingDebugging/LevelStreamingProfilingSubsystem.h, строка 208 · function

```
void ULevelStreamingProfilingSubsystem::FWorldLevelStreamingStats::Remove(const ULevelStreaming * StreamingLevel)
```

AST · строки 208–213

```
210 Вызывает LevelsLoading.Remove(StreamingLevel)
211 Вызывает LevelsMakingVisible.Remove(StreamingLevel)
212 Вызывает LevelsMakingInvisible.Remove(StreamingLevel)
```

<a id="sym-1383087"></a>

## FMallocLeakReporter::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 39 · prototype

```
FMallocLeakReporter::DECLARE_MULTICAST_DELEGATE_TwoParams(FMallocLeakReportDelegate,const int32,const int32)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FMallocLeakReportDelegate,const int32,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1383088"></a>

## FMallocLeakReporter::Get

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 55 · prototype

```
FMallocLeakReporter & FMallocLeakReporter::Get()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347439)

Комментарий исходника

```
Return singleton instance
```

<a id="sym-1383089"></a>

## FMallocLeakReporter::Start

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 63 · prototype

```
void FMallocLeakReporter::Start(int32 FilterSize=0,float ReportOnTime=0.0f)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347441)

<a id="sym-1383090"></a>

## FMallocLeakReporter::Stop

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 68 · prototype

```
void FMallocLeakReporter::Stop()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347444)

Комментарий исходника

```
Stop tracking leaks
```

<a id="sym-1383091"></a>

## FMallocLeakReporter::Clear

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 73 · prototype

```
void FMallocLeakReporter::Clear()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347445)

Комментарий исходника

```
Clears all accumulated data
```

<a id="sym-1383092"></a>

## FMallocLeakReporter::IsEnabled

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 80 · function

```
bool FMallocLeakReporter::IsEnabled() const
```

AST · строки 80–80

```
80 Возвращает Enabled
```

<a id="sym-1383093"></a>

## FMallocLeakReporter::WriteReports

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 85 · prototype

```
int32 FMallocLeakReporter::WriteReports(const uint32 ReportFlags=EReportOption::ReportAll)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347447)

Комментарий исходника

```
Writes out a set of reports according to our defaults
```

<a id="sym-1383094"></a>

## FMallocLeakReporter::WriteReport

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 90 · prototype

```
int32 FMallocLeakReporter::WriteReport(const TCHAR * ReportName,const FMallocLeakReportOptions & Options)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347448)

Комментарий исходника

```
Writes out a report according to the passed in options
```

<a id="sym-1383095"></a>

## FMallocLeakReporter::SetDefaultLeakReportOptions

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 98 · function

```
void FMallocLeakReporter::SetDefaultLeakReportOptions(const FMallocLeakReportOptions & Options)
```

Выполняет присваивание DefaultLeakReportOptions из Options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в DefaultLeakReportOptions значение Options
```

<a id="sym-1383096"></a>

## FMallocLeakReporter::SetDefaultAllocReportOptions

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 109 · function

```
void FMallocLeakReporter::SetDefaultAllocReportOptions(const FMallocLeakReportOptions & Options)
```

Выполняет присваивание DefaultAllocReportOptions из Options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в DefaultAllocReportOptions значение Options
```

<a id="sym-1383097"></a>

## FMallocLeakReporter::FMallocLeakReporter

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 119 · prototype

```
FMallocLeakReporter::FMallocLeakReporter()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347440)

Комментарий исходника

```
Private constructor
```

<a id="sym-1383098"></a>

## FMallocLeakReporter::Checkpoint

Source/Runtime/Engine/Public/ProfilingDebugging/MallocLeakReporter.h, строка 124 · prototype

```
void FMallocLeakReporter::Checkpoint()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347446)

Комментарий исходника

```
Called internally to generate rate checkpoints
```

<a id="sym-1383099"></a>

## FStreamableManagerProfiling::TryInitialize

Source/Runtime/Engine/Public/ProfilingDebugging/StreamableManagerProfiling.h, строка 19 · prototype

```
void FStreamableManagerProfiling::TryInitialize()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347454)

<a id="sym-1383100"></a>

## FStreamableManagerProfiling::OnStreamableQueuedForAsyncLoad

Source/Runtime/Engine/Public/ProfilingDebugging/StreamableManagerProfiling.h, строка 21 · prototype

```
void FStreamableManagerProfiling::OnStreamableQueuedForAsyncLoad()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347455)

<a id="sym-1383101"></a>

## FStreamableManagerProfiling::OnStreamableCompleted

Source/Runtime/Engine/Public/ProfilingDebugging/StreamableManagerProfiling.h, строка 22 · prototype

```
void FStreamableManagerProfiling::OnStreamableCompleted(double Time)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347456)

<a id="sym-1383102"></a>

## FStreamableManagerProfiling::OnStreamablesCancelled

Source/Runtime/Engine/Public/ProfilingDebugging/StreamableManagerProfiling.h, строка 23 · prototype

```
void FStreamableManagerProfiling::OnStreamablesCancelled(int32 NumCancelled)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347457)

<a id="sym-1383103"></a>

## FStreamableManagerProfiling::OnJITLoaderCreated

Source/Runtime/Engine/Public/ProfilingDebugging/StreamableManagerProfiling.h, строка 24 · prototype

```
void FStreamableManagerProfiling::OnJITLoaderCreated()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347458)

<a id="sym-1383104"></a>

## FStreamableManagerProfiling::OnJITLoaderDestroyed

Source/Runtime/Engine/Public/ProfilingDebugging/StreamableManagerProfiling.h, строка 25 · prototype

```
void FStreamableManagerProfiling::OnJITLoaderDestroyed()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347459)

<a id="sym-1383105"></a>

## FStreamableManagerProfiling::OnAsyncLoadingFlushed

Source/Runtime/Engine/Public/ProfilingDebugging/StreamableManagerProfiling.h, строка 29 · prototype

```
void FStreamableManagerProfiling::OnAsyncLoadingFlushed()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347460)

<a id="sym-1383106"></a>

## FStreamableManagerProfiling::HandlePreLoadMap

Source/Runtime/Engine/Public/ProfilingDebugging/StreamableManagerProfiling.h, строка 30 · prototype

```
void FStreamableManagerProfiling::HandlePreLoadMap(const FString & MapName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347461)

<a id="sym-1383107"></a>

## FStreamableManagerProfiling::Reset

Source/Runtime/Engine/Public/ProfilingDebugging/StreamableManagerProfiling.h, строка 33 · prototype

```
void FStreamableManagerProfiling::Reset()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347462)

<a id="sym-1383108"></a>

## FTraceScreenshot::RequestScreenshot

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 28 · prototype

```
void FTraceScreenshot::RequestScreenshot(FString Name,bool bShowUI,const FLogCategoryAlias & LogCategory=LogCore)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347467)

<a id="sym-1383109"></a>

## FTraceScreenshot::TraceScreenshot

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 38 · prototype

```
void FTraceScreenshot::TraceScreenshot(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData,const FString & InScreenshotName,int32 DesiredX=-1)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347474)

Комментарий исходника

```
Add the provided screenshot to the trace.
@param InSizeX - The width of the screenshot.
@param InSizeY - The heigth of the screenshot.
@param InImageData - The data of the screenshot.
@param InScreenshotName - The name of the screenshot.
@param DesiredX - Optionally resize the image to the desired width before tracing. Aspect ratio is preserved.
```

<a id="sym-1383110"></a>

## FTraceScreenshot::TraceScreenshot

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 39 · prototype

```
void FTraceScreenshot::TraceScreenshot(int32 InSizeX,int32 InSizeY,const TArray<FLinearColor> & InImageData,const FString & InScreenshotName,int32 DesiredX=-1)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347475)

<a id="sym-1383111"></a>

## FTraceScreenshot::ShouldSuppressWritingToFile

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 44 · function

```
bool FTraceScreenshot::ShouldSuppressWritingToFile()
```

AST · строки 44–44

```
44 Возвращает bSuppressWritingToFile
```

<a id="sym-1383112"></a>

## FTraceScreenshot::Reset

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 49 · prototype

```
void FTraceScreenshot::Reset()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347476)

Комментарий исходника

```
Reset the internal state of the TraceScreenshot system.
```

<a id="sym-1383113"></a>

## FTraceScreenshot::FTraceScreenshot

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 52 · prototype

```
FTraceScreenshot::FTraceScreenshot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1383114"></a>

## FTraceScreenshot::FTraceScreenshot

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 53 · function

```
FTraceScreenshot::FTraceScreenshot(const FTraceScreenshot & Other)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1383115"></a>

## FTraceScreenshot::FTraceScreenshot

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 54 · function

```
FTraceScreenshot::FTraceScreenshot(const FTraceScreenshot && Other)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1383116"></a>

## FTraceScreenshot::operator =

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 55 · function

```
void FTraceScreenshot::operator =(const FTraceScreenshot & Other)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1383117"></a>

## FTraceScreenshot::~FTraceScreenshot

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 56 · prototype

```
FTraceScreenshot::~FTraceScreenshot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1383118"></a>

## FTraceScreenshot::Unbind

Source/Runtime/Engine/Public/ProfilingDebugging/TraceScreenshot.h, строка 57 · prototype

```
void FTraceScreenshot::Unbind()
```

Реализация для этой записи пока не установлена.

<a id="sym-1383119"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWorldStreamingTrace,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1383120"></a>

## UWorldStreamingTraceSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 61 · prototype

```
bool UWorldStreamingTraceSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Комментарий исходника

```
~ Begin UWorldSubsystem Interface.
```

<a id="sym-1383121"></a>

## UWorldStreamingTraceSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 62 · prototype

```
bool UWorldStreamingTraceSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347519)

<a id="sym-1383122"></a>

## UWorldStreamingTraceSubsystem::Initialize

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 67 · prototype

```
void UWorldStreamingTraceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347520)

Комментарий исходника

```
~ Begin USubsystem Interface.
```

<a id="sym-1383123"></a>

## UWorldStreamingTraceSubsystem::Deinitialize

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 68 · prototype

```
void UWorldStreamingTraceSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347521)

<a id="sym-1383124"></a>

## UWorldStreamingTraceSubsystem::TraceContainerStateChange

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 73 · prototype

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS void UWorldStreamingTraceSubsystem::TraceContainerStateChange(uint64 InContainerId,UE::WorldStreamingTrace::EStreamingContainerState InState)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 198](symbols-1348.md#sym-1347520) · [строка 217](symbols-1348.md#sym-1347521)

<a id="sym-1383125"></a>

## UWorldStreamingTraceSubsystem::EnsureContainerDescribed

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 75 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS void UWorldStreamingTraceSubsystem::EnsureContainerDescribed(uint64 InContainerId,uint64 InParentId,FStringView InName,FStringView InPackageName,const FBox & InBounds,const TArray<uint64> & InTags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 197](symbols-1348.md#sym-1347520)

<a id="sym-1383126"></a>

## UWorldStreamingTraceSubsystem::IsContainerDescribed

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 76 · prototype

```
bool UWorldStreamingTraceSubsystem::IsContainerDescribed(uint64 InContainerId) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347525)

<a id="sym-1383127"></a>

## UWorldStreamingTraceSubsystem::EnsureStreamingSourceDescribed

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 79 · prototype

```
void UWorldStreamingTraceSubsystem::EnsureStreamingSourceDescribed(uint64 InStreamingSourceId,FStringView InName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347528)

Комментарий исходника

```
Streaming Sources
```

<a id="sym-1383128"></a>

## UWorldStreamingTraceSubsystem::IsStreamingSourceDescribed

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 80 · prototype

```
bool UWorldStreamingTraceSubsystem::IsStreamingSourceDescribed(uint64 InStreamingSourceId) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347526)

<a id="sym-1383129"></a>

## UWorldStreamingTraceSubsystem::TraceStreamingSourceUpdate

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 81 · prototype

```
void UWorldStreamingTraceSubsystem::TraceStreamingSourceUpdate(uint64 InStreamingSourceId,const FVector & InLocation)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347527)

<a id="sym-1383130"></a>

## UWorldStreamingTraceSubsystem::FlushInactiveStreamingSources

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 83 · prototype

```
void UWorldStreamingTraceSubsystem::FlushInactiveStreamingSources()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347530)

Комментарий исходника

```
Call once per frame after all TraceStreamingSourceUpdate calls. Deactivates sources not updated this frame.
```

<a id="sym-1383131"></a>

## UWorldStreamingTraceSubsystem::EnsureTagGroupDescribed

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 86 · prototype

```
void UWorldStreamingTraceSubsystem::EnsureTagGroupDescribed(uint64 InTagGroupId,FStringView InTagGroupName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347531)

Комментарий исходника

```
Tags
```

<a id="sym-1383132"></a>

## UWorldStreamingTraceSubsystem::EnsureTagDescribed

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 87 · prototype

```
void UWorldStreamingTraceSubsystem::EnsureTagDescribed(uint64 InTagId,uint64 InTagGroupId,uint64 InParentId,FStringView InName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347532)

<a id="sym-1383133"></a>

## UWorldStreamingTraceSubsystem::ShouldTraceContainerPriorityThisFrame

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 93 · prototype

```
bool UWorldStreamingTraceSubsystem::ShouldTraceContainerPriorityThisFrame(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347535)

Комментарий исходника

```
Called on GT to decide whether the per-update priority sort in CaptureDebugCellsPriorityTraceData is worth doing this frame.
Returns true if the subsystem exists for InWorld, the channel is enabled, and the throttle interval (Trace.WorldStreaming.PriorityUpdateInterval) has elapsed since the last emit.
```

<a id="sym-1383134"></a>

## UWorldStreamingTraceSubsystem::TraceContainerPriorityBatch

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 94 · prototype

```
void UWorldStreamingTraceSubsystem::TraceContainerPriorityBatch(TArrayView<const uint64> InContainerIds,TArrayView<const float> InPriorities)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347536)

<a id="sym-1383135"></a>

## UWorldStreamingTraceSubsystem::TraceDependenciesForPackage

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 99 · prototype

```
void UWorldStreamingTraceSubsystem::TraceDependenciesForPackage(uint64 InContainerId,FName InPackageName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347537)

<a id="sym-1383136"></a>

## UWorldStreamingTraceSubsystem::TraceContainerDescription

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 103 · prototype

```
void UWorldStreamingTraceSubsystem::TraceContainerDescription(uint64 InContainerId,uint64 InParentId,FStringView InName,FStringView InPackageName,const FBox & InBounds,const TArray<uint64> & InTags)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347524)

<a id="sym-1383137"></a>

## UWorldStreamingTraceSubsystem::TraceStreamingSourceDescription

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 104 · prototype

```
void UWorldStreamingTraceSubsystem::TraceStreamingSourceDescription(uint64 InStreamingSourceId,FStringView InName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347529)

<a id="sym-1383138"></a>

## UWorldStreamingTraceSubsystem::TraceTagGroupDescription

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 105 · prototype

```
void UWorldStreamingTraceSubsystem::TraceTagGroupDescription(uint64 InTagGroupId,FStringView InTagGroupName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347533)

<a id="sym-1383139"></a>

## UWorldStreamingTraceSubsystem::TraceTagDescription

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 106 · prototype

```
void UWorldStreamingTraceSubsystem::TraceTagDescription(uint64 InTagId,uint64 InTagGroupId,uint64 InParentId,FStringView InName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347534)

<a id="sym-1383140"></a>

## UWorldStreamingTraceSubsystem::TraceContainerDependencies

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 109 · prototype

```
void UWorldStreamingTraceSubsystem::TraceContainerDependencies(uint64 InContainerId,TArrayView<const uint64> InDependencyIds)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347538)

<a id="sym-1383141"></a>

## UWorldStreamingTraceSubsystem::ResolveAndEnsurePackageNamesMapped

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 110 · prototype

```
void UWorldStreamingTraceSubsystem::ResolveAndEnsurePackageNamesMapped(TArrayView<const uint64> InPackageIds)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347539)

<a id="sym-1383142"></a>

## UWorldStreamingTraceSubsystem::ResolveAndTracePackageNames

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 130 · prototype

```
void UWorldStreamingTraceSubsystem::ResolveAndTracePackageNames(TArrayView<const uint64> InPackageIds)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347540)

<a id="sym-1383143"></a>

## UWorldStreamingTraceSubsystem::OnNameMappingBuildComplete

Source/Runtime/Engine/Public/ProfilingDebugging/WorldStreamingTrace.h, строка 131 · prototype

```
void UWorldStreamingTraceSubsystem::OnNameMappingBuildComplete()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347541)

<a id="sym-1383144"></a>

## PropertyAccess::FCopyBatchId::FCopyBatchId

Source/Runtime/Engine/Public/PropertyAccess.h, строка 40 · function

```
PropertyAccess::FCopyBatchId::FCopyBatchId(int32 InId)
```

AST · строки 40–42

```
41 Инициализирует — : Id(InId)
42 Пустое тело функции.
```

<a id="sym-1383145"></a>

## PropertyAccess::PostLoadLibrary

Source/Runtime/Engine/Public/PropertyAccess.h, строка 49 · prototype

```
void PropertyAccess::PostLoadLibrary(FPropertyAccessLibrary & InLibrary)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347560)

<a id="sym-1383146"></a>

## PropertyAccess::PatchPropertyOffsets

Source/Runtime/Engine/Public/PropertyAccess.h, строка 55 · prototype

```
void PropertyAccess::PatchPropertyOffsets(FPropertyAccessLibrary & InLibrary)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347561)

Комментарий исходника

```
Called to patch up library after it is loaded or linked
This converts all FName-based paths into node-based paths that provide an optimized way of accessing properties.
```

<a id="sym-1383147"></a>

## PropertyAccess::ProcessCopies

Source/Runtime/Engine/Public/PropertyAccess.h, строка 61 · prototype

```
void PropertyAccess::ProcessCopies(UObject * InObject,const FPropertyAccessLibrary & InLibrary,const FCopyBatchId & InBatchId)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347563)

Комментарий исходника

```
Process a 'tick' of a property access instance. 
Note internally allocates via FMemStack and pushes its own FMemMark
```

<a id="sym-1383148"></a>

## PropertyAccess::ProcessCopies

Source/Runtime/Engine/Public/PropertyAccess.h, строка 64 · prototype

```
void PropertyAccess::ProcessCopies(UObject * InObject,const FPropertyAccessLibrary & InLibrary,EPropertyAccessCopyBatch InBatchType)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347562)

<a id="sym-1383149"></a>

## PropertyAccess::ProcessCopy

Source/Runtime/Engine/Public/PropertyAccess.h, строка 70 · prototype

```
void PropertyAccess::ProcessCopy(UObject * InObject,const FPropertyAccessLibrary & InLibrary,const FCopyBatchId & InBatchId,int32 InCopyIndex,TFunctionRef<void (const FProperty *,void *)> InPostCopyOperation)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347565)

Комментарий исходника

```
Process a single copy 
Note that this can potentially allocate via FMemStack, so inserting FMemMark before a number of these calls is recommended
```

<a id="sym-1383150"></a>

## PropertyAccess::ProcessCopy

Source/Runtime/Engine/Public/PropertyAccess.h, строка 73 · prototype

```
void PropertyAccess::ProcessCopy(UObject * InObject,const FPropertyAccessLibrary & InLibrary,EPropertyAccessCopyBatch InBatchType,int32 InCopyIndex,TFunctionRef<void (const FProperty *,void *)> InPostCopyOperation)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347564)

<a id="sym-1383151"></a>

## PropertyAccess::BindEvents

Source/Runtime/Engine/Public/PropertyAccess.h, строка 76 · prototype

```
void PropertyAccess::BindEvents(UObject * InObject,const FPropertyAccessLibrary & InLibrary)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347567)

<a id="sym-1383152"></a>

## PropertyAccess::GetEventId

Source/Runtime/Engine/Public/PropertyAccess.h, строка 79 · prototype

```
int32 PropertyAccess::GetEventId(const UClass * InClass,TArrayView<const FName> InPath)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347568)

<a id="sym-1383153"></a>

## PropertyAccess::GetAccessAddress

Source/Runtime/Engine/Public/PropertyAccess.h, строка 82 · prototype

```
void PropertyAccess::GetAccessAddress(UObject * InObject,const FPropertyAccessLibrary & InLibrary,int32 InAccessIndex,TFunctionRef<void (const FProperty *,void *)> InFunction)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347566)

Комментарий исходника

```
Gets the property and address of the specified access, minimally-resolving all compiled-in indirections
```

<a id="sym-1383154"></a>

## FPropertyAccessIndirection::FPropertyAccessIndirection

Source/Runtime/Engine/Public/PropertyAccess.h, строка 131 · prototype

```
FPropertyAccessIndirection::FPropertyAccessIndirection()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383155"></a>

## FPropertyAccessIndirectionChain::FPropertyAccessIndirectionChain

Source/Runtime/Engine/Public/PropertyAccess.h, строка 175 · prototype

```
FPropertyAccessIndirectionChain::FPropertyAccessIndirectionChain()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383156"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/PropertyAccess.h, строка 234 · prototype

```
ENUM_CLASS_FLAGS(EPropertyAccessSegmentFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1383157"></a>

## FPropertyAccessSegment::FPropertyAccessSegment

Source/Runtime/Engine/Public/PropertyAccess.h, строка 242 · prototype

```
FPropertyAccessSegment::FPropertyAccessSegment()
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383158"></a>

## FPropertyAccessPath::FPropertyAccessPath

Source/Runtime/Engine/Public/PropertyAccess.h, строка 280 · function

```
FPropertyAccessPath::FPropertyAccessPath()
```

AST · строки 280–284

```
281 Инициализирует — : PathSegmentStartIndex(INDEX_NONE) , PathSegmentCount(INDEX_NONE)
283 Пустое тело функции.
```

<a id="sym-1383159"></a>

## FPropertyAccessCopy::FPropertyAccessCopy

Source/Runtime/Engine/Public/PropertyAccess.h, строка 362 · prototype

```
FPropertyAccessCopy::FPropertyAccessCopy()
```

Явное объявление · строки 362–362

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383160"></a>

## FPropertyAccessCopyBatch::FPropertyAccessCopyBatch

Source/Runtime/Engine/Public/PropertyAccess.h, строка 389 · prototype

```
FPropertyAccessCopyBatch::FPropertyAccessCopyBatch()
```

Явное объявление · строки 389–389

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383161"></a>

## FPropertyAccessLibrary::FPropertyAccessLibrary

Source/Runtime/Engine/Public/PropertyAccess.h, строка 405 · prototype

```
FPropertyAccessLibrary::FPropertyAccessLibrary()
```

Явное объявление · строки 405–405

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383162"></a>

## FPropertyAccessLibrary::FPropertyAccessLibrary

Source/Runtime/Engine/Public/PropertyAccess.h, строка 407 · prototype

```
FPropertyAccessLibrary::FPropertyAccessLibrary(const FPropertyAccessLibrary & Other)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347558)

<a id="sym-1383163"></a>

## FPropertyAccessLibrary::operator =

Source/Runtime/Engine/Public/PropertyAccess.h, строка 408 · prototype

```
const FPropertyAccessLibrary & FPropertyAccessLibrary::operator =(const FPropertyAccessLibrary & Other)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347559)

<a id="sym-1383164"></a>

## FPropertyPairsMap::AddProperty

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 21 · function

```
void FPropertyPairsMap::AddProperty(FName InName,FName InValue=NAME_None)
```

Передаёт управление Properties.Add с аргументами InName, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Properties.Add(InName, InValue)
```

<a id="sym-1383165"></a>

## FPropertyPairsMap::HasProperty

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 32 · function

```
bool FPropertyPairsMap::HasProperty(FName InName) const
```

Возвращает результат GetProperty с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetProperty(InName)
```

<a id="sym-1383166"></a>

## FPropertyPairsMap::HasProperty

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 37 · function

```
bool FPropertyPairsMap::HasProperty(const TCHAR * InName) const
```

AST · строки 37–41

```
39 Объявляет — FName PropertyName(InName, FNAME_Find);
40 Возвращает !PropertyName.IsNone() && GetProperty(PropertyName)
```

<a id="sym-1383167"></a>

## FPropertyPairsMap::GetProperty

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 50 · function

```
bool FPropertyPairsMap::GetProperty(FName InName,FName * OutValue=nullptr) const
```

AST · строки 50–61

```
52 Если (const FName* ValuePtr = Properties.Find(InName))
54   Если (OutValue)
56     Записывает в *OutValue значение *ValuePtr
58   Возвращает true
60 Возвращает false
```

<a id="sym-1383168"></a>

## FPropertyPairsMap::GetProperty

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 63 · function

```
bool FPropertyPairsMap::GetProperty(const TCHAR * InName,FName * OutValue=nullptr) const
```

AST · строки 63–67

```
65 Объявляет — FName PropertyName(InName, FNAME_Find);
66 Возвращает !PropertyName.IsNone() && GetProperty(PropertyName, OutValue)
```

<a id="sym-1383169"></a>

## FPropertyPairsMap::operator ==

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 75 · function

```
bool FPropertyPairsMap::operator ==(const FPropertyPairsMap & InOther) const
```

Возвращает результат Properties.OrderIndependentCompareEqual с аргументами InOther.Properties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Properties.OrderIndependentCompareEqual(InOther.Properties)
```

<a id="sym-1383170"></a>

## FPropertyPairsMap::operator !=

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 80 · function

```
bool FPropertyPairsMap::operator !=(const FPropertyPairsMap & InOther) const
```

AST · строки 80–83

```
82 Возвращает !(*this == InOther)
```

<a id="sym-1383171"></a>

## operator <<

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 92 · function

```
FArchive & operator <<(FArchive & InAr,FPropertyPairsMap & InPropertyPairsMap)
```

Границы Ctags · строки 92–95

```
94 Возвращает InAr << InPropertyPairsMap.Properties
```

<a id="sym-1383172"></a>

## FPropertyPairsMap::ForEachProperty

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 103 · function

```
void FPropertyPairsMap::ForEachProperty(Func InFunc)
```

AST · строки 103–114

```
105 Объявляет — TOverrideVoidReturnInvoker Invoker(true, InFunc);
107 Перебор — for (auto [Name, Value] : Properties)
109   Если (!Invoker(Name, Value))
111     Завершает вызов без значения
```

<a id="sym-1383173"></a>

## FPropertyPairsMap::IsEmpty

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 117 · function

```
bool FPropertyPairsMap::IsEmpty() const
```

Возвращает результат Properties.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает Properties.IsEmpty()
```

<a id="sym-1383174"></a>

## FPropertyPairsMap::Num

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 123 · function

```
int32 FPropertyPairsMap::Num() const
```

Возвращает результат Properties.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает Properties.Num()
```

<a id="sym-1383175"></a>

## FPropertyPairsMap::ToString

Source/Runtime/Engine/Public/PropertyPairsMap.h, строка 133 · function

```
FString FPropertyPairsMap::ToString() const
```

AST · строки 133–161

```
135 Объявляет — TStringBuilder<1024> StringBuilder;
137 Вызывает StringBuilder.AppendChar(TEXT('('))
139 Если (Properties.Num())
141   Перебор — for (auto [Name, Value] : Properties)
143     Вызывает StringBuilder.AppendChar(TEXT('('))
144     Вызывает StringBuilder.Append(Name.ToString())
146     Если (!Value.IsNone())
148       Вызывает StringBuilder.AppendChar(TEXT(','))
149       Вызывает StringBuilder.Append(Value.ToString())
152     Вызывает StringBuilder.AppendChar(TEXT(')'))
153     Вызывает StringBuilder.AppendChar(TEXT(','))
155   Вызывает StringBuilder.RemoveSuffix(1)
158 Вызывает StringBuilder.AppendChar(TEXT(')'))
160 Возвращает StringBuilder.ToString()
```

<a id="sym-1383176"></a>

## FTriangleRasterizer::DrawTriangle

Source/Runtime/Engine/Public/Raster.h, строка 21 · function

```
void FTriangleRasterizer::DrawTriangle(const InterpolantType & I0,const InterpolantType & I1,const InterpolantType & I2,const FVector2D & P0,const FVector2D & P1,const FVector2D & P2,bool BackFacing)
```

AST · строки 21–103

```
23 Объявляет — InterpolantType Interpolants[3] = { I0, I1, I2 };
24 Объявляет — FVector2f Points[3] = { FVector2f(P0), FVector2f(P1), FVector2f(P2) };
28 Если (Points[1].Y < Points[0].Y && Points[1].Y <= Points[2].Y)
30   Вызывает Exchange(Points[0], Points[1])
31   Вызывает Exchange(Interpolants[0], Interpolants[1])
33 Иначе
33   Если (Points[2].Y < Points[0].Y && Points[2].Y <= Points[1].Y)
35     Вызывает Exchange(Points[0], Points[2])
36     Вызывает Exchange(Interpolants[0], Interpolants[2])
41 Если (Points[1].Y > Points[2].Y)
43   Вызывает Exchange(Points[2], Points[1])
44   Вызывает Exchange(Interpolants[2], Interpolants[1])
48 Объявляет — float PointDiffY_1_0 = (Points[1].Y - Points[0].Y);
49 Если (FMath::IsNearlyZero(PointDiffY_1_0))
51   Записывает в PointDiffY_1_0 значение PointDiffY_1_0 >= 0.f ? UE_SMALL_NUMBER : -UE_SMALL_NUMBER
53 Объявляет — float PointDiffY_2_0 = (Points[2].Y - Points[0].Y);
54 Если (FMath::IsNearlyZero(PointDiffY_2_0))
56   Записывает в PointDiffY_2_0 значение PointDiffY_2_0 >= 0.f ? UE_SMALL_NUMBER : -UE_SMALL_NUMBER
58 Объявляет — float PointDiffY_2_1 = (Points[2].Y - Points[1].Y);
59 Если (FMath::IsNearlyZero(PointDiffY_2_1))
61   Записывает в PointDiffY_2_1 значение PointDiffY_2_1 >= 0.f ? UE_SMALL_NUMBER : -UE_SMALL_NUMBER
66 Объявляет — float TopMinDiffX = (Points[1].X - Points[0].X) / PointDiffY_1_0, TopMaxDiffX = (Points[2].X - Points[0].X) / PointDiffY_2_0;
68 Объявляет — InterpolantType TopMinDiffInterpolant = (Interpolants[1] - Interpolants[0]) / PointDiffY_1_0, TopMaxDiffInterpolant = (Interpolants[2] - Interpolants[0]) / PointDiffY_2_0;
71 Объявляет — float BottomMinDiffX = (Points[2].X - Points[1].X) / PointDiffY_2_1, BottomMaxDiffX = (Points[2].X - Points[0].X) / PointDiffY_2_0;
73 Объявляет — InterpolantType BottomMinDiffInterpolant = (Interpolants[2] - Interpolants[1]) / PointDiffY_2_1, BottomMaxDiffInterpolant = (Interpolants[2] - Interpolants[0]) / PointDiffY_2_0;
76 Вызывает DrawTriangleTrapezoid( Interpolants[0], TopMinDiffInterpolant, Interpolants[0], TopMaxDiffInterpolant, Points[0].X, TopMinDiffX, Points[0].X, TopMaxDiffX, Points[0].Y, Points[1].Y, BackFacing )
90 Вызывает DrawTriangleTrapezoid( Interpolants[1], BottomMinDiffInterpolant, Interpolants[0] + TopMaxDiffInterpolant * PointDiffY_1_0, BottomMaxDiffInterpolant, Points[1].X, BottomMinDiffX, Points[0].X + TopMaxDiffX * PointDiffY_1_0, BottomMaxDiffX, Points[1].Y, Points[2].Y, BackFacing )
```

<a id="sym-1383177"></a>

## FTriangleRasterizer::FTriangleRasterizer

Source/Runtime/Engine/Public/Raster.h, строка 105 · function

```
FTriangleRasterizer::FTriangleRasterizer(const RasterPolicyType & InRasterPolicy)
```

AST · строки 105–105

```
105 Инициализирует — : RasterPolicyType(InRasterPolicy)
105 Пустое тело функции.
```

<a id="sym-1383178"></a>

## FTriangleRasterizer::DrawTriangleTrapezoid

Source/Runtime/Engine/Public/Raster.h, строка 109 · function

```
void FTriangleRasterizer::DrawTriangleTrapezoid(const InterpolantType & TopMinInterpolant,const InterpolantType & DeltaMinInterpolant,const InterpolantType & TopMaxInterpolant,const InterpolantType & DeltaMaxInterpolant,float TopMinX,float DeltaMinX,float TopMaxX,float DeltaMaxX,float InMinY,float InMaxY,bool BackFacing)
```

AST · строки 109–152

```
123 Объявляет — int32 IntMinY = FMath::Clamp(FMath::CeilToInt(InMinY),RasterPolicyType::GetMinY(),RasterPolicyType::GetMaxY() + 1), IntMaxY = FMath::Clamp(FMath::CeilToInt(InMaxY),RasterPolicyType::GetMinY(),RasterPolicyType::GetMaxY() + 1);
126 Цикл — for(int32 IntY = IntMinY;IntY < IntMaxY;IntY++)
128   Объявляет — float Y = IntY - InMinY;
129   Объявляет — float LocalMinX = TopMinX + DeltaMinX * Y;
130   Объявляет — float LocalMaxX = TopMaxX + DeltaMaxX * Y;
131   Объявляет — InterpolantType MinInterpolant = TopMinInterpolant + DeltaMinInterpolant * Y, MaxInterpolant = TopMaxInterpolant + DeltaMaxInterpolant * Y;
134   Если (LocalMinX > LocalMaxX)
136     Вызывает Exchange(LocalMinX,LocalMaxX)
137     Вызывает Exchange(MinInterpolant,MaxInterpolant)
140   Если (LocalMaxX > LocalMinX)
142     Объявляет — int32 IntMinX = FMath::Clamp(FMath::CeilToInt(LocalMinX),RasterPolicyType::GetMinX(),RasterPolicyType::GetMaxX() + 1), IntMaxX = FMath::Clamp(FMath::CeilToInt(LocalMaxX),RasterPolicyType::GetMinX(),RasterPolicyType::GetMaxX() + 1);
144     Объявляет — InterpolantType DeltaInterpolant = (MaxInterpolant - MinInterpolant) / (LocalMaxX - LocalMinX);
146     Цикл — for(int32 X = IntMinX;X < IntMaxX;X++)
148       Вызывает RasterPolicyType::ProcessPixel(X,IntY,MinInterpolant + DeltaInterpolant * (X - LocalMinX),BackFacing)
```

<a id="sym-1383179"></a>

## FRawIndexBuffer::CacheOptimize

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 25 · prototype

```
void FRawIndexBuffer::CacheOptimize()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347577)

Комментарий исходника

```
Orders a triangle list for better vertex cache coherency.
```

<a id="sym-1383180"></a>

## FRawIndexBuffer::InitRHI

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 28 · prototype

```
void FRawIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347578)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1383181"></a>

## FRawIndexBuffer16or32::FRawIndexBuffer16or32

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 38 · function

```
FRawIndexBuffer16or32::FRawIndexBuffer16or32()
```

AST · строки 38–41

```
39 Инициализирует — : b32Bit(true)
40 Пустое тело функции.
```

<a id="sym-1383182"></a>

## FRawIndexBuffer16or32::CacheOptimize

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 48 · prototype

```
void FRawIndexBuffer16or32::CacheOptimize()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347580)

Комментарий исходника

```
Orders a triangle list for better vertex cache coherency.
```

<a id="sym-1383183"></a>

## FRawIndexBuffer16or32::ComputeIndexWidth

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 53 · prototype

```
void FRawIndexBuffer16or32::ComputeIndexWidth()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347581)

Комментарий исходника

```
Computes whether index buffer should be 32 bit
```

<a id="sym-1383184"></a>

## FRawIndexBuffer16or32::ForceUse32Bit

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 59 · function

```
void FRawIndexBuffer16or32::ForceUse32Bit(bool bIn32Bit)
```

Выполняет присваивание b32Bit из bIn32Bit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в b32Bit значение bIn32Bit
```

<a id="sym-1383185"></a>

## FRawIndexBuffer16or32::InitRHI

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 62 · prototype

```
void FRawIndexBuffer16or32::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347582)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1383186"></a>

## FIndexArrayView::FIndexArrayView

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 95 · function

```
FIndexArrayView::FIndexArrayView()
```

AST · строки 95–100

```
96 Инициализирует — : UntypedIndexData(nullptr) , NumIndices(0) , b32Bit(false)
99 Пустое тело функции.
```

<a id="sym-1383187"></a>

## FIndexArrayView::FIndexArrayView

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 108 · function

```
FIndexArrayView::FIndexArrayView(const void * InIndexData,int32 InNumIndices,bool bIn32Bit)
```

AST · строки 108–113

```
109 Инициализирует — : UntypedIndexData(InIndexData) , NumIndices(InNumIndices) , b32Bit(bIn32Bit)
112 Пустое тело функции.
```

<a id="sym-1383188"></a>

## FIndexArrayView::operator []

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 116 · function

```
uint32 FIndexArrayView::operator [](int32 i)
```

AST · строки 116–116

```
116 Возвращает (uint32)(b32Bit ? ((const uint32*)UntypedIndexData)[i] : ((const uint16*)UntypedIndexData)[i])
```

<a id="sym-1383189"></a>

## FIndexArrayView::operator []

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 117 · function

```
uint32 FIndexArrayView::operator [](int32 i) const
```

AST · строки 117–117

```
117 Возвращает (uint32)(b32Bit ? ((const uint32*)UntypedIndexData)[i] : ((const uint16*)UntypedIndexData)[i])
```

<a id="sym-1383190"></a>

## FIndexArrayView::Num

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 118 · function

```
int32 FIndexArrayView::Num() const
```

AST · строки 118–118

```
118 Возвращает NumIndices
```

<a id="sym-1383191"></a>

## FRawStaticIndexBuffer::FRawStaticIndexBuffer

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 136 · prototype

```
FRawStaticIndexBuffer::FRawStaticIndexBuffer(bool InNeedsCPUAccess=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347584)

Комментарий исходника

```
Initialization constructor.
@param InNeedsCPUAccess	True if resource array data should be accessible by the CPU.
```

<a id="sym-1383192"></a>

## FRawStaticIndexBuffer::~FRawStaticIndexBuffer

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 137 · prototype

```
FRawStaticIndexBuffer::~FRawStaticIndexBuffer()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347585)

<a id="sym-1383193"></a>

## FRawStaticIndexBuffer::TrySetAllowCPUAccess

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 145 · function

```
bool FRawStaticIndexBuffer::TrySetAllowCPUAccess(bool bAllowCPUAccess)
```

AST · строки 145–150

```
147 Вызывает IndexStorage.SetAllowCPUAccess(bAllowCPUAccess)
149 Возвращает !bAllowCPUAccess || CachedNumIndices == 0 || IndexStorage.Num() > 0
```

<a id="sym-1383194"></a>

## FRawStaticIndexBuffer::SetIndex

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 157 · function

```
void FRawStaticIndexBuffer::SetIndex(const uint32 At,const uint32 NewIndexValue)
```

AST · строки 157–171

```
159 Вызывает check( At >= 0 && At < (uint32)IndexStorage.Num() )
161 Если ( b32Bit )
163   Объявляет — uint32* Indices32Bit = (uint32*)IndexStorage.GetData();
164   Записывает в Indices32Bit[ At ] значение NewIndexValue
166 Иначе
168   Объявляет — uint16* Indices16Bit = (uint16*)IndexStorage.GetData();
169   Записывает в Indices16Bit[ At ] значение (uint16)NewIndexValue
```

<a id="sym-1383195"></a>

## FRawStaticIndexBuffer::SetIndices

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 178 · prototype

```
void FRawStaticIndexBuffer::SetIndices(const TArray<uint32> & InIndices,EIndexBufferStride::Type DesiredStride)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347586)

Комментарий исходника

```
Set the indices stored within this buffer.
@param InIndices		The new indices to copy in to the buffer.
@param DesiredStride	The desired stride (16 or 32 bits).
```

<a id="sym-1383196"></a>

## FRawStaticIndexBuffer::InsertIndices

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 186 · prototype

```
void FRawStaticIndexBuffer::InsertIndices(const uint32 At,const uint32 * IndicesToAppend,const uint32 NumIndicesToAppend)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347587)

Комментарий исходника

```
Insert indices at the given position in the buffer
@param	At					Index to insert at
@param	IndicesToAppend		Pointer to the array of indices to insert
@param	NumIndicesToAppend	How many indices are in the IndicesToAppend array
```

<a id="sym-1383197"></a>

## FRawStaticIndexBuffer::AppendIndices

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 193 · prototype

```
void FRawStaticIndexBuffer::AppendIndices(const uint32 * IndicesToAppend,const uint32 NumIndicesToAppend)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347588)

Комментарий исходника

```
Append indices to the end of the buffer
@param	IndicesToAppend		Pointer to the array of indices to add to the end
@param	NumIndicesToAppend	How many indices are in the IndicesToAppend array
```

<a id="sym-1383198"></a>

## FRawStaticIndexBuffer::GetIndex

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 196 · function

```
uint32 FRawStaticIndexBuffer::GetIndex(const uint32 At) const
```

AST · строки 196–212

```
198 Вызывает check( At >= 0 && At < (uint32)IndexStorage.Num() )
199 Объявляет — uint32 IndexValue;
200 Если ( b32Bit )
202   Объявляет — const uint32* SrcIndices32Bit = (const uint32*)IndexStorage.GetData();
203   Записывает в IndexValue значение SrcIndices32Bit[ At ]
205 Иначе
207   Объявляет — const uint16* SrcIndices16Bit = (const uint16*)IndexStorage.GetData();
208   Записывает в IndexValue значение SrcIndices16Bit[ At ]
211 Возвращает IndexValue
```

<a id="sym-1383199"></a>

## FRawStaticIndexBuffer::RemoveIndicesAt

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 221 · prototype

```
void FRawStaticIndexBuffer::RemoveIndicesAt(const uint32 At,const uint32 NumIndicesToRemove)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347589)

Комментарий исходника

```
Removes indices from the buffer

@param	At	The index of the first index to remove
@param	NumIndicesToRemove	How many indices to remove
```

<a id="sym-1383200"></a>

## FRawStaticIndexBuffer::GetCopy

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 228 · prototype

```
void FRawStaticIndexBuffer::GetCopy(TArray<uint32> & OutIndices) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347590)

Комментарий исходника

```
Retrieve a copy of the indices in this buffer. Only valid if created with
NeedsCPUAccess set to true or the resource has not yet been initialized.
@param OutIndices	Array in which to store the copy of the indices.
```

<a id="sym-1383201"></a>

## FRawStaticIndexBuffer::ExpandTo32Bit

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 231 · prototype

```
void FRawStaticIndexBuffer::ExpandTo32Bit()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347591)

Комментарий исходника

```
Expands the 16bit index buffer to 32bit
```

<a id="sym-1383202"></a>

## FRawStaticIndexBuffer::AccessStream16

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 237 · prototype

```
const uint16 * FRawStaticIndexBuffer::AccessStream16() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347592)

Комментарий исходника

```
Get the direct read access to index data 
Only valid if NeedsCPUAccess = true and indices are 16 bit
```

<a id="sym-1383203"></a>

## FRawStaticIndexBuffer::AccessStream32

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 243 · prototype

```
const uint32 * FRawStaticIndexBuffer::AccessStream32() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347593)

Комментарий исходника

```
Get the direct read access to index data
Only valid if NeedsCPUAccess = true and indices are 32 bit
```

<a id="sym-1383204"></a>

## FRawStaticIndexBuffer::GetArrayView

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 253 · prototype

```
FIndexArrayView FRawStaticIndexBuffer::GetArrayView() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347594)

Комментарий исходника

```
Retrieves an array view in to the index buffer. The array view allows code
to retrieve indices as 32-bit regardless of how they are stored internally
without a copy. The array view is valid only if:
	The buffer was created with NeedsCPUAccess = true
	  OR the resource has not yet been initialized
	  AND SetIndices has not been called since.
```

<a id="sym-1383205"></a>

## FRawStaticIndexBuffer::GetNumIndices

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 258 · function

```
int32 FRawStaticIndexBuffer::GetNumIndices() const
```

AST · строки 258–261

```
260 Возвращает CachedNumIndices >= 0 ? CachedNumIndices : (b32Bit ? (IndexStorage.Num()/4) : (IndexStorage.Num()/2))
```

<a id="sym-1383206"></a>

## FRawStaticIndexBuffer::GetAllocatedSize

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 266 · function

```
SIZE_T FRawStaticIndexBuffer::GetAllocatedSize() const
```

Возвращает результат IndexStorage.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает IndexStorage.GetAllocatedSize()
```

<a id="sym-1383207"></a>

## FRawStaticIndexBuffer::GetAllowCPUAccess

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 271 · function

```
bool FRawStaticIndexBuffer::GetAllowCPUAccess() const
```

Возвращает результат IndexStorage.GetAllowCPUAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает IndexStorage.GetAllowCPUAccess()
```

<a id="sym-1383208"></a>

## FRawStaticIndexBuffer::GetIndexDataSize

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 277 · function

```
int32 FRawStaticIndexBuffer::GetIndexDataSize() const
```

Возвращает результат IndexStorage.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает IndexStorage.Num()
```

<a id="sym-1383209"></a>

## FRawStaticIndexBuffer::CreateRHIBuffer

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 280 · prototype

```
FBufferRHIRef FRawStaticIndexBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347595)

Комментарий исходника

```
Create an RHI index buffer with CPU data. CPU data may be discarded after creation (see TResourceArray::Discard)
```

<a id="sym-1383210"></a>

## FRawStaticIndexBuffer::InitRHIForStreaming

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 283 · prototype

```
void FRawStaticIndexBuffer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347596)

Комментарий исходника

```
Take over ownership of IntermediateBuffer
```

<a id="sym-1383211"></a>

## FRawStaticIndexBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 286 · prototype

```
void FRawStaticIndexBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347597)

Комментарий исходника

```
Release any GPU resource owned by the RHI object
```

<a id="sym-1383212"></a>

## FRawStaticIndexBuffer::Serialize

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 293 · prototype

```
void FRawStaticIndexBuffer::Serialize(FArchive & Ar,bool bNeedsCPUAccess)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347599)

Комментарий исходника

```
Serialization.
@param	Ar				Archive to serialize with
@param	bNeedsCPUAccess	Whether the elements need to be accessed by the CPU
```

<a id="sym-1383213"></a>

## FRawStaticIndexBuffer::SerializeMetaData

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 296 · prototype

```
void FRawStaticIndexBuffer::SerializeMetaData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347600)

Комментарий исходника

```
Serialize only meta data (e.g. number of indices) but not the actual index data
```

<a id="sym-1383214"></a>

## FRawStaticIndexBuffer::ClearMetaData

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 298 · prototype

```
void FRawStaticIndexBuffer::ClearMetaData()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347601)

<a id="sym-1383215"></a>

## FRawStaticIndexBuffer::Discard

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 304 · prototype

```
void FRawStaticIndexBuffer::Discard()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347602)

Комментарий исходника

```
Discard
discards the serialized data when it is not needed
```

<a id="sym-1383216"></a>

## FRawStaticIndexBuffer::InitRHI

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 307 · prototype

```
void FRawStaticIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347598)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1383217"></a>

## FRawStaticIndexBuffer::Is32Bit

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 309 · function

```
bool FRawStaticIndexBuffer::Is32Bit() const
```

AST · строки 309–309

```
309 Возвращает b32Bit
```

<a id="sym-1383218"></a>

## FRawStaticIndexBuffer16or32Interface::Serialize

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 328 · prototype

```
void FRawStaticIndexBuffer16or32Interface::Serialize(FArchive & Ar)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383219"></a>

## FRawStaticIndexBuffer16or32Interface::SerializeMetaData

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 330 · prototype

```
void FRawStaticIndexBuffer16or32Interface::SerializeMetaData(FArchive & Ar)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383220"></a>

## FRawStaticIndexBuffer16or32Interface::SetMetaData

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 332 · prototype

```
void FRawStaticIndexBuffer16or32Interface::SetMetaData(int32 InCachedNumIndices)
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383221"></a>

## FRawStaticIndexBuffer16or32Interface::GetNeedsCPUAccess

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 339 · prototype

```
bool FRawStaticIndexBuffer16or32Interface::GetNeedsCPUAccess() const
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383222"></a>

## FRawStaticIndexBuffer16or32Interface::Num

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 341 · prototype

```
int32 FRawStaticIndexBuffer16or32Interface::Num() const
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383223"></a>

## FRawStaticIndexBuffer16or32Interface::AddItem

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 342 · prototype

```
int32 FRawStaticIndexBuffer16or32Interface::AddItem(uint32 Val)
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383224"></a>

## FRawStaticIndexBuffer16or32Interface::Get

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 343 · prototype

```
uint32 FRawStaticIndexBuffer16or32Interface::Get(uint32 Idx) const
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383225"></a>

## FRawStaticIndexBuffer16or32Interface::GetPointerTo

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 344 · prototype

```
void * FRawStaticIndexBuffer16or32Interface::GetPointerTo(uint32 Idx)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383226"></a>

## FRawStaticIndexBuffer16or32Interface::Insert

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 345 · prototype

```
void FRawStaticIndexBuffer16or32Interface::Insert(int32 Idx,int32 Num=1)
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383227"></a>

## FRawStaticIndexBuffer16or32Interface::Remove

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 346 · prototype

```
void FRawStaticIndexBuffer16or32Interface::Remove(int32 Idx,int32 Num=1)
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383228"></a>

## FRawStaticIndexBuffer16or32Interface::Empty

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 347 · prototype

```
void FRawStaticIndexBuffer16or32Interface::Empty(int32 Slack=0)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383229"></a>

## FRawStaticIndexBuffer16or32Interface::GetResourceDataSize

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 348 · prototype

```
int32 FRawStaticIndexBuffer16or32Interface::GetResourceDataSize() const
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383230"></a>

## FRawStaticIndexBuffer16or32Interface::GetSRV

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 351 · function

```
FRHIShaderResourceView * FRawStaticIndexBuffer16or32Interface::GetSRV() const
```

AST · строки 351–354

```
353 Возвращает SRVValue
```

<a id="sym-1383231"></a>

## FRawStaticIndexBuffer16or32Interface::GetOrCreateSRV

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 358 · prototype

```
FShaderResourceViewRHIRef FRawStaticIndexBuffer16or32Interface::GetOrCreateSRV(FRHICommandListBase & RHICmdList) const
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383232"></a>

## FRawStaticIndexBuffer16or32Interface::IsSRVCreatedByDefault

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 361 · prototype

```
bool FRawStaticIndexBuffer16or32Interface::IsSRVCreatedByDefault(bool bAllowCPUAccess) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347603)

<a id="sym-1383233"></a>

## FRawStaticIndexBuffer16or32Interface::IsShaderResource

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 362 · prototype

```
bool FRawStaticIndexBuffer16or32Interface::IsShaderResource(bool bAllowCPUAccess) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347604)

<a id="sym-1383234"></a>

## FRawStaticIndexBuffer16or32Interface::IsSRVNeeded

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 365 · prototype

```
bool FRawStaticIndexBuffer16or32Interface::IsSRVNeeded(bool bAllowCPUAccess) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347605)

<a id="sym-1383235"></a>

## FRawStaticIndexBuffer16or32Interface::InitRHIForStreaming

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 368 · prototype

```
void FRawStaticIndexBuffer16or32Interface::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,size_t IndexSize,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347606)

Комментарий исходника

```
Similar to Init/ReleaseRHI but only update existing SRV so references to the SRV stays valid
```

<a id="sym-1383236"></a>

## FRawStaticIndexBuffer16or32Interface::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 369 · prototype

```
void FRawStaticIndexBuffer16or32Interface::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347607)

<a id="sym-1383237"></a>

## FRawStaticIndexBuffer16or32Interface::CreateRHIIndexBufferInternal

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 371 · prototype

```
FBufferRHIRef FRawStaticIndexBuffer16or32Interface::CreateRHIIndexBufferInternal(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,const FName & InOwnerName,int32 IndexCount,size_t IndexSize,FResourceArrayInterface * ResourceArray,bool bIsShaderResource)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347608)

<a id="sym-1383238"></a>

## FRawStaticIndexBuffer16or32::FRawStaticIndexBuffer16or32

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 393 · function

```
FRawStaticIndexBuffer16or32::FRawStaticIndexBuffer16or32(bool InNeedsCPUAccess=false)
```

AST · строки 393–398

```
394 Инициализирует — : Indices(InNeedsCPUAccess) , CachedNumIndices(0)
397 Операция — static_assert(sizeof(INDEX_TYPE) == 2 || sizeof(INDEX_TYPE) == 4, "FRawStaticIndexBuffer16or32 must have a stride of 2 or 4 bytes.");
```

<a id="sym-1383239"></a>

## FRawStaticIndexBuffer16or32::InitRHI

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 403 · function

```
void FRawStaticIndexBuffer16or32::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 403–411

```
405 Записывает в IndexBufferRHI значение CreateRHIBuffer(RHICmdList)
407 Если (IsSRVCreatedByDefault(Indices.GetAllowCPUAccess()))
409   Записывает в SRVValue значение GetOrCreateSRV(RHICmdList)
```

<a id="sym-1383240"></a>

## FRawStaticIndexBuffer16or32::ReleaseRHI

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 413 · function

```
void FRawStaticIndexBuffer16or32::ReleaseRHI()
```

AST · строки 413–418

```
415 Вызывает FRawStaticIndexBuffer16or32Interface::ReleaseRHI()
417 Вызывает SRVValue.SafeRelease()
```

<a id="sym-1383241"></a>

## FRawStaticIndexBuffer16or32::GetOrCreateSRV

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 420 · function

```
FShaderResourceViewRHIRef FRawStaticIndexBuffer16or32::GetOrCreateSRV(FRHICommandListBase & RHICmdList) const
```

AST · строки 420–444

```
422 Если (SRVValue.IsValid())
424   Возвращает SRVValue
427 Если (!IndexBufferRHI)
429   Возвращает {}
432 Если (!IsShaderResource(Indices.GetAllowCPUAccess()))
434   Возвращает {}
437 Объявляет — FShaderResourceViewRHIRef ExternalSRV = RHICmdList.CreateShaderResourceView( IndexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(sizeof(INDEX_TYPE) == 2 ? PF_R16_UINT : PF_R32_UINT));
443 Возвращает ExternalSRV
```

<a id="sym-1383242"></a>

## FRawStaticIndexBuffer16or32::Serialize

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 451 · function

```
void FRawStaticIndexBuffer16or32::Serialize(FArchive & Ar)
```

AST · строки 451–455

```
453 Вызывает Indices.BulkSerialize(Ar)
454 Записывает в CachedNumIndices значение Indices.Num()
```

<a id="sym-1383243"></a>

## FRawStaticIndexBuffer16or32::SerializeMetaData

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 457 · function

```
void FRawStaticIndexBuffer16or32::SerializeMetaData(FArchive & Ar)
```

AST · строки 457–460

```
459 Операция — Ar << CachedNumIndices
```

<a id="sym-1383244"></a>

## FRawStaticIndexBuffer16or32::SetMetaData

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 462 · function

```
void FRawStaticIndexBuffer16or32::SetMetaData(int32 InCachedNumIndices)
```

Выполняет присваивание CachedNumIndices из InCachedNumIndices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 462–465

```
464 Записывает в CachedNumIndices значение InCachedNumIndices
```

<a id="sym-1383245"></a>

## FRawStaticIndexBuffer16or32::CacheOptimize

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 470 · prototype

```
void FRawStaticIndexBuffer16or32::CacheOptimize()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347609)

Комментарий исходника

```
Orders a triangle list for better vertex cache coherency.
```

<a id="sym-1383246"></a>

## FRawStaticIndexBuffer16or32::GetNeedsCPUAccess

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 477 · function

```
bool FRawStaticIndexBuffer16or32::GetNeedsCPUAccess() const
```

Возвращает результат Indices.GetAllowCPUAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–477

```
477 Возвращает Indices.GetAllowCPUAccess()
```

<a id="sym-1383247"></a>

## FRawStaticIndexBuffer16or32::Num

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 479 · function

```
int32 FRawStaticIndexBuffer16or32::Num() const
```

AST · строки 479–482

```
481 Возвращает CachedNumIndices
```

<a id="sym-1383248"></a>

## FRawStaticIndexBuffer16or32::AddItem

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 484 · function

```
int32 FRawStaticIndexBuffer16or32::AddItem(uint32 Val)
```

AST · строки 484–488

```
486 Операция — ++CachedNumIndices
487 Возвращает Indices.Add((INDEX_TYPE)Val)
```

<a id="sym-1383249"></a>

## FRawStaticIndexBuffer16or32::Get

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 490 · function

```
uint32 FRawStaticIndexBuffer16or32::Get(uint32 Idx) const
```

AST · строки 490–493

```
492 Возвращает (uint32)Indices[Idx]
```

<a id="sym-1383250"></a>

## FRawStaticIndexBuffer16or32::GetPointerTo

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 495 · function

```
void * FRawStaticIndexBuffer16or32::GetPointerTo(uint32 Idx)
```

AST · строки 495–498

```
497 Возвращает (void*)(&Indices[Idx])
```

<a id="sym-1383251"></a>

## FRawStaticIndexBuffer16or32::Insert

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 500 · function

```
void FRawStaticIndexBuffer16or32::Insert(int32 Idx,int32 Num)
```

AST · строки 500–505

```
502 Обновляет CachedNumIndices операцией += с Num
503 Вызывает Indices.InsertUninitialized(Idx, Num)
504 Вызывает check(CachedNumIndices == Indices.Num())
```

<a id="sym-1383252"></a>

## FRawStaticIndexBuffer16or32::Remove

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 507 · function

```
void FRawStaticIndexBuffer16or32::Remove(int32 Idx,int32 Num)
```

AST · строки 507–512

```
509 Обновляет CachedNumIndices операцией -= с Num
510 Вызывает Indices.RemoveAt(Idx, Num)
511 Вызывает check(CachedNumIndices == Indices.Num())
```

<a id="sym-1383253"></a>

## FRawStaticIndexBuffer16or32::Empty

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 514 · function

```
void FRawStaticIndexBuffer16or32::Empty(int32 Slack)
```

AST · строки 514–518

```
516 Вызывает Indices.Empty(Slack)
517 Записывает в CachedNumIndices значение 0
```

<a id="sym-1383254"></a>

## FRawStaticIndexBuffer16or32::GetResourceDataSize

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 520 · function

```
int32 FRawStaticIndexBuffer16or32::GetResourceDataSize() const
```

Возвращает результат Indices.GetResourceDataSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает Indices.GetResourceDataSize()
```

<a id="sym-1383255"></a>

## FRawStaticIndexBuffer16or32::AssignNewBuffer

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 525 · function

```
void FRawStaticIndexBuffer16or32::AssignNewBuffer(const TArray<INDEX_TYPE> & Buffer)
```

AST · строки 525–530

```
527 Операция — using IndexBufferType = typename TResourceArray<INDEX_TYPE, INDEXBUFFER_ALIGNMENT>::Super;
528 Записывает в Indices значение IndexBufferType(Buffer)
529 Записывает в CachedNumIndices значение Indices.Num()
```

<a id="sym-1383256"></a>

## FRawStaticIndexBuffer16or32::CreateRHIBuffer

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 533 · function

```
FBufferRHIRef FRawStaticIndexBuffer16or32::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

AST · строки 533–552

```
535 Если (CachedNumIndices)
539   Записывает в CachedNumIndices значение Indices.Num()
541   Возвращает CreateRHIIndexBufferInternal( RHICmdList, sizeof(INDEX_TYPE) == 4 ? TEXT("FRawStaticIndexBuffer32") : TEXT("FRawStaticIndexBuffer16"), GetOwnerName(), Indices.Num(), sizeof(INDEX_TYPE), &Indices, IsShaderResource(Indices.GetAllowCPUAccess()) )
551 Возвращает nullptr
```

<a id="sym-1383257"></a>

## FRawStaticIndexBuffer16or32::InitRHIForStreaming

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 555 · function

```
void FRawStaticIndexBuffer16or32::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 555–558

```
557 Вызывает FRawStaticIndexBuffer16or32Interface::InitRHIForStreaming(IntermediateBuffer, sizeof(INDEX_TYPE), Batcher)
```

<a id="sym-1383258"></a>

## FRawStaticIndexBuffer16or32::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/RawIndexBuffer.h, строка 560 · function

```
void FRawStaticIndexBuffer16or32::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

Передаёт управление FRawStaticIndexBuffer16or32Interface::ReleaseRHIForStreaming с аргументами Batcher. Сам вызов записан как отдельная инструкция.

AST · строки 560–563

```
562 Вызывает FRawStaticIndexBuffer16or32Interface::ReleaseRHIForStreaming(Batcher)
```

<a id="sym-1383259"></a>

## FRayTracingVisualizationData::FRayTracingVisualizationData

Source/Runtime/Engine/Public/RayTracingVisualizationData.h, строка 37 · prototype

```
FRayTracingVisualizationData::FRayTracingVisualizationData()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347610)

<a id="sym-1383260"></a>

## FRayTracingVisualizationData::HasOverrides

Source/Runtime/Engine/Public/RayTracingVisualizationData.h, строка 39 · prototype

```
bool FRayTracingVisualizationData::HasOverrides() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347615)

<a id="sym-1383261"></a>

## FRayTracingVisualizationData::ApplyOverrides

Source/Runtime/Engine/Public/RayTracingVisualizationData.h, строка 40 · prototype

```
FName FRayTracingVisualizationData::ApplyOverrides(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347616)

<a id="sym-1383262"></a>

## FRayTracingVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Public/RayTracingVisualizationData.h, строка 43 · prototype

```
FText FRayTracingVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347612)

Комментарий исходника

```
Get the display name of a named mode from the available mode map. *
```

<a id="sym-1383263"></a>

## FRayTracingVisualizationData::GetModeID

Source/Runtime/Engine/Public/RayTracingVisualizationData.h, строка 45 · prototype

```
int32 FRayTracingVisualizationData::GetModeID(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347613)

<a id="sym-1383264"></a>

## FRayTracingVisualizationData::GetModeTonemapped

Source/Runtime/Engine/Public/RayTracingVisualizationData.h, строка 47 · prototype

```
bool FRayTracingVisualizationData::GetModeTonemapped(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347614)

<a id="sym-1383265"></a>

## FRayTracingVisualizationData::GetModeMap

Source/Runtime/Engine/Public/RayTracingVisualizationData.h, строка 49 · function

```
const TModeMap & FRayTracingVisualizationData::GetModeMap() const
```

Границы Ctags · строки 49–52

```
51 Возвращает ModeMap
```

<a id="sym-1383266"></a>

## FRayTracingVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Public/RayTracingVisualizationData.h, строка 56 · prototype

```
void FRayTracingVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FModeType ModeType,int32 ModeID,bool bTonemapped,bool bHiddenInEditor=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347611)

<a id="sym-1383267"></a>

## FRayTracingVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Public/RayTracingVisualizationData.h, строка 66 · prototype

```
void FRayTracingVisualizationData::ConfigureConsoleCommand()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347617)

Комментарий исходника

```
Internal helper function for creating the visualization system console commands.
```

<a id="sym-1383268"></a>

## GetRayTracingVisualizationData

Source/Runtime/Engine/Public/RayTracingVisualizationData.h, строка 76 · prototype

```
FRayTracingVisualizationData & GetRayTracingVisualizationData()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347618)

<a id="sym-1383269"></a>

## FRectLightSceneProxy::FRectLightSceneProxy

Source/Runtime/Engine/Public/RectLightSceneProxy.h, строка 28 · prototype

```
FRectLightSceneProxy::FRectLightSceneProxy(const URectLightComponent * Component)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347621)

<a id="sym-1383270"></a>

## FRectLightSceneProxy::FRectLightSceneProxy

Source/Runtime/Engine/Public/RectLightSceneProxy.h, строка 29 · prototype

```
FRectLightSceneProxy::FRectLightSceneProxy(const FRectLightSceneProxyDesc & Desc)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347622)

<a id="sym-1383271"></a>

## FRectLightSceneProxy::~FRectLightSceneProxy

Source/Runtime/Engine/Public/RectLightSceneProxy.h, строка 30 · prototype

```
FRectLightSceneProxy::~FRectLightSceneProxy()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347623)

<a id="sym-1383272"></a>

## FRectLightSceneProxy::IsRectLight

Source/Runtime/Engine/Public/RectLightSceneProxy.h, строка 33 · prototype

```
bool FRectLightSceneProxy::IsRectLight() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347624)

Комментарий исходника

```
~Begin FLightSceneProxy Interface
```

<a id="sym-1383273"></a>

## FRectLightSceneProxy::HasSourceTexture

Source/Runtime/Engine/Public/RectLightSceneProxy.h, строка 34 · prototype

```
bool FRectLightSceneProxy::HasSourceTexture() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347625)

<a id="sym-1383274"></a>

## FRectLightSceneProxy::GetLightShaderParameters

Source/Runtime/Engine/Public/RectLightSceneProxy.h, строка 35 · prototype

```
void FRectLightSceneProxy::GetLightShaderParameters(FLightRenderParameters & OutLightParameters,uint32 Flags=0) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347626)

<a id="sym-1383275"></a>

## FRectLightSceneProxy::GetWholeSceneProjectedShadowInitializer

Source/Runtime/Engine/Public/RectLightSceneProxy.h, строка 36 · prototype

```
bool FRectLightSceneProxy::GetWholeSceneProjectedShadowInitializer(const FSceneViewFamily & ViewFamily,TArray<FWholeSceneProjectedShadowInitializer,TInlineAllocator<6>> & OutInitializers) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347627)

<a id="sym-1383276"></a>

## FRectLightSceneProxyDesc::FRectLightSceneProxyDesc

Source/Runtime/Engine/Public/RectLightSceneProxyDesc.h, строка 9 · prototype

```
FRectLightSceneProxyDesc::FRectLightSceneProxyDesc()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383277"></a>

## FRectLightSceneProxyDesc::~FRectLightSceneProxyDesc

Source/Runtime/Engine/Public/RectLightSceneProxyDesc.h, строка 10 · prototype

```
FRectLightSceneProxyDesc::~FRectLightSceneProxyDesc()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383278"></a>

## FRectLightSceneProxyDesc::Serialize

Source/Runtime/Engine/Public/RectLightSceneProxyDesc.h, строка 11 · prototype

```
void FRectLightSceneProxyDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347628)

<a id="sym-1383279"></a>

## GenerateObjectsClusters

Source/Runtime/Engine/Public/ReferenceCluster.h, строка 17 · prototype

```
TArray<TArray<FGuid>> GenerateObjectsClusters(const TArray<TPair<FGuid,TArray<FGuid>>> & InObjects)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347629)

Комментарий исходника

```
Creates a list of object clusters based on the provided references.

@param	InObjects Array of object GUIDs with their references. Each pair represents the GUID of an
		object and its list of references. References are expected to be part of the root object
		list, forming a closed set of n clusters.

@return	Array of reference clusters (e.g. group of objects referencing each other). For example, an
		input of n objects without any references will generate n clusters of a single object each.
```

<a id="sym-1383280"></a>

## FMeshBoneInfo::FMeshBoneInfo

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 26 · function

```
FMeshBoneInfo::FMeshBoneInfo()
```

AST · строки 26–26

```
26 Инициализирует — : Name(NAME_None), ParentIndex(INDEX_NONE)
26 Пустое тело функции.
```

<a id="sym-1383281"></a>

## FMeshBoneInfo::FMeshBoneInfo

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 28 · function

```
FMeshBoneInfo::FMeshBoneInfo(const FName & InName,const FString & InExportName,int32 InParentIndex)
```

AST · строки 28–34

```
29 Инициализирует — : Name(InName) , ParentIndex(InParentIndex) #if WITH_EDITORONLY_DATA , ExportName(InExportName)
34 Пустое тело функции.
```

<a id="sym-1383282"></a>

## FMeshBoneInfo::operator ==

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 36 · function

```
bool FMeshBoneInfo::operator ==(const FMeshBoneInfo & B) const
```

AST · строки 36–39

```
38 Возвращает (Name == B.Name)
```

<a id="sym-1383283"></a>

## FVirtualBoneRefData::FVirtualBoneRefData

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 51 · function

```
FVirtualBoneRefData::FVirtualBoneRefData(int32 InVBRefSkelIndex,int32 InSourceRefSkelIndex,int32 InTargetRefSkelIndex)
```

AST · строки 51–56

```
52 Инициализирует — : VBRefSkelIndex(InVBRefSkelIndex) , SourceRefSkelIndex(InSourceRefSkelIndex) , TargetRefSkelIndex(InTargetRefSkelIndex)
55 Пустое тело функции.
```

<a id="sym-1383284"></a>

## FReferenceSkeletonModifier::FReferenceSkeletonModifier

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 70 · function

```
FReferenceSkeletonModifier::FReferenceSkeletonModifier(FReferenceSkeleton & InRefSkel,const USkeleton * InSkeleton)
```

AST · строки 70–70

```
70 Инициализирует — : RefSkeleton(InRefSkel), Skeleton(InSkeleton)
70 Пустое тело функции.
```

<a id="sym-1383285"></a>

## FReferenceSkeletonModifier::FReferenceSkeletonModifier

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 71 · prototype

```
FReferenceSkeletonModifier::FReferenceSkeletonModifier(USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316300)

<a id="sym-1383286"></a>

## FReferenceSkeletonModifier::~FReferenceSkeletonModifier

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 72 · prototype

```
FReferenceSkeletonModifier::~FReferenceSkeletonModifier()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316301)

<a id="sym-1383287"></a>

## FReferenceSkeletonModifier::UpdateRefPoseTransform

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 75 · prototype

```
void FReferenceSkeletonModifier::UpdateRefPoseTransform(const int32 BoneIndex,const FTransform & BonePose)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316302)

Комментарий исходника

```
Update the reference pose transform of the specified bone
```

<a id="sym-1383288"></a>

## FReferenceSkeletonModifier::Add

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 78 · prototype

```
void FReferenceSkeletonModifier::Add(const FMeshBoneInfo & BoneInfo,const FTransform & BonePose,const bool bAllowMultipleRoots=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316303)

Комментарий исходника

```
Add a new bone. BoneName must not already exist! ParentIndex must be valid.
```

<a id="sym-1383289"></a>

## FReferenceSkeletonModifier::Remove

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 81 · prototype

```
void FReferenceSkeletonModifier::Remove(const FName & BoneName,const bool bRemoveChildren)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316304)

Комментарий исходника

```
Remove a bone. BoneName must be valid.
```

<a id="sym-1383290"></a>

## FReferenceSkeletonModifier::Rename

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 84 · prototype

```
void FReferenceSkeletonModifier::Rename(const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316305)

Комментарий исходника

```
Rename a bone. InOldName must be valid and InNewName not already a bone name.
```

<a id="sym-1383291"></a>

## FReferenceSkeletonModifier::SetParent

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 87 · prototype

```
int32 FReferenceSkeletonModifier::SetParent(const FName & InBoneName,const FName & InParentName,const bool bAllowMultipleRoots=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316306)

Комментарий исходника

```
Change bone's parent. InBoneName must be valid and InParentName can be Name_NONE to unparent.
```

<a id="sym-1383292"></a>

## FReferenceSkeletonModifier::FindBoneIndex

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 90 · prototype

```
int32 FReferenceSkeletonModifier::FindBoneIndex(const FName & BoneName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316307)

Комментарий исходника

```
Find Bone Index from BoneName. Precache as much as possible in speed critical sections!
```

<a id="sym-1383293"></a>

## FReferenceSkeletonModifier::GetRefBoneInfo

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 93 · prototype

```
const TArray<FMeshBoneInfo> & FReferenceSkeletonModifier::GetRefBoneInfo() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316308)

Комментарий исходника

```
Accessor to private data. Const so it can't be changed recklessly.
```

<a id="sym-1383294"></a>

## FReferenceSkeletonModifier::GetReferenceSkeleton

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 95 · function

```
const FReferenceSkeleton & FReferenceSkeletonModifier::GetReferenceSkeleton() const
```

Границы Ctags · строки 95–95

```
95 Возвращает RefSkeleton
```

<a id="sym-1383295"></a>

## FReferenceSkeleton::FReferenceSkeleton

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 101 · function

```
FReferenceSkeleton::FReferenceSkeleton(bool bInOnlyOneRootAllowed=true)
```

AST · строки 101–103

```
102 Инициализирует — :bOnlyOneRootAllowed(bInOnlyOneRootAllowed)
103 Пустое тело функции.
```

<a id="sym-1383296"></a>

## FReferenceSkeleton::InvalidateEndOfBranchCache

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 138 · function

```
void FReferenceSkeleton::InvalidateEndOfBranchCache() const
```

AST · строки 138–141

```
140 Вызывает CachedEndOfBranchIndicesRaw.Init(BRANCH_CACHE_INVALID_INDEX, RawRefBonePose.Num())
```

<a id="sym-1383297"></a>

## FReferenceSkeleton::RemoveIndividualBone

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 144 · function

```
bool FReferenceSkeleton::RemoveIndividualBone(int32 BoneIndex,TArray<int32> & OutBonesRemoved)
```

AST · строки 144–177

```
146 Объявляет — bool bRemoveThisBone = true;
149 Цикл — for(int32 CurrBoneIndex=BoneIndex+1; CurrBoneIndex < GetRawBoneNum(); CurrBoneIndex++)
151   Если ( RawRefBoneInfo[CurrBoneIndex].ParentIndex == BoneIndex )
153     Записывает в bRemoveThisBone значение false
154     Выходит из ближайшего цикла или switch — break;
158 Если (bRemoveThisBone)
161   Цикл — for(int32 CurrBoneIndex=BoneIndex+1; CurrBoneIndex < GetRawBoneNum(); CurrBoneIndex++)
163     Объявляет — FMeshBoneInfo& Bone = RawRefBoneInfo[CurrBoneIndex];
164     Если ( Bone.ParentIndex > BoneIndex )
166       Обновляет Bone.ParentIndex операцией -= с 1
170   Вызывает OutBonesRemoved.Add(BoneIndex)
171   Вызывает RawRefBonePose.RemoveAt(BoneIndex, 1)
172   Вызывает RawRefBoneInfo.RemoveAt(BoneIndex, 1)
174   Вызывает InvalidateEndOfBranchCache()
176 Возвращает bRemoveThisBone
```

<a id="sym-1383298"></a>

## FReferenceSkeleton::GetParentIndexInternal

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 179 · function

```
int32 FReferenceSkeleton::GetParentIndexInternal(const int32 BoneIndex,const TArray<FMeshBoneInfo> & BoneInfo) const
```

AST · строки 179–193

```
181 Если (!BoneInfo.IsValidIndex(BoneIndex))
183   Возвращает INDEX_NONE
185 Объявляет — const int32 ParentIndex = BoneInfo[BoneIndex].ParentIndex;
188 Вызывает checkSlow(!bOnlyOneRootAllowed || (((BoneIndex == 0) && (ParentIndex == INDEX_NONE)) || ((BoneIndex > 0) && BoneInfo.IsValidIndex(ParentIndex) && (ParentIndex < BoneIndex))))
192 Возвращает ParentIndex
```

<a id="sym-1383299"></a>

## FReferenceSkeleton::UpdateRefPoseTransform

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 195 · function

```
void FReferenceSkeleton::UpdateRefPoseTransform(const int32 BoneIndex,const FTransform & BonePose)
```

AST · строки 195–198

```
197 Записывает в RawRefBonePose[BoneIndex] значение BonePose
```

<a id="sym-1383300"></a>

## FReferenceSkeleton::Add

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 202 · function

```
void FReferenceSkeleton::Add(const FMeshBoneInfo & BoneInfo,const FTransform & BonePose)
```

AST · строки 202–221

```
205 Вызывает check(FindRawBoneIndex(BoneInfo.Name) == INDEX_NONE)
208 Вызывает checkSlow((RawRefBoneInfo.Num() == RawRefBonePose.Num()) && (RawRefBoneInfo.Num() == RawNameToIndexMap.Num()))
210 Объявляет — const int32 BoneIndex = RawRefBoneInfo.Add(BoneInfo);
211 Вызывает RawRefBonePose.Add(BonePose)
212 Вызывает RawNameToIndexMap.Add(BoneInfo.Name, BoneIndex)
215 Вызывает RawRefBonePose[BoneIndex].NormalizeRotation()
218 Вызывает check(!bOnlyOneRootAllowed || (((BoneIndex == 0) && (BoneInfo.ParentIndex == INDEX_NONE)) || ((BoneIndex > 0) && RawRefBoneInfo.IsValidIndex(BoneInfo.ParentIndex) && (BoneInfo.ParentIndex < BoneIndex))))
```

<a id="sym-1383301"></a>

## FReferenceSkeleton::Remove

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 224 · prototype

```
void FReferenceSkeleton::Remove(const FName InBoneName,const bool bRemoveChildren)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316311)

Комментарий исходника

```
Remove InBoneName and its children if bRemoveChildren == true.
```

<a id="sym-1383302"></a>

## FReferenceSkeleton::Rename

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 227 · prototype

```
void FReferenceSkeleton::Rename(const FName InBoneName,const FName InNewName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316315)

Комментарий исходника

```
Rename InBoneName with InNewName.
```

<a id="sym-1383303"></a>

## FReferenceSkeleton::SetParent

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 230 · prototype

```
int32 FReferenceSkeleton::SetParent(const FName InBoneName,const FName InParentName)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316322)

Комментарий исходника

```
Set InParentName as InBoneName's parent.
```

<a id="sym-1383304"></a>

## FReferenceSkeleton::GetRawSourceBoneIndex

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 233 · prototype

```
int32 FReferenceSkeleton::GetRawSourceBoneIndex(const USkeleton * Skeleton,const FName & SourceBoneName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316325)

Комментарий исходника

```
Help us translate a virtual bone source into a raw bone source (for evaluating virtual bone transform)
```

<a id="sym-1383305"></a>

## FReferenceSkeleton::GetChildrenInternal

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 236 · prototype

```
int32 FReferenceSkeleton::GetChildrenInternal(int32 InParentBoneIndex,TArray<int32> & OutChildren,const bool bRaw) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316341)

Комментарий исходника

```
very slow search function for all children (raw or final)
```

<a id="sym-1383306"></a>

## FReferenceSkeleton::GetCachedEndOfBranchIndex

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 239 · prototype

```
int32 FReferenceSkeleton::GetCachedEndOfBranchIndex(const int32 InBoneIndex) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316342)

Комментарий исходника

```
returns the index of the bone at the end of the branch belonging to the given one (uses cached result if there is one)
```

<a id="sym-1383307"></a>

## FReferenceSkeleton::RebuildRefSkeleton

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 242 · prototype

```
void FReferenceSkeleton::RebuildRefSkeleton(const USkeleton * Skeleton,bool bRebuildNameMap)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316326)

<a id="sym-1383308"></a>

## FReferenceSkeleton::GetNum

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 245 · function

```
int32 FReferenceSkeleton::GetNum() const
```

Возвращает результат FinalRefBoneInfo.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает FinalRefBoneInfo.Num()
```

<a id="sym-1383309"></a>

## FReferenceSkeleton::GetRawBoneNum

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 251 · function

```
int32 FReferenceSkeleton::GetRawBoneNum() const
```

Возвращает результат RawRefBoneInfo.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает RawRefBoneInfo.Num()
```

<a id="sym-1383310"></a>

## FReferenceSkeleton::GetRequiredVirtualBones

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 256 · function

```
const TArray<FBoneIndexType> & FReferenceSkeleton::GetRequiredVirtualBones() const
```

Границы Ctags · строки 256–256

```
256 Возвращает RequiredVirtualBones
```

<a id="sym-1383311"></a>

## FReferenceSkeleton::GetVirtualBoneRefData

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 258 · function

```
const TArray<FVirtualBoneRefData> & FReferenceSkeleton::GetVirtualBoneRefData() const
```

Границы Ctags · строки 258–258

```
258 Возвращает UsedVirtualBoneData
```

<a id="sym-1383312"></a>

## FReferenceSkeleton::GetRefBoneInfo

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 261 · function

```
const TArray<FMeshBoneInfo> & FReferenceSkeleton::GetRefBoneInfo() const
```

Границы Ctags · строки 261–264

```
263 Возвращает FinalRefBoneInfo
```

<a id="sym-1383313"></a>

## FReferenceSkeleton::GetRefBonePose

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 267 · function

```
const TArray<FTransform> & FReferenceSkeleton::GetRefBonePose() const
```

Границы Ctags · строки 267–270

```
269 Возвращает FinalRefBonePose
```

<a id="sym-1383314"></a>

## FReferenceSkeleton::GetRawRefBoneInfo

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 273 · function

```
const TArray<FMeshBoneInfo> & FReferenceSkeleton::GetRawRefBoneInfo() const
```

Границы Ctags · строки 273–276

```
275 Возвращает RawRefBoneInfo
```

<a id="sym-1383315"></a>

## FReferenceSkeleton::GetRawRefBonePose

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 279 · function

```
const TArray<FTransform> & FReferenceSkeleton::GetRawRefBonePose() const
```

Границы Ctags · строки 279–282

```
281 Возвращает RawRefBonePose
```

<a id="sym-1383316"></a>

## FReferenceSkeleton::GetRawNameToIndexMap

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 284 · function

```
const TMap<FName,int32> & FReferenceSkeleton::GetRawNameToIndexMap() const
```

Границы Ctags · строки 284–284

```
284 Возвращает RawNameToIndexMap
```

<a id="sym-1383317"></a>

## FReferenceSkeleton::GetRawRefBoneNames

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 287 · function

```
TArray<FName> FReferenceSkeleton::GetRawRefBoneNames() const
```

AST · строки 287–298

```
289 Объявляет — TArray<FName> BoneNames;
290 Вызывает BoneNames.Reserve(RawRefBoneInfo.Num())
292 Перебор — for (const FMeshBoneInfo& BoneInfo : RawRefBoneInfo)
294   Вызывает BoneNames.Add(BoneInfo.Name)
297 Возвращает BoneNames
```

<a id="sym-1383318"></a>

## FReferenceSkeleton::Empty

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 300 · function

```
void FReferenceSkeleton::Empty(int32 Size=0)
```

AST · строки 300–312

```
302 Вызывает RawRefBoneInfo.Empty(Size)
303 Вызывает RawRefBonePose.Empty(Size)
305 Вызывает FinalRefBoneInfo.Empty(Size)
306 Вызывает FinalRefBonePose.Empty(Size)
308 Вызывает RawNameToIndexMap.Empty(Size)
309 Вызывает FinalNameToIndexMap.Empty(Size)
311 Вызывает CachedEndOfBranchIndicesRaw.Empty(Size)
```

<a id="sym-1383319"></a>

## FReferenceSkeleton::FindBoneIndex

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 315 · function

```
int32 FReferenceSkeleton::FindBoneIndex(const FName & BoneName) const
```

AST · строки 315–328

```
317 Вызывает checkSlow(FinalRefBoneInfo.Num() == FinalNameToIndexMap.Num())
318 Объявляет — int32 BoneIndex = INDEX_NONE;
319 Если ( BoneName != NAME_None )
321   Объявляет — const int32* IndexPtr = FinalNameToIndexMap.Find(BoneName);
322   Если ( IndexPtr )
324     Записывает в BoneIndex значение *IndexPtr
327 Возвращает BoneIndex
```

<a id="sym-1383320"></a>

## FReferenceSkeleton::FindRawBoneIndex

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 331 · function

```
int32 FReferenceSkeleton::FindRawBoneIndex(const FName & BoneName) const
```

AST · строки 331–344

```
333 Вызывает checkSlow(RawRefBoneInfo.Num() == RawNameToIndexMap.Num())
334 Объявляет — int32 BoneIndex = INDEX_NONE;
335 Если (BoneName != NAME_None)
337   Объявляет — const int32* IndexPtr = RawNameToIndexMap.Find(BoneName);
338   Если (IndexPtr)
340     Записывает в BoneIndex значение *IndexPtr
343 Возвращает BoneIndex
```

<a id="sym-1383321"></a>

## FReferenceSkeleton::GetBoneName

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 346 · function

```
FName FReferenceSkeleton::GetBoneName(const int32 BoneIndex) const
```

AST · строки 346–349

```
348 Возвращает FinalRefBoneInfo[BoneIndex].Name
```

<a id="sym-1383322"></a>

## FReferenceSkeleton::GetParentIndex

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 351 · function

```
int32 FReferenceSkeleton::GetParentIndex(const int32 BoneIndex) const
```

Возвращает результат GetParentIndexInternal с аргументами BoneIndex, FinalRefBoneInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает GetParentIndexInternal(BoneIndex, FinalRefBoneInfo)
```

<a id="sym-1383323"></a>

## FReferenceSkeleton::GetRawParentIndex

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 356 · function

```
int32 FReferenceSkeleton::GetRawParentIndex(const int32 BoneIndex) const
```

Возвращает результат GetParentIndexInternal с аргументами BoneIndex, RawRefBoneInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает GetParentIndexInternal(BoneIndex, RawRefBoneInfo)
```

<a id="sym-1383324"></a>

## FReferenceSkeleton::IsValidIndex

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 361 · function

```
bool FReferenceSkeleton::IsValidIndex(int32 Index) const
```

AST · строки 361–364

```
363 Возвращает (FinalRefBoneInfo.IsValidIndex(Index))
```

<a id="sym-1383325"></a>

## FReferenceSkeleton::IsValidRawIndex

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 366 · function

```
bool FReferenceSkeleton::IsValidRawIndex(int32 Index) const
```

AST · строки 366–369

```
368 Возвращает (RawRefBoneInfo.IsValidIndex(Index))
```

<a id="sym-1383326"></a>

## FReferenceSkeleton::GetDepthBetweenBones

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 376 · function

```
int32 FReferenceSkeleton::GetDepthBetweenBones(const int32 BoneIndex,const int32 ParentBoneIndex) const
```

AST · строки 376–398

```
378 Если (BoneIndex >= ParentBoneIndex)
380   Объявляет — int32 CurBoneIndex = BoneIndex;
381   Объявляет — int32 Depth = 0;
383   Тело цикла — do
386     Если (CurBoneIndex == ParentBoneIndex)
388       Возвращает Depth
391     Записывает в CurBoneIndex значение FinalRefBoneInfo[CurBoneIndex].ParentIndex
392     Операция — ++Depth
383   Условие продолжения — (CurBoneIndex!=INDEX_NONE)
397 Возвращает INDEX_NONE
```

<a id="sym-1383327"></a>

## FReferenceSkeleton::BoneIsChildOf

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 400 · function

```
bool FReferenceSkeleton::BoneIsChildOf(const int32 ChildBoneIndex,const int32 ParentBoneIndex) const
```

AST · строки 400–422

```
402 Если (ParentBoneIndex != INDEX_NONE)
406   Если (ChildBoneIndex > ParentBoneIndex)
408     Объявляет — int32 BoneIndex = GetParentIndex(ChildBoneIndex);
409     Тело цикла — do
411       Если (BoneIndex == ParentBoneIndex)
413         Возвращает true
415       Записывает в BoneIndex значение GetParentIndex(BoneIndex)
409     Условие продолжения — (BoneIndex != INDEX_NONE)
421 Возвращает false
```

<a id="sym-1383328"></a>

## FReferenceSkeleton::RemoveDuplicateBones

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 424 · prototype

```
void FReferenceSkeleton::RemoveDuplicateBones(const UObject * Requester,TArray<FBoneIndexType> & DuplicateBones)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316327)

<a id="sym-1383329"></a>

## FReferenceSkeleton::RemoveBonesByName

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 427 · function

```
TArray<int32> FReferenceSkeleton::RemoveBonesByName(USkeleton * Skeleton,const TArray<FName> & BonesToRemove)
```

AST · строки 427–445

```
429 Объявляет — TArray<int32> BonesRemoved;
431 Объявляет — const int32 NumBones = GetRawBoneNum();
432 Цикл — for(int32 BoneIndex=NumBones-1; BoneIndex>=0; BoneIndex--)
434   Объявляет — FMeshBoneInfo& Bone = RawRefBoneInfo[BoneIndex];
436   Если (BonesToRemove.Contains(Bone.Name))
438     Вызывает RemoveIndividualBone(BoneIndex, BonesRemoved)
442 Объявляет — const bool bRebuildNameMap = true;
443 Вызывает RebuildRefSkeleton(Skeleton, bRebuildNameMap)
444 Возвращает BonesRemoved
```

<a id="sym-1383330"></a>

## FReferenceSkeleton::RebuildNameToIndexMap

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 447 · prototype

```
void FReferenceSkeleton::RebuildNameToIndexMap()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316328)

<a id="sym-1383331"></a>

## FReferenceSkeleton::EnsureParentsExist

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 450 · prototype

```
void FReferenceSkeleton::EnsureParentsExist(TArray<FBoneIndexType> & InOutBoneSortedArray) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316338)

Комментарий исходника

```
Ensure parent exists in the given input sorted array. Insert parent to the array. The result should be sorted.
```

<a id="sym-1383332"></a>

## FReferenceSkeleton::EnsureParentsExistAndSort

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 453 · prototype

```
void FReferenceSkeleton::EnsureParentsExistAndSort(TArray<FBoneIndexType> & InOutBoneUnsortedArray) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316340)

Комментарий исходника

```
Ensure parent exists in the given input array. Insert parent to the array. The result should be sorted.
```

<a id="sym-1383333"></a>

## FReferenceSkeleton::GetDataSize

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 455 · prototype

```
SIZE_T FReferenceSkeleton::GetDataSize() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316329)

<a id="sym-1383334"></a>

## FReferenceSkeleton::GetRawBoneAbsoluteTransforms

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 459 · prototype

```
void FReferenceSkeleton::GetRawBoneAbsoluteTransforms(TArray<FTransform> & OutAbsoluteTransforms) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316332)

Комментарий исходника

```
Return all the non-virtual bone poses as absolute transforms (i.e. relative to the origin, rather than the parent bone).
This function will resize the array to store the transforms, with no re-allocation if shrinking
```

<a id="sym-1383335"></a>

## FReferenceSkeleton::GetBoneAbsoluteTransforms

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 463 · prototype

```
void FReferenceSkeleton::GetBoneAbsoluteTransforms(TArray<FTransform> & OutAbsoluteTransforms) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316333)

Комментарий исходника

```
Return all the bone poses as absolute transforms (i.e. relative to the origin, rather than the parent bone).
This function will resize the array to store the transforms, with no re-allocation if shrinking
```

<a id="sym-1383336"></a>

## FReferenceSkeleton::GetRawBoneAbsoluteTransform

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 466 · prototype

```
FTransform FReferenceSkeleton::GetRawBoneAbsoluteTransform(const int32 InRawBoneIndex) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316334)

Комментарий исходника

```
Return a single non-virtual bone's pose as absolute transform (i.e. relative to the origin, rather than the parent bone).
```

<a id="sym-1383337"></a>

## FReferenceSkeleton::GetBoneAbsoluteTransform

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 469 · prototype

```
FTransform FReferenceSkeleton::GetBoneAbsoluteTransform(const int32 InBoneIndex) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316335)

Комментарий исходника

```
Return a single bone's pose as absolute transform (i.e. relative to the origin, rather than the parent bone).
```

<a id="sym-1383338"></a>

## FReferenceSkeleton::GetRawChildrenIndicesCached

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 472 · prototype

```
void FReferenceSkeleton::GetRawChildrenIndicesCached(const int32 BoneIndex,TArray<int32> & OutChildren) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316336)

Комментарий исходника

```
lazy-cached for fast access to children and recursive children
```

<a id="sym-1383339"></a>

## FReferenceSkeleton::GetRawChildrenIndicesRecursiveCached

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 473 · prototype

```
void FReferenceSkeleton::GetRawChildrenIndicesRecursiveCached(const int32 BoneIndex,TArray<int32> & OutChildren) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316337)

<a id="sym-1383340"></a>

## FReferenceSkeleton::GetDirectChildBones

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 476 · prototype

```
int32 FReferenceSkeleton::GetDirectChildBones(int32 ParentBoneIndex,TArray<int32> & Children) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316343)

Комментарий исходника

```
very slow search function for all children
```

<a id="sym-1383341"></a>

## FReferenceSkeleton::GetRawDirectChildBones

Source/Runtime/Engine/Public/ReferenceSkeleton.h, строка 477 · prototype

```
int32 FReferenceSkeleton::GetRawDirectChildBones(int32 ParentBoneIndex,TArray<int32> & Children) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316344)

<a id="sym-1383342"></a>

## FRemoteConsoleServer::ITransport::~ITransport

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 43 · prototype

```
FRemoteConsoleServer::ITransport::~ITransport()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383343"></a>

## FRemoteConsoleServer::ITransport::Send

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 44 · prototype

```
bool FRemoteConsoleServer::ITransport::Send(const char * Buffer,int32 BufferSize)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383344"></a>

## FRemoteConsoleServer::ITransport::Recv

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 47 · prototype

```
int32 FRemoteConsoleServer::ITransport::Recv(char * Buffer,int32 BufferSize,int32 TimeoutMs=-1)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383345"></a>

## FRemoteConsoleServer::IsHandshake

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 54 · prototype

```
bool FRemoteConsoleServer::IsHandshake(FAnsiStringView Data)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347645)

Комментарий исходника

```
Returns true if the data looks like a JSON-line handshake.
 NOTE: Callers pass the first recv() buffer directly. This assumes the full
 handshake (~35 bytes) arrives in one read, which holds on LAN devkit connections
 where it is sent as a single write(). Not robust against TCP fragmentation.
```

<a id="sym-1383346"></a>

## FRemoteConsoleServer::HandleConnection

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 57 · prototype

```
void FRemoteConsoleServer::HandleConnection(ITransport & Transport)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347646)

Комментарий исходника

```
Blocks calling thread for the connection lifetime.
```

<a id="sym-1383347"></a>

## FRemoteConsoleServer::FRecvBuffer::Fill

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 71 · prototype

```
bool FRemoteConsoleServer::FRecvBuffer::Fill(ITransport & Transport,int32 TimeoutMs=-1)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347641)

<a id="sym-1383348"></a>

## FRemoteConsoleServer::FRecvBuffer::ReadLine

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 72 · prototype

```
bool FRemoteConsoleServer::FRecvBuffer::ReadLine(TAnsiStringBuilder<512> & OutLine,ITransport & Transport,int32 TimeoutMs=-1)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347642)

<a id="sym-1383349"></a>

## FRemoteConsoleServer::FRecvBuffer::HasData

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 73 · prototype

```
bool FRemoteConsoleServer::FRecvBuffer::HasData(ITransport & Transport)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347643)

<a id="sym-1383350"></a>

## FRemoteConsoleServer::SendLine

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 76 · prototype

```
bool FRemoteConsoleServer::SendLine(ITransport & Transport,FStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347644)

<a id="sym-1383351"></a>

## FRemoteConsoleServer::FCompletionCache::IsValid

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 85 · function

```
bool FRemoteConsoleServer::FCompletionCache::IsValid(const FString & ForPrefix) const
```

AST · строки 85–90

```
87 Возвращает !Prefix.IsEmpty() && ForPrefix.StartsWith(Prefix) && (FPlatformTime::Seconds() - Timestamp) < CacheTTL
```

<a id="sym-1383352"></a>

## FRemoteConsoleServer::HandleExec

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 93 · prototype

```
void FRemoteConsoleServer::HandleExec(const FString & Command,FStringBuilderBase & Response)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347647)

<a id="sym-1383353"></a>

## FRemoteConsoleServer::HandleComplete

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 94 · prototype

```
void FRemoteConsoleServer::HandleComplete(const FString & Prefix,int32 Offset,int32 Limit,FCompletionCache & Cache,FStringBuilderBase & Response)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347651)

<a id="sym-1383354"></a>

## FRemoteConsoleServer::HandleGetVar

Source/Runtime/Engine/Public/RemoteConsoleServer.h, строка 96 · prototype

```
void FRemoteConsoleServer::HandleGetVar(const FString & VarName,FStringBuilderBase & Response)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347659)

<a id="sym-1383355"></a>

## IsAssetStreamingSuspended

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 22 · prototype

```
bool IsAssetStreamingSuspended()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354803)

<a id="sym-1383356"></a>

## FRenderAssetUpdateHelper::TickRenderAssetUpdateForGarbageCollection

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 29 · prototype

```
bool FRenderAssetUpdateHelper::TickRenderAssetUpdateForGarbageCollection(TRefCountPtr<FRenderAssetUpdate> RenderAssetUpdate)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354808)

<a id="sym-1383357"></a>

## FRenderAssetUpdate::FRenderAssetUpdate

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 61 · prototype

```
UE_API FRenderAssetUpdate::FRenderAssetUpdate(const UStreamableRenderAsset * InAsset)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354809)

<a id="sym-1383358"></a>

## FRenderAssetUpdate::Tick

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 69 · prototype

```
UE_API void FRenderAssetUpdate::Tick(EThreadType InCurrentThread)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354812)

Комментарий исходника

```
Do or schedule any pending work for a given texture.

@param InAsset - the texture/mesh being updated, this must be the same texture/mesh as the texture/mesh used to create this object.
@param InCurrentThread - the thread from which the tick is being called. Using TT_None ensures that no work will be immediately performed.
```

<a id="sym-1383359"></a>

## FRenderAssetUpdate::IsCompleted

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 72 · function

```
bool FRenderAssetUpdate::IsCompleted() const
```

Результат определяет оператор == для левого операнда TaskState и правого операнда TS_Done.

AST · строки 72–75

```
74 Возвращает TaskState == TS_Done
```

<a id="sym-1383360"></a>

## FRenderAssetUpdate::Abort

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 81 · function

```
void FRenderAssetUpdate::Abort()
```

Передаёт управление MarkAsCancelled без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает MarkAsCancelled()
```

<a id="sym-1383361"></a>

## FRenderAssetUpdate::CanAbandon

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 91 · function

```
bool FRenderAssetUpdate::CanAbandon() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–94

```
93 Возвращает false
```

<a id="sym-1383362"></a>

## FRenderAssetUpdate::OnAbandoned

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 99 · function

```
void FRenderAssetUpdate::OnAbandoned()
```

AST · строки 99–103

```
101 Вызывает check(CanAbandon())
102 Записывает в StreamableAsset значение nullptr
```

<a id="sym-1383363"></a>

## FRenderAssetUpdate::IsCancelled

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 106 · function

```
bool FRenderAssetUpdate::IsCancelled() const
```

AST · строки 106–109

```
108 Возвращает bIsCancelled
```

<a id="sym-1383364"></a>

## FRenderAssetUpdate::IsSuccessfullyFinished

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 112 · function

```
bool FRenderAssetUpdate::IsSuccessfullyFinished() const
```

AST · строки 112–115

```
114 Возвращает bSuccess
```

<a id="sym-1383365"></a>

## FRenderAssetUpdate::DoLock

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 118 · prototype

```
UE_API ETaskState FRenderAssetUpdate::DoLock()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354825)

Комментарий исходника

```
Perform a lock on the object, preventing any other thread from processing a pending task in Tick().
```

<a id="sym-1383366"></a>

## FRenderAssetUpdate::DoUnlock

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 121 · prototype

```
UE_API void FRenderAssetUpdate::DoUnlock(ETaskState PreviousTaskState)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354826)

Комментарий исходника

```
Release any lock on the object, allowing other thread to modify it.
```

<a id="sym-1383367"></a>

## FRenderAssetUpdate::IsLocked

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 123 · function

```
bool FRenderAssetUpdate::IsLocked() const
```

Результат определяет оператор == для левого операнда TaskState и правого операнда TS_Locked.

AST · строки 123–126

```
125 Возвращает TaskState == TS_Locked
```

<a id="sym-1383368"></a>

## FRenderAssetUpdate::GetRelevantThread

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 129 · prototype

```
EThreadType FRenderAssetUpdate::GetRelevantThread() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383369"></a>

## FRenderAssetUpdate::AddRef

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 133 · function

```
void FRenderAssetUpdate::AddRef() const
```

Передаёт управление NumRefs.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает NumRefs.Increment()
```

<a id="sym-1383370"></a>

## FRenderAssetUpdate::Release

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 138 · prototype

```
UE_API FReturnedRefCountValue FRenderAssetUpdate::Release() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354811)

<a id="sym-1383371"></a>

## FRenderAssetUpdate::GetRefCount

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 140 · function

```
FReturnedRefCountValue FRenderAssetUpdate::GetRefCount() const
```

AST · строки 140–143

```
142 Возвращает FReturnedRefCountValue{ static_cast<uint32>(NumRefs.GetValue()) }
```

<a id="sym-1383372"></a>

## FRenderAssetUpdate::~FRenderAssetUpdate

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 147 · prototype

```
UE_API FRenderAssetUpdate::~FRenderAssetUpdate()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354810)

<a id="sym-1383373"></a>

## FRenderAssetUpdate::TickInternal

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 149 · prototype

```
ETaskState FRenderAssetUpdate::TickInternal(EThreadType InCurrentThread,bool bCheckForSuspension)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383374"></a>

## FRenderAssetUpdate::MarkAsCancelled

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 152 · function

```
void FRenderAssetUpdate::MarkAsCancelled()
```

AST · строки 152–160

```
156 Если (TaskState != TS_Done)
158   Записывает в bIsCancelled значение true
```

<a id="sym-1383375"></a>

## FRenderAssetUpdate::MarkAsSuccessfullyFinished

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 162 · function

```
void FRenderAssetUpdate::MarkAsSuccessfullyFinished()
```

Выполняет присваивание bSuccess из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в bSuccess значение true
```

<a id="sym-1383376"></a>

## FRenderAssetUpdate::ScheduleGTTask

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 167 · prototype

```
UE_API void FRenderAssetUpdate::ScheduleGTTask()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354820)

<a id="sym-1383377"></a>

## FRenderAssetUpdate::ScheduleRenderTask

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 168 · prototype

```
UE_API void FRenderAssetUpdate::ScheduleRenderTask()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354821)

<a id="sym-1383378"></a>

## FRenderAssetUpdate::ScheduleAsyncTask

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 169 · prototype

```
UE_API void FRenderAssetUpdate::ScheduleAsyncTask()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354823)

<a id="sym-1383379"></a>

## FRenderAssetUpdate::FMipUpdateTask::FMipUpdateTask

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 177 · function

```
FRenderAssetUpdate::FMipUpdateTask::FMipUpdateTask(FRenderAssetUpdate * InPendingUpdate)
```

AST · строки 177–177

```
177 Инициализирует — : PendingUpdate(InPendingUpdate)
177 Пустое тело функции.
```

<a id="sym-1383380"></a>

## FRenderAssetUpdate::FMipUpdateTask::DoWork

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 179 · prototype

```
void FRenderAssetUpdate::FMipUpdateTask::DoWork()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354824)

<a id="sym-1383381"></a>

## FRenderAssetUpdate::FMipUpdateTask::GetStatId

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 181 · function

```
TStatId FRenderAssetUpdate::FMipUpdateTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMipUpdateTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMipUpdateTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1383382"></a>

## FRenderAssetUpdate::IterateInternalTick

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 233 · prototype

```
ETaskState FRenderAssetUpdate::IterateInternalTick(EThreadType InCurrentThread,bool bWasAlreadyLocked)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354813)

Комментарий исходника

```
Iterate calling internal tick as long as there is progress.
```

<a id="sym-1383383"></a>

## FRenderAssetUpdate::IterateInternalTickWithProfiling

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 237 · prototype

```
ETaskState FRenderAssetUpdate::IterateInternalTickWithProfiling(EThreadType InCurrentThread,bool bWasAlreadyLocked)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354814)

Комментарий исходника

```
Iterate calling internal tick as long as there is progress with added profiling.
```

<a id="sym-1383384"></a>

## TRenderAssetUpdate::TRenderAssetUpdate

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 259 · prototype

```
TRenderAssetUpdate::TRenderAssetUpdate(const UStreamableRenderAsset * InAsset)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311238)

<a id="sym-1383385"></a>

## TRenderAssetUpdate::PushTask

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 272 · prototype

```
void TRenderAssetUpdate::PushTask(const FContext & Context,EThreadType InTaskThread,const FCallback & InTaskCallback,EThreadType InCancelationThread,const FCallback & InCancelationCallback)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311239)

Комментарий исходника

```
Defines the next step to be executed. The next step will be executed by calling the callback on the specified thread.
The callback (for both success and cancelation) will only be executed if TaskSynchronization reaches 0.
If all requirements are immediately satisfied when calling the PushTask the relevant callback will be called immediately.

@param Context - The context defining which texture is being updated and on which thread this is being called.
@param InTaskThread - The thread on which to call the next step of the update, being TaskCallback.
@param InTaskCallback - The callback that will perform the next step of the update.
@param InCancelationThread - The thread on which to call the cancellation of the update (only if the update gets cancelled).
@param InCancelationCallback - The callback handling the cancellation of the update (only if the update gets cancelled).
```

<a id="sym-1383386"></a>

## TRenderAssetUpdate::GetRelevantThread

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 275 · function

```
EThreadType TRenderAssetUpdate::GetRelevantThread() const
```

Выбирает возвращаемое выражение по условию bIsCancelled. При истинном условии вычисляется CancelationThread, при ложном — TaskThread.

AST · строки 275–275

```
275 Возвращает bIsCancelled ? CancelationThread : TaskThread
```

<a id="sym-1383387"></a>

## TRenderAssetUpdate::TickInternal

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 288 · prototype

```
ETaskState TRenderAssetUpdate::TickInternal(EThreadType InCurrentThread,bool bCheckForSuspension)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311240)

<a id="sym-1383388"></a>

## TRenderAssetUpdate::ClearCallbacks

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 290 · function

```
void TRenderAssetUpdate::ClearCallbacks()
```

AST · строки 290–296

```
292 Записывает в TaskThread значение TT_None
293 Записывает в TaskCallback значение nullptr
294 Записывает в CancelationThread значение TT_None
295 Записывает в CancelationCallback значение nullptr
```

<a id="sym-1383389"></a>

## SuspendRenderAssetStreaming

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 299 · prototype

```
void SuspendRenderAssetStreaming()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354804)

<a id="sym-1383390"></a>

## ResumeRenderAssetStreaming

Source/Runtime/Engine/Public/RenderAssetUpdate.h, строка 300 · prototype

```
void ResumeRenderAssetStreaming()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354807)

<a id="sym-1383391"></a>

## FColorVertexBuffer::FColorVertexBuffer

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 25 · prototype

```
FColorVertexBuffer::FColorVertexBuffer()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347693)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1383392"></a>

## FColorVertexBuffer::~FColorVertexBuffer

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 28 · prototype

```
FColorVertexBuffer::~FColorVertexBuffer()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347695)

Комментарий исходника

```
Destructor.
```

<a id="sym-1383393"></a>

## FColorVertexBuffer::CleanUp

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 31 · prototype

```
void FColorVertexBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347696)

Комментарий исходника

```
Delete existing resources
```

<a id="sym-1383394"></a>

## FColorVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 33 · prototype

```
void FColorVertexBuffer::Init(uint32 InNumVertices,bool bNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347697)

<a id="sym-1383395"></a>

## FColorVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 39 · prototype

```
void FColorVertexBuffer::Init(const TArray<FStaticMeshBuildVertex> & InVertices,bool bNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347698)

Комментарий исходника

```
Initializes the buffer with the given vertices, used to convert legacy layouts.
@param InVertices - The vertices to initialize the buffer with.
```

<a id="sym-1383396"></a>

## FColorVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 40 · prototype

```
void FColorVertexBuffer::Init(const FConstMeshBuildVertexView & InVertices,bool bNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347699)

<a id="sym-1383397"></a>

## FColorVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 46 · prototype

```
void FColorVertexBuffer::Init(const FColorVertexBuffer & InVertexBuffer,bool bNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347700)

Комментарий исходника

```
Initializes this vertex buffer with the contents of the given vertex buffer.
@param InVertexBuffer - The vertex buffer to initialize from.
```

<a id="sym-1383398"></a>

## FColorVertexBuffer::AppendVertices

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 55 · prototype

```
bool FColorVertexBuffer::AppendVertices(const FStaticMeshBuildVertex * Vertices,const uint32 NumVerticesToAppend)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347701)

Комментарий исходника

```
Appends the specified vertices to the end of the buffer

@param	Vertices	The vertex data to be appended.  Must not be nullptr.
@param	NumVerticesToAppend		How many vertices should be added
@return	true if append operation is successful
```

<a id="sym-1383399"></a>

## FColorVertexBuffer::Serialize

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 63 · prototype

```
void FColorVertexBuffer::Serialize(FArchive & Ar,bool bNeedsCPUAccess)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347702)

Комментарий исходника

```
Serializer

@param	Ar					Archive to serialize with
@param	bInNeedsCPUAccess	Whether the elements need to be accessed by the CPU
```

<a id="sym-1383400"></a>

## FColorVertexBuffer::SerializeMetaData

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 65 · prototype

```
void FColorVertexBuffer::SerializeMetaData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347703)

<a id="sym-1383401"></a>

## FColorVertexBuffer::SetMetaData

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 67 · prototype

```
void FColorVertexBuffer::SetMetaData(uint32 InStride,uint32 InNumVertices)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347704)

<a id="sym-1383402"></a>

## FColorVertexBuffer::ClearMetaData

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 69 · prototype

```
void FColorVertexBuffer::ClearMetaData()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347705)

<a id="sym-1383403"></a>

## FColorVertexBuffer::ExportText

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 75 · prototype

```
void FColorVertexBuffer::ExportText(FString & ValueStr) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347706)

Комментарий исходника

```
Export the data to a string, used for editor Copy&Paste.
The method must not be called if there is no data.
```

<a id="sym-1383404"></a>

## FColorVertexBuffer::ImportText

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 81 · prototype

```
void FColorVertexBuffer::ImportText(const TCHAR * SourceText)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347707)

Комментарий исходника

```
Export the data from a string, used for editor Copy&Paste.
@param SourceText - must not be 0
```

<a id="sym-1383405"></a>

## FColorVertexBuffer::operator =

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 86 · prototype

```
void FColorVertexBuffer::operator =(const FColorVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347708)

Комментарий исходника

```
Specialized assignment operator, only used when importing LOD's.
```

<a id="sym-1383406"></a>

## FColorVertexBuffer::VertexColor

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 88 · function

```
FColor & FColorVertexBuffer::VertexColor(uint32 VertexIndex)
```

Границы Ctags · строки 88–92

```
90 Вызывает checkSlow(VertexIndex < GetNumVertices())
91 Возвращает *(FColor*)(Data + VertexIndex * Stride)
```

<a id="sym-1383407"></a>

## FColorVertexBuffer::VertexColor

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 94 · function

```
const FColor & FColorVertexBuffer::VertexColor(uint32 VertexIndex) const
```

Границы Ctags · строки 94–98

```
96 Вызывает checkSlow(VertexIndex < GetNumVertices())
97 Возвращает *(FColor*)(Data + VertexIndex * Stride)
```

<a id="sym-1383408"></a>

## FColorVertexBuffer::GetStride

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 101 · function

```
uint32 FColorVertexBuffer::GetStride() const
```

AST · строки 101–104

```
103 Возвращает Stride
```

<a id="sym-1383409"></a>

## FColorVertexBuffer::GetNumVertices

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 105 · function

```
uint32 FColorVertexBuffer::GetNumVertices() const
```

AST · строки 105–108

```
107 Возвращает NumVertices
```

<a id="sym-1383410"></a>

## FColorVertexBuffer::GetAllowCPUAccess

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 109 · prototype

```
bool FColorVertexBuffer::GetAllowCPUAccess() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347711)

<a id="sym-1383411"></a>

## FColorVertexBuffer::GetAllocatedSize

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 112 · prototype

```
uint32 FColorVertexBuffer::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347712)

Комментарий исходника

```
Useful for memory profiling.
```

<a id="sym-1383412"></a>

## FColorVertexBuffer::GetVertexColors

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 119 · prototype

```
void FColorVertexBuffer::GetVertexColors(TArray<FColor> & OutColors) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347709)

Комментарий исходника

```
Gets all vertex colors in the buffer

@param OutColors	The populated list of colors
```

<a id="sym-1383413"></a>

## FColorVertexBuffer::InitFromColorArray

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 127 · prototype

```
void FColorVertexBuffer::InitFromColorArray(const FColor * InColors,uint32 Count,uint32 Stride=sizeof (FColor),bool bNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347710)

Комментарий исходника

```
Load from a array of colors
@param InColors - must not be 0
@param Count - must be > 0
@param Stride - in bytes, usually sizeof(FColor) but can be 0 to use a single input color or larger.
```

<a id="sym-1383414"></a>

## FColorVertexBuffer::InitFromColorArray

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 133 · function

```
void FColorVertexBuffer::InitFromColorArray(const TArray<FColor> & InColors)
```

AST · строки 133–136

```
135 Вызывает InitFromColorArray(InColors.GetData(), InColors.Num())
```

<a id="sym-1383415"></a>

## FColorVertexBuffer::InitFromSingleColor

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 142 · function

```
void FColorVertexBuffer::InitFromSingleColor(const FColor & InColor,uint32 Count)
```

Передаёт управление InitFromColorArray с аргументами &InColor, Count, 0. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает InitFromColorArray(&InColor, Count, 0)
```

<a id="sym-1383416"></a>

## FColorVertexBuffer::CreateRHIBuffer

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 148 · prototype

```
FBufferRHIRef FColorVertexBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347713)

Комментарий исходника

```
Create an RHI vertex buffer with CPU data. CPU data may be discarded after creation (see TResourceArray::Discard)
```

<a id="sym-1383417"></a>

## FColorVertexBuffer::InitRHIForStreaming

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 151 · prototype

```
void FColorVertexBuffer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347714)

Комментарий исходника

```
Similar to Init/ReleaseRHI but only update existing SRV so references to the SRV stays valid
```

<a id="sym-1383418"></a>

## FColorVertexBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 152 · prototype

```
void FColorVertexBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347715)

<a id="sym-1383419"></a>

## FColorVertexBuffer::InitRHI

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 155 · prototype

```
void FColorVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347716)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1383420"></a>

## FColorVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 156 · prototype

```
void FColorVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347717)

<a id="sym-1383421"></a>

## FColorVertexBuffer::GetFriendlyName

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 157 · function

```
FString FColorVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "ColorOnly Mesh Vertices". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает TEXT("ColorOnly Mesh Vertices")
```

<a id="sym-1383422"></a>

## FColorVertexBuffer::BindColorVertexBuffer

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 159 · prototype

```
void FColorVertexBuffer::BindColorVertexBuffer(const class FVertexFactory * VertexFactory,struct FStaticMeshDataType & StaticMeshData) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347719)

<a id="sym-1383423"></a>

## FColorVertexBuffer::BindDefaultColorVertexBuffer

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 160 · prototype

```
void FColorVertexBuffer::BindDefaultColorVertexBuffer(const class FVertexFactory * VertexFactory,struct FStaticMeshDataType & StaticMeshData,NullBindStride BindStride)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347720)

<a id="sym-1383424"></a>

## FColorVertexBuffer::GetColorComponentsSRV

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 162 · function

```
FRHIShaderResourceView * FColorVertexBuffer::GetColorComponentsSRV() const
```

AST · строки 162–162

```
162 Возвращает ColorComponentsSRV
```

<a id="sym-1383425"></a>

## FColorVertexBuffer::GetVertexData

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 164 · function

```
void * FColorVertexBuffer::GetVertexData()
```

AST · строки 164–164

```
164 Возвращает Data
```

<a id="sym-1383426"></a>

## FColorVertexBuffer::GetVertexData

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 165 · function

```
const void * FColorVertexBuffer::GetVertexData() const
```

AST · строки 165–165

```
165 Возвращает Data
```

<a id="sym-1383427"></a>

## FColorVertexBuffer::AllocateData

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 186 · prototype

```
void FColorVertexBuffer::AllocateData(bool bNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347718)

Комментарий исходника

```
Allocates the vertex data storage type.
```

<a id="sym-1383428"></a>

## FColorVertexBuffer::FColorVertexBuffer

Source/Runtime/Engine/Public/Rendering/ColorVertexBuffer.h, строка 189 · prototype

```
FColorVertexBuffer::FColorVertexBuffer(const FColorVertexBuffer & rhs)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347694)

Комментарий исходника

```
Purposely hidden
```

<a id="sym-1383429"></a>

## ICustomRenderPass::~ICustomRenderPass

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 18 · prototype

```
ICustomRenderPass::~ICustomRenderPass()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383430"></a>

## ICustomRenderPass::GetTypeName

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 21 · prototype

```
const FName & ICustomRenderPass::GetTypeName() const
```

Явное объявление · строки 21–21

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1383431"></a>

## ICustomRenderPassUserData::~ICustomRenderPassUserData

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 35 · prototype

```
ICustomRenderPassUserData::~ICustomRenderPassUserData()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383432"></a>

## ICustomRenderPassUserData::GetTypeName

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 37 · prototype

```
const FName & ICustomRenderPassUserData::GetTypeName() const
```

Явное объявление · строки 37–37

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1383433"></a>

## FCustomRenderPassBase::FCustomRenderPassBase

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 92 · prototype

```
FCustomRenderPassBase::FCustomRenderPassBase()
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1383434"></a>

## FCustomRenderPassBase::FCustomRenderPassBase

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 93 · prototype

```
FCustomRenderPassBase::FCustomRenderPassBase(const FString & InDebugName,ERenderMode InRenderMode,ERenderOutput InRenderOutput,const FIntPoint & InRenderTargetSize)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347721)

<a id="sym-1383435"></a>

## FCustomRenderPassBase::~FCustomRenderPassBase

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 95 · prototype

```
FCustomRenderPassBase::~FCustomRenderPassBase()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383436"></a>

## FCustomRenderPassBase::BeginPass

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 98 · prototype

```
void FCustomRenderPassBase::BeginPass(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347722)

Комментарий исходника

```
Called before PreRender on render thread (only really useful for properly scoping render capture names)
```

<a id="sym-1383437"></a>

## FCustomRenderPassBase::PreRender

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 100 · prototype

```
void FCustomRenderPassBase::PreRender(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347724)

Комментарий исходника

```
Called before the pass is rendered on render thread, use it for prep tasks such as allocating render target.
```

<a id="sym-1383438"></a>

## FCustomRenderPassBase::PostRender

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 102 · prototype

```
void FCustomRenderPassBase::PostRender(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347725)

Комментарий исходника

```
Called after the pass is rendered on render thread, use it for post processing tasks such as applying additional shader effects to the render target.
```

<a id="sym-1383439"></a>

## FCustomRenderPassBase::EndPass

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 104 · prototype

```
void FCustomRenderPassBase::EndPass(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347726)

Комментарий исходника

```
Called after PostRender on render thread (only really useful for properly scoping render capture names)
```

<a id="sym-1383440"></a>

## FCustomRenderPassBase::GetSceneCaptureSource

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 108 · prototype

```
ESceneCaptureSource FCustomRenderPassBase::GetSceneCaptureSource() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347728)

Комментарий исходника

```
Convert output type into corresponding scene capture source type. This is because we use CopySceneCaptureComponentToTarget helper function
to copy the custom render pass render result from scene texture into the pass's render target.
```

<a id="sym-1383441"></a>

## FCustomRenderPassBase::PerformRenderCapture

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 111 · prototype

```
void FCustomRenderPassBase::PerformRenderCapture(ERenderCaptureType InRenderCaptureType,const FString & InFileName=FString ())
```

[Разбор связанной реализации](symbols-1348.md#sym-1347729)

Комментарий исходника

```
Perform a render capture when this pass runs if a render capture interface is registered
```

<a id="sym-1383442"></a>

## FCustomRenderPassBase::GetDebugName

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 113 · function

```
const FString & FCustomRenderPassBase::GetDebugName() const
```

Границы Ctags · строки 113–113

```
113 Возвращает DebugName
```

<a id="sym-1383443"></a>

## FCustomRenderPassBase::GetRenderMode

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 114 · function

```
ERenderMode FCustomRenderPassBase::GetRenderMode() const
```

AST · строки 114–114

```
114 Возвращает RenderMode
```

<a id="sym-1383444"></a>

## FCustomRenderPassBase::GetRenderOutput

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 115 · function

```
ERenderOutput FCustomRenderPassBase::GetRenderOutput() const
```

AST · строки 115–115

```
115 Возвращает RenderOutput
```

<a id="sym-1383445"></a>

## FCustomRenderPassBase::GetRenderTargetTexture

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 116 · function

```
FRDGTextureRef FCustomRenderPassBase::GetRenderTargetTexture() const
```

AST · строки 116–116

```
116 Возвращает RenderTargetTexture
```

<a id="sym-1383446"></a>

## FCustomRenderPassBase::GetRenderTargetSize

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 117 · function

```
const FIntPoint & FCustomRenderPassBase::GetRenderTargetSize() const
```

Границы Ctags · строки 117–117

```
117 Возвращает RenderTargetSize
```

<a id="sym-1383447"></a>

## FCustomRenderPassBase::IsTranslucentIncluded

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 120 · function

```
bool FCustomRenderPassBase::IsTranslucentIncluded() const
```

AST · строки 120–127

```
122 Возвращает bSceneColorWithTranslucent && (RenderOutput == FCustomRenderPassBase::ERenderOutput::SceneColorAndAlpha || RenderOutput == FCustomRenderPassBase::ERenderOutput::SceneColorNoAlpha || RenderOutput == FCustomRenderPassBase::ERenderOutput::SceneColorAndDepth || bSceneColorIsUserSceneTexture)
```

<a id="sym-1383448"></a>

## FCustomRenderPassBase::SetUserData

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 129 · prototype

```
void FCustomRenderPassBase::SetUserData(TUniquePtr<ICustomRenderPassUserData> && InUserData)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347730)

<a id="sym-1383449"></a>

## FCustomRenderPassBase::GetUserData

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 130 · prototype

```
ICustomRenderPassUserData * FCustomRenderPassBase::GetUserData(const FName & InTypeName) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347731)

<a id="sym-1383450"></a>

## FCustomRenderPassBase::GetUserDataTyped

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 133 · function

```
TEnableIf<TPointerIsConvertibleFromTo<UserDataType,ICustomRenderPassUserData>::Value,UserDataType>::Type * FCustomRenderPassBase::GetUserDataTyped() const
```

AST · строки 133–140

```
135 Если (ICustomRenderPassUserData* UserData = GetUserData(UserDataType::GetTypeNameStatic()))
137   Возвращает reinterpret_cast<UserDataType*>(UserData)
139 Возвращает nullptr
```

<a id="sym-1383451"></a>

## FCustomRenderPassBase::OnBeginPass

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 143 · function

```
void FCustomRenderPassBase::OnBeginPass(FRDGBuilder & GraphBuilder)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1383452"></a>

## FCustomRenderPassBase::OnPreRender

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 144 · function

```
void FCustomRenderPassBase::OnPreRender(FRDGBuilder & GraphBuilder)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1383453"></a>

## FCustomRenderPassBase::OnPostRender

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 145 · function

```
void FCustomRenderPassBase::OnPostRender(FRDGBuilder & GraphBuilder)
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1383454"></a>

## FCustomRenderPassBase::OnEndPass

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 146 · function

```
void FCustomRenderPassBase::OnEndPass(FRDGBuilder & GraphBuilder)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1383455"></a>

## FCustomRenderPassBase::OverrideRenderOutput

Source/Runtime/Engine/Public/Rendering/CustomRenderPass.h, строка 149 · function

```
void FCustomRenderPassBase::OverrideRenderOutput(ERenderOutput InRenderOutput)
```

Выполняет присваивание RenderOutput из InRenderOutput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в RenderOutput значение InRenderOutput
```

<a id="sym-1383456"></a>

## FExponentialHeightFogData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Rendering/ExponentialHeightFogData.h, строка 14 · prototype

```
FExponentialHeightFogData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1383457"></a>

## FExponentialHeightFogData::ClampToValidRanges

Source/Runtime/Engine/Public/Rendering/ExponentialHeightFogData.h, строка 32 · function

```
void FExponentialHeightFogData::ClampToValidRanges()
```

AST · строки 32–36

```
34 Записывает в FogDensity значение FMath::Clamp(FogDensity, 0.0f, 10.0f)
35 Записывает в FogHeightFalloff значение FMath::Clamp(FogHeightFalloff, 0.0f, 2.0f)
```

<a id="sym-1383458"></a>

## UE::MorphTargetVertexCodec::FQuantizedDelta::operator ==

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 29 · prototype

```
bool UE::MorphTargetVertexCodec::FQuantizedDelta::operator ==(const FQuantizedDelta &) const
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1383459"></a>

## UE::MorphTargetVertexCodec::FDeltaBatchHeader::operator ==

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 46 · prototype

```
bool UE::MorphTargetVertexCodec::FDeltaBatchHeader::operator ==(const FDeltaBatchHeader &) const
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1383460"></a>

## UE::MorphTargetVertexCodec::operator <<

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 48 · function

```
FArchive & UE::MorphTargetVertexCodec::operator <<(FArchive & Ar,FDeltaBatchHeader & InHeader)
```

Границы Ctags · строки 48–61

```
50 Операция — Ar << InHeader.DataOffset
51 Операция — Ar << InHeader.NumElements
52 Операция — Ar << InHeader.bTangents
53 Операция — Ar << InHeader.IndexBits
54 Операция — Ar << InHeader.PositionBits
55 Операция — Ar << InHeader.TangentZBits
56 Операция — Ar << InHeader.IndexMin
57 Операция — Ar << InHeader.PositionMin
58 Операция — Ar << InHeader.TangentZMin
60 Возвращает Ar
```

<a id="sym-1383461"></a>

## UE::MorphTargetVertexCodec::ComputePositionPrecision

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 65 · function

```
float UE::MorphTargetVertexCodec::ComputePositionPrecision(float InTargetPositionErrorTolerance)
```

AST · строки 65–69

```
67 Объявляет — constexpr float UnrealUnitPerMeter = 100.0f;
68 Возвращает InTargetPositionErrorTolerance * 2.0f * 1e-6f * UnrealUnitPerMeter
```

<a id="sym-1383462"></a>

## UE::MorphTargetVertexCodec::ComputeTangentPrecision

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 71 · function

```
float UE::MorphTargetVertexCodec::ComputeTangentPrecision()
```

AST · строки 71–74

```
73 Возвращает 1.0f / 2048.0f
```

<a id="sym-1383463"></a>

## UE::MorphTargetVertexCodec::Encode

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 94 · prototype

```
void UE::MorphTargetVertexCodec::Encode(TConstArrayView<FMorphTargetDelta> InMorphDeltas,const TBitArray<> * InVertexNeedsTangents,const float InPositionPrecision,const float InTangentZPrecision,TArray<FDeltaBatchHeader> & OutBatchHeaders,TArray<uint32> & OutCompressedVertices)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347741)

Комментарий исходника

```
Encodes the morph deltas, using the given precision, into a pair of arrays -- one to store the header
data that describes a bit-packed batch of vertices and another that stores the actual bit packed vertices
themselves.
Note that due to the compressor throwing away deltas that are under the precision threshold, the number of 
output deltas may not match the number of deltas that end up getting packed.
@param InMorphDeltas The list of morph deltas that will be compressed.
@param InVertexNeedsTangents An optional bit array of vertices that require tangents to be present. If nullptr,
   then all vertices are assumed to require tangents. Used to ignore compressing tangents on sections that compute
   them automatically at render time.
@param InPositionPrecision The precision required for the compression the position data. The greater this value
   the fewer bits are used for storing the resulting position values.
@param InTangentZPrecision The precision required for the compression the tangent data. The greater this value
   the fewer bits are used for storing the resulting tangent values.
@param OutBatchHeaders The list of block headers for each compressed block of morph deltas. Multiple headers are
   required since the final amount of bits required is dependent on the spread of position/tangent values within
   each block.
@param OutCompressedVertices The actual compressed data.
```

<a id="sym-1383464"></a>

## UE::MorphTargetVertexCodec::Decode

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 104 · prototype

```
void UE::MorphTargetVertexCodec::Decode(TConstArrayView<FDeltaBatchHeader> InBatchHeaders,TConstArrayView<uint32> InCompressedVertices,const float InPositionPrecision,const float InTangentZPrecision,TArray<FMorphTargetDelta> & OutMorphDeltas)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347744)

Комментарий исходника

```
Decode all the vertices given by the two arrays.
```

<a id="sym-1383465"></a>

## UE::MorphTargetVertexCodec::IterativeDecode

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 114 · prototype

```
bool UE::MorphTargetVertexCodec::IterativeDecode(uint64 & InOutNextItemToken,TConstArrayView<FDeltaBatchHeader> InBatchHeaders,TConstArrayView<uint32> InCompressedVertices,const float InPositionPrecision,const float InTangentZPrecision,FMorphTargetDelta & OutMorphTargetDelta)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347745)

Комментарий исходника

```
Iteratively decode a single morph target delta entry from the data stream. The InOutNextItemToken is an opaque value that should
 be initialized to zero for the first entry. It will be adjusted to point to the next entry after a successful decode.
```

<a id="sym-1383466"></a>

## UE::MorphTargetVertexCodec::ReadHeader

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 124 · prototype

```
void UE::MorphTargetVertexCodec::ReadHeader(FDeltaBatchHeader & OutBatchHeader,const TArrayView<const uint32> InData)
```

Комментарий исходника

```
Reads and decodes OutBatchHeader bits from InData.
```

<a id="sym-1383467"></a>

## UE::MorphTargetVertexCodec::WriteHeader

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 127 · prototype

```
void UE::MorphTargetVertexCodec::WriteHeader(const FDeltaBatchHeader & InBatchHeader,TArrayView<uint32> OutData)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347746)

Комментарий исходника

```
Encodes and writes InBatchHeader bits to OutData.
```

<a id="sym-1383468"></a>

## UE::MorphTargetVertexCodec::WriteQuantizedDeltas

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 132 · prototype

```
void UE::MorphTargetVertexCodec::WriteQuantizedDeltas(TConstArrayView<FQuantizedDelta> InQuantizedDeltas,const FDeltaBatchHeader & InBatchHeader,TArrayView<uint32> OutData)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347748)

Комментарий исходника

```
Encodes and writes the batch quantized data from InQuantizeDeletas to OutData. 
 OutData must be sufficiently large to hold the number of Dwords specified by InBatchHeader.
```

<a id="sym-1383469"></a>

## UE::MorphTargetVertexCodec::ReadQuantizedDeltas

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 141 · prototype

```
void UE::MorphTargetVertexCodec::ReadQuantizedDeltas(TArrayView<FQuantizedDelta> OutQuantizedDeltas,const FDeltaBatchHeader & InBatchHeader,TConstArrayView<uint32> InData)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347749)

Комментарий исходника

```
Reads and decodes the batch quantized data from InData to OutQuantizeDeletas.
 InData must be sufficiently large to hold the number of Dwords specified by InBatchHeader.
```

<a id="sym-1383470"></a>

## UE::MorphTargetVertexCodec::CalculateBatchDwords

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 148 · prototype

```
uint32 UE::MorphTargetVertexCodec::CalculateBatchDwords(const FDeltaBatchHeader & BatchHeader)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347750)

Комментарий исходника

```
Calculates the number of Dwords the batch data has from BatchHeader.
```

<a id="sym-1383471"></a>

## UE::MorphTargetVertexCodec::QuantizeDelta

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 151 · prototype

```
void UE::MorphTargetVertexCodec::QuantizeDelta(const FMorphTargetDelta & InDelta,const bool bInNeedsTangent,FQuantizedDelta & OutQuantizedDelta,const float InPositionPrecision,const float InTangentZPrecision)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347751)

Комментарий исходника

```
Quantize FMorphTargetDelta using the given precision.
```

<a id="sym-1383472"></a>

## UE::MorphTargetVertexCodec::DequantizeDelta

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexCodec.h, строка 160 · prototype

```
void UE::MorphTargetVertexCodec::DequantizeDelta(FMorphTargetDelta & OutDelta,const bool bInNeedsTangent,const FQuantizedDelta & InQuantizedDelta,const float InPositionPrecision,const float InTangentZPrecision)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347752)

Комментарий исходника

```
Dequantize FMorphTargetDelta using the given precision.
```

<a id="sym-1383473"></a>

## FMorphTargetVertexInfoBuffers::FMorphTargetVertexInfoBuffers

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 20 · prototype

```
FMorphTargetVertexInfoBuffers::FMorphTargetVertexInfoBuffers()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347753)

<a id="sym-1383474"></a>

## FMorphTargetVertexInfoBuffers::~FMorphTargetVertexInfoBuffers

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 21 · prototype

```
FMorphTargetVertexInfoBuffers::~FMorphTargetVertexInfoBuffers()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347754)

<a id="sym-1383475"></a>

## FMorphTargetVertexInfoBuffers::InitMorphResources

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 23 · prototype

```
void FMorphTargetVertexInfoBuffers::InitMorphResources(EShaderPlatform ShaderPlatform,const TArray<FSkelMeshRenderSection> & RenderSections,const TArray<UMorphTarget * > & MorphTargets,int32 NumVertices,int32 LODIndex,float TargetPositionErrorTolerance)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347762)

<a id="sym-1383476"></a>

## FMorphTargetVertexInfoBuffers::InitMorphResourcesStreaming

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 25 · prototype

```
void FMorphTargetVertexInfoBuffers::InitMorphResourcesStreaming(EShaderPlatform ShaderPlatform,const TArray<FSkelMeshRenderSection> & RenderSections,TConstArrayView<const FMorphTargetLODModel * > MorphTargets,int32 NumVertices,float TargetPositionErrorTolerance)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347763)

<a id="sym-1383477"></a>

## FMorphTargetVertexInfoBuffers::InitMorphResourcesStreaming

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 28 · prototype

```
void FMorphTargetVertexInfoBuffers::InitMorphResourcesStreaming(EShaderPlatform ShaderPlatform,TConstArrayView<const FMorphTargetCompressedLODModel * > MorphTargets,TConstArrayView<FVector4f> InMinimumValuePerMorph,TConstArrayView<FVector4f> InMaximumValuesPerMorph)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347764)

<a id="sym-1383478"></a>

## FMorphTargetVertexInfoBuffers::IsMorphResourcesInitialized

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 31 · function

```
bool FMorphTargetVertexInfoBuffers::IsMorphResourcesInitialized() const
```

AST · строки 31–31

```
31 Возвращает bResourcesInitialized
```

<a id="sym-1383479"></a>

## FMorphTargetVertexInfoBuffers::IsRHIInitialized

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 32 · function

```
bool FMorphTargetVertexInfoBuffers::IsRHIInitialized() const
```

AST · строки 32–32

```
32 Возвращает bRHIInitialized
```

<a id="sym-1383480"></a>

## FMorphTargetVertexInfoBuffers::IsMorphCPUDataValid

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 33 · function

```
bool FMorphTargetVertexInfoBuffers::IsMorphCPUDataValid() const
```

AST · строки 33–33

```
33 Возвращает bIsMorphCPUDataValid
```

<a id="sym-1383481"></a>

## FMorphTargetVertexInfoBuffers::GetEmptyMorphCPUDataOnInitRHI

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 35 · function

```
bool FMorphTargetVertexInfoBuffers::GetEmptyMorphCPUDataOnInitRHI() const
```

AST · строки 35–35

```
35 Возвращает bEmptyMorphCPUDataOnInitRHI
```

<a id="sym-1383482"></a>

## FMorphTargetVertexInfoBuffers::SetEmptyMorphCPUDataOnInitRHI

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 36 · function

```
void FMorphTargetVertexInfoBuffers::SetEmptyMorphCPUDataOnInitRHI(bool bEmpty)
```

Выполняет присваивание bEmptyMorphCPUDataOnInitRHI из bEmpty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в bEmptyMorphCPUDataOnInitRHI значение bEmpty
```

<a id="sym-1383483"></a>

## FMorphTargetVertexInfoBuffers::InitRHI

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 38 · prototype

```
void FMorphTargetVertexInfoBuffers::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347755)

<a id="sym-1383484"></a>

## FMorphTargetVertexInfoBuffers::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 39 · prototype

```
void FMorphTargetVertexInfoBuffers::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347756)

<a id="sym-1383485"></a>

## FMorphTargetVertexInfoBuffers::GetMaximumThreadGroupSize

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 42 · prototype

```
uint32 FMorphTargetVertexInfoBuffers::GetMaximumThreadGroupSize()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347757)

<a id="sym-1383486"></a>

## FMorphTargetVertexInfoBuffers::GetNumBatches

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 44 · function

```
uint32 FMorphTargetVertexInfoBuffers::GetNumBatches(uint32 index=UINT_MAX) const
```

AST · строки 44–48

```
46 Вызывает check(index == UINT_MAX || index < (uint32)BatchesPerMorph.Num())
47 Возвращает index != UINT_MAX ? BatchesPerMorph[index] : NumTotalBatches
```

<a id="sym-1383487"></a>

## FMorphTargetVertexInfoBuffers::GetNumMorphs

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 50 · function

```
uint32 FMorphTargetVertexInfoBuffers::GetNumMorphs() const
```

Возвращает результат BatchesPerMorph.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает BatchesPerMorph.Num()
```

<a id="sym-1383488"></a>

## FMorphTargetVertexInfoBuffers::GetBatchStartOffset

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 55 · function

```
uint32 FMorphTargetVertexInfoBuffers::GetBatchStartOffset(uint32 Index) const
```

AST · строки 55–59

```
57 Вызывает check(Index < (uint32)BatchStartOffsetPerMorph.Num())
58 Возвращает BatchStartOffsetPerMorph[Index]
```

<a id="sym-1383489"></a>

## FMorphTargetVertexInfoBuffers::GetMaximumMorphScale

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 61 · function

```
const FVector4f & FMorphTargetVertexInfoBuffers::GetMaximumMorphScale(uint32 Index) const
```

Границы Ctags · строки 61–65

```
63 Вызывает check(Index < (uint32)MaximumValuePerMorph.Num())
64 Возвращает MaximumValuePerMorph[Index]
```

<a id="sym-1383490"></a>

## FMorphTargetVertexInfoBuffers::GetMinimumMorphScale

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 67 · function

```
const FVector4f & FMorphTargetVertexInfoBuffers::GetMinimumMorphScale(uint32 Index) const
```

Границы Ctags · строки 67–71

```
69 Вызывает check(Index < (uint32)MinimumValuePerMorph.Num())
70 Возвращает MinimumValuePerMorph[Index]
```

<a id="sym-1383491"></a>

## FMorphTargetVertexInfoBuffers::GetPositionPrecision

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 73 · function

```
float FMorphTargetVertexInfoBuffers::GetPositionPrecision() const
```

AST · строки 73–76

```
75 Возвращает PositionPrecision
```

<a id="sym-1383492"></a>

## FMorphTargetVertexInfoBuffers::GetTangentZPrecision

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 78 · function

```
float FMorphTargetVertexInfoBuffers::GetTangentZPrecision() const
```

AST · строки 78–81

```
80 Возвращает TangentZPrecision
```

<a id="sym-1383493"></a>

## FMorphTargetVertexInfoBuffers::GetData

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 83 · function

```
const uint32 * FMorphTargetVertexInfoBuffers::GetData() const
```

Возвращает результат MorphData.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает MorphData.GetData()
```

<a id="sym-1383494"></a>

## FMorphTargetVertexInfoBuffers::GetMorphDataSizeInBytes

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 88 · function

```
uint64 FMorphTargetVertexInfoBuffers::GetMorphDataSizeInBytes() const
```

AST · строки 88–91

```
90 Возвращает MorphData.Num() * sizeof(uint32)
```

<a id="sym-1383495"></a>

## FMorphTargetVertexInfoBuffers::IsPlatformShaderSupported

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 93 · prototype

```
bool FMorphTargetVertexInfoBuffers::IsPlatformShaderSupported(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347767)

<a id="sym-1383496"></a>

## FMorphTargetVertexInfoBuffers::NeedsTangents

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 94 · prototype

```
bool FMorphTargetVertexInfoBuffers::NeedsTangents(bool bRecomputeTangents)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347768)

<a id="sym-1383497"></a>

## FMorphTargetVertexInfoBuffers::ResetCPUData

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 100 · prototype

```
void FMorphTargetVertexInfoBuffers::ResetCPUData()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347758)

<a id="sym-1383498"></a>

## FMorphTargetVertexInfoBuffers::ValidateVertexBuffers

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 102 · prototype

```
void FMorphTargetVertexInfoBuffers::ValidateVertexBuffers(bool bMorphTargetsShouldBeValid)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347759)

<a id="sym-1383499"></a>

## FMorphTargetVertexInfoBuffers::Serialize

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 103 · prototype

```
void FMorphTargetVertexInfoBuffers::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347760)

<a id="sym-1383500"></a>

## FMorphTargetVertexInfoBuffers::Compress

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 105 · prototype

```
void FMorphTargetVertexInfoBuffers::Compress(const TArray<FSkelMeshRenderSection> & RenderSections,TConstArrayView<const FMorphTargetLODModel * > MorphTargets,const TBitArray<> & UsesBuiltinMorphTargetCompression,int32 NumVertices,float TargetPositionErrorTolerance)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347766)

<a id="sym-1383501"></a>

## FMorphTargetVertexInfoBuffers::InitDataFromCompressedMorphs

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 108 · prototype

```
void FMorphTargetVertexInfoBuffers::InitDataFromCompressedMorphs(TConstArrayView<const FMorphTargetCompressedLODModel * > MorphTargets,TConstArrayView<FVector4f> InMinimumValuePerMorph,TConstArrayView<FVector4f> MaximumValuesPerMorph)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347765)

<a id="sym-1383502"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/MorphTargetVertexInfoBuffers.h, строка 133 · prototype

```
FArchive & operator <<(FArchive & Ar,FMorphTargetVertexInfoBuffers & MorphTargetVertexInfoBuffers)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347761)

<a id="sym-1383503"></a>

## FMotionVectorSimulation::Get

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 29 · prototype

```
FMotionVectorSimulation & FMotionVectorSimulation::Get()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347771)

Комментарий исходника

```
Access the singleton instance for motion vector simulation
@return the singleton instance
```

<a id="sym-1383504"></a>

## FMotionVectorSimulation::IsEnabled

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 36 · prototype

```
bool FMotionVectorSimulation::IsEnabled()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347773)

Комментарий исходника

```
Check whether motion vector simulation is enabled. When disabled, no transforms will be returned.
@return Whether motion vector simulation is currently enabled or not.
```

<a id="sym-1383505"></a>

## FMotionVectorSimulation::GetPreviousTransform

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 49 · prototype

```
bool FMotionVectorSimulation::GetPreviousTransform(UObject * Object,FTransform * OutTransform) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347776)

Комментарий исходника

```
Check if the specified scene component has a simulated transform, setting the specified transform if so.
@note: Previous simulated transforms are only valid for the frame on which they were added, and are removed on the next frame

@param Object         The Object to retrieve a previous transform for
@param OutTransform   A valid (non-null) pointer to a transform to receive the simulated transform if possible.
@return True if OutTransform was overwritten with a valid transform, false otherwise.
```

<a id="sym-1383506"></a>

## FMotionVectorSimulation::GetPreviousTransform

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 58 · prototype

```
TOptional<FTransform> FMotionVectorSimulation::GetPreviousTransform(UObject * Object) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347775)

Комментарий исходника

```
Check if the specified uboject has a simulated transform and return the result as an optional transform.
@note: Previous simulated transforms are only valid for the frame on which they were added, and are removed on the next frame

@param Object      The object to retrieve a previous transform for
@return An optional transform that is set if the specified component has a previous simulated transform, otherwise an empty optional.
```

<a id="sym-1383507"></a>

## FMotionVectorSimulation::SetPreviousTransform

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 67 · prototype

```
void FMotionVectorSimulation::SetPreviousTransform(UObject * Object,const FTransform & SimulatedPreviousTransform)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347777)

Комментарий исходника

```
Assign a simulated previous frame transform for the specified object. Overwrites any existing simulated transform.
@note: Previous simulated transforms are only valid for the frame on which they were added, and are removed on the next frame

@param Object                      The Object to assign the previous transform to
@param SimulatedPreviousTransform  The simulated transform that this component had on the last frame
```

<a id="sym-1383508"></a>

## FMotionVectorSimulation::ClearPreviousTransform

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 74 · prototype

```
void FMotionVectorSimulation::ClearPreviousTransform(UObject * Component)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347778)

Комментарий исходника

```
Clear the simulated previous transform for the specified component

@param Object The Object to clear the previous transform for
```

<a id="sym-1383509"></a>

## FMotionVectorSimulation::GetAllocatedSize

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 76 · function

```
SIZE_T FMotionVectorSimulation::GetAllocatedSize() const
```

Возвращает результат SimulatedTransforms.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает SimulatedTransforms.GetAllocatedSize()
```

<a id="sym-1383510"></a>

## FMotionVectorSimulation::IsTickable

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 84 · function

```
bool FMotionVectorSimulation::IsTickable() const
```

AST · строки 84–84

```
84 Возвращает SimulatedTransforms.Num() > 0
```

<a id="sym-1383511"></a>

## FMotionVectorSimulation::IsTickableInEditor

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 85 · function

```
bool FMotionVectorSimulation::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-1383512"></a>

## FMotionVectorSimulation::Tick

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 86 · prototype

```
void FMotionVectorSimulation::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347779)

<a id="sym-1383513"></a>

## FMotionVectorSimulation::GetStatId

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 87 · prototype

```
TStatId FMotionVectorSimulation::GetStatId() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347780)

<a id="sym-1383514"></a>

## FMotionVectorSimulation::NotifyUObjectDeleted

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 90 · prototype

```
void FMotionVectorSimulation::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347774)

Комментарий исходника

```
~ FUObjectDeleteListener interface - used for removing transforms for components that are no longer valid
```

<a id="sym-1383515"></a>

## FMotionVectorSimulation::OnUObjectArrayShutdown

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 91 · prototype

```
void FMotionVectorSimulation::OnUObjectArrayShutdown()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347772)

<a id="sym-1383516"></a>

## FMotionVectorSimulation::FMotionVectorSimulation

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 94 · prototype

```
FMotionVectorSimulation::FMotionVectorSimulation()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347769)

Комментарий исходника

```
~ Private constructor/destructor to prevent non-singleton use
```

<a id="sym-1383517"></a>

## FMotionVectorSimulation::~FMotionVectorSimulation

Source/Runtime/Engine/Public/Rendering/MotionVectorSimulation.h, строка 95 · prototype

```
FMotionVectorSimulation::~FMotionVectorSimulation()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347770)

<a id="sym-1383518"></a>

## FMultiSizeIndexContainer::FMultiSizeIndexContainer

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 20 · function

```
FMultiSizeIndexContainer::FMultiSizeIndexContainer()
```

AST · строки 20–24

```
21 Инициализирует — : DataTypeSize(sizeof(uint16)) , IndexBuffer(NULL)
23 Пустое тело функции.
```

<a id="sym-1383519"></a>

## FMultiSizeIndexContainer::~FMultiSizeIndexContainer

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 26 · prototype

```
FMultiSizeIndexContainer::~FMultiSizeIndexContainer()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347781)

<a id="sym-1383520"></a>

## FMultiSizeIndexContainer::SetOwnerName

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 31 · prototype

```
void FMultiSizeIndexContainer::SetOwnerName(const FName & OwnerName)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347782)

Комментарий исходника

```
SetOwnerName should be called before BeginInitResources for the owner name to be successfully tracked.
```

<a id="sym-1383521"></a>

## FMultiSizeIndexContainer::InitResources

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 36 · prototype

```
void FMultiSizeIndexContainer::InitResources()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347783)

Комментарий исходника

```
Initialize the index buffer's render resources.
```

<a id="sym-1383522"></a>

## FMultiSizeIndexContainer::ReleaseResources

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 41 · prototype

```
void FMultiSizeIndexContainer::ReleaseResources()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347784)

Комментарий исходника

```
Releases the index buffer's render resources.
```

<a id="sym-1383523"></a>

## FMultiSizeIndexContainer::Serialize

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 49 · prototype

```
void FMultiSizeIndexContainer::Serialize(FArchive & Ar,bool bNeedsCPUAccess)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347789)

Комментарий исходника

```
Serialization.
@param Ar				The archive with which to serialize.
@param bNeedsCPUAccess	If true, the loaded data will remain in CPU memory
						even after the RHI index buffer has been initialized.
```

<a id="sym-1383524"></a>

## FMultiSizeIndexContainer::SerializeMetaData

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 51 · prototype

```
void FMultiSizeIndexContainer::SerializeMetaData(FArchive & Ar,bool bNeedsCPUAccess)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347790)

<a id="sym-1383525"></a>

## FMultiSizeIndexContainer::CreateIndexBuffer

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 56 · prototype

```
void FMultiSizeIndexContainer::CreateIndexBuffer(uint8 DataTypeSize)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347785)

Комментарий исходника

```
Creates a new index buffer
```

<a id="sym-1383526"></a>

## FMultiSizeIndexContainer::RebuildIndexBuffer

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 61 · prototype

```
void FMultiSizeIndexContainer::RebuildIndexBuffer(uint8 InDataTypeSize,const TArray<uint32> & NewArray)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347786)

Комментарий исходника

```
Repopulates the index buffer
```

<a id="sym-1383527"></a>

## FMultiSizeIndexContainer::GetIndexBuffer

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 66 · prototype

```
void FMultiSizeIndexContainer::GetIndexBuffer(TArray<uint32> & OutArray) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347787)

Комментарий исходника

```
Returns a 32 bit version of the index buffer
```

<a id="sym-1383528"></a>

## FMultiSizeIndexContainer::CopyIndexBuffer

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 71 · prototype

```
void FMultiSizeIndexContainer::CopyIndexBuffer(const TArray<uint32> & NewArray)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347788)

Комментарий исходника

```
Populates the index buffer with a new set of indices
```

<a id="sym-1383529"></a>

## FMultiSizeIndexContainer::IsIndexBufferValid

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 73 · function

```
bool FMultiSizeIndexContainer::IsIndexBufferValid() const
```

Результат определяет оператор != для левого операнда IndexBuffer и правого операнда NULL.

AST · строки 73–73

```
73 Возвращает IndexBuffer != NULL
```

<a id="sym-1383530"></a>

## FMultiSizeIndexContainer::GetDataTypeSize

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 78 · function

```
uint8 FMultiSizeIndexContainer::GetDataTypeSize() const
```

AST · строки 78–78

```
78 Возвращает DataTypeSize
```

<a id="sym-1383531"></a>

## FMultiSizeIndexContainer::GetIndexBuffer

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 79 · function

```
FRawStaticIndexBuffer16or32Interface * FMultiSizeIndexContainer::GetIndexBuffer()
```

AST · строки 79–83

```
81 Вызывает check(IndexBuffer != NULL)
82 Возвращает IndexBuffer
```

<a id="sym-1383532"></a>

## FMultiSizeIndexContainer::GetIndexBuffer

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 84 · function

```
const FRawStaticIndexBuffer16or32Interface * FMultiSizeIndexContainer::GetIndexBuffer() const
```

AST · строки 84–88

```
86 Вызывает check(IndexBuffer != NULL)
87 Возвращает IndexBuffer
```

<a id="sym-1383533"></a>

## FMultiSizeIndexContainer::GetIndexBufferData

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 94 · prototype

```
void FMultiSizeIndexContainer::GetIndexBufferData(FMultiSizeIndexContainerData & OutData) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347794)

Комментарий исходника

```
Retrieves index buffer related data
```

<a id="sym-1383534"></a>

## FMultiSizeIndexContainer::FMultiSizeIndexContainer

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 96 · prototype

```
FMultiSizeIndexContainer::FMultiSizeIndexContainer(const FMultiSizeIndexContainer & Other)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347795)

<a id="sym-1383535"></a>

## FMultiSizeIndexContainer::operator =

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 97 · prototype

```
FMultiSizeIndexContainer & FMultiSizeIndexContainer::operator =(const FMultiSizeIndexContainer & Buffer)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347796)

<a id="sym-1383536"></a>

## FMultiSizeIndexContainer::CreateRHIBuffer

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 102 · prototype

```
FBufferRHIRef FMultiSizeIndexContainer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347791)

<a id="sym-1383537"></a>

## FMultiSizeIndexContainer::InitRHIForStreaming

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 104 · prototype

```
void FMultiSizeIndexContainer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347792)

<a id="sym-1383538"></a>

## FMultiSizeIndexContainer::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/Rendering/MultiSizeIndexContainer.h, строка 105 · prototype

```
void FMultiSizeIndexContainer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347793)

<a id="sym-1383539"></a>

## Nanite::FCoarseMeshStreamingManager::FCoarseMeshStreamingManager

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 18 · prototype

```
Nanite::FCoarseMeshStreamingManager::FCoarseMeshStreamingManager()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347797)

<a id="sym-1383540"></a>

## Nanite::FCoarseMeshStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 21 · prototype

```
void Nanite::FCoarseMeshStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347814)

Комментарий исходника

```
IStreamingManager interface
```

<a id="sym-1383541"></a>

## Nanite::FCoarseMeshStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 22 · prototype

```
int32 Nanite::FCoarseMeshStreamingManager::BlockTillAllRequestsFinished(float TimeLimit=0.0f,bool bLogResults=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347799)

<a id="sym-1383542"></a>

## Nanite::FCoarseMeshStreamingManager::CancelForcedResources

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 23 · prototype

```
void Nanite::FCoarseMeshStreamingManager::CancelForcedResources()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347800)

<a id="sym-1383543"></a>

## Nanite::FCoarseMeshStreamingManager::NotifyActorDestroyed

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 25 · prototype

```
void Nanite::FCoarseMeshStreamingManager::NotifyActorDestroyed(AActor * Actor)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347801)

<a id="sym-1383544"></a>

## Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveDetached

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 26 · prototype

```
void Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveDetached(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347802)

<a id="sym-1383545"></a>

## Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveUpdated

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 27 · prototype

```
void Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveUpdated(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347803)

<a id="sym-1383546"></a>

## Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 28 · prototype

```
void Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveUpdated_Concurrent(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347804)

<a id="sym-1383547"></a>

## Nanite::FCoarseMeshStreamingManager::AddLevel

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 30 · prototype

```
void Nanite::FCoarseMeshStreamingManager::AddLevel(class ULevel * Level)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347805)

<a id="sym-1383548"></a>

## Nanite::FCoarseMeshStreamingManager::RemoveLevel

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 31 · prototype

```
void Nanite::FCoarseMeshStreamingManager::RemoveLevel(class ULevel * Level)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347806)

<a id="sym-1383549"></a>

## Nanite::FCoarseMeshStreamingManager::NotifyLevelChange

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 33 · function

```
void Nanite::FCoarseMeshStreamingManager::NotifyLevelChange()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1383550"></a>

## Nanite::FCoarseMeshStreamingManager::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 34 · function

```
void Nanite::FCoarseMeshStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1383551"></a>

## Nanite::FCoarseMeshStreamingManager::NotifyLevelOffset

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 35 · function

```
void Nanite::FCoarseMeshStreamingManager::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1383552"></a>

## Nanite::FCoarseMeshStreamingManager::RegisterRenderAsset

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 39 · prototype

```
void Nanite::FCoarseMeshStreamingManager::RegisterRenderAsset(UStreamableRenderAsset * RenderAsset)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347807)

Комментарий исходника

```
Register/Unregister streamable nanite coarse mesh static assets
```

<a id="sym-1383553"></a>

## Nanite::FCoarseMeshStreamingManager::UnregisterRenderAsset

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 40 · prototype

```
void Nanite::FCoarseMeshStreamingManager::UnregisterRenderAsset(UStreamableRenderAsset * RenderAsset)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347808)

<a id="sym-1383554"></a>

## Nanite::FCoarseMeshStreamingManager::RequestUpdateCachedRenderState

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 43 · prototype

```
void Nanite::FCoarseMeshStreamingManager::RequestUpdateCachedRenderState(const UStreamableRenderAsset * RenderAsset)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347813)

Комментарий исходника

```
Request rebuild of the cached render state for the given handle
```

<a id="sym-1383555"></a>

## Nanite::FCoarseMeshStreamingManager::AddUsedStreamingHandles

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 46 · prototype

```
void Nanite::FCoarseMeshStreamingManager::AddUsedStreamingHandles(TArray<CoarseMeshStreamingHandle> & UsedHandles)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347815)

Комментарий исходника

```
Add the used streaming handles used by a single FSceneRenderer - called on RenderThread
```

<a id="sym-1383556"></a>

## Nanite::FCoarseMeshStreamingManager::UpdateResourceStates

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 49 · prototype

```
void Nanite::FCoarseMeshStreamingManager::UpdateResourceStates()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347816)

Комментарий исходника

```
Process all the used streaming handles used by all the scene renderers and find out the new state of the registered resources - called on RenderThread
```

<a id="sym-1383557"></a>

## Nanite::FCoarseMeshStreamingManager::CheckStreamingMode

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 53 · prototype

```
bool Nanite::FCoarseMeshStreamingManager::CheckStreamingMode()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347798)

Комментарий исходника

```
In the editor force a refresh of all cached commands when the coarse LOD mode changes
```

<a id="sym-1383558"></a>

## Nanite::FCoarseMeshStreamingManager::GetStreamingMode

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 54 · function

```
int32 Nanite::FCoarseMeshStreamingManager::GetStreamingMode()
```

AST · строки 54–54

```
54 Возвращает CachedNaniteCoarseMeshStreamingMode
```

<a id="sym-1383559"></a>

## Nanite::FCoarseMeshStreamingManager::ProcessNotifiedActor

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 64 · prototype

```
void Nanite::FCoarseMeshStreamingManager::ProcessNotifiedActor(const AActor * Actor,ENotifyMode NotifyMode)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347809)

<a id="sym-1383560"></a>

## Nanite::FCoarseMeshStreamingManager::RegisterComponent

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 67 · prototype

```
void Nanite::FCoarseMeshStreamingManager::RegisterComponent(const IPrimitiveComponent * Primitive,bool bCheckStaticMeshChanged)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347810)

Комментарий исходника

```
Register/Unregister a primitive component
```

<a id="sym-1383561"></a>

## Nanite::FCoarseMeshStreamingManager::UnregisterComponent

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 68 · prototype

```
void Nanite::FCoarseMeshStreamingManager::UnregisterComponent(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347811)

<a id="sym-1383562"></a>

## Nanite::FCoarseMeshStreamingManager::UnregisterComponentInternal

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 69 · prototype

```
void Nanite::FCoarseMeshStreamingManager::UnregisterComponentInternal(const IPrimitiveComponent * Primitive,UStreamableRenderAsset * RenderAsset)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347812)

<a id="sym-1383563"></a>

## Nanite::FCoarseMeshStreamingManager::ForceStreamIn

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 72 · prototype

```
void Nanite::FCoarseMeshStreamingManager::ForceStreamIn()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347819)

Комментарий исходника

```
Helper function for forces stream in/out of all assets
```

<a id="sym-1383564"></a>

## Nanite::FCoarseMeshStreamingManager::ForceStreamOut

Source/Runtime/Engine/Public/Rendering/NaniteCoarseMeshStreamingManager.h, строка 73 · prototype

```
void Nanite::FCoarseMeshStreamingManager::ForceStreamOut()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347820)

<a id="sym-1383565"></a>

## Nanite::GetRayTracingMode

Source/Runtime/Engine/Public/Rendering/NaniteInterface.h, строка 24 · prototype

```
ERayTracingMode Nanite::GetRayTracingMode()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347831)

<a id="sym-1383566"></a>

## Nanite::GetSupportsCustomDepthRendering

Source/Runtime/Engine/Public/Rendering/NaniteInterface.h, строка 26 · prototype

```
bool Nanite::GetSupportsCustomDepthRendering()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347832)

<a id="sym-1383567"></a>

## Nanite::GetBits

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 84 · function

```
uint32 Nanite::GetBits(uint32 Value,uint32 NumBits,uint32 Offset)
```

AST · строки 84–88

```
86 Объявляет — uint32 Mask = (1u << NumBits) - 1u;
87 Возвращает (Value >> Offset) & Mask
```

<a id="sym-1383568"></a>

## Nanite::SetBits

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 90 · function

```
void Nanite::SetBits(uint32 & Value,uint32 Bits,uint32 NumBits,uint32 Offset)
```

AST · строки 90–96

```
92 Объявляет — uint32 Mask = (1u << NumBits) - 1u;
93 Вызывает check(Bits <= Mask)
94 Обновляет Mask операцией <<= с Offset
95 Записывает в Value значение (Value & ~Mask) | (Bits << Offset)
```

<a id="sym-1383569"></a>

## Nanite::ToFloat10

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 98 · function

```
uint32 Nanite::ToFloat10(float In)
```

AST · строки 98–102

```
100 Объявляет — const uint16 Raw = FFloat16(In).Encoded;
101 Возвращает (Raw >> 5) & 0x000003FF
```

<a id="sym-1383570"></a>

## Nanite::FPackedCluster::GetNumVerts

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 142 · function

```
uint32 Nanite::FPackedCluster::GetNumVerts() const
```

Возвращает результат GetBits с аргументами NumVerts_PositionOffset, 14, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает GetBits(NumVerts_PositionOffset, 14, 0)
```

<a id="sym-1383571"></a>

## Nanite::FPackedCluster::GetPositionOffset

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 143 · function

```
uint32 Nanite::FPackedCluster::GetPositionOffset() const
```

Возвращает результат GetBits с аргументами NumVerts_PositionOffset, 18, 14. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает GetBits(NumVerts_PositionOffset, 18, 14)
```

<a id="sym-1383572"></a>

## Nanite::FPackedCluster::GetNumTris

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 145 · function

```
uint32 Nanite::FPackedCluster::GetNumTris() const
```

Возвращает результат GetBits с аргументами NumTris_IndexOffset, 8, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает GetBits(NumTris_IndexOffset, 8, 0)
```

<a id="sym-1383573"></a>

## Nanite::FPackedCluster::GetIndexOffset

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 146 · function

```
uint32 Nanite::FPackedCluster::GetIndexOffset() const
```

Возвращает результат GetBits с аргументами NumTris_IndexOffset, 24, 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает GetBits(NumTris_IndexOffset, 24, 8)
```

<a id="sym-1383574"></a>

## Nanite::FPackedCluster::GetBitsPerIndex

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 148 · function

```
uint32 Nanite::FPackedCluster::GetBitsPerIndex() const
```

AST · строки 148–148

```
148 Возвращает GetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 3, 0) + 1
```

<a id="sym-1383575"></a>

## Nanite::FPackedCluster::GetPosPrecision

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 149 · function

```
int32 Nanite::FPackedCluster::GetPosPrecision() const
```

AST · строки 149–149

```
149 Возвращает (int32)GetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 6, 3) + NANITE_MIN_POSITION_PRECISION
```

<a id="sym-1383576"></a>

## Nanite::FPackedCluster::GetPosBitsX

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 150 · function

```
uint32 Nanite::FPackedCluster::GetPosBitsX() const
```

Возвращает результат GetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 5, 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает GetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 5, 9)
```

<a id="sym-1383577"></a>

## Nanite::FPackedCluster::GetPosBitsY

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 151 · function

```
uint32 Nanite::FPackedCluster::GetPosBitsY() const
```

Возвращает результат GetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 5, 14. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает GetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 5, 14)
```

<a id="sym-1383578"></a>

## Nanite::FPackedCluster::GetPosBitsZ

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 152 · function

```
uint32 Nanite::FPackedCluster::GetPosBitsZ() const
```

Возвращает результат GetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 5, 19. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает GetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 5, 19)
```

<a id="sym-1383579"></a>

## Nanite::FPackedCluster::GetNormalPrecision

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 153 · function

```
uint32 Nanite::FPackedCluster::GetNormalPrecision() const
```

Возвращает результат GetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 4, 24. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает GetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 4, 24)
```

<a id="sym-1383580"></a>

## Nanite::FPackedCluster::GetTangentPrecision

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 154 · function

```
uint32 Nanite::FPackedCluster::GetTangentPrecision() const
```

Возвращает результат GetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 4, 28. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает GetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, 4, 28)
```

<a id="sym-1383581"></a>

## Nanite::FPackedCluster::GetFlags

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 156 · function

```
uint32 Nanite::FPackedCluster::GetFlags() const
```

Возвращает результат GetBits с аргументами Flags_NumClusterBoneInfluences, 4, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает GetBits(Flags_NumClusterBoneInfluences, 4, 0)
```

<a id="sym-1383582"></a>

## Nanite::FPackedCluster::GetNumClusterBoneInfluences

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 157 · function

```
uint32 Nanite::FPackedCluster::GetNumClusterBoneInfluences() const
```

Возвращает результат GetBits с аргументами Flags_NumClusterBoneInfluences, 5, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает GetBits(Flags_NumClusterBoneInfluences, 5, 4)
```

<a id="sym-1383583"></a>

## Nanite::FPackedCluster::GetAttributeOffset

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 160 · function

```
uint32 Nanite::FPackedCluster::GetAttributeOffset() const
```

Возвращает результат GetBits с аргументами AttributeOffset_BitsPerAttribute, 22, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает GetBits(AttributeOffset_BitsPerAttribute, 22, 0)
```

<a id="sym-1383584"></a>

## Nanite::FPackedCluster::GetBitsPerAttribute

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 161 · function

```
uint32 Nanite::FPackedCluster::GetBitsPerAttribute() const
```

Возвращает результат GetBits с аргументами AttributeOffset_BitsPerAttribute, 10, 22. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает GetBits(AttributeOffset_BitsPerAttribute, 10, 22)
```

<a id="sym-1383585"></a>

## Nanite::FPackedCluster::SetNumVerts

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 163 · function

```
void Nanite::FPackedCluster::SetNumVerts(uint32 NumVerts)
```

Передаёт управление SetBits с аргументами NumVerts_PositionOffset, NumVerts, 14, 0. Сам вызов записан как отдельная инструкция.

AST · строки 163–163

```
163 Вызывает SetBits(NumVerts_PositionOffset, NumVerts, 14, 0)
```

<a id="sym-1383586"></a>

## Nanite::FPackedCluster::SetPositionOffset

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 164 · function

```
void Nanite::FPackedCluster::SetPositionOffset(uint32 Offset)
```

Передаёт управление SetBits с аргументами NumVerts_PositionOffset, Offset, 18, 14. Сам вызов записан как отдельная инструкция.

AST · строки 164–164

```
164 Вызывает SetBits(NumVerts_PositionOffset, Offset, 18, 14)
```

<a id="sym-1383587"></a>

## Nanite::FPackedCluster::SetNumTris

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 166 · function

```
void Nanite::FPackedCluster::SetNumTris(uint32 NumTris)
```

Передаёт управление SetBits с аргументами NumTris_IndexOffset, NumTris, 8, 0. Сам вызов записан как отдельная инструкция.

AST · строки 166–166

```
166 Вызывает SetBits(NumTris_IndexOffset, NumTris, 8, 0)
```

<a id="sym-1383588"></a>

## Nanite::FPackedCluster::SetIndexOffset

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 167 · function

```
void Nanite::FPackedCluster::SetIndexOffset(uint32 Offset)
```

Передаёт управление SetBits с аргументами NumTris_IndexOffset, Offset, 24, 8. Сам вызов записан как отдельная инструкция.

AST · строки 167–167

```
167 Вызывает SetBits(NumTris_IndexOffset, Offset, 24, 8)
```

<a id="sym-1383589"></a>

## Nanite::FPackedCluster::SetBitsPerIndex

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 169 · function

```
void Nanite::FPackedCluster::SetBitsPerIndex(uint32 BitsPerIndex)
```

Передаёт управление SetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, BitsPerIndex - 1, 3, 0. Сам вызов записан как отдельная инструкция.

AST · строки 169–169

```
169 Вызывает SetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, BitsPerIndex - 1, 3, 0)
```

<a id="sym-1383590"></a>

## Nanite::FPackedCluster::SetPosPrecision

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 170 · function

```
void Nanite::FPackedCluster::SetPosPrecision(int32 Precision)
```

AST · строки 170–170

```
170 Вызывает SetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, uint32(Precision - NANITE_MIN_POSITION_PRECISION), 6, 3)
```

<a id="sym-1383591"></a>

## Nanite::FPackedCluster::SetPosBitsX

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 171 · function

```
void Nanite::FPackedCluster::SetPosBitsX(uint32 NumBits)
```

Передаёт управление SetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, NumBits, 5, 9. Сам вызов записан как отдельная инструкция.

AST · строки 171–171

```
171 Вызывает SetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, NumBits, 5, 9)
```

<a id="sym-1383592"></a>

## Nanite::FPackedCluster::SetPosBitsY

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 172 · function

```
void Nanite::FPackedCluster::SetPosBitsY(uint32 NumBits)
```

Передаёт управление SetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, NumBits, 5, 14. Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает SetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, NumBits, 5, 14)
```

<a id="sym-1383593"></a>

## Nanite::FPackedCluster::SetPosBitsZ

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 173 · function

```
void Nanite::FPackedCluster::SetPosBitsZ(uint32 NumBits)
```

Передаёт управление SetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, NumBits, 5, 19. Сам вызов записан как отдельная инструкция.

AST · строки 173–173

```
173 Вызывает SetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, NumBits, 5, 19)
```

<a id="sym-1383594"></a>

## Nanite::FPackedCluster::SetNormalPrecision

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 174 · function

```
void Nanite::FPackedCluster::SetNormalPrecision(uint32 NumBits)
```

Передаёт управление SetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, NumBits, 4, 24. Сам вызов записан как отдельная инструкция.

AST · строки 174–174

```
174 Вызывает SetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, NumBits, 4, 24)
```

<a id="sym-1383595"></a>

## Nanite::FPackedCluster::SetTangentPrecision

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 175 · function

```
void Nanite::FPackedCluster::SetTangentPrecision(uint32 NumBits)
```

Передаёт управление SetBits с аргументами BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, NumBits, 4, 28. Сам вызов записан как отдельная инструкция.

AST · строки 175–175

```
175 Вызывает SetBits(BitsPerIndex_PosPrecision_PosBits_NormalPrecision_TangentPrecision, NumBits, 4, 28)
```

<a id="sym-1383596"></a>

## Nanite::FPackedCluster::SetFlags

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 177 · function

```
void Nanite::FPackedCluster::SetFlags(uint32 Flags)
```

Передаёт управление SetBits с аргументами Flags_NumClusterBoneInfluences, Flags, 4, 0. Сам вызов записан как отдельная инструкция.

AST · строки 177–177

```
177 Вызывает SetBits(Flags_NumClusterBoneInfluences, Flags, 4, 0)
```

<a id="sym-1383597"></a>

## Nanite::FPackedCluster::SetNumClusterBoneInfluences

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 178 · function

```
void Nanite::FPackedCluster::SetNumClusterBoneInfluences(uint32 N)
```

Передаёт управление SetBits с аргументами Flags_NumClusterBoneInfluences, N, 5, 4. Сам вызов записан как отдельная инструкция.

AST · строки 178–178

```
178 Вызывает SetBits(Flags_NumClusterBoneInfluences, N, 5, 4)
```

<a id="sym-1383598"></a>

## Nanite::FPackedCluster::SetAttributeOffset

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 180 · function

```
void Nanite::FPackedCluster::SetAttributeOffset(uint32 Offset)
```

Передаёт управление SetBits с аргументами AttributeOffset_BitsPerAttribute, Offset, 22, 0. Сам вызов записан как отдельная инструкция.

AST · строки 180–180

```
180 Вызывает SetBits(AttributeOffset_BitsPerAttribute, Offset, 22, 0)
```

<a id="sym-1383599"></a>

## Nanite::FPackedCluster::SetBitsPerAttribute

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 181 · function

```
void Nanite::FPackedCluster::SetBitsPerAttribute(uint32 Bits)
```

Передаёт управление SetBits с аргументами AttributeOffset_BitsPerAttribute, Bits, 10, 22. Сам вызов записан как отдельная инструкция.

AST · строки 181–181

```
181 Вызывает SetBits(AttributeOffset_BitsPerAttribute, Bits, 10, 22)
```

<a id="sym-1383600"></a>

## Nanite::FPackedCluster::SetDecodeInfoOffset

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 183 · function

```
void Nanite::FPackedCluster::SetDecodeInfoOffset(uint32 Offset)
```

Передаёт управление SetBits с аргументами DecodeInfoOffset_HasTangents_Skinning_NumUVs_ColorMode, Offset, 22, 0. Сам вызов записан как отдельная инструкция.

AST · строки 183–183

```
183 Вызывает SetBits(DecodeInfoOffset_HasTangents_Skinning_NumUVs_ColorMode, Offset, 22, 0)
```

<a id="sym-1383601"></a>

## Nanite::FPackedCluster::SetHasTangents

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 184 · function

```
void Nanite::FPackedCluster::SetHasTangents(bool bHasTangents)
```

Передаёт управление SetBits с аргументами DecodeInfoOffset_HasTangents_Skinning_NumUVs_ColorMode, bHasTangents, 1, 22. Сам вызов записан как отдельная инструкция.

AST · строки 184–184

```
184 Вызывает SetBits(DecodeInfoOffset_HasTangents_Skinning_NumUVs_ColorMode, bHasTangents, 1, 22)
```

<a id="sym-1383602"></a>

## Nanite::FPackedCluster::SetHasSkinning

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 185 · function

```
void Nanite::FPackedCluster::SetHasSkinning(bool bSkinning)
```

Передаёт управление SetBits с аргументами DecodeInfoOffset_HasTangents_Skinning_NumUVs_ColorMode, bSkinning, 1, 23. Сам вызов записан как отдельная инструкция.

AST · строки 185–185

```
185 Вызывает SetBits(DecodeInfoOffset_HasTangents_Skinning_NumUVs_ColorMode, bSkinning, 1, 23)
```

<a id="sym-1383603"></a>

## Nanite::FPackedCluster::SetNumUVs

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 186 · function

```
void Nanite::FPackedCluster::SetNumUVs(uint32 Num)
```

Передаёт управление SetBits с аргументами DecodeInfoOffset_HasTangents_Skinning_NumUVs_ColorMode, Num, 3, 24. Сам вызов записан как отдельная инструкция.

AST · строки 186–186

```
186 Вызывает SetBits(DecodeInfoOffset_HasTangents_Skinning_NumUVs_ColorMode, Num, 3, 24)
```

<a id="sym-1383604"></a>

## Nanite::FPackedCluster::SetColorMode

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 187 · function

```
void Nanite::FPackedCluster::SetColorMode(uint32 Mode)
```

Передаёт управление SetBits с аргументами DecodeInfoOffset_HasTangents_Skinning_NumUVs_ColorMode, Mode, 1, 27. Сам вызов записан как отдельная инструкция.

AST · строки 187–187

```
187 Вызывает SetBits(DecodeInfoOffset_HasTangents_Skinning_NumUVs_ColorMode, Mode, 1, 27)
```

<a id="sym-1383605"></a>

## Nanite::FPackedCluster::SetColorBitsR

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 189 · function

```
void Nanite::FPackedCluster::SetColorBitsR(uint32 NumBits)
```

Передаёт управление SetBits с аргументами ColorBits_GroupIndex, NumBits, 4, 0. Сам вызов записан как отдельная инструкция.

AST · строки 189–189

```
189 Вызывает SetBits(ColorBits_GroupIndex, NumBits, 4, 0)
```

<a id="sym-1383606"></a>

## Nanite::FPackedCluster::SetColorBitsG

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 190 · function

```
void Nanite::FPackedCluster::SetColorBitsG(uint32 NumBits)
```

Передаёт управление SetBits с аргументами ColorBits_GroupIndex, NumBits, 4, 4. Сам вызов записан как отдельная инструкция.

AST · строки 190–190

```
190 Вызывает SetBits(ColorBits_GroupIndex, NumBits, 4, 4)
```

<a id="sym-1383607"></a>

## Nanite::FPackedCluster::SetColorBitsB

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 191 · function

```
void Nanite::FPackedCluster::SetColorBitsB(uint32 NumBits)
```

Передаёт управление SetBits с аргументами ColorBits_GroupIndex, NumBits, 4, 8. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает SetBits(ColorBits_GroupIndex, NumBits, 4, 8)
```

<a id="sym-1383608"></a>

## Nanite::FPackedCluster::SetColorBitsA

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 192 · function

```
void Nanite::FPackedCluster::SetColorBitsA(uint32 NumBits)
```

Передаёт управление SetBits с аргументами ColorBits_GroupIndex, NumBits, 4, 12. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает SetBits(ColorBits_GroupIndex, NumBits, 4, 12)
```

<a id="sym-1383609"></a>

## Nanite::FPackedCluster::SetGroupIndex

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 194 · function

```
void Nanite::FPackedCluster::SetGroupIndex(uint32 GroupIndex)
```

Передаёт управление SetBits с аргументами ColorBits_GroupIndex, GroupIndex & 0xFFFFu, 16, 16. Сам вызов записан как отдельная инструкция.

AST · строки 194–194

```
194 Вызывает SetBits(ColorBits_GroupIndex, GroupIndex & 0xFFFFu, 16, 16)
```

<a id="sym-1383610"></a>

## Nanite::FPackedCluster::SetExtendedDataOffset

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 196 · function

```
void Nanite::FPackedCluster::SetExtendedDataOffset(uint32 Offset)
```

Передаёт управление SetBits с аргументами ExtendedDataOffset_Num, Offset, 22, 0. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает SetBits(ExtendedDataOffset_Num, Offset, 22, 0)
```

<a id="sym-1383611"></a>

## Nanite::FPackedCluster::SetExtendedDataNum

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 197 · function

```
void Nanite::FPackedCluster::SetExtendedDataNum(uint32 Num)
```

Передаёт управление SetBits с аргументами ExtendedDataOffset_Num, Num, 10, 22. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает SetBits(ExtendedDataOffset_Num, Num, 10, 22)
```

<a id="sym-1383612"></a>

## Nanite::FPackedCluster::SetBrickDataOffset

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 199 · function

```
void Nanite::FPackedCluster::SetBrickDataOffset(uint32 Offset)
```

Передаёт управление SetBits с аргументами BrickDataOffset_Num, Offset, 22, 0. Сам вызов записан как отдельная инструкция.

AST · строки 199–199

```
199 Вызывает SetBits(BrickDataOffset_Num, Offset, 22, 0)
```

<a id="sym-1383613"></a>

## Nanite::FPackedCluster::SetBrickDataNum

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 200 · function

```
void Nanite::FPackedCluster::SetBrickDataNum(uint32 Num)
```

Передаёт управление SetBits с аргументами BrickDataOffset_Num, Num, 10, 22. Сам вызов записан как отдельная инструкция.

AST · строки 200–200

```
200 Вызывает SetBits(BrickDataOffset_Num, Num, 10, 22)
```

<a id="sym-1383614"></a>

## Nanite::FPackedCluster::SetNumCurves

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 202 · function

```
void Nanite::FPackedCluster::SetNumCurves(uint32 NumCurves)
```

Передаёт управление SetBits с аргументами NumCurves_NumPoints_CurveRadiusScale_CRBits_HasCR, NumCurves, 8, 0. Сам вызов записан как отдельная инструкция.

AST · строки 202–202

```
202 Вызывает SetBits(NumCurves_NumPoints_CurveRadiusScale_CRBits_HasCR, NumCurves, 8, 0)
```

<a id="sym-1383615"></a>

## Nanite::FPackedCluster::SetNumPointsPerCurve

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 203 · function

```
void Nanite::FPackedCluster::SetNumPointsPerCurve(uint32 NumPoints)
```

Передаёт управление SetBits с аргументами NumCurves_NumPoints_CurveRadiusScale_CRBits_HasCR, NumPoints, 8, 8. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает SetBits(NumCurves_NumPoints_CurveRadiusScale_CRBits_HasCR, NumPoints, 8, 8)
```

<a id="sym-1383616"></a>

## Nanite::FPackedCluster::SetCurveRadiusScale

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 204 · function

```
void Nanite::FPackedCluster::SetCurveRadiusScale(float InScale)
```

AST · строки 204–204

```
204 Вызывает SetBits(NumCurves_NumPoints_CurveRadiusScale_CRBits_HasCR, ToFloat10(InScale / 255.f), 10, 16)
```

<a id="sym-1383617"></a>

## Nanite::FPackedCluster::SetCurveRadiusBits

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 205 · function

```
void Nanite::FPackedCluster::SetCurveRadiusBits(uint32 NumBits)
```

Передаёт управление SetBits с аргументами NumCurves_NumPoints_CurveRadiusScale_CRBits_HasCR, NumBits, 4, 26. Сам вызов записан как отдельная инструкция.

AST · строки 205–205

```
205 Вызывает SetBits(NumCurves_NumPoints_CurveRadiusScale_CRBits_HasCR, NumBits, 4, 26)
```

<a id="sym-1383618"></a>

## Nanite::FPackedCluster::SetHasCurveRadius

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 206 · function

```
void Nanite::FPackedCluster::SetHasCurveRadius(bool bHasCurveRadius)
```

Передаёт управление SetBits с аргументами NumCurves_NumPoints_CurveRadiusScale_CRBits_HasCR, bHasCurveRadius, 1, 30. Сам вызов записан как отдельная инструкция.

AST · строки 206–206

```
206 Вызывает SetBits(NumCurves_NumPoints_CurveRadiusScale_CRBits_HasCR, bHasCurveRadius, 1, 30)
```

<a id="sym-1383619"></a>

## Nanite::FPackedCluster::SetParentLODError

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 207 · function

```
void Nanite::FPackedCluster::SetParentLODError(float In)
```

AST · строки 207–207

```
207 Вызывает SetBits(ParentLODError_ParentSphereBoundRadius, FFloat16(In).Encoded, 16, 0)
```

<a id="sym-1383620"></a>

## Nanite::FPackedCluster::SetParentSphereBoundRadius

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 208 · function

```
void Nanite::FPackedCluster::SetParentSphereBoundRadius(float In)
```

AST · строки 208–208

```
208 Вызывает SetBits(ParentLODError_ParentSphereBoundRadius, FFloat16(In).Encoded, 16, 16)
```

<a id="sym-1383621"></a>

## Nanite::FPackedCluster::SetCurveFadingIndex

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 209 · function

```
void Nanite::FPackedCluster::SetCurveFadingIndex(uint32 In)
```

Передаёт управление SetBits с аргументами BrickDataOffset_Num, In, 10, 22. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает SetBits(BrickDataOffset_Num, In, 10, 22)
```

<a id="sym-1383622"></a>

## Nanite::FPackedCluster::SetVertResourceBatchInfo

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 211 · function

```
void Nanite::FPackedCluster::SetVertResourceBatchInfo(TArray<uint32> & BatchInfo,uint32 GpuPageOffset,uint32 NumMaterialRanges)
```

AST · строки 211–225

```
213 Вызывает FMemory::Memzero(VertReuseBatchInfo, sizeof(VertReuseBatchInfo))
214 Если (NumMaterialRanges <= 3)
216   Вызывает check(BatchInfo.Num() <= 4)
217   Вызывает FMemory::Memcpy(VertReuseBatchInfo, BatchInfo.GetData(), BatchInfo.Num() * sizeof(uint32))
219 Иначе
221   Вызывает check((GpuPageOffset & 0x3) == 0)
222   Записывает в VertReuseBatchInfo[0] значение GpuPageOffset >> 2
223   Записывает в VertReuseBatchInfo[1] значение NumMaterialRanges
```

<a id="sym-1383623"></a>

## Nanite::FPageInfo::operator ==

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 234 · function

```
bool Nanite::FPageInfo::operator ==(const FPageInfo & Other) const
```

AST · строки 234–239

```
236 Возвращает GPUPageIndex == Other.GPUPageIndex && NumClusters == Other.NumClusters && RuntimeResourceID == Other.RuntimeResourceID
```

<a id="sym-1383624"></a>

## Nanite::GetTypeHash

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 242 · function

```
uint32 Nanite::GetTypeHash(const FPageInfo & In)
```

AST · строки 242–245

```
244 Возвращает HashCombine(HashCombine(In.GPUPageIndex, In.NumClusters), In.RuntimeResourceID)
```

<a id="sym-1383625"></a>

## Nanite::FPageRangeKey::FPageRangeKey

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 263 · function

```
Nanite::FPageRangeKey::FPageRangeKey()
```

Границы Ctags · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1383626"></a>

## Nanite::FPageRangeKey::FPageRangeKey

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 264 · function

```
Nanite::FPageRangeKey::FPageRangeKey(uint32 InValue)
```

Границы Ctags · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1383627"></a>

## Nanite::FPageRangeKey::FPageRangeKey

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 265 · function

```
Nanite::FPageRangeKey::FPageRangeKey(uint32 StartIndex,uint32 Count,bool bMultiRange,bool bHasStreamingPages)
```

AST · строки 265–277

```
267 Записывает в Value значение NANITE_PAGE_RANGE_KEY_EMPTY_RANGE
268 Если (Count > 0)
270   Вызывает check(StartIndex <= NANITE_PAGE_RANGE_KEY_MAX_INDEX)
271   Вызывает check(Count <= NANITE_PAGE_RANGE_KEY_MAX_COUNT)
272   Записывает в Value значение Count | (StartIndex << NANITE_PAGE_RANGE_KEY_COUNT_BITS) | (bMultiRange ? NANITE_PAGE_RANGE_KEY_FLAG_MULTI_RANGE : 0) | (bHasStreamingPages ? NANITE_PAGE_RANGE_KEY_FLAG_HAS_STREAMING_PAGES : 0)
```

<a id="sym-1383628"></a>

## Nanite::FPageRangeKey::IsEmpty

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 280 · function

```
bool Nanite::FPageRangeKey::IsEmpty() const
```

AST · строки 280–280

```
280 Возвращает GetNumPagesOrRanges() == 0
```

<a id="sym-1383629"></a>

## Nanite::FPageRangeKey::GetNumPagesOrRanges

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 281 · function

```
uint32 Nanite::FPageRangeKey::GetNumPagesOrRanges() const
```

AST · строки 281–281

```
281 Возвращает Value & NANITE_PAGE_RANGE_KEY_COUNT_MASK
```

<a id="sym-1383630"></a>

## Nanite::FPageRangeKey::GetStartIndex

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 282 · function

```
uint32 Nanite::FPageRangeKey::GetStartIndex() const
```

AST · строки 282–282

```
282 Возвращает (Value >> NANITE_PAGE_RANGE_KEY_COUNT_BITS) & NANITE_PAGE_RANGE_KEY_INDEX_MASK
```

<a id="sym-1383631"></a>

## Nanite::FPageRangeKey::IsMultiRange

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 283 · function

```
bool Nanite::FPageRangeKey::IsMultiRange() const
```

AST · строки 283–283

```
283 Возвращает (Value & NANITE_PAGE_RANGE_KEY_FLAG_MULTI_RANGE) != 0
```

<a id="sym-1383632"></a>

## Nanite::FPageRangeKey::HasStreamingPages

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 284 · function

```
bool Nanite::FPageRangeKey::HasStreamingPages() const
```

AST · строки 284–284

```
284 Возвращает (Value & NANITE_PAGE_RANGE_KEY_FLAG_HAS_STREAMING_PAGES) != 0
```

<a id="sym-1383633"></a>

## Nanite::FPageRangeKey::operator ==

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 286 · function

```
bool Nanite::FPageRangeKey::operator ==(FPageRangeKey Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 286–286

```
286 Возвращает Value == Other.Value
```

<a id="sym-1383634"></a>

## Nanite::FPageRangeKey::operator !=

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 287 · function

```
bool Nanite::FPageRangeKey::operator !=(FPageRangeKey Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.Value.

AST · строки 287–287

```
287 Возвращает Value != Other.Value
```

<a id="sym-1383635"></a>

## Nanite::FPageRangeKey::RemoveRootPages

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 289 · function

```
bool Nanite::FPageRangeKey::RemoveRootPages(uint32 NumRootPages)
```

AST · строки 289–303

```
291 Если (!IsEmpty() && !IsMultiRange())
293   Объявляет — uint32 StartPage = GetStartIndex();
294   Объявляет — uint32 NumPages = GetNumPagesOrRanges();
295   Если (StartPage < NumRootPages)
297     Записывает в NumPages значение (uint32)FMath::Max((int32)NumPages - (int32)(NumRootPages - StartPage), 0)
298     Записывает в *this значение FPageRangeKey(NumRootPages, NumPages, false, true)
299     Возвращает true
302 Возвращает false
```

<a id="sym-1383636"></a>

## Nanite::BuildMeshSections

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 442 · prototype

```
FMeshDataSectionArray Nanite::BuildMeshSections(const FStaticMeshSectionArray & InSections)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347956)

<a id="sym-1383637"></a>

## Nanite::BuildStaticMeshSections

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 443 · prototype

```
FStaticMeshSectionArray Nanite::BuildStaticMeshSections(const FMeshDataSectionArray & InSections)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347957)

<a id="sym-1383638"></a>

## Nanite::BuildMeshSections

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 447 · prototype

```
FMeshDataSectionArray Nanite::BuildMeshSections(const TConstArrayView<const FSkelMeshSection> InSections)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347958)

<a id="sym-1383639"></a>

## Nanite::BuildSkeletalMeshSections

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 448 · prototype

```
FSkelMeshSectionArray Nanite::BuildSkeletalMeshSections(const FMeshDataSectionArray & InSections)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347959)

<a id="sym-1383640"></a>

## Nanite::FResources::IsInitialState

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 503 · function

```
bool Nanite::FResources::IsInitialState(EDDCRebuildState State)
```

AST · строки 503–506

```
505 Возвращает State == EDDCRebuildState::Initial || State == EDDCRebuildState::InitialAfterFailed
```

<a id="sym-1383641"></a>

## Nanite::FResources::FDDCRebuildState::FDDCRebuildState

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 512 · prototype

```
Nanite::FResources::FDDCRebuildState::FDDCRebuildState()
```

Явное объявление · строки 512–512

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383642"></a>

## Nanite::FResources::FDDCRebuildState::FDDCRebuildState

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 513 · function

```
Nanite::FResources::FDDCRebuildState::FDDCRebuildState(const FDDCRebuildState &)
```

AST · строки 513–513

```
513 Пустое тело функции.
```

<a id="sym-1383643"></a>

## Nanite::FResources::FDDCRebuildState::operator =

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 514 · function

```
FDDCRebuildState & Nanite::FResources::FDDCRebuildState::operator =(const FDDCRebuildState &)
```

Границы Ctags · строки 514–514

```
514 Вызывает check(IsInitialState(EDDCRebuildState::Initial))
514 Возвращает *this
```

<a id="sym-1383644"></a>

## Nanite::FResources::BeginRebuildBulkDataFromCache

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 520 · prototype

```
void Nanite::FResources::BeginRebuildBulkDataFromCache(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347849)

Комментарий исходника

```
Begins an async rebuild of the bulk data from the cache. Must be paired with EndRebuildBulkDataFromCache.
```

<a id="sym-1383645"></a>

## Nanite::FResources::EndRebuildBulkDataFromCache

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 522 · prototype

```
void Nanite::FResources::EndRebuildBulkDataFromCache()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347851)

Комментарий исходника

```
Ends an async rebuild of the bulk data from the cache. May block if poll has not returned true.
```

<a id="sym-1383646"></a>

## Nanite::FResources::DropBulkData

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 524 · prototype

```
void Nanite::FResources::DropBulkData()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347845)

<a id="sym-1383647"></a>

## Nanite::FResources::RebuildBulkDataFromDDC

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 527 · prototype

```
void Nanite::FResources::RebuildBulkDataFromDDC(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347848)

<a id="sym-1383648"></a>

## Nanite::FResources::HasBuildFromDDCError

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 529 · prototype

```
bool Nanite::FResources::HasBuildFromDDCError() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347846)

<a id="sym-1383649"></a>

## Nanite::FResources::SetHasBuildFromDDCError

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 530 · prototype

```
void Nanite::FResources::SetHasBuildFromDDCError(bool bHasError)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347847)

<a id="sym-1383650"></a>

## Nanite::FResources::RebuildBulkDataFromCacheAsync

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 537 · prototype

```
bool Nanite::FResources::RebuildBulkDataFromCacheAsync(const UObject * Owner,bool & bFailed)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347852)

Комментарий исходника

```
Requests (or polls) an async operation that rebuilds the streaming bulk data from the cache.
If a rebuild is already in progress, the call will just poll the pending operation.
If true is returned, the operation is complete and it is safe to access the streaming data.
If false is returned, the operation has not yet completed.
The operation can fail, which is indicated by the value of bFailed.
```

<a id="sym-1383651"></a>

## Nanite::FResources::InitResources

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 540 · prototype

```
void Nanite::FResources::InitResources(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347838)

<a id="sym-1383652"></a>

## Nanite::FResources::ReleaseResources

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 541 · prototype

```
bool Nanite::FResources::ReleaseResources()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347840)

<a id="sym-1383653"></a>

## Nanite::FResources::Serialize

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 543 · prototype

```
void Nanite::FResources::Serialize(FArchive & Ar,UObject * Owner,bool bCooked)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347842)

<a id="sym-1383654"></a>

## Nanite::FResources::HasStreamingData

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 544 · prototype

```
bool Nanite::FResources::HasStreamingData() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347844)

<a id="sym-1383655"></a>

## Nanite::FResources::GetResourceSizeEx

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 546 · prototype

```
void Nanite::FResources::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347853)

<a id="sym-1383656"></a>

## Nanite::FResources::IsRootPage

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 547 · function

```
bool Nanite::FResources::IsRootPage(uint32 PageIndex) const
```

Результат определяет оператор < для левого операнда PageIndex и правого операнда NumRootPages.

AST · строки 547–547

```
547 Возвращает PageIndex < NumRootPages
```

<a id="sym-1383657"></a>

## Nanite::FResources::TrueForAllPages

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 552 · prototype

```
bool Nanite::FResources::TrueForAllPages(FPageRangeKey PageRangeKey,const TFunc & Func,bool bStreamingPagesOnly=false) const
```

[Разбор связанной реализации](symbols-1384.md#sym-1383661)

Комментарий исходника

```
Performs a truth check for all pages in a page range, potentially using the lookup when the key denotes multiple page
ranges (range of ranges). NOTE: Iteration is terminated if `Func` returns false.
```

<a id="sym-1383658"></a>

## Nanite::FResources::ForEachPage

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 554 · prototype

```
void Nanite::FResources::ForEachPage(FPageRangeKey PageRangeKey,const TFunc & Func,bool bStreamingPagesOnly=false) const
```

[Разбор связанной реализации](symbols-1384.md#sym-1383662)

<a id="sym-1383659"></a>

## Nanite::FResources::IsValidPageRangeKey

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 555 · prototype

```
bool Nanite::FResources::IsValidPageRangeKey(FPageRangeKey PageRangeKey) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347854)

<a id="sym-1383660"></a>

## Nanite::FResources::SerializeInternal

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 558 · prototype

```
void Nanite::FResources::SerializeInternal(FArchive & Ar,UObject * Owner,bool bCooked)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347843)

<a id="sym-1383661"></a>

## Nanite::FResources::TrueForAllPages

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 562 · function

```
bool Nanite::FResources::TrueForAllPages(FPageRangeKey PageRangeKey,const TFunc & Func,bool bStreamingPagesOnly) const
```

AST · строки 562–601

```
564 Если (bStreamingPagesOnly)
566   Если (!PageRangeKey.HasStreamingPages())
568     Возвращает true
570   Вызывает PageRangeKey.RemoveRootPages(NumRootPages)
573 Если (PageRangeKey.IsMultiRange())
575   Объявляет — const uint32 NumRanges = PageRangeKey.GetNumPagesOrRanges();
576   Цикл — for (uint32 i = 0; i < NumRanges; i++)
578     Объявляет — const FPageRangeKey PageRange = PageRangeLookup[PageRangeKey.GetStartIndex() + i];
579     Вызывает check(!PageRange.IsEmpty() && !PageRange.IsMultiRange())
580     Если (!TrueForAllPages(PageRange, Func, bStreamingPagesOnly))
582       Возвращает false
586 Иначе
588   Объявляет — uint32 StartPage = PageRangeKey.GetStartIndex();
589   Объявляет — uint32 NumPages = PageRangeKey.GetNumPagesOrRanges();
590   Цикл — for (uint32 i = 0; i < NumPages; ++i)
592     Объявляет — const uint32 PageIndex = StartPage + i;
593     Если (!Func(PageIndex))
595       Возвращает false
600 Возвращает true
```

<a id="sym-1383662"></a>

## Nanite::FResources::ForEachPage

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 604 · function

```
void Nanite::FResources::ForEachPage(FPageRangeKey PageRangeKey,const TFunc & Func,bool bStreamingPagesOnly) const
```

AST · строки 604–607

```
606 Вызывает TrueForAllPages(PageRangeKey, [&Func](uint32 PageIndex) { Func(PageIndex); return true; }, bStreamingPagesOnly)
```

<a id="sym-1383663"></a>

## Nanite::FResources::ForEachPage::__anon8b5df2a80402

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 606 · function

```
Nanite::FResources::ForEachPage::__anon8b5df2a80402(uint32 PageIndex)
```

Лямбда AST · строки 606–606

```
606 Захват лямбды — [&Func]
606 Вызывает Func(PageIndex)
606 Возвращает true
```

<a id="sym-1383664"></a>

## Nanite::FVertexFactoryResource::InitRHI

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 612 · prototype

```
void Nanite::FVertexFactoryResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347954)

<a id="sym-1383665"></a>

## Nanite::FVertexFactoryResource::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 613 · prototype

```
void Nanite::FVertexFactoryResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347955)

<a id="sym-1383666"></a>

## Nanite::FVertexFactoryResource::GetVertexFactory

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 615 · function

```
FNaniteVertexFactory * Nanite::FVertexFactoryResource::GetVertexFactory()
```

AST · строки 615–615

```
615 Возвращает VertexFactory
```

<a id="sym-1383667"></a>

## ClearNaniteResources

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 623 · prototype

```
void ClearNaniteResources(TPimplPtr<Nanite::FResources> & InResources)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347966)

<a id="sym-1383668"></a>

## InitNaniteResources

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 624 · prototype

```
void InitNaniteResources(TPimplPtr<Nanite::FResources> & InResources,bool bRecreate=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347967)

<a id="sym-1383669"></a>

## GetNaniteResourcesSize

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 626 · prototype

```
uint64 GetNaniteResourcesSize(const TPimplPtr<Nanite::FResources> & InResources)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347968)

<a id="sym-1383670"></a>

## GetNaniteResourcesSizeEx

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 627 · prototype

```
void GetNaniteResourcesSizeEx(const TPimplPtr<Nanite::FResources> & InResources,FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347970)

<a id="sym-1383671"></a>

## GetNaniteResourcesSize

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 629 · prototype

```
uint64 GetNaniteResourcesSize(const Nanite::FResources & InResources)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347969)

<a id="sym-1383672"></a>

## GetNaniteResourcesSizeEx

Source/Runtime/Engine/Public/Rendering/NaniteResources.h, строка 630 · prototype

```
void GetNaniteResourcesSizeEx(const Nanite::FResources & InResources,FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347971)

<a id="sym-1383673"></a>

## Nanite::FNaniteResourcesHelper::HasValidNaniteData

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 32 · prototype

```
bool Nanite::FNaniteResourcesHelper::HasValidNaniteData(const T & Component)
```

[Разбор связанной реализации](symbols-1384.md#sym-1383691)

<a id="sym-1383674"></a>

## Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 35 · prototype

```
bool Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy(const T & Component,FMaterialAudit * OutNaniteMaterials)
```

[Разбор связанной реализации](symbols-1384.md#sym-1383690)

<a id="sym-1383675"></a>

## Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 38 · prototype

```
bool Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials(const T & Component,bool bDoingMaterialAudit)
```

[Разбор связанной реализации](symbols-1384.md#sym-1383692)

<a id="sym-1383676"></a>

## Nanite::FNaniteResourcesHelper::AuditMaterials

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 41 · prototype

```
FMaterialAudit & Nanite::FNaniteResourcesHelper::AuditMaterials(const T * Component,FMaterialAudit & Audit,bool bSetMaterialUsage)
```

[Разбор связанной реализации](symbols-1384.md#sym-1383693)

<a id="sym-1383677"></a>

## Nanite::Private::GetMaterialMeshName

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 54 · function

```
FString Nanite::Private::GetMaterialMeshName(const T & Object)
```

AST · строки 54–57

```
56 Возвращает Object.GetStaticMesh()->GetName()
```

<a id="sym-1383678"></a>

## Nanite::Private::IsMaterialSkeletalMesh

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 60 · function

```
bool Nanite::Private::IsMaterialSkeletalMesh(const T & Object)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–63

```
62 Возвращает false
```

<a id="sym-1383679"></a>

## Nanite::Private::GetMaterialSlotInfos

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 66 · function

```
TArray<FAuditMaterialSlotInfo,TInlineAllocator<32>> Nanite::Private::GetMaterialSlotInfos(const T & Object)
```

AST · строки 66–83

```
68 Объявляет — TArray<FAuditMaterialSlotInfo, TInlineAllocator<32>> Infos;
70 Если (UStaticMesh* StaticMesh = Object.GetStaticMesh())
72   Объявляет — TArray<FStaticMaterial>& StaticMaterials = StaticMesh->GetStaticMaterials();
74   Объявляет — uint32 Index = 0;
75   Перебор — for (FStaticMaterial& Material : StaticMaterials)
77     Вызывает Infos.Add({ Object.GetNaniteAuditMaterial(Index), Material.MaterialSlotName, Material.UVChannelData })
78     Операция — Index++
82 Возвращает Infos
```

<a id="sym-1383680"></a>

## Nanite::Private::GetMaterialMeshName

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 86 · prototype

```
FString Nanite::Private::GetMaterialMeshName(const USkinnedMeshComponent & Object)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347974)

<a id="sym-1383681"></a>

## Nanite::Private::GetMaterialMeshName

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 89 · prototype

```
FString Nanite::Private::GetMaterialMeshName(const FSkinnedMeshSceneProxyDesc & Object)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347975)

<a id="sym-1383682"></a>

## Nanite::Private::GetMaterialMeshName

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 92 · prototype

```
FString Nanite::Private::GetMaterialMeshName(const FInstancedSkinnedMeshSceneProxyDesc & Object)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347976)

<a id="sym-1383683"></a>

## Nanite::Private::IsMaterialSkeletalMesh

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 95 · prototype

```
bool Nanite::Private::IsMaterialSkeletalMesh(const USkinnedMeshComponent & Object)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347977)

<a id="sym-1383684"></a>

## Nanite::Private::IsMaterialSkeletalMesh

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 98 · prototype

```
bool Nanite::Private::IsMaterialSkeletalMesh(const FSkinnedMeshSceneProxyDesc & Object)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347978)

<a id="sym-1383685"></a>

## Nanite::Private::IsMaterialSkeletalMesh

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 101 · prototype

```
bool Nanite::Private::IsMaterialSkeletalMesh(const FInstancedSkinnedMeshSceneProxyDesc & Object)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347979)

<a id="sym-1383686"></a>

## Nanite::Private::GetMaterialSlotInfos

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 104 · prototype

```
TArray<FAuditMaterialSlotInfo,TInlineAllocator<32>> Nanite::Private::GetMaterialSlotInfos(const USkinnedMeshComponent & Object)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347980)

<a id="sym-1383687"></a>

## Nanite::Private::GetMaterialSlotInfos

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 107 · prototype

```
TArray<FAuditMaterialSlotInfo,TInlineAllocator<32>> Nanite::Private::GetMaterialSlotInfos(const FSkinnedMeshSceneProxyDesc & Object)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347981)

<a id="sym-1383688"></a>

## Nanite::Private::GetMaterialSlotInfos

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 110 · prototype

```
TArray<FAuditMaterialSlotInfo,TInlineAllocator<32>> Nanite::Private::GetMaterialSlotInfos(const FInstancedSkinnedMeshSceneProxyDesc & Object)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347982)

<a id="sym-1383689"></a>

## Nanite::ShouldLogMaterialWarning

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 117 · function

```
bool Nanite::ShouldLogMaterialWarning(const FString & MaterialName,const FString & MeshName)
```

AST · строки 117–151

```
119 Объявляет — constexpr uint32 MaxEntries = 4096;
120 Объявляет — static FRWLock RWLock;
121 Объявляет — static TSet<uint64> WarnedCombinations;
124 Объявляет — FXxHash64Builder HashBuilder;
125 Вызывает HashBuilder.Update(MaterialName.GetCharArray().GetData(), MaterialName.GetCharArray().Num() * sizeof(FString::ElementType))
126 Вызывает HashBuilder.Update(MeshName.GetCharArray().GetData(), MeshName.GetCharArray().Num() * sizeof(FString::ElementType))
127 Объявляет — const uint64 Hash = HashBuilder.Finalize().Hash;
131 Объявляет — FReadScopeLock ReadLock(RWLock);
132 Если (WarnedCombinations.Contains(Hash))
134   Возвращает false
140 Объявляет — FWriteScopeLock WriteLock(RWLock);
143 Объявляет — bool bAlreadyInSet = false;
144 Если (WarnedCombinations.Num() >= MaxEntries)
146   Вызывает WarnedCombinations.Reset()
148 Вызывает WarnedCombinations.Add(Hash, &bAlreadyInSet)
149 Возвращает !bAlreadyInSet
```

<a id="sym-1383690"></a>

## Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 155 · function

```
bool Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy(const T & Component,FMaterialAudit * OutNaniteMaterials)
```

AST · строки 155–194

```
158 Ветка препроцессора — #if WITH_EDITORONLY_DATA
159   Объявляет — const bool bForceFallback = Component.IsDisplayNaniteFallbackMesh();
160   Ветка препроцессора — #else
161     Объявляет — const bool bForceFallback = false;
164 Если (bForceFallback || Component.IsDisallowNanite() || Component.IsForceDisableNanite())
167   Возвращает false
170 Объявляет — const EShaderPlatform ShaderPlatform = Component.GetScene() ? Component.GetScene()->GetShaderPlatform() : GMaxRHIShaderPlatform;
172 Если (!UseNanite(ShaderPlatform) || !Component.HasValidNaniteData())
174   Возвращает false
178 Объявляет — FMaterialAudit NaniteMaterials{};
179 Вызывает AuditMaterials(&Component, NaniteMaterials, OutNaniteMaterials != nullptr)
181 Объявляет — const bool bIsMaskingAllowed = Nanite::IsMaskingAllowed(Component.GetWorld(), Component.IsForceNaniteForMasked());
182 Если (!NaniteMaterials.IsValid(bIsMaskingAllowed))
184   Возвращает false
187 Если (OutNaniteMaterials)
189   Записывает в *OutNaniteMaterials значение MoveTemp(NaniteMaterials)
193 Возвращает true
```

<a id="sym-1383691"></a>

## Nanite::FNaniteResourcesHelper::HasValidNaniteData

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 197 · function

```
bool Nanite::FNaniteResourcesHelper::HasValidNaniteData(const T & Component)
```

AST · строки 197–201

```
199 Объявляет — const FResources* NaniteResources = Component.GetNaniteResources();
200 Возвращает NaniteResources != nullptr ? NaniteResources->PageStreamingStates.Num() > 0 : false
```

<a id="sym-1383692"></a>

## Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 204 · function

```
bool Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials(const T & Component,bool bDoingMaterialAudit)
```

AST · строки 204–208

```
207 Возвращает (bDoingMaterialAudit || FNaniteResourcesHelper::ShouldCreateNaniteProxy(Component, nullptr)) && Nanite::GEnableNaniteMaterialOverrides != 0
```

<a id="sym-1383693"></a>

## Nanite::FNaniteResourcesHelper::AuditMaterials

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 211 · function

```
FMaterialAudit & Nanite::FNaniteResourcesHelper::AuditMaterials(const T * Component,FMaterialAudit & Audit,bool bSetMaterialUsage)
```

Границы Ctags · строки 211–380

```
213 Объявляет — static const auto NaniteForceEnableMeshesCvar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.ForceEnableMeshes"));
214 Объявляет — static const bool bNaniteForceEnableMeshes = NaniteForceEnableMeshesCvar && NaniteForceEnableMeshesCvar->GetValueOnAnyThread() != 0;
216 Объявляет — static const auto CVarLumenDetectCardSharingCompatibility = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.LumenScene.SurfaceCache.DetectCardSharingCompatibility"));
217 Объявляет — const bool bLumenDetectCardSharingCompatibility = CVarLumenDetectCardSharingCompatibility && CVarLumenDetectCardSharingCompatibility->GetValueOnAnyThread() != 0;
219 Записывает в Audit.bHasAnyError значение false
220 Вызывает Audit.Entries.Reset()
222 Если (Component != nullptr)
224   Объявляет — TArray<Private::FAuditMaterialSlotInfo, TInlineAllocator<32>> Slots = Nanite::Private::GetMaterialSlotInfos(*Component);
226   Записывает в Audit.bCompatibleWithLumenCardSharing значение Slots.Num() > 0
228   Объявляет — uint32 Index = 0;
229   Перебор — for (const Private::FAuditMaterialSlotInfo& SlotInfo : Slots)
231     Объявляет — FMaterialAuditEntry& Entry = Audit.Entries.AddDefaulted_GetRef();
232     Записывает в Entry.MaterialSlotName значение SlotInfo.SlotName
233     Записывает в Entry.MaterialIndex значение Index
234     Операция — Index++
235     Записывает в Entry.Material значение SlotInfo.Material
236     Записывает в Entry.bHasNullMaterial значение Entry.Material == nullptr
237     Записывает в Entry.LocalUVDensities значение FVector4f( SlotInfo.UVChannelData.LocalUVDensities[0], SlotInfo.UVChannelData.LocalUVDensities[1], SlotInfo.UVChannelData.LocalUVDensities[2], SlotInfo.UVChannelData.LocalUVDensities[3] )
244     Если (Entry.bHasNullMaterial)
247       Записывает в Entry.Material значение UMaterial::GetDefaultMaterial(MD_Surface)
250     Объявляет — const UMaterial* Material = Entry.Material->GetMaterial_Concurrent();
251     Вызывает check(Material != nullptr)
253     Объявляет — const EBlendMode BlendMode = Entry.Material->GetBlendMode();
255     Объявляет — bool bUsingCookedEditorData = false;
256     Ветка препроцессора — #if WITH_EDITORONLY_DATA
257       Записывает в bUsingCookedEditorData значение Material->GetOutermost()->bIsCookedForEditor
259     Объявляет — bool bUsageSetSuccessfully = false;
261     Объявляет — const FMaterialCachedExpressionData& CachedMaterialData = Material->GetCachedExpressionData();
262     Записывает в Entry.bHasVertexInterpolator значение CachedMaterialData.bHasVertexInterpolator
263     Записывает в Entry.bHasPerInstanceRandomID значение CachedMaterialData.bHasPerInstanceRandom
264     Записывает в Entry.bHasPerInstanceCustomData значение CachedMaterialData.bHasPerInstanceCustomData
265     Записывает в Entry.bHasVertexUVs значение CachedMaterialData.bHasCustomizedUVs
266     Записывает в Entry.bHasPixelDepthOffset значение Material->HasPixelDepthOffsetConnected()
267     Записывает в Entry.bHasWorldPositionOffset значение Material->HasVertexPositionOffsetConnected()
268     Записывает в Entry.bHasTessellationEnabled значение Material->IsTessellationEnabled()
269     Записывает в Entry.bHasUnsupportedBlendMode значение !IsSupportedBlendMode(BlendMode)
270     Записывает в Entry.bHasUnsupportedShadingModel значение !IsSupportedShadingModel(Material->GetShadingModels())
271     Записывает в Entry.bHasInvalidUsage значение (bUsingCookedEditorData || !bSetMaterialUsage) ? Entry.Material->NeedsSetMaterialUsage_Concurrent(bUsageSetSuccessfully, MATUSAGE_Nanite) : !Entry.Material->CheckMaterialUsage_Concurrent(MATUSAGE_Nanite)
273     Если (Private::IsMaterialSkeletalMesh(*Component))
275       Обновляет Entry.bHasInvalidUsage операцией |= с (bUsingCookedEditorData || !bSetMaterialUsage) ? Entry.Material->NeedsSetMaterialUsage_Concurrent(bUsageSetSuccessfully, MATUSAGE_SkeletalMesh) : !Entry.Material->CheckMaterialUsage_Concurrent(MATUSAGE_SkeletalMesh)
278     Обновляет Audit.bHasMasked операцией |= с (BlendMode == BLEND_Masked)
282     Записывает в Entry.bHasTranslucency значение !Entry.bHasUnsupportedBlendMode && IsTranslucentOnlyBlendMode(BlendMode)
284     Если (Material->bIsSky)
287       Записывает в Audit.bHasSky значение true
290     Объявляет — auto IsCompatibleWithLumenCardSharing = [&]() { if (Entry.Material->IsCompatibleWithLumenCardSharing()) { // Material is explicitly marked as compatible return true; } return bLumenDetectCardSharingCompatibility && !CachedMaterialData.bHasPerInstanceRandom && !CachedMaterialData.bHasPerInstanceCustomData && !CachedMaterialData.bHasWorldPosition; };
304     Если (!IsCompatibleWithLumenCardSharing())
306       Записывает в Audit.bCompatibleWithLumenCardSharing значение false
309     Записывает в Entry.bHasAnyError значение Entry.bHasUnsupportedBlendMode | Entry.bHasUnsupportedShadingModel | Entry.bHasInvalidUsage
314     Если (!bUsingCookedEditorData && Entry.bHasAnyError && !Audit.bHasAnyError)
317       Записывает в Audit.AssetName значение Private::GetMaterialMeshName(*Component)
318       Записывает в Audit.FallbackMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
321     Обновляет Audit.bHasAnyError операцией |= с Entry.bHasAnyError
323     Ветка препроцессора — #if !(UE_BUILD_SHIPPING) || WITH_EDITOR
324       Если (!bUsingCookedEditorData && !bNaniteForceEnableMeshes)
326         Если (Entry.bHasUnsupportedBlendMode && ShouldLogMaterialWarning(Entry.Material->GetName(), Audit.AssetName))
328           Объявляет — const FString BlendModeName = GetBlendModeString(Entry.Material->GetBlendMode());
329           Если (Private::IsMaterialSkeletalMesh(*Component))
331             Вызывает UE_LOGF( LogSkeletalMesh, Warning, "Invalid material [%ls] used on Nanite skeletal mesh [%ls]. Only opaque or masked blend modes are currently supported, [%ls] blend mode was specified.", *Entry.Material->GetName(), *Audit.AssetName, *BlendModeName )
339           Иначе
341             Вызывает UE_LOGF( LogStaticMesh, Warning, "Invalid material [%ls] used on Nanite static mesh [%ls]. Only opaque or masked blend modes are currently supported, [%ls] blend mode was specified. (NOTE: \"Disallow Nanite\" on static mesh components can be used to suppress this warning and forcibly render the object as non-Nanite.)", *Entry.Material->GetName(), *Audit.AssetName, *BlendModeName )
350         Если (Entry.bHasUnsupportedShadingModel && ShouldLogMaterialWarning(Entry.Material->GetName(), Audit.AssetName))
352           Объявляет — const FString ShadingModelString = GetShadingModelFieldString(Entry.Material->GetShadingModels());
353           Если (Private::IsMaterialSkeletalMesh(*Component))
355             Вызывает UE_LOGF( LogSkeletalMesh, Warning, "Invalid material [%ls] used on Nanite skeletal mesh [%ls]. The SingleLayerWater shading model is currently not supported, [%ls] shading model was specified.", *Entry.Material->GetName(), *Audit.AssetName, *ShadingModelString )
363           Иначе
365             Вызывает UE_LOGF( LogStaticMesh, Warning, "Invalid material [%ls] used on Nanite static mesh [%ls]. The SingleLayerWater shading model is currently not supported, [%ls] shading model was specified. (NOTE: \"Disallow Nanite\" on static mesh components can be used to suppress this warning and forcibly render the object as non-Nanite.)", *Entry.Material->GetName(), *Audit.AssetName, *ShadingModelString )
379 Возвращает Audit
```

<a id="sym-1383694"></a>

## Nanite::FNaniteResourcesHelper::AuditMaterials::__anon0a9563280102

Source/Runtime/Engine/Public/Rendering/NaniteResourcesHelper.h, строка 291 · function

```
Nanite::FNaniteResourcesHelper::AuditMaterials::__anon0a9563280102()
```

Лямбда AST · строки 291–302

```
290 Захват лямбды — [&]
292 Если (Entry.Material->IsCompatibleWithLumenCardSharing())
295   Возвращает true
298 Возвращает bLumenDetectCardSharingCompatibility && !CachedMaterialData.bHasPerInstanceRandom && !CachedMaterialData.bHasPerInstanceCustomData && !CachedMaterialData.bHasWorldPosition
```

<a id="sym-1383695"></a>

## Nanite::GetTypeHash

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 33 · function

```
uint32 Nanite::GetTypeHash(const FPageKey & Key)
```

AST · строки 33–36

```
35 Возвращает Key.RuntimeResourceID * 0xFC6014F9u + Key.PageIndex * 0x58399E77u
```

<a id="sym-1383696"></a>

## Nanite::FPageKey::operator ==

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 38 · function

```
bool Nanite::FPageKey::operator ==(const FPageKey & Other) const
```

AST · строки 38–41

```
40 Возвращает RuntimeResourceID == Other.RuntimeResourceID && PageIndex == Other.PageIndex
```

<a id="sym-1383697"></a>

## Nanite::FPageKey::operator !=

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 43 · function

```
bool Nanite::FPageKey::operator !=(const FPageKey & Other) const
```

AST · строки 43–46

```
45 Возвращает !(*this == Other)
```

<a id="sym-1383698"></a>

## Nanite::FPageKey::operator <

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 48 · function

```
bool Nanite::FPageKey::operator <(const FPageKey & Other) const
```

AST · строки 48–51

```
50 Возвращает RuntimeResourceID != Other.RuntimeResourceID ? RuntimeResourceID < Other.RuntimeResourceID : PageIndex < Other.PageIndex
```

<a id="sym-1383699"></a>

## Nanite::FStreamingRequest::operator <

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 59 · function

```
bool Nanite::FStreamingRequest::operator <(const FStreamingRequest & Other) const
```

AST · строки 59–62

```
61 Возвращает Key != Other.Key ? Key < Other.Key : Priority > Other.Priority
```

<a id="sym-1383700"></a>

## Nanite::FStreamingManager::FStreamingManager

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 71 · prototype

```
Nanite::FStreamingManager::FStreamingManager()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348004)

<a id="sym-1383701"></a>

## Nanite::FStreamingManager::InitRHI

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 73 · prototype

```
void Nanite::FStreamingManager::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348005)

<a id="sym-1383702"></a>

## Nanite::FStreamingManager::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 74 · prototype

```
void Nanite::FStreamingManager::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348008)

<a id="sym-1383703"></a>

## Nanite::FStreamingManager::Add

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 76 · prototype

```
void Nanite::FStreamingManager::Add(FResources * Resources)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348009)

<a id="sym-1383704"></a>

## Nanite::FStreamingManager::Remove

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 77 · prototype

```
void Nanite::FStreamingManager::Remove(FResources * Resources)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348010)

<a id="sym-1383705"></a>

## Nanite::FStreamingManager::BeginAsyncUpdate

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 79 · prototype

```
void Nanite::FStreamingManager::BeginAsyncUpdate(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348041)

<a id="sym-1383706"></a>

## Nanite::FStreamingManager::EndAsyncUpdate

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 80 · prototype

```
void Nanite::FStreamingManager::EndAsyncUpdate(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348057)

<a id="sym-1383707"></a>

## Nanite::FStreamingManager::IsAsyncUpdateInProgress

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 81 · prototype

```
bool Nanite::FStreamingManager::IsAsyncUpdateInProgress()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348059)

<a id="sym-1383708"></a>

## Nanite::FStreamingManager::IsSafeForRendering

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 82 · prototype

```
bool Nanite::FStreamingManager::IsSafeForRendering() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348060)

<a id="sym-1383709"></a>

## Nanite::FStreamingManager::SubmitFrameStreamingRequests

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 85 · prototype

```
void Nanite::FStreamingManager::SubmitFrameStreamingRequests(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348058)

<a id="sym-1383710"></a>

## Nanite::FStreamingManager::GetStreamingRequestsBuffer

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 87 · prototype

```
FRDGBuffer * Nanite::FStreamingManager::GetStreamingRequestsBuffer(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348013)

<a id="sym-1383711"></a>

## Nanite::FStreamingManager::GetHierarchySRV

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 88 · prototype

```
FRDGBufferSRV * Nanite::FStreamingManager::GetHierarchySRV(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348014)

<a id="sym-1383712"></a>

## Nanite::FStreamingManager::GetClusterPageDataSRV

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 89 · prototype

```
FRDGBufferSRV * Nanite::FStreamingManager::GetClusterPageDataSRV(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348015)

<a id="sym-1383713"></a>

## Nanite::FStreamingManager::GetStreamingRequestsBufferVersion

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 91 · prototype

```
uint32 Nanite::FStreamingManager::GetStreamingRequestsBufferVersion() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348063)

<a id="sym-1383714"></a>

## Nanite::FStreamingManager::GetQualityScaleFactor

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 93 · function

```
float Nanite::FStreamingManager::GetQualityScaleFactor() const
```

AST · строки 93–96

```
95 Возвращает QualityScaleFactor
```

<a id="sym-1383715"></a>

## Nanite::FStreamingManager::GetMaxStreamingPages

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 98 · function

```
uint32 Nanite::FStreamingManager::GetMaxStreamingPages() const
```

AST · строки 98–101

```
100 Возвращает MaxStreamingPages
```

<a id="sym-1383716"></a>

## Nanite::FStreamingManager::GetMaxRootPages

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 103 · function

```
uint32 Nanite::FStreamingManager::GetMaxRootPages() const
```

AST · строки 103–106

```
105 Возвращает MaxRootPages
```

<a id="sym-1383717"></a>

## Nanite::FStreamingManager::GetMaxHierarchyLevels

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 108 · function

```
uint32 Nanite::FStreamingManager::GetMaxHierarchyLevels() const
```

AST · строки 108–111

```
110 Возвращает MaxHierarchyLevels
```

<a id="sym-1383718"></a>

## Nanite::FStreamingManager::HasResourceEntries

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 113 · function

```
bool Nanite::FStreamingManager::HasResourceEntries() const
```

Результат определяет оператор > для левого операнда NumResources и правого операнда 0u.

AST · строки 113–116

```
115 Возвращает NumResources > 0u
```

<a id="sym-1383719"></a>

## Nanite::FStreamingManager::GetAndClearModifiedResources

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 118 · function

```
TMap<uint32,uint32> Nanite::FStreamingManager::GetAndClearModifiedResources()
```

Возвращает результат MoveTemp с аргументами ModifiedResources. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает MoveTemp(ModifiedResources)
```

<a id="sym-1383720"></a>

## Nanite::FStreamingManager::GetAndClearModifiedPages

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 123 · function

```
void Nanite::FStreamingManager::GetAndClearModifiedPages(TSet<FPageInfo> & OutInstalledPages,TSet<FPageInfo> & OutUninstalledPages)
```

AST · строки 123–127

```
125 Записывает в OutInstalledPages значение MoveTemp(InstalledPages)
126 Записывает в OutUninstalledPages значение MoveTemp(UninstalledPages)
```

<a id="sym-1383721"></a>

## Nanite::FStreamingManager::PrefetchResource

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 129 · prototype

```
void Nanite::FStreamingManager::PrefetchResource(const FResources * Resource,uint32 NumFramesUntilRender)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348061)

<a id="sym-1383722"></a>

## Nanite::FStreamingManager::RequestNanitePages

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 130 · prototype

```
void Nanite::FStreamingManager::RequestNanitePages(TArray<uint32> && InRequestStream)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348062)

<a id="sym-1383723"></a>

## Nanite::FStreamingManager::GetRequestRecordBuffer

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 133 · prototype

```
uint64 Nanite::FStreamingManager::GetRequestRecordBuffer(TMap<uint64,uint32> & OutRequestData)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348064)

<a id="sym-1383724"></a>

## Nanite::FStreamingManager::SetRequestRecordBuffer

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 134 · prototype

```
void Nanite::FStreamingManager::SetRequestRecordBuffer(uint64 Handle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348066)

<a id="sym-1383725"></a>

## Nanite::FStreamingManager::PackRequestsToStream

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 135 · prototype

```
void Nanite::FStreamingManager::PackRequestsToStream(TMap<uint64,uint32> const & InPageIdAndPriorities,TArray<uint32> & OutRequestStream)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348065)

<a id="sym-1383726"></a>

## Nanite::FStreamingManager::FPendingPage::FPendingPage

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 182 · function

```
Nanite::FStreamingManager::FPendingPage::FPendingPage()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает Reset()
```

<a id="sym-1383727"></a>

## Nanite::FStreamingManager::FPendingPage::Reset

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 187 · function

```
void Nanite::FStreamingManager::FPendingPage::Reset()
```

AST · строки 187–202

```
189 Ветка препроцессора — #if WITH_EDITOR
190   Вызывает SharedBuffer.Reset()
191   Вызывает DCCRequestCompleted.store(false, std::memory_order_relaxed)
192   Записывает в State значение EState::None
194 Записывает в RequestBuffer значение FIoBuffer()
195 Вызывает Request.Reset()
197 Записывает в GPUPageIndex значение INDEX_NONE
198 Записывает в InstallKey значение FPageKey()
199 Записывает в RingBufferAllocationSize значение 0
200 Записывает в BytesLeftToStream значение 0
201 Записывает в RetryCount значение 0
```

<a id="sym-1383728"></a>

## Nanite::FStreamingManager::FHeapBuffer::Release

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 212 · function

```
void Nanite::FStreamingManager::FHeapBuffer::Release()
```

AST · строки 212–216

```
214 Записывает в UploadBuffer значение {}
215 Записывает в DataBuffer значение {}
```

<a id="sym-1383729"></a>

## Nanite::FStreamingManager::FRegisteredVirtualPage::operator ==

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 224 · prototype

```
bool Nanite::FStreamingManager::FRegisteredVirtualPage::operator ==(const FRegisteredVirtualPage &) const
```

Явное объявление · строки 224–224

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1383730"></a>

## Nanite::FStreamingManager::FResidentVirtualPage::operator ==

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 231 · prototype

```
bool Nanite::FStreamingManager::FResidentVirtualPage::operator ==(const FResidentVirtualPage &) const
```

Явное объявление · строки 231–231

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1383731"></a>

## Nanite::FStreamingManager::FRootPageInfo::operator ==

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 269 · prototype

```
bool Nanite::FStreamingManager::FRootPageInfo::operator ==(const FRootPageInfo &) const
```

Явное объявление · строки 269–269

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1383732"></a>

## Nanite::FStreamingManager::AddRequest

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 360 · prototype

```
bool Nanite::FStreamingManager::AddRequest(uint32 RuntimeResourceID,uint32 PageIndex,uint32 VirtualPageIndex,uint32 Priority)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348043)

<a id="sym-1383733"></a>

## Nanite::FStreamingManager::AddRequest

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 361 · prototype

```
bool Nanite::FStreamingManager::AddRequest(uint32 RuntimeResourceID,uint32 PageIndex,uint32 Priority)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348044)

<a id="sym-1383734"></a>

## Nanite::FStreamingManager::AddPendingGPURequests

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 362 · prototype

```
void Nanite::FStreamingManager::AddPendingGPURequests()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348045)

<a id="sym-1383735"></a>

## Nanite::FStreamingManager::AddPendingExplicitRequests

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 363 · prototype

```
void Nanite::FStreamingManager::AddPendingExplicitRequests()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348038)

<a id="sym-1383736"></a>

## Nanite::FStreamingManager::AddPendingResourcePrefetchRequests

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 364 · prototype

```
void Nanite::FStreamingManager::AddPendingResourcePrefetchRequests()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348039)

<a id="sym-1383737"></a>

## Nanite::FStreamingManager::AddParentRequests

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 365 · prototype

```
void Nanite::FStreamingManager::AddParentRequests()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348050)

<a id="sym-1383738"></a>

## Nanite::FStreamingManager::AddParentRegisteredRequestsRecursive

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 366 · prototype

```
void Nanite::FStreamingManager::AddParentRegisteredRequestsRecursive(uint32 RegisteredPageIndex,uint32 Priority)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348049)

<a id="sym-1383739"></a>

## Nanite::FStreamingManager::AddParentNewRequestsRecursive

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 367 · prototype

```
void Nanite::FStreamingManager::AddParentNewRequestsRecursive(const FResources & Resources,uint32 RuntimeResourceID,uint32 PageIndex,uint32 VirtualPageRangeStart,uint32 Priority)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348048)

<a id="sym-1383740"></a>

## Nanite::FStreamingManager::GetRootPage

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 369 · prototype

```
FRootPageInfo * Nanite::FStreamingManager::GetRootPage(uint32 RuntimeResourceID)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348012)

<a id="sym-1383741"></a>

## Nanite::FStreamingManager::GetResources

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 370 · prototype

```
FResources * Nanite::FStreamingManager::GetResources(uint32 RuntimeResourceID)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348011)

<a id="sym-1383742"></a>

## Nanite::FStreamingManager::SelectHighestPriorityPagesAndUpdateLRU

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 372 · prototype

```
void Nanite::FStreamingManager::SelectHighestPriorityPagesAndUpdateLRU(uint32 MaxSelectedPages)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348054)

<a id="sym-1383743"></a>

## Nanite::FStreamingManager::RegisterStreamingPage

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 374 · prototype

```
void Nanite::FStreamingManager::RegisterStreamingPage(uint32 RegisteredPageIndex,const FPageKey & Key)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348016)

<a id="sym-1383744"></a>

## Nanite::FStreamingManager::UnregisterStreamingPage

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 375 · prototype

```
void Nanite::FStreamingManager::UnregisterStreamingPage(const FPageKey & Key)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348017)

<a id="sym-1383745"></a>

## Nanite::FStreamingManager::MoveToEndOfLRUList

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 377 · prototype

```
void Nanite::FStreamingManager::MoveToEndOfLRUList(uint32 RegisteredPageIndex)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348051)

<a id="sym-1383746"></a>

## Nanite::FStreamingManager::CompactLRU

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 378 · prototype

```
void Nanite::FStreamingManager::CompactLRU()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348052)

<a id="sym-1383747"></a>

## Nanite::FStreamingManager::VerifyLRU

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 379 · prototype

```
void Nanite::FStreamingManager::VerifyLRU()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348053)

<a id="sym-1383748"></a>

## Nanite::FStreamingManager::ApplyFixups

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 381 · prototype

```
void Nanite::FStreamingManager::ApplyFixups(const FFixupChunk & FixupChunk,const FResources & Resources,const TSet<uint32> * NoWriteGPUPages,uint32 NumStreamingPages,uint32 PageToExclude,uint32 VirtualPageRangeStart,bool bUninstall,bool bAllowReconsider,bool bAllowReinstall)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348023)

<a id="sym-1383749"></a>

## Nanite::FStreamingManager::VerifyFixupState

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 382 · prototype

```
void Nanite::FStreamingManager::VerifyFixupState()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348024)

<a id="sym-1383750"></a>

## Nanite::FStreamingManager::ArePageDependenciesCommitted

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 384 · prototype

```
bool Nanite::FStreamingManager::ArePageDependenciesCommitted(const FResources & Resources,FPageRangeKey PageRangeKey,uint32 PageToExclude,uint32 VirtualPageRangeStart)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348018)

<a id="sym-1383751"></a>

## Nanite::FStreamingManager::ProcessNewResources

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 386 · prototype

```
void Nanite::FStreamingManager::ProcessNewResources(FRDGBuilder & GraphBuilder,FRDGBuffer * ClusterPageDataBuffer)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348031)

<a id="sym-1383752"></a>

## Nanite::FStreamingManager::ResizePoolAllocationIfNeeded

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 387 · prototype

```
FRDGBuffer * Nanite::FStreamingManager::ResizePoolAllocationIfNeeded(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348030)

<a id="sym-1383753"></a>

## Nanite::FStreamingManager::DetermineReadyOrSkippedPages

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 389 · prototype

```
uint32 Nanite::FStreamingManager::DetermineReadyOrSkippedPages(uint32 & TotalPageSize)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348037)

<a id="sym-1383754"></a>

## Nanite::FStreamingManager::InstallReadyPages

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 390 · prototype

```
void Nanite::FStreamingManager::InstallReadyPages(uint32 NumReadyOrSkippedPages)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348028)

<a id="sym-1383755"></a>

## Nanite::FStreamingManager::UninstallResidentPage

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 392 · prototype

```
void Nanite::FStreamingManager::UninstallResidentPage(uint32 GPUPageIndex,uint32 NumStreamingPages,const TSet<uint32> * NoWriteGPUPages,bool bApplyFixup)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348026)

<a id="sym-1383756"></a>

## Nanite::FStreamingManager::UninstallAllResidentPages

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 393 · prototype

```
void Nanite::FStreamingManager::UninstallAllResidentPages(uint32 NumStreamingPages)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348027)

<a id="sym-1383757"></a>

## Nanite::FStreamingManager::ResetStreamingStateCPU

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 395 · prototype

```
void Nanite::FStreamingManager::ResetStreamingStateCPU()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348006)

<a id="sym-1383758"></a>

## Nanite::FStreamingManager::UpdatePageConfiguration

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 396 · prototype

```
void Nanite::FStreamingManager::UpdatePageConfiguration()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348007)

<a id="sym-1383759"></a>

## Nanite::FStreamingManager::AsyncUpdate

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 399 · prototype

```
void Nanite::FStreamingManager::AsyncUpdate()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348056)

<a id="sym-1383760"></a>

## Nanite::FStreamingManager::SanityCheckStreamingRequests

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 402 · prototype

```
void Nanite::FStreamingManager::SanityCheckStreamingRequests(const struct FGPUStreamingRequest * StreamingRequestsPtr,const uint32 NumStreamingRequests)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348042)

<a id="sym-1383761"></a>

## Nanite::FStreamingManager::RecordGPURequests

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 406 · prototype

```
void Nanite::FStreamingManager::RecordGPURequests()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348067)

<a id="sym-1383762"></a>

## Nanite::FStreamingManager::BuildDDCRequest

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 407 · prototype

```
UE::DerivedData::FCacheGetChunkRequest Nanite::FStreamingManager::BuildDDCRequest(const FResources & Resources,const FPageStreamingState & PageStreamingState,const uint32 PendingPageIndex)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348069)

<a id="sym-1383763"></a>

## Nanite::FStreamingManager::RequestDDCData

Source/Runtime/Engine/Public/Rendering/NaniteStreamingManager.h, строка 408 · prototype

```
void Nanite::FStreamingManager::RequestDDCData(TConstArrayView<UE::DerivedData::FCacheGetChunkRequest> DDCRequests)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2084](symbols-1349.md#sym-1348037) · [строка 2996](symbols-1349.md#sym-1348056)

<a id="sym-1383764"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 18 · function

```
FArchive & operator <<(FArchive & Ar,FPositionVertex & V)
```

Границы Ctags · строки 18–22

```
20 Операция — Ar << V.Position
21 Возвращает Ar
```

<a id="sym-1383765"></a>

## FPositionVertexBuffer::FPositionVertexBuffer

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 31 · prototype

```
FPositionVertexBuffer::FPositionVertexBuffer()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346872)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1383766"></a>

## FPositionVertexBuffer::~FPositionVertexBuffer

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 34 · prototype

```
FPositionVertexBuffer::~FPositionVertexBuffer()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346873)

Комментарий исходника

```
Destructor.
```

<a id="sym-1383767"></a>

## FPositionVertexBuffer::CleanUp

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 37 · prototype

```
void FPositionVertexBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346874)

Комментарий исходника

```
Delete existing resources
```

<a id="sym-1383768"></a>

## FPositionVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 39 · prototype

```
void FPositionVertexBuffer::Init(uint32 NumVertices,bool bInNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346875)

<a id="sym-1383769"></a>

## FPositionVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 45 · prototype

```
void FPositionVertexBuffer::Init(const TArray<FStaticMeshBuildVertex> & InVertices,bool bInNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346876)

Комментарий исходника

```
Initializes the buffer with the given vertices, used to convert legacy layouts.
@param InVertices - The vertices to initialize the buffer with.
```

<a id="sym-1383770"></a>

## FPositionVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 46 · prototype

```
void FPositionVertexBuffer::Init(const FConstMeshBuildVertexView & InVertices,bool bInNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346877)

<a id="sym-1383771"></a>

## FPositionVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 52 · prototype

```
void FPositionVertexBuffer::Init(const FPositionVertexBuffer & InVertexBuffer,bool bInNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346878)

Комментарий исходника

```
Initializes this vertex buffer with the contents of the given vertex buffer.
@param InVertexBuffer - The vertex buffer to initialize from.
```

<a id="sym-1383772"></a>

## FPositionVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 54 · prototype

```
void FPositionVertexBuffer::Init(const TArray<FVector3f> & InPositions,bool bInNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346879)

<a id="sym-1383773"></a>

## FPositionVertexBuffer::AppendVertices

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 63 · prototype

```
bool FPositionVertexBuffer::AppendVertices(const FStaticMeshBuildVertex * Vertices,const uint32 NumVerticesToAppend)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346880)

Комментарий исходника

```
Appends the specified vertices to the end of the buffer

@param	Vertices	The vertex data to be appended.  Must not be nullptr.
@param	NumVerticesToAppend		How many vertices should be added
@return	true if append operation is successful
```

<a id="sym-1383774"></a>

## FPositionVertexBuffer::Serialize

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 71 · prototype

```
void FPositionVertexBuffer::Serialize(FArchive & Ar,bool bInNeedsCPUAccess)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346881)

Комментарий исходника

```
Serializer

@param	Ar					Archive to serialize with
@param	bInNeedsCPUAccess	Whether the elements need to be accessed by the CPU
```

<a id="sym-1383775"></a>

## FPositionVertexBuffer::SerializeMetaData

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 73 · prototype

```
void FPositionVertexBuffer::SerializeMetaData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346882)

<a id="sym-1383776"></a>

## FPositionVertexBuffer::SetMetaData

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 75 · prototype

```
void FPositionVertexBuffer::SetMetaData(uint32 InStride,uint32 InNumVertices)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346883)

<a id="sym-1383777"></a>

## FPositionVertexBuffer::ClearMetaData

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 77 · prototype

```
void FPositionVertexBuffer::ClearMetaData()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346884)

<a id="sym-1383778"></a>

## FPositionVertexBuffer::operator =

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 82 · prototype

```
void FPositionVertexBuffer::operator =(const FPositionVertexBuffer & Other)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346886)

Комментарий исходника

```
Specialized assignment operator, only used when importing LOD's.
```

<a id="sym-1383779"></a>

## FPositionVertexBuffer::VertexPosition

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 85 · function

```
FVector3f & FPositionVertexBuffer::VertexPosition(uint32 VertexIndex)
```

Границы Ctags · строки 85–89

```
87 Вызывает checkSlow(VertexIndex < GetNumVertices())
88 Возвращает ((FPositionVertex*)(Data + VertexIndex * Stride))->Position
```

<a id="sym-1383780"></a>

## FPositionVertexBuffer::VertexPosition

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 90 · function

```
const FVector3f & FPositionVertexBuffer::VertexPosition(uint32 VertexIndex) const
```

Границы Ctags · строки 90–94

```
92 Вызывает checkSlow(VertexIndex < GetNumVertices())
93 Возвращает ((FPositionVertex*)(Data + VertexIndex * Stride))->Position
```

<a id="sym-1383781"></a>

## FPositionVertexBuffer::GetStride

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 96 · function

```
uint32 FPositionVertexBuffer::GetStride() const
```

AST · строки 96–99

```
98 Возвращает Stride
```

<a id="sym-1383782"></a>

## FPositionVertexBuffer::GetNumVertices

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 100 · function

```
uint32 FPositionVertexBuffer::GetNumVertices() const
```

AST · строки 100–103

```
102 Возвращает NumVertices
```

<a id="sym-1383783"></a>

## FPositionVertexBuffer::GetAllowCPUAccess

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 104 · prototype

```
bool FPositionVertexBuffer::GetAllowCPUAccess() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346885)

<a id="sym-1383784"></a>

## FPositionVertexBuffer::GetAllocatedSize

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 106 · function

```
SIZE_T FPositionVertexBuffer::GetAllocatedSize() const
```

AST · строки 106–106

```
106 Возвращает (Data != nullptr) ? Stride * NumVertices : 0
```

<a id="sym-1383785"></a>

## FPositionVertexBuffer::CreateRHIBuffer

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 109 · prototype

```
FBufferRHIRef FPositionVertexBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346887)

Комментарий исходника

```
Create an RHI vertex buffer with CPU data. CPU data may be discarded after creation (see TResourceArray::Discard)
```

<a id="sym-1383786"></a>

## FPositionVertexBuffer::InitRHIForStreaming

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 112 · prototype

```
void FPositionVertexBuffer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346888)

Комментарий исходника

```
Similar to Init/ReleaseRHI but only update existing SRV so references to the SRV stays valid
```

<a id="sym-1383787"></a>

## FPositionVertexBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 113 · prototype

```
void FPositionVertexBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346889)

<a id="sym-1383788"></a>

## FPositionVertexBuffer::InitRHI

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 116 · prototype

```
void FPositionVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346890)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1383789"></a>

## FPositionVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 117 · prototype

```
void FPositionVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346891)

<a id="sym-1383790"></a>

## FPositionVertexBuffer::GetFriendlyName

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 118 · function

```
FString FPositionVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "PositionOnly Static-mesh vertices". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает TEXT("PositionOnly Static-mesh vertices")
```

<a id="sym-1383791"></a>

## FPositionVertexBuffer::BindPositionVertexBuffer

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 120 · prototype

```
void FPositionVertexBuffer::BindPositionVertexBuffer(const class FVertexFactory * VertexFactory,struct FStaticMeshDataType & Data) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346893)

<a id="sym-1383792"></a>

## FPositionVertexBuffer::GetVertexData

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 122 · function

```
void * FPositionVertexBuffer::GetVertexData()
```

AST · строки 122–122

```
122 Возвращает Data
```

<a id="sym-1383793"></a>

## FPositionVertexBuffer::GetVertexData

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 123 · function

```
const void * FPositionVertexBuffer::GetVertexData() const
```

AST · строки 123–123

```
123 Возвращает Data
```

<a id="sym-1383794"></a>

## FPositionVertexBuffer::GetSRV

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 125 · function

```
FRHIShaderResourceView * FPositionVertexBuffer::GetSRV() const
```

AST · строки 125–125

```
125 Возвращает PositionComponentSRV
```

<a id="sym-1383795"></a>

## FPositionVertexBuffer::AllocateData

Source/Runtime/Engine/Public/Rendering/PositionVertexBuffer.h, строка 146 · prototype

```
void FPositionVertexBuffer::AllocateData(bool bInNeedsCPUAccess=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346892)

Комментарий исходника

```
Allocates the vertex data storage type.
```

<a id="sym-1383796"></a>

## FRayTracingGeometryManager::FRayTracingGeometryManager

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 22 · prototype

```
FRayTracingGeometryManager::FRayTracingGeometryManager()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348111)

<a id="sym-1383797"></a>

## FRayTracingGeometryManager::~FRayTracingGeometryManager

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 23 · prototype

```
FRayTracingGeometryManager::~FRayTracingGeometryManager()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348113)

<a id="sym-1383798"></a>

## FRayTracingGeometryManager::RequestBuildAccelerationStructure

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 25 · prototype

```
RayTracing::FBuildRequestHandle FRayTracingGeometryManager::RequestBuildAccelerationStructure(FRayTracingGeometry * InGeometry,ERTAccelerationStructureBuildPriority InPriority,EAccelerationStructureBuildMode InBuildMode)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348124)

<a id="sym-1383799"></a>

## FRayTracingGeometryManager::RemoveBuildRequest

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 27 · prototype

```
void FRayTracingGeometryManager::RemoveBuildRequest(RayTracing::FBuildRequestHandle RequestHandle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348125)

<a id="sym-1383800"></a>

## FRayTracingGeometryManager::BoostPriority

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 28 · prototype

```
void FRayTracingGeometryManager::BoostPriority(RayTracing::FBuildRequestHandle RequestHandle,float InBoostValue)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348153)

<a id="sym-1383801"></a>

## FRayTracingGeometryManager::ForceBuildIfPending

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 29 · prototype

```
void FRayTracingGeometryManager::ForceBuildIfPending(FRHIComputeCommandList & InCmdList,const TArrayView<const FRayTracingGeometry * > InGeometries)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348154)

<a id="sym-1383802"></a>

## FRayTracingGeometryManager::ProcessBuildRequests

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 30 · prototype

```
void FRayTracingGeometryManager::ProcessBuildRequests(FRHIComputeCommandList & InCmdList,bool bInBuildAll=false)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348155)

<a id="sym-1383803"></a>

## FRayTracingGeometryManager::RegisterRayTracingGeometry

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 32 · prototype

```
RayTracing::FGeometryHandle FRayTracingGeometryManager::RegisterRayTracingGeometry(FRayTracingGeometry * InGeometry)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348130)

<a id="sym-1383804"></a>

## FRayTracingGeometryManager::ReleaseRayTracingGeometryHandle

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 33 · prototype

```
void FRayTracingGeometryManager::ReleaseRayTracingGeometryHandle(RayTracing::FGeometryHandle Handle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348131)

<a id="sym-1383805"></a>

## FRayTracingGeometryManager::RegisterRayTracingGeometryGroup

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 35 · prototype

```
RayTracing::FGeometryGroupHandle FRayTracingGeometryManager::RegisterRayTracingGeometryGroup(uint32 NumLODs,uint32 CurrentFirstLODIdx=0)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348127)

<a id="sym-1383806"></a>

## FRayTracingGeometryManager::ReleaseRayTracingGeometryGroup

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 36 · prototype

```
void FRayTracingGeometryManager::ReleaseRayTracingGeometryGroup(RayTracing::FGeometryGroupHandle Handle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348128)

<a id="sym-1383807"></a>

## FRayTracingGeometryManager::RefreshRegisteredGeometry

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 38 · prototype

```
void FRayTracingGeometryManager::RefreshRegisteredGeometry(RayTracing::FGeometryHandle Handle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348135)

<a id="sym-1383808"></a>

## FRayTracingGeometryManager::SetRayTracingGeometryStreamingData

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 40 · prototype

```
void FRayTracingGeometryManager::SetRayTracingGeometryStreamingData(const FRayTracingGeometry * Geometry,FRayTracingStreamableAsset & StreamableAsset)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348132)

<a id="sym-1383809"></a>

## FRayTracingGeometryManager::SetRayTracingGeometryGroupCurrentFirstLODIndex

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 41 · prototype

```
void FRayTracingGeometryManager::SetRayTracingGeometryGroupCurrentFirstLODIndex(FRHICommandListBase & RHICmdList,RayTracing::FGeometryGroupHandle Handle,uint8 CurrentFirstLODIdx)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348133)

<a id="sym-1383810"></a>

## FRayTracingGeometryManager::PreRender

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 43 · prototype

```
void FRayTracingGeometryManager::PreRender()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348136)

<a id="sym-1383811"></a>

## FRayTracingGeometryManager::Update

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 44 · prototype

```
void FRayTracingGeometryManager::Update(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348137)

<a id="sym-1383812"></a>

## FRayTracingGeometryManager::Tick

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 45 · prototype

```
void FRayTracingGeometryManager::Tick(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348138)

<a id="sym-1383813"></a>

## FRayTracingGeometryManager::RegisterProxyWithCachedRayTracingState

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 47 · prototype

```
void FRayTracingGeometryManager::RegisterProxyWithCachedRayTracingState(FPrimitiveSceneProxy * Proxy,RayTracing::FGeometryGroupHandle InRayTracingGeometryGroupHandle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348158)

<a id="sym-1383814"></a>

## FRayTracingGeometryManager::UnregisterProxyWithCachedRayTracingState

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 48 · prototype

```
void FRayTracingGeometryManager::UnregisterProxyWithCachedRayTracingState(FPrimitiveSceneProxy * Proxy,RayTracing::FGeometryGroupHandle InRayTracingGeometryGroupHandle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348159)

<a id="sym-1383815"></a>

## FRayTracingGeometryManager::RequestUpdateCachedRenderState

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 50 · prototype

```
void FRayTracingGeometryManager::RequestUpdateCachedRenderState(RayTracing::FGeometryGroupHandle InRayTracingGeometryGroupHandle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348160)

<a id="sym-1383816"></a>

## FRayTracingGeometryManager::AddReferencedGeometry

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 52 · prototype

```
void FRayTracingGeometryManager::AddReferencedGeometry(const FRayTracingGeometry * Geometry)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348161)

<a id="sym-1383817"></a>

## FRayTracingGeometryManager::AddReferencedGeometries

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 53 · prototype

```
void FRayTracingGeometryManager::AddReferencedGeometries(const TSet<RayTracing::FGeometryHandle> & Geometries)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348162)

<a id="sym-1383818"></a>

## FRayTracingGeometryManager::AddReferencedGeometryGroups

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 54 · prototype

```
void FRayTracingGeometryManager::AddReferencedGeometryGroups(const TSet<RayTracing::FGeometryGroupHandle> & GeometryGroups)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348163)

<a id="sym-1383819"></a>

## FRayTracingGeometryManager::AddReferencedGeometryGroupsForDynamicUpdate

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 55 · prototype

```
void FRayTracingGeometryManager::AddReferencedGeometryGroupsForDynamicUpdate(const TSet<RayTracing::FGeometryGroupHandle> & GeometryGroups)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348164)

<a id="sym-1383820"></a>

## FRayTracingGeometryManager::IsGeometryReferenced

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 58 · prototype

```
bool FRayTracingGeometryManager::IsGeometryReferenced(const FRayTracingGeometry * Geometry) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348168)

<a id="sym-1383821"></a>

## FRayTracingGeometryManager::IsGeometryGroupReferenced

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 59 · prototype

```
bool FRayTracingGeometryManager::IsGeometryGroupReferenced(RayTracing::FGeometryGroupHandle GeometryGroup) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348169)

<a id="sym-1383822"></a>

## FRayTracingGeometryManager::IsGeometryVisible

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 62 · prototype

```
bool FRayTracingGeometryManager::IsGeometryVisible(RayTracing::FGeometryHandle GeometryHandle) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348165)

<a id="sym-1383823"></a>

## FRayTracingGeometryManager::AddVisibleGeometry

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 63 · prototype

```
void FRayTracingGeometryManager::AddVisibleGeometry(RayTracing::FGeometryHandle GeometryHandle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348166)

<a id="sym-1383824"></a>

## FRayTracingGeometryManager::ResetVisibleGeometries

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 64 · prototype

```
void FRayTracingGeometryManager::ResetVisibleGeometries()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348167)

<a id="sym-1383825"></a>

## FRayTracingGeometryManager::SetupBuildParams

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 79 · prototype

```
void FRayTracingGeometryManager::SetupBuildParams(const FBuildRequest & InBuildRequest,TArray<FRayTracingGeometryBuildParams> & InBuildParams,TArray<FRayTracingGeometry * > & InReleaseBuffers)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348157)

<a id="sym-1383826"></a>

## FRayTracingGeometryManager::ReleaseRayTracingGeometryGroupReference

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 81 · prototype

```
void FRayTracingGeometryManager::ReleaseRayTracingGeometryGroupReference(RayTracing::FGeometryGroupHandle Handle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348129)

<a id="sym-1383827"></a>

## FRayTracingGeometryManager::RequestRayTracingGeometryStreamIn

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 83 · prototype

```
bool FRayTracingGeometryManager::RequestRayTracingGeometryStreamIn(FRHICommandList & RHICmdList,RayTracing::FGeometryHandle GeometryHandle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348147)

<a id="sym-1383828"></a>

## FRayTracingGeometryManager::ProcessCompletedStreamingRequests

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 84 · prototype

```
void FRayTracingGeometryManager::ProcessCompletedStreamingRequests(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348148)

<a id="sym-1383829"></a>

## FRayTracingGeometryManager::UpdateReferenceBasedResidencyState

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 86 · prototype

```
void FRayTracingGeometryManager::UpdateReferenceBasedResidencyState()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348140)

<a id="sym-1383830"></a>

## FRayTracingGeometryManager::ProcessReferenceBasedResidency

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 87 · prototype

```
void FRayTracingGeometryManager::ProcessReferenceBasedResidency(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348141)

<a id="sym-1383831"></a>

## FRayTracingGeometryManager::FStreamingRequest::IsValid

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 144 · function

```
bool FRayTracingGeometryManager::FStreamingRequest::IsValid() const
```

AST · строки 144–144

```
144 Возвращает !GeometryHandle.IsNull() || bCancelled
```

<a id="sym-1383832"></a>

## FRayTracingGeometryManager::FStreamingRequest::Cancel

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 146 · function

```
void FRayTracingGeometryManager::FStreamingRequest::Cancel()
```

AST · строки 146–155

```
148 Записывает в GeometryHandle значение {}
149 Записывает в bCancelled значение true
151 Если (Request.IsPending())
153   Вызывает Request.Cancel()
```

<a id="sym-1383833"></a>

## FRayTracingGeometryManager::FStreamingRequest::Reset

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 157 · function

```
void FRayTracingGeometryManager::FStreamingRequest::Reset()
```

AST · строки 157–165

```
159 Записывает в GeometryHandle значение {}
160 Записывает в bCancelled значение false
162 Вызывает checkf(!Request.IsPending(), TEXT("Can't cancel ray tracing geometry streaming request that is still in-flight."))
163 Вызывает Request.Reset()
164 Записывает в RequestBuffer значение {}
```

<a id="sym-1383834"></a>

## FRayTracingGeometryManager::DoesRayTracingGeometryRequireStreaming

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 168 · prototype

```
void FRayTracingGeometryManager::DoesRayTracingGeometryRequireStreaming(const FRegisteredGeometry & RegisteredGeometry,bool & bOutStreamBVH,bool & bOutStreamBuffers)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348146)

<a id="sym-1383835"></a>

## FRayTracingGeometryManager::CancelStreamingRequest

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 170 · prototype

```
void FRayTracingGeometryManager::CancelStreamingRequest(FRegisteredGeometry & RegisteredGeometry)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348149)

<a id="sym-1383836"></a>

## FRayTracingGeometryManager::StreamOutGeometry

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 174 · prototype

```
void FRayTracingGeometryManager::StreamOutGeometry(FRHIResourceReplaceBatcher & Batcher,FRegisteredGeometry & RegisteredGeometry)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348150)

Комментарий исходника

```
Helper function to stream out geometry
Must call this instead of FRayTracingGeometry::ReleaseRHIForStreaming() directly
```

<a id="sym-1383837"></a>

## FRayTracingGeometryManager::MakeGeometryResident

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 178 · prototype

```
void FRayTracingGeometryManager::MakeGeometryResident(FRHICommandList & RHICmdList,FRegisteredGeometry & RegisteredGeometry)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348151)

Комментарий исходника

```
Helper function to make geometry resident + necessary management
Must call this instead of FRayTracingGeometry::MakeResident() directly
```

<a id="sym-1383838"></a>

## FRayTracingGeometryManager::EvictGeometry

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 182 · prototype

```
void FRayTracingGeometryManager::EvictGeometry(FRHICommandListBase & RHICmdList,FRegisteredGeometry & RegisteredGeometry)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348152)

Комментарий исходника

```
Helper function to evict geometry + necessary streaming management
Must call this instead of FRayTracingGeometry::Evict() directly
```

<a id="sym-1383839"></a>

## FRayTracingGeometryManager::MakeResidentAllGeometries

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 184 · prototype

```
void FRayTracingGeometryManager::MakeResidentAllGeometries(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348142)

<a id="sym-1383840"></a>

## FRayTracingGeometryManager::EvictAllGeometries

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 185 · prototype

```
void FRayTracingGeometryManager::EvictAllGeometries(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348143)

<a id="sym-1383841"></a>

## FRayTracingGeometryManager::RefreshAlwaysResidentRayTracingGeometries

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 187 · prototype

```
void FRayTracingGeometryManager::RefreshAlwaysResidentRayTracingGeometries(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348144)

<a id="sym-1383842"></a>

## FRayTracingGeometryManager::CheckIntegrity

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 190 · prototype

```
void FRayTracingGeometryManager::CheckIntegrity() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348145)

<a id="sym-1383843"></a>

## FRayTracingGeometryManager::DumpRayTracingGeometries

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 194 · prototype

```
bool FRayTracingGeometryManager::DumpRayTracingGeometries(TArrayView<RayTracing::FGeometryHandle> Geometries,const FString & Filename) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348170)

<a id="sym-1383844"></a>

## FRayTracingGeometryManager::DumpUnreferencedAlwaysResidentRayTracingGeometries

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 195 · prototype

```
void FRayTracingGeometryManager::DumpUnreferencedAlwaysResidentRayTracingGeometries() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348172)

<a id="sym-1383845"></a>

## FRayTracingGeometryManager::GetBuildRequest

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 198 · prototype

```
FBuildRequest & FRayTracingGeometryManager::GetBuildRequest(RayTracing::FBuildRequestHandle Handle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348114)

<a id="sym-1383846"></a>

## FRayTracingGeometryManager::IsHandleValid

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 200 · prototype

```
bool FRayTracingGeometryManager::IsHandleValid(RayTracing::FGeometryHandle Handle) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348115)

<a id="sym-1383847"></a>

## FRayTracingGeometryManager::IsHandleValid

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 201 · prototype

```
bool FRayTracingGeometryManager::IsHandleValid(RayTracing::FGeometryGroupHandle Handle) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348116)

<a id="sym-1383848"></a>

## FRayTracingGeometryManager::GetRegisteredGeometryIndex

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 203 · prototype

```
uint32 FRayTracingGeometryManager::GetRegisteredGeometryIndex(RayTracing::FGeometryHandle Handle) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348117)

<a id="sym-1383849"></a>

## FRayTracingGeometryManager::GetRegisteredGroupIndex

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 204 · prototype

```
uint32 FRayTracingGeometryManager::GetRegisteredGroupIndex(RayTracing::FGeometryGroupHandle Handle) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348118)

<a id="sym-1383850"></a>

## FRayTracingGeometryManager::GetRegisteredGeometry

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 206 · prototype

```
FRegisteredGeometry & FRayTracingGeometryManager::GetRegisteredGeometry(RayTracing::FGeometryHandle Handle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348119)

<a id="sym-1383851"></a>

## FRayTracingGeometryManager::GetRegisteredGeometry

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 207 · prototype

```
const FRegisteredGeometry & FRayTracingGeometryManager::GetRegisteredGeometry(RayTracing::FGeometryHandle Handle) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1985](symbols-1349.md#sym-1348161) · [строка 2007](symbols-1349.md#sym-1348162)

<a id="sym-1383852"></a>

## FRayTracingGeometryManager::GetRegisteredGroup

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 208 · prototype

```
FRayTracingGeometryGroup & FRayTracingGeometryManager::GetRegisteredGroup(RayTracing::FGeometryGroupHandle Handle)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348121)

<a id="sym-1383853"></a>

## FRayTracingGeometryManager::GetRegisteredGroup

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 209 · prototype

```
const FRayTracingGeometryGroup & FRayTracingGeometryManager::GetRegisteredGroup(RayTracing::FGeometryGroupHandle Handle) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2029](symbols-1349.md#sym-1348163) · [строка 2051](symbols-1349.md#sym-1348164)

<a id="sym-1383854"></a>

## FRayTracingGeometryManager::IsAlwaysResidentGeometry

Source/Runtime/Engine/Public/Rendering/RayTracingGeometryManager.h, строка 211 · prototype

```
bool FRayTracingGeometryManager::IsAlwaysResidentGeometry(const FRayTracingGeometry * InGeometry,const FRayTracingGeometryGroup & Group)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348126)

<a id="sym-1383855"></a>

## FRayTracingStreamableAsset::GetRequestSize

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 17 · prototype

```
uint32 FRayTracingStreamableAsset::GetRequestSize() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383856"></a>

## FRayTracingStreamableAsset::GetRequestSizeBVH

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 18 · prototype

```
uint32 FRayTracingStreamableAsset::GetRequestSizeBVH() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383857"></a>

## FRayTracingStreamableAsset::GetRequestSizeBuffers

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 19 · prototype

```
uint32 FRayTracingStreamableAsset::GetRequestSizeBuffers() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383858"></a>

## FRayTracingStreamableAsset::AreBuffersStreamedIn

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 21 · prototype

```
bool FRayTracingStreamableAsset::AreBuffersStreamedIn() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383859"></a>

## FRayTracingStreamableAsset::IsBVHStreamedIn

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 22 · prototype

```
bool FRayTracingStreamableAsset::IsBVHStreamedIn() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383860"></a>

## FRayTracingStreamableAsset::IssueRequest

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 24 · prototype

```
void FRayTracingStreamableAsset::IssueRequest(FBulkDataBatchRequest & Request,FIoBuffer & RequestBuffer,EAsyncIOPriorityAndFlags Priority,bool bBuffersOnly=false)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383861"></a>

## FRayTracingStreamableAsset::InitWithStreamedData

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 25 · prototype

```
void FRayTracingStreamableAsset::InitWithStreamedData(FRHICommandListBase & RHICmdList,FMemoryView StreamedData,bool bBuffersOnly=false)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383862"></a>

## FRayTracingStreamableAsset::ReleaseForStreaming

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 26 · prototype

```
void FRayTracingStreamableAsset::ReleaseForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383863"></a>

## FRayTracingStreamableAsset::ReleaseBVHForStreaming

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 27 · prototype

```
void FRayTracingStreamableAsset::ReleaseBVHForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383864"></a>

## FRayTracingStreamableAsset::ReleaseBuffersForStreaming

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 28 · prototype

```
void FRayTracingStreamableAsset::ReleaseBuffersForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383865"></a>

## FRayTracingStreamableAsset::IssueRequest

Source/Runtime/Engine/Public/Rendering/RayTracingStreamableAsset.h, строка 31 · prototype

```
void FRayTracingStreamableAsset::IssueRequest(FBulkDataBatchRequest & Request,FIoBuffer & RequestBuffer,bool bBuffersOnly=false)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383866"></a>

## RenderingSpatialHash::TLocation::TLocation

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 22 · function

```
RenderingSpatialHash::TLocation::TLocation()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1383867"></a>

## RenderingSpatialHash::TLocation::TLocation

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 25 · function

```
RenderingSpatialHash::TLocation::TLocation(const TLocation<ScalarBType> & InLoc)
```

AST · строки 25–29

```
26 Инициализирует — : Coord(UE::Math::TIntVector3<ScalarType>(InLoc.Coord)) , Level(InLoc.Level)
28 Пустое тело функции.
```

<a id="sym-1383868"></a>

## RenderingSpatialHash::TLocation::TLocation

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 32 · function

```
RenderingSpatialHash::TLocation::TLocation(const UE::Math::TIntVector3<ScalarBType> & InCoord,int32 InLevel)
```

AST · строки 32–36

```
33 Инициализирует — : Coord(UE::Math::TIntVector3<ScalarType>(InCoord)) , Level(InLevel)
35 Пустое тело функции.
```

<a id="sym-1383869"></a>

## RenderingSpatialHash::GetTypeHash

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 38 · function

```
uint32 RenderingSpatialHash::GetTypeHash(const TLocation & CellLocation)
```

AST · строки 38–43

```
40 Операция — using UScalarType = std::make_unsigned_t<ScalarType>;
42 Возвращает uint32((UScalarType)CellLocation.Coord.X * 1150168907 + (UScalarType)CellLocation.Coord.Y * 1235029793 + (UScalarType)CellLocation.Coord.Z * 1282581571 + (UScalarType)CellLocation.Level * 1264559321)
```

<a id="sym-1383870"></a>

## RenderingSpatialHash::TLocation::operator ==

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 45 · function

```
bool RenderingSpatialHash::TLocation::operator ==(const TLocation & Other) const
```

AST · строки 45–48

```
47 Возвращает Level == Other.Level && Coord == Other.Coord
```

<a id="sym-1383871"></a>

## RenderingSpatialHash::TLocation::operator !=

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 50 · function

```
bool RenderingSpatialHash::TLocation::operator !=(const TLocation & Other) const
```

AST · строки 50–53

```
52 Возвращает Level != Other.Level || Coord != Other.Coord
```

<a id="sym-1383872"></a>

## RenderingSpatialHash::TLocation::operator +

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 55 · function

```
TLocation RenderingSpatialHash::TLocation::operator +(const TLocation & RHS) const
```

AST · строки 55–62

```
57 Вызывает checkSlow(Level == RHS.Level)
58 Объявляет — TLocation Result;
59 Записывает в Result.Coord значение Coord + RHS.Coord
60 Записывает в Result.Level значение Level
61 Возвращает Result
```

<a id="sym-1383873"></a>

## RenderingSpatialHash::TLocation::operator -

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 65 · function

```
TLocation RenderingSpatialHash::TLocation::operator -(const TLocation & RHS) const
```

AST · строки 65–72

```
67 Вызывает checkSlow(Level == RHS.Level)
68 Объявляет — TLocation Result;
69 Записывает в Result.Coord значение Coord - RHS.Coord
70 Записывает в Result.Level значение Level
71 Возвращает Result
```

<a id="sym-1383874"></a>

## RenderingSpatialHash::operator <<

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 74 · function

```
FArchive & RenderingSpatialHash::operator <<(FArchive & Ar,TLocation & Item)
```

Границы Ctags · строки 74–79

```
76 Операция — Ar << Item.Coord
77 Операция — Ar << Item.Level
78 Возвращает Ar
```

<a id="sym-1383875"></a>

## RenderingSpatialHash::CalcLevel

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 86 · function

```
int32 RenderingSpatialHash::CalcLevel(double Size)
```

AST · строки 86–90

```
89 Возвращает int32(FMath::FloorLog2(uint32(Size)))
```

<a id="sym-1383876"></a>

## RenderingSpatialHash::CalcLevel

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 92 · function

```
int32 RenderingSpatialHash::CalcLevel(float Size)
```

AST · строки 92–96

```
95 Возвращает int32(FMath::FloorLog2(uint32(Size)))
```

<a id="sym-1383877"></a>

## RenderingSpatialHash::CalcLevelFromRadius

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 98 · function

```
int32 RenderingSpatialHash::CalcLevelFromRadius(double Radius)
```

Возвращает результат CalcLevel с аргументами Radius * 2.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает CalcLevel(Radius * 2.0)
```

<a id="sym-1383878"></a>

## RenderingSpatialHash::GetCellSize

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 103 · function

```
double RenderingSpatialHash::GetCellSize(int32 Level)
```

AST · строки 103–107

```
105 Вызывает checkSlow(Level >= 0)
106 Возвращает double(1ull << uint32(Level + 1))
```

<a id="sym-1383879"></a>

## RenderingSpatialHash::GetRecCellSize

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 109 · function

```
double RenderingSpatialHash::GetRecCellSize(int32 Level)
```

AST · строки 109–112

```
111 Возвращает 1.0 / GetCellSize(Level)
```

<a id="sym-1383880"></a>

## RenderingSpatialHash::ToCellLoc

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 114 · function

```
FLocation64 RenderingSpatialHash::ToCellLoc(int32 Level,const FVector & WorldPos)
```

AST · строки 114–122

```
116 Объявляет — FLocation64 Result;
117 Объявляет — double RecLevelCellSize = GetRecCellSize(Level);
118 Записывает в Result.Level значение Level
119 Объявляет — FVector LevelGridPos = WorldPos * RecLevelCellSize;
120 Записывает в Result.Coord значение FLocation64::FIntVector3(FMath::FloorToInt(LevelGridPos.X), FMath::FloorToInt(LevelGridPos.Y), FMath::FloorToInt(LevelGridPos.Z))
121 Возвращает Result
```

<a id="sym-1383881"></a>

## RenderingSpatialHash::CalcLevelAndLocation

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 124 · function

```
FLocation64 RenderingSpatialHash::CalcLevelAndLocation(const FBoxSphereBounds & BoxSphereBounds)
```

AST · строки 124–129

```
127 Объявляет — int32 Level = CalcLevelFromRadius(BoxSphereBounds.SphereRadius);
128 Возвращает ToCellLoc(Level, BoxSphereBounds.Origin)
```

<a id="sym-1383882"></a>

## RenderingSpatialHash::CalcLevelAndLocation

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 131 · function

```
FLocation64 RenderingSpatialHash::CalcLevelAndLocation(const FVector4d & Sphere)
```

AST · строки 131–136

```
134 Объявляет — int32 Level = CalcLevelFromRadius(Sphere.W);
135 Возвращает ToCellLoc(Level, FVector(Sphere))
```

<a id="sym-1383883"></a>

## RenderingSpatialHash::CalcLevelAndLocationClamped

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 138 · function

```
FLocation64 RenderingSpatialHash::CalcLevelAndLocationClamped(const FVector3d & Center,double Radius,int32 FirstLevel)
```

AST · строки 138–144

```
141 Объявляет — int32 Level = CalcLevelFromRadius(Radius);
142 Записывает в Level значение FMath::Max(Level, FirstLevel)
143 Возвращает ToCellLoc(Level, Center)
```

<a id="sym-1383884"></a>

## RenderingSpatialHash::CalcWorldPosition

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 146 · function

```
FVector3d RenderingSpatialHash::CalcWorldPosition(const FLocation64 & Loc)
```

AST · строки 146–149

```
148 Возвращает FVector3d(Loc.Coord) * GetCellSize(Loc.Level)
```

<a id="sym-1383885"></a>

## RenderingSpatialHash::CalcWorldCellCenter

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 151 · function

```
FVector3d RenderingSpatialHash::CalcWorldCellCenter(const FLocation64 & Loc)
```

AST · строки 151–156

```
153 Объявляет — double LevelCellSize = GetCellSize(Loc.Level);
154 Объявляет — FVector Center = FVector3d(Loc.Coord) * LevelCellSize + LevelCellSize * 0.5;
155 Возвращает Center
```

<a id="sym-1383886"></a>

## RenderingSpatialHash::ToLevel

Source/Runtime/Engine/Public/Rendering/RenderingSpatialHash.h, строка 158 · function

```
FLocation64 RenderingSpatialHash::ToLevel(const FLocation64 & Loc,int32 Level)
```

AST · строки 158–172

```
160 Объявляет — int32 LevelDelta = Level - Loc.Level;
161 Объявляет — FLocation64 ResLoc = Loc;
162 Записывает в ResLoc.Level значение Level
163 Если (LevelDelta > 0)
165   Записывает в ResLoc.Coord значение ResLoc.Coord >> LevelDelta
167 Иначе
167   Если (LevelDelta < 0)
169     Записывает в ResLoc.Coord значение ResLoc.Coord << -LevelDelta
171 Возвращает ResLoc
```

<a id="sym-1383887"></a>

## FSkeletalMeshAttributeVertexBuffer::Init

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 16 · prototype

```
void FSkeletalMeshAttributeVertexBuffer::Init(const EPixelFormat InPixelFormat,const int32 InNumVertices,const int32 InComponentCount,TConstArrayView<float> InValues)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348182)

<a id="sym-1383888"></a>

## FSkeletalMeshAttributeVertexBuffer::GetSRV

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 23 · function

```
FRHIShaderResourceView * FSkeletalMeshAttributeVertexBuffer::GetSRV() const
```

AST · строки 23–26

```
25 Возвращает ValueBuffer.VertexBufferSRV
```

<a id="sym-1383889"></a>

## FSkeletalMeshAttributeVertexBuffer::GetResourceSize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 28 · prototype

```
int32 FSkeletalMeshAttributeVertexBuffer::GetResourceSize() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348193)

<a id="sym-1383890"></a>

## FSkeletalMeshAttributeVertexBuffer::CleanUp

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 29 · prototype

```
void FSkeletalMeshAttributeVertexBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348192)

<a id="sym-1383891"></a>

## FSkeletalMeshAttributeVertexBuffer::InitRHI

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 31 · prototype

```
void FSkeletalMeshAttributeVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348194)

<a id="sym-1383892"></a>

## FSkeletalMeshAttributeVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 32 · prototype

```
void FSkeletalMeshAttributeVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348195)

<a id="sym-1383893"></a>

## FSkeletalMeshAttributeVertexBuffer::GetFriendlyName

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 33 · function

```
FString FSkeletalMeshAttributeVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "SkeletalMeshAttributeVertexBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("SkeletalMeshAttributeVertexBuffer")
```

<a id="sym-1383894"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 35 · function

```
FArchive & operator <<(FArchive & Ar,FSkeletalMeshAttributeVertexBuffer & Data)
```

Границы Ctags · строки 35–39

```
37 Вызывает Data.Serialize(Ar)
38 Возвращает Ar
```

<a id="sym-1383895"></a>

## FSkeletalMeshAttributeVertexBuffer::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 41 · prototype

```
void FSkeletalMeshAttributeVertexBuffer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348196)

<a id="sym-1383896"></a>

## FSkeletalMeshAttributeVertexBuffer::GetCPUData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 49 · function

```
FCPUData FSkeletalMeshAttributeVertexBuffer::GetCPUData() const
```

AST · строки 49–55

```
51 Объявляет — FCPUData Out;
52 Записывает в Out.Data значение ValueData
53 Записывает в Out.PixelFormat значение PixelFormat
54 Возвращает Out
```

<a id="sym-1383897"></a>

## FSkeletalMeshAttributeVertexBuffer::Allocate

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 58 · prototype

```
void FSkeletalMeshAttributeVertexBuffer::Allocate()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348183)

<a id="sym-1383898"></a>

## FSkeletalMeshAttributeVertexBuffer::SetData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshAttributeVertexBuffer.h, строка 59 · prototype

```
void FSkeletalMeshAttributeVertexBuffer::SetData(TConstArrayView<float> InValues)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348191)

<a id="sym-1383899"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshDuplicatedVerticesBuffer.h, строка 21 · function

```
FArchive & operator <<(FArchive & Ar,FIndexLengthPair & V)
```

Границы Ctags · строки 21–26

```
23 Операция — Ar << V.Length << V.Index
25 Возвращает Ar
```

<a id="sym-1383900"></a>

## FDuplicatedVerticesBuffer::FDuplicatedVerticesBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshDuplicatedVerticesBuffer.h, строка 41 · function

```
FDuplicatedVerticesBuffer::FDuplicatedVerticesBuffer()
```

Границы Ctags · строки 41–48

```
48 Пустое тело функции.
```

<a id="sym-1383901"></a>

## FDuplicatedVerticesBuffer::~FDuplicatedVerticesBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshDuplicatedVerticesBuffer.h, строка 51 · prototype

```
FDuplicatedVerticesBuffer::~FDuplicatedVerticesBuffer()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383902"></a>

## FDuplicatedVerticesBuffer::Init

Source/Runtime/Engine/Public/Rendering/SkeletalMeshDuplicatedVerticesBuffer.h, строка 53 · function

```
void FDuplicatedVerticesBuffer::Init(const int32 NumVertices,const TMap<int32,TArray<int32>> & OverlappingVertices)
```

AST · строки 53–100

```
55 Объявляет — int32 NumDups = 0;
56 Цикл — for (auto Iter = OverlappingVertices.CreateConstIterator(); Iter; ++Iter)
58   Объявляет — const TArray<int32>& Array = Iter.Value();
59   Обновляет NumDups операцией += с Array.Num()
62 Вызывает DupVertData.ResizeBuffer(NumDups ? NumDups : 1)
63 Вызывает DupVertIndexData.ResizeBuffer(NumVertices ? NumVertices : 1)
65 Объявляет — uint8* VertData = DupVertData.GetDataPointer();
66 Объявляет — uint32 VertStride = DupVertData.GetStride();
67 Вызывает check(VertStride == sizeof(uint32))
69 Объявляет — uint8* IndexData = DupVertIndexData.GetDataPointer();
70 Объявляет — uint32 IndexStride = DupVertIndexData.GetStride();
71 Вызывает check(IndexStride == sizeof(FIndexLengthPair))
73 Если (NumDups)
75   Объявляет — int32 SubIndex = 0;
76   Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
78     Объявляет — const TArray<int32>* Array = OverlappingVertices.Find(Index);
79     Объявляет — FIndexLengthPair NewEntry;
80     Записывает в NewEntry.Length значение (Array) ? Array->Num() : 0
81     Записывает в NewEntry.Index значение SubIndex
82     Записывает в *((FIndexLengthPair*)(IndexData + Index * IndexStride)) значение NewEntry
83     Если (Array)
85       Перебор — for (const int32 OverlappingVert : *Array)
87         Записывает в *((uint32*)(VertData + SubIndex * VertStride)) значение OverlappingVert
88         Операция — SubIndex++
92   Вызывает check(SubIndex == NumDups)
93   Записывает в bHasOverlappingVertices значение true
95 Иначе
97   Вызывает FMemory::Memzero(IndexData, NumVertices * sizeof(FIndexLengthPair))
98   Вызывает FMemory::Memzero(VertData, sizeof(uint32))
```

<a id="sym-1383903"></a>

## FDuplicatedVerticesBuffer::ReleaseCPUResources

Source/Runtime/Engine/Public/Rendering/SkeletalMeshDuplicatedVerticesBuffer.h, строка 102 · function

```
void FDuplicatedVerticesBuffer::ReleaseCPUResources()
```

AST · строки 102–106

```
104 Вызывает DupVertData.Discard()
105 Вызывает DupVertIndexData.Discard()
```

<a id="sym-1383904"></a>

## FDuplicatedVerticesBuffer::InitRHI

Source/Runtime/Engine/Public/Rendering/SkeletalMeshDuplicatedVerticesBuffer.h, строка 108 · function

```
void FDuplicatedVerticesBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 108–150

```
110 Объявляет — const static FLazyName DuplicatedVerticesBuffeName(TEXT("FDuplicatedVerticesBuffer"));
112 Объявляет — FResourceArrayInterface* ResourceArray = DupVertData.GetResourceArray();
113 Вызывает check(ResourceArray->GetResourceDataSize() > 0)
115 Объявляет — const FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::CreateVertex(TEXT("DuplicatedVerticesIndexBuffer"), ResourceArray->GetResourceDataSize()) .AddUsage(BUF_Static | BUF_ShaderResource) .SetClassName(DuplicatedVerticesBuffeName) .SetOwnerName(GetOwnerName()) .SetInitActionResourceArray(ResourceArray) .DetermineInitialState();
123 Записывает в DuplicatedVerticesIndexBuffer.VertexBufferRHI значение RHICmdList.CreateBuffer(Desc)
124 Записывает в DuplicatedVerticesIndexBuffer.VertexBufferSRV значение RHICmdList.CreateShaderResourceView( DuplicatedVerticesIndexBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
132 Объявляет — FResourceArrayInterface* ResourceArray = DupVertIndexData.GetResourceArray();
133 Вызывает check(ResourceArray->GetResourceDataSize() > 0)
135 Объявляет — const FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::CreateVertex(TEXT("LengthAndIndexDuplicatedVerticesIndexBuffer"), ResourceArray->GetResourceDataSize()) .AddUsage(BUF_Static | BUF_ShaderResource) .SetClassName(DuplicatedVerticesBuffeName) .SetOwnerName(GetOwnerName()) .SetInitActionResourceArray(ResourceArray) .DetermineInitialState();
143 Записывает в LengthAndIndexDuplicatedVerticesIndexBuffer.VertexBufferRHI значение RHICmdList.CreateBuffer(Desc)
144 Записывает в LengthAndIndexDuplicatedVerticesIndexBuffer.VertexBufferSRV значение RHICmdList.CreateShaderResourceView( LengthAndIndexDuplicatedVerticesIndexBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-1383905"></a>

## FDuplicatedVerticesBuffer::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/SkeletalMeshDuplicatedVerticesBuffer.h, строка 153 · function

```
void FDuplicatedVerticesBuffer::ReleaseRHI()
```

AST · строки 153–157

```
155 Вызывает DuplicatedVerticesIndexBuffer.SafeRelease()
156 Вызывает LengthAndIndexDuplicatedVerticesIndexBuffer.SafeRelease()
```

<a id="sym-1383906"></a>

## FDuplicatedVerticesBuffer::GetFriendlyName

Source/Runtime/Engine/Public/Rendering/SkeletalMeshDuplicatedVerticesBuffer.h, строка 158 · function

```
FString FDuplicatedVerticesBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FDuplicatedVerticesBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает TEXT("FDuplicatedVerticesBuffer")
```

<a id="sym-1383907"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshDuplicatedVerticesBuffer.h, строка 160 · function

```
FArchive & operator <<(FArchive & Ar,FDuplicatedVerticesBuffer & Data)
```

Границы Ctags · строки 160–166

```
162 Операция — Ar << Data.DupVertData
163 Операция — Ar << Data.DupVertIndexData
165 Возвращает Ar
```

<a id="sym-1383908"></a>

## SkeletalMeshHalfEdgeUtility::BuildHalfEdgeBuffers

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 14 · prototype

```
void SkeletalMeshHalfEdgeUtility::BuildHalfEdgeBuffers(const FSkeletalMeshLODRenderData & InLodRenderData,TResourceArray<int32> & OutVertexToEdge,TResourceArray<int32> & OutEdgeToTwinEdge)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348207)

<a id="sym-1383909"></a>

## FSkeletalMeshHalfEdgeBuffer::Init

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 23 · prototype

```
void FSkeletalMeshHalfEdgeBuffer::Init(const FSkeletalMeshLODRenderData & InLodRenderData)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348210)

<a id="sym-1383910"></a>

## FSkeletalMeshHalfEdgeBuffer::CreateRHIBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 31 · prototype

```
FRHIInfo FSkeletalMeshHalfEdgeBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348211)

<a id="sym-1383911"></a>

## FSkeletalMeshHalfEdgeBuffer::InitRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 33 · prototype

```
void FSkeletalMeshHalfEdgeBuffer::InitRHIForStreaming(FRHIInfo RHIInfo,FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348212)

<a id="sym-1383912"></a>

## FSkeletalMeshHalfEdgeBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 34 · prototype

```
void FSkeletalMeshHalfEdgeBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348213)

<a id="sym-1383913"></a>

## FSkeletalMeshHalfEdgeBuffer::InitRHI

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 36 · prototype

```
void FSkeletalMeshHalfEdgeBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348214)

<a id="sym-1383914"></a>

## FSkeletalMeshHalfEdgeBuffer::ReleaseRHI

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 38 · prototype

```
void FSkeletalMeshHalfEdgeBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348215)

<a id="sym-1383915"></a>

## FSkeletalMeshHalfEdgeBuffer::IsCPUDataValid

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 40 · prototype

```
bool FSkeletalMeshHalfEdgeBuffer::IsCPUDataValid() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348216)

<a id="sym-1383916"></a>

## FSkeletalMeshHalfEdgeBuffer::IsReadyForRendering

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 42 · prototype

```
bool FSkeletalMeshHalfEdgeBuffer::IsReadyForRendering() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348217)

<a id="sym-1383917"></a>

## FSkeletalMeshHalfEdgeBuffer::CleanUp

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 44 · prototype

```
void FSkeletalMeshHalfEdgeBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348218)

<a id="sym-1383918"></a>

## FSkeletalMeshHalfEdgeBuffer::GetResourceSize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 46 · prototype

```
int32 FSkeletalMeshHalfEdgeBuffer::GetResourceSize() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348219)

<a id="sym-1383919"></a>

## FSkeletalMeshHalfEdgeBuffer::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 48 · prototype

```
void FSkeletalMeshHalfEdgeBuffer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348220)

<a id="sym-1383920"></a>

## FSkeletalMeshHalfEdgeBuffer::GetVertexToEdgeBufferSRV

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 53 · function

```
FRHIShaderResourceView * FSkeletalMeshHalfEdgeBuffer::GetVertexToEdgeBufferSRV() const
```

AST · строки 53–56

```
55 Возвращает VertexToEdgeBufferSRV
```

<a id="sym-1383921"></a>

## FSkeletalMeshHalfEdgeBuffer::GetEdgeToTwinEdgeBufferSRV

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 58 · function

```
FRHIShaderResourceView * FSkeletalMeshHalfEdgeBuffer::GetEdgeToTwinEdgeBufferSRV() const
```

AST · строки 58–61

```
60 Возвращает EdgeToTwinEdgeBufferSRV
```

<a id="sym-1383922"></a>

## FSkeletalMeshHalfEdgeBuffer::FSkeletalMeshHalfEdgeBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 63 · prototype

```
FSkeletalMeshHalfEdgeBuffer::FSkeletalMeshHalfEdgeBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348208)

<a id="sym-1383923"></a>

## FSkeletalMeshHalfEdgeBuffer::~FSkeletalMeshHalfEdgeBuffer

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 64 · prototype

```
FSkeletalMeshHalfEdgeBuffer::~FSkeletalMeshHalfEdgeBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348209)

<a id="sym-1383924"></a>

## FSkeletalMeshHalfEdgeBuffer::GetMinBufferSize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBuffer.h, строка 67 · prototype

```
uint32 FSkeletalMeshHalfEdgeBuffer::GetMinBufferSize() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348221)

<a id="sym-1383925"></a>

## SkeletalMeshHalfEdgeBufferAccessor::GetHalfEdgeRequirementAssetTagName

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBufferAccessor.h, строка 13 · prototype

```
FName SkeletalMeshHalfEdgeBufferAccessor::GetHalfEdgeRequirementAssetTagName()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348224)

Комментарий исходника

```
Asset implementing this interface should add this tag to the asset tags
if half edge buffer is required
```

<a id="sym-1383926"></a>

## SkeletalMeshHalfEdgeBufferAccessor::IsHalfEdgeRequired

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBufferAccessor.h, строка 14 · prototype

```
bool SkeletalMeshHalfEdgeBufferAccessor::IsHalfEdgeRequired(TSoftObjectPtr<UObject> InAssetSoftPtr)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348225)

<a id="sym-1383927"></a>

## ISkeletalMeshHalfEdgeBufferAccessor::IsSkeletalMeshHalfEdgeBufferRequired

Source/Runtime/Engine/Public/Rendering/SkeletalMeshHalfEdgeBufferAccessor.h, строка 29 · prototype

```
bool ISkeletalMeshHalfEdgeBufferAccessor::IsSkeletalMeshHalfEdgeBufferRequired() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1383928"></a>

## SkeletalMeshImportData::operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 60 · function

```
FArchive & SkeletalMeshImportData::operator <<(FArchive & Ar,FMeshWedge & T)
```

Границы Ctags · строки 60–69

```
62 Операция — Ar << T.iVertex
63 Цикл — for (int32 UVIdx = 0; UVIdx < MAX_TEXCOORDS; ++UVIdx)
65   Операция — Ar << T.UVs[UVIdx]
67 Операция — Ar << T.Color
68 Возвращает Ar
```

<a id="sym-1383929"></a>

## SkeletalMeshImportData::operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 98 · function

```
FArchive & SkeletalMeshImportData::operator <<(FArchive & Ar,FJointPos & F)
```

Границы Ctags · строки 98–102

```
100 Операция — Ar << F.Transform
101 Возвращает Ar
```

<a id="sym-1383930"></a>

## SkeletalMeshImportData::operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 122 · function

```
FArchive & SkeletalMeshImportData::operator <<(FArchive & Ar,FTriangle & F)
```

Границы Ctags · строки 122–155

```
124 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
126 Если (Ar.IsLoading() && Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::SkeletalMeshSourceDataSupport16bitOfMaterialNumber)
128   Объявляет — uint8 TempMatIndex = 0;
129   Операция — Ar << TempMatIndex
130   Записывает в F.MatIndex значение TempMatIndex
132 Иначе
134   Операция — Ar << F.MatIndex
136 Операция — Ar << F.AuxMatIndex
137 Операция — Ar << F.SmoothingGroups
139 Операция — Ar << F.WedgeIndex[0]
140 Операция — Ar << F.WedgeIndex[1]
141 Операция — Ar << F.WedgeIndex[2]
143 Операция — Ar << F.TangentX[0]
144 Операция — Ar << F.TangentX[1]
145 Операция — Ar << F.TangentX[2]
147 Операция — Ar << F.TangentY[0]
148 Операция — Ar << F.TangentY[1]
149 Операция — Ar << F.TangentY[2]
151 Операция — Ar << F.TangentZ[0]
152 Операция — Ar << F.TangentZ[1]
153 Операция — Ar << F.TangentZ[2]
154 Возвращает Ar
```

<a id="sym-1383931"></a>

## SkeletalMeshImportData::operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 163 · function

```
FArchive & SkeletalMeshImportData::operator <<(FArchive & Ar,FVertInfluence & F)
```

Границы Ctags · строки 163–167

```
165 Операция — Ar << F.Weight << F.VertIndex << F.BoneIndex
166 Возвращает Ar
```

<a id="sym-1383932"></a>

## SkeletalMeshImportData::operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 178 · function

```
FArchive & SkeletalMeshImportData::operator <<(FArchive & Ar,FMaterial & F)
```

Границы Ctags · строки 178–182

```
180 Операция — Ar << F.MaterialImportName
181 Возвращает Ar
```

<a id="sym-1383933"></a>

## SkeletalMeshImportData::operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 196 · function

```
FArchive & SkeletalMeshImportData::operator <<(FArchive & Ar,FBone & F)
```

Границы Ctags · строки 196–204

```
198 Операция — Ar << F.Name
199 Операция — Ar << F.Flags
200 Операция — Ar << F.NumChildren
201 Операция — Ar << F.ParentIndex
202 Операция — Ar << F.BonePos
203 Возвращает Ar
```

<a id="sym-1383934"></a>

## SkeletalMeshImportData::operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 215 · function

```
FArchive & SkeletalMeshImportData::operator <<(FArchive & Ar,FRawBoneInfluence & F)
```

Границы Ctags · строки 215–221

```
217 Операция — Ar << F.Weight
218 Операция — Ar << F.VertexIndex
219 Операция — Ar << F.BoneIndex
220 Возвращает Ar
```

<a id="sym-1383935"></a>

## SkeletalMeshImportData::FVertex::FVertex

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 233 · function

```
SkeletalMeshImportData::FVertex::FVertex()
```

AST · строки 233–236

```
235 Вызывает FMemory::Memzero(this, sizeof(FVertex))
```

<a id="sym-1383936"></a>

## SkeletalMeshImportData::FVertex::operator ==

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 238 · function

```
bool SkeletalMeshImportData::FVertex::operator ==(const FVertex & Other) const
```

AST · строки 238–260

```
240 Объявляет — bool Equal = true;
242 Обновляет Equal операцией &= с (VertexIndex == Other.VertexIndex)
243 Обновляет Equal операцией &= с (MatIndex == Other.MatIndex)
244 Обновляет Equal операцией &= с (Color == Other.Color)
245 Обновляет Equal операцией &= с (Reserved == Other.Reserved)
247 Объявляет — bool bUVsEqual = true;
248 Цикл — for (uint32 UVIdx = 0; UVIdx < MAX_TEXCOORDS; ++UVIdx)
250   Если (!UVs[UVIdx].Equals(Other.UVs[UVIdx], UE_SMALL_NUMBER))
252     Записывает в bUVsEqual значение false
253     Выходит из ближайшего цикла или switch — break;
257 Обновляет Equal операцией &= с bUVsEqual
259 Возвращает Equal
```

<a id="sym-1383937"></a>

## SkeletalMeshImportData::GetTypeHash

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 262 · function

```
uint32 SkeletalMeshImportData::GetTypeHash(const FVertex & Vertex)
```

AST · строки 262–265

```
264 Возвращает FCrc::MemCrc_DEPRECATED(&Vertex, sizeof(FVertex))
```

<a id="sym-1383938"></a>

## SkeletalMeshImportData::operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 267 · function

```
FArchive & SkeletalMeshImportData::operator <<(FArchive & Ar,FVertex & F)
```

Границы Ctags · строки 267–280

```
269 Операция — Ar << F.VertexIndex
270 Операция — Ar << F.Color
271 Операция — Ar << F.MatIndex
272 Операция — Ar << F.Reserved
274 Цикл — for (uint32 UVIdx = 0; UVIdx < MAX_TEXCOORDS; ++UVIdx)
276   Операция — Ar << F.UVs[UVIdx]
279 Возвращает Ar
```

<a id="sym-1383939"></a>

## SkeletalMeshImportData::operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 289 · function

```
FArchive & SkeletalMeshImportData::operator <<(FArchive & Ar,FPoint & F)
```

Границы Ctags · строки 289–293

```
291 Операция — Ar << F.Point
292 Возвращает Ar
```

<a id="sym-1383940"></a>

## SkeletalMeshImportData::FVertexAttribute::FVertexAttribute

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 298 · prototype

```
SkeletalMeshImportData::FVertexAttribute::FVertexAttribute()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383941"></a>

## SkeletalMeshImportData::FVertexAttribute::FVertexAttribute

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 299 · function

```
SkeletalMeshImportData::FVertexAttribute::FVertexAttribute(TArray<float> && InAttributeValues,int32 InComponentCount)
```

AST · строки 299–301

```
299 Инициализирует — : AttributeValues(InAttributeValues), ComponentCount(InComponentCount)
301 Пустое тело функции.
```

<a id="sym-1383942"></a>

## SkeletalMeshImportData::FVertexAttribute::FVertexAttribute

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 302 · prototype

```
SkeletalMeshImportData::FVertexAttribute::FVertexAttribute(const FVertexAttribute &)
```

Явное объявление · строки 302–302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383943"></a>

## SkeletalMeshImportData::FVertexAttribute::FVertexAttribute

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 303 · prototype

```
SkeletalMeshImportData::FVertexAttribute::FVertexAttribute(FVertexAttribute &&)
```

Явное объявление · строки 303–303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1383944"></a>

## SkeletalMeshImportData::operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 308 · function

```
FArchive & SkeletalMeshImportData::operator <<(FArchive & Ar,FVertexAttribute & A)
```

Границы Ctags · строки 308–314

```
310 Операция — Ar << A.AttributeValues
311 Операция — Ar << A.ComponentCount
313 Возвращает Ar
```

<a id="sym-1383945"></a>

## FSkeletalMeshImportData::FSkeletalMeshImportData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 358 · function

```
FSkeletalMeshImportData::FSkeletalMeshImportData()
```

AST · строки 358–366

```
359 Инициализирует — : NumTexCoords(0) , MaxMaterialIndex(0) , bHasVertexColors(false) , bHasNormals(false) , bHasTangents(false)
364 Пустое тело функции.
```

<a id="sym-1383946"></a>

## FSkeletalMeshImportData::CopyDataNeedByMorphTargetImport

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 371 · prototype

```
void FSkeletalMeshImportData::CopyDataNeedByMorphTargetImport(FSkeletalMeshImportData & Other) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348227)

Комментарий исходника

```
Copy only unnecessary array data from the structure to build the morph target (this will save a lot of memory)
```

<a id="sym-1383947"></a>

## FSkeletalMeshImportData::KeepAlternateSkinningBuildDataOnly

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 377 · prototype

```
void FSkeletalMeshImportData::KeepAlternateSkinningBuildDataOnly()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348228)

Комментарий исходника

```
Remove all unnecessary array data from the structure (this will save a lot of memory)
We only need Points, Influences and RefBonesBinary arrays
```

<a id="sym-1383948"></a>

## FSkeletalMeshImportData::CopyLODImportData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 387 · prototype

```
void FSkeletalMeshImportData::CopyLODImportData(TArray<FVector3f> & LODPoints,TArray<SkeletalMeshImportData::FMeshWedge> & LODWedges,TArray<SkeletalMeshImportData::FMeshFace> & LODFaces,TArray<SkeletalMeshImportData::FVertInfluence> & LODInfluences,TArray<int32> & LODPointToRawMap) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348230)

Комментарий исходника

```
Copy mesh data for importing a single LOD

@param LODPoints - vertex data.
@param LODWedges - wedge information to static LOD level.
@param LODFaces - triangle/ face data to static LOD level.
@param LODInfluences - weights/ influences to static LOD level.
```

<a id="sym-1383949"></a>

## FSkeletalMeshImportData::FixupBoneName

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 394 · prototype

```
FString FSkeletalMeshImportData::FixupBoneName(FString InBoneName)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348229)

<a id="sym-1383950"></a>

## FSkeletalMeshImportData::Empty

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 399 · function

```
void FSkeletalMeshImportData::Empty()
```

AST · строки 399–409

```
401 Вызывает Materials.Empty()
402 Вызывает Points.Empty()
403 Вызывает Wedges.Empty()
404 Вызывает Faces.Empty()
405 Вызывает RefBonesBinary.Empty()
406 Вызывает Influences.Empty()
407 Вызывает PointToRawMap.Empty()
408 Вызывает MeshInfos.Empty()
```

<a id="sym-1383951"></a>

## FSkeletalMeshImportData::ReplaceSkeletalMeshGeometryImportData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 411 · prototype

```
bool FSkeletalMeshImportData::ReplaceSkeletalMeshGeometryImportData(const USkeletalMesh * SkeletalMesh,FSkeletalMeshImportData * ImportData,int32 LodIndex)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348231)

<a id="sym-1383952"></a>

## FSkeletalMeshImportData::ReplaceSkeletalMeshRigImportData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 412 · prototype

```
bool FSkeletalMeshImportData::ReplaceSkeletalMeshRigImportData(const USkeletalMesh * SkeletalMesh,FSkeletalMeshImportData * ImportData,int32 LodIndex)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348232)

<a id="sym-1383953"></a>

## FSkeletalMeshImportData::ApplyRigToGeo

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 415 · prototype

```
bool FSkeletalMeshImportData::ApplyRigToGeo(FSkeletalMeshImportData & Other)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348233)

Комментарий исходника

```
Fit another rig data on this one
```

<a id="sym-1383954"></a>

## FSkeletalMeshImportData::ComputeSmoothGroupFromNormals

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 420 · prototype

```
void FSkeletalMeshImportData::ComputeSmoothGroupFromNormals()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348265)

Комментарий исходника

```
Use the faces corner normals to create the face smooth groups data
```

<a id="sym-1383955"></a>

## FSkeletalMeshImportData::AddMorphTarget

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 425 · prototype

```
void FSkeletalMeshImportData::AddMorphTarget(FName InMorphTargetName,const FMorphTargetLODModel & InMorphTargetModel,const TArray<uint32> & InVertexMap)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348266)

Комментарий исходника

```
Add morph target data from UMorphTarget in case there was none on the mesh itself.
```

<a id="sym-1383956"></a>

## FSkeletalMeshImportData::AddSkinWeightProfile

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 430 · prototype

```
void FSkeletalMeshImportData::AddSkinWeightProfile(FName InProfileName,const FImportedSkinWeightProfileData & InProfileData,const TArray<int32> & InVertexMap,const TArray<FBoneIndexType> & InBoneIndexMap)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348267)

Комментарий исходника

```
Add alternate skin profile from FImportedSkinWeightProfileData
```

<a id="sym-1383957"></a>

## FSkeletalMeshImportData::GetMeshDescription

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 437 · prototype

```
bool FSkeletalMeshImportData::GetMeshDescription(const USkeletalMesh * InSkeletalMesh,const FSkeletalMeshBuildSettings * InBuildSettings,FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348273)

Комментарий исходника

```
Returns a mesh description from the import data. If logging on failures is required, pass in a pointer 
to the owning skeletal mesh. Otherwise, leave as a \c nullptr.
```

<a id="sym-1383958"></a>

## FSkeletalMeshImportData::CreateFromMeshDescription

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 444 · prototype

```
FSkeletalMeshImportData FSkeletalMeshImportData::CreateFromMeshDescription(const FMeshDescription & InMeshDescription)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348286)

Комментарий исходника

```
@note MeshDescription always contains color, normal and tangent data by default. Therefore, while iterating
over the vertices, we check if at least one normal/tangent vector is not a zero vector and the vertex color is
not pure white, then we set the corresponding bHasNormals/bHasTangent/bHasVertexColors flags to true.
```

<a id="sym-1383959"></a>

## FSkeletalMeshImportData::CopySkinWeightsToMeshDescription

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 447 · prototype

```
void FSkeletalMeshImportData::CopySkinWeightsToMeshDescription(const USkeletalMesh * InSkeletalMesh,const FName InSkinWeightName,const FSkeletalMeshImportData & InSkinWeightMesh,const TArray<FVertexID> & InVertexIDMap,FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348276)

<a id="sym-1383960"></a>

## FSkeletalMeshImportData::CleanUpUnusedMaterials

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 455 · prototype

```
void FSkeletalMeshImportData::CleanUpUnusedMaterials()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348268)

<a id="sym-1383961"></a>

## FSkeletalMeshImportData::SplitVerticesBySmoothingGroups

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 456 · prototype

```
void FSkeletalMeshImportData::SplitVerticesBySmoothingGroups()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348270)

<a id="sym-1383962"></a>

## FReductionBaseSkeletalMeshBulkData::CacheGeometryInfo

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 481 · prototype

```
void FReductionBaseSkeletalMeshBulkData::CacheGeometryInfo(const FSkeletalMeshLODModel & SourceLODModel)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348241)

Комментарий исходника

```
Caching those value since this is a slow operation to load the bulk data to retrieve the original geometry information
```

<a id="sym-1383963"></a>

## FReductionBaseSkeletalMeshBulkData::FReductionBaseSkeletalMeshBulkData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 485 · prototype

```
FReductionBaseSkeletalMeshBulkData::FReductionBaseSkeletalMeshBulkData()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348236)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1383964"></a>

## FReductionBaseSkeletalMeshBulkData::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 488 · prototype

```
void FReductionBaseSkeletalMeshBulkData::Serialize(FArchive & Ar,TArray<FReductionBaseSkeletalMeshBulkData * > & ReductionBaseSkeletalMeshDatas,UObject * Owner)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348237)

Комментарий исходника

```
Static function helper to serialize an array of reduction data.
```

<a id="sym-1383965"></a>

## FReductionBaseSkeletalMeshBulkData::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 491 · prototype

```
void FReductionBaseSkeletalMeshBulkData::Serialize(class FArchive & Ar,class UObject * Owner)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348238)

Комментарий исходника

```
Serialization.
```

<a id="sym-1383966"></a>

## FReductionBaseSkeletalMeshBulkData::SaveReductionData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 494 · prototype

```
void FReductionBaseSkeletalMeshBulkData::SaveReductionData(FSkeletalMeshLODModel & BaseLODModel,TMap<FString,TArray<FMorphTargetDelta>> & BaseLODMorphTargetData,UObject * Owner)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348239)

Комментарий исходника

```
Store a new raw mesh in the bulk data.
```

<a id="sym-1383967"></a>

## FReductionBaseSkeletalMeshBulkData::LoadReductionData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 497 · prototype

```
void FReductionBaseSkeletalMeshBulkData::LoadReductionData(FSkeletalMeshLODModel & BaseLODModel,TMap<FString,TArray<FMorphTargetDelta>> & BaseLODMorphTargetData,UObject * Owner)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348240)

Комментарий исходника

```
Load the raw mesh from bulk data.
```

<a id="sym-1383968"></a>

## FReductionBaseSkeletalMeshBulkData::GetGeometryInfo

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 500 · prototype

```
void FReductionBaseSkeletalMeshBulkData::GetGeometryInfo(uint32 & LODVertexNumber,uint32 & LODTriNumber,UObject * Owner)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348242)

Комментарий исходника

```
Return the number of vertices and triangles store in this bulk data.
```

<a id="sym-1383969"></a>

## FReductionBaseSkeletalMeshBulkData::GetBulkData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 502 · function

```
FByteBulkData & FReductionBaseSkeletalMeshBulkData::GetBulkData()
```

Границы Ctags · строки 502–502

```
502 Возвращает BulkData
```

<a id="sym-1383970"></a>

## FReductionBaseSkeletalMeshBulkData::EmptyBulkData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 505 · function

```
void FReductionBaseSkeletalMeshBulkData::EmptyBulkData()
```

Передаёт управление BulkData.RemoveBulkData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 505–505

```
505 Вызывает BulkData.RemoveBulkData()
```

<a id="sym-1383971"></a>

## FReductionBaseSkeletalMeshBulkData::IsEmpty

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 508 · function

```
bool FReductionBaseSkeletalMeshBulkData::IsEmpty() const
```

AST · строки 508–508

```
508 Возвращает BulkData.GetBulkDataSize() == 0
```

<a id="sym-1383972"></a>

## FInlineReductionCacheData::SetCacheGeometryInfo

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 519 · prototype

```
void FInlineReductionCacheData::SetCacheGeometryInfo(const FSkeletalMeshLODModel & SourceLODModel)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348243)

Комментарий исходника

```
Caching those value since this is a slow operation to load the bulk data to retrieve the original geometry information
```

<a id="sym-1383973"></a>

## FInlineReductionCacheData::SetCacheGeometryInfo

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 521 · prototype

```
void FInlineReductionCacheData::SetCacheGeometryInfo(uint32 LODVertexCount,uint32 LODTriCount)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348244)

<a id="sym-1383974"></a>

## FInlineReductionCacheData::GetCacheGeometryInfo

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 524 · prototype

```
void FInlineReductionCacheData::GetCacheGeometryInfo(uint32 & LODVertexCount,uint32 & LODTriCount) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348245)

Комментарий исходника

```
Return the cache count of vertices and triangles.
```

<a id="sym-1383975"></a>

## operator <<

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 527 · function

```
FArchive & operator <<(FArchive & Ar,FInlineReductionCacheData & InlineReductionCacheData)
```

Границы Ctags · строки 527–532

```
529 Операция — Ar << InlineReductionCacheData.CacheLODVertexCount
530 Операция — Ar << InlineReductionCacheData.CacheLODTriCount
531 Возвращает Ar
```

<a id="sym-1383976"></a>

## FRawSkeletalMeshBulkData::FRawSkeletalMeshBulkData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 570 · prototype

```
FRawSkeletalMeshBulkData::FRawSkeletalMeshBulkData()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348246)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1383977"></a>

## FRawSkeletalMeshBulkData::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 573 · prototype

```
void FRawSkeletalMeshBulkData::Serialize(FArchive & Ar,TArray<TSharedRef<FRawSkeletalMeshBulkData>> & RawSkeltalMeshBulkDatas,UObject * Owner)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348248)

Комментарий исходника

```
Static function helper to serialize an array of Raw source data.
```

<a id="sym-1383978"></a>

## FRawSkeletalMeshBulkData::Serialize

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 576 · prototype

```
void FRawSkeletalMeshBulkData::Serialize(class FArchive & Ar,class UObject * Owner)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348249)

Комментарий исходника

```
Serialization.
```

<a id="sym-1383979"></a>

## FRawSkeletalMeshBulkData::SaveRawMesh

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 579 · prototype

```
void FRawSkeletalMeshBulkData::SaveRawMesh(FSkeletalMeshImportData & InMesh)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348250)

Комментарий исходника

```
Store a new raw mesh in the bulk data.
```

<a id="sym-1383980"></a>

## FRawSkeletalMeshBulkData::LoadRawMesh

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 582 · prototype

```
void FRawSkeletalMeshBulkData::LoadRawMesh(FSkeletalMeshImportData & OutMesh)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348251)

Комментарий исходника

```
Load the raw mesh from bulk data.
```

<a id="sym-1383981"></a>

## FRawSkeletalMeshBulkData::GetIdString

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 585 · prototype

```
FString FRawSkeletalMeshBulkData::GetIdString() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348253)

Комментарий исходника

```
Retrieve a string uniquely identifying the contents of this bulk data.
```

<a id="sym-1383982"></a>

## FRawSkeletalMeshBulkData::UseHashAsGuid

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 588 · prototype

```
void FRawSkeletalMeshBulkData::UseHashAsGuid(class UObject * Owner)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348254)

Комментарий исходника

```
Uses a hash as the GUID, useful to prevent creating new GUIDs on load for legacy assets.
```

<a id="sym-1383983"></a>

## FRawSkeletalMeshBulkData::GetBulkData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 590 · prototype

```
FByteBulkData & FRawSkeletalMeshBulkData::GetBulkData()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348255)

<a id="sym-1383984"></a>

## FRawSkeletalMeshBulkData::GetBulkData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 592 · prototype

```
const FByteBulkData & FRawSkeletalMeshBulkData::GetBulkData() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348256)

<a id="sym-1383985"></a>

## FRawSkeletalMeshBulkData::EmptyBulkData

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 595 · function

```
void FRawSkeletalMeshBulkData::EmptyBulkData()
```

AST · строки 595–605

```
598 Вызывает BulkData.RemoveBulkData()
599 Вызывает Guid.Invalidate()
600 Записывает в bGuidIsHash значение false
601 Вызывает SerializeLoadingCustomVersionContainer.Empty()
602 Записывает в bUseSerializeLoadingCustomVersion значение false
603 Записывает в GeoImportVersion значение ESkeletalMeshGeoImportVersions::Before_Versionning
604 Записывает в SkinningImportVersion значение ESkeletalMeshSkinningImportVersions::Before_Versionning
```

<a id="sym-1383986"></a>

## FRawSkeletalMeshBulkData::IsEmpty

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 608 · function

```
bool FRawSkeletalMeshBulkData::IsEmpty() const
```

AST · строки 608–608

```
608 Возвращает BulkData.GetBulkDataSize() == 0
```

<a id="sym-1383987"></a>

## FRawSkeletalMeshBulkData::IsBuildDataAvailable

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 611 · function

```
bool FRawSkeletalMeshBulkData::IsBuildDataAvailable() const
```

AST · строки 611–615

```
613 Возвращает GeoImportVersion >= ESkeletalMeshGeoImportVersions::SkeletalMeshBuildRefactor && SkinningImportVersion >= ESkeletalMeshSkinningImportVersions::SkeletalMeshBuildRefactor
```

<a id="sym-1383988"></a>

## FRawSkeletalMeshBulkData::UpdateRawMeshFormat

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 618 · prototype

```
void FRawSkeletalMeshBulkData::UpdateRawMeshFormat()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348252)

<a id="sym-1383989"></a>

## FWedgePositionHelper::PointsEqual

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 623 · function

```
bool FWedgePositionHelper::PointsEqual(const FVector3f & V1,const FVector3f & V2,float ComparisonThreshold)
```

AST · строки 623–632

```
625 Если (FMath::Abs(V1.X - V2.X) > ComparisonThreshold || FMath::Abs(V1.Y - V2.Y) > ComparisonThreshold || FMath::Abs(V1.Z - V2.Z) > ComparisonThreshold)
629   Возвращает false
631 Возвращает true
```

<a id="sym-1383990"></a>

## FWedgePositionHelper::FIndexAndZ::FIndexAndZ

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 641 · function

```
FWedgePositionHelper::FIndexAndZ::FIndexAndZ()
```

AST · строки 641–641

```
641 Пустое тело функции.
```

<a id="sym-1383991"></a>

## FWedgePositionHelper::FIndexAndZ::FIndexAndZ

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 644 · function

```
FWedgePositionHelper::FIndexAndZ::FIndexAndZ(int32 InIndex,FVector3f V)
```

AST · строки 644–648

```
646 Записывает в Z значение 0.30f * V.X + 0.33f * V.Y + 0.37f * V.Z
647 Записывает в Index значение InIndex
```

<a id="sym-1383992"></a>

## FWedgePositionHelper::FCompareIndexAndZ::operator ()

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 654 · function

```
bool FWedgePositionHelper::FCompareIndexAndZ::operator ()(FIndexAndZ const & A,FIndexAndZ const & B) const
```

Результат определяет оператор < для левого операнда A.Z и правого операнда B.Z.

AST · строки 654–654

```
654 Возвращает A.Z < B.Z
```

<a id="sym-1383993"></a>

## FWedgeInfoOctreeSemantics::GetBoundingBox

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 681 · function

```
FBoxCenterAndExtent FWedgeInfoOctreeSemantics::GetBoundingBox(const FWedgeInfo & Element)
```

Возвращает результат FBoxCenterAndExtent с аргументами Element.Position, FVector::ZeroVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–684

```
683 Возвращает FBoxCenterAndExtent(Element.Position, FVector::ZeroVector)
```

<a id="sym-1383994"></a>

## FWedgeInfoOctreeSemantics::AreElementsEqual

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 694 · function

```
bool FWedgeInfoOctreeSemantics::AreElementsEqual(const FWedgeInfo & A,const FWedgeInfo & B)
```

AST · строки 694–697

```
696 Возвращает (A.Position == B.Position && A.WedgeIndex == B.WedgeIndex)
```

<a id="sym-1383995"></a>

## FWedgeInfoOctreeSemantics::SetElementId

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 700 · function

```
void FWedgeInfoOctreeSemantics::SetElementId(const FWedgeInfo & Element,FOctreeElementId2 Id)
```

AST · строки 700–702

```
701 Пустое тело функции.
```

<a id="sym-1383996"></a>

## FOctreeQueryHelper::FOctreeQueryHelper

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 709 · function

```
FOctreeQueryHelper::FOctreeQueryHelper(const TWedgeInfoPosOctree * InWedgePosOctree)
```

AST · строки 709–711

```
710 Инициализирует — : WedgePosOctree(InWedgePosOctree)
711 Пустое тело функции.
```

<a id="sym-1383997"></a>

## FOctreeQueryHelper::FindNearestWedgeIndexes

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 718 · prototype

```
void FOctreeQueryHelper::FindNearestWedgeIndexes(const FVector3f & SearchPosition,TArray<FWedgeInfo> & OutNearestWedges)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348258)

Комментарий исходника

```
Find the nearest wedge indexes to SearchPosition.

SearchPosition: The reference vertex position use to search the wedges
OutNearestWedges: The nearest wedge indexes to SearchPosition
```

<a id="sym-1383998"></a>

## FWedgePosition::FWedgePosition

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 725 · function

```
FWedgePosition::FWedgePosition()
```

Выполняет присваивание WedgePosOctree из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 725–728

```
727 Записывает в WedgePosOctree значение nullptr
```

<a id="sym-1383999"></a>

## FWedgePosition::~FWedgePosition

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 730 · function

```
FWedgePosition::~FWedgePosition()
```

AST · строки 730–737

```
732 Если (WedgePosOctree != nullptr)
734   Операция — delete WedgePosOctree
735   Записывает в WedgePosOctree значение nullptr
```

<a id="sym-1384000"></a>

## FWedgePosition::GetOctree

Source/Runtime/Engine/Public/Rendering/SkeletalMeshLODImporterData.h, строка 739 · function

```
const TWedgeInfoPosOctree * FWedgePosition::GetOctree() const
```

AST · строки 739–742

```
741 Возвращает WedgePosOctree
```

